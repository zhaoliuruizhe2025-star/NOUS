/// <reference types="node" />
import { readFileSync } from "node:fs";
import { invoke } from "@tauri-apps/api/core";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { assessStoredRawTurn, createSemanticIntake } from "../src/app/semantic_intake";
import { validateSemanticAssessment, type IntakeContext, type SemanticAssessment, type SemanticProvider } from "../src/app/semantic_intake_contract";
import { submitExperienceEntry } from "../src/app/experience_entry";
import type { RawUserTurn } from "../src/app/raw_user_turn";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const file = JSON.parse(readFileSync(new URL("./semantic-intake-v1.fixtures.json", import.meta.url), "utf8")) as {
  fixtures: { id: string; source: RawUserTurn; context: IntakeContext; assessment: SemanticAssessment;
    expected: { action: string; reason: string; status: string; withdrawnInference?: string; reasonCount?: number } }[];
};
const valid = file.fixtures[1];
// All fake implementations live in tests, never in production capability code.
function fake(value: unknown): SemanticProvider {
  return { assessRawTurn: vi.fn(async () => structuredClone(value)) };
}
function run(value: unknown = valid.assessment, context: IntakeContext = valid.context) {
  return createSemanticIntake({ provider: fake(value), loadSources: async () => [valid.source] })(valid.source.id, () => context);
}
beforeEach(() => { vi.mocked(invoke).mockReset(); });
afterEach(() => vi.useRealTimers());

describe("SI-v1 public orchestration envelopes (not NLP gold)", () => {
  it.each(file.fixtures)("$id", async fixture => {
    const provider = fake(fixture.assessment);
    const result = await createSemanticIntake({ provider, loadSources: async () => [fixture.source] })(fixture.source.id, () => fixture.context);
    expect(result).toMatchObject({ action: fixture.expected.action, reason: fixture.expected.reason,
      status: fixture.expected.status, selfModelChanged: false, candidateCreated: false });
    expect(!!result.question).toBe(result.action === "CLARIFY");
    if (fixture.expected.status === "LIMITED") expect(provider.assessRawTurn).not.toHaveBeenCalled();
    if (fixture.expected.withdrawnInference) {
      expect(result.assessment?.systemInferences).toEqual([]);
      expect(result.assessment?.userMaterial?.some(item => item.role === "USER_STATED_REASON" && item.span.quote === "费用太高")).toBe(true);
      expect(result.assessment?.userMaterial?.some(item => item.role === "USER_STATED_FACT" && item.span.quote.includes("怕失败"))).toBe(false);
    }
    if (fixture.expected.reasonCount) expect(result.assessment?.userMaterial?.filter(item => item.role === "USER_STATED_REASON")).toHaveLength(fixture.expected.reasonCount);
    if (fixture.id === "07-dont-know") expect(result.assessment?.unknowns).toHaveLength(1);
    expect(invoke).not.toHaveBeenCalled();
  });
});

