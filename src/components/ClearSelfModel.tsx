import { useEffect, useRef, useState } from "react";
import { appCognitiveLoop } from "../app/beta_loop";
import { reopenAfterClear } from "../app/model_reset_ui";
import { clearLocalSelfModel } from "../app/native_interaction";
import type { Locale, Messages } from "../i18n";

export function ClearSelfModel({ copy, locale, blocked, cleared }: {
  copy: Messages["portability"]["clear"];
  locale: Locale;
  blocked: boolean;
  cleared: boolean;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const openButton = useRef<HTMLButtonElement>(null);
  const confirming = useRef(false);
  const [state, setState] = useState<"idle" | "working" | "error">("idle");

  const receipt = useRef<HTMLParagraphElement>(null);
  useEffect(() => {
    if (cleared) receipt.current?.focus();
  }, [cleared]);
  useEffect(() => {
    if (state === "error") cancelButton.current?.focus();
  }, [state]);

  function open() {
    setState("idle");
    dialog.current?.showModal();
    cancelButton.current?.focus();
  }

  function close() {
    if (confirming.current) return;
    dialog.current?.close();
    openButton.current?.focus();
  }

  async function confirm() {
    if (confirming.current || !dialog.current?.open) return;
    confirming.current = true;
    setState("working");
    appCognitiveLoop.cancel();
    try {
      await clearLocalSelfModel();
      reopenAfterClear(locale);
    } catch {
      confirming.current = false;
      setState("error");
    }
  }

  return <section className="portability-clear" aria-labelledby="portability-clear-title">
    <h2 id="portability-clear-title">{copy.action}</h2>
    <p id="portability-clear-note">{copy.description}</p>
    {cleared && <p ref={receipt} tabIndex={-1} role="status">{copy.complete}</p>}
    <button ref={openButton} type="button" className="danger-button" disabled={blocked}
      aria-describedby="portability-clear-note" onClick={open}>{copy.action}</button>
    <dialog ref={dialog} className="portability-clear-dialog" aria-labelledby="portability-clear-confirm"
      aria-describedby="portability-clear-scope portability-clear-copies"
      onCancel={event => { event.preventDefault(); close(); }}>
      <h2 id="portability-clear-confirm">{copy.confirmTitle}</h2>
      <p id="portability-clear-scope">{copy.scope}</p>
      <p id="portability-clear-copies">{copy.copies}</p>
      <div className="portability-clear-buttons">
        <button ref={cancelButton} type="button" className="secondary-button"
          disabled={state === "working"} onClick={close}>{copy.cancel}</button>
        <button type="button" className="danger-button"
          disabled={state === "working"} onClick={() => void confirm()}>{copy.confirmAction}</button>
      </div>
      {state !== "idle" && <p role={state === "error" ? "alert" : "status"}>
        {state === "error" ? copy.failed : copy.working}
      </p>}
    </dialog>
  </section>;
}
