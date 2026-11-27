import { useSpaceDraft, useSpaceInteraction } from './SpaceInteraction';
import { useCallback, useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { loadModelReviewMaterials, reviewSourceProvenance, reviewableItems, literalReportedDates, publishReviewedFormation, type ModelReviewPage, type FormationSelection } from '../app/model_formation';
import { nativeCandidateStore } from '../app/durable_candidate';
import { formationCopy } from './model_formation_copy';

type Origin = {volunteered: boolean; episode: string};

function SourceOriginFields({locale, origin, onChange, onSave, busy}: {
  locale: Locale; origin: Origin; onChange: (origin: Origin) => void; onSave: () => void; busy: boolean;
}) {
  const copy = formationCopy[locale];
  return <fieldset disabled={busy}>
    <legend>{copy.source}</legend>
    <label><input type="checkbox" checked={origin.volunteered} onChange={event => onChange({...origin, volunteered: event.target.checked})}/>{copy.volunteered}</label>
    <label>{copy.episode}<input maxLength={100} value={origin.episode} onChange={event => onChange({...origin, episode: event.target.value})}/></label>
    <button type="button" disabled={!origin.volunteered || !origin.episode.trim()} onClick={onSave}>{copy.saveSource}</button>
  </fieldset>;
}

export function ModelFormationReview({locale,onClose,onSaved}:{locale:Locale;onClose:()=>void;onSaved:()=>void}) {
  const c=formationCopy[locale];const [page,setPage]=useState(0),[retry,setRetry]=useState(0),[data,setData]=useState<ModelReviewPage>();
  const [selections,setSelections]=useState<FormationSelection[]>([]),[anchor,setAnchor]=useState(''),[scope,setScope]=useState(''),[reviewed,setReviewed]=useState(false);
  const [origin,setOrigin]=useState<Record<string,{volunteered:boolean;episode:string}>>({}),[busy,setBusy]=useState(false),[error,setError]=useState(false),[none,setNone]=useState(false);
  const {request}=useSpaceInteraction();
  useSpaceDraft(selections.length>0||!!scope.trim(),()=>{setSelections([]);setOrigin({});setScope('');setReviewed(false);});
  const generation=useRef(0),live=useRef(false);
  const cancel=useCallback(()=>{live.current=false;generation.current++;},[]);
  useEffect(()=>{live.current=true;const ticket=++generation.current;void loadModelReviewMaterials(page).then(d=>{if(live.current&&generation.current===ticket){setData(d);setError(false);}}).catch(()=>{if(live.current&&generation.current===ticket)setError(true);});return cancel;},[page,retry,cancel]);
  useEffect(()=>{const clear=()=>{generation.current++;setData(undefined);setSelections([]);setOrigin({});setReviewed(false);setRetry(v=>v+1);};window.addEventListener('nous-data-changed',clear);window.addEventListener('nous-semantics-changed',clear);return()=>{window.removeEventListener('nous-data-changed',clear);window.removeEventListener('nous-semantics-changed',clear);};},[]);
  function update(id:string,patch:Partial<FormationSelection>){setSelections(ss=>ss.map(s=>s.sourceId===id?{...s,...patch}:s));setReviewed(false);}
  async function saveOrigin(id:string){const o=origin[id];if(!o?.volunteered||!o.episode.trim())return;const ticket=generation.current;setBusy(true);setReviewed(false);try{await reviewSourceProvenance(id,o.episode.trim());if(live.current&&generation.current===ticket)setRetry(x=>x+1);}catch{if(live.current)setError(true);}finally{if(live.current)setBusy(false);}}
  async function propose(){if(!data||busy)return;const ticket=generation.current;setBusy(true);setError(false);try{const r=await publishReviewedFormation(data.materials,{currentSourceId:anchor,scope,selections,explicitlyReviewed:reviewed},{reload:async()=>(await loadModelReviewMaterials(page)).materials,candidates:nativeCandidateStore});if(live.current&&generation.current===ticket){if(r.candidatePersisted){onSaved();onClose();}else setNone(true);}}catch{if(live.current&&generation.current===ticket)setError(true);}finally{if(live.current)setBusy(false);}}
  return <section className="formation-review" aria-label={c.title} aria-busy={busy}><h3>{c.title}</h3><p>{c.intro}</p>{data&&<small>{c.coverage(data.coverage.raw,data.coverage.current,data.coverage.stale,data.coverage.withoutSemantics)}</small>}
    {error&&<p role="alert">{c.error}<button disabled={busy} onClick={()=>setRetry(x=>x+1)}>{c.reload}</button></p>}
    {data?.materials.map(m=>{const h=m.record,id=h.source.raw.id,items=reviewableItems(m),selected=selections.find(s=>s.sourceId===id),o=origin[id]??{volunteered:false,episode:''};return <article key={id}>
      <label><input type="checkbox" checked={!!selected} disabled={busy||m.provenanceLocked||!items.length||!selected&&selections.length>=4} onChange={e=>{setReviewed(false);setNone(false);if(e.target.checked){setSelections(ss=>[...ss,{sourceId:id,itemId:items[0]?.id??'',role:'UNKNOWN',sameContext:false,rationale:'',reportedDate:h.source.reportedTime?.isoDate??''}]);if(!anchor)setAnchor(id);}else{setSelections(ss=>ss.filter(s=>s.sourceId!==id));if(anchor===id)setAnchor('');}}}/>{c.choose} · {items[0]?.meaning??h.source.raw.text.slice(0,65)}</label>
      <details><summary>{c.original}</summary><blockquote>{h.source.raw.text}</blockquote></details>
      {m.provenanceLocked?<p>{c.locked}</p>:!items.length?<p>{c.noItems}</p>:null}
      {selected&&<div className="formation-selection">
        {h.source.origin==='UNKNOWN_ORIGIN'?<SourceOriginFields locale={locale} origin={o} busy={busy} onChange={next=>setOrigin(v=>({...v,[id]:next}))} onSave={()=>void saveOrigin(id)}/>:<p>{c.sourceKnown}{h.source.episodeId?`: ${h.source.episodeId}`:''}</p>}
        <label>{c.item}<select value={selected.itemId} onChange={e=>update(id,{itemId:e.target.value})}>{items.map(i=><option key={i.id} value={i.id}>{i.meaning}</option>)}</select></label>
        <label><input type="radio" name="formation-anchor" checked={anchor===id} onChange={()=>{setAnchor(id);setReviewed(false);}}/>{c.current}</label>
        <label>{c.role}<select value={selected.role} onChange={e=>update(id,{role:e.target.value as FormationSelection['role']})}>{Object.entries(c.roles).map(([k,v])=><option value={k} key={k}>{v}</option>)}</select></label>
        <label><input type="checkbox" checked={selected.sameContext} onChange={e=>update(id,{sameContext:e.target.checked})}/>{c.same}</label>
        <label>{c.reason}<input maxLength={1000} value={selected.rationale} onChange={e=>update(id,{rationale:e.target.value})}/></label>
        <label>{c.date}<select value={selected.reportedDate} disabled={!!h.source.reportedTime} onChange={e=>update(id,{reportedDate:e.target.value})}><option value="">{c.dateUnknown}</option>{literalReportedDates(m).map(d=><option value={d} key={d}>{d}</option>)}</select></label>
      </div>}
    </article>;})}
    <label>{c.scope}<input maxLength={1000} value={scope} onChange={e=>{setScope(e.target.value);setReviewed(false);}}/></label><p>{c.timeLimit}</p>
    <label><input type="checkbox" checked={reviewed} onChange={e=>setReviewed(e.target.checked)}/>{c.reviewed}</label>
    {none&&<p role="status">{c.none}</p>}
    <button disabled={busy||selections.length<2||!anchor||!scope.trim()||!reviewed} onClick={()=>void propose()}>{c.publish}</button><button disabled={busy} onClick={()=>request(onClose)}>{c.cancel}</button>
    {!selections.length&&<div>{page>0&&<button onClick={()=>setPage(p=>p-1)}>{c.previous}</button>}{data?.hasMore&&<button onClick={()=>setPage(p=>p+1)}>{c.next}</button>}</div>}
  </section>;
}
