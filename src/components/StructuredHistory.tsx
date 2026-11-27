import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";

import type { RecallTarget } from "../app/record_recall";
import type { Messages } from "../i18n";
import {
  isStructuredHistoryEmpty,
  loadStructuredHistory,
  type StructuredHistory as StructuredHistoryData,
  type StructuredHistoryCommandError,
  type StructuredHistoryThought,
  type StructuredHistoryObservation,
} from "../app/history";
import { StructuredCorrection, type CorrectableRecord } from "./StructuredCorrection";
import { StructuredDeletion } from "./StructuredDeletion";

type OpenDeletion = (record: CorrectableRecord, opener: HTMLButtonElement) => void;

function RecordActions({ selected, messages, onCorrect, onDelete }: {
  selected: CorrectableRecord;
  messages: Messages;
  onCorrect: (record: CorrectableRecord) => void;
  onDelete: OpenDeletion;
}) {
  const copy = messages.correction;
  const sourceCopy = messages.history.provenance;
  return (
    <div className="history-record-actions">
      <details className="source-provenance">
        <summary>{sourceCopy.title}</summary>
        <p>{sourceCopy.meaning}</p>
        <ol>{Array.from({ length: selected.record.corrections.length + 1 }, (_, sequence) => {
          const version = selected.record.provenance.find((item) => item.representationSequence === sequence);
          return <li key={sequence}>
            <strong>{sequence === 0 ? sourceCopy.original : sourceCopy.correction.replace("{value}", String(sequence))}</strong>
            {!version ? <p>{sourceCopy.notRecorded}</p>
              : version.sources.length === 0 ? <p>{sourceCopy.noDesignatedSource}</p>
                : <ul>{version.sources.map((source) => <li key={source.id}>
                  {source.status === "deleted" ? sourceCopy.deletedSource
                    : sourceCopy.availableSource.replace("{id}", source.rawUserTurnId ?? "")}
                </li>)}</ul>}
          </li>;
        })}</ol>
      </details>
      {selected.record.corrected && <details className="correction-provenance">
        <summary>{copy.corrected}</summary>
        <p>{copy.priorMeaning}</p>
        <ol>{selected.kind === "situation"
          ? selected.record.corrections.map((item) => <li key={item.sequence}>
              <strong>{copy.sequence.replace("{value}", String(item.sequence))}</strong>
              <p>{copy.before}: {item.beforeDescription}</p>
              <p>{copy.after}: {item.afterDescription}</p>
              {item.note && <p>{copy.noteDisplay}: {item.note}</p>}
            </li>)
          : selected.kind === "observation"
            ? selected.record.corrections.map((item) => <li key={item.sequence}>
                <strong>{copy.sequence.replace("{value}", String(item.sequence))}</strong>
                <p>{copy.before}: {item.beforeContent}</p>
                <p>{copy.after}: {item.afterContent}</p>
                <p>{copy.beforeContext}: {item.beforeContext?.description ?? copy.noContext}</p>
                <p>{copy.afterContext}: {item.afterContext?.description ?? copy.noContext}</p>
                {item.note && <p>{copy.noteDisplay}: {item.note}</p>}
              </li>)
            : selected.record.corrections.map((item) => <li key={item.sequence}>
                <strong>{copy.sequence.replace("{value}", String(item.sequence))}</strong>
                <p>{copy.before}: {item.beforeContent}</p>
                <p>{copy.after}: {item.afterContent}</p>
                <p>{copy.beforeContext}: {item.beforeContext?.description ?? copy.noContext}</p>
                <p>{copy.afterContext}: {item.afterContext?.description ?? copy.noContext}</p>
                <p>{copy.beforeConviction}: {item.beforeSubjectiveConviction ?? copy.notReported}</p>
                <p>{copy.afterConviction}: {item.afterSubjectiveConviction ?? copy.notReported}</p>
                {item.note && <p>{copy.noteDisplay}: {item.note}</p>}
              </li>)}</ol>
      </details>}
      <button type="button" className="text-button" onClick={() => onCorrect(selected)}>{copy.open}</button>
      <button type="button" className="text-button deletion-open" onClick={event => onDelete(selected, event.currentTarget)}>{messages.deletion.open}</button>
    </div>
  );
}

function ObservationItem({ observation, contextId, messages, onCorrect, onDelete }: {
  observation: StructuredHistoryObservation;
  contextId: string | null;
  messages: Messages;
  onCorrect: (record: CorrectableRecord) => void;
  onDelete: OpenDeletion;
}) {
  return <li><p>{observation.content}</p><RecordActions selected={{ kind: "observation", record: observation, contextId }} messages={messages} onCorrect={onCorrect} onDelete={onDelete} /></li>;
}

