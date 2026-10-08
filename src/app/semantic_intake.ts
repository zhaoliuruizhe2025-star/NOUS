import { loadRawUserTurns, type RawUserTurn } from "./raw_user_turn";
import { analysisLimited, guardClarification, type GuardDecision } from "./clarification_guard";
import { validateSemanticAssessment, type IntakeContext, type SemanticAssessment, type SemanticProvider } from "./semantic_intake_contract";

export type IntakeStatus = "ASSESSED" | "SEMANTIC_PROVIDER_UNAVAILABLE" | "PROVIDER_FAILED"
  | "TIMED_OUT" | "CANCELLED" | "INVALID_ASSESSMENT" | "SOURCE_UNAVAILABLE" | "SUPERSEDED" | "LIMITED";
export interface IntakeResult extends GuardDecision {
  status: IntakeStatus;
  assessment?: SemanticAssessment;
  candidateCreated: false;
  selfModelChanged: false;
  // Transient engineering evidence, never a user-facing reply or durable truth.
  validationFailure?: { stage: "Semantic Provider"; code: "INVALID_SEMANTIC_ASSESSMENT"; sourceTurnId: string; rawProviderOutput: unknown };
}
interface IntakeDependencies {
  provider?: SemanticProvider;
  loadSources?: () => Promise<RawUserTurn[]>;
  deadlineMs?: number;
}
function validSource(source: RawUserTurn): boolean {
  return typeof source.text === "string" && !!source.text.trim() &&
    Number.isSafeInteger(source.submittedAtMs) && source.submittedAtMs >= 0;
}

/** No writes; deliberately separate from Task019 capture. Injection is a seam,
 * not installation/approval of a production provider. */
export function createSemanticIntake({ provider, loadSources = loadRawUserTurns, deadlineMs = 5000 }: IntakeDependencies = {}) {
  if (!Number.isSafeInteger(deadlineMs) || deadlineMs < 1) throw new Error("Invalid intake deadline");
  return async (sourceTurnId: string, getContext: () => IntakeContext, signal?: AbortSignal): Promise<IntakeResult> => {
    const initial = structuredClone(getContext());
    let validationFailure: IntakeResult["validationFailure"];
    const deadlineAt = Date.now() + deadlineMs;
    let sourceWaitTimedOut = false;
    const result = (status: IntakeStatus, decision: GuardDecision = { action: "NO_QUESTION", reason: "ALLOWED" }, assessment?: SemanticAssessment): IntakeResult =>
      ({ status, ...decision, assessment, candidateCreated: false, selfModelChanged: false,
        ...(validationFailure ? { validationFailure } : {}) });
    const limited = () => result("LIMITED", { action: "STOP_OR_LIMIT", reason: "USER_LIMIT" });
    if (analysisLimited(initial)) return limited();
    if (signal?.aborted) return result("CANCELLED");
    if (!provider) return result("SEMANTIC_PROVIDER_UNAVAILABLE");
    const load = async (): Promise<RawUserTurn | undefined> => {
      if (!sourceTurnId.trim()) return undefined;
      let waitTimer: ReturnType<typeof setTimeout> | undefined;
      let abortRead: (() => void) | undefined;
      let records: RawUserTurn[] | undefined;
      try {
        records = await Promise.race([
          loadSources(),
          new Promise<undefined>(resolve => { waitTimer = setTimeout(() => { sourceWaitTimedOut = true; resolve(undefined); }, Math.max(1, deadlineAt-Date.now())); }),
          new Promise<undefined>(resolve => { abortRead = () => resolve(undefined); if (signal?.aborted) abortRead(); else signal?.addEventListener("abort", abortRead, {once:true}); }),
        ]);
      } finally { if (waitTimer !== undefined) clearTimeout(waitTimer); if (abortRead) signal?.removeEventListener("abort", abortRead); }
      if (!records) return undefined;
      const matches = records.filter(item => item.id === sourceTurnId);
      return matches.length === 1 && validSource(matches[0]) ? structuredClone(matches[0]) : undefined;
    };
    let source: RawUserTurn | undefined;
    try { source = await load(); } catch { return result("SOURCE_UNAVAILABLE"); }
    if (!source) return result(signal?.aborted ? "CANCELLED" : sourceWaitTimedOut ? "TIMED_OUT" : "SOURCE_UNAVAILABLE");
    // Caller must advance revision on any purpose/limit/working-context change.
    const before = getContext();
    if (analysisLimited(before)) return limited();
    if (before.revision !== initial.revision) return result("SUPERSEDED");
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    let status: IntakeStatus = "ASSESSED";
    let assessment: SemanticAssessment | undefined;
    const timedOut = Symbol("timedOut");
    const cancelled = Symbol("cancelled");
    let onCancel: (() => void) | undefined;
    try {
      const output = await Promise.race([
        Promise.resolve().then(() => provider.assessRawTurn({ source: structuredClone(source!), goal: initial.goal, context: structuredClone(initial) }, controller.signal)),
        new Promise<symbol>(resolve => { timer = setTimeout(() => { resolve(timedOut); controller.abort(); }, Math.max(1,deadlineAt-Date.now())); }),
        new Promise<symbol>(resolve => { onCancel = () => { resolve(cancelled); controller.abort(); }; if (signal?.aborted) onCancel(); else signal?.addEventListener("abort", onCancel, { once: true }); }),
      ]);
      if (output === timedOut) status = "TIMED_OUT";
      else if (output === cancelled) status = "CANCELLED";
      else {
        try { assessment = validateSemanticAssessment(output, source); }
        catch {
          status = "INVALID_ASSESSMENT";
          // Keep the rejected output; never infer an action or remove a conflict.
          let rawProviderOutput: unknown;
          try { rawProviderOutput = structuredClone(output); } catch { rawProviderOutput = output; }
          validationFailure = { stage: "Semantic Provider", code: "INVALID_SEMANTIC_ASSESSMENT", sourceTurnId, rawProviderOutput };
        }
      }
    } catch { status = "PROVIDER_FAILED"; }
    finally { if (timer !== undefined) clearTimeout(timer); if (onCancel) signal?.removeEventListener("abort", onCancel); }
    // Late, deleted or changed-source proposals are never published.
    let latest = getContext();
    if (analysisLimited(latest)) return limited();
    if (latest.revision !== initial.revision) return result("SUPERSEDED");
    if (!assessment) return result(status);
    let current: RawUserTurn | undefined;
    try { current = await load(); } catch { return result("SOURCE_UNAVAILABLE"); }
    if (signal?.aborted) return result("CANCELLED");
    if (sourceWaitTimedOut) return result("TIMED_OUT");
    latest = getContext();
    if (analysisLimited(latest)) return limited();
    if (latest.revision !== initial.revision || !current || current.text !== source.text ||
      current.submittedAtMs !== source.submittedAtMs) return result("SUPERSEDED");
    assessment.systemInferences = assessment.systemInferences?.filter(item => !latest.withdrawnInferenceIds?.includes(item.id));
    return result("ASSESSED", guardClarification(assessment, latest), assessment);
  };
}

// Default remains provider-free. Task023 explicitly opts into a separate wrapper.
export const assessStoredRawTurn = createSemanticIntake();
