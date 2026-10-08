import { invoke } from '@tauri-apps/api/core';
import type { SourceEnvelope, SemanticProposal, AnalysisFrame, ComparisonReceipt, PipelineResult } from './candidate_reasoning_contract';
import { CandidateReasoningSession, createReasoningProposition } from './candidate_reasoning';
import { evaluateHistory, assessmentReceipts, type HistoryAssessmentBundle } from './history_comparison';
import { nativeCandidateStore, foundationPublication, type CandidateStore } from './durable_candidate';
import type { ExperimentalIntakeResult } from './experimental_semantic_provider';
import type { IntakeContext } from './semantic_intake_contract';
import type { RawUserTurn } from './raw_user_turn';
import { submitExperienceEntry, type SavedExperienceEntry } from './experience_entry';

export interface HistoricalRetrievalRequest {
  currentExperienceId: string; historyAllowed: boolean; excludedSources: string[];
  excludedTopics: string[]; fromMs?: number; toMs?: number; explicitReference?: string; topK?: number;
  selectionFeedbackId?: string;
}
export interface RetrievedHistory {
  source: SourceEnvelope; semantic?: SemanticProposal; semanticRevision?: number;
  rank: number; retrievalScore: number; signals: string[];
  lane: 'SIMILARITY_OPPORTUNITY' | 'CONTRAST_OPPORTUNITY';
}
export interface HistoricalRetrievalResponse {
  status: 'POTENTIALLY_RELEVANT_HISTORY' | 'NO_RELEVANT_HISTORY' | 'HISTORY_NOT_ALLOWED' | 'INDEX_BUILDING';
  indexState: 'READY' | 'BUILDING' | 'NOT_QUERIED'; pending: number;
  current?: RetrievedHistory; results: RetrievedHistory[]; trace: Record<string, unknown>;
}
/** Extension point for a future explicitly authorized local embedding retriever.
 * It still returns potential connections, never evidence roles or conclusions. */
export interface SemanticRetriever {
  retrieve(request: HistoricalRetrievalRequest): Promise<HistoricalRetrievalResponse>;
}
export interface LocalHistoryStore extends SemanticRetriever {
  record(proposal: SemanticProposal): Promise<void>;
  advanceIndex(): Promise<number>;
}
export const nativeHistoryStore: LocalHistoryStore = {
  record: p => invoke('record_history_semantic', { request: { sourceId: p.sourceId, wire: p.wire, providerIdentity: p.providerIdentity } }),
  retrieve: request => invoke('retrieve_local_history', { request }),
  advanceIndex: () => invoke('advance_history_index'),
};
export const loadCurrentConnectSources = async (sourceId: string): Promise<RawUserTurn[]> => {
  const source = await invoke<RawUserTurn | null>('load_connect_source', { sourceId });
  return source ? [source] : [];
};
/** Save user-authored correction first; derived invalidation is a separate receipt.
 * No raw overwrite, guessed semantic replacement, or automatic new model request. */
export async function correctHistoricalSource(sourceId: string, text: string, targetKind: 'SOURCE' | 'INTERPRETATION',
  ports = { save: submitExperienceEntry, invalidate: (request: { sourceId: string; correctionSourceId: string; targetKind: string }) => invoke<void>('correct_history_interpretation', { request }) }) {
  if (!text.trim()) throw Error('CORRECTION_WORDS_REQUIRED');
  const receipt = await ports.save(crypto.randomUUID(), text);
  if (receipt.persistence !== 'saved' || receipt.source.text !== text || receipt.selfModelChanged || receipt.candidateCreated) throw Error('INVALID_CORRECTION_SAVE_RECEIPT');
  try { await ports.invalidate({ sourceId, correctionSourceId: receipt.source.id, targetKind });
    return { experienceSaved: true as const, correctionApplied: true, receipt };
  } catch { return { experienceSaved: true as const, correctionApplied: false, receipt }; }
}
export interface ConnectReceipt {
  experienceSaved: true; retrieval?: HistoricalRetrievalResponse; result: PipelineResult;
  session?: CandidateReasoningSession; diagnostic?: string;
  assessment?: HistoryAssessmentBundle;
  candidatePersisted?: boolean;
  durableCandidateId?: string;
}
const none = (reason: string, outcome: PipelineResult['outcome'] = 'NO_CANDIDATE'): PipelineResult => ({ outcome, reason, connections: [], selfModelChanged: false });

/** Explicit intent + current interaction limits only. A model cannot grant history access. */
export function historyAllowed(context: IntakeContext): boolean {
  return context.purpose === 'understand' && !!context.goal?.trim() &&
    !context.controls.some(x => ['RECORD_ONLY', 'NO_ANALYSIS', 'NO_MORE_QUESTIONS', 'STOP_RESPONSE'].includes(x));
}
function relevance(proposal: SemanticProposal) {
  return proposal.wire.items?.find(i => i.perspective === 'user' && i.modality === 'reported' &&
    ['reflection', 'thought', 'decision', 'reason', 'emotion', 'experiencedState', 'opinion', 'preference', 'explicitBelief', 'value', 'selfDescription'].includes(i.kind));
}