describe("clarification guard denies declared invalid proposals", () => {
  const mutations: [string, (assessment: SemanticAssessment, context: IntakeContext) => void, string][] = [
    ["missing unknown", a => { a.unknowns = []; }, "REJECT_MISSING_UNKNOWN"],
    ["new premise", a => { a.clarification!.assumptionCheck.unreportedPremises = ["new motive"]; }, "REJECT_LEADING_QUESTION"],
    ["inference as premise", a => { a.systemInferences = [{ id: "hypothesis", claim: "tentative", basisMaterialIds: ["m0"] }]; a.clarification!.assumptionCheck.premiseMaterialIds = ["hypothesis"]; }, "REJECT_LEADING_QUESTION"],
    ["nonexistent premise", a => { a.clarification!.assumptionCheck.premiseMaterialIds = ["missing"]; }, "REJECT_LEADING_QUESTION"],
    ["no material effect", a => { a.clarification!.materialImpact.changesCurrentUnderstanding = false; }, "REJECT_UNNECESSARY_CLARIFICATION"],
    ["safe unknown", a => { a.unknowns![0].canSafelyRemain = true; }, "REJECT_UNNECESSARY_CLARIFICATION"],
    ["safe proposal", a => { a.clarification!.unknownCanRemain = true; }, "REJECT_UNNECESSARY_CLARIFICATION"],
    ["sufficient information", a => { a.sufficientForCurrentPurpose = true; }, "REJECT_UNNECESSARY_CLARIFICATION"],
    ["no goal", (_a, c) => { c.goal = undefined; }, "REJECT_UNNECESSARY_CLARIFICATION"],
    ["declined unknown", (_a, c) => { c.declinedUnknownIds = ["reason"]; }, "REJECT_UNNECESSARY_CLARIFICATION"],
    ["decline prohibited", a => { a.clarification!.userMayDecline = false; }, "DECLINE_REQUIRED"],
  ];
  it.each(mutations)("%s", async (_name, mutate, reason) => {
    const assessment = structuredClone(valid.assessment); const context = structuredClone(valid.context);
    mutate(assessment, context);
    expect(await run(assessment, context)).toMatchObject({ status: "ASSESSED", action: "NO_QUESTION", reason });
  });
  it.each(["RECORD_ONLY", "NO_ANALYSIS", "STOP_RESPONSE"] as const)("%s overrides without calling provider or reading source", async control => {
    const provider = fake(valid.assessment); const loadSources = vi.fn(async () => [valid.source]);
    const result = await createSemanticIntake({ provider, loadSources })(valid.source.id, () => ({ ...valid.context, controls: ["ALLOW_CLARIFICATION", control] }));
    expect(result).toMatchObject({ status: "LIMITED", action: "STOP_OR_LIMIT" });
    expect(provider.assessRawTurn).not.toHaveBeenCalled(); expect(loadSources).not.toHaveBeenCalled();
  });
  it("permits a closed reference question with declared user premises; grammar alone is not the guard", async () => {
    const fixture = file.fixtures[3]; const assessment = structuredClone(fixture.assessment);
    assessment.clarification!.proposedQuestion = "你说的“他”是这段话中的同一人吗？";
    expect(await createSemanticIntake({ provider: fake(assessment), loadSources: async () => [fixture.source] })(fixture.source.id, () => fixture.context)).toMatchObject({ action: "CLARIFY" });
  });
});

describe("untrusted assessment validation and attribution", () => {
  const malformed: [string, (value: Record<string, unknown>) => void][] = [
    ["wrong source", a => { a.sourceTurnId = "other"; }],
    ["candidate injection", a => { a.candidate = {}; }],
    ["persistence authority", a => { a.selfModelChanged = true; }],
    ["numeric probability", a => { a.confidence = 0.83; }],
    ["action coercion", a => { a.recommendedInteractionAction = ["CLARIFY"]; }],
    ["invalid action", a => { a.recommendedInteractionAction = "UPDATE_MODEL"; }],
    ["duplicate identity", a => { const items = a.userMaterial as { id: string }[]; items[1].id = items[0].id; }],
    ["unquoted user fact", a => { (a.userMaterial as { span: { quote: string } }[])[0].span.quote = "different words"; }],
    ["negative offset", a => { (a.userMaterial as { span: { start: number } }[])[0].span.start = -1; }],
    ["fractional offset", a => { (a.userMaterial as { span: { end: number } }[])[0].span.end = 1.5; }],
    ["inference laundering", a => { (a.userMaterial as { role: string }[])[0].role = "SYSTEM_INFERENCE"; }],
    ["role coercion", a => { (a.userMaterial as { role: unknown }[])[0].role = ["USER_STATED_FACT"]; }],
    ["unresolved basis", a => { a.systemInferences = [{ id: "i", claim: "tentative", basisMaterialIds: ["unknown"] }]; }],
    ["missing impact", a => { delete (a.clarification as { materialImpact?: unknown }).materialImpact; }],
  ];
  it.each(malformed)("rejects %s", async (_name, mutate) => {
    const value = structuredClone(valid.assessment) as unknown as Record<string, unknown>; mutate(value);
    expect(await run(value)).toMatchObject({ status: "INVALID_ASSESSMENT", action: "NO_QUESTION" });
  });
  it("allows minimal no-question output without mandatory modelling fields", async () => {
    expect(await run({ sourceTurnId: valid.source.id, recommendedInteractionAction: "NO_QUESTION" })).toMatchObject({ status: "ASSESSED", action: "NO_QUESTION" });
  });
  it("keeps 'I think he does not care' a quoted user interpretation, never an objective third-party claim", () => {
    const source = { id: "report", text: "我觉得他不在乎我", submittedAtMs: 1 };
    const assessment = validateSemanticAssessment({ sourceTurnId: source.id, recommendedInteractionAction: "NO_QUESTION", userMaterial: [
      { id: "m", role: "USER_STATED_INTERPRETATION", span: { start: 0, end: source.text.length, quote: source.text } },
    ] }, source);
    expect(assessment.userMaterial?.[0].span.quote).toBe(source.text);
    expect(assessment.userMaterial?.[0].role).toBe("USER_STATED_INTERPRETATION");
    expect(assessment.systemInferences).toBeUndefined();
  });
  it("checks Unicode offsets and forbids half-surrogate provenance", () => {
    const source = { id: "unicode", text: "😊中文", submittedAtMs: 1 };
    const assessment = { sourceTurnId: source.id, recommendedInteractionAction: "NO_QUESTION", userMaterial: [
      { id: "m", role: "USER_STATED_THOUGHT", span: { start: 0, end: 2, quote: "😊" } },
    ] };
    expect(validateSemanticAssessment(assessment, source).userMaterial?.[0].span.quote).toBe("😊");
    assessment.userMaterial[0].span = { start: 0, end: 1, quote: source.text.slice(0, 1) };
    expect(() => validateSemanticAssessment(assessment, source)).toThrow();
  });
});

