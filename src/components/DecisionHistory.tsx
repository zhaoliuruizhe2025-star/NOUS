import { invoke } from '@tauri-apps/api/core';
import { createPortal } from 'react-dom';
import { useEffect, useState, useSyncExternalStore, type FormEvent } from 'react';
import { canPublishPhilosophy, interactionBoundary, type InteractionBoundary } from '../app/interaction_boundary';
import type { RecallTarget } from '../app/record_recall';
import { invokeSourceWrite } from '../app/native_interaction';
import type { Locale } from '../i18n';
import { SpaceLayer, useSpaceInteraction } from './SpaceInteraction';
import './decision_history.css';

type Wording = { description: string; reportedDate: string | null; userMeaning: string | null };
type Version = Wording & { revision: number; recordedAtMs: number };
type RecordEntry = { id: string; decisionId: string | null; explorationAllowed: boolean; versions: Version[] };
type Kind = 'decision' | 'outcome';
type Edit =
  | { action: 'decision'; id: string }
  | { action: 'outcome'; id: string; decisionId: string }
  | { action: 'correct' | 'delete'; record: RecordEntry };

const strings = {
  'en': {
    title: 'Decisions and outcomes',
    newDecision: 'Record a decision',
    newOutcome: 'Record an outcome',
    decision: 'What did you decide?',
    outcome: 'What did you observe afterward?',
    decisionDate: 'Decision date (optional)',
    outcomeDate: 'Outcome date (optional)',
    meaning: 'What it meant to me (optional)',
    hint: 'Link an outcome to a decision to remember what followed. The link alone cannot establish a cause.',
    empty: 'No decisions recorded yet.',
    unavailable: 'This report version is no longer available.',
    noOutcome: 'No outcomes recorded yet.',
    relatedOutcomes: 'Recorded outcomes',
    review: 'Review what happened',
    reviewDecision: 'What you decided',
    reviewPriorities: 'If your report mentions what you expected or prioritized, use that wording. Leave the rest open.',
    reviewUncertainty: 'Consider what these outcomes mean to you now, and what else may have shaped them.',
    reviewPaused: 'This retrospective is paused.',
    correct: 'Correct',
    corrections: 'Earlier versions',
    remove: 'Delete',
    confirmDelete: 'Delete this record and its earlier versions?',
    save: 'Save',
    cancel: 'Cancel',
    loading: 'Loading decisions…',
    loadError: 'Decisions could not be loaded.',
    retry: 'Try again',
    recorded: 'Recorded',
    corrected: 'Corrected',
    reported: 'Reported date',
    myMeaning: 'What it meant to me',
    original: 'Original report',
    saved: 'Record saved.',
    deleted: 'Record deleted.',
    invalid: 'Enter what happened and check the date if you provided one.',
    changed: 'The record changed or is no longer available. Close this editor and reopen it.',
    inUse: 'This record still has a linked outcome or evidence. Review those links before deleting.',
    failure: 'The change could not be saved. Your draft is still here.',
  },
  'zh-CN': {
    title: '决定与后续结果',
    newDecision: '记录一个决定',
    newOutcome: '记录一个结果',
    decision: '你做了什么决定？',
    outcome: '后来你观察到了什么？',
    decisionDate: '作决定的日期（选填）',
    outcomeDate: '结果发生的日期（选填）',
    meaning: '这件事对我的意义（选填）',
    hint: '把结果关联到决定，可以帮助回顾后来发生了什么。关联本身无法说明因果。',
    empty: '还没有记录决定。',
    unavailable: '这条报告的该版本已无法查看。',
    noOutcome: '还没有记录结果。',
    relatedOutcomes: '已记录的结果',
    review: '回顾后来发生的事',
    reviewDecision: '当时做的决定',
    reviewPriorities: '如果记录里写了当时的期待或看重的事，可以回看原话，其余的留待以后再想。',
    reviewUncertainty: '可以想想这些结果现在对你意味着什么，当时又有哪些其他情况可能影响了它们。',
    reviewPaused: '本次回顾已暂停。',
    correct: '纠正',
    corrections: '早期版本',
    remove: '删除',
    confirmDelete: '删除这条记录及其早期版本？',
    save: '保存',
    cancel: '取消',
    loading: '正在加载决定…',
    loadError: '暂时无法加载决定。',
    retry: '重试',
    recorded: '记录于',
    corrected: '纠正于',
    reported: '自述日期',
    myMeaning: '这件事对我的意义',
    original: '最初的记录',
    saved: '记录已保存。',
    deleted: '记录已删除。',
    invalid: '请填写发生的事。如填写了日期，请核对日期。',
    changed: '记录已变更或无法访问。请关闭编辑窗口后重新打开。',
    inUse: '这条记录仍有关联的结果或依据。请先查看这些关联。',
    failure: '更改保存失败，草稿还在。',
  },
};

