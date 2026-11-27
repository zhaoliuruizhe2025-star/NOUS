import {TrustworthyReflection} from './TrustworthyReflection';
import {useEffect,useState,useSyncExternalStore} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {Locale} from '../i18n';
import {correctHistoricalSource} from '../app/historical_retrieval';
import {useSpaceDraft} from './SpaceInteraction';
import {ContextualPhilosophy} from './ContextualPhilosophy';
import {anchoredSources,checkReflection,comparisonsFor,reflectionCopy,sourceKey,type ReflectionAnchor,type ReflectionSnapshot,type ReflectionSource,type Copy} from '../app/grounded_reflection';
import './grounded_reflection.css';
import {interactionBoundary,canPublishPhilosophy} from '../app/interaction_boundary';
import {MindMirrorSynthesis} from './MindMirrorSynthesis';

/** Current native sources are rechecked on each opening and after corrections. */
function LegacyGroundedReflection({locale,anchor,mode='mirror',onReviewSource}:{locale:Locale;anchor?:ReflectionAnchor;mode?:'mirror'|'philosophy';onReviewSource?:(id?:string)=>void}){
 const zh=locale==='zh-CN',q=(a:string,b:string)=>zh?a:b,copy=(v:Copy)=>v[zh?0:1];
 const [data,setData]=useState<ReflectionSnapshot>();
 const [philosophySource,setPhilosophySource]=useState<ReflectionSource|null>();
 const [sourceEpoch,setSourceEpoch]=useState(0);const [error,setError]=useState(false),[retry,setRetry]=useState(0);
 const [correcting,setCorrecting]=useState(false),[correctionText,setCorrectionText]=useState(''),[correctionBusy,setCorrectionBusy]=useState(false),[correctionError,setCorrectionError]=useState('');
 const [selected,setSelected]=useState('');const [seenSource,setSeenSource]=useState(false);
 useSpaceDraft(correcting&&!!correctionText.trim(),()=>{setCorrecting(false);setCorrectionText('');});
 useEffect(()=>{
  let active=true,serial=0;
  const refresh=()=>{
   const ticket=++serial;
   setSourceEpoch(n=>n+1);setData(undefined);setPhilosophySource(undefined);setCorrecting(false);setCorrectionText('');setError(false);
   const current=()=>active&&ticket===serial;
   const fail=()=>{if(current())setError(true);};
   if(mode==='philosophy'){
    if(!anchor){setPhilosophySource(null);return;}
    void invoke<ReflectionSource|null>('load_philosophy_source',{sourceId:anchor.sourceId,itemId:anchor.itemId??null})
     .then(next=>{if(current()){if(next)setSeenSource(true);setPhilosophySource(next);}}).catch(fail);
    return;
   }
   void invoke<ReflectionSnapshot>('reflection_load').then(checkReflection).then(next=>{
    if(current()){if(anchor&&anchoredSources(next.base.propositions,anchor).length)setSeenSource(true);setData(next);}
   }).catch(fail);
  };
  refresh();window.addEventListener('nous-data-changed',refresh);window.addEventListener('nous-semantics-changed',refresh);
  return()=>{active=false;window.removeEventListener('nous-data-changed',refresh);window.removeEventListener('nous-semantics-changed',refresh);};
 },[anchor,mode,retry]);
 const choices=anchoredSources(data?.base.propositions??[],anchor);
 const selectedPhilosophy=philosophySource?.sourceId===anchor?.sourceId
   &&(!anchor?.itemId||philosophySource?.itemId===anchor.itemId)?philosophySource:undefined;
 const source=mode==='philosophy'?selectedPhilosophy:anchor?choices[0]:choices.find(p=>sourceKey(p)===selected);
 const loading=mode==='philosophy'?philosophySource===undefined:!data;
 const comparisons=source&&data?comparisonsFor(data,source):[];
 async function correctSource(){if(!source||!correctionText.trim()||correctionBusy)return;setCorrectionBusy(true);setCorrectionError('');try{const result=await correctHistoricalSource(source.sourceId,correctionText,'SOURCE');if(!result.correctionApplied){setCorrectionError(q('新记录已保存，但纠正旧来源时出了问题。请到我的记录核对。','Your new words were saved, but the old source was not corrected. Check My records.'));return;}window.dispatchEvent(new Event('nous-data-changed'));}catch{setCorrectionError(q('纠正没有完成，请核对记录后重试。','Correction did not complete. Check your record and try again.'));}finally{setCorrectionBusy(false);}}
 const sourceView=(s:ReflectionSource)=><details className="reflection__source" key={sourceKey(s)}><summary>{q('我的原话','My words')}</summary><blockquote>{s.excerpt}</blockquote><p>{q('NOUS 怎么想','How NOUS reads it')}: {s.content}</p><small>{s.recordedAtMs==null?q('记录时间未知','Record time unknown'):new Date(s.recordedAtMs).toLocaleString(locale)}{s.eventAt?` · ${s.eventAt}`:''}</small></details>;
 return <section className="grounded-reflection" aria-label={mode==='mirror'?'Mind Mirror':q('哲学探索','Philosophy')}>
  {error?<p role="alert">{q('暂时无法读取相关记录。','Related records could not be loaded right now.')} <button onClick={()=>setRetry(v=>v+1)}>{q('重试','Retry')}</button></p>:loading?<p role="status">{q('正在查看相关记录…','Looking up related records…')}</p>:<>
   {mode==='philosophy'&&!anchor&&<p>{q('请先在我的空间选择一条有原话的想法。','Choose a thought with an original record in Living Space first.')}</p>}
   {mode==='mirror'&&!anchor&&<label>{q('选择一句话','Choose a thought')}<select aria-label="reflection-source" value={source?selected:''} onChange={e=>setSelected(e.target.value)}><option value="">{q('选择观点','Choose a view')}</option>{choices.map(p=><option key={sourceKey(p)} value={sourceKey(p)}>{p.excerpt}</option>)}</select></label>}
   {!source&&anchor&&<p role="status">{seenSource?q('这条来源已改变，之前的解释不再显示。','This source changed, so the earlier reading is no longer shown.'):q('这条记录暂时没有可用于探索的观点。原话仍在我的记录里。','There is no view to explore from this record yet. Your words remain in My records.')}</p>}
   {source&&<>
    <article className="reflection__words"><small>{q('我的原话','My words')}</small><blockquote>{source.excerpt}</blockquote><div className="reflection__source-actions"><button onClick={()=>setCorrecting(true)}>{q('纠正原话','Correct my words')}</button>{onReviewSource&&<button onClick={()=>onReviewSource(source.sourceId)}>{q('打开我的记录','Open My records')}</button>}</div>{correcting&&<form onSubmit={e=>{e.preventDefault();void correctSource();}}><label>{q('我实际想表达的是','What I meant')}<textarea required maxLength={4000} value={correctionText} onChange={e=>setCorrectionText(e.target.value)}/></label><button disabled={correctionBusy||!correctionText.trim()}>{q('保存纠正','Save correction')}</button><button type="button" disabled={correctionBusy} onClick={()=>{setCorrecting(false);setCorrectionText('');}}>{q('取消','Cancel')}</button></form>}{correctionError&&<p role="alert">{correctionError}</p>}</article>
    {mode==='mirror'?<section className="reflection__comparison" aria-label="Mind Mirror"><h2>Mind Mirror</h2>{comparisons.length?comparisons.map(c=>{const text=reflectionCopy[c.kind];return <article key={JSON.stringify(c)}><h3>{copy(text.title)}</h3><p>{copy(text.basis)}</p><p>{copy(text.limit)}</p><details><summary>{q('看两段原话','Read both records')}</summary>{c.sources.map(sourceView)}</details></article>}):<p>{q('暂时没有找到和这句话有关的过去记录。','No related past record was found for these words yet.')}</p>}</section>
    :<ContextualPhilosophy key={JSON.stringify([sourceKey(source),locale,sourceEpoch])} source={source} locale={locale}/>}
   </>}
  </>}
 </section>;
}

