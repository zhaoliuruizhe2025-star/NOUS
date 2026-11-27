import { adaptSemanticWire } from './semantic_wire_v3';
import { DerivedProvenance } from './derived_provenance';
import { propositionBasis, evaluateHistory, assessmentReceipts } from './history_comparison';
import type { ReasoningProposition } from './history_comparison';
import type { RetrievedHistory, HistoricalRetrievalResponse } from './historical_retrieval';
import type { RawUserTurn } from './raw_user_turn';
import type {
  AnalysisInput, CandidateUnderstanding, ComparisonReceipt, Connection, CorrectionEvent,
  EvidenceEntry, EvidenceSet, PipelineResult, ReasoningProposal, ReviewAction, ReviewEvent,
  SemanticProposal, SourceEnvelope, SourceLink,
  AnalysisFrame,
} from './candidate_reasoning_contract';

const roles = ['SUPPORTING', 'COUNTEREVIDENCE', 'CONTEXT_DIFFERENCE', 'TEMPORAL_CHANGE', 'UNKNOWN', 'USER_CORRECTION'];
const origins = ['USER_VOLUNTEERED', 'USER_CLARIFICATION', 'USER_ACCEPTED_INTERPRETATION', 'USER_CORRECTED_INTERPRETATION', 'UNKNOWN_ORIGIN'];
const actions: ReviewAction[] = ['ACCEPT', 'PARTIALLY_ACCEPT', 'REJECT', 'CORRECT', 'DEFER'];
const blank = (text: string) => typeof text !== 'string' || !text.trim();

/** Task024 creates only a bounded proposition grounded in the current report.
 * It does not invent a motive, value or temporal-change hypothesis. */
export function createReasoningProposition(current: RetrievedHistory, frame: AnalysisFrame): ReasoningProposition | undefined {
  const b = propositionBasis(current, frame);
  return b && { ...b, propositionId: `proposition:${encodeURIComponent(current.source.raw.id)}:${encodeURIComponent(frame.relevanceItemId)}`,
    origin: 'TASK024_SOURCE_BOUNDED_PROPOSITION' };
}

/** No language model or text-matching heuristic. The narrow rule reasons about
 * claim-specific controlled receipts and preserves unknown/conflicting inputs. */
