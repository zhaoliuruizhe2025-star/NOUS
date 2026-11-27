import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {Locale} from '../i18n';
interface P {sourceId:string;itemId:string;revision:number;excerpt:string;attribution:string;modality:string;temporalScope:string}
interface Link {id:string;state:string;confirmedBy:string;scope:string}
interface Result {format:string;base:{propositions:P[]};links:Link[];additionalCandidates:{sources:P[];associationId:string;scope:string}[];selfModelWrites:boolean}
export function ConceptMemory({locale}:{locale:Locale}){
 const q=(a:string,b:string)=>locale==='zh-CN'?a:b;
 const [data,setData]=useState<Result>();const [error,setError]=useState(false);const [busy,setBusy]=useState(false);const [left,setLeft]=useState('');const [right,setRight]=useState('');
 useEffect(()=>{let alive=true,serial=0;const read=()=>{const n=++serial;setData(undefined);void invoke<Result>('task057_load').then(d=>{if(d.format!=='TASK057_CONCEPT_MEMORY'||d.selfModelWrites!==false)throw Error();if(alive&&serial===n){setData(d);setError(false);}}).catch(()=>{if(alive&&serial===n)setError(true);});};read();window.addEventListener('nous-data-changed',read);window.addEventListener('nous-semantics-changed',read);window.addEventListener('focus',read);return()=>{alive=false;window.removeEventListener('nous-data-changed',read);window.removeEventListener('nous-semantics-changed',read);window.removeEventListener('focus',read);};},[]);
 const key=(p:P)=>`${p.sourceId}:${p.revision}:${p.itemId}`;
 async function action(command:string,args:Record<string,unknown>){if(busy)return;setBusy(true);try{await invoke(command,args);window.dispatchEvent(new Event('nous-data-changed'));}catch{setError(true);setData(undefined);}finally{setBusy(false);}}
 const choices=data?.base.propositions.filter(p=>p.attribution==='user'&&p.modality==='reported')??[];
 return <section aria-label="Concept memory"><h3>{q('记住值得对照的表达','Remember related wording')}</h3><p>{q('可选：确认两种表达值得一起回看。它们不因此等价，也不会形成长期信念或哲学归属。','Optional: remember wording worth comparing. This does not establish equivalence, lasting belief or philosophical affiliation.')}</p>
 {error?<p role="alert">{q('来源或关联暂不可确认，旧结果已隐藏。','Sources or associations could not be verified; old results are hidden.')}</p>:!data?<p role="status">{q('读取来源…','Reading sources…')}</p>:<>
 <details><summary>{q('选择两条表达（也可以暂不决定）','Choose two expressions (or leave undecided)')}</summary><p>{q('仅用于当前来源版本及相同完整措辞、相同语义时间范围的一步检索；情境和实际事件时间仍未知。','Only current source versions and identical full wording with the same semantic temporal scope; one hop only. Context and event chronology remain unknown.')}</p>
 {[['left',left,setLeft],['right',right,setRight]] .map(([name,value,set])=><label key={name as string}>{name==='left'?q('表达一','First expression'):q('表达二','Second expression')}<select aria-label={name as string} value={value as string} onChange={e=>(set as (v:string)=>void)(e.target.value)}><option value="">{q('请选择','Select')}</option>{choices.map(p=><option key={key(p)} value={key(p)}>{p.excerpt}</option>)}</select></label>)}
 <button disabled={busy||!left||!right||left===right} onClick={()=>void action('task057_confirm',{id:crypto.randomUUID(),left:choices.find(p=>key(p)===left),right:choices.find(p=>key(p)===right)})}>{q('确认有关，仅用于检索','Confirm related, for retrieval only')}</button></details>
 {!data.additionalCandidates.length&&<p>{q('没有由概念关联新增的候选。','No additional candidates from concept associations.')}</p>}
 {data.additionalCandidates.map((c,i)=><details key={i}><summary>{q('值得对照，关系尚未知','Worth comparing; relation unknown')}</summary>{c.sources.map(p=><blockquote key={key(p)}>{p.excerpt}<small>{p.sourceId} · v{p.revision}</small></blockquote>)}<p>{q('依据用户明确确认的关联','From an explicitly user-confirmed association')}: {c.associationId}</p><p>{c.scope}</p><p>{q('这不证明信念变化；外部哲学知识不是你的证据。','This does not prove belief change; external philosophy is not your evidence.')}</p></details>)}
 {data.links.map(l=><p key={l.id}>{l.id} · {l.state} · {l.confirmedBy} {l.state==='ACTIVE'&&<button disabled={busy} onClick={()=>void action('task057_revoke',{id:l.id,eventId:crypto.randomUUID()})}>{q('撤销关联','Revoke association')}</button>}</p>)}
 </>}
 </section>;
}
