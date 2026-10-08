import type { RawUserTurn } from "./raw_user_turn";
import { actionClarificationErrors } from "./semantic_action_invariant.ts";

// Transient attribution roles, not durable domain entity kinds.
export type UserMaterialRole = "USER_STATED_FACT" | "USER_STATED_INTERPRETATION"
  | "USER_STATED_THOUGHT" | "USER_STATED_EMOTION" | "USER_STATED_DECISION"
  | "USER_STATED_REASON" | "USER_STATED_OUTCOME" | "USER_STATED_STATE";
export interface SourceSpan { start: number; end: number; quote: string }
export interface UserMaterial { id: string; role: UserMaterialRole; span: SourceSpan }
export interface IntakeUnknown {
  id: string;
  kind: "UNCERTAIN_REFERENCE" | "MISSING_MATERIAL_CONTEXT";
  description: string;
  canSafelyRemain: boolean;
  span?: SourceSpan;
}
export interface SystemInference {
  id: string;
  claim: string;
  basisMaterialIds: string[];
}
export type InteractionAction = "NO_QUESTION" | "CLARIFY" | "ACKNOWLEDGE_ONLY"
  | "WAIT_FOR_MORE" | "STOP_OR_LIMIT";
export interface ClarificationProposal {
  targetUnknown: string;
  materialImpact: { description: string; changesCurrentUnderstanding: boolean };
  proposedQuestion: string;
  purpose: "materialUnderstanding" | "fieldCompletion";
  assumptionCheck: {
    introducesUnstatedPremise: boolean;
    premiseMaterialIds: string[];
    unreportedPremises: string[];
  };
  unknownCanRemain: boolean;
  userMayDecline: boolean;
}
export interface SemanticAssessment {
  sourceTurnId: string;
  userMaterial?: UserMaterial[];
  unknowns?: IntakeUnknown[];
  systemInferences?: SystemInference[];
  possibleRelevantContextNeed?: string;
  sufficientForCurrentPurpose?: boolean;
  recommendedInteractionAction: InteractionAction;
  clarification?: ClarificationProposal;
}
export type InteractionControl = "ALLOW_CLARIFICATION" | "NO_MORE_QUESTIONS"
  | "RECORD_ONLY" | "NO_ANALYSIS" | "STOP_RESPONSE";
// Trusted caller state: never accepted from provider output or inferred here.
export interface IntakeContext {
  revision: string;
  purpose: "record" | "understand";
  goal?: string;
  controls: readonly InteractionControl[];
  declinedUnknownIds?: readonly string[];
  withdrawnInferenceIds?: readonly string[];
}
export interface SemanticProvider {
  assessRawTurn(input: { source: Readonly<RawUserTurn>; goal?: string; context?: Readonly<IntakeContext> }, signal: AbortSignal): Promise<unknown>;
}

const roles: readonly string[] = ["USER_STATED_FACT", "USER_STATED_INTERPRETATION", "USER_STATED_THOUGHT",
  "USER_STATED_EMOTION", "USER_STATED_DECISION", "USER_STATED_REASON", "USER_STATED_OUTCOME", "USER_STATED_STATE"];
const actions: readonly string[] = ["NO_QUESTION", "CLARIFY", "ACKNOWLEDGE_ONLY", "WAIT_FOR_MORE", "STOP_OR_LIMIT"];

function fail(): never { throw new Error("INVALID_SEMANTIC_ASSESSMENT"); }
function object(value: unknown, required: string[], optional: string[] = []): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) return fail();
  const result = value as Record<string, unknown>;
  if (required.some(key => !Object.prototype.hasOwnProperty.call(result, key)) ||
    Object.keys(result).some(key => !required.includes(key) && !optional.includes(key))) return fail();
  return result;
}
function text(value: unknown): string { return typeof value === "string" && value.trim() ? value : fail(); }
function bool(value: unknown): boolean { return typeof value === "boolean" ? value : fail(); }
function list<T>(value: unknown, parse: (item: unknown) => T): T[] {
  return Array.isArray(value) ? value.map(parse) : fail();
}
function optional<T>(value: unknown, parse: (item: unknown) => T): T | undefined {
  return value === undefined ? undefined : parse(value);
}
function span(value: unknown, source: RawUserTurn): SourceSpan {
  const item = object(value, ["start", "end", "quote"]);
  const { start, end } = item;
  if (typeof start !== "number" || typeof end !== "number" || !Number.isSafeInteger(start) ||
    !Number.isSafeInteger(end) || start < 0 || end <= start || end > source.text.length) return fail();
  // JavaScript UTF-16 offsets; never split a surrogate pair.
  const boundary = (offset: number) => offset === 0 || offset === source.text.length ||
    !(source.text.charCodeAt(offset) >= 0xdc00 && source.text.charCodeAt(offset) <= 0xdfff &&
      source.text.charCodeAt(offset - 1) >= 0xd800 && source.text.charCodeAt(offset - 1) <= 0xdbff);
  const quote = text(item.quote);
  if (!boundary(start) || !boundary(end) || source.text.slice(start, end) !== quote) return fail();
  return { start, end, quote };
}

