import { useEffect, useRef, useState } from "react";

import { appCognitiveLoop } from "../app/beta_loop";
import { cancelBackupRestore, reopenAfterBackupRestore, restoreDatabaseBackup, selectBackupForRestore, type RestorePreview, type RestoreResult } from "../app/data_portability";
import { clearLivingSlots } from "../app/living_layout";
import type { Messages } from "../i18n";

type Copy = Messages["portability"]["restore"];
type Selection = { kind: "review" | "applying" | "error"; backup: RestorePreview };
type Status = { kind: "idle" | "selecting" | "cancelled" }
  | { kind: "selectionError"; message: string }
  | Selection
  | { kind: "finished"; result: RestoreResult };

export function RestoreBackup({ copy, blocked }: { copy: Copy; blocked: boolean }) {
  const [status, setStatus] = useState<Status>({ kind: "idle" });
  const [reopenFailed, setReopenFailed] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const reopenButton = useRef<HTMLButtonElement>(null);
  const finalNotice = useRef<HTMLParagraphElement>(null);
  const working = useRef(false);

  useEffect(() => {
    if (status.kind === "review" || status.kind === "error") cancelButton.current?.focus();
    if (status.kind === "finished") (reopenButton.current ?? finalNotice.current)?.focus();
  }, [status]);

  async function choose() {
    if (blocked || working.current) return;
    working.current = true;
    setStatus({ kind: "selecting" });
    try {
      const backup = await selectBackupForRestore();
      if (backup) {
        dialog.current?.showModal();
        setStatus({ kind: "review", backup });
      } else {
        setStatus({ kind: "cancelled" });
        opener.current?.focus();
      }
    } catch (error) {
      setStatus({ kind: "selectionError", message: error === "restoreUnsupportedBackup"
        ? copy.unsupported : error === "restoreInvalidBackup" ? copy.invalid : copy.selectionFailed });
      opener.current?.focus();
    } finally {
      working.current = false;
    }
  }

  function cancel() {
    if (working.current || status.kind === "finished") return;
    if ("backup" in status) void cancelBackupRestore(status.backup.id).catch(() => {});
    dialog.current?.close();
    setStatus({ kind: "cancelled" });
    opener.current?.focus();
  }

  async function confirm() {
    if (working.current || status.kind !== "review" || !dialog.current?.open) return;
    working.current = true;
    const backup = status.backup;
    setStatus({ kind: "applying", backup });
    appCognitiveLoop.cancel();
    try {
      const result = await restoreDatabaseBackup(backup.id);
      if (result.status === "restored") clearLivingSlots();
      setStatus({ kind: "finished", result });
    } catch {
      setStatus({ kind: "error", backup });
    } finally {
      working.current = false;
    }
  }

  const result = status.kind === "finished" ? status.result : null;
  return <section className="portability-clear" aria-labelledby="portability-restore-title">
    <h2 id="portability-restore-title">{copy.title}</h2>
    <p id="portability-restore-note">{copy.description}</p>
    <button ref={opener} type="button" aria-disabled={blocked || status.kind === "selecting"}
      aria-describedby="portability-restore-note" onClick={() => void choose()}>{copy.select}</button>
    {status.kind === "selecting" && <p role="status">{copy.checking}</p>}
    {status.kind === "cancelled" && <p role="status">{copy.cancelled}</p>}
    {status.kind === "selectionError" && <p role="alert">{status.message}</p>}
    <dialog ref={dialog} className="portability-clear-dialog" aria-labelledby="portability-restore-confirm"
      aria-describedby={result ? "portability-restore-result" : "portability-restore-scope portability-restore-copies"}
      onCancel={event => { event.preventDefault(); cancel(); }}>
      <h2 id="portability-restore-confirm">{copy.confirmTitle}</h2>
      {"backup" in status && <p><strong>{status.backup.fileName}</strong></p>}
      {!result && <>
        <p id="portability-restore-scope">{copy.scope}</p>
        <p id="portability-restore-copies">{copy.copies}</p>
        <div className="portability-clear-buttons">
          <button ref={cancelButton} type="button" className="secondary-button"
            disabled={status.kind === "applying"} onClick={cancel}>{copy.cancel}</button>
          <button type="button" className="danger-button"
            disabled={status.kind !== "review"} onClick={() => void confirm()}>{copy.confirm}</button>
        </div>
      </>}
      {status.kind === "applying" && <p role="status">{copy.applying}</p>}
      {status.kind === "error" && <p role="alert">{copy.beforeApplyFailed}</p>}
      {result && <>
        <p id="portability-restore-result" ref={finalNotice} tabIndex={-1} role={result.status === "restored" ? "status" : "alert"}>
          {result.status === "restored" ? copy.restored
            : result.status === "originalPreserved" ? copy.originalPreserved : copy.recoveryRequired}
        </p>
        {result.recoveryFile && <p>{copy.recoveryCopy}<br /><code style={{ overflowWrap: "anywhere" }}>{result.recoveryFile}</code></p>}
        {result.status !== "recoveryRequired" && <button ref={reopenButton} type="button"
          onClick={() => void reopenAfterBackupRestore().catch(() => setReopenFailed(true))}>{copy.reopen}</button>}
        {reopenFailed && <p role="alert">{copy.reopenFailed}</p>}
      </>}
    </dialog>
  </section>;
}

