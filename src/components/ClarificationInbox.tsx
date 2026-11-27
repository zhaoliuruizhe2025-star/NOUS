import { useCallback, useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { appCognitiveLoop, nativeBetaStore, type BetaRun, type BetaWorkspace } from '../app/beta_loop';
import { clarificationDiagnostic } from '../app/clarification_decision';

export function ClarificationInbox({ locale, activeSourceId, onReview, sourceOnly }: { locale: Locale; activeSourceId?: string | null; onReview: () => void; sourceOnly?: string }) {
  const zh = locale === 'zh-CN';
  const [workspace, setWorkspace] = useState<BetaWorkspace>();
  const [failed, setFailed] = useState(false), [busy, setBusy] = useState(false);
  // Drafts and notices belong to one source/question, never the next queue item.
  const [draft, setDraft] = useState({ questionKey: '', text: '' });
  const [notice, setNotice] = useState<{ sourceId: string | null; questionKey: string; text: string }>();
  const [deferredQuestion, setDeferredQuestion] = useState('');
  const generation = useRef({value:0});
  const refresh = useCallback(async () => {
    const ticket = ++generation.current.value;
    try { const w = await nativeBetaStore.load(); if (ticket === generation.current.value) { setWorkspace(w); setFailed(false); } }
    catch { if (ticket === generation.current.value) setFailed(true); }
  }, []);
  useEffect(() => {
    const clock = generation.current; const load = () => { void refresh(); }; load();
    const off = appCognitiveLoop.subscribe(load);
    for (const event of ['focus', 'nous-data-changed', 'nous-questions-changed', 'nous-semantics-changed']) window.addEventListener(event, load);
    return () => { clock.value++; off(); for (const event of ['focus', 'nous-data-changed', 'nous-questions-changed', 'nous-semantics-changed']) window.removeEventListener(event, load); };
  }, [refresh]);
  const latest = new Map<string, BetaRun>();
  for (const run of workspace?.runs ?? []) if (run.sourceId && (!latest.has(run.sourceId) || latest.get(run.sourceId)!.updatedAt < run.updatedAt)) latest.set(run.sourceId, run);
  const runs = [...latest.values()].filter(r => !sourceOnly || r.sourceId === sourceOnly);
  const waiting = runs.filter(r => r.state === 'CLARIFICATION_REQUIRED' && (sourceOnly || r.sourceId !== activeSourceId) && r.snapshot?.semantic?.intake.question && r.snapshot.semantic.trace.guard?.reason === 'ALLOWED');
  const question = waiting[0];
  const questionKey = question ? `${question.id}:${question.revision}` : '';
  const answer = draft.questionKey === questionKey ? draft.text : '';
  const setAnswer = (text: string) => setDraft({ questionKey, text });
  const status = notice?.sourceId === (activeSourceId ?? null) && (!question || notice.questionKey === questionKey) ? notice.text : '';
  const setStatus = (text: string) => setNotice({ sourceId: activeSourceId ?? null, questionKey, text });
  const later = deferredQuestion === questionKey;
  const setLater = (value: boolean) => setDeferredQuestion(value ? questionKey : '');
  const activeQuestion = runs.some(r => r.sourceId === activeSourceId && r.state === 'CLARIFICATION_REQUIRED' && r.snapshot?.semantic?.intake.question);
  const unavailable = runs.some(r => r.state === 'FAILED_NON_FATAL');
  const pending = runs.some(r => ['SAVED','SEMANTIC_PENDING','SEMANTIC_DONE','RETRIEVAL_PENDING','COMPARISON_PENDING','REASONING_PENDING'].includes(r.state));
  const deferred = runs.some(r => r.snapshot?.semantic && ['DEFERRED','REJECTED'].includes(clarificationDiagnostic(r.snapshot.semantic).state));
  const action = async (skip: boolean) => {
    if (!question || busy) return;
    setBusy(true); setStatus('');
    try {
      if (skip) await appCognitiveLoop.closeQuestion(question);
      else {
        const r = await appCognitiveLoop.answer(question, answer);
        if (r.diagnostic === 'ANSWER_SAVED_LINK_UNAVAILABLE') throw Error('LINK_UNAVAILABLE');
        setStatus(r.state === 'FAILED_NON_FATAL'
          ? (zh ? '回答已保存，但进一步分析暂未完成。没有形成长期授权。' : 'Answer saved; further analysis did not finish. No long-term authorization was created.')
          : (zh ? '回答已关联原问题。可到我的空间复核理解；回答不等于长期授权。' : 'Answer linked to its question. Review the reading in your space; answering does not authorize long-term use.'));
      }
      setAnswer(''); await refresh();
    } catch { setStatus(zh ? '操作未完成，请刷新后重试。不会把未回答视为确认。' : 'Could not complete. Refresh and retry; an unanswered question is not confirmation.'); }
    finally { setBusy(false); }
  };
  return <section className="understanding-note clarification-inbox" aria-label={zh ? '理解与澄清' : 'Understanding and clarification'}>
    {failed ? <p role="alert">{zh ? '暂时无法读取待澄清状态。' : 'Clarification status could not be loaded.'}</p>
      : !workspace ? <p role="status">{zh ? '正在读取理解状态。' : 'Loading understanding status.'}</p>
      : question ? <><p>{zh ? '有待确认的理解' : 'An understanding needs clarification'}</p>
        <details open={!later} onToggle={e => setLater(!e.currentTarget.open)}><summary>{zh ? '待澄清问题（可稍后处理）' : 'Pending question (can wait)'}</summary>
          <blockquote>{question.snapshot!.receipt.source.text}</blockquote><p>{question.snapshot!.semantic!.intake.question}</p>
          <label>{zh ? '补充回答' : 'Clarification answer'}<textarea value={answer} disabled={busy} onChange={e => setAnswer(e.target.value)} /></label>
          <button disabled={busy || !answer.trim()} onClick={() => void action(false)}>{zh ? '保存回答' : 'Save answer'}</button>
          <button disabled={busy} onClick={() => void action(true)}>{zh ? '跳过，保留未知' : 'Skip; keep unknown'}</button>
          <button disabled={busy} onClick={() => setLater(true)}>{zh ? '稍后处理' : 'Later'}</button>
        </details></>
      : <p role="status">{activeQuestion ? (zh ? '本条表达有待澄清的理解，可在上方回答或跳过。' : 'This expression has an optional question above; you may answer or skip it.')
        : pending ? (zh ? '分析尚未完成。' : 'Analysis has not finished.')
        : unavailable ? (zh ? '部分分析暂时不可用；不能据此判断无须澄清。' : 'Some analysis is unavailable; this does not establish that no clarification is needed.')
        : deferred ? (zh ? '部分理解仍保留不确定性，目前不需要你补充。' : 'Some readings remain uncertain; no clarification is requested now.')
        : runs.some(r => r.snapshot?.semantic?.semanticUnderstandingAvailable) ? (zh ? '当前没有需要澄清的问题。' : 'There are no pending clarification questions.')
        : (zh ? '目前没有可显示的澄清状态；原话仍在我的记录里。' : 'No clarification status is available yet. Your words remain in My records.')}</p>}
    {status && <p role="status">{status}</p>}
    {(status || waiting.length > 0) && <button onClick={onReview}>{zh ? '到我的空间复核' : 'Review in my space'}</button>}
    <button disabled={busy} className="text-button" onClick={() => void refresh()}>{zh ? '刷新理解状态' : 'Refresh understanding status'}</button>
  </section>;
}
