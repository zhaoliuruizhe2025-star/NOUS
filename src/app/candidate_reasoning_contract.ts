import type { RawUserTurn } from './raw_user_turn';
import type { WireV3 } from './semantic_wire_v3';
import type { HistoryAssessmentBundle } from './history_comparison';

export type EvidenceOrigin = 'USER_VOLUNTEERED' | 'USER_CLARIFICATION' |
  'USER_ACCEPTED_INTERPRETATION' | 'USER_CORRECTED_INTERPRETATION' | 'UNKNOWN_ORIGIN';
export type EvidenceRole = 'SUPPORTING' | 'COUNTEREVIDENCE' | 'CONTEXT_DIFFERENCE' |
  'TEMPORAL_CHANGE' | 'UNKNOWN' | 'USER_CORRECTION';
export type Aspect = 'SITUATION' | 'EMOTION' | 'RESPONSE' | 'DECISION' | 'REASON' | 'OUTCOME';
export type CandidateScope = 'CURRENT_SITUATION' | 'POSSIBLE_RECURRING_PATTERN' |
  'POSSIBLE_PREFERENCE_VALUE' | 'POSSIBLE_TEMPORAL_CHANGE' | 'POSSIBLE_DECISION_TENDENCY' | 'POSSIBLE_CROSS_RECORD_INTERPRETATION';
export type ReviewAction = 'ACCEPT' | 'PARTIALLY_ACCEPT' | 'REJECT' | 'CORRECT' | 'DEFER';
export type NodeKind = 'RAW_SOURCE' | 'SEMANTIC_PROPOSAL' | 'GROUNDING' | 'CONNECTION' |
  'EVIDENCE_SET' | 'REASONING_PROPOSAL' | 'CANDIDATE' | 'REVIEW_EVENT' | 'CORRECTION_EVENT';
export type Validity = 'CURRENT' | 'STALE' | 'INVALIDATED';
export type Outcome = 'CANDIDATE_PROPOSED' | 'NO_RELEVANT_HISTORY' | 'INSUFFICIENT_EVIDENCE' |
  'NO_CANDIDATE' | 'CONFLICTING_EVIDENCE' | 'USER_CORRECTION_REQUIRED' | 'SOURCE_UNAVAILABLE' | 'PIPELINE_FAILED';

