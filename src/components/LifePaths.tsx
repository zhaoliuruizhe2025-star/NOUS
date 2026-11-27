import { invoke } from '@tauri-apps/api/core';
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { canPublishPhilosophy, interactionBoundary } from '../app/interaction_boundary';
import { canCompare, checkPathCare, comparePaths, type PastDecision, type PathDraft, type PathOption, type PriorityIndex } from '../app/life_paths';
import { getMessages, type Locale } from '../i18n';
import './life_paths.css';

type Copy = ReturnType<typeof getMessages>['lifePaths'];
const indices = [0, 1] as const;
const emptyDraft = (): PathDraft => ({ context: '', options: [{ title: '' }, { title: '' }], priorities: ['', ''] });

export function LifePaths({ locale }: { locale: Locale }) {
  const boundary = useSyncExternalStore(interactionBoundary.subscribe, interactionBoundary.get, interactionBoundary.get);
  const copy = getMessages(locale).lifePaths;
  return canPublishPhilosophy(boundary)
    ? <Exploration key={boundary.revision} locale={locale} copy={copy} />
    : <p role="status">{copy.paused}</p>;
}

function Exploration({ locale, copy }: { locale: Locale; copy: Copy }) {
  const [draft, setDraft] = useState(emptyDraft);
  const [result, setResult] = useState<ReturnType<typeof comparePaths>>();
  const [status, setStatus] = useState('');
  const [pending, setPending] = useState(false);
  const request = useRef(0);
  const heading = useRef<HTMLHeadingElement>(null);
  const contextField = useRef<HTMLInputElement>(null);
  const stopButton = useRef<HTMLButtonElement>(null);
  const returnToForm = useRef(false);

  useEffect(() => () => { request.current++; }, []);
  useEffect(() => {
    if (pending) stopButton.current?.focus();
    else if (result) heading.current?.focus();
    else if (returnToForm.current) {
      returnToForm.current = false;
      contextField.current?.focus();
    }
  }, [pending, result]);

  const edit = (index: PriorityIndex, changed: Partial<PathOption>) => setDraft(current => {
    const options = [...current.options] as PathDraft['options'];
    options[index] = { ...options[index], ...changed };
    return { ...current, options };
  });
  const namePriority = (index: PriorityIndex, value: string) => setDraft(current => {
    const priorities = [...current.priorities] as PathDraft['priorities'];
    priorities[index] = value;
    // Renaming a priority requires a fresh, explicit choice about its fit.
    const options = current.options.map(option => ({
      ...option,
      benefit: option.benefit === index ? undefined : option.benefit,
      cost: option.cost === index ? undefined : option.cost,
    })) as PathDraft['options'];
    return { ...current, priorities, options };
  });

  async function compare() {
    const boundary = interactionBoundary.get();
    if (pending || !canPublishPhilosophy(boundary)) return;
    const id = ++request.current;
    const current = () => request.current === id && interactionBoundary.get() === boundary;
    returnToForm.current = true;
    setPending(true);
    setStatus('');
    try {
      const care = await checkPathCare(draft, locale);
      if (!current()) return;
      if (care.blocked) {
        setStatus(care.reply?.text ?? (care.silent ? '' : copy.paused));
      } else if (canCompare(draft)) {
        setResult(comparePaths(draft));
      } else {
        setStatus(copy.twoOptions);
      }
    } catch {
      if (current()) setStatus(copy.unavailable);
    } finally {
      if (request.current === id) setPending(false);
    }
  }

  function stop() {
    request.current++;
    setPending(false);
    setStatus(copy.stopped);
  }

  if (result) return <div className="life-paths">
    <h2 ref={heading} tabIndex={-1}>{copy.comparison}</h2>
    {result.context && <p><strong>{copy.stated}</strong> {result.context}</p>}
    <p>{copy.provisional}</p>
    <div className="life-paths__options">
      {result.options.map(option => <article key={option.title}>
        <h3>{option.title}</h3>
        {option.benefit && <p>{copy.benefit.replace('{priority}', () => option.benefit)}</p>}
        {option.cost && <p>{copy.cost.replace('{priority}', () => option.cost)}</p>}
        <p>{option.benefit || option.cost ? copy.checkFit : copy.unknown}</p>
      </article>)}
    </div>
    {result.priorityConflict && <p>{copy.conflict}</p>}
    <button type="button" onClick={() => { returnToForm.current = true; setResult(undefined); }}>{copy.reconsider}</button>
    <LifePathsHistory locale={locale} copy={copy} />
  </div>;

  const named = indices.filter(index => draft.priorities[index].trim());
  return <form className="life-paths" autoComplete="off" onSubmit={event => { event.preventDefault(); void compare(); }}>
    <p>{copy.intro}</p>
    <fieldset disabled={pending}>
      <label>{copy.context}<input ref={contextField} value={draft.context} maxLength={1200} onChange={event => setDraft(current => ({ ...current, context: event.target.value }))} /></label>
      <div className="life-paths__options">
        {indices.map(index => <label key={index}>{copy.option.replace('{number}', String(index + 1))}
          <input value={draft.options[index].title} maxLength={240}
            onChange={event => edit(index, {title: event.target.value, benefit: undefined, cost: undefined})} />
        </label>)}
      </div>
      <details>
        <summary>{copy.priorities}</summary>
        <div className="life-paths__options">
          {indices.map(index => <label key={index}>{copy.priority.replace('{number}', String(index + 1))}
            <input value={draft.priorities[index]} maxLength={120} onChange={event => namePriority(index, event.target.value)} />
          </label>)}
        </div>
        {named.length > 0 && <div className="life-paths__options">
          {indices.map(index => <fieldset key={index}>
            <legend>{draft.options[index].title.trim() || copy.option.replace('{number}', String(index + 1))}</legend>
            {(['benefit', 'cost'] as const).map(kind => <label key={kind}>{kind === 'benefit' ? copy.help : copy.strain}
              <select value={draft.options[index][kind] ?? ''} onChange={event => edit(index, {
                [kind]: event.target.value === '' ? undefined : Number(event.target.value) as PriorityIndex,
              })}>
                <option value="">{copy.unsure}</option>
                {named.map(priority => <option key={priority} value={priority}>{draft.priorities[priority].trim()}</option>)}
              </select>
            </label>)}
          </fieldset>)}
        </div>}
      </details>
      <button type="submit">{copy.compare}</button>
    </fieldset>
    {pending && <div><p role="status">{copy.checking}</p><button ref={stopButton} type="button" onClick={stop}>{copy.stop}</button></div>}
    {status && <p role="status">{status}</p>}
  </form>;
}

