import { invoke } from '@tauri-apps/api/core';
import type { CandidateUnderstanding, EvidenceSet, ReasoningProposal, ReviewAction, Validity } from './candidate_reasoning_contract';
import type { DerivedNode } from './derived_provenance';
import { CandidateReasoningSession } from './candidate_reasoning';
import { saveAndAnalyzeFoundation, type FoundationRequest, type FoundationPorts } from './candidate_reasoning_intake';

export type CandidateLifecycle = 'PENDING' | 'ACCEPTED' | 'PARTIALLY_SUPERSEDED' | 'REJECTED' | 'CORRECTED' | 'DEFERRED';
export interface DurableNode extends Omit<DerivedNode, 'kind'> { kind: DerivedNode['kind'] | 'REVISION_INPUT' }
export interface CandidateVersion {
  candidateId: string; version: number; nodeId: string; content?: CandidateUnderstanding;
  lifecycle: CandidateLifecycle; validity: Validity; createdAt: number; updatedAt: number; revisionInputId?: string;
}
export interface DurableReview {
  eventId: string; targetId: string; candidateVersion: number | null; eventType: ReviewAction | 'USER_CORRECTION_EVENT';
  timestamp: number; resultingState: string; details?: string; affectedScope?: unknown; affectedNodes: string[]; evidenceState: string; independentEvidence: false; evidenceNodeId?: string;
}
export interface CandidateWorkspace { format: 'CR-v1'; revision: number; nodes: DurableNode[]; versions: CandidateVersion[]; reviews: DurableReview[] }
export type CandidateOperation =
  | { type: 'disputeConnection'; nodeId: string; details: string }
  | { type: 'publish'; nodes: DurableNode[]; candidateNodeId: string }
  | { type: 'review'; candidateId: string; version: number; action: ReviewAction; details?: string; retainedScope?: string; changedInterpretation?: string; correctionTarget?: string }
  | { type: 'correctSource'; sourceId: string; details: string };
export interface CandidateStore {
  load(): Promise<CandidateWorkspace>;
  apply(expectedRevision: number, operation: CandidateOperation): Promise<CandidateWorkspace>;
}
export const nativeCandidateStore: CandidateStore = {
  load: () => invoke('load_candidate_workspace'),
  apply: (expectedRevision, operation) => invoke('apply_candidate_operation', { request: { expectedRevision, operation } }),
};
export function latestCandidateVersions(doc: CandidateWorkspace): CandidateVersion[] {
  const latest = new Map<string, CandidateVersion>();
  for (const v of doc.versions) if (!latest.has(v.candidateId) || latest.get(v.candidateId)!.version < v.version) latest.set(v.candidateId, v);
  return [...latest.values()].sort((a, b) => b.updatedAt - a.updatedAt);
}
export function displayedCandidateState(v: CandidateVersion): string {
  if (v.validity === 'INVALIDATED') return 'INVALIDATED';
  if (['REJECTED', 'PARTIALLY_SUPERSEDED', 'CORRECTED'].includes(v.lifecycle)) return v.lifecycle;
  return v.validity === 'STALE' ? 'STALE' : v.lifecycle;
}
export function canReviewCandidate(v: CandidateVersion): boolean {
  return !!v.content && v.validity === 'CURRENT' && ['PENDING', 'ACCEPTED', 'DEFERRED'].includes(v.lifecycle);
}
export function evidenceForCandidate(doc: CandidateWorkspace, v: CandidateVersion): EvidenceSet | undefined {
  const reason = doc.nodes.find(n => n.id === v.content?.reasoningProposalId)?.payload as ReasoningProposal | undefined;
  return doc.nodes.find(n => n.id === reason?.evidenceSetId)?.payload as EvidenceSet | undefined;
}
/** Future input only. There is intentionally no mutation/authorization command. */
export function revisionProposalEligibility(doc: CandidateWorkspace, v: CandidateVersion): { eligible: false; reasons: string[] } | {
  eligible: true; proposal: { authority: 'SELF_MODEL_REVISION_PROPOSAL'; candidateId: string; candidateVersion: number; scope: CandidateUnderstanding['scope']; evidenceSummary: EvidenceSet; reviewEvents: DurableReview[]; temporalContext: ReasoningProposal['temporalOrder']; requiresSeparateAuthorization: true; selfModelWriteAuthorized: false };
} {
  const reasons: string[] = [], content = v.content;
  if (latestCandidateVersions(doc).find(x => x.candidateId === v.candidateId)?.version !== v.version) reasons.push('NOT_CURRENT_VERSION');
  if (v.lifecycle !== 'ACCEPTED') reasons.push('NOT_ACCEPTED');
  if (v.validity !== 'CURRENT') reasons.push(v.validity);
  const evidence = evidenceForCandidate(doc, v);
  const reason = doc.nodes.find(n => n.id === content?.reasoningProposalId);
  const reasoning = reason?.payload as ReasoningProposal | undefined;
  if (!content || !evidence || reason?.validity !== 'CURRENT' || doc.nodes.find(n => n.id === evidence?.id)?.validity !== 'CURRENT') reasons.push('EVIDENCE_UNAVAILABLE');
  if (content?.statementKind === 'PROVISIONAL_MULTI_RECORD_INTERPRETATION') reasons.push('DISCOVERY_REQUIRES_SOURCE_REVIEW');
  if (content?.scope.kind !== 'POSSIBLE_RECURRING_PATTERN' || !content.scope.context.trim()) reasons.push('SCOPE_UNCLEAR_OR_ISOLATED');
  const supporting = evidence?.entries.filter(e => e.role === 'SUPPORTING' && e.independentSupportEligible && e.source.origin === 'USER_VOLUNTEERED' && !e.source.elicitedBy && e.source.episodeId && doc.nodes.find(n => n.id === e.source.semanticNodeId)?.validity === 'CURRENT') ?? [];
  if (new Set(supporting.map(e => e.source.episodeId)).size < 2) reasons.push('INSUFFICIENT_INDEPENDENT_EVIDENCE');
  if (evidence?.entries.some(e => e.role === 'COUNTEREVIDENCE' || e.role === 'USER_CORRECTION') || content?.counterevidence.length) reasons.push('COUNTEREVIDENCE_CONFLICT');
  if (content?.unknowns.length || reasoning?.unknowns.length || evidence?.entries.some(e => e.role === 'UNKNOWN' || e.context === 'UNKNOWN_CONTEXT')) reasons.push('UNRESOLVED_UNKNOWNS');
  if (!reasoning?.temporalOrderComplete || reasoning.temporalOrder.length < 2) reasons.push('TEMPORAL_CONTEXT_INCOMPLETE');
  if (reasons.length) return { eligible: false, reasons };
  return { eligible: true, proposal: { authority: 'SELF_MODEL_REVISION_PROPOSAL', candidateId: v.candidateId, candidateVersion: v.version, scope: content!.scope, evidenceSummary: structuredClone(evidence!), reviewEvents: structuredClone(doc.reviews.filter(r => r.targetId === v.candidateId)), temporalContext: reasoning!.temporalOrder, requiresSeparateAuthorization: true, selfModelWriteAuthorized: false } };
}
/** Persist only the proposed Candidate's current ancestors. Session IDs are
 * namespaced, while raw source identities and semantic item IDs stay intact. */
