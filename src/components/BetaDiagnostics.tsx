import { useCallback, useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { appCognitiveLoop, complaints, nativeBetaStore, type BetaWorkspace, type PipelineState } from '../app/beta_loop';
import { betaCopy } from './beta_copy';

const runStatus: Record<PipelineState, { 'zh-CN': string; en: string }> = {
  SAVED: { 'zh-CN': '已保存', en: 'Saved' }, SAVED_ONLY: { 'zh-CN': '仅保存原话', en: 'Words saved only' },
  SEMANTIC_PENDING: { 'zh-CN': '正在整理', en: 'Organizing' }, SEMANTIC_DONE: { 'zh-CN': '已整理', en: 'Organized' },
  CLARIFICATION_REQUIRED: { 'zh-CN': '等待你的补充', en: 'Waiting for your input' },
  RETRIEVAL_PENDING: { 'zh-CN': '正在寻找相关经历', en: 'Looking for related experiences' },
  COMPARISON_PENDING: { 'zh-CN': '正在比较经历', en: 'Comparing experiences' },
  REASONING_PENDING: { 'zh-CN': '正在整理联系', en: 'Organizing connections' },
  NO_QUESTION: { 'zh-CN': '已经整理，无需追问', en: 'Organized without a question' },
  NO_RELEVANT_HISTORY: { 'zh-CN': '暂时没有相关经历', en: 'No related experience yet' },
  NO_USABLE_EVIDENCE: { 'zh-CN': '还没有足够依据', en: 'Not enough grounding yet' },
  NO_CANDIDATE: { 'zh-CN': '还没有新的待确认理解', en: 'No new understanding to review' },
  CANDIDATE_READY: { 'zh-CN': '有理解等待你确认', en: 'An understanding awaits your review' },
  FAILED_NON_FATAL: { 'zh-CN': '本次理解未完成，原话已保存', en: 'Understanding did not finish; words are saved' },
  COMPLETE: { 'zh-CN': '已完成', en: 'Complete' },
};

export function BetaDiagnostics({locale}:{locale:Locale}) {
  const c=betaCopy[locale], [doc,setDoc]=useState<BetaWorkspace>(), [error,setError]=useState(false), [status,setStatus]=useState('');
  const [rechecking,setRechecking]=useState<string|null>(null);
  const generation=useRef({value:0}),mounted=useRef(false);
  const refresh=useCallback(async()=>{const ticket=++generation.current.value;setDoc(undefined);try{const result=await nativeBetaStore.load();if(mounted.current&&generation.current.value===ticket){setDoc(result);setError(false);}}catch{if(mounted.current&&generation.current.value===ticket)setError(true);}},[]);
  useEffect(()=>{const state=generation.current;mounted.current=true;const load=()=>void refresh();load();window.addEventListener('focus',load);window.addEventListener('nous-data-changed',load);return()=>{mounted.current=false;state.value++;window.removeEventListener('focus',load);window.removeEventListener('nous-data-changed',load);};},[refresh]);
  const zh=locale==='zh-CN';
  const latestBySource=new Map<string,BetaWorkspace['runs'][number]>();
  for(const run of doc?.runs??[])if(run.sourceId&&(!latestBySource.has(run.sourceId)||latestBySource.get(run.sourceId)!.updatedAt<=run.updatedAt))latestBySource.set(run.sourceId,run);
  const recheckable=[...latestBySource.values()].filter(run=>run.snapshot?.semantic?.trace.validation.state==='VALID'&&['NO_QUESTION','NO_RELEVANT_HISTORY','NO_USABLE_EVIDENCE','NO_CANDIDATE'].includes(run.state));
  const recheck=async(run:BetaWorkspace['runs'][number])=>{if(!run.snapshot||rechecking)return;setRechecking(run.id);try{await appCognitiveLoop.start(run.snapshot.receipt,run.snapshot.context,true);setStatus(zh?'这条记录已重新整理；原话没有重复保存。':'This saved entry was rechecked without saving the words again.');await refresh();}catch{setError(true);}finally{setRechecking(null);}};
  return <section className="beta-records"><h1>{c.diagnostics}</h1><p>{c.exportNote}</p>{error&&<p role="alert">{zh?'暂时无法读取反馈记录。请稍后再试。':'Feedback history is temporarily unavailable. Try again later.'}</p>}
    <button onClick={()=>void refresh()}>{c.refresh}</button>
    {[false,true].map(full=><button key={String(full)} onClick={()=>{void nativeBetaStore.export(full).then(setStatus).catch(()=>setStatus(c.failure));}}>{full?c.exportFull:c.exportMin}</button>)}<p role="status">{status}</p>
    {doc&&<><h2>{c.counts}</h2>{doc.feedback.length?<ul>{doc.feedback.map(f=><li key={f.id}><strong>{c.categories[complaints.indexOf(f.category)]??c.categories[c.categories.length-1]}</strong><span> · {new Date(f.timestamp).toLocaleDateString(locale)}</span>{f.details&&<p>{f.details}</p>}</li>)}</ul>:<p>{zh?'还没有保存过反馈。':'No feedback saved yet.'}</p>}
      {doc.runs.some(r=>r.state==='FAILED_NON_FATAL'&&r.snapshot)&&<details><summary>{zh?'尚未完成的理解':'Understanding that did not finish'}</summary>{doc.runs.filter(r=>r.state==='FAILED_NON_FATAL'&&r.snapshot).map(r=><div key={r.id}><p>{runStatus[r.state][locale]} · {new Date(r.updatedAt).toLocaleDateString(locale)}</p><button onClick={()=>void appCognitiveLoop.start(r.snapshot!.receipt,r.snapshot!.context,true).catch(()=>setError(true))}>{c.retry}</button></div>)}</details>}
      {recheckable.length>0&&<details><summary>{zh?'重新查看已整理的记录':'Recheck an organized entry'}</summary><p>{zh?'只在你选择后，NOUS 才会重新整理这条已保存的记录；不会再次保存原话。':'NOUS rechecks this saved entry only when you choose it. Your words are not saved again.'}</p>{recheckable.map(r=><div key={r.id}><p>{new Date(r.updatedAt).toLocaleDateString(locale)} · {r.snapshot!.receipt.source.text.replace(/\s+/gu,' ').slice(0,72)}{r.snapshot!.receipt.source.text.length>72?'…':''}</p><button disabled={!!rechecking} onClick={()=>void recheck(r)}>{zh?'重新整理这条记录':'Recheck this entry'}</button></div>)}</details>}
    </>}
  </section>;
}