function LifePathsHistory({ locale, copy }: { locale: Locale; copy: Copy }) {
  const [records, setRecords] = useState<PastDecision[]>();
  const [selected, setSelected] = useState('');
  const [status, setStatus] = useState('');
  const [pending, setPending] = useState(false);
  const request = useRef(0);
  const decision = records?.find(record => record.id === selected);
  const date = (ms: number) => new Date(ms).toLocaleDateString(locale);

  useEffect(() => {
    const invalidate = () => { request.current++; };
    const clear = () => {
      invalidate();
      setRecords(undefined);
      setSelected('');
      setPending(false);
      setStatus('');
    };
    window.addEventListener('nous-data-changed', clear);
    window.addEventListener('focus', clear);
    return () => {
      invalidate();
      window.removeEventListener('nous-data-changed', clear);
      window.removeEventListener('focus', clear);
    };
  }, []);

  async function load() {
    const boundary = interactionBoundary.get();
    if (pending || !canPublishPhilosophy(boundary)) return;
    const id = ++request.current;
    const current = () => request.current === id && interactionBoundary.get() === boundary;
    setPending(true);
    setStatus('');
    try {
      const next = await invoke<PastDecision[]>('load_life_paths_history');
      if (current()) setRecords(next);
    } catch {
      if (current()) setStatus(copy.historyUnavailable);
    } finally {
      if (request.current === id) setPending(false);
    }
  }

  return <section className="life-paths__history" aria-label={copy.history}>
    {records === undefined && <button type="button" disabled={pending} onClick={() => void load()}>{copy.history}</button>}
    {status && <p role="status">{status}</p>}
    {records?.length === 0 && <p role="status">{copy.noHistory}</p>}
    {!!records?.length && <label>{copy.selectHistory}
      <select value={selected} onChange={event => setSelected(event.target.value)}>
        <option value="">{copy.noSelection}</option>
        {records.map(record => <option key={record.id} value={record.id}>{date(record.recordedAtMs)} · {record.description}</option>)}
      </select>
    </label>}
    {decision && <div>
      <h3>{copy.savedDecision}</h3>
      <blockquote>{decision.description}</blockquote>
      {decision.reportedDate && <p>{copy.decisionDate} <time dateTime={decision.reportedDate}>{decision.reportedDate}</time></p>}
      <small>{copy.recorded} {date(decision.recordedAtMs)}</small>
      <h4>{copy.outcomes}</h4>
      {decision.outcomes.length ? <ul>{decision.outcomes.map(outcome => <li key={outcome.id}>
        <blockquote>{outcome.description}</blockquote>
        {outcome.reportedDate && <p>{copy.outcomeDate} <time dateTime={outcome.reportedDate}>{outcome.reportedDate}</time></p>}
        <small>{copy.recorded} {date(outcome.recordedAtMs)}</small>
      </li>)}</ul> : <p>{copy.noOutcome}</p>}
      <p>{copy.pastOnly}</p>
    </div>}
  </section>;
}
