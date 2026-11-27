import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from "react";

import { deleteRawUserTurn, loadRawUserTurns, type RawUserTurn } from "../app/raw_user_turn";
import type { Messages } from "../i18n";

export function RawUserTurnHistory({ messages, onDeleted, todayOnly = false, excludedIds = [], focusId, recallOnly = false }: { messages: Messages; onDeleted?: (id: string) => void; todayOnly?: boolean; excludedIds?: string[]; focusId?: string; recallOnly?: boolean }) {
  const copy = messages.rawHistory;
  const [turns, setTurns] = useState<RawUserTurn[] | null>(null);
  const [error, setError] = useState(false);
  const [allRecords,setAllRecords]=useState(false);
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [deleteError, setDeleteError] = useState(false);
  const [deleted, setDeleted] = useState(false);
  const confirmationTitle = useId();
  const titleId = useId();
  const pending = useRef(false);
  const opener = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const receipt = useRef<HTMLParagraphElement>(null);
  const generation = useRef(0), mounted = useRef(false);
  const cancelPending = useCallback(()=>{generation.current++;},[]);

  const refresh = useCallback((event?: Event) => {
    const ticket = ++generation.current;
    const deletedRawId = event instanceof CustomEvent ? event.detail?.deletedRawId : undefined;
    if (typeof deletedRawId === "string") {
      setTurns(current => current?.filter(turn => turn.id !== deletedRawId) ?? null);
      setConfirmId(current => current === deletedRawId ? null : current);
    }
    setError(false);
    if (recallOnly) setTurns(null);
    const load = recallOnly && focusId
      ? invoke<RawUserTurn | null>("load_recalled_raw_record", { id: focusId }).then(turn => turn ? [turn] : [])
      : loadRawUserTurns();
    load
      .then(value=>{if(mounted.current&&ticket===generation.current)setTurns(value);})
      .catch(() => {if(mounted.current&&ticket===generation.current)setError(true);});
  },[focusId, recallOnly]);

  useEffect(() => {
    mounted.current=true;
    void Promise.resolve().then(()=>{if(mounted.current)refresh();});
    window.addEventListener('nous-data-changed',refresh);
    return()=>{mounted.current=false;cancelPending();window.removeEventListener('nous-data-changed',refresh);};
  }, [refresh,cancelPending]);

  useLayoutEffect(() => {
    if (confirmId && !deleting) cancelButton.current?.focus();
    if (!confirmId) {
      if (deleted) receipt.current?.focus();
      else opener.current?.focus();
      opener.current = null;
    }
  }, [confirmId, deleted, deleting]);

  const remove = async (id: string) => {
    if (pending.current || id !== confirmId) return;
    pending.current = true;
    setDeleting(true);
    setDeleteError(false);
    try {
      await deleteRawUserTurn(id);
    } catch {
      if (mounted.current) setDeleteError(true);
      return;
    } finally {
      pending.current = false;
      if (mounted.current) setDeleting(false);
    }
    if (mounted.current) {
      generation.current++;
      setTurns((current) => current?.filter((turn) => turn.id !== id) ?? null);
      setConfirmId(null);
      setDeleted(true);
    }
    // The commit still invalidates other views when navigation closed this panel.
    onDeleted?.(id);
  };

  const excluded = new Set(excludedIds);
  const visibleTurns = turns?.filter(turn => (turn.id===focusId || !excluded.has(turn.id)) && (!focusId || allRecords || turn.id===focusId) && (!todayOnly || new Date(turn.submittedAtMs).toDateString() === new Date().toDateString()));

  return (
    <section aria-labelledby={titleId}>
      <h2 id={titleId}>{copy.title}</h2>
      {focusId&&!allRecords&&!recallOnly&&<button type="button" onClick={()=>setAllRecords(true)}>{messages.navigation.today==='今天'?'查看全部记录':'View all records'}</button>}
      {error && <p role="alert">{copy.error}</p>}
      <p ref={receipt} role="status" tabIndex={-1} hidden={!deleted}>{deleted && copy.deleted}</p>
      {visibleTurns === undefined ? (!error && <p>{copy.loading}</p>) : visibleTurns.length === 0 ? (
        <p>{focusId && !allRecords ? copy.originalUnavailable : todayOnly ? messages.visual.todayEmpty : copy.empty}</p>
      ) : (
        <ul className="raw-timeline">
          {[...visibleTurns].reverse().map((turn) => (
            <li key={turn.id} className="raw-timeline__entry">
              <pre>{turn.text}</pre>
              <small>{copy.submittedAt}: {new Date(turn.submittedAtMs).toLocaleString()}</small>
              <button type="button" hidden={confirmId === turn.id} disabled={deleting}
                onClick={event => {
                  if (pending.current) return;
                  opener.current = event.currentTarget;
                  setDeleted(false);
                  setDeleteError(false);
                  setConfirmId(turn.id);
                }}>{copy.delete}</button>
              {confirmId === turn.id && (
                <div role="group" aria-labelledby={confirmationTitle}>
                  <p id={confirmationTitle}><strong>{copy.deleteTitle}</strong></p>
                  <p>{copy.deleteWarning}</p>
                  <p>{messages.deletion.copies}</p>
                  {deleteError && <p role="alert" className="capture-error">{copy.deleteFailed}</p>}
                  <div className="capture-actions">
                    <button ref={cancelButton} type="button" disabled={deleting} onClick={() => setConfirmId(null)}>{copy.cancel}</button>
                    <button type="button" disabled={deleting} onClick={() => void remove(turn.id)}>{deleting ? copy.deleting : copy.confirmDelete}</button>
                  </div>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
      {error && <button type="button" onClick={() => refresh()}>{copy.retry}</button>}
    </section>
  );
}