/** Real main-chain seam: already committed Task019 receipt -> validated Task020
 * interpretation -> durable indexed local history -> Task024 bounded reasoning.
 * No caller-provided list of historical answers. No history is sent to Gemma.
 * Only normalized UNCONFIRMED semantic proposals are durable, never provider prompts
 * or HTTP/debug transcripts. Failure here cannot undo raw capture. */
export async function connectSavedExperience(receipt: SavedExperienceEntry, semantic: ExperimentalIntakeResult,
  getContext: () => IntakeContext, options: { store?: LocalHistoryStore; candidates?: CandidateStore; signal?: AbortSignal; selectionFeedbackId?: string; onStage?: (stage: 'RETRIEVAL_PENDING' | 'COMPARISON_PENDING' | 'REASONING_PENDING') => Promise<void>; onProgress?: (partial: Pick<ConnectReceipt,'retrieval'|'assessment'>) => void } = {}): Promise<ConnectReceipt> {
  const store = options.store ?? nativeHistoryStore;
  const result = (reason: string): ConnectReceipt => ({ experienceSaved: true, result: none(reason) });
  if (options.signal?.aborted || !semantic.semanticUnderstandingAvailable || semantic.trace.validation.state !== 'VALID' || !semantic.trace.adapted) return result('SEMANTIC_UNAVAILABLE_OR_CANCELLED_RAW_SAVED');
  if (semantic.trace.adapted.interpretation.recommendedInteractionAction === 'STOP_OR_LIMIT') return result('CURRENT_USER_LIMIT_RAW_SAVED');
  const proposal: SemanticProposal = { sourceId: receipt.source.id, wire: semantic.trace.adapted.interpretation,
    providerIdentity: semantic.trace.runtimeIdentity ?? {}, authority: 'UNCONFIRMED' };
  try {
    await store.record(proposal);
    if (options.signal?.aborted || !historyAllowed(getContext())) return result('CURRENT_PURPOSE_OR_LIMIT');
    if (proposal.wire.recommendedInteractionAction !== 'NO_QUESTION') return result('CLARIFICATION_OR_CURRENT_LIMIT_PENDING');
    const context = structuredClone(getContext());
    await options.onStage?.('RETRIEVAL_PENDING');
    const request = { currentExperienceId: receipt.source.id, historyAllowed: true, excludedSources: [], excludedTopics: [], topK: 6, selectionFeedbackId: options.selectionFeedbackId };
    const retrieval = await store.retrieve(request);
    options.onProgress?.({retrieval});
    if (options.signal?.aborted || getContext().revision !== context.revision || !historyAllowed(getContext())) return result('CANCELLED_OR_CONTEXT_CHANGED');
    if (retrieval.indexState !== 'READY') return { experienceSaved: true, retrieval, result: none('INDEX_NOT_COMPLETE') };
    if (!retrieval.results.length) return { experienceSaved: true, retrieval, result: none('NO_REASONABLE_HISTORY', 'NO_RELEVANT_HISTORY') };
    const current = retrieval.current;
    if (!current?.semantic || current.source.raw.id !== receipt.source.id || current.source.raw.text !== receipt.source.text || current.source.raw.submittedAtMs !== receipt.source.submittedAtMs) throw Error('CURRENT_SOURCE_NOT_CURRENT');
    if (retrieval.results.some(h => !h.semantic?.wire.items?.length)) return { experienceSaved: true, retrieval, result: none('HISTORICAL_SEMANTIC_GROUNDING_UNAVAILABLE', 'INSUFFICIENT_EVIDENCE') };
    const item = relevance(current.semantic);
    if (!item) return { experienceSaved: true, retrieval, result: none('NO_SELF_RELEVANT_MATERIAL') };
    const frame: AnalysisFrame = { claim: item.support.excerpt, context: context.goal!, scope: 'POSSIBLE_RECURRING_PATTERN',
      relevanceItemId: item.id, goal: context.goal!, explicitlyRequested: true, historyAllowed: true, excludedSourceIds: [] };
    const session = new CandidateReasoningSession();
    const selected = [current, ...retrieval.results];
    for (const h of selected) { session.registerSource(h.source); session.registerSemantic(h.semantic!); }
    await options.onStage?.('COMPARISON_PENDING');
    const assessment = evaluateHistory(retrieval, createReasoningProposition(current, frame), { historyAllowed: true, excludedSources: [], excludedTopics: [] });
    options.onProgress?.({retrieval,assessment});
    const comparisons = assessmentReceipts(assessment, selected);
    await options.onStage?.('REASONING_PENDING');
    if (options.signal?.aborted) return result('CANCELLED_OR_CONTEXT_CHANGED');
    const analyzed = session.analyze({ currentSourceId: receipt.source.id, selectedHistoryIds: retrieval.results.map(h => h.source.raw.id), frame, comparisons, historyAssessment: assessment });
    let candidatePersisted = false;
    let durableCandidateId: string | undefined;
    if (analyzed.candidateId && !options.signal?.aborted && getContext().revision === context.revision && historyAllowed(getContext())) {
      // Re-fetch selected scope immediately before publication; native publication
      // checks the exact raw/semantic revisions again inside the write transaction.
      const fresh = await store.retrieve(request);
      if (JSON.stringify([fresh.current, ...fresh.results].map(h => [h?.source, h?.semantic, h?.semanticRevision])) !== JSON.stringify(selected.map(h => [h.source, h.semantic, h.semanticRevision]))) throw Error('HISTORY_CHANGED_RETRIEVE_AGAIN');
      if (options.signal?.aborted || getContext().revision !== context.revision || !historyAllowed(getContext())) return result('CANCELLED_OR_CONTEXT_CHANGED');
      const candidates = options.candidates ?? nativeCandidateStore, doc = await candidates.load();
      if (options.signal?.aborted || getContext().revision !== context.revision) return result('CANCELLED_OR_CONTEXT_CHANGED');
      try { const publication=foundationPublication(session, analyzed.candidateId);await candidates.apply(doc.revision, publication); candidatePersisted = true;durableCandidateId=publication.type==='publish'?publication.candidateNodeId:undefined; }
      catch (e) { return { experienceSaved: true, retrieval, result: none('CANDIDATE_NOT_PUBLISHED'), assessment, diagnostic: String(e) }; }
    }
    return { experienceSaved: true, retrieval, result: analyzed, session, assessment, candidatePersisted, durableCandidateId };
  } catch (e) { return { experienceSaved: true, result: none('LOCAL_CONNECT_UNAVAILABLE_RAW_SAVED'), diagnostic: String(e) }; }
}

