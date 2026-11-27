import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {Locale} from '../i18n';
interface Source {sourceId:string;revision:number;itemId:string;excerpt:string;content:string;unknown:string[];authority:string;attribution:string;modality:string;context:string|null;eventAt:string|null;temporalScope?:string|null;recordedAtMs:number|null;grounding?:{surfaceCues:{kind:string;text:string;scope:string;startByte:number;endByte:number}[]}}
interface Candidate {kind:string;reason:string;stage:string;sources:Source[];recallRules?:string[]}
interface Snapshot {format:string;candidates:Candidate[];propositions?:Source[];diagnostics:{stage:string;reason:string}[];readOnly:boolean;selfModelWrites:boolean}
const labels:Record<string,[string,string]>={EXPLICIT_REVISION:['明确修订候选','Explicit revision candidate'],CONTINUATION:['限定范围内的延续','Scoped continuation'],SAME_TOPIC_RELATION_UNKNOWN:['同主题，关系未知','Same topic, relation unknown'],DIFFERENT_CONTEXT:['情境不同','Different contexts'],POSSIBLE_TENSION:['可能张力，尚非矛盾','Possible tension, not a contradiction'],NO_RELIABLE_RELATION:['没有可靠关系','No reliable relation'],EXPLICIT_WITHDRAWAL_CANDIDATE:['明确撤回原句 · 待审查','Explicit withdrawal of quoted statement · review needed'],REFERENCE_RELATION_UNKNOWN:['引用了原句，关系仍未知','Literal reference, relation unknown'],RECALLED_RELATION_UNKNOWN:['材料值得对照，关系未知','Recalled material, relation unknown']};
export function NativeRelations({locale,engine='task055'}:{locale:Locale;engine?:'task055'|'task056'}){
 const zh=locale==='zh-CN',q=(a:string,b:string)=>zh?a:b;
 const [data,setData]=useState<Snapshot>();const [error,setError]=useState(false);const [busy,setBusy]=useState(false);
 useEffect(()=>{
  let active=true,serial=0;
  const refresh=()=>{const n=++serial;setData(undefined);setError(false);void invoke<Snapshot>(engine+'_load').then(v=>{
   if(v.format!==(engine==='task055'?'TASK055_NATIVE_RELATIONS':'TASK056_NATIVE_DISCOVERY')||v.readOnly!==true||v.selfModelWrites!==false)throw Error();
   if(active&&n===serial)setData(v);
  }).catch(()=>{if(active&&n===serial)setError(true)});};
  refresh();window.addEventListener('nous-data-changed',refresh);window.addEventListener('nous-semantics-changed',refresh);window.addEventListener('focus',refresh);
  return()=>{active=false;window.removeEventListener('nous-data-changed',refresh);window.removeEventListener('nous-semantics-changed',refresh);window.removeEventListener('focus',refresh)};
 },[engine]);
 async function synthetic(command:'task056_seed'|'task056_correct'){
  if(busy)return;setBusy(true);setError(false);setData(undefined);
  try{await invoke(command);window.dispatchEvent(new Event('nous-data-changed'));}catch{setError(true);}finally{setBusy(false);}
 }
 const source=(s:Source)=><blockquote key={s.sourceId+s.itemId}>
  <p>{s.excerpt}</p><small>{s.sourceId} · v{s.revision} · {s.itemId}</small>
  <p>{q('主体 / 模态','Attribution / modality')}: {s.attribution} / {s.modality}</p>
  <p>{q('语义时间范围','Semantic temporal scope')}: {s.temporalScope??q('未知','Unknown')}</p>
  <p>{q('事件时间 / 条件','Event time / conditions')}: {s.eventAt??q('未知','Unknown')} / {s.context??q('未知','Unknown')}</p>
  <p>{q('记录时间（不替代事件时间）','Recorded time (not event time)')}: {s.recordedAtMs==null?q('未知','Unknown'):new Date(s.recordedAtMs).toLocaleDateString(locale)}</p>
  <p>{s.authority==='REVIEWED_SYNTHETIC_SOURCE_BOUND'?q('结构依据：来源版本绑定的预审合成注释，未获长期授权。','Structure: version-bound reviewed synthetic annotation, without durable authorization.'):q('结构依据：已有语义提案，未补猜缺失字段。','Structure: existing semantic proposal; missing fields were not inferred.')}</p>
  {!!s.grounding?.surfaceCues.length&&<details><summary>{q('保留原话中的限定','Preserved wording qualifiers')}</summary><p>{q('这些是原文片段，不代表已解析否定或条件的作用范围。','These are surface spans, not resolved negation or condition scope.')}</p>{s.grounding.surfaceCues.map((c,i)=><p key={i}>{c.text} · {c.kind} · {c.scope}</p>)}</details>}
 </blockquote>;
 return <section aria-label="Native relation discovery">
  <h3>{engine==='task056'?q('从原话寻找值得对照的材料','Discover comparisons from source words'):q('确定性关系发现','Native relation discovery')}</h3>
  <p>{q('检索只召回材料；以下结果均待审查，不会写入长期 Self Model。','Retrieval recalls material only. These results need review and cannot update the long-term Self Model.')}</p>
  {error?<p role="alert">{q('当前来源不可确认，请重新打开。旧结果已隐藏。','Sources could not be verified. Reopen to retry; old results are hidden.')}</p>:!data?<p role="status">{q('正在核对来源版本…','Checking source versions…')}</p>:<>
   {!data.candidates.length&&<p>{q('没有召回可比较的材料；这不证明你的记录之间毫无关联。','No comparable material recalled; this does not prove your records are unrelated.')}</p>}
   {engine==='task056'&&!data.propositions?.length&&<button disabled={busy} onClick={()=>void synthetic('task056_seed')}>{q('载入无配对标注的合成输入','Load synthetic inputs without pair annotations')}</button>}
   {data.candidates.map((c,i)=><details key={i}><summary>{labels[c.kind]?.[zh?0:1]??c.kind}</summary>
    <p>{c.kind==='EXPLICIT_WITHDRAWAL_CANDIDATE'?q('原话直接撤回了一句被引用的看法；这不说明用户改为相信相反观点，也不确定绝对事件时间或长期适用范围。','The source withdraws a quoted statement. This does not establish the opposite belief, an absolute event date or a lasting scope.'):q('规则仅使用已知主体、命题、时间和条件；缺少字段时保留未知。','Rules use known attribution, propositions, time and conditions; missing fields remain unknown.')}</p>
    {c.sources.map(source)}
    <details><summary>{q('查看判断依据与缺口','Inspect reasons and gaps')}</summary><code>{c.reason}</code><p>{c.stage}</p>{c.recallRules?.map(r=><p key={r}>{r}</p>)}{c.sources.map(s=><p key={s.sourceId+s.itemId}>{s.unknown.join(', ')||s.authority}</p>)}</details>
   </details>)}
   {!!data.propositions?.length&&<details><summary>{q('查看来源表示，包括未配对材料','Inspect representations, including unpaired material')}</summary>{data.propositions.map(source)}</details>}
   <details><summary>{q('召回范围与诊断','Retrieval coverage and diagnostics')}</summary><p>{q('当前来源页最多80条、最多24个查询来源，各召回通道最多12条。引用与用户选定历史只帮助寻找来源，不证明立场一致。','Current page: up to 80 sources, 24 query sources, 12 per recall lane. Quotes and user-selected history help locate sources, not prove agreement.')}</p>{data.diagnostics.map((d,i)=><p key={i}>{d.stage}: {d.reason}</p>)}</details>
   {engine==='task056'&&<p>{q('尚不能从这些候选可靠选择哲学视角；外部理论不会被用来补足你的信念。','These candidates do not yet support selecting a philosophical lens; external theories cannot fill gaps in your beliefs.')}</p>}
   {engine==='task056'&&data.propositions?.some(p=>p.sourceId==='task056-1')&&<details><summary>{q('隔离测试操作','Isolated test operation')}</summary><button disabled={busy} onClick={()=>void synthetic('task056_correct')}>{q('纠正第一条合成来源','Correct first synthetic source')}</button></details>}
  </>}
 </section>;
}
