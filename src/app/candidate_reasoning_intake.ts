import { submitExperienceEntry, type SavedExperienceEntry } from './experience_entry';
import { loadRawUserTurns, type RawUserTurn } from './raw_user_turn';
import { interpretSavedExperience } from './experimental_semantic_provider';
import { CandidateReasoningSession } from './candidate_reasoning';
import type { AnalysisInput, PipelineResult, SemanticProposal, SourceEnvelope } from './candidate_reasoning_contract';

export interface FoundationPorts {
  save(id: string, text: string): Promise<SavedExperienceEntry>;
  loadSources(): Promise<RawUserTurn[]>;
  // Current-turn only. Historical semantics are explicit existing proposals.
  semantic(receipt: SavedExperienceEntry, signal: AbortSignal): Promise<SemanticProposal | undefined>;
}
export const nativeFoundationPorts: FoundationPorts = {
  save: submitExperienceEntry,
  loadSources: loadRawUserTurns,
  semantic: async (receipt, signal) => {
    // Cross-time analysis goals/history never enter the Limited Semantic Provider.
    const result = await interpretSavedExperience(receipt, () => ({ revision: receipt.source.id, purpose: 'understand', goal: 'Understand the explicitly stated material and material unknowns in this current turn only.', controls: ['ALLOW_CLARIFICATION'] }), { signal });
    if (!result.semanticUnderstandingAvailable || !result.trace.adapted || result.intake.action === 'CLARIFY') return undefined;
    return { sourceId: receipt.source.id, wire: result.trace.adapted.interpretation, providerIdentity: result.trace.runtimeIdentity ?? {}, authority: 'UNCONFIRMED' };
  },
};
export interface FoundationRequest {
  id: string;
  text: string;
  currentMetadata: Omit<SourceEnvelope, 'raw'>;
  history: { source: SourceEnvelope; semantic: SemanticProposal }[];
  analysis: AnalysisInput;
}
export interface FoundationReceipt {
  experienceSaved: true;
  rawReceipt: SavedExperienceEntry;
  result: PipelineResult;
}

