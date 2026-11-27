import { mirrorObservations } from './mind_mirror_synthesis';
import { livingVolume } from './living_volume';
import type { Locale } from '../i18n';
import { currentPropositionVersions, type SelfModelWorkspace } from './self_model';
import { evidenceForCandidate, latestCandidateVersions, type CandidateWorkspace } from './durable_candidate';
import type { StoryWorkspace } from './story_calibration';
import { initialPortraitObservations, portraitObservationText } from './initial_portrait';
import { invoke } from '@tauri-apps/api/core';
import { adaptSemanticWire, type WireV3 } from './semantic_wire_v3';
import type { RawUserTurn } from './raw_user_turn';
import { semanticPortrait, meaningTitle } from './portrait_semantics';
import type { InterpretationReview, ReadingCategory } from './interpretation_review';
export interface LivingMaterial { source: RawUserTurn; wire: WireV3; state?: 'CURRENT' | 'STALE' }
export const loadLivingMaterials = () => invoke<LivingMaterial[]>('load_living_materials');

export type LivingTarget = 'model' | 'understandings' | 'onboarding' | 'saved';
export interface LivingSource { id: string; text: string; role: 'statement' | 'support' | 'contrary' | 'context'; current: boolean }
export interface LivingNode {
  id: string; kind: 'model' | 'review' | 'candidate' | 'accepted' | 'portrait' | 'thought' | 'opinion' | 'belief' | 'unknown';
  review?: InterpretationReview;
  category?: ReadingCategory;
  title: string; statement: string; scope: string; status: string;
  sources: LivingSource[]; unknowns: string[]; time: string; target: LivingTarget;
}
export interface LivingRelation { id: string; from: string; to: string; kind: string; source: string; sourceType: 'authorization' | 'excerpt' | 'composition'; sourceId?: string }
export interface LivingGraph { nodes: LivingNode[]; relations: LivingRelation[] }

