import { invoke } from '@tauri-apps/api/core';
import { revisionProposalEligibility, type CandidateVersion, type CandidateWorkspace } from './durable_candidate';
export interface TemporalScope { from: string; through: string }
export type RevisionType = 'ADD' | 'NARROW' | 'SUPERSEDE' | 'RETIRE' | 'CORRECT';
export type RevisionAction = 'AUTHORIZE' | 'EDIT_AND_AUTHORIZE' | 'REJECT_REVISION' | 'DEFER_REVISION';
export interface PropositionEvidence {
  sourceId: string; origin: string; episodeId: string; reportedDate: string; excerpt: string | null;
  semanticNodeId: string; rawNodeId: string; role: string; context: string; valid: boolean;
}
export interface RevisionProposal {
  id: string; version: number; revisionType: RevisionType; statement: string | null; scope: string;
  temporalScope: TemporalScope; assessment: string; status: string; candidateId: string | null;
  candidateVersion: number | null; targetEntryId: string | null; targetVersion: number | null;
  evidence: PropositionEvidence[]; unknowns: string[]; dependencyRefs: string[]; authoredSourceRefs: string[]; createdAt: number;
}
export interface PropositionVersion {
  entryId: string; versionId: string; version: number; statement: string | null; scope: string;
  temporalScope: TemporalScope; epistemicStatus: string; lifecycleStatus: string;
  evidence: PropositionEvidence[]; sourceCandidateRefs: string[]; authorizationId: string;
  createdAt: number; updatedAt: number; supersedes: string | null; supersededBy: string | null;
  relatedEntries: string[]; dependencyRefs: string[]; authoredSourceRefs: string[];
}
export interface SelfModelWorkspace {
  format: 'SM-v1'; revision: number; proposals: RevisionProposal[]; versions: PropositionVersion[];
  authorizations: { id: string; proposalId: string; proposalVersion: number; action: RevisionAction; timestamp: number;
    userAuthoredText: string | null; authoredSourceId: string | null; resultingVersionId: string | null; independentEvidence: false }[];
  authoredSources: { id: string; origin: 'USER_AUTHORED_SELF_DESCRIPTION'; text: string | null; timestamp: number }[];
  events: { id: string; eventType: string; timestamp: number; entryIds: string[]; sourceId: string | null; details: string | null; resultingState: string }[];
  relations: { from: string; to: string; kind: string; authorizationId: string }[];
}
export type SelfModelOperation =
  | { type: 'proposeSynthesis'; componentVersionIds: string[] }
  | { type: 'resumeProposal'; proposalId: string; proposalVersion: number }
  | { type: 'deleteAuthoredSource'; sourceId: string }
  | { type: 'proposeCandidate'; candidateId: string; candidateVersion: number; revisionType: RevisionType; targetEntryId?: string }
  | { type: 'proposeDirect'; entryId: string; entryVersion: number; revisionType: RevisionType; statement: string; scope: string; temporalScope: TemporalScope }
  | { type: 'decide'; proposalId: string; proposalVersion: number; action: RevisionAction; editedText?: string };
export interface SelfModelStore { load(): Promise<SelfModelWorkspace>; apply(revision: number, operation: SelfModelOperation): Promise<SelfModelWorkspace> }
export const nativeSelfModelStore: SelfModelStore = {
  load: () => invoke('load_self_model_workspace'),
  apply: (expectedRevision, operation) => invoke('apply_self_model_operation', { request: { expectedRevision, operation } }),
};
export function currentPropositionVersions(doc: SelfModelWorkspace): PropositionVersion[] {
  const latest = new Map<string, PropositionVersion>();
  for (const version of doc.versions) if (version.version > (latest.get(version.entryId)?.version ?? 0)) latest.set(version.entryId, version);
  return [...latest.values()].sort((a, b) => b.updatedAt - a.updatedAt);
}
// Future reasoning may inspect this context; never pass it to raw-evidence enumeration.
export function selfModelContext(doc: SelfModelWorkspace) {
  return currentPropositionVersions(doc).filter(v => v.lifecycleStatus === 'ACTIVE').map(v => ({
    authority: 'SELF_MODEL_CONTEXT' as const, independentEvidence: false as const, entryId: v.entryId, versionId: v.versionId,
    statement: v.statement, scope: v.scope, temporalScope: v.temporalScope,
  }));
}
/** Preview only; the native operation independently verifies every eligibility rule. */
export function selfModelProposalEligibility(doc: CandidateWorkspace, v: CandidateVersion): boolean {
  const eligibility = revisionProposalEligibility(doc, v);
  if (!eligibility.eligible || v.content?.contextDifferences.length) return false;
  const set = eligibility.proposal.evidenceSummary;
  const current = set.entries.find(e => e.source.sourceId === set.currentSourceId);
  if (!current?.source.items.some(i => ['reflection', 'thought', 'decision', 'reason', 'explicitBelief', 'opinion', 'value'].includes(i.kind))) return false;
  return set.entries.every(e => {
    const date = e.source.reportedTime;
    if (!date || !/^\d{4}-\d{2}-\d{2}$/.test(date.isoDate) || !date.excerpt.includes(date.isoDate) || !e.source.raw.text.includes(date.excerpt)) return false;
    const value = new Date(`${date.isoDate}T00:00:00Z`);
    return Number.isFinite(value.getTime()) && value.toISOString().slice(0, 10) === date.isoDate;
  });
}