export function foundationPublication(session: CandidateReasoningSession, candidateId: string): CandidateOperation {
  session.candidate(candidateId); // current-only read; stale/reviewed proposals cannot publish
  const nodes = session.graph.list(), keep = new Set([candidateId]);
  for (;;) { const size = keep.size; for (const n of nodes) if (keep.has(n.id)) for (const p of [...n.dependencies, ...n.auditLinks]) keep.add(p); if (keep.size === size) break; }
  const selected = nodes.filter(n => keep.has(n.id));
  if (selected.some(n => n.validity !== 'CURRENT' || n.kind === 'REVIEW_EVENT' || n.kind === 'CORRECTION_EVENT')) throw Error('Non-current Candidate dependency');
  const prefix = crypto.randomUUID(), names = new Map(selected.map(n => [n.id, `${prefix}:${n.id}`]));
  const referenceKeys = new Set(['id', 'candidateId', 'reasoningProposalId', 'evidenceSetId', 'semanticNodeId', 'relatedCandidate', 'supersedes']);
  const opaqueKeys = new Set(['raw', 'wire', 'items', 'support', 'providerIdentity', 'frame', 'comparisons', 'steps']);
  const remap = (value: unknown, key = ''): unknown => {
    if (opaqueKeys.has(key)) return structuredClone(value);
    if (typeof value === 'string') return referenceKeys.has(key) ? names.get(value) ?? value : value;
    if (Array.isArray(value)) return value.map(v => remap(v));
    if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, remap(v, k)]));
    return value;
  };
  return { type: 'publish', nodes: selected.map(n => ({ ...n, id: names.get(n.id)!, dependencies: n.dependencies.map(id => names.get(id)!), auditLinks: n.auditLinks.map(id => names.get(id)!), payload: remap(n.payload) })), candidateNodeId: names.get(candidateId)! };
}
/** Extends Task024's actual raw-first intake. No-Candidate creates no review
 * object; storage failure cannot undo the saved experience. No model expansion. */
export async function saveAnalyzeAndPersistCandidate(request: FoundationRequest, options: { ports?: FoundationPorts; store?: CandidateStore; signal?: AbortSignal } = {}) {
  const session = new CandidateReasoningSession();
  const receipt = await saveAndAnalyzeFoundation(session, request, options);
  if (receipt.result.outcome !== 'CANDIDATE_PROPOSED' || !receipt.result.candidateId) return { ...receipt, candidatePersisted: false };
  const store = options.store ?? nativeCandidateStore;
  try {
    const operation = foundationPublication(session, receipt.result.candidateId), doc = await store.load();
    const workspace = await store.apply(doc.revision, operation);
    return { ...receipt, candidatePersisted: true, workspace };
  } catch { return { ...receipt, candidatePersisted: false, candidatePersistenceFailure: true }; }
}
