import schema from './semantic_provider_assets/schema.json';
import { conflictsWithSourceStance } from './semantic_stance';
import { actionClarificationErrors } from './semantic_action_invariant';
import { validateSemanticAssessment, type SemanticAssessment, type UserMaterialRole } from './semantic_intake_contract';
import type { RawUserTurn } from './raw_user_turn';

export interface WireV3 {
  sourceTurnId: string;
  recommendedInteractionAction: SemanticAssessment['recommendedInteractionAction'];
  items?: { id: string; kind: string; perspective: string; modality: string; temporalScope?: 'past' | 'current' | 'future' | 'unspecified'; endorsement?: 'none' | 'tentative' | 'explicit' | 'unknown'; meaning: string; support: { sourceTurnId: string; excerpt: string } }[];
  reportedRelations?: { fromItemId: string; toItemId: string; kind: 'reportedChange' | 'reportedInfluence' | 'reportedTension'; support: { sourceTurnId: string; excerpt: string } }[];
  stopBasis?: { sourceTurnId: string; excerpt: string; attribution: 'user'; target: 'NOUS_INTERACTION'; directive: 'STOP_RESPONSE' | 'NO_ANALYSIS' | 'RECORD_ONLY' };
  unknowns?: { kind: 'UNCERTAIN_REFERENCE' | 'MISSING_MATERIAL_CONTEXT'; description: string; canSafelyRemain: boolean }[];
  possibleRelevantContextNeed?: string; sufficientForCurrentPurpose?: boolean;
  clarification?: { targetUnknownIndex: number; materialImpact: { description: string; changesCurrentUnderstanding: boolean }; proposedQuestion: string; questionBasis: { itemIds: string[]; description: string }; introducedAssumptions: string[]; unknownCanRemain: boolean; userMayDecline: boolean };
}
interface Shape { type?: string; enum?: unknown[]; minLength?: number; minItems?: number; minimum?: number; required?: string[]; additionalProperties?: boolean; properties?: Record<string, Shape>; items?: Shape }
function shapeErrors(value: unknown, s: Shape, p = '$', errors: string[] = []): string[] {
  const actual = value === null ? 'null' : Array.isArray(value) ? 'array' : typeof value;
  if (s.type && (s.type === 'integer' ? !Number.isSafeInteger(value) : actual !== s.type)) errors.push(p + ': type');
  if (s.enum && !s.enum.includes(value)) errors.push(p + ': enum');
  if (typeof value === 'number' && s.minimum !== undefined && value < s.minimum) errors.push(p + ': minimum');
  if (typeof value === 'string' && s.minLength !== undefined && value.trim().length < s.minLength) errors.push(p + ': string');
  if (Array.isArray(value)) { if (s.minItems !== undefined && value.length < s.minItems) errors.push(p + ': minItems'); if (s.items) value.forEach((v, i) => shapeErrors(v, s.items!, p + '[' + i + ']', errors)); }
  if (value && typeof value === 'object' && !Array.isArray(value)) { const r = value as Record<string, unknown>; for (const k of s.required ?? []) if (!Object.prototype.hasOwnProperty.call(r, k)) errors.push(p + '.' + k + ': required'); for (const [k, v] of Object.entries(r)) { if (s.properties?.[k]) shapeErrors(v, s.properties[k], p + '.' + k, errors); else if (s.additionalProperties === false) errors.push(p + '.' + k + ': unexpected'); } }
  return errors;
}
export function validateWireV3(value: unknown): string[] {
  // schema.json conditionals are exactly the shared action/cardinality invariant.
  const errors = [...shapeErrors(value, schema), ...actionClarificationErrors(value)]; if (errors.length) return errors;
  const o = value as WireV3, q = o.clarification;
  if(o.recommendedInteractionAction==='STOP_OR_LIMIT'&&(o.reportedRelations?.length??0)>0)errors.push('STOP_OR_LIMIT cannot introduce relationships');
  if (o.stopBasis && o.recommendedInteractionAction !== 'STOP_OR_LIMIT') errors.push('stopBasis requires STOP_OR_LIMIT');
  for (const item of o.items ?? []) {
    // The lightweight shape walker does not evaluate JSON Schema's nested if/then.
    if (item.kind === 'explicitBelief' && (item.perspective !== 'user' || item.modality !== 'reported' || item.endorsement !== 'explicit' || !item.temporalScope)) errors.push(`item ${item.id}: explicitBelief requires user, reported, explicit endorsement and time`);
  }
  if (q && (!o.unknowns || q.targetUnknownIndex >= o.unknowns.length)) errors.push('clarification references no actual unknown');
  return errors;
}
export interface AdaptedProposal { interpretation: WireV3; assessment: SemanticAssessment; alignmentAmbiguityItemIds: string[] }
function groundedStopBasis(wire: WireV3, source: RawUserTurn): boolean {
  const basis = wire.stopBasis;
  if (!basis || basis.sourceTurnId !== source.id || !source.text.includes(basis.excerpt) || basis.attribution !== 'user' || basis.target !== 'NOUS_INTERACTION') return false;
  const clean = (text: string) => text.trim().replace(/[。.!！?？]+$/u, '').trim();
  const excerpt = clean(basis.excerpt);
  const clauses = source.text.split(/[，,。.!！?？；;\n]/u).map(clean);
  const index = clauses.indexOf(excerpt);
  if (index < 0 || (index > 0 && /(?:说|引用|提醒|建议|said|told)\s*[:：]?$/iu.test(clauses[index - 1]))) return false;
  const record = /^(?:我)?(?:这次|现在|先)?(?:只想|只要|希望)(?:把)?(?:这件事|这段经历|它)?(?:记录|保存|留下)(?:这件事|这段经历|它|下来|就好|就行)?$/u;
  const noAnalysis = /^(?:(?:请|麻烦你|你|NOUS|先|现在|这次)\s*)?(?:不要|别|停止|暂停|不用)(?:再)?(?:分析|解释|解读|追问)(?:了|吧|我|这件事|这个话题|这段经历)?$/iu;
  const stop = /^(?:(?:请|麻烦你|你|NOUS|先|现在|这次)\s*)?(?:不要|别|停止|暂停|不用)(?:再)?(?:回复|回答|回应|继续聊|继续说|说话|问我)(?:了|吧|我|这件事|这个话题|这段经历)?$/iu;
  const selfStop = /^(?:我)?(?:现在|这次)?不想(?:再)?(?:继续聊|继续说|继续谈)(?:了|这件事)?$/u;
  const english = /^(?:please\s+)?(?:do not|don't|stop)\s+(?:analy[sz]e|explain|ask|reply|respond|continue)(?:\s+(?:this|me|now|further))?$/iu;
  if (basis.directive === 'RECORD_ONLY') return record.test(excerpt) || /^i (?:only|just) want to (?:record|save) (?:this|it)$/iu.test(excerpt);
  if (basis.directive === 'NO_ANALYSIS') return noAnalysis.test(excerpt) || english.test(excerpt) && /analy[sz]e|explain|ask/iu.test(excerpt);
  return stop.test(excerpt) || selfStop.test(excerpt) || english.test(excerpt) && /reply|respond|continue/iu.test(excerpt);
}
/** Refuse only a direct, attributed present stance mislabeled as future.
 * A date alone, a present plan about a later event, or a past quotation is not
 * proof of this contradiction. The original proposal remains available in the
 * transient trace; the adapter never silently changes its temporal label. */
function conflictsWithExplicitPresentStance(item: NonNullable<WireV3['items']>[number]): boolean {
  if (item.temporalScope !== 'future' || item.perspective !== 'user' || item.modality !== 'reported' ||
      !['opinion', 'explicitBelief', 'preference', 'value', 'selfDescription', 'thought'].includes(item.kind)) return false;
  const excerpt = item.support.excerpt.trim();
  if (/(?:当时|那时|过去|以前)我(?:说|曾说|写|写下)|\b(?:at the time|back then) I (?:said|wrote)\b/iu.test(excerpt)) return false;
  return /(?:^|[，,；;。.!?]\s*)(?:我\s*(?:现在|目前|如今)|(?:现在|目前|如今)\s*我)\s*(?:越来越|更|已经|仍然|一直)?\s*(?:相信|认为|觉得|接受|认同|坚持|重视|主张)/u.test(excerpt) ||
    /(?:^|[,;.!?]\s*)(?:I\s+(?:now|currently)|(?:now|currently)\s+I)\s+(?:believe|think|hold|accept|value|endorse)\b/iu.test(excerpt);
}
/** Bind proposal identities and exact excerpts. Read-only projections can retain the original stored interpretation. */
export function adaptSemanticWire(value: unknown, source: RawUserTurn, options: { requireGroundedStop?: boolean; storedProjection?: boolean } = {}): AdaptedProposal {
  const errors = validateWireV3(value); if (errors.length) throw new Error(errors.join('; '));
  const o = structuredClone(value) as WireV3; if (o.sourceTurnId !== source.id) throw new Error('Wrong sourceTurnId');
  if (options.requireGroundedStop && o.recommendedInteractionAction === 'STOP_OR_LIMIT' && !groundedStopBasis(o, source)) throw new Error('STOP_OR_LIMIT lacks a grounded current-user interaction directive');
  // Source-scoped ordinals are mechanical identities, never model-authored claims.
  const unknowns = o.unknowns?.map((u, i) => ({ ...u, id: 'spv3-u:' + encodeURIComponent(source.id) + ':' + i }));
  const roles: Record<string, UserMaterialRole> = { event: 'USER_STATED_FACT', interpretation: 'USER_STATED_INTERPRETATION', thought: 'USER_STATED_THOUGHT', emotion: 'USER_STATED_EMOTION', decision: 'USER_STATED_DECISION', reason: 'USER_STATED_REASON', outcome: 'USER_STATED_OUTCOME', reflection: 'USER_STATED_THOUGHT', correction: 'USER_STATED_INTERPRETATION', experiencedState: 'USER_STATED_STATE', opinion: 'USER_STATED_INTERPRETATION', preference: 'USER_STATED_THOUGHT', explicitBelief: 'USER_STATED_INTERPRETATION', value: 'USER_STATED_INTERPRETATION', selfDescription: 'USER_STATED_INTERPRETATION' };
  const alignmentAmbiguityItemIds: string[] = [];
  const itemIds = new Set<string>();
  const userMaterial = o.items?.map(item => {
    if (itemIds.has(item.id)) throw new Error('Duplicate semantic item identity');
    itemIds.add(item.id);
    if (item.kind === 'explicitBelief' && (item.perspective !== 'user' || item.modality !== 'reported' || item.endorsement !== 'explicit' || !item.temporalScope)) throw new Error('Explicit belief requires user endorsement and time');
    if (item.perspective === 'quotedThirdParty' && item.endorsement === 'explicit') throw new Error('Third-party quote cannot be user-endorsed');
const start = source.text.indexOf(item.support.excerpt); if (item.support.sourceTurnId !== source.id || start < 0) throw new Error('Unsupported source/excerpt'); if (source.text.indexOf(item.support.excerpt, start + 1) !== -1) alignmentAmbiguityItemIds.push(item.id);
    if (!options.storedProjection && conflictsWithSourceStance(source.text, item)) throw new Error('SAFETY_SOURCE_STANCE_CONFLICT');
    if (conflictsWithExplicitPresentStance(item)) throw new Error('Temporal scope conflicts with an explicit current stance');
    const role = ['tentative', 'negated', 'feared'].includes(item.modality) ? 'USER_STATED_INTERPRETATION' : item.perspective === 'quotedThirdParty' ? 'USER_STATED_FACT' : roles[item.kind];
    return { id: item.id, role, span: { start, end: start + item.support.excerpt.length, quote: item.support.excerpt } };
});
  const q = o.clarification; if (q && q.questionBasis.itemIds.some(id => !o.items?.some(item => item.id === id))) throw new Error('Unresolved question basis');
  for (const relation of o.reportedRelations ?? []) {
    if (!o.items?.some(item => item.id === relation.fromItemId) || !o.items?.some(item => item.id === relation.toItemId) || relation.fromItemId === relation.toItemId || relation.support.sourceTurnId !== source.id || !source.text.includes(relation.support.excerpt)) throw new Error('Unsupported reported relation');
  }
  const assessment = validateSemanticAssessment({
sourceTurnId: source.id, recommendedInteractionAction: o.recommendedInteractionAction, userMaterial, unknowns, possibleRelevantContextNeed: o.possibleRelevantContextNeed, sufficientForCurrentPurpose: o.sufficientForCurrentPurpose,
    ...(q ? { clarification: { targetUnknown: unknowns![q.targetUnknownIndex].id, materialImpact: q.materialImpact, proposedQuestion: q.proposedQuestion, purpose: 'materialUnderstanding', assumptionCheck: { introducesUnstatedPremise: q.introducedAssumptions.length > 0, premiseMaterialIds: q.questionBasis.itemIds, unreportedPremises: q.introducedAssumptions }, unknownCanRemain: q.unknownCanRemain, userMayDecline: q.userMayDecline } } : {})
}, source);
  return { interpretation: o, assessment, alignmentAmbiguityItemIds };
}
