// @vitest-environment jsdom

import { invoke } from "@tauri-apps/api/core";
import { act, StrictMode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { submitExperienceEntry, type SavedExperienceEntry } from "../src/app/experience_entry";
import { StructuredCapture } from "../src/components/StructuredCapture";
import { getMessages, type Locale } from "../src/i18n";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let container: HTMLDivElement;
let root: Root;

function receipt(id: string, text: string): SavedExperienceEntry {
  return { source: { id, text, submittedAtMs: 42 }, persistence: "saved", selfModelChanged: false, candidateCreated: false };
}

function button(label: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find(b => b.textContent === label);
  if (!found) throw new Error(`Missing button: ${label}`);
  return found;
}

async function click(label: string) {
  await act(async () => button(label).dispatchEvent(new MouseEvent("click", { bubbles: true })));
}

async function type(text: string, selector = "#natural-input") {
  const field = container.querySelector<HTMLTextAreaElement>(selector);
  if (!field) throw new Error(`Missing input: ${selector}`);
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(field, text);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

async function render(locale: Locale = "en") {
  await act(async () => root.render(<StrictMode><StructuredCapture messages={getMessages(locale)} locale={locale} /></StrictMode>));
}

beforeEach(() => {
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(((command: string, args: { request: { id: string; text: string } }) => {
    if (command !== "submit_experience_entry") throw new Error(`Unexpected command: ${command}`);
    return Promise.resolve(receipt(args.request.id, args.request.text));
  }) as typeof invoke);
  container = document.createElement("div");
  document.body.append(container);
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root.unmount());
  container.remove();
});

describe("experience entry application boundary", () => {
  it("rejects blank source text/identity before invocation without trimming valid text", async () => {
    for (const text of ["", " \n\t ", "\u3000", "\u00a0"]) {
      await expect(submitExperienceEntry("entry", text)).rejects.toEqual({ code: "invalidTurn" });
    }
    await expect(submitExperienceEntry(" ", "a fragment")).rejects.toEqual({ code: "invalidTurn" });
    expect(invoke).not.toHaveBeenCalled();
    const exact = "  今天其实没发生什么，只是突然很想以前的家。 😊\n  ";
    expect(await submitExperienceEntry("entry", exact)).toEqual(receipt("entry", exact));
    expect(invoke).toHaveBeenCalledWith("submit_experience_entry", { request: { id: "entry", text: exact } });
  });

  it("rejects missing/mismatched receipts or reported semantic effects instead of claiming source-only success", async () => {
    const valid = receipt("entry", "words");
    for (const invalid of [
      undefined, null, {},
      { ...valid, source: { ...valid.source, id: "other" } },
      { ...valid, source: { ...valid.source, text: "changed" } },
      { ...valid, source: { ...valid.source, submittedAtMs: -1 } },
      { ...valid, source: { ...valid.source, submittedAtMs: NaN } },
      { ...valid, persistence: "pending" },
      { ...valid, selfModelChanged: true },
      { ...valid, candidateCreated: true },
    ]) {
      vi.mocked(invoke).mockResolvedValueOnce(invalid);
      await expect(submitExperienceEntry("entry", "words")).rejects.toEqual({ code: "invalidReceipt" });
    }
  });

  it("propagates native failure without manufacturing a saved result", async () => {
    vi.mocked(invoke).mockRejectedValueOnce({ code: "storageUnavailable" });
    await expect(submitExperienceEntry("entry", "words")).rejects.toEqual({ code: "storageUnavailable" });
  });
});

describe("mounted experience-first consumption", () => {
  it.each(["en", "zh-CN"] as const)("accepts a narrative with zero labels and ends at the real receipt (%s)", async locale => {
    const copy = getMessages(locale).capture;
    await render(locale);
    expect(container.querySelectorAll("textarea")).toHaveLength(1);
    expect(container.querySelectorAll("select, input[type=checkbox], fieldset")).toHaveLength(0);
    expect(container.querySelector("#review-title")).toBeNull();
    expect(button(copy.submitEntry).disabled).toBe(true);
    await type(" \n\u3000 ");
    expect(button(copy.submitEntry).disabled).toBe(true);
    const exact = "  今天其实没发生什么，只是突然很想以前的家。\nNothing to ask. 😊  ";
    await type(exact);
    expect(button(copy.submitEntry).disabled).toBe(false);
    await click(copy.submitEntry);
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith("submit_experience_entry", { request: { id: expect.any(String), text: exact } });
    expect(container.querySelector('[role="status"]')?.textContent).toBe(copy.rawSaved);
    expect(container.textContent).not.toContain(copy.recordedOnly); // Task030: real receipt suffices; no extra AI acknowledgement.
    expect(container.textContent).toContain(locale === 'zh-CN' ? '已按仅记录模式保存，没有进行自动理解。' : 'Saved in record-only mode. Automatic understanding was not run.');
    expect(container.querySelector("textarea, fieldset, #review-title, .capture-fields")).toBeNull();
    // No required follow-up/Done operation remains. Leaving this receipt is a
    // completed flow; add-another and manual details are optional user actions.
    expect([...container.querySelectorAll("button")].map(b => b.textContent)).not.toContain(copy.done);
    expect(container.querySelector<HTMLDetailsElement>(".capture-advanced")?.open).toBe(false);
    await click(copy.captureAnother);
    expect((container.querySelector("#natural-input") as HTMLTextAreaElement).value).toBe("");
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("shows pending, prevents duplicate submission, and shows success only after commit acknowledgment", async () => {
    const copy = getMessages("en").capture;
    let complete!: (value: SavedExperienceEntry) => void;
    vi.mocked(invoke).mockReturnValueOnce(new Promise(resolve => { complete = resolve; }));
    await render(); await type("A past choice"); await click(copy.submitEntry);
    expect(button(copy.submitting).disabled).toBe(true);
    expect((container.querySelector("#natural-input") as HTMLTextAreaElement).disabled).toBe(true);
    expect(container.textContent).not.toContain(copy.rawSaved);
    expect(container.querySelector("#saved-title")).toBeNull();
    await click(copy.submitting);
    expect(invoke).toHaveBeenCalledTimes(1);
    const args = vi.mocked(invoke).mock.calls[0][1] as { request: { id: string; text: string } };
    await act(async () => complete(receipt(args.request.id, args.request.text)));
    expect(container.querySelector('[role="status"]')?.textContent).toBe(copy.rawSaved);
  });

  it("keeps failed text editable and retries the same identity without assuming the first attempt was unsaved", async () => {
    const copy = getMessages("en").capture;
    vi.mocked(invoke).mockRejectedValueOnce({ code: "saveFailed" });
    await render(); await type("Exact words\n 😊 "); await click(copy.submitEntry);
    expect(container.querySelector('[role="alert"]')?.textContent).toBe(copy.rawSaveFailed);
    expect(container.querySelector("#saved-title")).toBeNull();
    expect((container.querySelector("#natural-input") as HTMLTextAreaElement).value).toBe("Exact words\n 😊 ");
    expect((container.querySelector("#natural-input") as HTMLTextAreaElement).disabled).toBe(false);
    await click(copy.retrySave);
    expect(vi.mocked(invoke).mock.calls[1]).toEqual(vi.mocked(invoke).mock.calls[0]);
    expect(container.querySelector('[role="status"]')?.textContent).toBe(copy.rawSaved);
  });

  it("treats edited text after failure as a new source submission and retains it on another failure", async () => {
    const copy = getMessages("en").capture;
    vi.mocked(invoke).mockRejectedValueOnce({ code: "saveFailed" }).mockRejectedValueOnce({ code: "saveFailed" });
    await render(); await type("Original draft"); await click(copy.submitEntry);
    await type("Edited draft"); await click(copy.submitEntry);
    const requests = vi.mocked(invoke).mock.calls.map(call => (call[1] as { request: { id: string; text: string } }).request);
    expect(requests[1].id).not.toBe(requests[0].id);
    expect(requests[1].text).toBe("Edited draft");
    expect((container.querySelector("#natural-input") as HTMLTextAreaElement).value).toBe("Edited draft");
    expect(container.querySelector("#saved-title")).toBeNull();
  });

  it("does not turn a malformed acknowledgment into UI success", async () => {
    const copy = getMessages("en").capture;
    vi.mocked(invoke).mockResolvedValueOnce({ source: { id: "wrong", text: "words", submittedAtMs: 1 } });
    await render(); await type("words"); await click(copy.submitEntry);
    expect(container.querySelector('[role="alert"]')?.textContent).toBe(copy.rawSaveFailed);
    expect(container.querySelector("#saved-title")).toBeNull();
  });

  it("preserves manual detail save behind deliberate opening, with the real Raw receipt as provenance", async () => {
    const copy = getMessages("en").capture;
    await render(); await type("An experience"); await click(copy.submitEntry);
    const first = vi.mocked(invoke).mock.calls[0][1] as { request: { id: string; text: string } };
    expect(invoke).toHaveBeenCalledTimes(1);
    await act(async () => { container.querySelector<HTMLDetailsElement>(".capture-advanced")!.open = true; });
    await click(copy.openManualDetails);
    expect(container.querySelector("#review-title")).not.toBeNull();
    expect(invoke).toHaveBeenCalledTimes(1);
    await act(async () => { container.querySelector<HTMLDetailsElement>(".capture-fields details")!.open = true; });
    await type("User-reviewed context", "#capture-context");
    vi.mocked(invoke).mockResolvedValueOnce({ situation: { id: "context", description: "User-reviewed context" }, observations: [], thoughts: [] });
    await click(copy.save);
    const command = vi.mocked(invoke).mock.calls[1];
    expect(command[0]).toBe("save_structured_capture");
    const payload = command[1] as { request: { situation: { sources: unknown[] } } };
    expect(payload.request.situation.sources).toEqual([receipt(first.request.id, first.request.text).source]);
    expect(container.textContent).toContain("User-reviewed context");
    expect(container.textContent).not.toContain(copy.recordedOnly);
    expect(container.querySelector('[role="status"]')?.textContent).toBe(copy.rawSaved);
  });

  it("a failed optional detail save leaves raw success and the manual draft intact, and allows ending", async () => {
    const copy = getMessages("en").capture;
    await render(); await type("Original words"); await click(copy.submitEntry);
    await click(copy.openManualDetails); await type("Reviewed context", "#capture-context");
    vi.mocked(invoke).mockRejectedValueOnce({ code: "saveFailed" });
    await click(copy.save);
    expect(container.querySelector('[role="status"]')?.textContent).toBe(copy.rawSaved);
    expect(container.querySelector('[role="alert"]')?.textContent).toContain(copy.structuredSaveFailed);
    expect((container.querySelector("#capture-context") as HTMLTextAreaElement).value).toBe("Reviewed context");
    await click(copy.done);
    expect(container.querySelector("#saved-title")).not.toBeNull();
    expect(container.textContent).not.toContain(copy.recordedOnly); // Task030: real receipt suffices; no extra AI acknowledgement.
    expect(invoke).toHaveBeenCalledTimes(2);
  });
});