type Copy = typeof strings['en'];
const blank: Wording = { description: '', reportedDate: null, userMeaning: null };
const current = (record: RecordEntry) => record.versions[record.versions.length - 1];
const kindOf = (record: RecordEntry): Kind => record.decisionId ? 'outcome' : 'decision';

export function DecisionHistory({ locale, focus }: { locale: Locale; focus?: RecallTarget }) {
  const copy = strings[locale];
  const [open, setOpen] = useState(false);

  if (focus) return <section className="decision-history"><HistoryContent copy={copy} locale={locale} focus={focus} /></section>;
  return <details className="decision-history" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{copy.title}</summary>
    {open && <HistoryContent copy={copy} locale={locale} />}
  </details>;
}

function HistoryContent({ copy, locale, focus }: { copy: Copy; locale: Locale; focus?: RecallTarget }) {
  const [records, setRecords] = useState<RecordEntry[]>();
  const [loading, setLoading] = useState(true);
  const [failed, setFailed] = useState(false);
  const [reload, setReload] = useState(0);
  const [status, setStatus] = useState('');
  const [edit, setEdit] = useState<Edit | null>(null);
  const [review, setReview] = useState<{ decisionId: string; boundary: InteractionBoundary }>();
  const boundary = useSyncExternalStore(interactionBoundary.subscribe, interactionBoundary.get, interactionBoundary.get);

  useEffect(() => {
    let active = true;
    let sequence = 0;
    function load() {
      const request = ++sequence;
      setLoading(true);
      setFailed(false);
      if (focus) setRecords(undefined);
      void invoke<RecordEntry[]>('load_decision_records').then(result => {
        if (active && request === sequence) {
          setRecords(result);
          setLoading(false);
        }
      }).catch(() => {
        if (active && request === sequence) {
          setRecords(undefined);
          setLoading(false);
          setFailed(true);
        }
      });
    }
    load();
    window.addEventListener('nous-data-changed', load);
    return () => {
      active = false;
      window.removeEventListener('nous-data-changed', load);
    };
  }, [focus, reload]);

  const decisions = records?.filter(record => !record.decisionId) ?? [];
  const outcomes = new Map<string, RecordEntry[]>();
  for (const record of records ?? []) {
    if (!record.decisionId) continue;
    const linked = outcomes.get(record.decisionId) ?? [];
    linked.push(record);
    outcomes.set(record.decisionId, linked);
  }

  const date = (ms: number) => new Date(ms).toLocaleDateString(locale);
  function text(version: Version) {
    return <>
      <blockquote>{version.description}</blockquote>
      {version.reportedDate && <p>{copy.reported} <time dateTime={version.reportedDate}>{version.reportedDate}</time></p>}
      {version.userMeaning && <p>{copy.myMeaning}<br /><span className="decision-history__meaning">{version.userMeaning}</span></p>}
    </>;
  }
  function entry(record: RecordEntry) {
    const latest = current(record);
    return <>
      {text(latest)}
      <small>{copy.recorded} {date(record.versions[0].recordedAtMs)}
        {latest.revision > 0 && <> · {copy.corrected} {date(latest.recordedAtMs)}</>}
      </small>
      {latest.revision > 0 && <details>
        <summary>{copy.corrections}</summary>
        {record.versions.slice(0, -1).map(version => <div key={version.revision}>
          <small>{version.revision === 0 ? copy.original : copy.corrected} · {date(version.recordedAtMs)}</small>
          {text(version)}
        </div>)}
      </details>}
      <div className="decision-history__actions">
        <button type="button" onClick={() => setEdit({ action: 'correct', record })}>{copy.correct}</button>
        <button type="button" onClick={() => setEdit({ action: 'delete', record })}>{copy.remove}</button>
      </div>
    </>;
  }

  function outcomeEntries(decisionId: string) {
    const linked = outcomes.get(decisionId);
    return linked
      ? <ul>{linked.map(outcome => <li key={outcome.id}>{entry(outcome)}</li>)}</ul>
      : <p>{copy.noOutcome}</p>;
  }
  function addOutcome(decisionId: string) {
    return <button type="button" onClick={() => setEdit({action: 'outcome', id: crypto.randomUUID(), decisionId})}>
      {copy.newOutcome}
    </button>;
  }
  function permitsReview(decision: RecordEntry) {
    return decision.explorationAllowed && (outcomes.get(decision.id) ?? []).every(outcome => outcome.explorationAllowed);
  }
  function openReview(decision: RecordEntry) {
    if (!canPublishPhilosophy(boundary) || !permitsReview(decision)) return null;
    return <button type="button" onClick={() => {
      if (boundary === interactionBoundary.get()) setReview({decisionId: decision.id, boundary});
    }}>{copy.review}</button>;
  }

  const focused = records?.find(record => record.id === focus?.id && kindOf(record) === focus.kind);
  const version = focused?.versions.find(version => version.revision === focus?.revision);
  const reviewed = review && decisions.find(decision => decision.id === review.decisionId);
  const portal = document.querySelector('.immersive-space-session:not([hidden])') ?? document.body;

  function reviewContent() {
    if (review?.boundary !== boundary || !canPublishPhilosophy(boundary)) return <p role="status">{copy.reviewPaused}</p>;
    if (loading) return <p role="status">{copy.loading}</p>;
    if (failed) return <p role="alert">{copy.loadError} <button type="button" onClick={() => setReload(value => value + 1)}>{copy.retry}</button></p>;
    if (!reviewed) return <p>{copy.unavailable}</p>;
    if (!permitsReview(reviewed)) return <p role="status">{copy.reviewPaused}</p>;
    return <>
      <h2>{copy.reviewDecision}</h2>
      {entry(reviewed)}
      <p>{copy.reviewPriorities}</p>
      <h2>{copy.relatedOutcomes}</h2>
      {outcomeEntries(reviewed.id)}
      {outcomes.has(reviewed.id) && <p>{copy.reviewUncertainty}</p>}
      {addOutcome(reviewed.id)}
    </>;
  }

  return <>
    {failed && <p role="alert">{copy.loadError} <button onClick={() => setReload(value => value + 1)}>{copy.retry}</button></p>}
    {!failed && !records && <p role="status">{copy.loading}</p>}
    {focus && records && (!focused || !version ? <p>{copy.unavailable}</p>
      : version.revision === current(focused).revision ? <>
        {entry(focused)}
        {kindOf(focused) === 'decision' && openReview(focused)}
      </> : <>
        <h2>{copy.corrections}</h2>
        <small>{version.revision === 0 ? copy.original : copy.corrected} · {date(version.recordedAtMs)}</small>
        {text(version)}
      </>)}
    {!focus && records && <>
      <button type="button" onClick={() => setEdit({action: 'decision', id: crypto.randomUUID()})}>{copy.newDecision}</button>
      {status && <p role="status">{status}</p>}
      {decisions.length === 0 && <p>{copy.empty}</p>}
      {decisions.map(decision => <details className="decision-history__record" key={decision.id}>
        <summary>{current(decision).description}</summary>
        {entry(decision)}
        {openReview(decision)}
        <h3>{copy.relatedOutcomes}</h3>
        <p>{copy.hint}</p>
        {outcomeEntries(decision.id)}
        {addOutcome(decision.id)}
      </details>)}
    </>}
    {review && createPortal(<SpaceLayer locale={locale} title={copy.review} onClose={() => setReview(undefined)}>
      <div className="decision-history">{reviewContent()}</div>
    </SpaceLayer>, portal)}
    {edit && createPortal(<Editor edit={edit} copy={copy} locale={locale} onClose={() => setEdit(null)} onSaved={() => {
      setStatus(edit.action === 'delete' ? copy.deleted : copy.saved);
      window.dispatchEvent(new Event('nous-data-changed'));
      setEdit(null);
    }} />, portal)}
  </>;
}

