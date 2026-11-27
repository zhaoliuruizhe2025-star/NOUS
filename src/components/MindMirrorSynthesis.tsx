import {nativeInteraction} from '../app/native_interaction';
import {invoke} from '@tauri-apps/api/core';
import {useEffect,useRef,useState,useSyncExternalStore} from 'react';
import type {Locale} from '../i18n';
import {latestCandidateVersions,nativeCandidateStore,type CandidateWorkspace} from '../app/durable_candidate';
import {nativeSelfModelStore,type SelfModelWorkspace} from '../app/self_model';
import {mirrorCurrentUnderstanding, mirrorObservations, type MirrorEvidence, type MirrorObservation} from '../app/mind_mirror_synthesis';
import './grounded_reflection.css';
import {experienceReviewCopy} from './experience_review_copy';
import {useSpaceDraft} from './SpaceInteraction';
import {MirrorReadingPhilosophy} from './MirrorReadingPhilosophy';
import {interactionBoundary,canPublishPhilosophy} from '../app/interaction_boundary';

type DiscoveryReadiness = { canSearch: boolean; canReviewSources: boolean; limitedToRecent: boolean };

/** Existing CR-v1 review and SM-v1 revision are the only write paths. */
export function MindMirrorSynthesis({locale,sourceId,sourceIds,onReviewSource,onReviewModel,onReviewDiscoverySources,onReviewCandidates}:{locale:Locale;sourceId?:string;sourceIds?:string[];onReviewSource?:(id:string)=>void;onReviewModel?:(versionId?: string)=>void;onReviewDiscoverySources?:()=>void;onReviewCandidates?:()=>void}){
 const zh=locale==='zh-CN',q=(a:string,b:string)=>zh?a:b;
 const roleLabel=(role:string)=>({SUPPORTING:q('支持','Support'),COUNTEREVIDENCE:q('反向依据','Counterevidence'),CONTEXT_DIFFERENCE:q('不同情境','Different context'),TEMPORAL_CHANGE:q('报告的时间差异','Reported time difference'),USER_CORRECTION:q('用户纠正','User correction'),SHARED_EVIDENCE:q('重复或共享来源，不计为独立支持','Duplicate or shared source; not independent support'),NON_INDEPENDENT_SUPPORT:q('支持性记录，未计为独立经历','Supporting record, not counted as an independent experience'),UNKNOWN:q('尚未厘清','Unresolved')} as Record<string,string>)[role]??q('限制性依据','Limiting evidence');
 const limitLabel=(value:string)=>{
  if(value==='DISCOVERY_REQUIRES_SOURCE_REVIEW_BEFORE_DURABLE_AUTHORIZATION')return q('这是本地模型提出的可能解释。认可表达不代表长期授权；仍需核对来源。','This is a possible reading proposed by the local model. Accepting its wording is not durable authorization; source review is still required.');
  if(value==='NON_SUPPORTING_EVIDENCE_PRESENT')return q('存在限制性依据。','Limiting evidence is present.');
  if(value==='EVENT_TIME_INCOMPLETE_STORAGE_TIME_IS_NOT_EVENT_TIME')return q('有些经历时间尚未明确。','Some experience dates are unknown.');
  if(value==='BROADER_CHANGE_VALUE_CAUSAL_REASONING_NOT_IMPLEMENTED')return q('尚不能判断更广泛的变化、价值或原因。','Broader change, values and causes remain untested.');
  if(value.startsWith('ORIGIN_UNKNOWN:'))return q('一条来源的出处尚未厘清。','One source has uncertain origin.');
  if(value.startsWith('COMPARISON_UNKNOWN:'))return q('一组记录之间的关系尚未厘清。','One comparison remains unresolved.');
  if(value.startsWith('EXPERIENCE_IDENTITY_UNKNOWN:'))return q('是否属于独立经历尚未厘清。','Independent episode identity is unresolved.');
  if(value==='EXPLICIT_AUTHORIZED_REVISION_ONLY'||value==='NOT_A_STABLE_IDENTITY_TRAIT')return undefined;
  const description=value.includes(': ')?value.slice(value.indexOf(': ')+2):value;
  return /^[A-Z0-9_]+$/.test(description)?q('仍有尚未厘清的依据。','Some evidence remains unresolved.'):description;
 };
 const [data,setData]=useState<{candidates:CandidateWorkspace;model:SelfModelWorkspace}>();
 const [checking,setChecking]=useState(true);
 const [error,setError]=useState(false),[retry,setRetry]=useState(0),[busy,setBusy]=useState(false);
 const [discovering,setDiscovering]=useState(false),[discoveryStatus,setDiscoveryStatus]=useState('');
 const [readiness,setReadiness]=useState<DiscoveryReadiness | 'UNAVAILABLE'>();
 const boundary=useSyncExternalStore(interactionBoundary.subscribe,interactionBoundary.get,interactionBoundary.get);
 const allowed=canPublishPhilosophy(boundary);
 const global=sourceId===undefined && sourceIds===undefined;
 const requestSequence=useRef(0);
 useEffect(()=>()=>{requestSequence.current++;},[]);
 useEffect(()=>interactionBoundary.subscribe(()=>{requestSequence.current++;setDiscovering(false);setDiscoveryStatus('');}),[]);
 const [correcting,setCorrecting]=useState<string>(),[correction,setCorrection]=useState('');
 useSpaceDraft(!!correcting&&!!correction.trim(),()=>{setCorrecting(undefined);setCorrection('');});
 useEffect(()=>{let live=true,serial=0;
  const refresh=(event?:Event)=>{const ticket=++serial;if(event && event.type!=='focus'){
     requestSequence.current++;setDiscovering(false);setDiscoveryStatus('');
   }if(event?.type!=='focus')setData(undefined);setChecking(true);setError(false);
   void nativeCandidateStore.load().then(async candidates=>({candidates,model:await nativeSelfModelStore.load()})).then(next=>{if(next.candidates.format!=='CR-v1'||next.model.format!=='SM-v1')throw Error('MIRROR_WORKSPACE_CONTRACT');if(live&&ticket===serial){setData(next);setChecking(false);}}).catch(()=>{if(live&&ticket===serial){setData(undefined);setChecking(false);setError(true);}});};
  refresh();for(const event of ['nous-data-changed','nous-semantics-changed','nous-candidate-changed','nous-model-changed','focus'])window.addEventListener(event,refresh);
  return()=>{live=false;for(const event of ['nous-data-changed','nous-semantics-changed','nous-candidate-changed','nous-model-changed','focus'])window.removeEventListener(event,refresh);};
 },[retry]);
 useEffect(() => {
  if (!global || !onReviewDiscoverySources || !allowed) return;
  let serial = 0;
  const refresh = () => {
   const ticket = ++serial;
   setReadiness(undefined);
   void invoke<DiscoveryReadiness>('load_discovery_readiness').then(result => {
    if (ticket === serial) setReadiness(result);
   }).catch(() => { if (ticket === serial) setReadiness('UNAVAILABLE'); });
  };
  refresh();
  const events = ['nous-data-changed','nous-semantics-changed','focus'];
  events.forEach(event => window.addEventListener(event, refresh));
  return () => { serial++; events.forEach(event => window.removeEventListener(event, refresh)); };
 }, [allowed, global, onReviewDiscoverySources, retry]);
 const scope = sourceIds ?? sourceId;
 const current = data && allowed ? mirrorCurrentUnderstanding(data.model, scope) : undefined;
 const observations = data && allowed ? mirrorObservations(data.candidates, data.model, scope) : [];
 const recurring = observations.filter(o => o.discoveryKind === 'RECURRING_THEME' ||
   o.candidate?.content?.scope.kind === 'POSSIBLE_RECURRING_PATTERN');
 const provisional = observations.filter(o => o.candidate && !recurring.includes(o));
 const changes = observations.filter(o => o.kind === 'temporal-revision');
 const pendingReview = data && allowed && (global
  ? latestCandidateVersions(data.candidates).some(v => v.lifecycle === 'PENDING' && v.validity === 'CURRENT')
  : observations.some(o => o.candidate?.lifecycle === 'PENDING'));
 const coverage = readiness === 'UNAVAILABLE' ? undefined : readiness;
 const showDiscovery = allowed && (!global || !onReviewDiscoverySources || coverage?.canSearch || readiness === 'UNAVAILABLE');
 const groups = [
   {label: q('记录中反复出现的主题', 'Recurring themes in your records'), items: recurring},
   {label: q('其他暂定理解', 'Other provisional interpretations'), items: provisional},
   {label: q('有记录依据的变化', 'Documented changes'), items: changes},
 ];
 const scopeLabel = (value: string) => value === 'CONTEXT_OF_SURVIVING_CITED_EXPERIENCES'
   ? q('仍可核对的经历', 'The remaining cited experiences') : value;
 const title = scope === undefined ? q('此刻的自我理解', 'Current self-understanding') : q('与这条记录有关的理解', 'Understanding connected to this record');
 async function discover(){
  if(sourceId===''||!showDiscovery||discovering||checking||!canPublishPhilosophy(interactionBoundary.get()))return;const revision=interactionBoundary.get().revision;const ticket=++requestSequence.current;setDiscovering(true);setDiscoveryStatus('');
  try{const authorization=await nativeInteraction.begin();
   if(ticket!==requestSequence.current||interactionBoundary.get().revision!==revision||!canPublishPhilosophy(interactionBoundary.get()))return;
   const result=await invoke<{status:string;examined:number}>('discover_candidates',{request:{sourceId:sourceId??null,locale,explicitlyRequested:true,ticket:authorization}});
   const isCurrent = ticket === requestSequence.current && interactionBoundary.get().revision === revision
    && canPublishPhilosophy(interactionBoundary.get()) && await nativeInteraction.current(authorization)
    && ticket === requestSequence.current && interactionBoundary.get().revision === revision;
   if(result.status==='CANDIDATE_PROPOSED'){
    window.dispatchEvent(new Event('nous-candidate-changed'));
    window.dispatchEvent(new Event('nous-discovery-published'));
   }
   if (!isCurrent) return;
   const status = result.status;
   setDiscoveryStatus(
    status==='CANDIDATE_PROPOSED' ? q('NOUS 提出了一项暂定理解，等待你核对。','NOUS proposed a provisional interpretation for your review.') :
    status==='UNAVAILABLE' ? q('本地模型暂不可用。你仍可查看和纠正记录。','The local model is unavailable. You can still inspect and correct records.') :
    status==='INSUFFICIENT_EVIDENCE' ? q('这次选取的记录不足以支持新的跨记录理解。','The selected records do not support a new cross-record interpretation.') :
    status==='LOCALE_MISMATCH' ? q('这项理解未通过语言核对，因此未发布。','The interpretation did not pass the language check and was withheld.') :
    status==='GROUNDING_UNCERTAIN' || status==='INVALID_RESULT' ? q('这项理解未通过依据核对，因此未发布。','The interpretation did not pass the evidence check and was withheld.') :
    status==='SCOPE_TOO_LARGE' ? q('这次选取的记录超出了本地模型一次可核对的范围。','The selected records exceeded what the local model can review in one search.') :
    status==='CANCELLED' ? '' :
    q('这次没有发布新的理解。记录可能已变化，或你已经核对过相关依据。','No new interpretation was published. Records may have changed, or the evidence may already have a review.'));
  }catch{if(ticket===requestSequence.current&&interactionBoundary.get().revision===revision&&canPublishPhilosophy(interactionBoundary.get()))setDiscoveryStatus(q('暂时无法核对发现所需的来源。','The sources needed for discovery could not be checked.'));}finally{if(ticket===requestSequence.current)setDiscovering(false);}
 }
 async function review(candidateId:string,version:number,action:'REJECT'|'CORRECT'){
  if(!data||busy||checking||action==='CORRECT'&&!correction.trim())return;
  setBusy(true);setError(false);
  try{await nativeCandidateStore.apply(data.candidates.revision,{type:'review',candidateId,version,action,...(action==='CORRECT'?{details:correction.trim()}:{})});setCorrecting(undefined);setCorrection('');setRetry(n=>n+1);window.dispatchEvent(new Event('nous-candidate-changed'));}
  catch{setError(true);}finally{setBusy(false);}
 }
 function sourceEvidence(e: MirrorEvidence, index: number, forEarlierWording = false) {
  return <div className="reflection__source" key={`${e.sourceId}:${index}`}>
    <small>{e.period && <>{e.period === 'earlier' ? q('较早版本的依据', 'Earlier version’s evidence') : q('较后版本的依据', 'Later version’s evidence')} · </>}
      {roleLabel(e.role)} · {e.date ?? q('经历时间未知','Experience date unknown')} · {e.context === 'SAME_REVIEWED_CONTEXT' ? q('相同的已核对情境','Same reviewed context') : e.context === 'DIFFERENT_CONTEXT' ? q('不同情境','Different context') : e.context === 'UNKNOWN_CONTEXT' ? q('情境未知','Context unknown') : e.context}
    </small>
    {!forEarlierWording && e.role === 'CONTEXT_DIFFERENCE' && <p>{q('这条记录提供了另一种情境。可以与上面的理解并存；记录没有说明其原因。','This record offers another context. It can coexist with the interpretation above; the record does not establish why.')}</p>}
    {!forEarlierWording && e.role === 'COUNTEREVIDENCE' && <p>{q('这条记录可能限制上述理解的适用范围；仍需核对是否属于相同情境与时间。','This record may limit the scope of the interpretation; check whether the context and time match.')}</p>}
    {!forEarlierWording && e.role === 'TEMPORAL_CHANGE' && <p>{q('这条记录提供时间上的比较依据；日期差异本身不能证明看法改变。','This record contributes a comparison over time; different dates alone do not prove a change of view.')}</p>}
    <blockquote>{e.text}</blockquote>
    {onReviewSource && <button onClick={() => onReviewSource(e.sourceId)}>{q('打开原始记录','Open original record')}</button>}
  </div>;
 }
 function renderObservation(o: MirrorObservation) {
  const candidateStatus = o.candidate?.lifecycle === 'ACCEPTED' ? q('已认可表述','Wording accepted') :
    o.candidate?.lifecycle === 'DEFERRED' ? q('稍后再核对','Review deferred') : q('待核对','Pending review');
  return <article key={o.id}>
   <small>{o.candidate ? <>{q('候选理解','Candidate interpretation')} · {candidateStatus}</> : q('根据你授权的修订回看 · 仍可纠正','Reading of your authorized revision · still revisable')}</small>
   <h4>{o.kind==='recurrence'?o.statement:q('这方面的看法可能发生了变化','Your view here may have changed')}</h4>
   {o.kind==='temporal-revision'&&<p>{q('较早：','Earlier: ')}{o.earlier}<br/>{q('较后：','Later: ')}{o.later}</p>}
   {o.discoveryKind&&<p><small>{({RECURRING_THEME:q('可能反复出现的主题','Possible recurring theme'),TEMPORAL_CHANGE:q('可能的时间变化','Possible change over time'),CONTEXTUAL_TENSION:q('不同情境中的取舍','Considerations in different contexts'),CONTRADICTORY_REPORTS:q('可能相互矛盾的陈述','Possibly contradictory reports')} as Record<string,string>)[o.discoveryKind]}</small></p>}
   {o.rationale&&<p>{q('为什么提出：','Why this was proposed: ')}{o.rationale}</p>}
   <p>{q('适用情境','Context')} · {scopeLabel(o.scope)}</p>
   {o.kind==='recurrence'&&<p><small>{o.from&&o.through?q(`支持记录中明确报告的经历时间：${o.from} — ${o.through}`,`Reported experience dates in supporting records: ${o.from} — ${o.through}`):q('经历的先后还不完整；记录时间不能代替经历时间。','The experience sequence is incomplete; capture time cannot fill it in.')}</small></p>}
   {!!o.duplicateCount&&<p><small>{q(`另有 ${o.duplicateCount} 条同一经历的复述，未重复计为独立依据。`,`${o.duplicateCount} retelling(s) of the same episode were not counted as independent support.`)}</small></p>}
   {o.kind==='temporal-revision'&&<p><small>{o.from} → {o.through} · {q('这是记录中的明确修订；不推断改变的原因或是否永久。','This follows an explicit revision. Its cause and lasting reach remain unknown.')}</small></p>}
   {o.evidence.some(e=>e.role!=='SUPPORTING')&&<p>{q('还有不同情境、时间或限制性依据；这不自动构成矛盾。','Other contexts, times, or limiting evidence are present; they do not automatically establish a contradiction.')}</p>}
   {o.discoveryKind==='RECURRING_THEME'&&o.from!==o.through&&<p><small>{q('这些日期显示记录跨越了一段时间，不能单凭先后判断看法发生改变。','These records span time; their order alone does not establish a change of view.')}</small></p>}
   {o.changeBasis&&<div><p>{q('记录中明确表达的变化（仍是暂定理解）：','Explicit change reported in a source (still a provisional reading): ')}{o.changeBasis.date}</p><blockquote>{o.changeBasis.text}</blockquote>{onReviewSource&&<button onClick={()=>onReviewSource(o.changeBasis!.sourceId)}>{q('查看变化依据','Inspect change basis')}</button>}</div>}
   <details><summary>{q('查看依据与原话','Inspect evidence and original words')}</summary>
    {o.evidence.map((e, index) => sourceEvidence(e, index))}
    {!!o.alternatives.length&&<div><h5>{q('其他可能的解释','Other possible explanations')}</h5>{o.alternatives.map((a,i)=><p key={i}>{a}</p>)}</div>}
    {o.limits.some(limit=>!!limitLabel(limit))&&<div><h5>{q('仍未确定','What remains uncertain')}</h5>{o.limits.map((limit,i)=>{const label=limitLabel(limit);return label?<p key={i}>{label}</p>:null;})}</div>}
   </details>
   {o.candidate && <MirrorReadingPhilosophy key={boundary.revision} locale={locale}
     reading={{kind:'candidate',candidateId:o.candidate.candidateId,version:o.candidate.version}} evidence={o.evidence} />}
   {o.candidate&&<details><summary>{q('纠正或拒绝这项理解','Correct or reject this interpretation')}</summary>
    <button disabled={busy||checking} onClick={()=>void review(o.candidate!.candidateId,o.candidate!.version,'REJECT')}>{q('这不符合我的意思','This does not fit')}</button>
    <button disabled={busy||checking} onClick={()=>{setCorrecting(o.id);setCorrection('');}}>{q('说明哪里不准确','Explain what is inaccurate')}</button>
    {correcting===o.id&&<form onSubmit={e=>{e.preventDefault();void review(o.candidate!.candidateId,o.candidate!.version,'CORRECT');}}><label>{q('我的纠正','My correction')}<textarea required maxLength={4000} value={correction} onChange={e=>setCorrection(e.target.value)}/></label><button disabled={busy||checking||!correction.trim()}>{q('保存纠正','Save correction')}</button></form>}
   </details>}
   {o.model&&onReviewModel&&<button onClick={() => onReviewModel(o.model?.versionId)}>{q('查看或纠正长期理解','Review or correct long-term understanding')}</button>}
  </article>;
 }
 return <section className="reflection__comparison mirror-overview" aria-label={title} aria-busy={checking}>
  <h2>{title}</h2>
  {error && <p role="alert">{q('暂时无法核对这些依据。','The evidence could not be checked right now.')} <button onClick={() => setRetry(n => n + 1)}>{q('重试','Retry')}</button></p>}
  {allowed && !data && !error && <p role="status">{q('正在核对来源与修订…','Checking sources and revisions…')}</p>}
  {!allowed && <p role="status">{q('理解暂时暂停。','Understanding is paused for now.')}</p>}
  {pendingReview && onReviewCandidates && <button type="button" disabled={discovering} onClick={onReviewCandidates}>{q('核对待审理解','Review pending interpretations')}</button>}
  {allowed && global && onReviewDiscoverySources && coverage && <>
    {!coverage.canSearch && coverage.canReviewSources && <p>{q('可以先核对几条记录，确认哪些讲的是不同经历。','Review a few records to identify separate experiences for discovery.')}</p>}
    <button type="button" disabled={busy || checking || discovering} onClick={onReviewDiscoverySources}>{experienceReviewCopy[locale].title}</button>
  </>}
  {allowed && global && coverage && !coverage.canSearch && !coverage.canReviewSources && <p>{coverage.limitedToRecent
    ? q('最近的记录中没有足够的不同经历可供比较。','There aren’t enough separate experiences in the recent records this search can compare.')
    : q('目前没有足够的不同经历可供比较。你可以继续记录，以后再回来看看。','There aren’t enough separate experiences available to compare yet. You can keep recording and check back later.')}</p>}
  {allowed && global && onReviewDiscoverySources && readiness === 'UNAVAILABLE' && <p>{q('暂时无法判断有哪些经历可供比较。你可以重试。','NOUS couldn’t check which experiences are available to compare. You can try a search or reopen Mind Mirror.')}</p>}
  {showDiscovery && <div>
    <button type="button" disabled={sourceId === '' || discovering || busy || checking || !!error} onClick={() => void discover()}>{discovering ? q('正在寻找可核对的联系…','Looking for grounded connections…') : q('寻找记录间的联系','Find connections across records')}</button>
    <p><small>{coverage?.limitedToRecent ? q('按需从近期记录中选取最多六条，由本地模型比较。','On request, the local model compares up to six eligible records from recent history.')
      : q('按需使用本地模型，最多比较六条合格记录。','On request, the local model compares up to six eligible records.')}</small></p>
  </div>}
  {allowed && discoveryStatus && <p role="status">{discoveryStatus}</p>}
  {current && <>
    {(scope === undefined || current.entries.length > 0) && <section className="mirror-overview__group">
      <h3>{q('你选择长期保留的理解', 'What you’ve chosen to keep')}</h3>
      {current.entries.length ? <p>{q('这里显示你明确授权的当前版本，适用范围以各条记录为准。','These are the current versions you explicitly authorized, within the context shown for each.')}</p> :
        <p>{q('目前没有已授权且仍可采用的长期理解。','There are no current authorized understandings to show.')}</p>}
      {current.entries.map(({version, evidence, authoredWords, independentEpisodes, hasInvalidEvidence}) => <article key={version.versionId}>
        <small>{authoredWords.length ? q('你亲自写下并授权保留', 'Written and authorized by you') : q('你授权保留 · 限于所列情境', 'Authorized by you · within this context')}</small>
        <h4>{version.statement}</h4>
        <p>{scopeLabel(version.scope)} · {q('适用时段', 'Scope dates')} {version.temporalScope.from} — {version.temporalScope.through}</p>
        <details><summary>{q('查看依据与原话', 'Inspect evidence and original words')}</summary>
          {authoredWords.map((words, index) => <blockquote key={index}>{words}</blockquote>)}
          {authoredWords.length > 0 && <p>{q('这是你对自己的描述，单独保留。它不计作一段独立经历。','Your own description is kept as such. It does not count as an independent experience.')}</p>}
          {independentEpisodes > 0 && <p>{q(`有 ${independentEpisodes} 段独立经历提供支持。`, `Independent supporting experiences: ${independentEpisodes}.`)}</p>}
          {authoredWords.length > 0 && evidence.length > 0 && <p>{q('下列记录和依据角色来自先前的表述。', 'The records below and their evidence roles refer to the earlier wording.')}</p>}
          {evidence.map((e, index) => sourceEvidence(e, index, authoredWords.length > 0))}
          {hasInvalidEvidence && <p>{q('部分旧依据已失效，因此未在这里引用。','Some earlier evidence is no longer current and is omitted here.')}</p>}
        </details>
        {!authoredWords.length && !hasInvalidEvidence && <MirrorReadingPhilosophy key={boundary.revision} locale={locale}
          reading={{kind:'authorized',versionId:version.versionId}} evidence={evidence} />}
        {onReviewModel && <button onClick={() => onReviewModel(version.versionId)}>{q('查看或纠正长期理解','Review or correct long-term understanding')}</button>}
      </article>)}
    </section>}
    {groups.map(({label, items}) => items.length > 0 && <section className="mirror-overview__group" key={label}>
      <h3>{label}</h3>
      {items.some(o => o.candidate) && <p>{q('这些理解仍可核对。认可表述和授权长期保留是两个不同的决定。','These interpretations are open to review. Accepting the wording and authorizing it for long-term use are separate decisions.')}</p>}
      {items.map(renderObservation)}
    </section>)}
    <section className="mirror-overview__group">
      <h3>{q('依据的限度', 'Where the evidence is limited')}</h3>
      {observations.length === 0 ? <p role="status">{scope !== undefined
        ? q('这条记录还没有足够的独立依据形成跨记录理解。你仍可查看原话。','This record does not yet support a cross-record understanding. You can still inspect its original words.')
        : q('记录已保留，目前没有依据充分、仍有效的跨记录理解。','Your records are saved. There is no current cross-record understanding with enough independent support yet.')}</p>
        : <p>{q('每项理解的依据中都可查看已知的不同情境和限制。仅有时间先后不足以判断看法发生了变化。','Open an item’s evidence to see any known differences in context or limits. Dates alone cannot establish a change of view.')}</p>}
      {current.reviewRequired > 0 && <>
        <p>{q(`有 ${current.reviewRequired} 项长期理解需要重新核对，暂未列入当前理解。`, `Long-term understandings needing review: ${current.reviewRequired}. They are excluded from the current overview.`)}</p>
        {onReviewModel && <button onClick={() => onReviewModel()}>{q('查看需要核对的理解', 'Open understandings for review')}</button>}
      </>}
    </section>
  </>}
 </section>;
}
