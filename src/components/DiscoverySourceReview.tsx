import { invoke } from '@tauri-apps/api/core';
import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { Locale } from '../i18n';
import { canPublishPhilosophy, interactionBoundary } from '../app/interaction_boundary';
import type { RawUserTurn } from '../app/raw_user_turn';
import { useSpaceDraft } from './SpaceInteraction';
import { experienceReviewCopy } from './experience_review_copy';

type ExperienceRecord = {
  raw: RawUserTurn;
  episodeId: string | null;
  canChange: boolean;
  binding: unknown;
};
type ExperienceExample = { raw: RawUserTurn; episodeId: string; binding: unknown };
type ExperiencePage = { records: ExperienceRecord[]; confirmedExamples: ExperienceExample[]; hasMore: boolean };
type Choice = { kind: 'separate' | 'withdraw' } |
  { kind: 'same'; otherSourceId: string; otherEpisodeId: string; otherBinding: unknown };

export function DiscoverySourceReview({locale, onOpenMirror}: {locale: Locale; onOpenMirror: () => void}) {
  const copy = experienceReviewCopy[locale];
  const boundary = useSyncExternalStore(interactionBoundary.subscribe, interactionBoundary.get, interactionBoundary.get);
  const allowed = canPublishPhilosophy(boundary);
  const [page, setPage] = useState(0);
  const [data, setData] = useState<{page: ExperiencePage; canSearch: boolean}>();
  const [skipped, setSkipped] = useState<string[]>([]);
  const [editing, setEditing] = useState<string>();
  const [sameAs, setSameAs] = useState('');
  const [saving, setSaving] = useState(false);
  const [feedback, setFeedback] = useState<'saved' | 'withdrawn'>();
  const [error, setError] = useState(false);
  const generation = useRef({value: 0});
  const heading = useRef<HTMLHeadingElement>(null);
  const focusNext = useRef(false);

  const load = useCallback(async () => {
    const request = ++generation.current.value;
    setData(undefined);
    setSameAs('');
    setError(false);
    try {
      const [records, readiness] = await Promise.all([
        invoke<ExperiencePage>('load_discovery_source_review', {page}),
        invoke<{canSearch: boolean}>('load_discovery_readiness'),
      ]);
      if (request === generation.current.value) setData({page: records, canSearch: readiness.canSearch});
    } catch {
      if (request === generation.current.value) setError(true);
    }
  }, [page]);

  useEffect(() => {
    if (!allowed) return;
    let active = true;
    const pending = generation.current;
    const refresh = () => void load();
    void Promise.resolve().then(() => { if (active) refresh(); });
    const events = ['nous-data-changed', 'nous-semantics-changed', 'nous-candidate-changed'];
    events.forEach(event => window.addEventListener(event, refresh));
    return () => {
      active = false;
      pending.value++;
      events.forEach(event => window.removeEventListener(event, refresh));
    };
  }, [allowed, load]);

  useLayoutEffect(() => {
    if (data && focusNext.current && heading.current) {
      focusNext.current = false;
      heading.current.focus();
    }
  }, [data, skipped, editing]);
  const confirmed = data?.page.records.filter(record => record.episodeId !== null) ?? [];
  const awaiting = data?.page.records.find(record => record.episodeId === null && !skipped.includes(record.raw.id));
  const editedRecord = confirmed.find(record => record.raw.id === editing && record.canChange);
  const record = editedRecord ?? awaiting;
  const targets = (data?.page.confirmedExamples ?? []).filter(other => other.raw.id !== record?.raw.id);
  const selected = targets.find(other => other.raw.id === sameAs);
  useSpaceDraft(!!selected, () => setSameAs(''));

  async function save(record: ExperienceRecord, choice: Choice) {
    if (saving || !canPublishPhilosophy(interactionBoundary.get())) return;
    const request = generation.current.value;
    setSaving(true);
    setError(false);
    try {
      await invoke('review_discovery_experience', {request: {
        sourceId: record.raw.id, binding: record.binding, episodeId: record.episodeId, choice,
      }});
      if (request === generation.current.value) {
        focusNext.current = true;
        setSameAs('');
        setEditing(undefined);
        setFeedback(choice.kind === 'withdraw' ? 'withdrawn' : 'saved');
      }
      window.dispatchEvent(new Event('nous-semantics-changed'));
    } catch {
      if (request === generation.current.value) setError(true);
    } finally {
      setSaving(false);
    }
  }

  if (!allowed) return <p role="status">{copy.paused}</p>;
  return <section className="formation-review" aria-busy={saving || (!data && !error)}>
    <p>{copy.intro}</p>
    {error && <p role="alert">{copy.error} <button type="button" onClick={() => void load()}>{copy.reload}</button></p>}
    {!data && !error && <p role="status">{copy.loading}</p>}
    {feedback && <p role="status">{copy[feedback]}</p>}
    {data && <>
      <h3 tabIndex={-1} ref={heading}>{data.canSearch ? copy.ready : copy.needMore}</h3>
      <button type="button" onClick={onOpenMirror} disabled={saving}>{data.canSearch ? copy.continue : copy.openMirror}</button>
      {record && <article>
        <h4>{editedRecord ? copy.editing : copy.awaiting}</h4>
        <blockquote>{record.raw.text}</blockquote>
        <p>{copy.whenSeparate}</p>
        <button type="button" disabled={saving} onClick={() => void save(record, {kind:'separate'})}>{editedRecord ? copy.moveToSeparate : copy.separate}</button>
        {targets.length > 0 && <div>
          <label>{copy.sameAs} <select value={selected?.raw.id ?? ''} disabled={saving} onChange={event => setSameAs(event.target.value)}>
            <option value="">{copy.choose}</option>
            {targets.map(other => <option key={other.raw.id} value={other.raw.id}>{other.raw.text.slice(0, 100)}</option>)}
          </select></label>
          {selected && <blockquote>{selected.raw.text}</blockquote>}
          <button type="button" disabled={saving || !selected?.episodeId || selected.episodeId === record.episodeId}
            onClick={() => {
              if (selected?.episodeId) void save(record, {
                kind:'same', otherSourceId:selected.raw.id, otherEpisodeId:selected.episodeId, otherBinding:selected.binding,
              });
            }}>{copy.same}</button>
        </div>}
        {editedRecord ? <>
          <button type="button" disabled={saving} onClick={() => void save(record, {kind:'withdraw'})}>{copy.withdraw}</button>
          <button type="button" disabled={saving} onClick={() => {
            focusNext.current = true;
            setEditing(undefined);
            setSameAs('');
          }}>{copy.cancel}</button>
        </> : <button type="button" disabled={saving} onClick={() => {
          focusNext.current = true;
          setSameAs('');
          setSkipped(ids => [...ids, record.raw.id]);
        }}>{copy.skip}</button>}
      </article>}
      {!record && <p>{copy.noMore}</p>}
      {confirmed.length > 0 && <details>
        <summary>{copy.confirmed}</summary>
        {[...new Set(confirmed.map(record => record.episodeId))].map(episodeId => {
          const group = confirmed.filter(record => record.episodeId === episodeId);
          return <section key={episodeId}>
            <h4>{group.length === 1 ? copy.confirmedExperience : copy.sameGroup}</h4>
            {group.map(record => <div key={record.raw.id}>
              <blockquote>{record.raw.text}</blockquote>
              {record.canChange ? <button type="button" disabled={saving} onClick={() => {
                focusNext.current = true;
                setSameAs('');
                setEditing(record.raw.id);
              }}>{copy.edit}</button> : <p>{copy.locked}</p>}
            </div>)}
          </section>;
        })}
      </details>}
      <div>
        {page > 0 && <button type="button" disabled={saving || !!selected} onClick={() => { setEditing(undefined); setPage(page - 1); }}>{copy.newer}</button>}
        {data.page.hasMore && <button type="button" disabled={saving || !!selected} onClick={() => { setEditing(undefined); setPage(page + 1); }}>{copy.older}</button>}
      </div>
    </>}
  </section>;
}