type HistoryState =
  | { status: "loading" }
  | { status: "loaded"; history: StructuredHistoryData }
  | { status: "error"; code: string };

function errorCode(error: unknown): string {
  if (typeof error === "object" && error !== null && "code" in error) {
    return String((error as StructuredHistoryCommandError).code);
  }
  return "loadFailed";
}

function ThoughtItem({
  thought,
  contextId,
  messages,
  onCorrect,
  onDelete,
}: {
  thought: StructuredHistoryThought;
  contextId: string | null;
  messages: Messages;
  onCorrect: (record: CorrectableRecord) => void;
  onDelete: OpenDeletion;
}) {
  return (
    <li>
      <p>{thought.content}</p>
      {thought.subjectiveConviction !== null && (
        <small>
          {messages.history.conviction.replace(
            "{value}",
            String(thought.subjectiveConviction),
          )}
        </small>
      )}
      <RecordActions selected={{ kind: "thought", record: thought, contextId }} messages={messages} onCorrect={onCorrect} onDelete={onDelete} />
    </li>
  );
}

function findRecord(history: StructuredHistoryData, focus: RecallTarget): CorrectableRecord | undefined {
  for (const context of history.contexts) {
    if (focus.kind === "situation" && context.id === focus.id) return { kind: "situation", record: context };
    if (focus.kind === "observation") {
      const record = context.observations.find(item => item.id === focus.id);
      if (record) return { kind: "observation", record, contextId: context.id };
    }
    if (focus.kind === "thought") {
      const record = context.thoughts.find(item => item.id === focus.id);
      if (record) return { kind: "thought", record, contextId: context.id };
    }
  }
  if (focus.kind === "observation") {
    const record = history.standaloneObservations.find(item => item.id === focus.id);
    if (record) return { kind: "observation", record, contextId: null };
  }
  if (focus.kind === "thought") {
    const record = history.standaloneThoughts.find(item => item.id === focus.id);
    if (record) return { kind: "thought", record, contextId: null };
  }
}

