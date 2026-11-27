// @vitest-environment jsdom
import { act, createElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../src/app/beta_loop", () => ({ appCognitiveLoop: { cancel: vi.fn() } }));
vi.mock("../src/app/data_portability", () => ({
  selectBackupForRestore: vi.fn(), cancelBackupRestore: vi.fn(),
  restoreDatabaseBackup: vi.fn(), reopenAfterBackupRestore: vi.fn(),
}));
vi.mock("../src/app/living_layout", () => ({ clearLivingSlots: vi.fn() }));

import { appCognitiveLoop } from "../src/app/beta_loop";
import { cancelBackupRestore, reopenAfterBackupRestore, restoreDatabaseBackup, selectBackupForRestore } from "../src/app/data_portability";
import { clearLivingSlots } from "../src/app/living_layout";
import { RestoreBackup } from "../src/components/RestoreBackup";
import { getMessages, type Locale } from "../src/i18n";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
const preview = { id: "approved-selection", fileName: "my-backup.sqlite", schemaVersion: 15 };
let host: HTMLDivElement;
let root: Root;
const button = (label: string) => [...host.querySelectorAll("button")].find(el => el.textContent === label)!;
const dialog = () => host.querySelector("dialog")!;
const click = (label: string) => act(async () => button(label).click());
const escape = () => act(async () => dialog().dispatchEvent(new Event("cancel", { cancelable: true })));

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(selectBackupForRestore).mockResolvedValue(preview);
  vi.mocked(cancelBackupRestore).mockResolvedValue();
  vi.mocked(reopenAfterBackupRestore).mockResolvedValue();
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
});

afterEach(async () => {
  await act(async () => root.unmount());
  host.remove();
});

async function mount(locale: Locale = "en") {
  const copy = getMessages(locale).portability.restore;
  await act(async () => root.render(createElement(RestoreBackup, { copy, blocked: false })));
  return copy;
}

it.each(["en", "zh-CN"] as const)("reviews the selected file and replacement scope before any restore in %s", async locale => {
  const copy = await mount(locale);
  await click(copy.select);
  expect(dialog().open).toBe(true);
  expect(dialog().textContent).toContain(preview.fileName);
  expect(dialog().textContent).toContain(copy.scope);
  expect(dialog().textContent).toContain(copy.copies);
  expect(document.activeElement).toBe(button(copy.cancel));
  await escape();
  expect(dialog().open).toBe(false);
  expect(document.activeElement).toBe(button(copy.select));
  expect(cancelBackupRestore).toHaveBeenCalledWith(preview.id);
  expect(restoreDatabaseBackup).not.toHaveBeenCalled();
  expect(appCognitiveLoop.cancel).not.toHaveBeenCalled();
});

it("handles file picker cancellation and distinguishes invalid and unsupported backups", async () => {
  const copy = await mount();
  vi.mocked(selectBackupForRestore).mockResolvedValueOnce(null);
  await click(copy.select);
  expect(host.querySelector('[role="status"]')?.textContent).toBe(copy.cancelled);
  expect(dialog().open).toBe(false);
  vi.mocked(selectBackupForRestore).mockRejectedValueOnce("restoreInvalidBackup");
  await click(copy.select);
  expect(host.querySelector('[role="alert"]')?.textContent).toBe(copy.invalid);
  vi.mocked(selectBackupForRestore).mockRejectedValueOnce("restoreUnsupportedBackup");
  await click(copy.select);
  expect(host.querySelector('[role="alert"]')?.textContent).toBe(copy.unsupported);
  expect(document.activeElement).toBe(button(copy.select));
  expect(restoreDatabaseBackup).not.toHaveBeenCalled();
});

it("waits for a verified result and offers reopen with the recovery file", async () => {
  const copy = await mount();
  await click(copy.select);
  let done!: (value: Awaited<ReturnType<typeof restoreDatabaseBackup>>) => void;
  vi.mocked(restoreDatabaseBackup).mockReturnValueOnce(new Promise(resolve => { done = resolve; }));
  await click(copy.confirm);
  expect(restoreDatabaseBackup).toHaveBeenCalledWith(preview.id);
  expect(appCognitiveLoop.cancel).toHaveBeenCalledOnce();
  await escape();
  expect(dialog().open).toBe(true);
  expect(clearLivingSlots).not.toHaveBeenCalled();
  await act(async () => done({ status: "restored", recoveryFile: "saved-recovery.sqlite" }));
  expect(dialog().textContent).toContain(copy.restored);
  expect(dialog().textContent).toContain("saved-recovery.sqlite");
  expect(clearLivingSlots).toHaveBeenCalledOnce();
  expect(document.activeElement).toBe(button(copy.reopen));
  await click(copy.reopen);
  expect(reopenAfterBackupRestore).toHaveBeenCalledOnce();
});

it("offers safe recovery feedback on failure without clearing layouts or reporting success", async () => {
  const copy = await mount();
  await click(copy.select);
  vi.mocked(restoreDatabaseBackup).mockRejectedValueOnce(new Error("private path"));
  await click(copy.confirm);
  expect(dialog().querySelector('[role="alert"]')?.textContent).toBe(copy.beforeApplyFailed);
  expect(dialog().textContent).not.toContain("private path");
  expect(document.activeElement).toBe(button(copy.cancel));
  await escape();
  await click(copy.select);
  vi.mocked(restoreDatabaseBackup).mockResolvedValueOnce({ status: "recoveryRequired", recoveryFile: "saved-recovery.sqlite" });
  await click(copy.confirm);
  expect(dialog().querySelector('[role="alert"]')?.textContent).toBe(copy.recoveryRequired);
  expect(dialog().textContent).toContain("saved-recovery.sqlite");
  expect(button(copy.reopen)).toBeUndefined();
  expect(clearLivingSlots).not.toHaveBeenCalled();
});