function Editor({ edit, copy, locale, onClose, onSaved }: {
  edit: Edit; copy: Copy; locale: Locale; onClose: () => void; onSaved: () => void;
}) {
  const record = 'record' in edit ? edit.record : null;
  const [wording, setWording] = useState<Wording>(() => {
    if (!record) return blank;
    const { description, reportedDate, userMeaning } = current(record);
    return { description, reportedDate, userMeaning };
  });
  const [error, setError] = useState('');
  const [working, setWorking] = useState(false);
  const { request: guard } = useSpaceInteraction();
  const title = edit.action === 'correct' ? copy.correct : edit.action === 'delete' ? copy.remove
    : edit.action === 'decision' ? copy.newDecision : copy.newOutcome;
  const kind = record ? kindOf(record) : edit.action;
  const deletion = edit.action === 'delete';

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (working || (!deletion && !wording.description.trim())) return;
    setWorking(true);
    setError('');
    const fields = { ...wording, userMeaning: wording.userMeaning?.trim() ? wording.userMeaning : null };
    const request = 'record' in edit
      ? { action: edit.action, kind, id: edit.record.id, expectedRevision: current(edit.record).revision,
          ...(deletion ? {} : { wording: fields }) }
      : { ...edit, wording: fields };
    try {
      await invokeSourceWrite('change_decision_record', { request });
      onSaved();
    } catch (failure) {
      setError(failure === 'invalidDecisionRecord' ? copy.invalid : failure === 'decisionRecordChanged' ? copy.changed
        : failure === 'decisionRecordInUse' ? copy.inUse : copy.failure);
    } finally {
      setWorking(false);
    }
  }
  const close = () => { if (!working) onClose(); };
  return <SpaceLayer locale={locale} title={title} className="decision-history-editor" onClose={close} trackDrafts={!deletion && !working}>
    <form onSubmit={event => void submit(event)}>
      {deletion ? <p>{copy.confirmDelete}</p> : <>
        <label>{kind === 'decision' ? copy.decision : copy.outcome}
          <textarea required maxLength={4000} value={wording.description} onChange={event => {
            setWording({ ...wording, description: event.target.value });
          }} />
        </label>
        <label>{kind === 'decision' ? copy.decisionDate : copy.outcomeDate}
          <input type="date" value={wording.reportedDate ?? ''} onChange={event => {
            setWording({ ...wording, reportedDate: event.target.value || null });
          }} />
        </label>
        <label>{copy.meaning}
          <textarea rows={2} maxLength={4000} value={wording.userMeaning ?? ''} onChange={event => {
            setWording({ ...wording, userMeaning: event.target.value || null });
          }} />
        </label>
      </>}
      {error && <p role="alert">{error}</p>}
      <div className="decision-history__actions">
        <button type="submit" disabled={working || (!deletion && !wording.description.trim())}>{deletion ? copy.remove : copy.save}</button>
        <button type="button" disabled={working} onClick={() => guard(close)}>{copy.cancel}</button>
      </div>
    </form>
  </SpaceLayer>;
}
