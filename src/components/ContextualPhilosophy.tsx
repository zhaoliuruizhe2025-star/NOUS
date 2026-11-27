import {useEffect, useRef, useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {Locale} from '../i18n';
import type {ReflectionSource} from '../app/grounded_reflection';
import type {MirrorPhilosophySource, MirrorReadingReference} from './MirrorReadingPhilosophy';
import {canPublishPhilosophy, interactionBoundary} from '../app/interaction_boundary';
import {nativeInteraction, type DiscoveryTicket} from '../app/native_interaction';

interface Perspective {
  title: string;
  argument: string;
  limit: string;
}
type Result = {status: 'READY'; perspectives: Perspective[]}
  | {status: 'NO_PERSPECTIVE' | 'NOT_VERIFIED' | 'SOURCE_UNAVAILABLE' | 'UNAVAILABLE' | 'CANCELLED'};

export function ContextualPhilosophy({source, locale, reading}: {
  source: ReflectionSource | MirrorPhilosophySource; locale: Locale; reading?: MirrorReadingReference;
}) {
  const q = (zh: string, en: string) => locale === 'zh-CN' ? zh : en;
  const [result, setResult] = useState<Result>();
  const [pending, setPending] = useState(false);
  const [dismissed, setDismissed] = useState<string[]>([]);
  const generation = useRef(0);
  const active = useRef<DiscoveryTicket>(undefined);

  useEffect(() => () => {
    generation.current++;
    if (active.current) nativeInteraction.cancelPhilosophy(active.current);
  }, []);

  function stop() {
    generation.current++;
    if (active.current) nativeInteraction.cancelPhilosophy(active.current);
    active.current = undefined;
    setPending(false);
    setResult(undefined);
  }

  async function explore() {
    const started = interactionBoundary.get();
    if (!canPublishPhilosophy(started) || (reading && !('mirrorBinding' in source))) return;
    const request = ++generation.current;
    setPending(true);
    setResult(undefined);
    setDismissed([]);
    let ticket: DiscoveryTicket | undefined;
    const current = () => request === generation.current && interactionBoundary.get() === started;
    try {
      ticket = await nativeInteraction.begin('philosophy');
      if (!current()) return;
      active.current = ticket;
      const next = await invoke<Result>('explore_philosophy', {request: {
        sourceId: source.sourceId, revision: source.revision, itemId: source.itemId, locale, ticket,
        ...(reading && 'mirrorBinding' in source ? {mirror:{reading, binding:source.mirrorBinding}} : {}),
      }});
      if (current() && await nativeInteraction.current(ticket) && current() && next.status !== 'CANCELLED') setResult(next);
    } catch {
      if (current()) setResult({status:'UNAVAILABLE'});
    } finally {
      if (ticket) nativeInteraction.cancelPhilosophy(ticket);
      if (request === generation.current) {
        active.current = undefined;
        setPending(false);
      }
    }
  }

  const message = result?.status === 'NO_PERSPECTIVE'
    ? q('这段话暂时没有能帮助你思考的哲学角度。', 'No philosophical angle seems useful for this passage right now.')
    : result?.status === 'SOURCE_UNAVAILABLE'
    ? q('这条来源已改变，或目前不适合探索。请返回记录核对。', 'This source changed or is unavailable for exploration. You can check the original record.')
    : result?.status === 'NOT_VERIFIED'
    ? q('这次没有得到能贴合原话的可靠观点。', 'No perspective passed the grounding check this time.')
    : result?.status === 'UNAVAILABLE'
    ? q('本地模型暂时无法运行。你可以稍后重试。', 'The local model is unavailable right now. You can try again later.') : undefined;

  const perspectives = result?.status === 'READY' ? result.perspectives.filter(p => !dismissed.includes(p.title)) : [];

  return <section className="reflection__explore" aria-label={q('哲学探索','Philosophy')}>
    <h2>{q('哲学探索','Philosophy')}</h2>
    <p>{reading
      ? q('从选定的原话出发，看看不同判断标准会怎样支持或质疑这项理解。探索结果只留在这里。',
          'Consider how different criteria could support or challenge this reading, starting from the selected words. The perspectives stay in this exploration.')
      : q('从上面的原话出发，看看 NOUS 提出了哪些不同角度。探索结果不会加入你的自我模型。',
          'NOUS offers a few ways to think about the words above. These perspectives stay outside your Self Model.')}</p>
    {pending ? <>
      <p role="status">{q('正在用本地模型探索这段话…','Exploring this passage with the local model…')}</p>
      <button type="button" onClick={stop}>{q('停止探索','Stop exploring')}</button>
    </> : <button type="button" onClick={() => void explore()}>{result ? q('再试一次','Try again') : q('探索不同角度','Explore perspectives')}</button>}
    {message && <p role="status">{message}</p>}
    {reading && result?.status === 'READY' && perspectives.length === 0 && <p role="status">{q('这些角度已搁置。','These perspectives have been set aside.')}</p>}
    {perspectives.map(p => <article key={p.title}>
      <h3>{p.title}</h3>
      <p>{p.argument}</p>
      <p>{p.limit}</p>
      {reading && <button type="button" onClick={() => setDismissed(current => [...current, p.title])}
        aria-label={q('搁置这个角度：','Set aside this perspective: ') + p.title}>{q('这个角度不适合','Set aside this perspective')}</button>}
    </article>)}
  </section>;
}
