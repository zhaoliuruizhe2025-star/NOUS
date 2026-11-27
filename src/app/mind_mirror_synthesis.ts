import { evidenceForCandidate, latestCandidateVersions, type CandidateVersion, type CandidateWorkspace } from './durable_candidate';
import { currentPropositionVersions, type PropositionVersion, type SelfModelWorkspace } from './self_model';

/** Read-only projection of existing governed interpretations. No new evidence or model write. */
export interface MirrorEvidence {
  sourceId: string; text: string; episodeId: string; date?: string; context: string; role: string;
  period?: 'earlier' | 'later';
}
export interface MirrorCurrentEntry {
  version: PropositionVersion;
  evidence: MirrorEvidence[];
  authoredWords: string[];
  independentEpisodes: number;
  hasInvalidEvidence: boolean;
}
export interface MirrorObservation {
  id: string; kind: 'recurrence' | 'temporal-revision'; statement: string; scope: string;
  evidence: MirrorEvidence[]; limits: string[]; alternatives: string[]; rationale?: string; discoveryKind?: string; candidate?: CandidateVersion; model?: PropositionVersion;
  changeBasis?: {sourceId:string;text:string;date:string};
  earlier?: string; later?: string; from?: string; through?: string; duplicateCount?: number;
}

function authorized(doc: SelfModelWorkspace, v: PropositionVersion): boolean {
  return !!v.statement && doc.authorizations.some(a => a.id === v.authorizationId && a.resultingVersionId === v.versionId && ['AUTHORIZE','EDIT_AND_AUTHORIZE'].includes(a.action));
}

function modelEvidence(version: PropositionVersion, period?: MirrorEvidence['period']): MirrorEvidence[] {
  const episodes = new Set<string>();
  return version.evidence.flatMap(e => {
    if (!e.valid || !e.excerpt) return [];
    let role = e.role;
    if (role === 'SUPPORTING') {
      if (e.origin !== 'USER_VOLUNTEERED' || !e.episodeId) role = 'NON_INDEPENDENT_SUPPORT';
      else if (episodes.has(e.episodeId)) role = 'SHARED_EVIDENCE';
      else episodes.add(e.episodeId);
    }
    return [{sourceId: e.sourceId, text: e.excerpt, episodeId: e.episodeId,
      date: date(e.reportedDate) ? e.reportedDate : undefined, context: e.context, role, period}];
  });
}

/** Native lifecycle and receipt determine current authority. Own wording is an
 * attributed assertion, even when the older evidence that led to it is stale. */
export function mirrorCurrentUnderstanding(model: SelfModelWorkspace, scope?: string | readonly string[]) {
  const sourceIds = scope === undefined ? undefined : new Set(typeof scope === 'string' ? [scope] : scope);
  const entries: MirrorCurrentEntry[] = [];
  let reviewRequired = 0;
  for (const version of currentPropositionVersions(model)) {
    if (sourceIds && !version.evidence.some(e => e.valid && sourceIds.has(e.sourceId))) continue;
    if (version.lifecycleStatus === 'REVIEW_REQUIRED') reviewRequired++;
    if (version.lifecycleStatus !== 'ACTIVE' || !authorized(model, version)) continue;
    const authoredWords = model.authoredSources.flatMap(source =>
      version.authoredSourceRefs.includes(source.id) && source.origin === 'USER_AUTHORED_SELF_DESCRIPTION' && source.text
        ? [source.text] : []);
    const evidence = modelEvidence(version);
    const independentEpisodes = authoredWords.length ? 0 : evidence.filter(e => e.role === 'SUPPORTING').length;
    if (authoredWords.length === 0 && independentEpisodes < 2) continue;
    entries.push({version, evidence, authoredWords, independentEpisodes, hasInvalidEvidence: version.evidence.some(e => !e.valid)});
  }
  return {entries, reviewRequired};
}
function date(value: string): boolean { const ms=Date.parse(`${value}T00:00:00Z`);return /^\d{4}-\d{2}-\d{2}$/.test(value) && Number.isFinite(ms) && new Date(ms).toISOString().slice(0,10)===value; }