/** No provider/reasoning failure is part of the raw-save error path. */
export async function saveAndAnalyzeFoundation(
  session: CandidateReasoningSession,
  request: FoundationRequest,
  options: { ports?: FoundationPorts; signal?: AbortSignal; deadlineMs?: number; onSaved?: (receipt: SavedExperienceEntry) => void } = {},
): Promise<FoundationReceipt> {
  const ports = options.ports ?? nativeFoundationPorts;
  const frozen = structuredClone(request);
  const rawReceipt = await ports.save(frozen.id, frozen.text);
  if (rawReceipt.persistence !== 'saved' || rawReceipt.source.id !== frozen.id || rawReceipt.source.text !== frozen.text || rawReceipt.selfModelChanged || rawReceipt.candidateCreated) throw Error('Invalid raw save receipt');
  options.onSaved?.(rawReceipt);
  const result = (outcome: PipelineResult['outcome'], reason: string): FoundationReceipt => ({ experienceSaved: true, rawReceipt, result: { outcome, reason, connections: [], selfModelChanged: false } });
  if (!frozen.analysis.frame.explicitlyRequested || !frozen.analysis.frame.historyAllowed || options.signal?.aborted || [frozen.id, ...frozen.analysis.selectedHistoryIds].some(id => frozen.analysis.frame.excludedSourceIds.includes(id))) return result('NO_CANDIDATE', 'CURRENT_PURPOSE_OR_STOP');
  const deadlineMs = options.deadlineMs ?? 180000;
  if (!Number.isSafeInteger(deadlineMs) || deadlineMs < 1) return result('PIPELINE_FAILED', 'INVALID_DEADLINE');
  const controller = new AbortController();
  const cancel = () => controller.abort();
  options.signal?.addEventListener('abort', cancel, { once: true });
  let timer: ReturnType<typeof setTimeout> | undefined;
  const work = async (): Promise<FoundationReceipt> => {
    try {
      const semantic = await ports.semantic(rawReceipt, controller.signal);
      if (controller.signal.aborted) return result('NO_CANDIDATE', 'CANCELLED_OR_TIMED_OUT');
      if (!semantic) return result('INSUFFICIENT_EVIDENCE', 'SEMANTIC_UNAVAILABLE_OR_CLARIFICATION_PENDING');
      const snapshot = await ports.loadSources();
      if (controller.signal.aborted) return result('NO_CANDIDATE', 'CANCELLED_OR_TIMED_OUT');
      session.reconcileSources(snapshot);
      const current = snapshot.find(r => r.id === rawReceipt.source.id);
      if (!current || !sameRawSource(current, rawReceipt.source)) return result('SOURCE_UNAVAILABLE', 'CURRENT_SOURCE_CHANGED');
      if (frozen.analysis.currentSourceId !== frozen.id) return result('PIPELINE_FAILED', 'CURRENT_SOURCE_ID_MISMATCH');
      session.registerSource({ ...frozen.currentMetadata, raw: current });
      session.registerSemantic(semantic);
      // A caller cannot turn a Candidate/Reasoning object into historical evidence.
      for (const id of frozen.analysis.selectedHistoryIds) {
        if (frozen.analysis.frame.excludedSourceIds.includes(id)) return result('NO_CANDIDATE', 'EXCLUDED_SOURCE_NOT_USED');
        const history = frozen.history.filter(h => h.source.raw.id === id);
        const actual = snapshot.filter(r => r.id === id);
        if (history.length !== 1 || actual.length !== 1 || !sameRawSource(actual[0], history[0].source.raw)) return result('SOURCE_UNAVAILABLE', 'HISTORICAL_SOURCE_NOT_CURRENT');
        session.registerSource(history[0].source);
        session.registerSemantic(history[0].semantic);
      }
      return { experienceSaved: true, rawReceipt, result: session.analyze(frozen.analysis) };
    } catch (error) { return result('PIPELINE_FAILED', String(error)); }
  };
  try {
    return await Promise.race([
      work(),
      new Promise<FoundationReceipt>(resolve => {
        timer = setTimeout(() => { controller.abort(); resolve(result('NO_CANDIDATE', 'DEADLINE_EXPIRED_RAW_SAVED')); }, deadlineMs);
        controller.signal.addEventListener('abort', () => resolve(result('NO_CANDIDATE', 'CANCELLED_OR_TIMED_OUT')), { once: true });
      }),
    ]);
  } finally {
    if (timer) clearTimeout(timer);
    options.signal?.removeEventListener('abort', cancel);
  }
}

/** Save correction words through Task019, then commit a typed application event.
 * Freshness is checked before review. No text-only edit or durable model write. */
export async function reviewFoundationCandidate(
  session: CandidateReasoningSession, candidateId: string,
  action: Parameters<CandidateReasoningSession['review']>[1], note: string,
  ports: Pick<FoundationPorts, 'save' | 'loadSources'> = nativeFoundationPorts,
) {
  session.reconcileSources(await ports.loadSources());
  session.candidate(candidateId);
  if (action !== 'CORRECT') return session.review(candidateId, action, note || undefined);
  if (!note.trim()) throw Error('Correction wording required');
  const correctionId = crypto.randomUUID();
  const receipt = await ports.save(correctionId, note);
  if (receipt.persistence !== 'saved' || receipt.source.id !== correctionId || receipt.source.text !== note || receipt.selfModelChanged || receipt.candidateCreated) throw Error('Invalid correction save receipt');
  session.reconcileSources(await ports.loadSources());
  return session.review(candidateId, 'CORRECT', receipt.source.text, {
    raw: receipt.source, origin: 'USER_CORRECTED_INTERPRETATION',
    elicitedBy: { sourceId: candidateId, questionOrProposalId: candidateId, neutral: false },
  });
}

function sameRawSource(a: RawUserTurn, b: RawUserTurn): boolean {
  return a.id === b.id && a.text === b.text && a.submittedAtMs === b.submittedAtMs;
}
