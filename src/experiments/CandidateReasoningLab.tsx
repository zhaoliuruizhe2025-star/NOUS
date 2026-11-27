import { useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import type { Connection, EvidenceSet, PipelineResult, ReasoningProposal, ReviewAction } from '../app/candidate_reasoning_contract';
import { reviewFoundationCandidate } from '../app/candidate_reasoning_intake';
import { architectureFixtures, demonstrateInvalidation, runArchitectureFixture } from './candidate_reasoning_fixtures';
import { candidateReasoningCopy } from './candidate_reasoning_copy';
import './candidate_reasoning_lab.css';

type Run = Awaited<ReturnType<typeof runArchitectureFixture>>;
const actions: ReviewAction[] = ['ACCEPT', 'PARTIALLY_ACCEPT', 'REJECT', 'CORRECT', 'DEFER'];
function FixturePanel({ fixtureId, locale }: { fixtureId: string; locale: Locale }) {
  const f = architectureFixtures.find(item => item.id === fixtureId)!;
  const copy = candidateReasoningCopy[locale];
  const displayLimit = (text: string) => {
    const [key, ...source] = text.split(':');
    const label = copy.limits[key as keyof typeof copy.limits];
    return label ? `${label}${source.length ? ` (${source.join(':')})` : ''}` : text;
  };
  const [run, setRun] = useState<Run>();
  const [result, setResult] = useState<PipelineResult>();
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState('');
  const [error, setError] = useState(false);
  const [, refresh] = useState(0);
  const active = useRef(true);
  useEffect(() => { active.current = true; return () => { active.current = false; }; }, []);
  async function start() {
    setBusy(true); setError(false);
    try { const next = await runArchitectureFixture(f); if (active.current) { setRun(next); setResult(next.receipt.result); } }
    catch { if (active.current) setError(true); }
    finally { if (active.current) setBusy(false); }
  }
  async function review(action: ReviewAction) {
    if (!run || !result?.candidateId) return;
    setBusy(true); setError(false);
    try { await reviewFoundationCandidate(run.session, result.candidateId, action, note, run.ports); if (active.current) refresh(n => n + 1); }
    catch { if (active.current) setError(true); }
    finally { if (active.current) setBusy(false); }
  }
  async function invalidate() {
    if (!run) return;
    setBusy(true);
    try { const next = await demonstrateInvalidation(f, run); if (active.current) { setResult({ ...next, candidateId: result?.candidateId }); refresh(n => n + 1); } }
    catch { if (active.current) setError(true); }
    finally { if (active.current) setBusy(false); }
  }
  const graph = run?.session.graph;
  const candidateCurrent = !!result?.candidateId && graph?.get(result.candidateId)?.validity === 'CURRENT';
  const candidate = candidateCurrent ? run!.session.candidate(result!.candidateId!) : undefined;
  const evidence = result?.evidenceSetId && graph?.get(result.evidenceSetId)?.validity === 'CURRENT' ? graph.read<EvidenceSet>(result.evidenceSetId, 'EVIDENCE_SET') : undefined;
  const reasoning = result?.reasoningProposalId && graph?.get(result.reasoningProposalId)?.validity === 'CURRENT' ? graph.read<ReasoningProposal>(result.reasoningProposalId, 'REASONING_PROPOSAL') : undefined;
  return <section className="reasoning-lab-panel">
    <h2>{f.label[locale]}</h2>
    <h3>{copy.current}</h3><p>{f.current.raw.text}</p>
    <h3>{copy.history}</h3>{f.history.filter(s => !run || run.store.has(s.raw.id)).map(s => <section key={s.raw.id}><small>{s.raw.id} · {s.reportedTime?.isoDate} · USER_VOLUNTEERED</small><p>{s.raw.text}</p></section>)}
    <button type="button" className="primary-button" disabled={busy || !!run} onClick={start}>{copy.run}</button>
    {run && <p role="status">{copy.saved}</p>}
    {error && <p role="alert">{copy.failed}</p>}
    {result && <p>{copy.statuses[result.outcome]}</p>}
    {evidence && <>
      <h3>{copy.semantic}</h3><p>CONTROLLED_ENGINEERING_FIXTURE_NOT_LLM · UNCONFIRMED</p>
      <h3>{copy.connections}</h3>{result!.connections.map(id => {
        const c = graph!.read<Connection>(id, 'CONNECTION');
        return <section key={id}><small>{c.historicalSourceId} · {c.source.reportedTime?.isoDate ?? 'UNKNOWN_TIME'} · {c.aspect} · POTENTIALLY_RELEVANT_HISTORY</small><p>{c.whyRelevant}</p></section>;
      })}
      <h3>{copy.evidence}</h3>{evidence.entries.map(e => <section key={e.source.sourceId}>
        <h4>{copy.roles[e.role]} · {e.source.sourceId}</h4><p>{e.rationale}</p>
        <blockquote>{e.source.raw.text}</blockquote><small>{e.source.origin} · {e.source.reportedTime?.isoDate ?? 'UNKNOWN_TIME'} · {e.context}</small>
        {e.source.items.map(item => <p key={item.id}>{item.meaning} · {item.perspective} / {item.modality}</p>)}
      </section>)}
    </>}
    {reasoning && <><h3>{copy.reasoning}</h3><ul>{reasoning.steps.map(s => <li key={s.rule}>{copy.rules[s.rule as keyof typeof copy.rules]} ({s.evidenceSourceIds.join(', ') || '∅'})</li>)}</ul><h4>{copy.unknowns}</h4><ul>{reasoning.unknowns.map((u, i) => <li key={i}>{displayLimit(u)}</li>)}</ul><h4>{copy.alternatives}</h4><ul>{reasoning.alternatives.map(a => <li key={a}>{displayLimit(a)}</li>)}</ul></>}
    {candidate && <section aria-label={copy.possible}>
      <h2>{copy.possible}</h2><p>{copy.statement}</p><blockquote>{candidate.statement}</blockquote>
      <p>{copy.scope}: {candidate.scope.context}</p><p>{copy.ceiling}</p><p>{candidate.userReviewStatus}</p>
      <h3>{copy.review}</h3><p>{copy.reviewNotice}</p>
      <label>{copy.note}<textarea value={note} onChange={e => setNote(e.target.value)} /></label>
      <div className="reasoning-lab-actions">{actions.map(action => <button key={action} className="secondary-button" type="button" disabled={busy || (action === 'CORRECT' && !note.trim())} onClick={() => review(action)}>{copy.actions[action]}</button>)}</div>
    </section>}
    {result?.candidateId && !candidateCurrent && <p role="status">{copy.stale}</p>}
    {run && f.invalidation && candidateCurrent && <button type="button" className="secondary-button" disabled={busy} onClick={invalidate}>{copy.invalidation}</button>}
    {graph && <details><summary>{copy.graph}</summary><pre>{JSON.stringify(graph.list(), null, 2)}</pre></details>}
  </section>;
}
export function CandidateReasoningLab() {
  const [locale, setLocale] = useState<Locale>('zh-CN');
  const [fixtureId, setFixtureId] = useState(architectureFixtures[0].id);
  const copy = candidateReasoningCopy[locale];
  return <main className="reasoning-lab"><h1>{copy.title}</h1><p className="reasoning-lab-notice">{copy.notice}</p>
    <label>Language / 语言 <select value={locale} onChange={e => setLocale(e.target.value as Locale)}><option value="zh-CN">简体中文</option><option value="en">English</option></select></label>
    <label>{copy.fixture}<select value={fixtureId} onChange={e => setFixtureId(e.target.value)}>{architectureFixtures.map(f => <option key={f.id} value={f.id}>{f.label[locale]}</option>)}</select></label>
    <FixturePanel key={fixtureId} fixtureId={fixtureId} locale={locale} />
  </main>;
}
