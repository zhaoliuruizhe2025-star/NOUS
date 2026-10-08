import { useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { appCognitiveLoop, complaints, feedbackWithEffect, nativeBetaStore, type BetaRun, type Complaint } from '../app/beta_loop';
import { loadRawUserTurns, type RawUserTurn } from '../app/raw_user_turn';
import { nativeCandidateStore } from '../app/durable_candidate';
import { betaCopy } from './beta_copy';

export function BetaFeedback({ locale, run, candidateId, version, revisionId, onChanged }: { locale: Locale; run?: BetaRun; candidateId?: string; version?: number; revisionId?: string; onChanged?: () => void }) {
 const c=betaCopy[locale], [category,setCategory]=useState<Complaint>('NOT_MY_MEANING'),[details,setDetails]=useState(''),[formal,setFormal]=useState(false),[denial,setDenial]=useState(false),[connection,setConnection]=useState(''),[connections,setConnections]=useState<{id:string;label:string}[]>([]),[sources,setSources]=useState<RawUserTurn[]>([]),[selected,setSelected]=useState(''),[busy,setBusy]=useState(false),[status,setStatus]=useState('');
 const [opened,setOpened]=useState(false);
 const [relatedRun,setRelatedRun]=useState<BetaRun>();
 const activeRun=run??relatedRun;
 const generation=useRef(0);
 useEffect(()=>{const invalidate=()=>{generation.current++;};const clear=()=>{invalidate();setSources([]);setDetails('');setConnections([]);setSelected('');setConnection('');setStatus('');setRelatedRun(undefined);};window.addEventListener('nous-data-changed',clear);return()=>{invalidate();window.removeEventListener('nous-data-changed',clear);};},[candidateId,run?.id]);
 async function prepare() { const ticket=generation.current; if(candidateId) {try{const doc=await nativeCandidateStore.load();const closure=new Set([candidateId]);let size=-1;while(size!==closure.size){size=closure.size;for(const n of doc.nodes.filter(n=>closure.has(n.id)))for(const id of n.dependencies)closure.add(id);}const choices=doc.nodes.filter(n=>closure.has(n.id)&&n.kind==='CONNECTION'&&n.validity==='CURRENT').map(n=>({id:n.id,label:(n.payload as {source?:{raw?:{text:string}}})?.source?.raw?.text?.slice(0,140)??c.relation}));const beta=await nativeBetaStore.load();if(ticket!==generation.current)return;setConnections(choices);setRelatedRun(beta.runs.find(r=>r.snapshot?.durableCandidateId===candidateId));}catch{if(ticket===generation.current)setConnections([]);}} }
 async function loadSources(){const ticket=generation.current;try{const data=await loadRawUserTurns();if(ticket===generation.current)setSources(data);}catch{if(ticket===generation.current)setSources([]);}}
 async function submit() {
  setBusy(true);setStatus('');
  try { const effect=formal&&candidateId&&version?{type:'correct' as const,version,text:details}:formal&&run?.sourceId?{type:'sourceCorrect' as const,sourceId:run.sourceId,text:details}:denial&&connection?{type:'dispute' as const,nodeId:connection,text:details||c.denial}:undefined;
   const feedbackId=crypto.randomUUID();
   const result=await feedbackWithEffect({id:feedbackId,runId:activeRun?.id,candidateId,revisionId,category,details:details||undefined,selectedSourceId:selected||undefined,denyRelation:denial&&!candidateId},effect);
   setStatus(result.feedbackSaved?c.sent:c.failure);if(result.effectApplied)onChanged?.();
   // Existing source is submitted through the same native retrieval / HC-v1 boundary.
   // No role is assigned by feedback, and no new model generation is requested.
   if(result.feedbackSaved&&category==='RETRIEVAL_MISS'&&selected&&activeRun?.snapshot?.semantic){void appCognitiveLoop.start(activeRun.snapshot.receipt,activeRun.snapshot.context,true,activeRun.snapshot.semantic,feedbackId);}
  }catch{setStatus(c.failure);}finally{setBusy(false);}
 }
 return <details onToggle={e=>{setOpened(e.currentTarget.open);if(e.currentTarget.open)void prepare();}}><summary>{c.feedback}</summary>{opened&&<>
  <label>{c.feedback}<select value={category} onChange={e=>{setCategory(e.target.value as Complaint);setFormal(false);setDenial(false);setSelected('');if(e.target.value==='RETRIEVAL_MISS')void loadSources();}}>{complaints.map((x,i)=><option key={x} value={x}>{c.categories[i]}</option>)}</select></label>
  <label>{c.note}<textarea maxLength={8192} value={details} onChange={e=>setDetails(e.target.value)}/></label>
  {(candidateId&&version||run?.sourceId)&&<label><input type="checkbox" checked={formal} onChange={e=>{setFormal(e.target.checked);setDenial(false);}}/>{c.correction}</label>}
  {candidateId&&['IRRELEVANT_HISTORY','SOURCES_DIFFER'].includes(category)&&connections.length>0&&<><label><input type="checkbox" checked={denial} onChange={e=>{setDenial(e.target.checked);setFormal(false);}}/>{c.denial}</label>{denial&&<label>{c.relation}<select value={connection} onChange={e=>setConnection(e.target.value)}><option value="">—</option>{connections.map(n=><option key={n.id} value={n.id}>{n.label}</option>)}</select></label>}</>}
  {!candidateId&&run?.snapshot?.retrieval?.results.length&&['IRRELEVANT_HISTORY','SOURCES_DIFFER'].includes(category)&&<><label><input type="checkbox" checked={denial} onChange={e=>{setDenial(e.target.checked);setFormal(false);}}/>{c.denial}</label>{denial&&<select value={selected} onChange={e=>setSelected(e.target.value)}><option value="">—</option>{run.snapshot.retrieval.results.map(h=><option value={h.source.raw.id} key={h.source.raw.id}>{h.source.raw.text.slice(0,140)}</option>)}</select>}</>}
  {category==='RETRIEVAL_MISS'&&<label>{c.missing}<select value={selected} onChange={e=>setSelected(e.target.value)}><option value="">—</option>{sources.filter(s=>s.id!==run?.sourceId).map(s=><option key={s.id} value={s.id}>{s.text.slice(0,140)}</option>)}</select>{c.compare}</label>}
  <button type="button" disabled={busy||(formal&&!details.trim())||(denial&&!(candidateId?connection:selected))} onClick={()=>void submit()}>{c.send}</button>{status&&<p role="status">{status}</p>}
 </>}</details>;
}
