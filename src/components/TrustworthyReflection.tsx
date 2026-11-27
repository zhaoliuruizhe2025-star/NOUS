import {useEffect,useState,useSyncExternalStore} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {Locale} from '../i18n';
import type {ReflectionAnchor} from '../app/grounded_reflection';
import {correctHistoricalSource} from '../app/historical_retrieval';
import {useSpaceDraft} from './SpaceInteraction';
import {interactionBoundary,canPublishPhilosophy} from '../app/interaction_boundary';
type Source={id:string;text:string;recorded_at_ms:number};
type Card={title:string;sentences:string[];question:string|null;sources:Source[]};
type View={format:string;source:Source|null;mirror:Card[];single?:Card;philosophy:Card[];explorationLabel:string;empty:string;philosophyEmpty:string};
/** Isolated qualification route. Native code owns all permissions and source checks. */
export function TrustworthyReflection({locale,anchor,mode,onReviewSource}:{locale:Locale;anchor:ReflectionAnchor;mode:'mirror'|'philosophy';onReviewSource?:()=>void}){
 const zh=locale==='zh-CN',q=(a:string,b:string)=>zh?a:b;
 const [stored,setStored]=useState<{revision:number;view:View}>(),[error,setError]=useState(false),[retry,setRetry]=useState(0),[angle,setAngle]=useState(0);
 const [correcting,setCorrecting]=useState(false),[text,setText]=useState(''),[busy,setBusy]=useState(false),[failure,setFailure]=useState(false);
 const boundary=useSyncExternalStore(interactionBoundary.subscribe,interactionBoundary.get,interactionBoundary.get);
 const data=stored?.revision===boundary.revision?stored.view:undefined;
 const setData=(view:View|undefined)=>setStored(view?{revision:interactionBoundary.get().revision,view}:undefined);
 useSpaceDraft(correcting&&!!text.trim(),()=>{setCorrecting(false);setText('');});
 useEffect(()=>{
  let active=true,serial=0;
  const refresh=()=>{const ticket=++serial;setData(undefined);setError(false);setAngle(0);
   if(!canPublishPhilosophy(interactionBoundary.get()))return;
   const revision=interactionBoundary.get().revision;
   void invoke<View>('task065_reflect',{sourceId:anchor.sourceId,historyAllowed:mode==='mirror',language:zh?'zh':'en'}).then(v=>{if(v.format!=='TRUST_VIEW_V1')throw Error('FORMAT');if(active&&ticket===serial&&interactionBoundary.get().revision===revision)setData(v);}).catch(()=>{if(active&&ticket===serial&&interactionBoundary.get().revision===revision)setError(true);});};
  const changed=()=>{setData(undefined);void invoke('task065_clear');refresh();};
  refresh();window.addEventListener('nous-data-changed',changed);window.addEventListener('nous-semantics-changed',changed);
  return()=>{active=false;serial++;void invoke('task065_clear');window.removeEventListener('nous-data-changed',changed);window.removeEventListener('nous-semantics-changed',changed);};
 },[anchor.sourceId,mode,zh,retry,boundary.revision,boundary.assessing]);
 async function correct(){if(!data?.source||!text.trim()||busy)return;setBusy(true);setFailure(false);try{const r=await correctHistoricalSource(data.source.id,text,'SOURCE');if(!r.correctionApplied){setFailure(true);return;}setData(undefined);setCorrecting(false);setText('');window.dispatchEvent(new Event('nous-data-changed'));}catch{setFailure(true);}finally{setBusy(false);}}
 const cards=canPublishPhilosophy(boundary)?(mode==='philosophy'?(data?.philosophy.slice(angle,angle+1)??[]):data?.mirror.length?data.mirror:data?.single?[data.single]:[]):[];
 return <section className="grounded-reflection" aria-label={mode==='mirror'?'Mind Mirror':q('哲学探索','Philosophy')}>
 {!canPublishPhilosophy(boundary)?<p role="status">{boundary.reason==='CARE'?q('现在先顾及你的安全与支持。哲学分析暂停。','Your safety and support come first right now. Philosophical analysis is paused.'):boundary.assessing?q('先确认这次适合怎样回应。','Checking how to respond to this turn.'):q('我会先陪你待一会儿，不分析这段话。','I can stay with you for now without analyzing these words.')}</p>:error?<p role="alert">{q('这条来源暂时无法用于反思，请核对原话或稍后再试。','This source is unavailable for reflection. Check the words or try again later.')} <button onClick={()=>setRetry(n=>n+1)}>{q('重试','Retry')}</button></p>:!data?<p role="status">{q('正在查看原话与相关问题…','Reading your words and the questions they raise…')}</p>:<>
 {data.source&&<article className="reflection__words"><small>{q('我的原话','My words')}</small><blockquote>{data.source.text}</blockquote><div className="reflection__source-actions"><button onClick={()=>setCorrecting(true)}>{q('纠正原话','Correct my words')}</button>{onReviewSource&&<button onClick={onReviewSource}>{q('打开我的记录','Open My records')}</button>}</div>
 {correcting&&<form onSubmit={e=>{e.preventDefault();void correct();}}><label>{q('我实际想表达的是','What I meant')}<textarea required maxLength={4000} value={text} onChange={e=>setText(e.target.value)}/></label><button disabled={busy||!text.trim()}>{q('保存纠正','Save correction')}</button><button type="button" disabled={busy} onClick={()=>{setCorrecting(false);setText('');}}>{q('取消','Cancel')}</button></form>}{failure&&<p role="alert">{q('纠正未完成，请到我的记录核对。','Correction did not complete. Check My records.')}</p>}</article>}
 <section className={mode==='mirror'?'reflection__comparison':'reflection__explore'}><h2>{mode==='mirror'?'Mind Mirror':q('哲学探索','Philosophy')}</h2>
 {mode==='philosophy'&&data.philosophy.length>1&&<div className="reflection__lenses" role="group" aria-label={q('其他思考角度','Other angles')}>{data.philosophy.map((c,i)=><button key={c.title} aria-pressed={angle===i} onClick={()=>setAngle(i)}>{c.title}</button>)}</div>}
 {(mode==='philosophy'||!data.mirror.length)&&cards.length>0&&<small>{data.explorationLabel}</small>}
 {cards.length?cards.map((c,i)=><article key={i}><h3>{c.title}</h3><p>{c.sentences.join(zh?'':' ')}</p>{c.question&&<p className="reflection__question">{c.question}</p>}<details><summary>{q('查看原话','Read the original words')}</summary>{c.sources.map(s=><blockquote key={s.id}>{s.text}<br/><small>{new Date(s.recorded_at_ms).toLocaleString(locale)}</small></blockquote>)}</details></article>):<p>{mode==='philosophy'?data.philosophyEmpty:data.empty}</p>}
 </section></>}
 </section>;
}
