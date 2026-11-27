import type { BetaRun } from './beta_loop';
import { canReviewCandidate, evidenceForCandidate, latestCandidateVersions, type CandidateWorkspace } from './durable_candidate';
import type { RawUserTurn } from './raw_user_turn';
import { currentPropositionVersions, type SelfModelWorkspace } from './self_model';

type StoredMonth = `${number}-${number}`;
export type TimePeriod = 'week' | 'month' | StoredMonth;

export function periodStart(period: 'week' | 'month', now = new Date()): number {
  const start = new Date(now.getFullYear(), now.getMonth(), period === 'month' ? 1 : now.getDate());
  if (period === 'week') start.setDate(start.getDate() - (start.getDay() + 6) % 7);
  return start.getTime();
}

function monthKey(timestamp: number): StoredMonth {
  const local = new Date(timestamp);
  return `${local.getFullYear()}-${local.getMonth() + 1}`;
}

export function monthStart(period: StoredMonth): Date {
  const [year, month] = period.split('-').map(Number);
  return new Date(year, month - 1, 1);
}

const correctionTypes = new Set(['SELF_MODEL_CORRECTION_EVENT', 'DEPENDENCY_CORRECTION', 'SOURCE_DELETED_EVIDENCE_RECOMPUTED']);

export function temporalPerspective(
  turns: RawUserTurn[], model: SelfModelWorkspace, candidates: CandidateWorkspace, runs: BetaRun[],
  excludedIds: string[], period: TimePeriod, allowOptional: boolean, now = new Date(),
) {
  const isRecent = period === 'week' || period === 'month';
  const inPeriod = (timestamp: number) => timestamp <= now.getTime() && (isRecent
    ? timestamp >= periodStart(period, now)
    : monthKey(timestamp) === period);
  const excluded = new Set(excludedIds);
  const records = turns.filter(t => !excluded.has(t.id));
  const recordsById = new Set(records.map(t => t.id));
  const selected = records.filter(t => inPeriod(t.submittedAtMs)).sort((a, b) => b.submittedAtMs - a.submittedAtMs);
  const selectedIds = new Set(selected.map(t => t.id));
  const receipts = new Map(model.authorizations
    .filter(a => a.action === 'AUTHORIZE' || a.action === 'EDIT_AND_AUTHORIZE')
    .map(a => [a.id, a]));
  const proposals = new Map(model.proposals.map(p => [p.id, p]));
  const versions = model.versions.flatMap(version => {
    const receipt = receipts.get(version.authorizationId);
    if (!receipt || receipt.resultingVersionId !== version.versionId) return [];
    const proposal = proposals.get(receipt.proposalId);
    return [{ version, authorizedAt: receipt.timestamp, revisionType: proposal && proposal.version === receipt.proposalVersion ? proposal.revisionType : undefined }];
  });
  const authorizedVersionIds = new Set(versions.map(v => v.version.versionId));
  const current = currentPropositionVersions(model).filter(v => v.lifecycleStatus === 'ACTIVE' &&
    v.statement && authorizedVersionIds.has(v.versionId) && v.evidence.some(e => e.valid && selectedIds.has(e.sourceId)));
  const revisions = versions.filter(v => inPeriod(v.authorizedAt)).sort((a, b) => b.authorizedAt - a.authorizedAt);
  const corrections = model.events.filter(e => correctionTypes.has(e.eventType));
  const changes = corrections.filter(e => inPeriod(e.timestamp)).sort((a, b) => b.timestamp - a.timestamp);

  const validNodes = new Set(candidates.nodes.filter(n => n.validity === 'CURRENT').map(n => n.id));
  const liveInterpretations = allowOptional ? latestCandidateVersions(candidates).filter(v => {
    if (!canReviewCandidate(v) || !v.content ||
        !validNodes.has(v.nodeId) || !validNodes.has(v.content.reasoningProposalId)) return false;
    const sources = evidenceForCandidate(candidates, v);
    return !!sources?.entries.length && validNodes.has(sources.id) && sources.entries.every(e =>
      recordsById.has(e.source.sourceId) && validNodes.has(e.source.semanticNodeId));
  }) : [];
  const interpretations = liveInterpretations.filter(v => inPeriod(v.createdAt)).sort((a, b) => b.createdAt - a.createdAt);
  const liveProposals = allowOptional ? model.proposals.filter(p => p.status === 'PENDING' && p.statement) : [];
  const pending = liveProposals.filter(p => inPeriod(p.createdAt));
  const latestRuns = new Map<string, BetaRun>();
  if (allowOptional) {
    for (const run of runs) {
      if (run.sourceId && selectedIds.has(run.sourceId) && run.updatedAt > (latestRuns.get(run.sourceId)?.updatedAt ?? -1)) {
        latestRuns.set(run.sourceId, run);
      }
    }
  }
  const questions = [...latestRuns].flatMap(([id, run]) =>
    run.state === 'CLARIFICATION_REQUIRED' && run.snapshot?.semantic?.intake.question ? [id] : []);
  const failures = [...latestRuns.values()].filter(r => r.state === 'FAILED_NON_FATAL').length;
  const olderMonths = [...new Set([...records.map(t => t.submittedAtMs), ...versions.map(v => v.authorizedAt),
    ...corrections.map(e => e.timestamp), ...liveInterpretations.map(v => v.createdAt), ...liveProposals.map(p => p.createdAt)]
    .filter(timestamp => timestamp < periodStart('month', now))
    .map(monthKey))]
    .sort((a, b) => Number(monthStart(b)) - Number(monthStart(a)));
  return { records: selected, revisions, authorizedVersionIds, current, changes, interpretations, pending, questions, failures, olderMonths };
}