export function reasonBoundedEvidence(set: EvidenceSet): ReasoningProposal {
  const steps: ReasoningProposal['steps'] = [];
  const step = (rule: string, ids: string[], observation: string) => steps.push({ rule, evidenceSourceIds: ids, observation });
  const supporters = set.entries.filter(e => e.role === 'SUPPORTING' && e.independentSupportEligible && e.context === 'SAME_REVIEWED_CONTEXT');
  const roots = new Set(supporters.map(e => e.source.episodeId));
  const counter = set.entries.filter(e => e.role === 'COUNTEREVIDENCE');
  const corrections = set.entries.filter(e => e.role === 'USER_CORRECTION');
  const unknowns = set.entries.flatMap(e => e.source.origin === 'UNKNOWN_ORIGIN' ? [`ORIGIN_UNKNOWN:${e.source.sourceId}`] : []);
  const temporalOrder = set.entries.flatMap(e => e.source.reportedTime ? [{ sourceId: e.source.sourceId, reportedDate: e.source.reportedTime.isoDate }] : []).sort((a, b) => a.reportedDate.localeCompare(b.reportedDate));
  const temporalOrderComplete = temporalOrder.length === set.entries.length;
  if (!temporalOrderComplete) unknowns.push('EVENT_TIME_INCOMPLETE_STORAGE_TIME_IS_NOT_EVENT_TIME');
  for (const e of set.entries) {
    if (e.context === 'UNKNOWN_CONTEXT' || e.role === 'UNKNOWN') unknowns.push(`COMPARISON_UNKNOWN:${e.source.sourceId}`);
    if (!e.source.episodeId && !(e.source.origin === 'USER_CLARIFICATION' && e.source.elicitedBy?.sourceId)) unknowns.push(`EXPERIENCE_IDENTITY_UNKNOWN:${e.source.sourceId}`);
  }
  step('REPORTED_NOT_VERIFIED', set.examinedSourceIds, 'Attributed source reports, not objectively verified facts.');
  step('INDEPENDENCE_NOT_RECORD_COUNT', supporters.map(e => e.source.sourceId), 'Retellings, clarification and endorsements do not add independent episodes.');
  step('CONTEXT_SCOPE', set.entries.filter(e => e.context !== 'SAME_REVIEWED_CONTEXT').map(e => e.source.sourceId), 'Context differences cannot be silently transferred into a pattern.');
  step('COUNTEREVIDENCE_CHECK', counter.map(e => e.source.sourceId), 'Any selected contrary report prevents this first recurrence mechanism from generalizing.');
  step('CORRECTION_CHECK', corrections.map(e => e.source.sourceId), 'Unreconciled user correction withdraws prior reliance; it is not another supporting episode.');
  step('TIME_CHECK', temporalOrder.map(e => e.sourceId), temporalOrderComplete ? 'Only explicitly reported dates were ordered; order is not causation.' : 'Event chronology is incomplete; recording order is not used.');
  let outcome: ReasoningProposal['outcome'];
  if (corrections.length) outcome = 'USER_CORRECTION_REQUIRED';
  else if (counter.length) outcome = 'CONFLICTING_EVIDENCE';
  else if (set.frame.scope !== 'POSSIBLE_RECURRING_PATTERN') {
    outcome = 'INSUFFICIENT_EVIDENCE';
    unknowns.push('BROADER_CHANGE_VALUE_CAUSAL_REASONING_NOT_IMPLEMENTED');
  } else if (!set.entries.some(e => e.source.sourceId === set.currentSourceId && e.role === 'SUPPORTING' && e.context === 'SAME_REVIEWED_CONTEXT' && (e.independentSupportEligible || e.source.origin === 'USER_CLARIFICATION' && !!e.source.elicitedBy && e.source.items.every(i => i.perspective === 'user' && i.modality === 'reported'))) || roots.size < 2) outcome = 'INSUFFICIENT_EVIDENCE';
  else outcome = 'CANDIDATE_PROPOSED';
  const alternatives = ['CONTEXT_LIMITED_NOT_IDENTITY', 'REPORTED_RECURRENCE_NOT_CAUSATION', 'UNEXAMINED_HISTORY_MAY_DIFFER'];
  step('CLAIM_CEILING', supporters.map(e => e.source.sourceId), outcome === 'CANDIDATE_PROPOSED' ? 'Tentative recurrence within these explicitly identified episodes and reviewed context only.' : 'Withhold a Candidate; do not replace missing evidence with a psychological explanation.');
  return {
    id: '', authority: 'REASONING_PROPOSAL', mechanism: 'CONTROLLED_BOUNDED_RECURRENCE_V1', evidenceSetId: set.id,
    outcome, steps, unknowns: [...new Set(unknowns)], alternatives,
    eligibleSupportingSourceIds: supporters.map(e => e.source.sourceId), temporalOrder, temporalOrderComplete,
    selfModelWriteAuthorized: false,
  };
}

/** Caller-owned session, with no persistence or Self Model mutation capability. */
export class CandidateReasoningSession {
  readonly graph: DerivedProvenance;
  private sources = new Map<string, string>();
  private semantics = new Map<string, string>();
  private sourceCorrections = new Set<string>();
  constructor(private clock: () => number = Date.now) { this.graph = new DerivedProvenance(clock); }

  sourceNodeId(sourceId: string): string {
    const id = this.sources.get(sourceId);
    if (!id) throw Error('Source is not owned by this session');
    return id;
  }

