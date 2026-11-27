import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { Locale } from '../i18n';
import { compareMirror, lensesFor, mirrorLensEnglish, type MirrorSnapshot, type MirrorSource } from '../app/mind_mirror_research';
import './mind_mirror_research.css';
import {ConceptMemory} from './ConceptMemory';
import { NativeRelations } from './NativeRelations';
import {GroundedReflection} from './GroundedReflection';

function checked(value:MirrorSnapshot):MirrorSnapshot {
  if(value.format!=='TASK054_LIVE_NATIVE_RESEARCH'||value.schema!==14||value.readOnly!==true||value.researchAnnotationsOnly!==true)throw new Error('Research source contract unavailable');
  return value;
}

export function MindMirrorResearch({locale}:{locale:Locale}) {
  const zh=locale==='zh-CN', q=(a:string,b:string)=>zh?a:b;
  const [snapshot,setSnapshot]=useState<MirrorSnapshot>();
  const [selected,setSelected]=useState('revision');
  const [lensId,setLensId]=useState<string>();
  const [exploring,setExploring]=useState(false);
  const [busy,setBusy]=useState(false),[error,setError]=useState('');
  useEffect(()=>{
    let active=true,serial=0;
    const refresh=()=>{const request=++serial;void invoke<MirrorSnapshot>('task054_load').then(checked).then(value=>{if(active&&request===serial){setSnapshot(value);setError('');}}).catch(()=>{if(active&&request===serial){setSnapshot(undefined);setError(locale==='zh-CN'?'隔离来源暂不可用。':'Isolated sources are unavailable.');}});};
    refresh();window.addEventListener('nous-data-changed',refresh);window.addEventListener('nous-semantics-changed',refresh);window.addEventListener('focus',refresh);
    return()=>{active=false;window.removeEventListener('nous-data-changed',refresh);window.removeEventListener('nous-semantics-changed',refresh);window.removeEventListener('focus',refresh);};
  },[locale]);
  async function operation(command:'task054_seed'|'task054_change',name?:string){
    if(busy)return;setBusy(true);setError('');
    try{setSnapshot(checked(await invoke<MirrorSnapshot>(command,name?{operation:name}:undefined)));setLensId(undefined);setExploring(false);window.dispatchEvent(new Event('nous-data-changed'));}
    catch{setError(q('操作未完成；来源状态没有得到确认。','Operation did not complete; source state is unconfirmed.'));}
    finally{setBusy(false);}
  }
  const scenario=snapshot?.scenarios.find(s=>s.id===selected)??snapshot?.scenarios[0];
  const earlier=snapshot?.sources.find(s=>s.id===scenario?.earlier),later=snapshot?.sources.find(s=>s.id===scenario?.later);
  const result=useMemo(()=>compareMirror(earlier,later),[earlier,later]);
  const lenses=lensesFor(later),lens=lenses.find(l=>l.id===lensId);
  const kindLabel:{[key:string]:[string,string]}={unknown:['尚不能判断','Unknown'],context:['情境不同','Different contexts'],continuity:['有依据的延续候选','Grounded continuity candidate'],'possible-tension':['待澄清的张力','Unresolved tension'],'revision-candidate':['明确修订候选','Explicit revision candidate']};
  const reasonEnglish:{[key:string]:string}={
    '只有一项或没有可比较的有效来源。':'Only one or no current source remains.',
    '至少一项是他人的观点，不能归属给用户。':'A third-party view cannot be attributed to the user.',
    '假设、引用或未决定状态不足以证明观点变化。':'Tentative or quoted content does not establish a change of view.',
    '两项表达讨论的不是同一命题。':'The sources do not address the same proposition.',
    '命题相近，但适用情境不同；不能据此断言时间变化。':'The contexts differ; this does not establish change over time.',
    '缺少可靠的事件时间顺序；记录写入顺序不能代替经历时间。':'Event chronology is unknown; storage order is not event order.',
    '同一情境下两次来源表达一致；这仍不是长期人格结论。':'The scoped views align, without proving a lasting trait.',
    '立场不同，但没有明确修订依据；可能是张力，也可能是未记录的条件差异。':'The stances differ without an explicit revision; conditions may explain the difference.',
    '后项明确修订前项，且主体、命题、情境和事件时间可比较。仍需用户检查。':'The later source explicitly revises the earlier one under comparable conditions. User review is still needed.'
  };
  const scenarioEnglish:Record<string,string>={revision:'Explicit revision with sources',context:'Different contexts',quote:'Quotation and undecided status','unknown-time':'Unknown event time','no-evidence':'No available comparison'};
  const unknownEnglish:Record<string,string>={'另一时段的可靠表达':'A reliable expression from another time','用户本人立场':'The user’s own stance','明确立场':'An asserted stance','可比较的命题':'A comparable proposition','跨情境是否仍成立':'Whether this applies across contexts','真实先后顺序':'Actual event chronology','其他时间与反例':'Other times and counterevidence','是否有意修订先前看法':'Whether the earlier view was intentionally revised','是否适用于其他情境':'Whether this applies to other contexts'};
  const sourceView=(source:MirrorSource|undefined,label:string)=><article className="mirror-research__source"><h3>{label}</h3>{!source?<p>{q('来源已失效、语义版本已替换，或没有可用证据。','The source is invalid, its semantic revision changed, or no evidence is available.')}</p>:<><p><strong>{q('NOUS 的暂定语义整理','NOUS provisional reading')}：</strong>{source.meaning}</p><details><summary>{q('查看用户原话、主体与时间','Inspect original words, subject and time')}</summary><blockquote>{source.excerpt}</blockquote><dl><dt>{q('来源版本','Source version')}</dt><dd>{source.id} · {source.semanticRevision} · {source.itemId}</dd><dt>{q('表达主体','Speaker')}</dt><dd>{source.subject==='user'?q('用户本人','User'):q('被引用的第三方','Quoted third party')}</dd><dt>{q('事件时间','Event time')}</dt><dd>{source.eventAt??q('未知','Unknown')}</dd><dt>{q('记录时间','Recorded at')}</dt><dd>{new Date(source.recordedAt).toLocaleDateString(locale)}</dd><dt>{q('情境','Context')}</dt><dd>{source.context??q('未知','Unknown')}</dd></dl></details></>}</article>;
  return <section className="mirror-research" aria-label={q('Mind Mirror 研究原型','Mind Mirror research prototype')}>
    <p className="mirror-research__eyebrow">{q('隔离研究 · 实时原生来源 · 只读比较','Isolated research · live native sources · read-only comparison')}</p>
    <GroundedReflection locale={locale}/>
    <details><summary>{q('研究依据与可选概念确认','Research basis and optional concept confirmation')}</summary>
    <NativeRelations locale={locale} engine="task056"/>
    <ConceptMemory locale={locale}/>
    </details>
    <details><summary>{q('Task054/055 预审结构对照（独立基线）','Task054/055 reviewed-structure reference baseline')}</summary>
    <p>{q('这里只比较有来源与预审注释的合成表达。比较不是长期信念，也不会自动修订 Self Model。','Only synthetic sources with reviewed annotations are compared. Comparisons do not authorize long-term beliefs.')}</p>
    {error&&<p role="alert">{error}</p>}
    {!snapshot?<p role="status">{error||q('正在读取隔离来源…','Reading isolated sources…')}</p>:!snapshot.sources.length?<div className="mirror-research__empty"><p>{q('当前没有可用的有依据比较。你可以继续探索原始资料；NOUS 不会补造变化。','No grounded comparison is available. Your original material remains; NOUS will not invent a change.')}</p><button disabled={busy} onClick={()=>void operation('task054_seed')}>{q('载入合成研究资料','Load synthetic research sources')}</button></div>:<>
      <nav aria-label={q('可检查的比较','Inspect comparisons')} className="mirror-research__nav">{snapshot.scenarios.map(s=><button key={s.id} aria-pressed={selected===s.id} onClick={()=>{setSelected(s.id);setLensId(undefined);setExploring(false);}}>{zh?s.title:scenarioEnglish[s.id]??s.title}</button>)}</nav>
      <div className="mirror-research__sources">{sourceView(earlier,q('过去／先前来源','Earlier source'))}{sourceView(later,q('现在／后续来源','Later source'))}</div>
      <section className="mirror-research__result" aria-live="polite"><small>{q('NOUS 的待审比较，不是用户事实','NOUS proposed comparison, not a user fact')}</small><h3>{q(...kindLabel[result.kind])}</h3><p>{zh?result.why:reasonEnglish[result.why]??result.why}</p><p>{q('仍不知道','Still unknown')}：{result.unknown.map(u=>zh?u:unknownEnglish[u]??u).join(zh?'、':'; ')}</p></section>
      {!exploring?<button disabled={!lenses.length} onClick={()=>setExploring(true)}>{q('从这条观点主动探索哲学视角','Explore philosophical perspectives from this view')}</button>:<section className="mirror-research__philosophy"><button onClick={()=>{setExploring(false);setLensId(undefined);}}>{q('← 返回我的表达','← Return to my words')}</button><p>{q('以下是外部思想工具，不是你的信念或经历证据。','These are external ideas, not your belief or evidence of your experience.')}</p><nav aria-label={q('外部哲学视角','External philosophical lenses')}>{lenses.map(l=><button key={l.id} aria-pressed={lensId===l.id} onClick={()=>setLensId(l.id)}>{zh?l.title:mirrorLensEnglish[l.id]?.title??l.title}</button>)}</nav>{lens&&<article><h3>{zh?lens.title:mirrorLensEnglish[lens.id]?.title??lens.title}</h3><p><strong>{q('你的原话','Your words')}：</strong>{later?.excerpt}</p><p><strong>{q('外部论点','External thesis')}：</strong>{zh?lens.thesis:mirrorLensEnglish[lens.id]?.thesis??lens.thesis}</p><p><strong>{q('论证路径','Reasoning')}：</strong>{zh?lens.argument:mirrorLensEnglish[lens.id]?.argument??lens.argument}</p><p><strong>{q('可能反对','Objection')}：</strong>{zh?lens.objection:mirrorLensEnglish[lens.id]?.objection??lens.objection}</p><p><strong>{q('开放问题','Open question')}：</strong>{zh?lens.question:mirrorLensEnglish[lens.id]?.question??lens.question}</p><a href={lens.url} target="_blank" rel="noopener noreferrer">{q('查看外部原典','Read external source')} · {lens.source}</a></article>}</section>}
      <details className="mirror-research__qa"><summary>{q('隔离 QA：正式来源变更演示','Isolated QA: native source changes')}</summary><p>{q('下列操作只针对当前隔离 schema 14 测试库，使用 NOUS 正式事务。关闭并重新打开页面后仍按当前数据库状态读取。','These operations use NOUS native transactions only in the isolated schema 14 test database. Reopening reads the current database state.')}</p><button disabled={busy} onClick={()=>void operation('task054_change','correct')}>{q('纠正后续来源','Correct later source')}</button><button disabled={busy} onClick={()=>void operation('task054_change','delete')}>{q('删除情境来源','Delete context source')}</button><button disabled={busy} onClick={()=>void operation('task054_change','revoke')}>{q('撤销一项解释','Withdraw an interpretation')}</button><button disabled={busy} onClick={()=>void operation('task054_change','replace')}>{q('替换语义版本','Replace semantic revision')}</button></details>
    </>}
    </details>
  </section>;
}
