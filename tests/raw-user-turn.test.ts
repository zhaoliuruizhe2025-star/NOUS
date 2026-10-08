/// <reference types="node" />

import { invoke } from "@tauri-apps/api/core";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { deleteRawUserTurn, loadRawUserTurns, submitRawUserTurn } from "../src/app/raw_user_turn";
import { StructuredCapture } from "../src/components/StructuredCapture";
import { getMessages } from "../src/i18n";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const source = (path: string) => readFileSync(join(root, path), "utf8");

beforeEach(() => vi.clearAllMocks());

describe("raw user turn frontend boundary", () => {
  it("keeps an unsent natural draft transient and explains the current limits", () => {
    for (const locale of ["en", "zh-CN"] as const) {
      const messages = getMessages(locale);
      const markup = renderToStaticMarkup(createElement(StructuredCapture, { messages }));
      expect(markup).toContain(messages.capture.temporaryNote);
    expect(markup).toContain(messages.capture.composeBody);
    expect(markup).toContain(messages.capture.capabilityNote);
      expect(markup).not.toContain(messages.capture.rawSaved);
      expect(markup).not.toContain(messages.capture.reviewTitle);
    }
    expect(invoke).not.toHaveBeenCalled();
    const capture = source("src/components/StructuredCapture.tsx");
    expect(capture).toContain('onClick={handleSubmit}');
    expect(capture).toContain("submitExperienceEntry(id, rawInput)");
    expect(capture).toContain('setPhase("review")');
    expect(capture).toContain('setPhase("compose")');
    expect(capture).toContain("setRawError(true)");
    expect(capture).toContain("setSaved(result)");
    expect(capture).toContain("copy.structuredSaveFailed");
    expect(source("src/app/App.tsx")).toContain('hidden={area !== "home"}');
  });

  it("uses one typed submit operation with exact text and separate inspect/delete operations", async () => {
    const exact = "  我 feel anxious 😊\nnext line  ";
    const saved = { id: "turn", text: exact, submittedAtMs: 11 };
    vi.mocked(invoke).mockResolvedValueOnce(saved).mockResolvedValueOnce([saved]).mockResolvedValueOnce(undefined);
    expect(await submitRawUserTurn("turn", exact)).toEqual(saved);
    expect(invoke).toHaveBeenNthCalledWith(1, "submit_raw_user_turn", { request: { id: "turn", text: exact } });
    expect(await loadRawUserTurns()).toEqual([saved]);
    expect(invoke).toHaveBeenNthCalledWith(2, "load_raw_user_turns");
    await deleteRawUserTurn("turn");
    expect(invoke).toHaveBeenNthCalledWith(3, "delete_raw_user_turn", { request: { id: "turn" } });
    expect(source("src/app/raw_user_turn.ts")).not.toContain("subjectId");
    expect(source("src/app/raw_user_turn.ts")).not.toContain("@tauri-apps/plugin-sql");
  });
});