  registerSource(envelope: SourceEnvelope): void {
    const raw = envelope.raw;
    if (blank(raw.id) || blank(raw.text) || !Number.isSafeInteger(raw.submittedAtMs) || raw.submittedAtMs < 0 || !origins.includes(envelope.origin)) throw Error('Invalid source envelope');
    if (envelope.episodeId !== undefined && blank(envelope.episodeId)) throw Error('Empty experience identity');
    if (envelope.origin !== 'USER_VOLUNTEERED' && envelope.origin !== 'UNKNOWN_ORIGIN' &&
      (!envelope.elicitedBy || blank(envelope.elicitedBy.questionOrProposalId) || blank(envelope.elicitedBy.sourceId))) throw Error('Elicitation provenance required');
    if (envelope.reportedTime) {
      const { isoDate, excerpt } = envelope.reportedTime;
      if (!/^\d{4}-\d{2}-\d{2}$/.test(isoDate) || !raw.text.includes(excerpt) || !excerpt.includes(isoDate) || new Date(isoDate).toISOString().slice(0, 10) !== isoDate) throw Error('Event time must be explicitly source-grounded');
    }
    if (this.sources.has(raw.id)) {
      const existing = this.graph.read<SourceEnvelope>(this.sourceNodeId(raw.id), 'RAW_SOURCE');
      if (JSON.stringify(existing) !== JSON.stringify(envelope)) {
        this.graph.invalidate(this.sourceNodeId(raw.id), 'SOURCE_REPRESENTATION_CHANGED');
        throw Error('Source correction required; no silent replacement');
      }
      return;
    }
    // Opaque graph identity: a deletion tombstone must not embed raw identifiers
    // or source text in its visible operation ID.
    this.sources.set(raw.id, this.graph.add('RAW_SOURCE', envelope, envelope.origin === 'USER_CLARIFICATION' && envelope.elicitedBy && this.sources.has(envelope.elicitedBy.sourceId) ? [this.sourceNodeId(envelope.elicitedBy.sourceId)] : []));
  }

  registerSemantic(proposal: SemanticProposal): string {
    if (proposal.authority !== 'UNCONFIRMED') throw Error('Semantic interpretation is not confirmed truth');
    const source = this.graph.read<SourceEnvelope>(this.sourceNodeId(proposal.sourceId), 'RAW_SOURCE');
    adaptSemanticWire(proposal.wire, source.raw); // strict v3 action/source/excerpt checks, no repair
    const previous = this.semantics.get(proposal.sourceId);
    if (previous) this.graph.invalidate(previous, 'SEMANTIC_PROPOSAL_SUPERSEDED');
    const id = this.graph.add('SEMANTIC_PROPOSAL', proposal, [this.sourceNodeId(proposal.sourceId)]);
    this.semantics.set(proposal.sourceId, id);
    return id;
  }

  private link(sourceId: string, itemIds: string[]): SourceLink {
    const envelope = this.graph.read<SourceEnvelope>(this.sourceNodeId(sourceId), 'RAW_SOURCE');
    const semanticNodeId = this.semantics.get(sourceId);
    if (!semanticNodeId) throw Error('Semantic grounding unavailable');
    const proposal = this.graph.read<SemanticProposal>(semanticNodeId, 'SEMANTIC_PROPOSAL');
    if (!itemIds.length || new Set(itemIds).size !== itemIds.length) throw Error('Exact grounding items required');
    const items = itemIds.map(id => {
      const item = proposal.wire.items?.find(i => i.id === id);
      if (!item) throw Error('Missing source grounding item');
      return item;
    });
    return { sourceId, ...envelope, semanticNodeId, providerIdentity: proposal.providerIdentity, items };
  }

  /** Refresh before analysis/review. Lost/changed sources revoke every descendant.
   * Deletion purges reconstructable payloads, not just the UI badge. */
  reconcileSources(current: RawUserTurn[]): string[] {
    if (new Set(current.map(r => r.id)).size !== current.length) throw Error('Ambiguous current source snapshot');
    const affected = new Set<string>();
    for (const [sourceId, nodeId] of this.sources) {
      const node = this.graph.get(nodeId)!;
      if (node.payload === undefined) continue;
      const saved = (node.payload as SourceEnvelope).raw;
      const fresh = current.find(r => r.id === sourceId);
      if (!fresh || fresh.text !== saved.text || fresh.submittedAtMs !== saved.submittedAtMs) {
        this.graph.invalidate(nodeId, fresh ? 'SOURCE_CHANGED' : 'SOURCE_DELETED', !fresh).forEach(id => affected.add(id));
      }
    }
    return [...affected];
  }

