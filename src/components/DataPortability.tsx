import { useRef, useState } from "react";

import { createDatabaseBackup, exportUserData } from "../app/data_portability";
import type { Locale, Messages } from "../i18n";
import { ClearSelfModel } from "./ClearSelfModel";
import { RestoreBackup } from "./RestoreBackup";

type Action = "export" | "backup";
type State = { kind: "idle" } | { kind: "working"; action: Action }
  | { kind: "completed"; action: Action } | { kind: "cancelled" }
  | { kind: "error"; action: Action; code?: string };

export function DataPortability({ messages, locale = "en", cleared = false }: {
  messages: Messages;
  locale?: Locale;
  cleared?: boolean;
}) {
  const [state, setState] = useState<State>({ kind: "idle" });
  const saving = useRef(false);
  const copy = messages.portability;
  const { title: retentionTitle, ...retentionOptions } = copy.retention;

  async function run(action: Action) {
    if (saving.current) return;
    saving.current = true;
    setState({ kind: "working", action });
    try {
      const result = action === "export" ? await exportUserData() : await createDatabaseBackup();
      setState(result.status === "cancelled" ? { kind: "cancelled" } : { kind: "completed", action });
    } catch (error) {
      const code = typeof error === "object" && error !== null && "code" in error
        && typeof error.code === "string" ? error.code : undefined;
      setState({ kind: "error", action, code });
    } finally {
      saving.current = false;
    }
  }

  const errorCopy = copy.errors as Record<string, string>;
  const working = state.kind === "working";
  const errorMessage = state.kind === "error" && (state.code && Object.prototype.hasOwnProperty.call(errorCopy, state.code)
    ? errorCopy[state.code] : state.action === "export" ? copy.errors.exportFailed : copy.errors.backupFailed);
  return <section className="portability-card" aria-labelledby="portability-title">
    <p className="eyebrow">{copy.eyebrow}</p>
    <h1 id="portability-title">{copy.title}</h1>
    <div className="portability-actions">
      <div>
        <h2>{copy.exportAction}</h2>
        <p id="portability-export-note">{copy.exportExplanation}</p>
        <button type="button" aria-disabled={working} aria-describedby="portability-export-note portability-privacy"
          onClick={() => void run("export")}>
          {copy.exportAction}
        </button>
      </div>
      <div>
        <h2>{copy.backupAction}</h2>
        <p>{copy.backupExplanation}</p>
        <button type="button" aria-disabled={working} onClick={() => void run("backup")}>
          {copy.backupAction}
        </button>
      </div>
    </div>
    <p id="portability-privacy" className="portability-privacy">{copy.privacy}</p>
    <p role="status">
      {state.kind === "working" && (state.action === "export" ? copy.workingExport : copy.workingBackup)}
      {state.kind === "completed" && (state.action === "export" ? copy.exportComplete : copy.backupComplete)}
      {state.kind === "cancelled" && copy.cancelled}
      {errorMessage}
    </p>
    <RestoreBackup copy={copy.restore} blocked={working} />
    <ClearSelfModel copy={copy.clear} locale={locale} blocked={working} cleared={cleared} />
    <details>
      <summary>{retentionTitle}</summary>
      <dl>
        {Object.entries(retentionOptions).map(([key, entry]) =>
          <div key={key}><dt>{entry.label}</dt><dd>{entry.description}</dd></div>)}
      </dl>
    </details>
    <details>
      <summary>{copy.readingTitle}</summary>
      <p>{copy.readingExplanation}</p>
      <dl>
        <dt><code>rawUserTurns</code></dt><dd>{copy.originalsDescription}</dd>
        <dt><code>candidateReview</code></dt><dd>{copy.candidateDescription}</dd>
        <dt><code>selfModel</code></dt><dd>{copy.modelDescription}</dd>
      </dl>
    </details>
  </section>;
}
