// @vitest-environment jsdom
/// <reference types="node" />

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { act, createElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import { createDatabaseBackup, exportUserData, type PortabilityResult } from "../src/app/data_portability";
import { DataPortability } from "../src/components/DataPortability";
import { getMessages } from "../src/i18n";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const file = (path: string) => readFileSync(join(root, path), "utf8");

describe("data portability action boundary", () => {
  it("uses separate payload-free commands for export and backup", async () => {
    vi.mocked(invoke).mockResolvedValueOnce({ status: "cancelled" }).mockResolvedValueOnce({ status: "completed" });
    expect(await exportUserData()).toEqual({ status: "cancelled" });
    expect(await createDatabaseBackup()).toEqual({ status: "completed" });
    expect(invoke).toHaveBeenNthCalledWith(1, "export_user_data");
    expect(invoke).toHaveBeenNthCalledWith(2, "create_database_backup");
  });

  it("lets Rust own file selection and database access", () => {
    const component = file("src/components/DataPortability.tsx");
    expect(file("src/app/data_portability.ts")).not.toMatch(/destination|path|subjectId|sql|writeFile/i);
    expect(component).not.toMatch(/\b(?:SELECT|INSERT|UPDATE|DELETE FROM)\b/i);
  });

  it("registers only the Rust dialog capability, not frontend filesystem authority", () => {
    const cargo = file("src-tauri/Cargo.toml");
    const lib = file("src-tauri/src/lib.rs");
    const capability = file("src-tauri/capabilities/default.json");
    expect(cargo).toContain('tauri-plugin-dialog = "=2.7.3"');
    expect(lib).toContain("tauri_plugin_dialog::init()");
    expect(lib).toContain("commands::export_user_data");
    expect(lib).toContain("commands::create_database_backup");
    expect(file("src-tauri/src/commands.rs")).toContain(".set_parent(&parent)");
    expect(capability).not.toContain("dialog:");
    expect(capability).not.toContain("fs:");
  });
});

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe("portability feedback", () => {
  let host: HTMLDivElement;
  let root: Root;
  const button = (label: string) => [...host.querySelectorAll("button")].find(item => item.textContent === label)!;
  const status = () => host.querySelector('[role="status"]')!.textContent;

  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    host = document.createElement("div");
    document.body.append(host);
    root = createRoot(host);
  });
  afterEach(async () => {
    await act(async () => root.unmount());
    host.remove();
  });

  it.each(["en", "zh-CN"] as const)("explains the file and gives save and cancel feedback in %s", async locale => {
    const messages = getMessages(locale), copy = messages.portability;
    let resolve!: (value: PortabilityResult) => void;
    vi.mocked(invoke).mockReturnValueOnce(new Promise<PortabilityResult>(complete => { resolve = complete; }));
    await act(async () => root.render(createElement(DataPortability, { messages })));
    expect(invoke).not.toHaveBeenCalled();
    expect([...host.querySelectorAll("summary")].map(summary => summary.textContent))
      .toEqual(expect.arrayContaining([copy.readingTitle, copy.retention.title]));
    expect(host.textContent).toContain(copy.retention.exit.description);
    expect(host.textContent).toContain(copy.retention.reset.description);
    expect([...host.querySelectorAll("dt code")].map(key => key.textContent)).toEqual(["rawUserTurns", "candidateReview", "selfModel"]);

    const exportButton = button(copy.exportAction);
    exportButton.focus();
    await act(async () => {
      exportButton.click();
      exportButton.click();
      button(copy.backupAction).click();
    });
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith("export_user_data");
    expect(exportButton.getAttribute("aria-disabled")).toBe("true");
    expect(document.activeElement).toBe(exportButton);
    expect(status()).toBe(copy.workingExport);
    await act(async () => resolve({ status: "cancelled" }));
    expect(status()).toBe(copy.cancelled);
    expect(exportButton.getAttribute("aria-disabled")).toBe("false");

    vi.mocked(invoke).mockResolvedValueOnce({ status: "completed" });
    await act(async () => exportButton.click());
    expect(status()).toBe(copy.exportComplete);
    expect(document.activeElement).toBe(exportButton);
  });

  it("shows safe messages for an existing destination and an unknown native error", async () => {
    const messages = getMessages("en"), copy = messages.portability;
    vi.mocked(invoke).mockRejectedValueOnce({ code: "destinationExists", message: "private text" })
      .mockRejectedValueOnce({ code: "constructor", message: "private path" });
    await act(async () => root.render(createElement(DataPortability, { messages })));
    await act(async () => button(copy.exportAction).click());
    expect(status()).toBe(copy.errors.destinationExists);
    await act(async () => button(copy.backupAction).click());
    expect(status()).toBe(copy.errors.backupFailed);
    expect(host.textContent).not.toContain("private text");
    expect(host.textContent).not.toContain("private path");
  });
});