  analyze(input: AnalysisInput): PipelineResult {
    const none = (outcome: PipelineResult['outcome'], reason: string): PipelineResult => ({ outcome, reason, connections: [], selfModelChanged: false });
    const frame = structuredClone(input.frame);
    if (!frame.explicitlyRequested || !frame.historyAllowed || blank(frame.goal)) return none('NO_CANDIDATE', 'CURRENT_PURPOSE_OR_USER_LIMIT');
    if (blank(frame.claim) || blank(frame.context)) return none('INSUFFICIENT_EVIDENCE', 'CLAIM_AND_CONTEXT_REQUIRED');
    // Derive this check from graph-owned content so source deletion also purges
    // withdrawn wording. Never retain a separate text-keyed rejection cache.
    if (this.graph.list().some(node => {
      if (node.kind !== 'CANDIDATE' || !node.payload) return false;
      const prior = node.payload as CandidateUnderstanding;
      return ['CORRECT', 'REJECT'].includes(prior.userReviewStatus) && prior.statement === frame.claim && prior.scope.context === frame.context;
    })) return none('USER_CORRECTION_REQUIRED', 'WITHDRAWN_UNDERSTANDING_REQUIRES_REVIEW');
    const selected = [input.currentSourceId, ...input.selectedHistoryIds];
    if (selected.length > 13 || new Set(selected).size !== selected.length) throw Error('Invalid bounded analysis scope');
    if (selected.some(id => frame.excludedSourceIds.includes(id))) return none('NO_CANDIDATE', 'EXCLUDED_SOURCE_NOT_USED');
    if (selected.some(id => this.sourceCorrections.has(id) || this.graph.get(this.sourceNodeId(id))?.validity !== 'CURRENT')) return none('USER_CORRECTION_REQUIRED', 'SOURCE_NOT_CURRENT');
    if (!input.selectedHistoryIds.length) return none('NO_RELEVANT_HISTORY', 'NO_HISTORY_SELECTED');
    const currentSemanticId = this.semantics.get(input.currentSourceId);
    if (!currentSemanticId || this.graph.get(currentSemanticId)?.validity !== 'CURRENT') return none('USER_CORRECTION_REQUIRED', 'SEMANTIC_SOURCE_NOT_CURRENT');
    const currentAction = this.graph.read<SemanticProposal>(currentSemanticId, 'SEMANTIC_PROPOSAL').wire.recommendedInteractionAction;
    if (['STOP_OR_LIMIT', 'WAIT_FOR_MORE', 'ACKNOWLEDGE_ONLY', 'CLARIFY'].includes(currentAction)) return none('NO_CANDIDATE', 'CURRENT_PROVIDER_LIMIT_OR_CLARIFICATION_PENDING');
    if (input.comparisons.length !== selected.length || new Set(input.comparisons.map(c => c.sourceId)).size !== selected.length || input.comparisons.some(c => !selected.includes(c.sourceId))) throw Error('Complete selected-scope comparison required');
    if (input.comparisons.some(c => c.reviewedBy === 'TASK028_DETERMINISTIC')) {
      if (!input.historyAssessment || input.comparisons.some(c => c.reviewedBy !== 'TASK028_DETERMINISTIC')) throw Error('Task028 proposition-bound boundary required');
      const selectedItems: RetrievedHistory[] = selected.map(id => ({ source: this.graph.read<SourceEnvelope>(this.sourceNodeId(id), 'RAW_SOURCE'),
        semantic: this.graph.read<SemanticProposal>(this.semantics.get(id)!, 'SEMANTIC_PROPOSAL'), rank: 0, retrievalScore: 0, signals: [], lane: 'SIMILARITY_OPPORTUNITY' }));
      // Revalidate graph-owned source content and roles. Retrieval scores are never consulted.
      const boundary = input.historyAssessment;
      for (const h of selectedItems) {
        const c = boundary.comparisons.find(c => c.historicalSourceId === h.source.raw.id);
        if (!c) throw Error('Incomplete source comparison');
        h.semanticRevision = c.historicalSemanticRevision;
        h.rank = c.retrieval.rank; h.retrievalScore = c.retrieval.score; h.signals = c.retrieval.signals; h.lane = c.retrieval.lane;
      }
      const bundle: HistoricalRetrievalResponse = { status: 'POTENTIALLY_RELEVANT_HISTORY', indexState: 'READY', pending: 0, current: selectedItems[0], results: selectedItems.slice(1), trace: {} };
      const checked = evaluateHistory(bundle, createReasoningProposition(selectedItems[0], frame), boundary.limits);
      if (JSON.stringify(checked) !== JSON.stringify(boundary) || JSON.stringify(assessmentReceipts(checked, selectedItems)) !== JSON.stringify(input.comparisons)) throw Error('Forged/stale Task028 assessment');
      if (frame.scope !== 'POSSIBLE_RECURRING_PATTERN') return none('INSUFFICIENT_EVIDENCE', 'SCOPE_NOT_IMPLEMENTED_BY_BOUNDED_RECURRENCE');
      if (checked.outcome === 'NO_USABLE_EVIDENCE') return none('NO_CANDIDATE', 'NO_USABLE_EVIDENCE');
    } else if (input.historyAssessment) throw Error('Comparison boundary cannot be bypassed');
    const relevance = this.link(input.currentSourceId, [frame.relevanceItemId]);
    if (!relevance.items.some(item => item.perspective === 'user' && item.modality === 'reported' && ['reflection', 'thought', 'decision', 'reason', 'emotion', 'experiencedState', 'explicitBelief', 'opinion', 'value'].includes(item.kind))) return none('NO_CANDIDATE', 'SELF_RELEVANT_MATERIAL_NOT_ESTABLISHED');
    if (frame.claim !== relevance.items[0].support.excerpt) return none('INSUFFICIENT_EVIDENCE', 'CLAIM_MUST_RETAIN_USER_WORDING_NOT_NEW_SYSTEM_CAUSE');
    const entries: EvidenceEntry[] = [];
    const connections: string[] = [];
    const dependencies: string[] = [];
    // Validate all receipts before making any derived node or partial Evidence Set.
    for (const receipt of input.comparisons) {
      this.validateComparison(receipt);
      const source = this.link(receipt.sourceId, receipt.itemIds);
      const assessment = input.historyAssessment?.assessments.find(a => a.sourceId === receipt.sourceId);
      entries.push({ ...(assessment ? { assessmentId: assessment.assessmentId, propositionId: assessment.propositionId, evidenceLineageId: assessment.evidenceLineageId } : {}), role: receipt.role, source, rationale: receipt.reason, context: receipt.context,
        independentSupportEligible: source.origin === 'USER_VOLUNTEERED' && !!source.episodeId &&
          !source.elicitedBy && source.items.every(item => item.perspective === 'user' && item.modality === 'reported') });
    }
    // Every derived representation remains one lineage; roles/conflicts are retained.
    const seenLineages = new Set<string>();
    for (const entry of entries) {
      const lineage = entry.source.episodeId ? `episode:${entry.source.episodeId}` : `raw:${entry.source.sourceId}`;
      entry.evidenceLineageId = lineage;
      if (entry.role === 'SUPPORTING' && entry.independentSupportEligible) {
        if (seenLineages.has(lineage)) entry.independentSupportEligible = false;
        seenLineages.add(lineage);
      }
    }
    const groundingId = this.graph.add('GROUNDING', { frame, comparisons: input.comparisons, ...(input.historyAssessment ? { historyAssessment: input.historyAssessment } : {}) }, [...new Set(entries.map(e => e.source.semanticNodeId))]);
    dependencies.push(groundingId);
    for (const entry of entries.filter(e => e.source.sourceId !== input.currentSourceId)) {
      const receipt = input.comparisons.find(c => c.sourceId === entry.source.sourceId)!;
      const connection: Connection = { id: '', disposition: 'POTENTIALLY_RELEVANT_HISTORY', currentSourceId: input.currentSourceId,
        historicalSourceId: entry.source.sourceId, aspect: receipt.aspect, whyRelevant: receipt.reason,
        interpretationOrigin: receipt.reviewedBy, evidenceRole: receipt.role, context: receipt.context, source: entry.source };
      const id = this.graph.add('CONNECTION', connection, [groundingId, entry.source.semanticNodeId]);
      connections.push(id); dependencies.push(id);
    }
    const evidence: EvidenceSet = { id: '', claim: frame.claim, frame, currentSourceId: input.currentSourceId, examinedSourceIds: selected,
      entries, selectedScopeComplete: true, authority: 'UNCONFIRMED' };
    const evidenceSetId = this.graph.add('EVIDENCE_SET', evidence, dependencies);
    evidence.id = evidenceSetId;
    const reasoning = reasonBoundedEvidence(evidence);
    // Material provider unknowns remain available; they cannot be filled by a receipt.
    for (const entry of entries) {
      const semantic = this.graph.read<SemanticProposal>(entry.source.semanticNodeId, 'SEMANTIC_PROPOSAL');
      reasoning.unknowns.push(...(semantic.wire.unknowns ?? []).map(u => `${entry.source.sourceId}: ${u.description}`));
      if (semantic.wire.unknowns?.some(u => !u.canSafelyRemain) && !['CONFLICTING_EVIDENCE', 'USER_CORRECTION_REQUIRED'].includes(reasoning.outcome)) reasoning.outcome = 'INSUFFICIENT_EVIDENCE';
    }
    const reasoningProposalId = this.graph.add('REASONING_PROPOSAL', reasoning, [evidenceSetId]);
    const result: PipelineResult = { outcome: reasoning.outcome, connections, evidenceSetId, reasoningProposalId, selfModelChanged: false };
    if (reasoning.outcome !== 'CANDIDATE_PROPOSED') return result;
    const related = input.relatedCandidateId ? this.graph.get(input.relatedCandidateId) : undefined;
    if (input.relatedCandidateId && related?.kind !== 'CANDIDATE') throw Error('Related object must be a real Candidate, not evidence');
    const candidate: CandidateUnderstanding = { candidateId: '', proposer: 'SYSTEM', statement: frame.claim, statementKind: 'RECURRENT_USER_REPORT_WITHIN_SELECTED_SCOPE',
      scope: { kind: frame.scope, context: frame.context, selectedSourceIds: selected, reportedDates: reasoning.temporalOrder },
      supportingEvidence: reasoning.eligibleSupportingSourceIds, counterevidence: entries.filter(e => e.role === 'COUNTEREVIDENCE').map(e => e.source.sourceId),
      contextDifferences: entries.filter(e => e.role === 'CONTEXT_DIFFERENCE' || e.context === 'DIFFERENT_CONTEXT').map(e => e.source.sourceId),
      unknowns: reasoning.unknowns, epistemicStatus: 'TENTATIVE_SELECTED_EXPERIENCES_ONLY', createdAt: this.clock(),
      relatedCandidate: input.relatedCandidateId, userReviewStatus: 'PENDING', reasoningProposalId, selfModelWriteAuthorized: false };
    if (related && related.validity !== 'CURRENT') candidate.supersedes = related.id;
    // A related current proposal is a dependency for invalidation, NEVER support.
    result.candidateId = this.graph.add('CANDIDATE', candidate, [reasoningProposalId, ...(related?.validity === 'CURRENT' ? [related.id] : [])], undefined, related?.validity !== 'CURRENT' && related ? [related.id] : []);
    return result;
  }