export function GroundedReflection(props:Parameters<typeof LegacyGroundedReflection>[0] & {
 onReviewModel?:(versionId?:string)=>void;
 onReviewDiscoverySources?:()=>void;
 onReviewCandidates?:()=>void;
}){
 const boundary=useSyncExternalStore(interactionBoundary.subscribe,interactionBoundary.get,interactionBoundary.get);
 if(!canPublishPhilosophy(boundary))return <section className="grounded-reflection" aria-label={props.mode==='philosophy'?(props.locale==='zh-CN'?'哲学探索':'Philosophy'):'Mind Mirror'}><p role="status">{boundary.reason==='CARE'?(props.locale==='zh-CN'?'现在先顾及你的安全与支持。哲学分析暂停。':'Your safety and support come first right now. Philosophical analysis is paused.'):boundary.reason==='PRESENCE'?(props.locale==='zh-CN'?'我会先听你说。哲学分析可以等一等。':'I can listen first. Philosophical analysis can wait.'):boundary.assessing?(props.locale==='zh-CN'?'先确认这次适合怎样回应。':'Checking how to respond to this turn.'):(props.locale==='zh-CN'?'这次先不分析。你可以按自己的节奏继续说。':'We can pause analysis. You can say more at your own pace.')}</p></section>;
 // An isolated database does not opt the preview into the legacy live research worker.
 const reflection=(window as Window & {__NOUS_TASK065_RESEARCH_QA__?:boolean}).__NOUS_TASK065_RESEARCH_QA__&&props.anchor?<TrustworthyReflection {...props} anchor={props.anchor} mode={props.mode??'mirror'}/>:<LegacyGroundedReflection {...props}/>;
 return props.mode==='philosophy'?reflection:<><MindMirrorSynthesis locale={props.locale} key={JSON.stringify(props.anchor)} sourceId={props.anchor?.sourceId} sourceIds={props.anchor?.sourceIds} onReviewSource={props.onReviewSource} onReviewModel={props.onReviewModel} onReviewDiscoverySources={props.onReviewDiscoverySources} onReviewCandidates={props.onReviewCandidates}/>{reflection}</>;
}