/** Read-only projection. Neither visual proximity nor a shared raw source establishes a relation. */
export function livingGraph(portrait: StoryWorkspace | null, model: SelfModelWorkspace | undefined, candidates: CandidateWorkspace | undefined, locale: Locale, materials: LivingMaterial[] = [], exploreValues = false): LivingGraph {
  const zh = locale === 'zh-CN';
  const nodes: LivingNode[] = [];
  const authorizedCandidates = new Set<string>();
  const modelEndpoints = new Map<string,string>();
  for (const v of model ? currentPropositionVersions(model) : []) {
    if (!v.statement || !['ACTIVE', 'REVIEW_REQUIRED'].includes(v.lifecycleStatus)) continue;
    // The native store is the authority. Require its actual authorization receipt, not just a label.
    if (!model?.authorizations.some(a => a.id === v.authorizationId && a.resultingVersionId === v.versionId)) continue;
    v.sourceCandidateRefs.forEach(id => authorizedCandidates.add(id));
    if (v.lifecycleStatus === 'ACTIVE') modelEndpoints.set(v.versionId,`model:${v.entryId}`);
    nodes.push({ id: `model:${v.entryId}`, kind: v.lifecycleStatus === 'ACTIVE' ? 'model' : 'review',
      title: meaningTitle(v.statement,undefined,locale), statement: v.statement, scope: v.scope,
      status: v.lifecycleStatus === 'ACTIVE' ? (zh ? '经你授权 · 可修订' : 'Authorized by you · revisable') : (zh ? '依据有变 · 需要复核' : 'Evidence changed · review needed'),
      sources: v.evidence.filter(e => e.excerpt).map(e => ({ id: e.sourceId, text: e.excerpt!, current: e.valid, role: e.role === 'SUPPORTING' ? 'support' : e.role === 'COUNTEREVIDENCE' ? 'contrary' : 'context' })),
      unknowns: [],
      time: `${v.temporalScope.from} — ${v.temporalScope.through}`, target: 'model' });
  }
  // A discovery can enter the space only while its Mirror evidence chain is current.
  const grounded = new Set(candidates && model ? mirrorObservations(candidates, model)
    .flatMap(o => o.candidate ? [o.candidate.nodeId] : []) : []);
  for (const v of candidates ? latestCandidateVersions(candidates) : []) {
    if (!v.content || v.validity !== 'CURRENT' || !['PENDING', 'ACCEPTED', 'DEFERRED'].includes(v.lifecycle)) continue;
    if (v.content.scope.kind === 'POSSIBLE_CROSS_RECORD_INTERPRETATION' && !grounded.has(v.nodeId)) continue;
    if (authorizedCandidates.has(v.candidateId) || authorizedCandidates.has(v.nodeId)) continue;
    const evidence = evidenceForCandidate(candidates!, v);
    if (!evidence?.entries.length) continue;
    nodes.push({ id: `candidate:${v.candidateId}`, kind: v.lifecycle === 'ACCEPTED' ? 'accepted' : 'candidate',
      title: meaningTitle(v.content.statement,undefined,locale), statement: v.content.statement, scope: v.content.scope.context,
      status: v.lifecycle === 'ACCEPTED' ? (zh ? '你已认可 · 尚未授权加入长期理解' : 'Accepted · not yet authorized for the long-term model') : v.lifecycle === 'DEFERRED' ? (zh ? '你选择稍后再看' : 'Deferred by you') : (zh ? 'NOUS提出 · 尚未确认' : 'Proposed by NOUS · unconfirmed'),
      sources: evidence?.entries.map(e => ({ id: e.source.sourceId, text: e.source.raw.text, current: true, role: e.role === 'SUPPORTING' ? 'support' as const : e.role === 'COUNTEREVIDENCE' ? 'contrary' as const : 'context' as const })) ?? [],
      unknowns: v.content.unknowns, time: new Date(v.createdAt).toLocaleDateString(locale), target: 'understandings' });
  }
  const semanticStartingSources=new Set<string>();
  for(const answer of portrait?.answers??[]){
    const material=materials.find(m=>m.source.id===answer.sourceId&&m.source.text===answer.text);
    if(!material)continue;
    const readings=semanticPortrait(material.source,material.wire,answer.questionKey,locale);
    if(!readings.length)continue;
    // One source-bound starting point per answer keeps the sparse space legible.
    // Favor an explicit change, trade-off or response when several valid excerpts exist.
    const reading=[...readings].sort((a,b)=>
      Number(/变化|从.+到|shift|change|权衡|trade.off|调整|修改|再试|adjust|revis|tried again|其实|actually/iu.test(b.statement))-
      Number(/变化|从.+到|shift|change|权衡|trade.off|调整|修改|再试|adjust|revis|tried again|其实|actually/iu.test(a.statement)))[0];
    semanticStartingSources.add(answer.sourceId);
    nodes.push({id:`portrait:${answer.sourceId}`,kind:'portrait',category:reading.category,title:meaningTitle(answer.text,answer.questionKey,locale),statement:reading.statement,
      scope:'',status:zh?'来自你的首次回答':'From your starting answer',sources:[{id:answer.sourceId,text:answer.text,role:'statement',current:true}],
      unknowns:[],time:zh?`首次回答 · 第${answer.revision}版`:`Starting answer · revision ${answer.revision}`,target:'onboarding'});
  }
  for (const item of portrait ? initialPortraitObservations(portrait).filter(i=>!semanticStartingSources.has(i.sourceId)) : []) {
    const answer = portrait!.answers.find(a => a.sourceId === item.sourceId)!;
    if(nodes.some(n=>n.id===`portrait:${item.sourceId}`))continue;
    nodes.push({ id: `portrait:${item.sourceId}`, kind: 'portrait',
      title: meaningTitle(item.basis.join(' '),item.questionKey,locale),
      statement: portraitObservationText(item, locale), scope: zh ? '仅限这段首次自述；尚未授权为长期理解。' : 'This starting account only; not an authorized long-term understanding.',
      status: `${item.authority === 'USER_EXPLICIT_STATEMENT' ? (zh ? '来自你的原话' : 'From your own words') : (zh ? '根据回答整理 · 可修改' : 'From your answer · revisable')}${answer.revision > 1 ? (zh ? ' · 你已修改' : ' · revised by you') : ''}`,
      sources: [{ id: item.sourceId, text: answer.text, role: 'statement', current: true }],
      unknowns: [],
      time: zh ? `首次回答 · 第${answer.revision}版` : `Starting answer · revision ${answer.revision}`, target: 'onboarding' });
  }
  const ids = new Set(nodes.map(n => n.id));
  const relations: LivingRelation[] = (model?.relations ?? [])
    .filter(r => ids.has(modelEndpoints.get(r.from)??'') && ids.has(modelEndpoints.get(r.to)??'') && r.from !== r.to && model?.authorizations.some(a => a.id === r.authorizationId && a.resultingVersionId === r.to && ['AUTHORIZE','EDIT_AND_AUTHORIZE'].includes(a.action)))
    .map(r => ({ id: `relation:${r.authorizationId}:${r.from}:${r.to}:${r.kind}`, from: modelEndpoints.get(r.from)!, to: modelEndpoints.get(r.to)!, kind: ({COEXISTS_WITH:zh?'不同范围的理解并存':'Coexisting scoped understandings',NARROWS:zh?'范围收窄':'Scope narrowed',SUPERSEDES:zh?'后续修订':'Later revision',CORRECTS:zh?'用户纠正':'User correction',RETIRES:zh?'停止沿用':'Retired'})[r.kind] ?? (zh?'已记录关系':'Recorded relationship'), source: r.authorizationId, sourceType:'authorization' as const }));
  for (const { source, wire, state } of materials) {
    if(semanticStartingSources.has(source.id))continue;
    // Do not accept source-mismatched, ambiguous, third-party or hypothetical material as a self node.
    let ambiguous: string[];
    try { ambiguous = adaptSemanticWire(wire, source, { requireGroundedStop: true, storedProjection: true }).alignmentAmbiguityItemIds; } catch { continue; }
    if (wire.recommendedInteractionAction === 'STOP_OR_LIMIT') continue;
    for (const item of wire.items ?? []) {
      if (item.perspective !== 'user' || item.modality !== 'reported' || ambiguous.includes(item.id) || !['thought','opinion','explicitBelief','interpretation',...(exploreValues?['value']:[])].includes(item.kind)) continue;
      const kind = item.kind === 'explicitBelief' ? 'belief' : item.kind==='interpretation' ? 'unknown' : item.kind==='value' ? 'thought' : item.kind as 'thought' | 'opinion';
      const title = { thought: zh ? '想法' : 'Thought', opinion: zh ? '观点' : 'Viewpoint', belief: zh ? '明确表达的信念' : 'Expressed belief', unknown:zh?'分类尚未确定':'Classification undetermined' }[kind];
      nodes.push({ id: `material:${source.id}:${item.id}`, kind, title: item.meaning.length>36?item.meaning.slice(0,36)+'…':item.meaning, statement: item.meaning,
        status: title+' · '+(state === 'STALE' ? (zh ? '需要重新核对' : 'Needs another look') : (zh ? '来自你的记录' : 'From your record')),
        scope: zh ? '只关于这次表达。' : 'About this expression.',
        sources: [{id:source.id,text:source.text,role:'context',current:state !== 'STALE'}],
        unknowns: [],
        time: (item.temporalScope === 'past' ? (zh?'当时的表达 · ':'Past expression · ') : '') + new Date(source.submittedAtMs).toLocaleDateString(locale), target:'saved' });
    }
    // Retained stale extraction is inspectable, but cannot justify an active line.
    for (const r of state === 'STALE' ? [] : wire.reportedRelations ?? []) {
      const from=`material:${source.id}:${r.fromItemId}`,to=`material:${source.id}:${r.toItemId}`;
      if (source.text.indexOf(r.support.excerpt) === source.text.lastIndexOf(r.support.excerpt) && nodes.some(n=>n.id===from)&&nodes.some(n=>n.id===to)) relations.push({id:`reported:${source.id}:${r.fromItemId}:${r.toItemId}:${r.kind}`,from,to,kind:({reportedChange:zh?'AI识别的变化 · 待核对':'AI-proposed change · unconfirmed',reportedInfluence:zh?'AI识别的影响 · 待核对':'AI-proposed influence · unconfirmed',reportedTension:zh?'AI识别的张力 · 待核对':'AI-proposed tension · unconfirmed'})[r.kind],source:r.support.excerpt,sourceType:'excerpt',sourceId:source.id});
    }
  }
  // Source-to-candidate ancestry is inspectable in the source panel; it is not a new support edge.
  return { nodes, relations: [...new Map(relations.map(r => [r.id, r])).values()] };
}

/** Navigation only; shared prefix-stable irregular volume sampler. */
export function livingPosition(index: number): [number, number, number] {
  const slot=Math.max(0,Math.floor(index));return livingVolume(slot+1)[slot];
}
