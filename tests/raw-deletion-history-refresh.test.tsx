// @vitest-environment jsdom

import { invoke } from "@tauri-apps/api/core";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "../src/app/App";
import type { StructuredHistory } from "../src/app/history";
import { getMessages } from "../src/i18n";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const messages = getMessages("en");
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
const rawTurn = { id: "raw-1", text: "Original submitted wording", submittedAtMs: 1 };
const structuredText = "Independently saved observation";

function history(sourceDeleted: boolean): StructuredHistory {
  return {
    contexts: [],
    standaloneObservations: [{
      id: "observation-1",
      content: structuredText,
      stateToken: "initial:observation:observation-1",
      corrected: false,
      corrections: [],
      provenance: [{
        representationSequence: 0,
        originKind: "userManualEntry",
        sources: [{
          id: "source-1",
          status: sourceDeleted ? "deleted" : "available",
          rawUserTurnId: sourceDeleted ? null : rawTurn.id,
        }],
      }],
    }],
    standaloneThoughts: [],
  };
}

let container: HTMLDivElement;
let root: Root;
let sourceDeleted: boolean;
let deletionFails: boolean;
let historyLoads: number;
let deferHistoryReload: boolean;
let resolveHistoryReload: ((data: StructuredHistory) => void) | null;

function button(label: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find((item) => item.textContent === label);
  if (!found) throw new Error(`Missing button: ${label}`);
  return found;
}

async function click(label: string) {
  await act(async () => {
    button(label).dispatchEvent(new MouseEvent("click", { bubbles: true }));
  });
}

beforeEach(() => {
  vi.clearAllMocks();
  sourceDeleted = false;
  deletionFails = false;
  historyLoads = 0;
  deferHistoryReload = false;
  resolveHistoryReload = null;
  vi.mocked(invoke).mockImplementation(((command: string) => {
    switch (command) {
      case "database_status": return Promise.resolve({ schemaVersion: 13 });
      case "semantic_provider_status": return Promise.resolve({ status: "NOT_CONFIGURED", configured: false });
      case "load_raw_user_turns": return Promise.resolve(sourceDeleted ? [] : [rawTurn]);
      case "load_structured_history":
        historyLoads += 1;
        if (historyLoads === 2 && deferHistoryReload) {
          return new Promise<StructuredHistory>((resolve) => { resolveHistoryReload = resolve; });
        }
        return Promise.resolve(history(sourceDeleted));
      case "delete_raw_user_turn":
        if (deletionFails) return Promise.reject(new Error("delete failed"));
        sourceDeleted = true;
        return Promise.resolve(undefined);
      default: throw new Error(`Unexpected command: ${command}`);
    }
  }) as typeof invoke);
  container = document.createElement("div");
  document.body.append(container);
  root = createRoot(container);
});

afterEach(async () => {
  await act(async () => root.unmount());
  container.remove();
});

async function openSavedHistory() {
  await act(async () => root.render(<App />));
  await click(messages.visual.settings);
  await click(messages.product.self.openSaved);
  expect(historyLoads).toBe(1);
  expect(container.textContent).toContain(structuredText);
  expect(container.textContent).toContain(messages.history.provenance.availableSource.replace("{id}", rawTurn.id));
}

describe("RawUserTurn deletion refreshes mounted structured history", () => {
  it("reloads the open history and displays the deleted marker while preserving the structured record", async () => {
    await openSavedHistory();
    deferHistoryReload = true;
    const provenance = container.querySelector("details.source-provenance") as HTMLDetailsElement;
    provenance.open = true;

    await click(messages.rawHistory.delete);
    await click(messages.rawHistory.confirmDelete);

    expect(historyLoads).toBe(2);
    expect(container.querySelector(".history-records")?.hasAttribute("hidden")).toBe(true);
    expect(container.textContent).toContain(messages.history.loading);
    const finishReload = resolveHistoryReload;
    if (!finishReload) throw new Error("Structured history did not request a reload");
    await act(async () => finishReload(history(true)));

    expect(container.querySelector("details.source-provenance")).toBe(provenance);
    expect(provenance.open).toBe(true);
    expect(container.querySelector(".history-records")?.hasAttribute("hidden")).toBe(false);
    expect(container.textContent).toContain(messages.history.provenance.deletedSource);
    expect(container.textContent).not.toContain(messages.history.provenance.availableSource.replace("{id}", rawTurn.id));
    expect(container.textContent).toContain(structuredText);
  });

  it("keeps available provenance and does not reload structured history when deletion fails", async () => {
    deletionFails = true;
    await openSavedHistory();

    await click(messages.rawHistory.delete);
    await click(messages.rawHistory.confirmDelete);

    expect(historyLoads).toBe(1);
    expect(container.textContent).toContain(messages.history.provenance.availableSource.replace("{id}", rawTurn.id));
    expect(container.textContent).not.toContain(messages.history.provenance.deletedSource);
    expect(container.textContent).toContain(structuredText);
    expect(container.textContent).toContain(rawTurn.text);
  });
});
