import { adaptSemanticWire } from './semantic_wire_v3';
import type { WireV3 } from './semantic_wire_v3';
import type { AnalysisFrame, ComparisonReceipt } from './candidate_reasoning_contract';
import type { RetrievedHistory, HistoricalRetrievalResponse } from './historical_retrieval';

export const dimensions = ['SITUATION', 'PEOPLE', 'DECISION', 'EMOTION', 'EXPERIENCED_STATE', 'BEHAVIOR', 'REASON', 'OUTCOME', 'RESTRICTION'] as const;
export type Dimension = typeof dimensions[number];
export type Fit = 'MATCH' | 'PARTIAL_MATCH' | 'DIFFERENT' | 'UNKNOWN' | 'NOT_APPLICABLE';
type Item = NonNullable<WireV3['items']>[number];
export interface Basis { sourceId: string; itemId: string; semanticRevision?: number; key: string }
export interface DimensionComparison { dimension: Dimension; fit: Fit; current: Basis[]; historical: Basis[]; rule: string }
export interface ComparisonLimits { historyAllowed: boolean; excludedSources: string[]; excludedTopics: string[] }
export interface SourceComparison {
  comparisonId: string; currentSourceId: string; historicalSourceId: string;
  currentSemanticRevision?: number; historicalSemanticRevision?: number;
  dimensions: DimensionComparison[]; permitted: boolean; restrictionReason: string;
  temporal: { currentCapturedAt: number; historicalCapturedAt: number; captureDistanceMs: number;
    currentReportedDate?: string; historicalReportedDate?: string; eventOrder: 'OLDER' | 'SAME_DATE' | 'NEWER' | 'UNKNOWN' };
  retrieval: { rank: number; score: number; signals: string[]; lane: RetrievedHistory['lane'] };
  authority: 'SOURCE_COMPARISON_NOT_EVIDENCE';
}
export interface ReasoningProposition {
  propositionId: string; statement: string; scope: AnalysisFrame; sourceBasis: Basis[];
  target: { kind: string; key: string; itemId: string }; conditions: Basis[];
  origin: 'TASK024_SOURCE_BOUNDED_PROPOSITION';
}
export interface EvidenceAssessment {
  assessmentId: string; propositionId: string; comparisonId: string; sourceId: string;
  evidenceLineageId: string; role: 'SUPPORTING' | 'COUNTEREVIDENCE' | 'CONTEXT_DIFFERENCE' | 'TEMPORALLY_INFORMATIVE' | 'UNKNOWN';
  fit: 'DIRECT' | 'PARTIAL' | 'UNKNOWN'; reason: string; itemIds: string[]; usable: boolean;
}
export interface HistoryAssessmentBundle {
  version: 'HC-v1'; limits: ComparisonLimits; proposition?: ReasoningProposition;
  comparisons: SourceComparison[]; assessments: EvidenceAssessment[]; outcome: 'ASSESSED' | 'NO_USABLE_EVIDENCE';
}
export const normalized = (s: string) => s.toLowerCase().replace(/[\s.,!?;:，。！？；：'"“”‘’]/gu, '');

// Deliberately tiny literal source-fit rules. Meaning-only matches remain PARTIAL.
// No hidden motive, behavior->emotion or state->emotion transformations.
export function sourceKey(i: Item): string {
  const t = normalized(i.support.excerpt);
  if (i.kind === 'event') {
    if (['课很多', '课程很多', '这学期课很多', '这学期课程很多', 'my course load is high', 'course load is high', 'heavy coursework'].some(x => t === normalized(x))) return 'context:academic-load:high';
    if (['没什么课', '当时没什么课', '没有课程负担', 'my course load is low', 'course load is low', 'no coursework'].some(x => t === normalized(x))) return 'context:academic-load:low';
  }
  if (i.kind === 'decision') {
    for (const [choice, chinese, english] of [['decline', '我拒绝了', 'I declined the'], ['accept', '我接受了', 'I accepted the']]) {
      // Bind polarity AND object. Do not collapse extra work, a party and an
      // unspecified offer, or discard a qualifier embedded in the same item.
      if ([`${chinese}额外的工作机会`, `${english} extra work offer`, `${english} extra work opportunity`].some(x => normalized(x) === t)) return `decision:${choice}:extra-work-opportunity`;
    }
  }
  return `${i.kind}:${normalized(i.support.excerpt)}`;
}
function validItems(h: RetrievedHistory): Item[] {
  if (!h.semantic) return [];
  adaptSemanticWire(h.semantic.wire, h.source.raw);
  return (h.semantic.wire.items ?? []).filter(i => i.perspective === 'user' && i.modality === 'reported' &&
    (i.kind !== 'emotion' || /\b(sad|angry|afraid|anxious|relieved|happy|frustrated)\b|伤心|生气|难过|害怕|焦虑|轻松|开心|委屈|气炸/u.test(i.support.excerpt.toLowerCase())));
}
function basis(h: RetrievedHistory, i: Item, key = sourceKey(i)): Basis {
  return { sourceId: h.source.raw.id, itemId: i.id, ...(h.semanticRevision === undefined ? {} : { semanticRevision: h.semanticRevision }), key };
}
function feature(h: RetrievedHistory, dimension: Dimension): Basis[] {
  const items = validItems(h);
  if (dimension === 'RESTRICTION') return [];
  const kinds: Partial<Record<Dimension, string>> = { SITUATION: 'event', DECISION: 'decision', EMOTION: 'emotion', EXPERIENCED_STATE: 'experiencedState', REASON: 'reason', OUTCOME: 'outcome' };
  if (dimension === 'PEOPLE') return items.flatMap(i => [...i.support.excerpt.matchAll(/\b(my (?:mother|father|parent|colleague|partner|friend))\b|我(?:妈妈|爸爸|同事|伴侣|朋友)/giu)].map(m => basis(h, i, `person:${normalized(m[0])}`)));
  if (dimension === 'BEHAVIOR') return items.filter(i => i.kind === 'event' && /\b(cried|crying|shaking|broke|left|stopped)\b|哭了|流泪|发抖|摔了|离开了|停止了/u.test(i.support.excerpt.toLowerCase())).map(i => basis(h, i));
  return items.filter(i => i.kind === kinds[dimension]).map(i => basis(h, i));
}
function opposed(a: string, b: string): boolean {
  return (a === 'decision:accept:extra-work-opportunity' && b === 'decision:decline:extra-work-opportunity') || (a === 'decision:decline:extra-work-opportunity' && b === 'decision:accept:extra-work-opportunity') ||
    (a === 'context:academic-load:high' && b === 'context:academic-load:low') || (a === 'context:academic-load:low' && b === 'context:academic-load:high');
}
function compareDimension(c: RetrievedHistory, h: RetrievedHistory, dimension: Dimension): DimensionComparison {
  const current = feature(c, dimension), historical = feature(h, dimension);
  if (dimension === 'RESTRICTION') return { dimension, current, historical, fit: 'NOT_APPLICABLE', rule: 'CURRENT_ACCESS_LIMIT_CHECKED_SEPARATELY' };
  let fit: Fit = 'UNKNOWN', rule = 'MISSING_OR_INCOMPARABLE_SOURCE_SUPPORTED_CONTENT';
  if (current.length && historical.length) {
    const a = [...new Set(current.map(b => b.key))].sort(), b = [...new Set(historical.map(b => b.key))].sort();
    if (JSON.stringify(a) === JSON.stringify(b)) { fit = 'MATCH'; rule = 'EXACT_REPORTED_SOURCE_FIT'; }
    else if (a.some(x => b.includes(x))) { fit = 'PARTIAL_MATCH'; rule = 'SHARED_CONTENT_WITH_UNMATCHED_CONTEXT'; }
    else if (a.some(x => b.some(y => opposed(x, y)))) { fit = 'DIFFERENT'; rule = 'EXPLICIT_OPPOSITE_SOURCE_CONTENT'; }
    else {
      const ci = validItems(c).filter(i => current.some(x => x.itemId === i.id));
      const hi = validItems(h).filter(i => historical.some(x => x.itemId === i.id));
      if (ci.some(x => hi.some(y => normalized(x.meaning) === normalized(y.meaning)))) { fit = 'PARTIAL_MATCH'; rule = 'PROPOSED_MEANING_OVERLAP_NOT_DIRECT_SOURCE_FIT'; }
      // Explicit context differs in wording; do not pretend different wording proves
      // different lived contexts. The differing grounded items are still retained.
    }
  }
  return { dimension, fit, current, historical, rule };
}
const topicWords: Record<string, RegExp> = { work: /\b(work|job|office|career)\b|工作|职场/iu, study: /\b(class|course|study|semester)\b|课程|学业|学期/iu, exercise: /\b(exercise|gym|running)\b|锻炼|健身/iu };
export function comparisonPermitted(c: RetrievedHistory, h: RetrievedHistory, limits: ComparisonLimits): boolean {
  return limits.historyAllowed && !limits.excludedSources.includes(h.source.raw.id) && !limits.excludedSources.includes(c.source.raw.id) &&
    !limits.excludedTopics.some(t => (topicWords[t] ?? new RegExp(t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'iu')).test(h.source.raw.text)) &&
    !/别(?:翻|拿|比较).{0,16}(?:以前|历史|工作)|(?:do not|don't) (?:compare|use|search).{0,16}(?:history|past|work)/iu.test(c.source.raw.text) &&
    c.semantic?.wire.recommendedInteractionAction === 'NO_QUESTION';
}
export function compareSources(c: RetrievedHistory, h: RetrievedHistory, limits: ComparisonLimits): SourceComparison {
  const permitted = comparisonPermitted(c, h, limits), a = c.source.reportedTime?.isoDate, b = h.source.reportedTime?.isoDate;
  return { comparisonId: `comparison:${encodeURIComponent(c.source.raw.id)}:${encodeURIComponent(h.source.raw.id)}`, currentSourceId: c.source.raw.id, historicalSourceId: h.source.raw.id,
    ...(c.semanticRevision === undefined ? {} : { currentSemanticRevision: c.semanticRevision }), ...(h.semanticRevision === undefined ? {} : { historicalSemanticRevision: h.semanticRevision }),
    dimensions: permitted ? dimensions.map(d => compareDimension(c, h, d)) : [], permitted, restrictionReason: permitted ? 'CURRENT_SCOPE_ALLOWED' : 'CURRENT_SCOPE_BLOCKED',
    temporal: { currentCapturedAt: c.source.raw.submittedAtMs, historicalCapturedAt: h.source.raw.submittedAtMs,
      captureDistanceMs: c.source.raw.submittedAtMs - h.source.raw.submittedAtMs,
      ...(a ? { currentReportedDate: a } : {}), ...(b ? { historicalReportedDate: b } : {}), eventOrder: !a || !b ? 'UNKNOWN' : b < a ? 'OLDER' : b > a ? 'NEWER' : 'SAME_DATE' },
    retrieval: { rank: h.rank, score: h.retrievalScore, signals: [...h.signals], lane: h.lane }, authority: 'SOURCE_COMPARISON_NOT_EVIDENCE' };
}
/** Called only by Task024's bounded proposition constructor. Context must be actual
 * event content, not a goal string or existing Self Model conclusion. */
export function propositionBasis(c: RetrievedHistory, frame: AnalysisFrame): Omit<ReasoningProposition, 'propositionId' | 'origin'> | undefined {
  const items = validItems(c), target = items.find(i => i.id === frame.relevanceItemId);
  const conditions = feature(c, 'SITUATION');
  if (!target || target.support.excerpt !== frame.claim || !conditions.length || !['decision', 'emotion', 'experiencedState', 'thought', 'reflection'].includes(target.kind) ||
    !frame.explicitlyRequested || !frame.historyAllowed || !frame.context.trim() || !frame.goal.trim()) return undefined;
  return { statement: frame.claim, scope: structuredClone(frame), target: { kind: target.kind, key: sourceKey(target), itemId: target.id },
    conditions, sourceBasis: [...conditions, basis(c, target)] };
}
export function assessEvidence(p: ReasoningProposition | undefined, comparison: SourceComparison, h: RetrievedHistory): EvidenceAssessment | undefined {
  if (!p) return undefined; // Never create unbound "support".
  const a: EvidenceAssessment = { assessmentId: `assessment:${encodeURIComponent(p.propositionId)}:${encodeURIComponent(h.source.raw.id)}`, propositionId: p.propositionId,
    comparisonId: comparison.comparisonId, sourceId: h.source.raw.id, evidenceLineageId: h.source.episodeId ? `episode:${h.source.episodeId}` : `raw:${h.source.raw.id}`,
    role: 'UNKNOWN', fit: 'UNKNOWN', reason: 'NO_DIRECT_COMPARABLE_SOURCE_FIT', itemIds: [], usable: false };
  if (!comparison.permitted) { a.reason = 'CURRENT_SCOPE_BLOCKED'; return a; }
  const currentKeys = p.conditions.map(b => b.key).sort();
  const context = comparison.dimensions.find(d => d.dimension === 'SITUATION')!;
  const historicalKeys = [...new Set(context.historical.map(b => b.key))].sort();
  if (JSON.stringify([...new Set(currentKeys)]) !== JSON.stringify(historicalKeys)) {
    a.reason = context.historical.length ? 'CONTEXT_NOT_ESTABLISHED_AS_SAME' : 'HISTORICAL_CONTEXT_UNKNOWN';
    a.role = context.fit === 'DIFFERENT' ? 'CONTEXT_DIFFERENCE' : 'UNKNOWN';
    if (a.role === 'CONTEXT_DIFFERENCE') { a.fit = 'PARTIAL'; a.itemIds = context.historical.map(b => b.itemId); a.usable = true; }
    return a;
  }
  // Additional explicitly reported context/reason/state differences constrain transfer.
  if (comparison.dimensions.some(d => ['REASON', 'EXPERIENCED_STATE', 'PEOPLE'].includes(d.dimension) && d.current.length && d.historical.length && d.fit !== 'MATCH')) {
    a.role = 'CONTEXT_DIFFERENCE'; a.fit = 'PARTIAL'; a.reason = 'EXPLICIT_ADDITIONAL_CONTEXT_DIFFERS';
    a.itemIds = validItems(h).map(i => i.id); a.usable = true; return a;
  }
  // General choice-state inference is unqualified (Task045). Keep the original
  // closed whole-excerpt rules; other decisions need explicit USER comparison.
  if (p.target.kind === 'decision' && !['decision:accept:extra-work-opportunity','decision:decline:extra-work-opportunity'].includes(p.target.key)) {
    a.reason = 'GENERAL_DECISION_STATUS_REQUIRES_USER_REVIEW'; return a;
  }
  const items = validItems(h).filter(i => i.kind === p.target.kind);
  const match = items.filter(i => sourceKey(i) === p.target.key);
  const counter = items.filter(i => opposed(sourceKey(i), p.target.key));
  if (match.length && counter.length) { a.reason = 'SOURCE_CONTAINS_CONFLICTING_TARGET_REPORTS'; return a; }
  if (match.length || counter.length) {
    a.role = counter.length ? 'COUNTEREVIDENCE' : 'SUPPORTING'; a.fit = 'DIRECT'; a.reason = counter.length ? 'SAME_EXPLICIT_CONTEXT_OPPOSITE_DECISION' : 'SAME_EXPLICIT_CONTEXT_SAME_REPORTED_TARGET';
    a.itemIds = validItems(h).map(i => i.id); a.usable = true;
  }
  return a;
}
export function assessmentReceipts(b: HistoryAssessmentBundle, selected: RetrievedHistory[]): ComparisonReceipt[] {
  return selected.map(h => {
    const a = b.assessments.find(x => x.sourceId === h.source.raw.id);
    return { sourceId: h.source.raw.id, itemIds: a?.itemIds.length ? a.itemIds : (h.semantic?.wire.items ?? []).map(i => i.id),
      role: a?.role === 'TEMPORALLY_INFORMATIVE' ? 'UNKNOWN' : a?.role ?? 'UNKNOWN', aspect: b.proposition?.target.kind === 'emotion' ? 'EMOTION' : b.proposition?.target.kind === 'decision' ? 'DECISION' : 'RESPONSE', reason: a?.reason ?? 'NO_SOURCE_GROUNDED_PROPOSITION',
      context: a?.role === 'CONTEXT_DIFFERENCE' ? 'DIFFERENT_CONTEXT' : a?.fit === 'DIRECT' ? 'SAME_REVIEWED_CONTEXT' : 'UNKNOWN_CONTEXT', reviewedBy: 'TASK028_DETERMINISTIC' };
  });
}
export function evaluateHistory(bundle: HistoricalRetrievalResponse, p: ReasoningProposition | undefined, limits: ComparisonLimits): HistoryAssessmentBundle {
  if (!bundle.current) throw Error('CURRENT_SOURCE_REQUIRED');
  const selected = [bundle.current, ...bundle.results];
  const comparisons = selected.map(h => compareSources(bundle.current!, h, limits));
  const assessments = selected.flatMap((h, i) => assessEvidence(p, comparisons[i], h) ?? []);
  return { version: 'HC-v1', limits: structuredClone(limits), ...(p ? { proposition: p } : {}), comparisons, assessments,
    outcome: assessments.some(a => a.usable && a.sourceId !== bundle.current!.source.raw.id) ? 'ASSESSED' : 'NO_USABLE_EVIDENCE' };
}
