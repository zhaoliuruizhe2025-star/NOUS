import type { IntakeContext, InteractionAction, SemanticAssessment } from "./semantic_intake_contract";

export type GuardReason = "ALLOWED" | "USER_LIMIT" | "REJECT_MISSING_UNKNOWN"
  | "REJECT_LEADING_QUESTION" | "REJECT_UNNECESSARY_CLARIFICATION" | "DECLINE_REQUIRED";
export interface GuardDecision { action: InteractionAction; reason: GuardReason; question?: string }

export function analysisLimited(context: IntakeContext): boolean {
  return context.controls.some(control => control === "RECORD_ONLY" || control === "NO_ANALYSIS" || control === "STOP_RESPONSE");
}

/** Validates declared premises/need, not the psychology or syntax of wording. */
export function guardClarification(assessment: SemanticAssessment, context: IntakeContext): GuardDecision {
  if (analysisLimited(context)) return { action: "STOP_OR_LIMIT", reason: "USER_LIMIT" };
  if (assessment.recommendedInteractionAction !== "CLARIFY") {
    return { action: assessment.recommendedInteractionAction, reason: "ALLOWED" };
  }
  const reject = (reason: GuardReason): GuardDecision => ({ action: "NO_QUESTION", reason });
  if (context.controls.includes("NO_MORE_QUESTIONS")) return reject("USER_LIMIT");
  const proposal = assessment.clarification;
  const unknown = assessment.unknowns?.find(item => item.id === proposal?.targetUnknown);
  if (!proposal || !unknown) return reject("REJECT_MISSING_UNKNOWN");
  const check = proposal.assumptionCheck;
  const material = new Set(assessment.userMaterial?.map(item => item.id));
  if (check.introducesUnstatedPremise || check.unreportedPremises.length ||
    check.premiseMaterialIds.some(id => !material.has(id))) return reject("REJECT_LEADING_QUESTION");
  if (!proposal.userMayDecline) return reject("DECLINE_REQUIRED");
  if (context.purpose === "record" || !context.goal?.trim() || assessment.sufficientForCurrentPurpose === true ||
    context.declinedUnknownIds?.includes(unknown.id) || unknown.canSafelyRemain || proposal.unknownCanRemain ||
    proposal.purpose === "fieldCompletion" || !proposal.materialImpact.changesCurrentUnderstanding) {
    return reject("REJECT_UNNECESSARY_CLARIFICATION");
  }
  return { action: "CLARIFY", reason: "ALLOWED", question: proposal.proposedQuestion };
}