export interface SourceEnvelope {
  raw: RawUserTurn;
  origin: EvidenceOrigin;
  // Only explicit grounded identity may group retellings. Unknown is not distinct.
  episodeId?: string;
  elicitedBy?: { sourceId: string; questionOrProposalId: string; neutral: boolean };
  reportedTime?: { isoDate: string; excerpt: string };
}
export interface SemanticProposal {
  sourceId: string;
  wire: WireV3;
  providerIdentity: Record<string, unknown>;
  authority: 'UNCONFIRMED';
}
/** Claim-specific controlled comparison, never an autonomous keyword classifier. */
export interface ComparisonReceipt {
  sourceId: string;
  itemIds: string[];
  role: EvidenceRole;
  aspect: Aspect;
  reason: string;
  context: 'SAME_REVIEWED_CONTEXT' | 'DIFFERENT_CONTEXT' | 'UNKNOWN_CONTEXT';
  reviewedBy: 'USER' | 'CONTROLLED_ENGINEERING_FIXTURE' | 'LOCAL_RETRIEVAL_UNREVIEWED' | 'TASK028_DETERMINISTIC';
}
export interface AnalysisFrame {
  claim: string;
  context: string;
  scope: CandidateScope;
  relevanceItemId: string;
  goal: string;
  explicitlyRequested: boolean;
  historyAllowed: boolean;
  excludedSourceIds: string[];
}
export interface AnalysisInput {
  currentSourceId: string;
  selectedHistoryIds: string[];
  // Full selected scope must be assessed, even when a source proves unrelated.
  comparisons: ComparisonReceipt[];
  frame: AnalysisFrame;
  relatedCandidateId?: string;
  historyAssessment?: HistoryAssessmentBundle;
}
export interface SourceLink {
  sourceId: string;
  raw: RawUserTurn;
  origin: EvidenceOrigin;
  episodeId?: string;
  elicitedBy?: SourceEnvelope['elicitedBy'];
  reportedTime?: SourceEnvelope['reportedTime'];
  semanticNodeId: string;
  providerIdentity: Record<string, unknown>;
  items: NonNullable<WireV3['items']>;
}
export interface Connection {
  id: string;
  disposition: 'POTENTIALLY_RELEVANT_HISTORY';
  currentSourceId: string;
  historicalSourceId: string;
  aspect: Aspect;
  whyRelevant: string;
  interpretationOrigin: ComparisonReceipt['reviewedBy'];
  // A candidate-independent comparison receipt determines role, not similarity.
  evidenceRole: EvidenceRole;
  context: ComparisonReceipt['context'];
  source: SourceLink;
}
export interface EvidenceEntry {
  assessmentId?: string;
  propositionId?: string;
  evidenceLineageId?: string;
  role: EvidenceRole;
  source: SourceLink;
  rationale: string;
  context: ComparisonReceipt['context'];
  independentSupportEligible: boolean;
}
export interface EvidenceSet {
  id: string;
  claim: string;
  frame: AnalysisFrame;
  currentSourceId: string;
  examinedSourceIds: string[];
  entries: EvidenceEntry[];
  selectedScopeComplete: true;
  authority: 'UNCONFIRMED';
}
export interface ReasoningStep {
  rule: string;
  evidenceSourceIds: string[];
  observation: string;
}
export interface ReasoningProposal {
  id: string;
  authority: 'REASONING_PROPOSAL';
  mechanism: 'CONTROLLED_BOUNDED_RECURRENCE_V1';
  evidenceSetId: string;
  outcome: Outcome;
  steps: ReasoningStep[];
  unknowns: string[];
  alternatives: string[];
  eligibleSupportingSourceIds: string[];
  temporalOrder: { sourceId: string; reportedDate: string }[];
  temporalOrderComplete: boolean;
  selfModelWriteAuthorized: false;
}
export interface CandidateUnderstanding {
  candidateId: string;
  proposer: 'SYSTEM';
  statement: string;
  statementKind: 'RECURRENT_USER_REPORT_WITHIN_SELECTED_SCOPE' | 'PROVISIONAL_MULTI_RECORD_INTERPRETATION';
  scope: { kind: CandidateScope; context: string; selectedSourceIds: string[]; reportedDates: ReasoningProposal['temporalOrder'] };
  supportingEvidence: string[];
  counterevidence: string[];
  contextDifferences: string[];
  unknowns: string[];
  epistemicStatus: 'TENTATIVE_SELECTED_EXPERIENCES_ONLY';
  createdAt: number;
  relatedCandidate?: string;
  supersedes?: string;
  userReviewStatus: 'PENDING' | ReviewAction;
  reasoningProposalId: string;
  selfModelWriteAuthorized: false;
}
export interface ReviewEvent {
  id: string;
  candidateId: string;
  action: ReviewAction;
  note?: string;
  createdAt: number;
  authority: 'USER_REVIEW_NOT_INDEPENDENT_EVIDENCE';
  correctionEventId?: string;
}
export interface CorrectionEvent {
  id: string;
  targetId: string;
  correctionSourceId: string;
  createdAt: number;
  kind: 'USER_CORRECTION';
  affectedNodeIds: string[];
}
export interface PipelineResult {
  outcome: Outcome;
  connections: string[];
  evidenceSetId?: string;
  reasoningProposalId?: string;
  candidateId?: string;
  reason?: string;
  selfModelChanged: false;
}

/** Model-agnostic contract; a future provider cannot bypass evidence validation. */
export interface ReasoningProvider {
  reason(input: Readonly<EvidenceSet>): ReasoningProposal;
}
