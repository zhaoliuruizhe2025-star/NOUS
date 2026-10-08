import { useEffect, useRef, useState } from "react";

import type { Messages, Locale } from "../i18n";
import {
  buildSaveRequest,
  hasBlankAddedItem,
  hasSubstantiveCapture,
  saveStructuredCapture,
  type CaptureDraft,
  type CaptureDraftItem,
  type SavedStructuredCapture,
  type StructuredCaptureCommandError,
} from "../app/capture";
import { submitExperienceEntry } from "../app/experience_entry";
import { type ExperimentalIntakeResult } from "../app/experimental_semantic_provider";
import type { IntakeContext, InteractionControl } from "../app/semantic_intake_contract";
import type { RawUserTurn } from "../app/raw_user_turn";
import { type ConnectReceipt } from '../app/historical_retrieval';
import { LocalConnections } from './LocalConnections';
import { appCognitiveLoop, type BetaRun } from '../app/beta_loop';
import { betaCopy } from './beta_copy';
import { BetaFeedback } from './BetaFeedback';
import { SourceProvenanceReview } from './SourceProvenanceReview';
import { clarificationPresentation } from '../app/voice_interaction';

type CapturePhase = "compose" | "submitting" | "review" | "saving" | "saved";

const emptyDraft = (): CaptureDraft => ({
  context: "",
  contextUsesCurrentSource: true,
  observations: [],
  thoughts: [],
});

function newDraftItem(): CaptureDraftItem {
  return { key: crypto.randomUUID(), text: "", useCurrentSource: true };
}

function errorCode(error: unknown): string {
  if (typeof error === "object" && error !== null && "code" in error) {
    return String((error as StructuredCaptureCommandError).code);
  }
  return "saveFailed";
}
export function understandingStatus(run:BetaRun|undefined,semantic:ExperimentalIntakeResult|undefined,locale:Locale):string|null{
  if(!run)return null;
  const zh=locale==='zh-CN';
  if(run.snapshot?.context.controls.includes('STOP_RESPONSE')) return null;
  if(run.state==='SAVED_ONLY')return zh?'已按仅记录模式保存，没有进行自动理解。':'Saved in record-only mode. Automatic understanding was not run.';
  if(run.state==='CANDIDATE_READY')return zh?'有一条新的理解等你审核。是否保留为长期理解，由你另行决定。':'A new understanding is ready for review. You separately decide whether to retain it for the long term.';
  if(['NO_CANDIDATE','NO_RELEVANT_HISTORY','NO_USABLE_EVIDENCE','NO_QUESTION'].includes(run.state))return semantic?.semanticUnderstandingAvailable ? (zh?'这段话已整理，暂时没有新的理解需要你确认。':'These words have been understood. There is no new understanding for you to confirm yet.') : (zh?'经历已保存；本次没有形成进一步的理解。':'Your experience is saved; no further understanding was established this time.');
  if(run.state!=='FAILED_NON_FATAL')return null;
  const reason=semantic?.trace.providerStatus??run.diagnostic;
  if(reason==='UNAVAILABLE'&&semantic?.trace.validation.reason?.includes('exceeds context budget'))return zh?'原话已完整保存。这段内容超出了本次可理解的长度，暂未自动整理。你可以另外写下想先梳理的片段。':'Your complete words are saved. This entry exceeds the length that can be understood at once. You can separately record the part you want to explore first.';
  const labels:Record<string,[string,string]>={
    NOT_CONFIGURED:['还未进行自动理解。配置一次本地理解后，会继续整理这段已保存的话。','Automatic understanding has not run yet. Set it up once to continue with these saved words.'],
    UNAVAILABLE:['本地模型或运行环境无法使用。请检查设置，再重试。','The local model or runtime is unavailable. Check Settings, then retry.'],
    TIMED_OUT:['本地理解超时。稍后可以对同一条经历重试。','Local understanding timed out. You can retry this saved experience.'],
    INVALID_RESULT:['这次没能可靠地理解你的话。原话已经保存，你可以再试一次。','This attempt did not produce a reliable understanding. Your words are saved; you can try again.'],
    FAILED:['本地理解过程出错。经历已保存，可重试。','Local understanding failed. Your experience is saved and can be retried.'],
    BUSY:['本地模型正忙。稍后可重试这条已保存的经历。','The local model is busy. Retry this saved experience later.'],
  };
  const pair=reason?labels[reason]:undefined;
  return pair?pair[zh?0:1]:(zh?'进一步理解未完成。经历已保存；本地诊断中可查看失败阶段。':'Further understanding did not complete. Your experience is saved; local diagnostics show the failed stage.');
}