export function StructuredHistory({ messages, refreshGeneration = 0, onDeleted, focus }: {
  messages: Messages;
  refreshGeneration?: number;
  onDeleted?: () => void;
  focus?: RecallTarget;
}) {
  const copy = messages.history;
  const titleId = useId();
  const [state, setState] = useState<HistoryState>({ status: "loading" });
  const [loadedGeneration, setLoadedGeneration] = useState(refreshGeneration);
  const [loadAttempt, setLoadAttempt] = useState(0);
  const [selected, setSelected] = useState<CorrectableRecord | null>(null);
  const [deleteSelected, setDeleteSelected] = useState<CorrectableRecord | null>(null);
  const [deleted, setDeleted] = useState(false);
  const deleteOpener = useRef<HTMLButtonElement>(null);
  const receipt = useRef<HTMLParagraphElement>(null);
  const refreshing = loadedGeneration !== refreshGeneration;
  const visibleState: HistoryState = refreshing ? { status: "loading" } : state;

  function openDeletion(record: CorrectableRecord, opener: HTMLButtonElement) {
    deleteOpener.current = opener;
    setDeleted(false);
    setDeleteSelected(record);
  }

  useLayoutEffect(() => {
    if (deleteSelected) return;
    if (deleted) receipt.current?.focus();
    else deleteOpener.current?.focus();
    deleteOpener.current = null;
  }, [deleteSelected, deleted]);

  function reload() {
    setSelected(null);
    setDeleteSelected(null);
    setState({ status: "loading" });
    setLoadedGeneration(refreshGeneration);
    setLoadAttempt((attempt) => attempt + 1);
  }

  useEffect(() => {
    let active = true;
    loadStructuredHistory()
      .then((history) => {
        if (active) {
          setSelected(null);
          setDeleteSelected(null);
          setState({ status: "loaded", history });
          setLoadedGeneration(refreshGeneration);
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setState({ status: "error", code: errorCode(error) });
          setLoadedGeneration(refreshGeneration);
        }
      });
    return () => {
      active = false;
    };
  }, [loadAttempt, refreshGeneration]);

  const focused = focus && visibleState.status === "loaded" ? findRecord(visibleState.history, focus) : undefined;
  const corrections = focused?.record.corrections;
  const revision = corrections?.[corrections.length - 1]?.sequence ?? 0;
  const errorMessage =
    visibleState.status === "error"
      ? copy.errors[visibleState.code as keyof typeof copy.errors] ?? copy.errors.loadFailed
      : null;

  return (
    <section className="history-card" aria-labelledby={titleId}>
      {!focus && <p className="eyebrow">{copy.eyebrow}</p>}
      <h1 id={titleId}>{focus ? messages.recordRecall.kinds[focus.kind] : copy.title}</h1>
      {!focus && <><p className="history-scope">{copy.scope}</p><p className="history-order">{copy.order}</p></>}
      <p ref={receipt} role="status" tabIndex={-1} hidden={!deleted}>{deleted && messages.deletion.deleted}</p>

      {visibleState.status === "loading" && <p role="status">{copy.loading}</p>}

      {visibleState.status === "error" && (
        <div className="history-error" role="alert">
          <p>{errorMessage}</p>
          <button
            className="secondary-button"
            type="button"
            onClick={reload}
          >
            {copy.retry}
          </button>
        </div>
      )}

      {visibleState.status === "loaded" && selected && !deleteSelected && (
        <StructuredCorrection
          key={`${selected.kind}:${selected.record.id}:${selected.record.stateToken}`}
          selected={selected}
          contexts={visibleState.history.contexts}
          messages={messages}
          onCancel={() => setSelected(null)}
          onStale={reload}
          onSaved={(history) => {
            setState({ status: "loaded", history });
            setSelected(null);
            window.dispatchEvent(new Event("nous-structured-record-changed"));
          }}
        />
      )}

      {visibleState.status === "loaded" && deleteSelected && !selected && (
        <StructuredDeletion
          key={`${deleteSelected.kind}:${deleteSelected.record.id}:${deleteSelected.record.stateToken}`}
          selected={deleteSelected}
          messages={messages}
          onCancel={() => setDeleteSelected(null)}
          onStale={reload}
          onDeleted={(history) => {
            setState({ status: "loaded", history });
            setDeleteSelected(null);
            setDeleted(true);
            onDeleted?.();
            window.dispatchEvent(new Event("nous-structured-record-changed"));
          }}
        />
      )}

      {focus && visibleState.status === "loaded" && !selected && !deleteSelected && (
        focused && revision === focus.revision ? <article className="history-context">
          <p className="record-recall-wording">{focused.kind === "situation" ? focused.record.description : focused.record.content}</p>
          <RecordActions selected={focused} messages={messages} onCorrect={setSelected} onDelete={openDeletion} />
        </article> : <p>{messages.recordRecall.unavailable}</p>
      )}
      {!focus && visibleState.status === "loaded" && !selected && !deleteSelected && isStructuredHistoryEmpty(visibleState.history) && (
        <p className="history-empty">{copy.empty}</p>
      )}

      {!focus && state.status === "loaded" && !selected && !isStructuredHistoryEmpty(state.history) && (
        <div className="history-records" hidden={refreshing || deleteSelected !== null}>
          {state.history.contexts.length > 0 && (
            <section aria-labelledby="history-contexts-title">
              <h2 id="history-contexts-title">{copy.contexts}</h2>
              <div className="history-context-list">
                {state.history.contexts.map((context) => (
                  <article className="history-context" key={context.id}>
                    <h3>{context.description}</h3>
                    <RecordActions selected={{ kind: "situation", record: context }} messages={messages} onCorrect={setSelected} onDelete={openDeletion} />
                    {context.observations.length > 0 && (
                      <section>
                        <h4>{copy.observations}</h4>
                        <ul>
                          {context.observations.map((observation) => (
                            <ObservationItem key={observation.id} observation={observation} contextId={context.id} messages={messages} onCorrect={setSelected} onDelete={openDeletion} />
                          ))}
                        </ul>
                      </section>
                    )}
                    {context.thoughts.length > 0 && (
                      <section>
                        <h4>{copy.thoughts}</h4>
                        <ul>
                          {context.thoughts.map((thought) => (
                            <ThoughtItem
                              key={thought.id}
                              thought={thought}
                              contextId={context.id}
                              messages={messages}
                              onCorrect={setSelected}
                              onDelete={openDeletion}
                            />
                          ))}
                        </ul>
                      </section>
                    )}
                  </article>
                ))}
              </div>
            </section>
          )}

          {state.history.standaloneObservations.length > 0 && (
            <section>
              <h2>{copy.standaloneObservations}</h2>
              <ul>
                {state.history.standaloneObservations.map((observation) => (
                  <ObservationItem key={observation.id} observation={observation} contextId={null} messages={messages} onCorrect={setSelected} onDelete={openDeletion} />
                ))}
              </ul>
            </section>
          )}

          {state.history.standaloneThoughts.length > 0 && (
            <section>
              <h2>{copy.standaloneThoughts}</h2>
              <ul>
                {state.history.standaloneThoughts.map((thought) => (
                  <ThoughtItem
                    key={thought.id}
                    thought={thought}
                    contextId={null}
                    messages={messages}
                    onCorrect={setSelected}
                    onDelete={openDeletion}
                  />
                ))}
              </ul>
            </section>
          )}
        </div>
      )}
    </section>
  );
}
