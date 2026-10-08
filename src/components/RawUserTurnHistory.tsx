import { useCallback, useEffect, useRef, useState } from "react";

import { deleteRawUserTurn, loadRawUserTurns, type RawUserTurn } from "../app/raw_user_turn";
import type { Messages } from "../i18n";

export function RawUserTurnHistory({ messages, onDeleted, todayOnly = false, excludedIds = [] }: { messages: Messages; onDeleted?: (id: string) => void; todayOnly?: boolean; excludedIds?: string[] }) {
  const copy = messages.rawHistory;
  const [turns, setTurns] = useState<RawUserTurn[] | null>(null);
  const [error, setError] = useState(false);
  const [deletingId, setDeletingId] = useState<string | null>(null);
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const generation = useRef(0), mounted = useRef(false);
  const cancelPending = useCallback(()=>{generation.current++;},[]);

  const refresh = useCallback(() => {
    const ticket = ++generation.current;
    setError(false);
    loadRawUserTurns()
      .then(value=>{if(mounted.current&&ticket===generation.current)setTurns(value);})
      .catch(() => {if(mounted.current&&ticket===generation.current)setError(true);});
  },[]);

  useEffect(() => {
    mounted.current=true;
    void Promise.resolve().then(()=>{if(mounted.current)refresh();});
    window.addEventListener('nous-data-changed',refresh);
    return()=>{mounted.current=false;cancelPending();window.removeEventListener('nous-data-changed',refresh);};
  }, [refresh,cancelPending]);

  const remove = async (id: string) => {
    setDeletingId(id);
    setError(false);
    try {
      await deleteRawUserTurn(id);
      generation.current++;
      if(!mounted.current)return;
      setTurns((current) => current?.filter((turn) => turn.id !== id) ?? null);
      onDeleted?.(id);
      setConfirmId(null);
    } catch {
      setError(true);
    } finally {
      setDeletingId(null);
    }
  };

  const excluded = new Set(excludedIds);
  const visibleTurns = turns?.filter(turn => !excluded.has(turn.id) && (!todayOnly || new Date(turn.submittedAtMs).toDateString() === new Date().toDateString()));

  return (
    <section aria-labelledby="raw-history-title">
      <h2 id="raw-history-title">{copy.title}</h2>
      <p>{copy.scope}</p>
      {error && <p role="alert">{copy.error}</p>}
      {visibleTurns === undefined ? <p>{copy.loading}</p> : visibleTurns.length === 0 ? <p>{todayOnly ? messages.visual.todayEmpty : copy.empty}</p> : (
        <ul className="raw-timeline">
          {[...visibleTurns].reverse().map((turn) => (
            <li key={turn.id} className="raw-timeline__entry">
              <pre>{turn.text}</pre>
              <small>{copy.submittedAt}: {new Date(turn.submittedAtMs).toLocaleString()}</small>
              {confirmId === turn.id ? (
                <div>
                  <p>{copy.deleteWarning}</p>
                  <button type="button" disabled={deletingId !== null} onClick={() => remove(turn.id)}>{copy.confirmDelete}</button>
                  <button type="button" disabled={deletingId !== null} onClick={() => setConfirmId(null)}>{copy.cancel}</button>
                </div>
              ) : (
                <button type="button" onClick={() => setConfirmId(turn.id)}>{copy.delete}</button>
              )}
            </li>
          ))}
        </ul>
      )}
      {error && <button type="button" onClick={refresh}>{copy.retry}</button>}
    </section>
  );
}