/** Optional explicit comparison review, not an automatic inference from score.
 * Re-fetches the selected native scope and verifies semantic revisions/raw sources
 * before existing Task024 reasoning/Task025 publication. Episode identity remains
 * a user assertion, never generated from record count. Native publication rechecks
 * provenance and rejects repackaged rejected Candidates; Task026 authorization is separate. */
export async function reasonReviewedHistory(bundle: HistoricalRetrievalResponse, request: HistoricalRetrievalRequest,
  review: { frame: AnalysisFrame; comparisons: ComparisonReceipt[]; sources: SourceEnvelope[] },
  options: { store?: LocalHistoryStore; candidates?: CandidateStore; signal?: AbortSignal } = {}) {
  const store = options.store ?? nativeHistoryStore;
  if (options.signal?.aborted || !request.historyAllowed || !review.frame.historyAllowed) throw Error('CURRENT_LIMIT');
  const fresh = await store.retrieve(request);
  const selected = [bundle.current!, ...bundle.results];
  const scopeIds = (r: HistoricalRetrievalResponse) => r.results.map(h => h.source.raw.id).sort().join('\n');
  if (bundle.indexState !== 'READY' || fresh.indexState !== 'READY' || bundle.current?.source.raw.id !== request.currentExperienceId ||
    scopeIds(bundle) !== scopeIds(fresh) || selected.some(h => {
    const n = [fresh.current, ...fresh.results].find(n => n?.source.raw.id === h.source.raw.id);
    return !n || n.semanticRevision !== h.semanticRevision || JSON.stringify(n.source.raw) !== JSON.stringify(h.source.raw) || JSON.stringify(n.semantic) !== JSON.stringify(h.semantic);
  })) throw Error('HISTORY_CHANGED_RETRIEVE_AGAIN');
  if (review.comparisons.length !== selected.length || review.comparisons.some(c => c.reviewedBy !== 'USER') ||
    review.sources.length !== selected.length || new Set(review.sources.map(s => s.raw.id)).size !== selected.length) throw Error('EXPLICIT_COMPLETE_USER_COMPARISON_REQUIRED');
  const session = new CandidateReasoningSession();
  for (const h of selected) {
    const source = review.sources.find(s => s.raw.id === h.source.raw.id);
    if (!source || JSON.stringify(source.raw) !== JSON.stringify(h.source.raw) || !h.semantic) throw Error('SOURCE_REVIEW_MISMATCH');
    session.registerSource(source); session.registerSemantic(h.semantic);
  }
  const result = session.analyze({ currentSourceId: request.currentExperienceId, selectedHistoryIds: bundle.results.map(h => h.source.raw.id), frame: review.frame, comparisons: review.comparisons });
  if (!result.candidateId || options.signal?.aborted) return { result, session, candidatePersisted: false };
  const candidates = options.candidates ?? nativeCandidateStore, doc = await candidates.load();
  if (options.signal?.aborted) return { result: none('CANCELLED'), session, candidatePersisted: false };
  const workspace = await candidates.apply(doc.revision, foundationPublication(session, result.candidateId));
  return { result, session, candidatePersisted: true, workspace };
}