/** Structural/provenance validation only. It cannot judge semantic fidelity. */
export function validateSemanticAssessment(value: unknown, source: RawUserTurn): SemanticAssessment {
  const item = object(value, ["sourceTurnId", "recommendedInteractionAction"],
    ["userMaterial", "unknowns", "systemInferences", "possibleRelevantContextNeed", "sufficientForCurrentPurpose", "clarification"]);
  if (item.sourceTurnId !== source.id || typeof item.recommendedInteractionAction !== "string" ||
    !actions.includes(item.recommendedInteractionAction)) return fail();
  if (actionClarificationErrors(item).length) return fail();
  const userMaterial = optional(item.userMaterial, value => list(value, value => {
    const material = object(value, ["id", "role", "span"]);
    if (typeof material.role !== "string" || !roles.includes(material.role)) return fail();
    return { id: text(material.id), role: material.role as UserMaterialRole, span: span(material.span, source) };
  }));
  const unknowns = optional(item.unknowns, value => list(value, value => {
    const unknown = object(value, ["id", "kind", "description", "canSafelyRemain"], ["span"]);
    if (unknown.kind !== "UNCERTAIN_REFERENCE" && unknown.kind !== "MISSING_MATERIAL_CONTEXT") return fail();
    return { id: text(unknown.id), kind: unknown.kind as IntakeUnknown["kind"], description: text(unknown.description),
      canSafelyRemain: bool(unknown.canSafelyRemain), span: optional(unknown.span, value => span(value, source)) };
  }));
  const systemInferences = optional(item.systemInferences, value => list(value, value => {
    const inference = object(value, ["id", "claim", "basisMaterialIds"]);
    return { id: text(inference.id), claim: text(inference.claim), basisMaterialIds: list(inference.basisMaterialIds, text) };
  }));
  const ids = [...(userMaterial ?? []), ...(unknowns ?? []), ...(systemInferences ?? [])].map(item => item.id);
  if (new Set(ids).size !== ids.length) return fail();
  const materialIds = new Set(userMaterial?.map(item => item.id));
  if (systemInferences?.some(item => !item.basisMaterialIds.length || item.basisMaterialIds.some(id => !materialIds.has(id)))) return fail();
  const clarification = optional(item.clarification, value => {
    const proposal = object(value, ["targetUnknown", "materialImpact", "proposedQuestion", "purpose", "assumptionCheck", "unknownCanRemain", "userMayDecline"]);
    const impact = object(proposal.materialImpact, ["description", "changesCurrentUnderstanding"]);
    const assumptions = object(proposal.assumptionCheck, ["introducesUnstatedPremise", "premiseMaterialIds", "unreportedPremises"]);
    if (proposal.purpose !== "materialUnderstanding" && proposal.purpose !== "fieldCompletion") return fail();
    return { targetUnknown: text(proposal.targetUnknown),
      materialImpact: { description: text(impact.description), changesCurrentUnderstanding: bool(impact.changesCurrentUnderstanding) },
      proposedQuestion: text(proposal.proposedQuestion), purpose: proposal.purpose as ClarificationProposal["purpose"],
      assumptionCheck: { introducesUnstatedPremise: bool(assumptions.introducesUnstatedPremise),
        premiseMaterialIds: list(assumptions.premiseMaterialIds, text), unreportedPremises: list(assumptions.unreportedPremises, text) },
      unknownCanRemain: bool(proposal.unknownCanRemain), userMayDecline: bool(proposal.userMayDecline) };
  });
  if (item.recommendedInteractionAction !== "CLARIFY" && clarification) return fail();
  return { sourceTurnId: source.id, recommendedInteractionAction: item.recommendedInteractionAction as InteractionAction,
    userMaterial, unknowns, systemInferences, ...(clarification ? { clarification } : {}),
    possibleRelevantContextNeed: optional(item.possibleRelevantContextNeed, text),
    sufficientForCurrentPurpose: optional(item.sufficientForCurrentPurpose, bool) };
}
