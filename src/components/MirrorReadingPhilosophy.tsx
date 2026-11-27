import { invoke } from '@tauri-apps/api/core';
import { useEffect, useRef, useState } from 'react';
import type { ReflectionSource } from '../app/grounded_reflection';
import type { MirrorEvidence } from '../app/mind_mirror_synthesis';
import type { Locale } from '../i18n';
import { ContextualPhilosophy } from './ContextualPhilosophy';

export type MirrorReadingReference =
  | { kind: 'candidate'; candidateId: string; version: number }
  | { kind: 'authorized'; versionId: string };

export type MirrorPhilosophySource = ReflectionSource & { mirrorBinding: string };

export function MirrorReadingPhilosophy({ reading, evidence, locale }: {
  reading: MirrorReadingReference; evidence: MirrorEvidence[]; locale: Locale;
}) {
  const zh = locale === 'zh-CN';
  const references = [...new Map(evidence.filter(entry => entry.role === 'SUPPORTING')
    .map(entry => [entry.sourceId, entry])).values()];
  const [open, setOpen] = useState(false);
  const disclosure = useRef<HTMLDetailsElement>(null);
  const summary = useRef<HTMLElement>(null);
  if (!references.length) return null;

  return <details ref={disclosure} onToggle={event => setOpen(event.currentTarget.open)}>
    <summary ref={summary}>{zh ? '从哲学角度探讨这项理解' : 'Explore this reading through Philosophy'}</summary>
    {open && <ReadingSource reading={reading} references={references} locale={locale} onBack={() => {
      if (disclosure.current) disclosure.current.open = false;
      setOpen(false);
      summary.current?.focus();
    }} />}
  </details>;
}

function ReadingSource({ reading, references, locale, onBack }: {
  reading: MirrorReadingReference; references: MirrorEvidence[]; locale: Locale; onBack: () => void;
}) {
  const zh = locale === 'zh-CN';
  const reference = JSON.stringify(reading);
  const [sourceId, setSourceId] = useState(references[0].sourceId);
  const [loaded, setLoaded] = useState<{ sourceId: string; source: MirrorPhilosophySource | null }>();
  const selection = loaded?.sourceId === sourceId ? loaded.source : undefined;
  useEffect(() => {
    let active = true;
    void invoke<MirrorPhilosophySource | null>('load_philosophy_source', {
      sourceId, itemId: null, mirror: JSON.parse(reference) as MirrorReadingReference,
    }).then(next => {
      if (active) setLoaded({ sourceId, source: next?.sourceId === sourceId && next.mirrorBinding ? next : null });
    }).catch(() => { if (active) setLoaded({ sourceId, source: null }); });
    return () => { active = false; };
  }, [sourceId, reference]);

  return <section className="mirror-philosophy" aria-label={zh ? '这项理解的哲学探索' : 'Philosophy for this reading'}>
    {references.length > 1 && <label>{zh ? '从一条原始记录出发' : 'Start from an original record'}
      <select value={sourceId} onChange={event => { setLoaded(undefined); setSourceId(event.target.value); }}>
        {references.map(record => <option key={record.sourceId} value={record.sourceId}>
          {record.date ? record.date + ' · ' : ''}{record.text.slice(0, 90)}
        </option>)}
      </select>
    </label>}
    {selection === undefined && <p role="status">{zh ? '正在核对原话与这项理解…' : 'Checking the original words and this reading…'}</p>}
    {selection === null && <p role="status">{zh
      ? '这条原话目前不适用于探索这项理解。可以选另一条记录，或返回理解。'
      : 'These original words are unavailable for this reading. You can choose another record or return to the reading.'}</p>}
    {selection && <>
      <div className="reflection__words">
        <small>{zh ? '本次探索采用的原话' : 'Original words used in this exploration'}</small>
        <blockquote>{selection.excerpt}</blockquote>
      </div>
      <ContextualPhilosophy key={selection.mirrorBinding} source={selection} locale={locale} reading={reading} />
    </>}
    <button type="button" onClick={onBack}>{zh ? '返回这项理解' : 'Back to this reading'}</button>
  </section>;
}