export function mirrorObservations(candidates: CandidateWorkspace, model: SelfModelWorkspace, scope?: string | readonly string[]): MirrorObservation[] {
  const sourceIds = scope === undefined ? undefined : new Set(typeof scope === 'string' ? [scope] : scope);
  const observations: MirrorObservation[] = [];
  for (const v of latestCandidateVersions(candidates)) {
    if (!v.content || v.validity !== 'CURRENT' || !['PENDING','ACCEPTED','DEFERRED'].includes(v.lifecycle) || !['POSSIBLE_RECURRING_PATTERN','POSSIBLE_CROSS_RECORD_INTERPRETATION'].includes(v.content.scope.kind)) continue;
    const set = evidenceForCandidate(candidates,v);
    if (!set || candidates.nodes.find(n => n.id === set.id)?.validity !== 'CURRENT' || candidates.nodes.find(n => n.id === v.content?.reasoningProposalId)?.validity !== 'CURRENT' || set.entries.some(e=>candidates.nodes.find(n=>n.id===e.source.semanticNodeId)?.validity!=='CURRENT')) continue;
    const seen = new Set<string>();
    const evidence: MirrorEvidence[] = [];
    let duplicateCount=0;
    for (const e of set.entries) {
      if (e.role !== 'SUPPORTING' || !e.independentSupportEligible || e.source.origin !== 'USER_VOLUNTEERED' || e.source.elicitedBy || !e.source.episodeId || !e.source.raw.text || candidates.nodes.find(n => n.id === e.source.semanticNodeId)?.validity !== 'CURRENT') continue;
      if (seen.has(e.source.episodeId)) { duplicateCount++; continue; }
      seen.add(e.source.episodeId);
      evidence.push({sourceId:e.source.sourceId,text:e.source.raw.text,episodeId:e.source.episodeId,date:e.source.reportedTime?.isoDate,context:e.context,role:e.role});
    }
    if (evidence.length < 2 || sourceIds && !set.entries.some(e => sourceIds.has(e.source.sourceId))) continue;
    const limiting = set.entries.filter(e => e.role !== 'SUPPORTING' || !e.independentSupportEligible).map(e => ({sourceId:e.source.sourceId,text:e.source.raw.text,episodeId:e.source.episodeId ?? '',date:e.source.reportedTime?.isoDate,context:e.context,role:e.role==='SUPPORTING'?'SHARED_EVIDENCE':e.role}));
    const reason=candidates.nodes.find(n=>n.id===v.content?.reasoningProposalId)?.payload as {alternatives?:string[];discovery?:{rationale:string;kind:string;changeSourceId?:string;changeExcerpt?:string}}|undefined;
    const transition=reason?.discovery?.kind==='TEMPORAL_CHANGE'?evidence.find(e=>e.sourceId===reason.discovery?.changeSourceId):undefined;
    const excerpt=reason?.discovery?.changeExcerpt;
    const changeBasis=transition?.date&&date(transition.date)&&excerpt&&transition.text.includes(excerpt)&&evidence.some(e=>e.date&&date(e.date)&&e.date<transition.date!&&e.episodeId!==transition.episodeId)?{sourceId:transition.sourceId,text:excerpt,date:transition.date}:undefined;
    if(reason?.discovery?.kind==='TEMPORAL_CHANGE'&&!changeBasis)continue;
    const dates=evidence.map(e=>e.date).filter((value):value is string=>!!value&&date(value));
    dates.sort();
    observations.push({changeBasis,rationale:reason?.discovery?.rationale,discoveryKind:reason?.discovery?.kind,id:`candidate:${v.candidateId}:${v.version}`,kind:'recurrence',statement:v.content.statement,scope:v.content.scope.context,evidence:[...evidence,...limiting],limits:[...v.content.unknowns,...(limiting.length?['NON_SUPPORTING_EVIDENCE_PRESENT']:[])],alternatives:reason?.discovery?[]:reason?.alternatives??[],candidate:v,duplicateCount,...(dates.length===evidence.length?{from:dates[0],through:dates[dates.length-1]}:{})});
  }
  for (const later of currentPropositionVersions(model)) {
    if (later.lifecycleStatus !== 'ACTIVE' || later.authoredSourceRefs.length || !authorized(model,later)) continue;
    const relation = model.relations.find(r => r.to === later.versionId && r.kind === 'SUPERSEDES' && model.authorizations.some(a => a.id === r.authorizationId && a.resultingVersionId === later.versionId));
    const earlier = model.versions.find(v => v.versionId === relation?.from);
    if (!earlier || earlier.lifecycleStatus !== 'SUPERSEDED' || earlier.authoredSourceRefs.length || !authorized(model,earlier) || earlier.evidence.some(e=>!e.valid) || later.evidence.some(e=>!e.valid) || !date(earlier.temporalScope.through) || !date(later.temporalScope.from) || earlier.temporalScope.through >= later.temporalScope.from || earlier.scope !== later.scope || earlier.statement === later.statement) continue;
    const earlierEvidence = modelEvidence(earlier, 'earlier'), laterEvidence = modelEvidence(later, 'later');
    const oldEvidence = earlierEvidence.filter(e => e.role === 'SUPPORTING'), newEvidence = laterEvidence.filter(e => e.role === 'SUPPORTING');
    if (oldEvidence.length < 2 || newEvidence.length < 2 || newEvidence.some(e => oldEvidence.some(o => o.episodeId === e.episodeId))) continue;
    const evidence = [...earlierEvidence, ...laterEvidence];
    if (sourceIds && !evidence.some(e => sourceIds.has(e.sourceId))) continue;
    observations.push({id:`revision:${earlier.versionId}:${later.versionId}`,kind:'temporal-revision',statement:later.statement!,scope:later.scope,evidence,limits:['EXPLICIT_AUTHORIZED_REVISION_ONLY','NOT_A_STABLE_IDENTITY_TRAIT'],alternatives:[],model:later,earlier:earlier.statement!,later:later.statement!,from:earlier.temporalScope.through,through:later.temporalScope.from});
  }
  return observations;
}
