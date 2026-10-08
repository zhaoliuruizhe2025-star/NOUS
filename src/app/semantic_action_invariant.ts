/** Mechanical cardinality only; natural-language neutrality remains reviewable. */
export function actionClarificationErrors(value: unknown): string[] {
  if (!value || typeof value !== "object" || Array.isArray(value)) return ["result must be an object"];
  const item = value as Record<string, unknown>;
  const present = Object.prototype.hasOwnProperty.call(item, "clarification");
  if (Object.prototype.hasOwnProperty.call(item, "clarifications")) return ["plural clarifications are not permitted"];
  if (item.recommendedInteractionAction !== "CLARIFY") {
    return present ? ["clarification must be absent for a non-CLARIFY action"] : [];
  }
  const q = item.clarification;
  if (!present || !q || typeof q !== "object" || Array.isArray(q)) return ["CLARIFY requires exactly one clarification object"];
  const question = (q as Record<string, unknown>).proposedQuestion;
  return typeof question === "string" && question.trim() ? [] : ["CLARIFY requires a nonblank proposedQuestion"];
}