describe("provider isolation, failure and stale output", () => {
  it("has no production provider and does not load sources or infer from psychological keywords", async () => {
    expect(await assessStoredRawTurn("existing-turn", () => valid.context)).toMatchObject({ status: "SEMANTIC_PROVIDER_UNAVAILABLE", action: "NO_QUESTION", candidateCreated: false, selfModelChanged: false });
    for (const word of ["拒绝", "失败", "一个人", "工作"]) {
      const loadSources = vi.fn(async () => [{ id: "turn", text: word, submittedAtMs: 1 }]);
      const result = await createSemanticIntake({ loadSources })("turn", () => valid.context);
      expect(result.assessment).toBeUndefined(); expect(loadSources).not.toHaveBeenCalled();
    }
    const production = ["semantic_intake.ts", "semantic_intake_contract.ts", "clarification_guard.ts"]
      .map(file => readFileSync(new URL(`../src/app/${file}`, import.meta.url), "utf8")).join("\n");
    for (const keyword of ["拒绝", "fear of failure", "loneliness", "achievement", "boundary issue"]) expect(production).not.toContain(keyword);
    expect(production).not.toMatch(/source\.text\.(?:includes|match|search)|new RegExp/);
    for (const file of ["App.tsx", "experience_entry.ts"]) expect(readFileSync(new URL(`../src/app/${file}`, import.meta.url), "utf8")).not.toContain("semantic_intake");
    expect(invoke).not.toHaveBeenCalled();
  });
  it("passes only the requested saved source to the provider, with no caller-supplied prose", async () => {
    const provider = fake(valid.assessment);
    vi.mocked(invoke).mockResolvedValue([valid.source, { id: "unrelated", text: "private history", submittedAtMs: 1 }]);
    const result = await createSemanticIntake({ provider })(valid.source.id, () => valid.context);
    expect(result.action).toBe("CLARIFY");
    expect(provider.assessRawTurn).toHaveBeenCalledWith({ source: valid.source, goal: valid.context.goal, context: valid.context }, expect.any(AbortSignal));
    expect(vi.mocked(invoke).mock.calls.every(call => call[0] === "load_raw_user_turns")).toBe(true);
  });
  it("does not call provider on missing, duplicate, corrupt or unreadable sources", async () => {
    for (const sources of [[], [valid.source, valid.source], [{ ...valid.source, submittedAtMs: -1 }]]) {
      const provider = fake(valid.assessment);
      expect(await createSemanticIntake({ provider, loadSources: async () => sources })(valid.source.id, () => valid.context)).toMatchObject({ status: "SOURCE_UNAVAILABLE" });
      expect(provider.assessRawTurn).not.toHaveBeenCalled();
    }
    expect(await createSemanticIntake({ provider: fake(valid.assessment), loadSources: async () => { throw new Error("storage failure"); } })(valid.source.id, () => valid.context)).toMatchObject({ status: "SOURCE_UNAVAILABLE" });
  });
  it("reports unavailable/failed providers without exposing errors or claiming analysis success", async () => {
    const provider: SemanticProvider = { assessRawTurn: async () => { throw new Error("private load failure"); } };
    expect(await createSemanticIntake({ provider, loadSources: async () => [valid.source] })(valid.source.id, () => valid.context)).toMatchObject({ status: "PROVIDER_FAILED", action: "NO_QUESTION" });
  });
  it("bounds wait, requests abort and never publishes a late result", async () => {
    vi.useFakeTimers(); let complete!: (value: unknown) => void; let signal!: AbortSignal;
    const provider: SemanticProvider = { assessRawTurn: async (_input, abort) => { signal = abort; return new Promise(resolve => { complete = resolve; }); } };
    const pending = createSemanticIntake({ provider, loadSources: async () => [valid.source], deadlineMs: 10 })(valid.source.id, () => valid.context);
    await vi.advanceTimersByTimeAsync(10);
    const result = await pending;
    expect(result).toMatchObject({ status: "TIMED_OUT", action: "NO_QUESTION" }); expect(signal.aborted).toBe(true);
    complete(valid.assessment); await Promise.resolve(); expect(result.assessment).toBeUndefined();
  });
  it("still reports timeout when a cooperative provider rejects on abort", async () => {
    vi.useFakeTimers();
    const provider: SemanticProvider = { assessRawTurn: async (_input, signal) => new Promise((_resolve, reject) => signal.addEventListener("abort", () => reject(new Error("aborted")))) };
    const pending = createSemanticIntake({ provider, loadSources: async () => [valid.source], deadlineMs: 10 })(valid.source.id, () => valid.context);
    await vi.advanceTimersByTimeAsync(10); expect(await pending).toMatchObject({ status: "TIMED_OUT" });
  });
  it.each(["stop", "new-context", "deleted", "changed"])("withdraws output after %s while awaiting provider", async scenario => {
    let context = structuredClone(valid.context); let sources = [structuredClone(valid.source)];
    const provider: SemanticProvider = { assessRawTurn: async () => {
      if (scenario === "stop") context = { ...context, revision: "r2", controls: ["STOP_RESPONSE"] };
      if (scenario === "new-context") context = { ...context, revision: "r2" };
      if (scenario === "deleted") sources = [];
      if (scenario === "changed") sources[0].text += " changed";
      return structuredClone(valid.assessment);
    } };
    const result = await createSemanticIntake({ provider, loadSources: async () => sources })(valid.source.id, () => context);
    expect(result.status).toBe(scenario === "stop" ? "LIMITED" : "SUPERSEDED"); expect(result.question).toBeUndefined(); expect(result.assessment).toBeUndefined();
  });
  it("provider mutation of its own input does not mutate source or trusted controls", async () => {
    const source = structuredClone(valid.source);
    const provider: SemanticProvider = { assessRawTurn: async input => { (input.source as RawUserTurn).text = "modified"; return structuredClone(valid.assessment); } };
    expect(await createSemanticIntake({ provider, loadSources: async () => [source] })(source.id, () => valid.context)).toMatchObject({ status: "ASSESSED" });
    expect(source.text).toBe(valid.source.text);
  });
  it.each(["absent", "failed", "invalid", "timeout"])("Task019 save remains usable before and after %s intake", async mode => {
    const store: RawUserTurn[] = [];
    vi.mocked(invoke).mockImplementation((async (command, args) => {
      if (command !== "submit_experience_entry") throw new Error(`Only capture writes are expected, got ${command}`);
      const { request } = args as { request: { id: string; text: string } };
      const source = { ...request, submittedAtMs: 42 }; store.push(source);
      return { source, persistence: "saved", candidateCreated: false, selfModelChanged: false };
    }) as typeof invoke);
    const first = await submitExperienceEntry("first", "无需提问的原话");
    const provider = mode === "absent" ? undefined : mode === "failed" ? { assessRawTurn: async () => { throw new Error("failed"); } }
      : mode === "invalid" ? fake({ candidate: {} }) : { assessRawTurn: async () => new Promise(() => {}) };
    if (mode === "timeout") vi.useFakeTimers();
    const pending = createSemanticIntake({ provider, loadSources: async () => store, deadlineMs: 10 })(first.source.id, () => valid.context);
    if (mode === "timeout") await vi.advanceTimersByTimeAsync(10);
    expect((await pending).action).toBe("NO_QUESTION");
    expect(await submitExperienceEntry("second", "还可以继续记录")).toMatchObject({ persistence: "saved", selfModelChanged: false, candidateCreated: false });
    expect(store).toHaveLength(2); expect(store[0]).toEqual(first.source);
    expect(vi.mocked(invoke).mock.calls.map(call => call[0])).toEqual(["submit_experience_entry", "submit_experience_entry"]);
  });
});
