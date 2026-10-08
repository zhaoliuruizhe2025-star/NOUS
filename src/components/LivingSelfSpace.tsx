import { useEffect, useMemo, useState } from 'react';
import type { Locale } from '../i18n';
import { nativeSelfModelStore, type SelfModelWorkspace } from '../app/self_model';
import { nativeCandidateStore, type CandidateWorkspace } from '../app/durable_candidate';
import type { StoryWorkspace } from '../app/story_calibration';
import { livingGraph, loadLivingMaterials, type LivingMaterial, type LivingTarget } from '../app/living_self';
import { LivingSelfCanvas } from './LivingSelfCanvas';
import './living_self.css';

export function LivingSelfSpace({ locale, portrait, onOpen, initialOnly = false }: {
  locale: Locale; portrait: StoryWorkspace | null; onOpen: (target: LivingTarget) => void; initialOnly?: boolean;
}) {
  const [model, setModel] = useState<SelfModelWorkspace>();
  const [candidates, setCandidates] = useState<CandidateWorkspace>();
  const [materials, setMaterials] = useState<LivingMaterial[]>([]);
  const [error, setError] = useState(false), [loading, setLoading] = useState(!initialOnly);
  const [selected, setSelected] = useState<string>(), [view, setView] = useState<'space' | 'text'>('space');
  const [page, setPage] = useState(0), [retry, setRetry] = useState(0);
  useEffect(() => {
    let active = true, serial = 0;
    const load = () => {
      const request = ++serial;
      // Candidate loading reconciles source invalidation before reading the model.
      void Promise.resolve().then(async()=>{const c=initialOnly?undefined:await nativeCandidateStore.load();const [m,s]=await Promise.all([initialOnly?undefined:nativeSelfModelStore.load(),loadLivingMaterials()]);return [c,m,s] as const;}).then(([c, m, s]) => {
        if (active && request === serial) { setCandidates(c); setModel(m); setMaterials(s); setError(false); setLoading(false); }
      }).catch(() => { if (active && request === serial) { setError(true); setLoading(false); setCandidates(undefined); setModel(undefined); setMaterials([]); } });
    };
    load();
    window.addEventListener('nous-semantics-changed', load); window.addEventListener('nous-data-changed', load); window.addEventListener('nous-candidate-changed', load); window.addEventListener('focus', load);
    return () => { active = false; window.removeEventListener('nous-semantics-changed', load); window.removeEventListener('nous-data-changed', load); window.removeEventListener('nous-candidate-changed', load); window.removeEventListener('focus', load); };
  }, [initialOnly, retry]);
  const graph = useMemo(() => livingGraph(portrait, model, candidates, locale, initialOnly?materials.filter(m=>portrait?.sourceIds.includes(m.source.id)):materials), [portrait, model, candidates, locale, materials,initialOnly]);
  const safePage = Math.min(page, Math.max(0, Math.ceil(graph.nodes.length / 8) - 1));
  const nodes = useMemo(() => graph.nodes.slice(safePage * 8, safePage * 8 + 8), [graph, safePage]);
  const relations = useMemo(() => graph.relations.filter(r => nodes.some(n => n.id === r.from) && nodes.some(n => n.id === r.to)), [graph, nodes]);
  const focus = graph.nodes.find(n => n.id === selected && (view === 'text' || nodes.includes(n))) ?? nodes[0];
  const zh = locale === 'zh-CN';
  const hasModel = graph.nodes.some(n => n.kind === 'model'), hasReview = graph.nodes.some(n => ['review', 'candidate', 'accepted'].includes(n.kind));
  const state = hasModel ? (zh ? '这里已有你授权的长期理解；每一条仍可修订。' : 'Your authorized long-term understandings are here, and remain revisable.') : hasReview ? (zh ? '有理解等待你审核。认可它的表达，与授权加入长期理解，是两个选择。' : 'There are understandings for your review. Accepting the wording and authorizing long-term use are separate choices.') : graph.nodes.some(n=>n.kind==='portrait') ? (zh ? '起点已经出现。它们来自你的首次回答，尚未成为长期理解。' : 'A starting point is taking shape from your answers. These observations are not yet long-term understandings.') : graph.nodes.length ? (zh ? '这里保留了你表达过的想法、观点或信念，尚未成为经授权的长期理解。' : 'Your expressed thoughts, opinions or beliefs are here; they are not yet authorized long-term understanding.') : portrait?.answers.length ? (zh ? '首次回答已保留，尚未整理出可以展示的观察。你可以查看原话或继续记录。' : 'Your starting answers are saved. No observations are ready to show yet. You can review your words or keep recording.') : (zh ? '尚未形成有依据的初始观察。你可以从一段经历开始；不知道或暂时不说，也可以继续。' : 'No grounded initial observations yet. You can begin with an experience; not knowing or waiting is welcome.');
  return <section className="living-self" aria-labelledby="living-self-title">
    <div className="living-self__heading"><div><h2 id="living-self-title">{initialOnly ? (zh ? '最初的我的空间' : 'Your first space') : (zh ? '逐渐认识自己' : 'A self, still unfolding')}</h2><p>{loading ? (zh ? '正在找回已有的内容…' : 'Bringing back what you have saved…') : error ? (zh ? '有些内容暂时无法读取。仍能看到的部分保留在下方。' : 'Some content is temporarily unavailable. What is available remains below.') : state}</p></div><div className="living-self__switch"><button aria-pressed={view === 'space'} onClick={() => setView('space')}>{zh ? '空间' : 'Space'}</button><button aria-pressed={view === 'text'} onClick={() => setView('text')}>{zh ? '文字' : 'Text'}</button></div></div>
    {error && <p role="alert"><button onClick={() => setRetry(n => n + 1)}>{zh ? '重新读取' : 'Reload'}</button></p>}
    <div className={'living-self__body ' + (focus ? 'has-focus' : '')}>
      <div>{view === 'space' ? <LivingSelfCanvas emptyLabel={portrait?.answers.length ? (zh ? '你留下的话在这里，等待逐渐展开。' : 'Your words are here, ready to unfold over time.') : undefined} nodes={nodes} relations={relations} selected={focus?.id} onSelect={setSelected} locale={locale}/> : <div className="living-self__list">{graph.nodes.length ? graph.nodes.map(node => <button key={node.id} aria-pressed={focus?.id === node.id} onClick={() => setSelected(node.id)}><span>{node.status}</span><strong>{node.statement}</strong></button>) : <p>{state}</p>}</div>}
      {view === 'space' && graph.nodes.length > 8 && <div className="living-pages"><button disabled={safePage === 0} onClick={() => setPage(safePage - 1)}>{zh ? '上一组' : 'Previous'}</button><span>{safePage * 8 + 1}–{Math.min(safePage * 8 + 8, graph.nodes.length)} / {graph.nodes.length}</span><button disabled={(safePage + 1) * 8 >= graph.nodes.length} onClick={() => setPage(safePage + 1)}>{zh ? '下一组' : 'Next'}</button></div>}
      </div>
      {focus && <aside className="living-self__focus" aria-live="polite"><p className="living-status">{focus.status}</p><h3>{focus.title}</h3><p className="living-statement">{focus.statement}</p>
        {(focus.scope || focus.kind==='portrait' || focus.unknowns.length > 0) && <details><summary>{zh?'为什么这样理解':'Why this understanding'}</summary>{focus.kind==='portrait'?<p>{zh?'这来自你首次回答中说过的话。你随时可以修改。':'This comes from your starting answer. You can revise it anytime.'}</p>:focus.scope&&<p>{focus.scope}</p>}{focus.unknowns.map((u,i)=><p key={i}>{u}</p>)}</details>}
        {!!focus.sources.length&&<details><summary>{zh?'查看原话':'View original words'}</summary>{focus.sources.filter((source,index,all)=>all.findIndex(s=>s.id===source.id&&s.text===source.text)===index).map(source=><div key={source.id+source.role} className="living-source"><p>{source.role==='statement'?(zh?'来自你的首次回答':'From your starting answer'):source.role==='contrary'?(zh?'另一次不同的情况':'A different experience'):(zh?'参考的经历':'Referenced experience')}{!source.current&&(zh?' · 需要重新确认':' · needs review')}</p><blockquote>{source.text}</blockquote></div>)}</details>}
        {focus.sources.some(s=>s.role==='contrary')&&<details><summary>{zh?'有没有不同的情况':'Are there different situations?'}</summary>{focus.sources.filter(s=>s.role==='contrary').map(s=><p key={s.id}>{s.text}</p>)}</details>}
        {!!graph.relations.filter(r=>r.from===focus.id||r.to===focus.id).length&&<details><summary>{zh?'与其他理解的联系':'Connections to other understandings'}</summary>{graph.relations.filter(r=>r.from===focus.id||r.to===focus.id).map(r=><p key={r.id}>{r.kind} · {graph.nodes.find(n=>n.id===(r.from===focus.id?r.to:r.from))?.title}<small>{r.sourceType==='excerpt'?r.source:''}</small></p>)}</details>}
        {!initialOnly&&<button className="text-button" onClick={()=>onOpen(focus.target)}>{focus.target==='onboarding'?(zh?'修改这段回答':'Revise this answer'):focus.target==='saved'?(zh?'查看或纠正原始记录':'Review or correct this record'):(zh?'确认或纠正这条理解':'Confirm or correct this understanding')}</button>}
      </aside>}
    </div>
    <p className="living-note">{zh ? '靠近不代表相似；只有你曾说出或确认过的联系，才会出现连线。' : 'Closeness does not imply similarity. A line appears only for a connection you reported or authorized.'}</p>
    {!initialOnly && <div className="living-explainer"><button className="text-button" onClick={() => onOpen('onboarding')}>{zh ? '关于我的起点' : 'My starting point'}</button><details><summary>{zh ? '理解怎样逐渐形成？' : 'How does understanding develop?'}</summary><dl>
      <div><dt>{zh ? '想法' : 'Thought'}</dt><dd>{zh ? '某个时刻，你怎样理解一件事。' : 'How you understood something at a particular moment.'}</dd></div>
      <div><dt>{zh ? '观点' : 'Opinion'}</dt><dd>{zh ? '对某件事的评价或判断。' : 'Your evaluation or judgment about something.'}</dd></div>
      <div><dt>{zh ? '明确表达的信念' : 'Expressed belief'}</dt><dd>{zh ? '你说自己认同的原则；长期稳定程度仍需了解。' : 'A principle you say you endorse; its stability remains to be understood.'}</dd></div>
      <div><dt>{zh ? '初始观察' : 'Initial observation'}</dt><dd>{zh ? '从首次回答整理的有限线索，有原话可查。' : 'A limited starting observation, traceable to your own words.'}</dd></div>
      <div><dt>{zh ? '待你确认的理解' : 'Understanding for review'}</dt><dd>{zh ? 'NOUS根据经历提出的暂定理解。你可以接受、纠正或拒绝。' : 'A tentative understanding NOUS proposes from experiences. Accept, correct or reject it.'}</dd></div>
      <div><dt>{zh ? '长期理解' : 'Long-term understanding'}</dt><dd>{zh ? '有明确范围和依据，并经你单独授权保留；以后仍可修订。' : 'Scoped and sourced, separately authorized by you, and still revisable.'}</dd></div>
    </dl><p>{zh ? '新经历可能支持、限制或推翻先前理解。不是每次记录都会产生新节点，也不会自动写入长期理解。' : 'New experiences may support, limit or challenge an earlier understanding. Every entry need not produce a node or update long-term understanding.'}</p></details></div>}
  </section>;
}
