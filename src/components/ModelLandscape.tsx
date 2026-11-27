import { SpaceLayer, useSpaceDraft, useSpaceInteraction } from './SpaceInteraction';
import { invoke } from '@tauri-apps/api/core';
import { useSpaceNavigation } from './ImmersiveSpace';
import { useCallback, useEffect, useMemo, useState } from 'react';
import type { Locale } from '../i18n';
import { nativeSelfModelStore, currentPropositionVersions, type SelfModelOperation, type SelfModelWorkspace } from '../app/self_model';
import { compositionIds, landscapeGraph, synthesisOpportunities } from '../app/model_landscape';
import type { LivingGraph, LivingTarget } from '../app/living_self';
import { mirrorObservations } from '../app/mind_mirror_synthesis';
import { LivingSelfCanvas } from './LivingSelfCanvas';
import { nativeCandidateStore, latestCandidateVersions, type CandidateWorkspace, type CandidateOperation } from '../app/durable_candidate';
import { selfModelProposalEligibility } from '../app/self_model';
import { ModelFormationReview } from './ModelFormationReview';
import { experienceReviewCopy } from './experience_review_copy';
import { ClarificationInbox } from './ClarificationInbox';
import { InterpretationEditor } from './InterpretationEditor';
import { interpretationCopy } from './interpretation_copy';
import type { InterpretationReview } from '../app/interpretation_review';

