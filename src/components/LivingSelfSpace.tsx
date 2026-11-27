import { useEffect, useMemo, useState, useSyncExternalStore } from 'react';
import type { Locale } from '../i18n';
import { nativeSelfModelStore, type SelfModelWorkspace } from '../app/self_model';
import { nativeCandidateStore, type CandidateWorkspace } from '../app/durable_candidate';
import type { StoryWorkspace } from '../app/story_calibration';
import { livingGraph, loadLivingMaterials, type LivingMaterial, type LivingTarget } from '../app/living_self';
import { interactionBoundary, canPublishPhilosophy } from '../app/interaction_boundary';
import { LivingSelfCanvas } from './LivingSelfCanvas';
import './living_self.css';
import { ModelLandscape } from './ModelLandscape';
import { loadInterpretationReviews, applyInterpretationReviews, type InterpretationReview } from '../app/interpretation_review';
import { InterpretationEditor } from './InterpretationEditor';
import { interpretationCopy } from './interpretation_copy';

export function LivingSelfSpace({ locale, portrait, onOpen, initialOnly = false }: {
  locale: Locale; portrait: StoryWorkspace | null; onOpen: (target: LivingTarget) => void; initialOnly?: boolean;
}) {
  const boundary = useSyncExternalStore(interactionBoundary.subscribe, interactionBoundary.get, interactionBoundary.get);
  const allowOptional = canPublishPhilosophy(boundary);
  const [revalidating, setRevalidating] = useState(false);
  const [model, setModel] = useState<SelfModelWorkspace>();
  const [candidates, setCandidates] = useState<CandidateWorkspace>();
  const [reviews, setReviews] = useState<InterpretationReview[]>([]);
  const [showRejected, setShowRejected] = useState(false);
  const [materials, setMaterials] = useState<LivingMaterial[]>([]);
  const [error, setError] = useState(false), [loading, setLoading] = useState(!initialOnly);
  const [selected, setSelected] = useState<string>();
  const [retry, setRetry] = useState(0);
  useEffect(() => {
    let active = true, serial = 0;
    const load = (event?: Event) => {
      if (event && event.type !== 'focus') setRevalidating(true);
      const request = ++serial;
      // Candidate loading reconciles source invalidation before reading the model.
      void Promise.resolve().then(async()=>{const c=initialOnly?undefined:await nativeCandidateStore.load();const [m,s]=await Promise.all([initialOnly?undefined:nativeSelfModelStore.load(),loadLivingMaterials()]);const r=await loadInterpretationReviews();return [c,m,s,r] as const;}).then(([c, m, s, r]) => {
        if (active && request === serial) { setCandidates(c); setModel(m); setMaterials(s); setReviews(r); setRevalidating(false); setError(false); setLoading(false); }
      }).catch(() => { if (active && request === serial) { setError(true); setLoading(false); setCandidates(undefined); setModel(undefined); setMaterials([]); } });
    };
    load();
    const events = ['nous-semantics-changed', 'nous-data-changed', 'nous-candidate-changed', 'nous-model-changed', 'focus'];
    for (const event of events) window.addEventListener(event, load);
    let wasAllowed = canPublishPhilosophy(interactionBoundary.get());
    const unsubscribe = interactionBoundary.subscribe(() => {
      const allowed = canPublishPhilosophy(interactionBoundary.get());
      if (!wasAllowed && allowed && !initialOnly) load(new Event('reauthorized'));
      wasAllowed = allowed;
    });
    return () => {
      active = false;
      unsubscribe();
      for (const event of events) window.removeEventListener(event, load);
    };
  }, [initialOnly, retry]);
  useEffect(() => {
    const active = document.activeElement;
    if (!initialOnly && !revalidating && !loading && (active === document.body || active?.matches('.immersive-space-session'))) {
      const layer = [...document.querySelectorAll<HTMLElement>('[data-space-layer]')].filter(el => !el.closest('[inert],[hidden]')).slice(-1)[0];
      const stage = document.querySelector<HTMLElement>('.immersive-space-session:not([hidden]) .living-self__stage');
      (layer ?? stage)?.focus({preventScroll: true});
    }
  }, [initialOnly, revalidating, loading]);
  const graph = useMemo(() => applyInterpretationReviews(livingGraph(portrait, model, allowOptional ? candidates : undefined, locale, initialOnly?materials.filter(m=>portrait?.sourceIds.includes(m.source.id)):materials,(window as Window & {__NOUS_ISOLATED_QA__?:boolean}).__NOUS_ISOLATED_QA__===true),initialOnly?reviews.filter(r=>portrait?.answers.some(a=>a.sourceId===r.sourceId)):reviews,showRejected), [portrait, model, candidates, locale, materials,initialOnly,reviews,showRejected,allowOptional]);
  const {nodes,relations}=graph;
  const focus = nodes.find(n => n.id === selected) ?? nodes[0];
  const zh = locale === 'zh-CN';
  const c = interpretationCopy[locale];
  const hasModel = graph.nodes.some(n => n.kind === 'model'), hasReview = graph.nodes.some(n => ['review', 'candidate', 'accepted'].includes(n.kind));
  const state = !nodes.length && reviews.some(r=>r.action==='REJECT') ? (zh?'已拒绝的理解已从主空间隐藏，原始表达和纠正历史仍然保留。':'Rejected interpretations are hidden here. Your original words and review history remain available.') : hasModel ? (zh ? '这里已有你授权的长期理解；每一条仍可修订。' : 'Your authorized long-term understandings are here, and remain revisable.') : hasReview ? (zh ? '有理解等待你审核。认可它的表达，与授权加入长期理解，是两个选择。' : 'There are understandings for your review. Accepting the wording and authorizing long-term use are separate choices.') : graph.nodes.some(n=>n.kind==='portrait') ? (zh ? '起点已经出现。它们来自你的首次回答，尚未成为长期理解。' : 'A starting point is taking shape from your answers. These observations are not yet long-term understandings.') : graph.nodes.length ? (zh ? '这里保留了你表达过的想法、观点或信念，尚未成为经授权的长期理解。' : 'Your expressed thoughts, opinions or beliefs are here; they are not yet authorized long-term understanding.') : portrait?.answers.length ? (zh ? '首次回答已保留，尚未整理出可以展示的观察。你可以查看原话或继续记录。' : 'Your starting answers are saved. No observations are ready to show yet. You can review your words or keep recording.') : (zh ? '尚未形成有依据的初始观察。你可以从一段经历开始；不知道或暂时不说，也可以继续。' : 'No grounded initial observations yet. You can begin with an experience; not knowing or waiting is welcome.');
  if (!initialOnly && model) return <div hidden={revalidating}><ModelLandscape candidates={allowOptional ? candidates : undefined} onCandidatesChanged={setCandidates} doc={model} reviews={reviews} onReviews={setReviews} base={graph} locale={locale} onChanged={setModel} onOpen={onOpen}/></div>;
  if(!initialOnly)return <div className="space-loading" role="status">{error?(zh?'读取暂时失败。':'Reading unavailable.'):(zh?'正在找回空间…':'Restoring your space…')}{error&&<button onClick={()=>setRetry(x=>x+1)}>{zh?'重试':'Retry'}</button>}</div>;
  return <section className="living-self" aria-labelledby="living-self-title">
    <div className="living-self__heading"><div><h2 id="living-self-title">{initialOnly ? (zh ? '最初的我的空间' : 'Your first space') : (zh ? '逐渐认识自己' : 'A self, still unfolding')}</h2><p>{loading ? (zh ? '正在找回已有的内容…' : 'Bringing back what you have saved…') : error ? (zh ? '有些内容暂时无法读取。仍能看到的部分保留在下方。' : 'Some content is temporarily unavailable. What is available remains below.') : state}</p></div></div>
    {error && <p role="alert"><button onClick={() => setRetry(n => n + 1)}>{zh ? '重新读取' : 'Reload'}</button></p>}
    <div className={'living-self__body ' + (focus ? 'has-focus' : '')}>
      <div><LivingSelfCanvas emptyLabel={!nodes.length&&reviews.some(r=>r.action==='REJECT')?state:portrait?.answers.length ? (zh ? '你留下的话在这里，等待逐渐展开。' : 'Your words are here, ready to unfold over time.') : undefined} nodes={nodes} relations={relations} selected={focus?.id} onSelect={setSelected} locale={locale}/>
      </div>
      {focus && <aside className="living-self__focus" aria-live="polite"><p className="living-status">{focus.review ? ({CONFIRM:c.confirmed,CORRECT:c.corrected,REJECT:c.rejected,RECLASSIFY:c.reclassified})[focus.review.action] : focus.status}</p><h3>{focus.review?.action==='CORRECT'?c.correction:c.understanding}</h3><p className="living-statement">{focus.statement}</p>
        {(focus.scope || focus.kind==='portrait' || focus.unknowns.length > 0) && <details><summary>{zh?'为什么这样理解':'Why this understanding'}</summary>{focus.kind==='portrait'?<p>{zh?'这来自你首次回答中说过的话。你随时可以修改。':'This comes from your starting answer. You can revise it anytime.'}</p>:focus.scope&&<p>{focus.scope}</p>}{focus.unknowns.map((u,i)=><p key={i}>{u}</p>)}</details>}
        {!!focus.sources.length&&<details><summary>{c.original}</summary>{focus.sources.filter((source,index,all)=>all.findIndex(s=>s.id===source.id&&s.text===source.text)===index).map(source=><div key={source.id+source.role} className="living-source"><p>{source.role==='statement'?(zh?'来自你的首次回答':'From your starting answer'):source.role==='contrary'?(zh?'另一次不同的情况':'A different experience'):(zh?'参考的经历':'Referenced experience')}{!source.current&&(zh?' · 需要重新确认':' · needs review')}</p><blockquote>{source.text}</blockquote></div>)}</details>}
        {focus.sources.some(s=>s.role==='contrary')&&<details><summary>{zh?'有没有不同的情况':'Are there different situations?'}</summary>{focus.sources.filter(s=>s.role==='contrary').map(s=><p key={s.id}>{s.text}</p>)}</details>}
        {!!graph.relations.filter(r=>r.from===focus.id||r.to===focus.id).length&&<details><summary>{zh?'与其他理解的联系':'Connections to other understandings'}</summary>{graph.relations.filter(r=>r.from===focus.id||r.to===focus.id).map(r=><p key={r.id}>{r.kind} · {graph.nodes.find(n=>n.id===(r.from===focus.id?r.to:r.from))?.title}<small>{r.sourceType==='excerpt'?(zh?'原文关系的解读 · 待核对：':'Reading of a reported connection · unconfirmed: ')+r.source:(zh?'你授权保留的关系':'Relationship authorized by you')}</small></p>)}</details>}
        {(focus.id.startsWith('portrait:')||focus.id.startsWith('material:'))&&<InterpretationEditor key={focus.id} node={focus} history={reviews} locale={locale} onSaved={setReviews}/>}
        {!initialOnly&&<button className="text-button" onClick={()=>onOpen(focus.target)}>{focus.target==='onboarding'?(zh?'修改这段回答':'Revise this answer'):focus.target==='saved'?(zh?'查看或纠正原始记录':'Review or correct this record'):(zh?'确认或纠正这条理解':'Confirm or correct this understanding')}</button>}
      </aside>}
    </div>
    <button className="text-button" onClick={()=>setShowRejected(v=>!v)}>{showRejected?c.hideRejected:c.showRejected}</button>
    <p className="living-note">{zh ? '靠近不代表相似。虚线：原文关系的解读，尚未确认；实线：你授权保留的关系。选中节点可查看依据和状态。' : 'Closeness does not imply similarity. Dashed: an unconfirmed reading of a reported connection. Solid: a relationship authorized by you. Select a node to inspect its basis and status.'}</p>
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

import './immersive_space.css';