  private validateComparison(receipt: ComparisonReceipt): void {
    if (!roles.includes(receipt.role) || blank(receipt.reason) || !['SAME_REVIEWED_CONTEXT', 'DIFFERENT_CONTEXT', 'UNKNOWN_CONTEXT'].includes(receipt.context) || !['USER', 'CONTROLLED_ENGINEERING_FIXTURE', 'LOCAL_RETRIEVAL_UNREVIEWED', 'TASK028_DETERMINISTIC'].includes(receipt.reviewedBy)) throw Error('Invalid controlled comparison');
    if (receipt.reviewedBy === 'LOCAL_RETRIEVAL_UNREVIEWED' && (receipt.role !== 'UNKNOWN' || receipt.context !== 'UNKNOWN_CONTEXT')) throw Error('Retrieval similarity is not evidence');
    if (!['SITUATION', 'EMOTION', 'RESPONSE', 'DECISION', 'REASON', 'OUTCOME'].includes(receipt.aspect)) throw Error('Invalid comparison aspect');
    if (receipt.role === 'CONTEXT_DIFFERENCE' && receipt.context !== 'DIFFERENT_CONTEXT') throw Error('Context difference must remain explicit');
  }

  candidate(id: string): CandidateUnderstanding {
    return { ...this.graph.read<CandidateUnderstanding>(id, 'CANDIDATE'), candidateId: id };
  }

