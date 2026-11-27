import { useCallback, useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { currentPropositionVersions, nativeSelfModelStore, selfModelProposalEligibility, type PropositionEvidence, type PropositionVersion, type RevisionType, type SelfModelOperation, type SelfModelStore, type SelfModelWorkspace } from '../app/self_model';
import { latestCandidateVersions, nativeCandidateStore, type CandidateStore, type CandidateWorkspace } from '../app/durable_candidate';
import { selfModelCopy } from './self_model_copy';
import './self_model_review.css';
import { BetaFeedback } from './BetaFeedback';
import { presentVoice } from '../app/voice_interaction';

export function SelfModelReview({ locale, focusVersionId, inspectOnly = false, onReviewSource, store = nativeSelfModelStore, candidateStore = nativeCandidateStore }: {
  locale: Locale; focusVersionId?: string; inspectOnly?: boolean; onReviewSource?: (id: string) => void;
  store?: SelfModelStore; candidateStore?: CandidateStore;
}) {
  const c = selfModelCopy[locale], [doc, setDoc] = useState<SelfModelWorkspace>(), [candidates, setCandidates] = useState<CandidateWorkspace>();
  const zh = locale === 'zh-CN';
  const [busy, setBusy] = useState(false), [error, setError] = useState(false), [editing, setEditing] = useState<string>(), [editText, setEditText] = useState('');
  const [direct, setDirect] = useState<PropositionVersion>(), [kind, setKind] = useState<RevisionType>('CORRECT'), [scope, setScope] = useState(''), [from, setFrom] = useState(''), [through, setThrough] = useState('');
  const [deleting, setDeleting] = useState<string>();
  const [receipt,setReceipt] = useState('');
  const mounted = useRef(false), generation = useRef(0);
  const focusTarget = useRef<HTMLElement>(null);
  const focusedVersion = useRef<string | undefined>(undefined);
  useEffect(() => {
    if (focusVersionId && focusTarget.current && focusedVersion.current !== focusVersionId) {
      const history = focusTarget.current.closest('details');
      if (history) history.open = true;
      focusTarget.current.focus();
      focusedVersion.current = focusVersionId;
    }
  }, [doc, focusVersionId]);
  const cancelPending = useCallback(() => { generation.current++; }, []);
  const clear = useCallback(() => { setDirect(undefined); setEditing(undefined); setEditText(''); setDeleting(undefined); }, []);
  const reload = useCallback(async () => {
    const ticket = ++generation.current; setDoc(undefined); setCandidates(undefined); setBusy(true); clear(); setReceipt('');
    try {
      // Candidate load reconciles raw/correction dependencies before Self Model projection.
      const cr = inspectOnly ? undefined : await candidateStore.load(); const next = await store.load();
      if (mounted.current && ticket === generation.current) { setCandidates(cr); setDoc(next); setError(false); }
    } catch { if (mounted.current && ticket === generation.current) setError(true); }
    finally { if (mounted.current && ticket === generation.current) setBusy(false); }
  }, [candidateStore, store, clear, inspectOnly]);
  useEffect(() => {
    mounted.current = true; void Promise.resolve().then(() => { if (mounted.current) void reload(); });
    const focus = () => void reload(); window.addEventListener('focus', focus);
    window.addEventListener('nous-data-changed',focus); window.addEventListener('nous-candidate-changed',focus);
    return () => { mounted.current = false; cancelPending(); window.removeEventListener('focus', focus); window.removeEventListener('nous-data-changed',focus); window.removeEventListener('nous-candidate-changed',focus); };
  }, [reload, cancelPending]);
  async function commit(operation: SelfModelOperation) {
    if (!doc || busy) return; const ticket = ++generation.current; setBusy(true); setReceipt('');
    try { const next = await store.apply(doc.revision, operation); if (mounted.current && ticket === generation.current) { setDoc(next); clear(); setError(false); if(operation.type==='decide'&&['AUTHORIZE','EDIT_AND_AUTHORIZE'].includes(operation.action))setReceipt(presentVoice({type:'SELF_MODEL_REVISION_AUTHORIZED',transaction:'COMMITTED'},locale).text??''); } window.dispatchEvent(new Event(operation.type === 'deleteAuthoredSource' ? 'nous-data-changed' : 'nous-model-changed')); }
    catch { if (mounted.current && ticket === generation.current) { setDoc(undefined); setCandidates(undefined); clear(); setError(true); } }
    finally { if (mounted.current && ticket === generation.current) setBusy(false); }
  }
  function evidence(es: PropositionEvidence[]) { return <ul>{es.map(e => <li key={`${e.sourceId}:${e.role}`}>
    <small>{e.reportedDate ? `${zh ? '报告的经历日期' : 'Reported experience date'} ${e.reportedDate}` :
      zh ? '经历日期未明确' : 'Experience date unspecified'}</small>
    <p>{e.excerpt ?? c.removed}{!e.valid ? ` (${c.review})` : ''}</p>
    {onReviewSource && e.valid && e.excerpt && <button onClick={() => onReviewSource(e.sourceId)}>{zh ? '查看原始记录' : 'Open original record'}</button>}
  </li>)}</ul>; }
  function summary(v: PropositionVersion) { return <>
    <h3>{v.statement ?? c.removed}</h3><p>{c.scope} · {v.scope === 'CONTEXT_OF_SURVIVING_CITED_EXPERIENCES' ? c.survivingScope : v.scope}</p>
    <p>{zh ? '适用时段' : 'Scope dates'} · {v.temporalScope.from} — {v.temporalScope.through}</p>
    <p>{c.statuses[v.lifecycleStatus as keyof typeof c.statuses]}</p>
    <details><summary>{c.why}</summary>{evidence(v.evidence.filter(e => e.role === 'SUPPORTING'))}{v.authoredSourceRefs.length > 0 && <><h4>{c.authored}</h4>{doc?.authoredSources.filter(s => v.authoredSourceRefs.includes(s.id)).map(s => <p key={s.id}>{s.text ?? c.removed} · {new Date(s.timestamp).toLocaleString(locale)}</p>)}</>}{v.evidence.some(e => e.role !== 'SUPPORTING') && <><h4>{c.limits}</h4>{evidence(v.evidence.filter(e => e.role !== 'SUPPORTING'))}</>}{v.authoredSourceRefs.length > 0 && <p>{c.authoredLimit}</p>}</details>
  </>; }
  function entry(v: PropositionVersion) { return <article key={v.versionId} className="self-model__entry" data-status={v.lifecycleStatus}
    ref={v.versionId === focusVersionId ? focusTarget : undefined}
    tabIndex={v.versionId === focusVersionId ? -1 : undefined}>
    {summary(v)}
    <details><summary>{c.history}</summary>{doc?.versions.filter(x => x.entryId === v.entryId).map(x => <section key={x.versionId}><p>v{x.version} · {x.statement ?? c.removed} · {x.temporalScope.from} — {x.temporalScope.through}</p><p>{c.statuses[x.lifecycleStatus as keyof typeof c.statuses]}</p><p>{new Date(x.createdAt).toLocaleString(locale)}</p>{doc.authorizations.filter(a => a.resultingVersionId === x.versionId).map(a => <p key={a.id}>{c.authorizationActions[a.action]} · {new Date(a.timestamp).toLocaleString(locale)}{a.userAuthoredText ? ` · ${a.userAuthoredText}` : ''}</p>)}</section>)}</details>
    {current.some(x => x.versionId === v.versionId) && <button disabled={busy} onClick={() => { setDirect(v); setKind('CORRECT'); setScope(v.scope); setFrom(v.temporalScope.from); setThrough(v.temporalScope.through); setEditText(''); setEditing(undefined); }}>{c.correct}</button>}
    {current.some(x => x.versionId === v.versionId) && v.authoredSourceRefs.filter(id => doc?.authoredSources.some(s => s.id === id && s.text !== null)).map(id => <div key={id}><button disabled={busy} onClick={() => setDeleting(id)}>{c.deleteDescription}</button>{deleting === id && <button disabled={busy} onClick={() => void commit({ type: 'deleteAuthoredSource', sourceId: id })}>{c.confirmDelete}</button>}</div>)}
  </article>; }
  if (inspectOnly) {
    const selected = doc?.versions.find(v => v.versionId === focusVersionId);
    const authorization = selected && doc?.authorizations.find(a => a.id === selected.authorizationId);
    return <section className="self-model" aria-busy={busy}>
      {selected ? <article className="self-model__entry" data-status={selected.lifecycleStatus} ref={focusTarget} tabIndex={-1}>
        {summary(selected)}
        {authorization && <p>{c.authorizationActions[authorization.action]} · {new Date(authorization.timestamp).toLocaleString(locale)}</p>}
      </article> : doc && <p>{zh ? '此版本已不可用。' : 'This version is no longer available.'}</p>}
      {busy && <p role="status">{c.loading}</p>}
      {error && <p role="alert">{c.error} <button onClick={() => void reload()}>{c.refresh}</button></p>}
    </section>;
  }
  const current = doc ? currentPropositionVersions(doc) : [], pending = doc?.proposals.filter(p => p.status === 'PENDING') ?? [];
  const available = candidates ? latestCandidateVersions(candidates).filter(v => selfModelProposalEligibility(candidates, v) && !doc?.proposals.some(p => p.candidateId === v.candidateId && p.candidateVersion === v.version && p.status !== 'INVALIDATED')) : [];
  return <section className="self-model" aria-busy={busy}><h1>{c.title}</h1><p>{c.intro}</p><button disabled={busy} onClick={() => void reload()}>{c.refresh}</button>
    {busy && <p role="status">{c.loading}</p>}{error && <p role="alert">{c.error}</p>}{receipt&&<p className="self-model__receipt" role="status">{receipt}</p>}
    {doc && <>
      {current.some(v=>v.lifecycleStatus==='ACTIVE')?<section id="self-ACTIVE"><h2>{c.now}</h2>{current.filter(v=>v.lifecycleStatus==='ACTIVE').map(entry)}</section>:<p>{c.empty}</p>}
      {current.some(v=>v.lifecycleStatus==='REVIEW_REQUIRED')&&<section id="self-REVIEW_REQUIRED"><h2>{c.review}</h2>{current.filter(v=>v.lifecycleStatus==='REVIEW_REQUIRED').map(entry)}</section>}
      {doc.versions.some(v=>!['ACTIVE','REVIEW_REQUIRED'].includes(v.lifecycleStatus))&&<details><summary>{c.past}</summary>{doc.versions.filter(v=>!['ACTIVE','REVIEW_REQUIRED'].includes(v.lifecycleStatus)).map(entry)}</details>}
      <section><h2>{c.proposals}</h2>{!pending.length && <p>{c.noProposals}</p>}{pending.map(p => <article key={p.id} className="self-model__proposal">
        <h3>{c.statement}</h3><p>{p.statement ? presentVoice({type:'SELF_MODEL_REVISION_PROPOSAL',statement:p.statement},locale).text : c.removed}</p><p>{c.scope}: {p.scope}</p><p>{c.time}: {p.temporalScope.from} — {p.temporalScope.through}</p><p>{c.change}: {c.types[p.revisionType]}</p>
        {p.targetEntryId && <p>{c.previous}: {current.find(v => v.entryId === p.targetEntryId)?.statement ?? c.removed}</p>}
        <h4>{c.why}</h4>{evidence(p.evidence.filter(e => e.role === 'SUPPORTING'))}{p.evidence.some(e => e.role !== 'SUPPORTING') && <><h4>{c.limits}</h4>{evidence(p.evidence.filter(e => e.role !== 'SUPPORTING'))}</>}<p>{p.assessment.startsWith('USER_AUTHORED') ? c.authoredLimit : c.changeLimit}</p><p>{c.boundary}</p>
        <BetaFeedback locale={locale} revisionId={p.id}/>
        {editing === p.id && <label>{c.edit}<textarea value={editText} onChange={e => setEditText(e.target.value)} /></label>}
        <div className="self-model__actions"><button disabled={busy} onClick={() => void commit({ type: 'decide', proposalId: p.id, proposalVersion: p.version, action: 'AUTHORIZE' })}>{c.authorize}</button>
        <button disabled={busy || (editing === p.id && !editText.trim())} onClick={() => { if (editing === p.id) void commit({ type: 'decide', proposalId: p.id, proposalVersion: p.version, action: 'EDIT_AND_AUTHORIZE', editedText: editText }); else { setEditing(p.id); setEditText(''); setDirect(undefined); } }}>{c.editAuthorize}</button>
        <button disabled={busy} onClick={() => void commit({ type: 'decide', proposalId: p.id, proposalVersion: p.version, action: 'REJECT_REVISION' })}>{c.reject}</button>
        <button disabled={busy} onClick={() => void commit({ type: 'decide', proposalId: p.id, proposalVersion: p.version, action: 'DEFER_REVISION' })}>{c.defer}</button></div>
      </article>)}</section>
      {available.length > 0 && <section><h2>{c.eligible}</h2>{available.map(v => <div key={v.candidateId}><p>{v.content?.statement}</p><button disabled={busy} onClick={() => void commit({ type: 'proposeCandidate', candidateId: v.candidateId, candidateVersion: v.version, revisionType: 'ADD' })}>{c.propose}</button></div>)}</section>}
      <details><summary>{c.proposalHistory}</summary>{doc.proposals.filter(p => p.status !== 'PENDING').map(p => <section key={p.id}><p>{p.statement ?? c.removed}</p><p>{p.status === 'DEFERRED' ? c.deferred : p.status === 'REJECTED' ? c.rejected : p.status === 'AUTHORIZED' ? c.accepted : c.invalid}</p>{doc.authorizations.filter(a => a.proposalId === p.id).map(a => <p key={a.id}>{c.authorizationActions[a.action]} · {new Date(a.timestamp).toLocaleString(locale)}</p>)}{p.status === 'DEFERRED' && <button disabled={busy} onClick={() => void commit({ type: 'resumeProposal', proposalId: p.id, proposalVersion: p.version })}>{c.resume}</button>}</section>)}</details>
      {direct && <form onSubmit={e => { e.preventDefault(); void commit({ type: 'proposeDirect', entryId: direct.entryId, entryVersion: direct.version, revisionType: kind, statement: editText, scope, temporalScope: { from, through } }); }}>
        <h2>{c.directTitle}</h2><p>{c.directHelp}</p><label>{c.change}<select value={kind} onChange={e => setKind(e.target.value as RevisionType)}>{(['CORRECT', 'NARROW', 'SUPERSEDE', 'RETIRE'] as const).map(t => <option key={t} value={t}>{c.types[t]}</option>)}</select></label>
        <label>{c.edit}<textarea required value={editText} onChange={e => setEditText(e.target.value)} /></label><label>{c.scope}<input required value={scope} onChange={e => setScope(e.target.value)} /></label>
        <label>{c.from}<input required type="date" value={from} onChange={e => setFrom(e.target.value)} /></label><label>{c.through}<input required type="date" value={through} onChange={e => setThrough(e.target.value)} /></label>
        <button disabled={busy || !editText.trim()}>{c.directSave}</button>
      </form>}
    </>}
  </section>;
}
