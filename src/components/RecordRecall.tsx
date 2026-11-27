import { useEffect, useRef, useState, type FormEvent } from 'react';
import { searchSavedRecords, type RecallMode, type RecallResults, type RecallTarget } from '../app/record_recall';
import type { Locale, Messages } from '../i18n';

type Request = { phrase: string; mode: RecallMode };
type SearchState = { request: Request } & ({ status: 'loading' | 'error' } | { status: 'ready'; results: RecallResults });

export function RecordRecall({ locale, copy, onOpen }: {
  locale: Locale;
  copy: Messages['recordRecall'];
  onOpen: (target: RecallTarget, opener: HTMLButtonElement) => void;
}) {
  const [input, setInput] = useState('');
  const [request, setRequest] = useState<Request>();
  const [response, setState] = useState<SearchState>();
  const state = response?.request === request ? response : undefined;
  const related = request?.mode === 'related';
  const query = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!request) return;
    const submitted = request;
    const { phrase, mode } = submitted;
    let current = true;
    let generation = 0;
    async function load() {
      const ticket = ++generation;
      try {
        const results = await searchSavedRecords(phrase, mode);
        if (current && ticket === generation) setState({ request: submitted, status: 'ready', results });
      } catch {
        if (current && ticket === generation) setState({ request: submitted, status: 'error' });
      }
    }
    function refresh() {
      setState({ request: submitted, status: 'loading' });
      void load();
    }
    void load();
    window.addEventListener('nous-data-changed', refresh);
    window.addEventListener('nous-structured-record-changed', refresh);
    return () => {
      current = false;
      window.removeEventListener('nous-data-changed', refresh);
      window.removeEventListener('nous-structured-record-changed', refresh);
    };
  }, [request]);

  function runSearch(mode: RecallMode) {
    const phrase = input.trim();
    if (!phrase) return;
    const next = { phrase, mode };
    setState({ request: next, status: 'loading' });
    setRequest(next);
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    runSearch('exact');
  }

  function clear() {
    setRequest(undefined);
    setState(undefined);
    setInput('');
    query.current?.focus();
  }

  const date = new Intl.DateTimeFormat(locale, { dateStyle: 'medium' });
  return <section className="record-recall" aria-label={copy.label}>
    <form role="search" onSubmit={submit}>
      <label htmlFor="record-recall-phrase">{copy.label}</label>
      <div className="record-recall__actions">
        <input id="record-recall-phrase" ref={query} type="search" maxLength={200} value={input}
          onChange={event => setInput(event.target.value)} />
        <button type="submit" disabled={!input.trim()}>{copy.search}</button>
        <button type="button" disabled={!input.trim()} onClick={() => runSearch('related')}>{copy.relatedSearch}</button>
        {(input || request) && <button type="button" onClick={clear}>{copy.clear}</button>}
      </div>
    </form>
    {!request && <p>{copy.hint}</p>}
    {related && <p>{copy.relatedHint}</p>}
    {request && state?.status === 'loading' && <p role="status">{copy.loading}</p>}
    {request && state?.status === 'error' && <p role="alert">{related ? copy.relatedError : copy.error}</p>}
    {request && state?.status === 'ready' && <>
      {state.results.hits.length === 0 ? <p role="status">{related ? copy.relatedEmpty : copy.empty}</p> : <>
        <p role="status">{(related ? copy.relatedCount : copy.count).replace('{count}', String(state.results.hits.length))}</p>
        <ul className="record-recall__results">
          {state.results.hits.map(hit => <li key={`${hit.kind}:${hit.id}:${hit.revision}`}>
            <button type="button" className="record-recall__hit" onClick={event => onOpen({ kind: hit.kind, id: hit.id, revision: hit.revision }, event.currentTarget)}>
              <span>{hit.omittedBefore && '…'}{hit.excerpt}{hit.omittedAfter && '…'}</span>
              <small>
                {related && <>{copy.relatedResult} · </>}{copy.kinds[hit.kind]} · {copy.status[hit.status]} · {copy.recorded}{' '}
                <time dateTime={new Date(hit.recordedAtMs).toISOString()}>{date.format(hit.recordedAtMs)}</time>
                {hit.reportedDate && <> · {copy.reported} <time dateTime={hit.reportedDate}>{hit.reportedDate}</time></>}
              </small>
              <small>{copy.open}</small>
            </button>
          </li>)}
        </ul>
      </>}
      {state.results.hasMore && <p>{related ? copy.relatedLimit : copy.limit}</p>}
    </>}
  </section>;
}
