import { useCallback, useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { canReviewCandidate, displayedCandidateState, evidenceForCandidate, latestCandidateVersions, nativeCandidateStore, type CandidateOperation, type CandidateStore, type CandidateVersion, type CandidateWorkspace } from '../app/durable_candidate';
import { durableCandidateCopy } from './durable_candidate_copy';
import './durable_candidate_review.css';
import { HistoryComparisonExplanation } from './HistoryComparisonExplanation';
import type { HistoryAssessmentBundle } from '../app/history_comparison';
import { BetaFeedback } from './BetaFeedback';
import { presentVoice } from '../app/voice_interaction';

export function DurableCandidateReview({ locale, store = nativeCandidateStore }: { locale: Locale; store?: CandidateStore }) {
  const copy = durableCandidateCopy[locale], [doc, setDoc] = useState<CandidateWorkspace>(), [error, setError] = useState(false), [busy, setBusy] = useState(false);
  const [form, setForm] = useState<{ candidateId: string; action: 'PARTIALLY_ACCEPT' | 'CORRECT' }>();
  const [details, setDetails] = useState(''), [retained, setRetained] = useState(''), [changed, setChanged] = useState(''), [target, setTarget] = useState('');
  const [receipt,setReceipt] = useState('');
  const generation = useRef(0), mounted = useRef(false);
  const cancelPending = useCallback(() => { generation.current++; }, []);
  const resetForm = useCallback(() => { setForm(undefined); setDetails(''); setRetained(''); setChanged(''); setTarget(''); }, []);
  const reload = useCallback(async () => {
    const ticket = ++generation.current;
    setBusy(true); resetForm(); setDoc(undefined); setReceipt('');
    try { const next = await store.load(); if (mounted.current && ticket === generation.current) { setDoc(next); setError(false); } }
    catch { if (mounted.current && ticket === generation.current) setError(true); }
    finally { if (mounted.current && ticket === generation.current) setBusy(false); }
  }, [store, resetForm]);
  useEffect(() => {
    mounted.current = true;
    void Promise.resolve().then(() => { if (mounted.current) void reload(); });
    const refresh = () => void reload();
    const events = ['focus', 'nous-data-changed'];
    const discoveryPublished = () => {
      const ticket = generation.current;
      void store.load().then(next => {
        if (mounted.current && generation.current === ticket) {
          setDoc(current => !current || next.revision > current.revision ? next : current);
        }
      }).catch(() => { /* A manual reload is still available. */ });
    };
    events.forEach(event => window.addEventListener(event, refresh));
    window.addEventListener('nous-discovery-published', discoveryPublished);
    return () => {
      mounted.current = false;
      cancelPending();
      events.forEach(event => window.removeEventListener(event, refresh));
      window.removeEventListener('nous-discovery-published', discoveryPublished);
    };
  }, [reload, cancelPending, store]);
  async function commit(operation: CandidateOperation) {
    if (!doc || busy) return;
    const ticket = ++generation.current; setBusy(true); setReceipt('');
    try { const next = await store.apply(doc.revision, operation); window.dispatchEvent(new Event('nous-candidate-changed')); if (mounted.current && generation.current === ticket) { setDoc(next); resetForm(); setError(false); if(operation.type==='review'&&operation.action==='CORRECT')setReceipt(presentVoice({type:'CORRECTION_ACCEPTED',transaction:'COMMITTED'},locale).text??''); } }
    catch { if (mounted.current && generation.current === ticket) { setDoc(undefined); resetForm(); setError(true); } }
    finally { if (mounted.current && generation.current === ticket) setBusy(false); }
  }
  function card(v: CandidateVersion) {
    const state = displayedCandidateState(v), evidence = doc && evidenceForCandidate(doc, v), editable = canReviewCandidate(v), activeForm = form?.candidateId === v.candidateId;
    const semanticIds = new Set(evidence?.entries.map(e => e.source.semanticNodeId)), rawNodeIds = new Set(doc?.nodes.filter(n => semanticIds.has(n.id)).flatMap(n => n.dependencies));
    const sourceOptions = doc?.nodes.filter(n => n.validity === 'CURRENT' && (n.kind === 'SEMANTIC_PROPOSAL' && semanticIds.has(n.id) || n.kind === 'RAW_SOURCE' && rawNodeIds.has(n.id))) ?? [];
    const reviews = doc?.reviews.filter(r => r.targetId === v.candidateId || r.affectedNodes.includes(v.nodeId)) ?? [], lastReview = reviews[reviews.length - 1];
    const comparisonBundle = doc?.nodes.find(n => n.kind === 'GROUNDING' && n.validity === 'CURRENT' && evidence && doc.nodes.find(e => e.id === evidence.id)?.dependencies.includes(n.id))?.payload as { historyAssessment?: HistoryAssessmentBundle } | undefined;
    const reviewDetail = (review: NonNullable<typeof lastReview>) => {
      const scope = review.affectedScope as { retained?: string; changed?: string } | undefined;
      return <div key={review.eventId}><p>{new Date(review.timestamp).toLocaleString(locale)}</p>{scope?.retained && <><h3>{copy.kept}</h3><blockquote>{scope.retained}</blockquote></>}{scope?.changed && <><h3>{copy.revised}</h3><blockquote>{scope.changed}</blockquote></>}{review.details && <><h3>{copy.yourWords}</h3><blockquote>{review.details}</blockquote></>}</div>;
    };
    return <article key={v.candidateId} className="durable-candidate" aria-label={locale==='zh-CN'?'待你审核的一条理解':'An understanding to review'}>
      <h2>{locale==='zh-CN'?'待你审核的一条理解':'An understanding to review'}</h2><p className="durable-candidate__state">{copy.states[state as keyof typeof copy.states]}</p>
      {lastReview && <section><h3>{copy.yourReview}</h3>{reviewDetail(lastReview)}{reviews.length > 1 && <details><summary>{copy.previousReviews}</summary>{reviews.slice(0, -1).map(reviewDetail)}</details>}</section>}
      {v.content ? <><blockquote>{presentVoice({type:'CANDIDATE_REVIEW',statement:v.content.statement},locale).text}</blockquote><p>{copy.scope}：{v.content.scope.context}</p>
        <details><summary>{copy.why}</summary>{evidence?.entries.filter(e => e.role === 'SUPPORTING').map(e => <div key={e.source.sourceId}><p>{e.source.reportedTime?.isoDate ?? new Date(e.source.raw.submittedAtMs).toLocaleDateString(locale)}</p><blockquote>{e.source.raw.text}</blockquote></div>)}<HistoryComparisonExplanation bundle={comparisonBundle?.historyAssessment} evidence={evidence} locale={locale}/></details>
        {!!evidence?.entries.some(e => e.role !== 'SUPPORTING') && <details><summary>{copy.different}</summary>{evidence.entries.filter(e => e.role !== 'SUPPORTING').map(e => <div key={e.source.sourceId}><blockquote>{e.source.raw.text}</blockquote></div>)}</details>}
        {!!v.content.unknowns.length && <details><summary>{copy.unknown}</summary><ul>{v.content.unknowns.map((u, i) => <li key={i}>{u}</li>)}</ul></details>}
      </> : <p>{copy.unavailable}</p>}
      {editable && <div className="durable-candidate__actions">
        {(['ACCEPT', 'PARTIALLY_ACCEPT', 'REJECT', 'CORRECT', 'DEFER'] as const).map(action => <button type="button" key={action} disabled={busy} onClick={() => {
          if (action === 'CORRECT' || action === 'PARTIALLY_ACCEPT') { resetForm(); setForm({ candidateId: v.candidateId, action }); }
          else void commit({ type: 'review', candidateId: v.candidateId, version: v.version, action });
        }}>{copy[{ ACCEPT: 'accept', PARTIALLY_ACCEPT: 'partial', REJECT: 'reject', CORRECT: 'correct', DEFER: 'defer' }[action] as 'accept' | 'partial' | 'reject' | 'correct' | 'defer']}</button>)}
      </div>}
      {v.content&&<BetaFeedback locale={locale} candidateId={v.candidateId} version={v.version} onChanged={()=>void reload()}/>}
      {activeForm && <form onSubmit={event => { event.preventDefault(); if (!form) return; void commit({ type: 'review', candidateId: v.candidateId, version: v.version, action: form.action, details, ...(form.action === 'PARTIALLY_ACCEPT' ? { retainedScope: retained, changedInterpretation: changed } : { correctionTarget: target || v.nodeId }) }); }}>
        {form.action === 'PARTIALLY_ACCEPT' ? <><label>{copy.retained}<textarea required value={retained} onChange={e => setRetained(e.target.value)} /></label><label>{copy.changed}<textarea required value={changed} onChange={e => setChanged(e.target.value)} /></label></> : <label>{copy.target}<select value={target} onChange={e => setTarget(e.target.value)}><option value="">{copy.understanding}</option>{sourceOptions.map(n => <option key={n.id} value={n.id}>{n.kind === 'RAW_SOURCE' ? copy.original : copy.interpretation}: {evidence?.entries.find(e => n.id === e.source.semanticNodeId || (n.payload as { raw?: { id: string } })?.raw?.id === e.source.sourceId)?.source.raw.text}</option>)}</select></label>}
        <label>{form.action === 'CORRECT' ? copy.correction : copy.note}<textarea required={form.action === 'CORRECT'} value={details} onChange={e => setDetails(e.target.value)} /></label>
        <button disabled={busy || (form.action === 'CORRECT' ? !details.trim() : !retained.trim() || !changed.trim())}>{copy.save}</button><button type="button" disabled={busy} onClick={resetForm}>{copy.cancel}</button>
      </form>}
    </article>;
  }
  const versions = doc ? latestCandidateVersions(doc) : [], pending = versions.filter(v => v.lifecycle === 'PENDING' && v.validity === 'CURRENT');
  return <section className="durable-review" aria-labelledby="durable-review-title"><h1 id="durable-review-title">{locale==='zh-CN'?'待你审核的理解':'Understandings for your review'}</h1><p>{copy.intro}</p>
    {error && <p role="alert">{copy.failure}</p>}{receipt&&<p role="status">{receipt}</p>}{busy && <p role="status">{copy.loading}</p>}<button className="secondary-button" type="button" disabled={busy} onClick={() => void reload()}>{copy.reload}</button>
    {doc && (versions.length ? <>{pending.map(card)}{versions.length > pending.length && <details><summary>{copy.history}</summary>{versions.filter(v => !pending.includes(v)).map(card)}</details>}</> : <p>{copy.empty}</p>)}
  </section>;
}