  review(id: string, action: ReviewAction, note?: string, correction?: SourceEnvelope): ReviewEvent {
    if (!actions.includes(action)) throw Error('Invalid review action');
    this.candidate(id); // current-only; ACCEPT never promotes evidence or durable state
    if (action === 'CORRECT' && (!correction || blank(note ?? ''))) throw Error('Correction source and actual wording required');
    if (action !== 'CORRECT' && correction) throw Error('Correction cannot be disguised as acceptance');
    let correctionEventId: string | undefined;
    if (action === 'CORRECT') {
      if (note !== correction!.raw.text) throw Error('Correction note must be the saved original words');
      correctionEventId = this.correct(id, correction!);
    } else this.graph.updateReview(id, action);
    const event: ReviewEvent = { id: '', candidateId: id, action, note, createdAt: this.clock(), authority: 'USER_REVIEW_NOT_INDEPENDENT_EVIDENCE', correctionEventId };
    // CORRECT itself depends on its new raw correction, not on invalidated proof.
    const eventId = this.graph.add('REVIEW_EVENT', event, correctionEventId ? [correctionEventId] : [id], undefined, correctionEventId ? [id] : []);
    if (action === 'REJECT') {
      this.graph.invalidate(id, 'USER_REJECTED');
    }
    return { ...event, id: eventId };
  }

  correct(targetId: string, correction: SourceEnvelope): string {
    const target = this.graph.get(targetId);
    if (!target || target.validity !== 'CURRENT') throw Error('Correction target is not current');
    if (correction.origin !== 'USER_CORRECTED_INTERPRETATION' || correction.elicitedBy?.questionOrProposalId !== targetId) throw Error('Explicit correction provenance required');
    this.registerSource(correction);
    if (target.kind === 'CANDIDATE') {
      this.graph.updateReview(targetId, 'CORRECT');
    }
    const affectedNodeIds = this.graph.invalidate(targetId, 'USER_CORRECTION');
    if (target.kind === 'RAW_SOURCE') this.sourceCorrections.add((target.payload as SourceEnvelope).raw.id);
    const event: CorrectionEvent = { id: '', targetId, correctionSourceId: correction.raw.id, createdAt: this.clock(), kind: 'USER_CORRECTION', affectedNodeIds };
    return this.graph.add('CORRECTION_EVENT', event, [this.sourceNodeId(correction.raw.id)], undefined, [targetId]);
  }
}
