// @vitest-environment jsdom
import { invoke } from "@tauri-apps/api/core";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FirstTimeCalibration, InitialUnderstanding } from "../src/components/FirstTimeCalibration";
import { OnboardingContext } from "../src/components/OnboardingContext";
import { onboardingCopy } from "../src/components/onboarding_copy";
import { emptyStoryPreview, needsStoryCalibration, type StoryWorkspace } from "../src/app/story_calibration";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let container: HTMLDivElement; let root: Root;
const click = async (label: string) => { const node = [...container.querySelectorAll("button")].find(button => button.textContent === label); if (!node) throw Error(`missing ${label}`); await act(async () => node.dispatchEvent(new MouseEvent("click", { bubbles: true }))); };
const type = async (value: string) => { const input = container.querySelector("textarea"); const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")?.set; await act(async () => { setter?.call(input, value); input?.dispatchEvent(new Event("input", { bubbles: true })); }); };
beforeEach(() => { container = document.createElement("div"); document.body.append(container); root = createRoot(container); vi.clearAllMocks(); });
afterEach(async () => { await act(async () => root.unmount()); container.remove(); });

describe("first-time calibration", () => {
  it("shows version 3 pending state once and does not repeat completed or skipped state", () => {
    const pending = emptyStoryPreview();
    expect(needsStoryCalibration(pending)).toBe(true);
    expect(needsStoryCalibration({ ...pending, status: "COMPLETED", currentQuestion: 4 })).toBe(false);
    expect(needsStoryCalibration({ ...pending, status: "SKIPPED", currentQuestion: 4 })).toBe(false);
    expect(needsStoryCalibration({ ...pending, status: "COMPLETED", currentQuestion: 4 }, "first")).toBe(true);
  });
  it("asks one natural question at a time and lets every question be skipped without a model", async () => {
    let workspace = emptyStoryPreview();
    vi.mocked(invoke).mockImplementation(((command: string) => {
      if (command !== "advance_story_question") throw Error(`unexpected ${command}`);
      const next = workspace.currentQuestion + 1;
      workspace = { ...workspace, currentQuestion: next, status: next === 4 ? "COMPLETED" : "IN_PROGRESS", revision: workspace.revision + 1 };
      return Promise.resolve(workspace);
    }) as typeof invoke);
    await act(async () => root.render(<FirstTimeCalibration initial={workspace} locale="zh-CN" onChange={() => undefined} onDone={() => undefined}/>));
    await click(onboardingCopy["zh-CN"].begin);
    for (const question of Object.values(onboardingCopy["zh-CN"].questions)) {
      expect(container.querySelectorAll("textarea")).toHaveLength(1);
      expect(container.textContent).toContain(question);
      expect(container.textContent).not.toMatch(/Step|步骤|\d\s*\/\s*4/);
      await click(onboardingCopy["zh-CN"].skip);
    }
    expect(container.textContent).toContain(onboardingCopy["zh-CN"].summaryTitle);
    expect(container.textContent).toContain(onboardingCopy["zh-CN"].emptySummary);
    expect(vi.mocked(invoke).mock.calls.some(([command]) => String(command).includes("semantic"))).toBe(false);
  });

  it("summarizes only exact volunteered words and marks the projection as non-evidence", async () => {
    const explicit = "最近主要是课程，也想给家人留出时间。";
    const workspace: StoryWorkspace = { ...emptyStoryPreview(), status: "COMPLETED", currentQuestion: 4, answers: [{ questionKey: "decision", sourceId: "source", text: explicit, revision: 1, supersedesSourceId: null }] };
    await act(async () => root.render(<InitialUnderstanding workspace={workspace} locale="zh-CN"/>));
    expect(container.textContent).toContain(explicit);
    expect(container.textContent).not.toMatch(/诊断|焦虑型|diagnosis/i);
    expect(workspace.summaryAuthority).toBe("EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY");
    expect(workspace.independentEvidence).toBe(false);
  });

  it("opens a bounded initial understanding after a reported belief change", async () => {
    const words = "以前我认为努力应该确保成功，现在我越来越相信努力只能降低风险。";
    const workspace: StoryWorkspace = { ...emptyStoryPreview(), status: "COMPLETED", currentQuestion: 4, answers: [{ questionKey: "belief", sourceId: "belief-source", text: words, revision: 1, supersedesSourceId: null }] };
    await act(async () => root.render(<InitialUnderstanding workspace={workspace} locale="zh-CN"/>));
    expect(container.textContent).toContain("你描述了看法从");
    expect(container.textContent).toContain("初步观察");
    expect(container.textContent).not.toContain("PROVISIONAL_SELF_UNDERSTANDING");
    expect(container.textContent).not.toContain("范围：仅限这段自述");
    expect(container.textContent).not.toContain("belief-source");
    expect(container.textContent).not.toContain("你已经不焦虑");
  });

  it("supports later revision and explicit deletion through source-aware commands", async () => {
    const first: StoryWorkspace = { ...emptyStoryPreview(), status: "COMPLETED", currentQuestion: 4, answers: [{ questionKey: "decision", sourceId: "old", text: "旧背景", revision: 1, supersedesSourceId: null }] };
    const revised: StoryWorkspace = { ...first, revision: 1, answers: [{ ...first.answers[0], sourceId: "new", text: "修正后的背景", revision: 2, supersedesSourceId: "old" }] };
    vi.mocked(invoke).mockImplementation(((command: string) => command === "save_story_answer" ? Promise.resolve(revised) : command === "delete_story_answer" ? Promise.resolve({ ...revised, answers: [] }) : Promise.reject()) as typeof invoke);
    await act(async () => root.render(<OnboardingContext initial={first} locale="zh-CN" onChange={() => undefined}/>));
    await click(onboardingCopy["zh-CN"].edit); await type("修正后的背景"); await click(onboardingCopy["zh-CN"].save);
    expect(container.textContent).toContain("修正后的背景");
    expect(revised.answers[0].supersedesSourceId).toBe("old");
    await click(onboardingCopy["zh-CN"].removeConfirm);
    expect(vi.mocked(invoke).mock.calls.map(([command]) => command)).toContain("delete_story_answer");
  });
});