export function StructuredCapture({ messages, locale = 'en', onOpenSaved, onRawSaved, onReset, onBegin, onConfigure, semanticEnabled = false }: {
  messages: Messages;
  locale?: Locale;
  onOpenSaved?: () => void;
  onRawSaved?: (id: string) => void;
  onReset?: () => void;
  onBegin?: () => void;
  onConfigure?: () => void;
  semanticEnabled?: boolean;
}) {
  const copy = messages.capture;
  const [phase, setPhase] = useState<CapturePhase>("compose");
  const [rawInput, setRawInput] = useState("");
  const submissionId = useRef<string | null>(null);
  const submitting = useRef(false);
  const [rawSaved, setRawSaved] = useState<RawUserTurn | null>(null);
  const [savedWithoutUnderstanding, setSavedWithoutUnderstanding] = useState(false);
  const [rawError, setRawError] = useState(false);
  const [draft, setDraft] = useState<CaptureDraft>(emptyDraft);
  const [saved, setSaved] = useState<SavedStructuredCapture | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [semantic, setSemantic] = useState<ExperimentalIntakeResult>();
  const [connected, setConnected] = useState<ConnectReceipt>();
  const [semanticPending, setSemanticPending] = useState(false);
  const [semanticFailed, setSemanticFailed] = useState(false);
  const [understand, setUnderstand] = useState(false);
  const [goal, setGoal] = useState("");
  const [restriction, setRestriction] = useState<InteractionControl>("ALLOW_CLARIFICATION");
  const [run,setRun]=useState<BetaRun>();
  const [answer,setAnswer]=useState(''),[answerStatus,setAnswerStatus]=useState('');
  const [answerBusy,setAnswerBusy]=useState(false);
  const currentSource=useRef<string|null>(null);
  const context = useRef<IntakeContext>({revision:"initial",purpose:"record",controls:["ALLOW_CLARIFICATION"]});
  useEffect(() => appCognitiveLoop.subscribe(value=>{
    if(value.sourceId!==currentSource.current)return;
    setRun(value);setSemantic(value.snapshot?.semantic);setSemanticPending(['SEMANTIC_PENDING','SAVED'].includes(value.state));setSemanticFailed(value.state==='FAILED_NON_FATAL');
    if(value.snapshot) setConnected({experienceSaved:true,retrieval:value.snapshot.retrieval,assessment:value.snapshot.comparison,result:value.snapshot.reasoning??{outcome:'NO_CANDIDATE',connections:[],selfModelChanged:false},candidatePersisted:value.snapshot.candidatePersisted});
  }),[]);
  useEffect(()=>{const clear=()=>{currentSource.current=null;setSemantic(undefined);setConnected(undefined);setRun(undefined);setSemanticPending(false);setSemanticFailed(false);setAnswer('');setAnswerStatus('');};window.addEventListener('nous-data-changed',clear);return()=>window.removeEventListener('nous-data-changed',clear);},[]);

  const question = clarificationPresentation(semantic, [restriction], locale);

  const endSemantic = () => {
    context.current={...context.current,revision:crypto.randomUUID(),controls:["NO_MORE_QUESTIONS"]};
    if(currentSource.current)appCognitiveLoop.cancel(currentSource.current);
    if(run?.state==='CLARIFICATION_REQUIRED')void appCognitiveLoop.closeQuestion(run).catch(()=>undefined);
    setSemanticPending(false);setSemantic(undefined);setSemanticFailed(false);setConnected(undefined);setRun(undefined);
  };

  const reset = () => {
    // Starting another entry leaves existing app-owned optional processing alive.
    if(run?.state==='CLARIFICATION_REQUIRED')void appCognitiveLoop.closeQuestion(run).catch(()=>undefined);
    currentSource.current=null;setSemantic(undefined);setConnected(undefined);setRun(undefined);setSemanticPending(false);setSemanticFailed(false);setAnswer('');setAnswerStatus('');setUnderstand(false);setGoal("");setRestriction("ALLOW_CLARIFICATION");
    setRawInput("");
    submissionId.current = null;
    submitting.current = false;
    setRawSaved(null);
    setRawError(false);
    setDraft(emptyDraft());
    setSaved(null);
    setError(null);
    setPhase("compose");
    onReset?.();
  };

  const updateItem = (
    kind: "observations" | "thoughts",
    key: string,
    text: string,
  ) => {
    setDraft((current) => ({
      ...current,
      [kind]: current[kind].map((item) =>
        item.key === key ? { ...item, text } : item,
      ),
    }));
  };

  const removeItem = (kind: "observations" | "thoughts", key: string) => {
    setDraft((current) => ({
      ...current,
      [kind]: current[kind].filter((item) => item.key !== key),
    }));
  };

  const addItem = (kind: "observations" | "thoughts") => {
    setDraft((current) => ({
      ...current,
      [kind]: [...current[kind], newDraftItem()],
    }));
  };

  const handleSubmit = async () => {
    if (rawInput.trim().length === 0 || phase !== "compose" || submitting.current) return;
    submitting.current = true;
    const id = submissionId.current ?? crypto.randomUUID();
    submissionId.current = id;
    setRawError(false);
    setPhase("submitting");
    try {
      const result = await submitExperienceEntry(id, rawInput);
      setRawSaved(result.source);
      setSavedWithoutUnderstanding(!semanticEnabled);
      currentSource.current=result.source.id;
      onRawSaved?.(result.source.id);
      setPhase("saved");
      // Commit receipt is already visible and independent; never await inference
      // in the raw-save error path or let provider failure reverse that receipt.
      context.current={revision:crypto.randomUUID(),purpose:semanticEnabled?"understand":"record",goal:goal.trim()||(semanticEnabled?"Compare with relevant saved experiences when warranted; keep unknowns and do not force a Candidate.":undefined),controls:[restriction]};
      if(semanticEnabled)void appCognitiveLoop.start(result,context.current,true);
    } catch {
      setRawError(true);
      setPhase("compose");
    } finally {
      submitting.current = false;
    }
  };

  const handleSave = async () => {
    if (!rawSaved || !hasSubstantiveCapture(draft) || hasBlankAddedItem(draft)) return;

    setError(null);
    setPhase("saving");
    try {
      const result = await saveStructuredCapture(buildSaveRequest(draft, undefined, rawSaved));
      setSaved(result);
      setPhase("saved");
    } catch (caught) {
      setError(errorCode(caught));
      setPhase("review");
    }
  };

  if (phase === "compose" || phase === "submitting") {
    return (
      <section className="capture-card" aria-labelledby="capture-title">
        <p className="eyebrow">{copy.eyebrow}</p>
        <h1 id="capture-title">{copy.composeTitle}</h1>
        <p className="capture-intro">{copy.composeBody}</p>
        <label className="field-label" htmlFor="natural-input">
          {copy.naturalInputLabel}
        </label>
        <textarea
          id="natural-input"
          value={rawInput}
          onChange={(event) => {
            setRawInput(event.target.value);
            if (event.target.value.trim()) onBegin?.();
            submissionId.current = null;
            setRawError(false);
          }}
          placeholder={copy.naturalInputPlaceholder}
          rows={4}
          disabled={phase === "submitting"}
        />
        {semanticEnabled&&<details className="capture-advanced semantic-intake-controls"><summary>{messages.semantic.currentControls}</summary>
          <label><input type="checkbox" checked={understand} onChange={e=>setUnderstand(e.target.checked)} disabled={phase==="submitting"}/>{messages.semantic.understand}</label>
          {understand&&<label>{messages.semantic.goal}<input value={goal} onChange={e=>setGoal(e.target.value)} maxLength={2048} disabled={phase==="submitting"}/></label>}
          <label>{messages.semantic.limits}<select value={restriction} onChange={e=>setRestriction(e.target.value as InteractionControl)} disabled={phase==="submitting"}>
            <option value="ALLOW_CLARIFICATION">{messages.semantic.allow}</option><option value="RECORD_ONLY">{messages.semantic.recordOnly}</option><option value="NO_ANALYSIS">{messages.semantic.noAnalysis}</option><option value="NO_MORE_QUESTIONS">{messages.semantic.noQuestions}</option><option value="STOP_RESPONSE">{messages.semantic.stop}</option>
          </select></label>
        </details>}
        <button
          className="primary-button"
          type="button"
          disabled={rawInput.trim().length === 0 || phase === "submitting"}
          onClick={handleSubmit}
        >
          {phase === "submitting" ? copy.submitting : rawError ? copy.retrySave : copy.submitEntry}
        </button>
        {rawError && <p className="capture-error" role="alert">{copy.rawSaveFailed}</p>}
        <p className="privacy-note">{copy.temporaryNote}</p>
        <details className="capture-advanced"><summary>{messages.semantic.localNotice}</summary><p className="privacy-note">{copy.capabilityNote}</p></details>
        {onOpenSaved && (
          <button className="text-button today-saved-link" type="button" onClick={onOpenSaved}>
            {copy.openSaved}
          </button>
        )}
      </section>
    );
  }

  if (phase === "saved" && rawSaved) {
    return (
      <section className="capture-card capture-receipt" aria-labelledby="saved-title">
        <p className="eyebrow">{copy.savedEyebrow}</p>
        <h1 id="saved-title">{copy.savedTitle}</h1>
        <p role="status">{copy.rawSaved}</p>
        {savedWithoutUnderstanding && <p role="status">{locale === 'zh-CN' ? '已按仅记录模式保存，没有进行自动理解。' : 'Saved in record-only mode. Automatic understanding was not run.'}</p>}
        {saved ? <div className="saved-records">
          {saved.situation && (
            <section>
              <h2>{copy.savedContext}</h2>
              <p>{saved.situation.description}</p>
            </section>
          )}
          {saved.observations.length > 0 && (
            <section>
              <h2>{copy.savedObservations}</h2>
              <ul>{saved.observations.map((item) => <li key={item.id}>{item.content}</li>)}</ul>
            </section>
          )}
          {saved.thoughts.length > 0 && (
            <section>
              <h2>{copy.savedThoughts}</h2>
              <ul>{saved.thoughts.map((item) => <li key={item.id}>{item.content}</li>)}</ul>
            </section>
          )}
        </div> : null}
        {semanticEnabled&&semanticPending&&<div className="understanding-note"><p>{locale==='zh-CN'?'正在准备本地理解或整理这段话。你可以继续记录。':'Preparing local understanding or organizing this entry. You can keep recording.'}</p><button className="text-button" type="button" onClick={endSemantic}>{messages.semantic.stop}</button></div>}
        {understandingStatus(run,semantic,locale)&&<p role="status">{understandingStatus(run,semantic,locale)}</p>}
        {semanticFailed&&rawSaved&&!semantic?.trace.validation.reason?.includes('exceeds context budget')&&(semantic?.trace.providerStatus==='NOT_CONFIGURED'?<button className="secondary-button" type="button" onClick={onConfigure}>{locale==='zh-CN'?'配置本地理解':'Set up local understanding'}</button>:<button className="secondary-button" type="button" onClick={()=>{currentSource.current=rawSaved.id;void appCognitiveLoop.start({source:rawSaved,persistence:'saved',candidateCreated:false,selfModelChanged:false},context.current,semanticEnabled);}}>{locale==='zh-CN'?'再试一次':'Try again'}</button>)}
        {semanticEnabled&&question.visibility==='VISIBLE'&&<section aria-label={messages.semantic.questionLabel}>
          <p>{question.text}</p><p>{messages.semantic.optionalQuestion}</p>
          <label>{betaCopy[locale].answer}<textarea value={answer} onChange={e=>setAnswer(e.target.value)}/></label>
          <button type="button" disabled={!answer.trim()||answerBusy} onClick={()=>{if(!run||submitting.current)return;submitting.current=true;setAnswerBusy(true);void appCognitiveLoop.answer(run,answer).then(r=>{setAnswerStatus(r.state==='FAILED_NON_FATAL'?betaCopy[locale].savedFurther:betaCopy[locale].answerSaved);setSemantic(undefined);setRun(undefined);}).catch(()=>setAnswerStatus(betaCopy[locale].answerFailure)).finally(()=>{submitting.current=false;setAnswerBusy(false);});}}>{betaCopy[locale].answer}</button><p role="status">{answerStatus}</p>
          <div className="semantic-intake-choices">{[messages.semantic.unknown,messages.semantic.both,messages.semantic.decline,messages.semantic.skip,messages.semantic.stop].map(label=><button className="text-button" key={label} type="button" onClick={endSemantic}>{label}</button>)}</div>
        </section>}
        {answerStatus&&<p role="status">{answerStatus}</p>}
        {semanticEnabled&&<LocalConnections receipt={connected} messages={messages} locale={locale}/>}
        {run?.snapshot&&<BetaFeedback locale={locale} run={run}/>}
        {run?.snapshot&&run.state==='NO_CANDIDATE'&&<SourceProvenanceReview locale={locale} run={run}/>}
        <button className="primary-button" type="button" onClick={reset}>
          {copy.captureAnother}
        </button>
        {!saved && <details className="capture-advanced">
          <summary>{copy.manualDetails}</summary>
          <p>{copy.manualDetailsBody}</p>
          <button className="text-button" type="button" onClick={() => setPhase("review")}>
            {copy.openManualDetails}
          </button>
        </details>}
      </section>
    );
  }

  const canSave = hasSubstantiveCapture(draft) && !hasBlankAddedItem(draft);
  const saving = phase === "saving";
  const errorMessage = error
    ? copy.errors[error as keyof typeof copy.errors] ?? copy.errors.saveFailed
    : null;

  return (
    <section className="capture-card" aria-labelledby="review-title">
      <p className="eyebrow">{copy.reviewEyebrow}</p>
      <h1 id="review-title">{copy.reviewTitle}</h1>
      <p className="capture-intro">{copy.reviewIntro}</p>
      <div className="original-text">
        <span>{copy.originalText}</span>
        <p>{rawInput}</p>
        <small>{copy.originalTextNote}</small>
      </div>
      <p role="status">{copy.rawSaved}</p>
      <p className="privacy-note">{copy.provenanceExplanation}</p>

      <div className="capture-fields">
        <details>
          <summary>{copy.contextSection}</summary>
          <label className="field-label" htmlFor="capture-context">{copy.contextPrompt}</label>
          <textarea
            id="capture-context"
            value={draft.context}
            onChange={(event) =>
              setDraft((current) => ({ ...current, context: event.target.value }))
            }
            rows={3}
          />
          {draft.context.trim().length > 0 && <label className="source-choice">
            <input type="checkbox" checked={draft.contextUsesCurrentSource !== false}
              onChange={(event) => setDraft((current) => ({ ...current, contextUsesCurrentSource: event.target.checked }))} />
            {copy.useOriginalAsSource}
          </label>}
          {draft.context.length > 0 && (
            <button
              className="text-button"
              type="button"
              onClick={() => setDraft((current) => ({ ...current, context: "" }))}
            >
              {copy.removeContext}
            </button>
          )}
        </details>

        <details>
          <summary>{copy.observationSection}</summary>
          <fieldset>
            <legend>{copy.observationPrompt}</legend>
            {draft.observations.map((item, index) => (
              <div className="repeatable-field" key={item.key}>
                <textarea
                  aria-label={`${copy.observationItem} ${index + 1}`}
                  value={item.text}
                  onChange={(event) =>
                    updateItem("observations", item.key, event.target.value)
                  }
                  rows={2}
                />
                <label className="source-choice">
                  <input type="checkbox" checked={item.useCurrentSource !== false}
                    onChange={(event) => setDraft((current) => ({ ...current, observations: current.observations.map((entry) => entry.key === item.key ? { ...entry, useCurrentSource: event.target.checked } : entry) }))} />
                  {copy.useOriginalAsSource}
                </label>
                <button
                  className="text-button"
                  type="button"
                  onClick={() => removeItem("observations", item.key)}
                >
                  {copy.remove}
                </button>
              </div>
            ))}
            <button className="secondary-button" type="button" onClick={() => addItem("observations")}>
              {copy.addObservation}
            </button>
          </fieldset>
        </details>

        <details>
          <summary>{copy.thoughtSection}</summary>
          <fieldset>
            <legend>{copy.thoughtPrompt}</legend>
            {draft.thoughts.map((item, index) => (
              <div className="repeatable-field" key={item.key}>
                <textarea
                  aria-label={`${copy.thoughtItem} ${index + 1}`}
                  value={item.text}
                  onChange={(event) => updateItem("thoughts", item.key, event.target.value)}
                  rows={2}
                />
                <label className="source-choice">
                  <input type="checkbox" checked={item.useCurrentSource !== false}
                    onChange={(event) => setDraft((current) => ({ ...current, thoughts: current.thoughts.map((entry) => entry.key === item.key ? { ...entry, useCurrentSource: event.target.checked } : entry) }))} />
                  {copy.useOriginalAsSource}
                </label>
                <button
                  className="text-button"
                  type="button"
                  onClick={() => removeItem("thoughts", item.key)}
                >
                  {copy.remove}
                </button>
              </div>
            ))}
            <button className="secondary-button" type="button" onClick={() => addItem("thoughts")}>
              {copy.addThought}
            </button>
          </fieldset>
        </details>
      </div>

      {errorMessage && <p className="capture-error" role="alert">{copy.structuredSaveFailed} {errorMessage}</p>}
      {!canSave && !errorMessage && <p className="validation-note">{copy.emptyValidation}</p>}

      <div className="capture-actions">
        <button className="secondary-button" type="button" disabled={saving} onClick={() => setPhase("saved")}>
          {copy.done}
        </button>
        <button
          className="primary-button"
          type="button"
          disabled={!canSave || saving}
          onClick={handleSave}
        >
          {saving ? copy.saving : copy.save}
        </button>
      </div>
    </section>
  );
}
