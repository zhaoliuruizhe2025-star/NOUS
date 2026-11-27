import type { ExperimentalIntakeResult } from './experimental_semantic_provider';
import type { AdaptedProposal } from './semantic_wire_v3';
import type { SemanticAssessment } from './semantic_intake_contract';

/** A narrow Core fallback, not a text classifier. It requires a validated,
 * single, materially unresolved reading. Provider wording is never a premise. */
export function coreClarification(adapted: AdaptedProposal, language: 'zh-CN' | 'en'): SemanticAssessment {
  const a = adapted.assessment, wire = adapted.interpretation;
  if (a.recommendedInteractionAction !== 'NO_QUESTION' || a.sufficientForCurrentPurpose !== false ||
      a.unknowns?.length !== 1 || a.unknowns[0].canSafelyRemain || wire.items?.length !== 1) return a;
  const item = wire.items[0];
  if (item.perspective !== 'user' || !['reported', 'tentative'].includes(item.modality) || !['interpretation', 'opinion', 'explicitBelief'].includes(item.kind) ||
      !(item.modality === 'tentative' || item.endorsement === 'unknown' || item.endorsement === 'tentative')) return a;
  return { ...a, recommendedInteractionAction: 'CLARIFY', clarification: {
    targetUnknown: a.unknowns[0].id, purpose: 'materialUnderstanding',
    materialImpact: { description: 'Unresolved scope or endorsement of a source-bound reading', changesCurrentUnderstanding: true },
    proposedQuestion: language === 'zh-CN'
      ? `关于「${item.support.excerpt}」，这更接近你持续认可的看法，还是当前情境中的想法？也可以是其他意思，或暂时不确定。`
      : `For “${item.support.excerpt}”, is this a view you continue to endorse, a thought in this situation, or something else? It can remain uncertain.`,
    assumptionCheck: { introducesUnstatedPremise: false, premiseMaterialIds: [item.id], unreportedPremises: [] },
    unknownCanRemain: false, userMayDecline: true,
  } };
}

export type ClarificationState = 'UNAVAILABLE' | 'NOT_ANALYZED' | 'NEEDS_REVIEW' | 'DEFERRED' | 'REJECTED' | 'NO_QUESTION';
export function clarificationDiagnostic(result: ExperimentalIntakeResult) {
  const { intake, trace } = result;
  const state: ClarificationState = intake.status === 'LIMITED' ? 'NOT_ANALYZED'
    : !result.semanticUnderstandingAvailable || trace.validation.state !== 'VALID' ? 'UNAVAILABLE'
    : intake.action === 'CLARIFY' ? 'NEEDS_REVIEW'
    : intake.reason !== 'ALLOWED' ? 'REJECTED'
    : intake.assessment?.unknowns?.length || intake.action === 'WAIT_FOR_MORE' ? 'DEFERRED' : 'NO_QUESTION';
  return { state, providerStatus: trace.providerStatus, providerRan: trace.requestSubmitted === true,
    validation: trace.validation.state, unknownCount: intake.assessment?.unknowns?.length ?? 0,
    materialGap: intake.assessment?.unknowns?.some(u => !u.canSafelyRemain) ?? false,
    candidateProduced: !!intake.assessment?.clarification, reason: intake.reason,
    origin: trace.adapted?.interpretation.recommendedInteractionAction === 'CLARIFY' ? 'PROVIDER' : intake.action === 'CLARIFY' ? 'CORE' : 'NONE' };
}