export function ModelLandscape({ doc, base, locale, onChanged, onOpen, reviews, onReviews, candidates, onCandidatesChanged }: { doc: SelfModelWorkspace; base: LivingGraph; locale: Locale; onChanged: (doc: SelfModelWorkspace) => void; onOpen: (target: LivingTarget) => void; candidates?: CandidateWorkspace; onCandidatesChanged?: (doc: CandidateWorkspace) => void; reviews: InterpretationReview[]; onReviews: (reviews: InterpretationReview[]) => void }) {
  const zh = locale === 'zh-CN';
  const [formation, setFormation] = useState(false), [candidateCorrection, setCandidateCorrection] = useState(false);
  const [mode, setMode] = useState<'overview' | 'materials'>(() => landscapeGraph(doc, base, locale, 'overview', undefined, false).nodes.length ? 'overview' : 'materials');
  const [selected, setSelected] = useState<string>();
  const [expanded, setExpanded] = useState(false);
  const [root, setRoot] = useState<string>();
  const [version, setVersion] = useState<string>();
  const [busy, setBusy] = useState(false), [error, setError] = useState(false);
  const [trialSeedError, setTrialSeedError] = useState(false);
  const [editing, setEditing] = useState(false), [text, setText] = useState('');
  const current = useMemo(() => currentPropositionVersions(doc), [doc]);
  const navigation=useSpaceNavigation(); const {request}=useSpaceInteraction();

  useEffect(()=>{const clear=()=>{setSelected(undefined);};window.addEventListener('nous-space-dismiss',clear);return()=>window.removeEventListener('nous-space-dismiss',clear);},[]);
  useSpaceDraft((editing||candidateCorrection)&&!!text.trim(),()=>{setEditing(false);setCandidateCorrection(false);setText('');});
  const rootEntry = current.find(v => v.entryId === root);
  const viewed = doc.versions.find(v => v.versionId === version) ?? rootEntry;
  const graph = useMemo(() => landscapeGraph(doc, base, locale, mode, viewed, expanded), [doc, base, locale, mode, viewed, expanded]);
  const node = graph.nodes.find(n => n.id === selected);
  const sourceIds = useMemo(() => [...new Set(node?.sources.filter(s => s.current).map(s => s.id))], [node]);
  const readings = useMemo(() => candidates && sourceIds.length
    ? mirrorObservations(candidates, doc, sourceIds) : [], [candidates, doc, sourceIds]);
  const mirrorLabel = [
    readings.some(r => r.kind === 'recurrence') && (zh ? '查看暂定理解' : 'Inspect provisional understanding'),
    readings.some(r => r.kind === 'temporal-revision') && (zh ? '查看已授权的修订' : 'Inspect authorized revision'),
  ].filter(Boolean).join(' · ');
  const anchor = {
    sourceId: sourceIds[0] ?? '',
    sourceIds,
    itemId: node?.id.startsWith(`material:${sourceIds[0]}:`)
      ? node.id.slice(`material:${sourceIds[0]}:`.length) : undefined,
  };
  const activeEntry = doc.versions.find(v => `version:${v.versionId}` === node?.id);
  const proposal = doc.proposals.find(p => `proposal:${p.id}` === node?.id);
  const history = viewed ? doc.versions.filter(v => v.entryId === viewed.entryId) : activeEntry ? doc.versions.filter(v => v.entryId === activeEntry.entryId) : [];
  const opportunities = synthesisOpportunities(doc);
  const candidate = candidates && latestCandidateVersions(candidates).find(v=>`candidate:${v.candidateId}`===node?.id);
  const readyForModel = !!candidate && !!candidates && selfModelProposalEligibility(candidates,candidate);
  const hasModelProposal = !!candidate && doc.proposals.some(p=>p.candidateId===candidate.candidateId&&p.candidateVersion===candidate.version&&p.status!=='INVALIDATED');
  const missingEventTime = candidate?.content && candidate.content.scope.reportedDates.length < candidate.content.scope.selectedSourceIds.length;
  const pendingCorrection = doc.proposals.find(p => p.status === 'PENDING' && p.targetEntryId === activeEntry?.entryId && p.assessment.startsWith('USER_AUTHORED'));
  async function commit(op: SelfModelOperation) {
    if (busy) return; setBusy(true); setError(false);
    try { const next = await nativeSelfModelStore.apply(doc.revision, op); onChanged(next); setEditing(false); setText(''); window.dispatchEvent(new Event('nous-model-changed')); }
    catch { setError(true); }
    finally { setBusy(false); }
  }
  async function reviewCandidate(op: CandidateOperation) {
    if (!candidates || busy) return; setBusy(true); setError(false);
    try { const next = await nativeCandidateStore.apply(candidates.revision, op); onCandidatesChanged?.(next); setCandidateCorrection(false); setText(''); window.dispatchEvent(new Event('nous-candidate-changed')); }
    catch { setError(true); } finally { setBusy(false); }
  }
  const choose = useCallback((id: string) => request(() => {
    setSelected(id); setEditing(false); setCandidateCorrection(false); setText('');
  }), [request]);
  const dismiss = useCallback(() => request(() => { setSelected(undefined); setEditing(false); setCandidateCorrection(false); requestAnimationFrame(() => document.querySelector<HTMLElement>('.model-landscape .living-self__stage')?.focus()); }), [request]);
  const q = (a: string, b: string) => zh ? a : b;
  async function seedTrial() {
    if (busy) return;
    setBusy(true); setTrialSeedError(false);
    try { await invoke('task065_seed'); navigation.close(); window.dispatchEvent(new Event('nous-data-changed')); }
    catch { setTrialSeedError(true); }
    finally { setBusy(false); }
  }
  return <section className="living-self model-landscape" aria-label={q('我的空间', 'My space')} aria-busy={busy}>
    {expanded && <button className="space-breadcrumb" onClick={() => { setExpanded(false); setVersion(undefined); setSelected(undefined); }}>{q('← 返回 NOUS 对我的了解', '← Back to what NOUS knows')}</button>}
    {error && <p role="alert">{q('保存未完成，可能已有内容变化。请重新读取后再试。', 'Save did not complete. Content may have changed; reload before retrying.')}<button onClick={() => window.dispatchEvent(new Event('nous-data-changed'))}>{q('重新读取', 'Reload')}</button></p>}
    {navigation.active && formation && <SpaceLayer locale={locale} title={q('核对这条理解','Review this understanding')} onClose={()=>setFormation(false)} trackDrafts><ModelFormationReview locale={locale} onClose={()=>setFormation(false)} onSaved={()=>window.dispatchEvent(new Event('nous-candidate-changed'))}/></SpaceLayer>}
    <div className={'living-self__body ' + (node ? 'has-focus' : '')}>
      <LivingSelfCanvas nodes={graph.nodes} relations={graph.relations} selected={node?.id} onSelect={choose} onClear={dismiss} immersive toolsOpen={navigation.view==='menu'} onToolsClose={navigation.close} onToolsDismiss={()=>request(()=>{navigation.close();setSelected(undefined);})} toolsExtra={<div className="cosmos-menu-content">
    <nav className="landscape-navigation" aria-label={q('查看内容', 'Explore')}>
      <button aria-pressed={mode === 'overview' && !expanded} onClick={() => { setMode('overview'); setExpanded(false); setVersion(undefined); setSelected(undefined); }}>{q('NOUS 对我的了解', 'What NOUS knows about me')}</button>
      <button onClick={()=>navigation.openReflection(undefined,'mirror')}>Mind Mirror</button>
      <button onClick={()=>navigation.open('discovery-sources')}>{experienceReviewCopy[locale].title}</button>
      <button onClick={() => navigation.open('saved')}>{q('我的记录', 'My records')}</button>
    </nav>
    {mode==='overview'&&!expanded&&!current.some(v=>v.lifecycleStatus==='ACTIVE')&&<p>{q('这里还没有你确认过的长期理解。', 'There is no long-term understanding you have confirmed yet.')}</p>}
    <button onClick={()=>navigation.open('time')}>{q('回看过去的记录','Explore past records')}</button>
    <details><summary>{q('更多选择','More options')}</summary>
      <button aria-pressed={mode === 'materials'} onClick={() => { setMode('materials'); setExpanded(false); setSelected(undefined); }}>{q('记录里的想法', 'Thoughts from my records')}</button>
      <button onClick={()=>navigation.open('understandings')}>{q('待确认的理解','Understandings to review')}</button>
      <button onClick={()=>navigation.open('model')}>{q('我想法的变化','Changes in my thinking')}</button>
      <button disabled={busy} onClick={()=>request(()=>{navigation.close();setFormation(true);})}>{q('回看经历，核对一条理解', 'Review an understanding from my records')}</button>
      {!!opportunities.length&&opportunities.map(refs=><button key={refs.join('|')} disabled={busy} onClick={()=>void commit({type:'proposeSynthesis',componentVersionIds:refs})}>{q('整理一条待确认的理解','Prepare an understanding to review')}</button>)}
    </details>
    {(window as Window & {__NOUS_ISOLATED_QA__?:boolean}).__NOUS_ISOLATED_QA__&&base.nodes.length===0&&<><p>{q('体验示例只保存在隔离测试库。','Trial examples stay in the isolated test database.')}</p><button disabled={busy} onClick={()=>void seedTrial()}>{q('载入体验示例','Load trial examples')}</button>{trialSeedError&&<p role="alert">{q('示例未载入，请确认测试库为空。','Examples could not be loaded. Check that the test database is empty.')}</p>}</>}
  </div>} locale={locale} emptyLabel={q('这里还没有可展示的内容。', 'Nothing to show here yet.')} />
      {navigation.active && node && !navigation.view && !formation && <SpaceLayer locale={locale} title={q('我的记录','My record')} onClose={dismiss} onBack={dismiss} className='living-self__focus node-context'><p className="living-status">{node.review ? ({CONFIRM:interpretationCopy[locale].confirmed,CORRECT:interpretationCopy[locale].corrected,REJECT:interpretationCopy[locale].rejected,RECLASSIFY:interpretationCopy[locale].reclassified})[node.review.action] : node.status}</p><h3>{node.statement}</h3>
        {!!node.sources.length&&<div className="node-original"><h4>{q('我的原话','My words')}</h4>{node.sources.filter((source,index,all)=>all.findIndex(s=>s.id===source.id&&s.text===source.text)===index).slice(0,2).map(s=><blockquote key={s.id+s.text}>{s.text}</blockquote>)}<button onClick={()=>navigation.openSource(node.sources[0].id)}>{q('打开这条记录','Open this record')}</button></div>}
        <div className="node-reflection-entries">
          {!sourceIds.length && <p>{q('目前没有可在 Mind Mirror 核对的有效来源。','No current source is available for Mind Mirror.')}</p>}
          {sourceIds.length > 0 && <button onClick={()=>navigation.openReflection(anchor,'mirror')}><strong>Mind Mirror</strong><span>{mirrorLabel || q('查看相关记录','Explore these records')}</span></button>}
          <button disabled={!sourceIds.length} onClick={()=>navigation.openReflection(anchor,'philosophy')}><strong>{q('哲学探索','Philosophy')}</strong><span>{q('换个角度思考','Consider another angle')}</span></button>
        </div>
        {(node.id.startsWith('portrait:') || node.id.startsWith('material:')) && <InterpretationEditor key={node.id} node={node} history={reviews} locale={locale} onSaved={onReviews}/>}
        <details><summary>{q('关于这条理解', 'About this understanding')}</summary><p>{node.scope}</p><small>{node.time}</small></details>
        {activeEntry && (compositionIds(doc, activeEntry.dependencyRefs).length > 0 || activeEntry.evidence.some(e=>e.excerpt)) && <button onClick={() => { setRoot(activeEntry.entryId); setVersion(activeEntry.versionId); setExpanded(true); setSelected(undefined); }}>{compositionIds(doc,activeEntry.dependencyRefs).length?q('看看它包含哪些想法', 'See what this includes'):q('看看相关原话', 'See related words')} · {compositionIds(doc, activeEntry.dependencyRefs).length||new Set(activeEntry.evidence.filter(e=>e.excerpt).map(e=>e.sourceId)).size}</button>}
        {expanded && <p className="living-note">{q('虚线连接的是相关原话。', 'Dashed lines connect related words.')}</p>}
        {(activeEntry || proposal || candidate) && <details><summary>{q('NOUS 怎么想', 'How NOUS reads this')}</summary><p>{proposal?.assessment==='SYNTHESIS_EXACT_SCOPED_PROPOSITIONS'||activeEntry&&compositionIds(doc,activeEntry.dependencyRefs).length?q('这条理解整理了相近范围的几段记录。', 'This understanding brings together records about a similar situation.'):q('NOUS 根据这些记录提出理解；来源报告和你的审核不是客观证明，其他经历可能不同。', 'NOUS suggests this from these records. Source reports and your review are not objective proof; other experiences may differ.')}</p>{activeEntry?.authoredSourceRefs.length ? <p>{q('这段文字由你修改。', 'You revised these words.')}</p> : null}{(proposal?.unknowns??node.unknowns).map(u => <p key={u}>{u==='EVENT_TIME_INCOMPLETE_STORAGE_TIME_IS_NOT_EVENT_TIME'?q('还不知道事情具体发生在什么时候。', 'The time of the experience is still unknown.'):q('还有些情况没有记清楚。', 'Some details are still unclear.')}</p>)}</details>}
        <details><summary>{q('更多原话', 'More of my words')} · {node.sources.length}</summary>{node.sources.map((s, i) => <div className="living-source" key={`${s.id}:${i}`}><small>{s.role === 'support' ? q('支持来源', 'Supporting source') : q('不同或限制情境', 'Different or limiting context')}{!s.current && q(' · 依据已失效', ' · no longer valid')}</small><blockquote>{s.text}</blockquote></div>)}{activeEntry?.authoredSourceRefs.map(id => <p key={id}>{doc.authoredSources.find(s => s.id === id)?.text}</p>)}</details>
        {proposal && compositionIds(doc,proposal.dependencyRefs).length>0 && <details><summary>{q('它包含的想法', 'Ideas it includes')}</summary>{compositionIds(doc, proposal.dependencyRefs).map(id => {const v=doc.versions.find(x=>x.versionId===id)!;return <div key={id}><p>{v.statement}</p><small>{v.scope} · {v.temporalScope.from} — {v.temporalScope.through}</small></div>;})}</details>}
        {candidate && candidates && <section aria-label={q('确认这条理解', 'Review this understanding')}>
          <p>{q('你可以先确认这句话是否准确，之后再决定是否长期保留。', 'First decide whether these words fit. Keeping them long term is a separate choice.')}</p>
          {['PENDING','DEFERRED'].includes(candidate.lifecycle) && <button disabled={busy} onClick={()=>void reviewCandidate({type:'review',candidateId:candidate.candidateId,version:candidate.version,action:'ACCEPT'})}>{q('这句话基本准确', 'These words are basically right')}</button>}
          {['PENDING','DEFERRED','ACCEPTED'].includes(candidate.lifecycle) && <><button disabled={busy} onClick={()=>void reviewCandidate({type:'review',candidateId:candidate.candidateId,version:candidate.version,action:'REJECT'})}>{q('这不符合我的意思', 'This does not fit')}</button><button disabled={busy} onClick={()=>{setCandidateCorrection(true);setText('');}}>{q('修改这句话', 'Revise these words')}</button></>}
          {candidateCorrection && <form onSubmit={e=>{e.preventDefault();void reviewCandidate({type:'review',candidateId:candidate.candidateId,version:candidate.version,action:'CORRECT',details:text});}}><label>{q('哪里不符合你的意思？', 'What misrepresents your meaning?')}<textarea required maxLength={4000} value={text} onChange={e=>setText(e.target.value)}/></label><button disabled={busy||!text.trim()}>{q('保存我的修改', 'Save my revision')}</button></form>}
          {candidate.lifecycle==='ACCEPTED' && !hasModelProposal && (readyForModel?<button disabled={busy} onClick={()=>void commit({type:'proposeCandidate',candidateId:candidate.candidateId,candidateVersion:candidate.version,revisionType:'ADD'})}>{q('考虑长期保留', 'Consider keeping this long term')}</button>:<p>{missingEventTime?q('这句话已确认，但事情发生的时间还不清楚，暂不能长期保留。', 'You confirmed these words, but the event time is unclear, so they cannot be kept long term yet.'):q('这句话已确认；长期保留还需要更多清楚的依据。', 'You confirmed these words; keeping them long term needs clearer support.')}</p>)}
        </section>}
        {proposal && <div className="self-model__actions"><button disabled={busy} onClick={() => void commit({ type: 'decide', proposalId: proposal.id, proposalVersion: proposal.version, action: 'AUTHORIZE' })}>{proposal.assessment==='SYNTHESIS_EXACT_SCOPED_PROPOSITIONS'?q('授权保留这项综合', 'Authorize this synthesis'):q('授权加入长期理解', 'Authorize long-term understanding')}</button><button disabled={busy} onClick={() => void commit({ type: 'decide', proposalId: proposal.id, proposalVersion: proposal.version, action: 'REJECT_REVISION' })}>{q('拒绝这项方案', 'Reject this proposal')}</button></div>}
        {proposal && <button disabled={busy} onClick={()=>{setEditing(true);setText('');}}>{q('用我的话修改并授权', 'Edit in my words and authorize')}</button>}
        {proposal && editing && <form onSubmit={e=>{e.preventDefault();void commit({type:'decide',proposalId:proposal.id,proposalVersion:proposal.version,action:'EDIT_AND_AUTHORIZE',editedText:text});}}><label>{q('我的修订表述（作为用户自述保留，不算新经历）', 'My wording (retained as my description, not another episode)')}<textarea required maxLength={4000} value={text} onChange={e=>setText(e.target.value)}/></label><button disabled={busy||!text.trim()}>{q('保存我的文字并明确授权', 'Save my wording and explicitly authorize')}</button></form>}
        {activeEntry && current.some(v => v.versionId === activeEntry.versionId) && <button disabled={busy} onClick={() => { setEditing(true); setText(''); }}>{q('纠正这项理解', 'Correct this understanding')}</button>}
        {editing && activeEntry && <form onSubmit={e => { e.preventDefault(); void commit({ type: 'proposeDirect', entryId: activeEntry.entryId, entryVersion: activeEntry.version, revisionType: 'CORRECT', statement: text, scope: activeEntry.scope, temporalScope: activeEntry.temporalScope }); }}><label>{q('用你的话修订这项理解', 'Revise this understanding in your words')}<textarea required maxLength={4000} value={text} onChange={e => setText(e.target.value)} /></label><p>{q('提交纠正会立即暂停旧理解；随后单独授权新版本。原始依据不会被重写。', 'Submitting pauses the old understanding. Authorize the replacement separately. Original evidence stays intact.')}</p><button disabled={busy || !text.trim()}>{q('提交纠正', 'Submit correction')}</button></form>}
        {pendingCorrection && <div><p>{pendingCorrection.statement}</p><button disabled={busy} onClick={() => void commit({ type: 'decide', proposalId: pendingCorrection.id, proposalVersion: pendingCorrection.version, action: 'AUTHORIZE' })}>{q('授权我的修订版本', 'Authorize my revision')}</button></div>}
        {!!history.length && <details><summary>{q('以前的修改', 'Earlier changes')}</summary><p>{q('记录时间不是经历发生时间；版本变化不代表心理变化曲线。', 'Storage time is not event time. Versions are not a psychological change curve.')}</p>{history.map(v => <button key={v.versionId} aria-pressed={viewed?.versionId === v.versionId} onClick={() => { setRoot(v.entryId); setVersion(v.versionId); setExpanded(true); setSelected(`version:${v.versionId}`); }}>v{v.version} · {new Date(v.createdAt).toLocaleDateString(locale)} · {v.lifecycleStatus}</button>)}</details>}
        {graph.relations.some(r => r.from === node.id || r.to === node.id) && <details><summary>{q('和其他想法的联系', 'Connections to other ideas')}</summary>{graph.relations.filter(r=>r.from===node.id||r.to===node.id).map(r=><p key={r.id}>{r.kind} · {graph.nodes.find(n=>n.id===(r.from===node.id?r.to:r.from))?.title}<small>{r.sourceType==='excerpt'?q('原文关系的解读（尚未确认）：', 'Unconfirmed reading of a reported connection: ')+r.source:r.sourceType==='composition'?q('组成引用；不是新增证据', 'Constituent reference; not additional evidence'):q('授权记录', 'Authorization receipt')}</small></p>)}</details>}
        {node.sources[0] && <details key={`clarification:${node.id}`}><summary>{q('这条记录还有问题吗', 'Questions about this record')}</summary><ClarificationInbox locale={locale} sourceOnly={node.sources[0].id} onReview={()=>request(()=>onOpen('understandings'))}/></details>}
        <button onClick={()=>navigation.open('time')}>{q('回看过去的记录','Explore past records')}</button>
        {node.target !== 'model' && !(node.target === 'saved' && node.sources.length) && <button onClick={() => request(()=>onOpen(node.target))}>{q('打开这条记录', 'Open this record')}</button>}
      </SpaceLayer>}
    </div>
  </section>;
}
