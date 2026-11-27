import { currentPropositionVersions, type PropositionVersion, type SelfModelWorkspace } from './self_model';
import type { LivingGraph, LivingNode } from './living_self';
import type { Locale } from '../i18n';

export function compositionIds(doc: SelfModelWorkspace, refs: string[]): string[] {
  return refs.filter(id => doc.versions.some(v => v.versionId === id));
}
function eligible(doc: SelfModelWorkspace, v: PropositionVersion) {
  return v.lifecycleStatus === 'ACTIVE' && !!v.statement && !v.authoredSourceRefs.length
    && !compositionIds(doc, v.dependencyRefs).length && v.evidence.every(e => e.valid && e.role === 'SUPPORTING')
    && new Set(v.evidence.filter(e => e.origin === 'USER_VOLUNTEERED').map(e => e.episodeId)).size >= 2
    && doc.authorizations.some(a => a.id === v.authorizationId && a.resultingVersionId === v.versionId);
}
/** Exact claim + exact scope, overlapping reported periods. This never calls the failed pair model. */
export function synthesisOpportunities(doc: SelfModelWorkspace): string[][] {
  const groups = new Map<string, PropositionVersion[]>();
  for (const v of currentPropositionVersions(doc).filter(v => eligible(doc, v))) {
    const key = JSON.stringify([v.statement, v.scope]);
    const group = groups.get(key) ?? []; group.push(v); groups.set(key, group);
  }
  const opportunities: string[][] = [];
  for (const vs of groups.values()) {
    const refs = vs.slice(0, 6).map(v => v.versionId);
    if (refs.length < 2 || vs.slice(0, 6).map(v => v.temporalScope.from).sort().reverse()[0] > vs.slice(0, 6).map(v => v.temporalScope.through).sort()[0]) continue;
    if (doc.proposals.some(p => p.assessment === 'SYNTHESIS_EXACT_SCOPED_PROPOSITIONS' && JSON.stringify(compositionIds(doc, p.dependencyRefs).sort()) === JSON.stringify([...refs].sort()))) continue;
    opportunities.push(refs);
    if (opportunities.length === 3) break;
  }
  return opportunities;
}
export function modelVersionNode(v: PropositionVersion, locale: Locale): LivingNode {
  const zh = locale === 'zh-CN';
  return { id: `version:${v.versionId}`, kind: v.lifecycleStatus === 'ACTIVE' ? 'model' : 'review', title: v.statement?.slice(0, 42) ?? (zh ? '内容已移除' : 'Content removed'),
    statement: v.statement ?? '', scope: v.scope, status: `${v.lifecycleStatus === 'ACTIVE' ? (zh ? '经你授权' : 'Authorized') : v.lifecycleStatus === 'REVIEW_REQUIRED' ? (zh ? '依据有变 · 需要复核' : 'Evidence changed · review required') : (zh ? '历史版本 · 不作为当前依据' : 'Historical · not current evidence')}`,
    sources: v.evidence.filter(e => e.excerpt).map(e => ({ id: e.sourceId, text: e.excerpt!, role: e.role === 'SUPPORTING' ? 'support' : e.role === 'COUNTEREVIDENCE' ? 'contrary' : 'context', current: e.valid })),
    unknowns: [], time: `${v.temporalScope.from} — ${v.temporalScope.through}`, target: 'model' };
}
/** Containment is navigational, not a support/causal assertion. No fabricated edges. */
export function landscapeGraph(doc: SelfModelWorkspace, base: LivingGraph, locale: Locale, mode: 'overview' | 'materials', entry?: PropositionVersion, expanded = false): LivingGraph {
  if (mode === 'materials') return base;
  if (entry && expanded) {
    const members = compositionIds(doc, entry.dependencyRefs).map(id => doc.versions.find(v => v.versionId === id)!).filter(v => v.statement);
    if (!members.length) {
      const seen = new Set<string>();
      const sources: LivingNode[] = entry.evidence.filter(e => e.excerpt && !seen.has(e.sourceId) && !!seen.add(e.sourceId)).map(e => ({
        id:`evidence:${entry.versionId}:${e.sourceId}`,kind:'unknown',title:locale==='zh-CN'?'原始依据摘录':'Original evidence excerpt',statement:e.excerpt!,scope:e.context,
        status:e.valid?(locale==='zh-CN'?'来源记录 · 不是新命题':'Source record · not a new proposition'):(locale==='zh-CN'?'来源依据已失效':'Source evidence invalidated'),
        sources:[{id:e.sourceId,text:e.excerpt!,current:e.valid,role:'context'}],unknowns:[],time:e.reportedDate,target:'saved'
      }));
      return {nodes:[modelVersionNode(entry,locale),...sources],relations:sources.map(n=>({id:`basis:${entry.versionId}:${n.id}`,from:`version:${entry.versionId}`,to:n.id,kind:locale==='zh-CN'?'已记录来源引用':'Recorded source reference',source:entry.authorizationId,sourceType:'composition' as const}))};
    }
    return { nodes: [modelVersionNode(entry, locale), ...members.map(v => modelVersionNode(v, locale))], relations: members.map(v => ({id:`composition:${entry.versionId}:${v.versionId}`,from:`version:${entry.versionId}`,to:`version:${v.versionId}`,kind:locale==='zh-CN'?'组成命题 · 不是新增证据':'Constituent · not additional evidence',source:entry.authorizationId,sourceType:'composition' as const})) };
  }
  const current = currentPropositionVersions(doc).filter(v => doc.authorizations.some(a => a.id === v.authorizationId && a.resultingVersionId === v.versionId) && v.statement && ['ACTIVE', 'REVIEW_REQUIRED'].includes(v.lifecycleStatus));
  const composites = current.filter(v => compositionIds(doc, v.dependencyRefs).length);
  const contained = new Set(composites.filter(v => v.lifecycleStatus === 'ACTIVE').flatMap(v => compositionIds(doc, v.dependencyRefs)));
  const nodes = current.filter(v => !contained.has(v.versionId)).map(v => modelVersionNode(v, locale));
  const zh = locale === 'zh-CN';
  for (const p of doc.proposals.filter(p => p.status === 'PENDING')) {
    nodes.push({ id: `proposal:${p.id}`, kind: 'candidate', title: p.statement?.slice(0, 42) ?? '', statement: p.statement ?? '', scope: p.scope,
      status: p.assessment === 'SYNTHESIS_EXACT_SCOPED_PROPOSITIONS' ? (zh ? '综合候选 · 尚未授权' : 'Synthesis proposal · not authorized') : (zh ? '长期理解方案 · 尚未授权' : 'Long-term proposal · not authorized'), sources: p.evidence.filter(e => e.excerpt).map(e => ({ id: e.sourceId, text: e.excerpt!, current: e.valid, role: 'support' })), unknowns: p.unknowns,
      time: `${p.temporalScope.from} — ${p.temporalScope.through}`, target: 'model' });
  }
  for (const n of base.nodes.filter(n => n.id.startsWith('candidate:'))) if (!nodes.some(x=>x.id===n.id)) nodes.push({...n,title:n.statement.length>42?n.statement.slice(0,42)+'…':n.statement});
  const visible = new Set(nodes.map(n => n.id));
  const endpoints = new Map(current.map(v => [`model:${v.entryId}`, `version:${v.versionId}`]));
  const relations = base.relations.flatMap(r => {
    const from = endpoints.get(r.from), to = endpoints.get(r.to);
    return r.sourceType === 'authorization' && from && to && visible.has(from) && visible.has(to)
      ? [{...r, from, to}] : [];
  });
  return { nodes, relations };
}
