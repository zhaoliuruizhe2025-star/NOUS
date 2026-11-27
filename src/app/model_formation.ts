import { invoke } from '@tauri-apps/api/core';
import { CandidateReasoningSession } from './candidate_reasoning';
import type { AnalysisFrame, ComparisonReceipt, EvidenceRole } from './candidate_reasoning_contract';
import { foundationPublication, nativeCandidateStore, type CandidateStore } from './durable_candidate';
import type { RetrievedHistory } from './historical_retrieval';
import { adaptSemanticWire } from './semantic_wire_v3';

export interface ModelReviewMaterial { record: RetrievedHistory; provenanceLocked: boolean }
export interface ModelReviewPage { materials: ModelReviewMaterial[]; page: number; hasMore: boolean; coverage: { raw: number; current: number; stale: number; withoutSemantics: number }; automaticInference: false }
export const loadModelReviewMaterials = (page = 0) => invoke<ModelReviewPage>('load_model_review_materials', { page });
export const reviewSourceProvenance = (sourceId: string, episodeId: string) => invoke<void>('review_beta_source_provenance', { sourceId, origin: 'USER_VOLUNTEERED', episodeId });
export function reviewableItems(m: ModelReviewMaterial) {
  const h = m.record;
  if (!h.semantic || m.provenanceLocked) return [];
  try { adaptSemanticWire(h.semantic.wire, h.source.raw); } catch { return []; }
  if (h.semantic.wire.recommendedInteractionAction === 'STOP_OR_LIMIT') return [];
  return (h.semantic.wire.items ?? []).filter(i => i.perspective === 'user' && i.modality === 'reported' && ['reflection', 'thought', 'decision', 'reason', 'explicitBelief', 'opinion', 'value'].includes(i.kind));
}
export function literalReportedDates(m: ModelReviewMaterial): string[] {
  return [...new Set(m.record.source.raw.text.match(/\b\d{4}-\d{2}-\d{2}\b/g) ?? [])].filter(s => {
    const d = new Date(s+'T00:00:00Z'); return Number.isFinite(d.getTime()) && d.toISOString().slice(0,10) === s;
  });
}
export interface FormationSelection { sourceId: string; itemId: string; role: EvidenceRole; sameContext: boolean; rationale: string; reportedDate: string }
export interface FormationReview { currentSourceId: string; scope: string; selections: FormationSelection[]; explicitlyReviewed: boolean }
export function buildReviewedFormation(materials: ModelReviewMaterial[], review: FormationReview) {
  if (!review.explicitlyReviewed || !review.scope.trim() || review.scope.length>2000 || review.selections.length<2 || review.selections.length>4 || new Set(review.selections.map(s=>s.sourceId)).size!==review.selections.length) throw Error('EXPLICIT_BOUNDED_REVIEW_REQUIRED');
  const selected=review.selections.map(s=>{
    const matches=materials.filter(m=>m.record.source.raw.id===s.sourceId);
    if(matches.length!==1)throw Error('SOURCE_UNAVAILABLE');
    const m=matches[0], h=structuredClone(m.record), item=reviewableItems(m).find(i=>i.id===s.itemId);
    if(!item || !(h.source.origin==='USER_VOLUNTEERED' && !!h.source.episodeId && !h.source.elicitedBy || h.source.origin==='USER_CLARIFICATION' && !!h.source.elicitedBy && materials.some(p=>p.record.source.raw.id===h.source.elicitedBy?.sourceId)) || !s.rationale.trim() || s.rationale.length>2000)throw Error('SOURCE_OR_COMPARISON_NOT_READY');
    if(s.reportedDate){
      if(!literalReportedDates(m).includes(s.reportedDate) || h.source.reportedTime && h.source.reportedTime.isoDate!==s.reportedDate)throw Error('REPORTED_DATE_NOT_GROUNDED');
      h.source.reportedTime={isoDate:s.reportedDate,excerpt:s.reportedDate};
    }
    return {h,item,s};
  });
  const anchor=selected.find(x=>x.s.sourceId===review.currentSourceId);
  if(!anchor || anchor.h.semantic?.wire.recommendedInteractionAction!=='NO_QUESTION')throw Error('CURRENT_SOURCE_LIMIT');
  const frame:AnalysisFrame={claim:anchor.item.support.excerpt,context:review.scope.trim(),scope:'POSSIBLE_RECURRING_PATTERN',relevanceItemId:anchor.item.id,goal:review.scope.trim(),explicitlyRequested:true,historyAllowed:true,excludedSourceIds:[]};
  const comparisons:ComparisonReceipt[]=selected.map(({s,item})=>({sourceId:s.sourceId,itemIds:[item.id],role:s.role,aspect:'RESPONSE',reason:s.rationale.trim(),context:s.sameContext?'SAME_REVIEWED_CONTEXT':'DIFFERENT_CONTEXT',reviewedBy:'USER'}));
  return {selected,frame,comparisons};
}
/** User-reviewed source fits use the existing manual CR-v1 route, not an AI relation guess.
 * The exact source-bound claim is retained. Native publication remains the final authority. */
export async function publishReviewedFormation(materials: ModelReviewMaterial[], review: FormationReview, ports: { reload:()=>Promise<ModelReviewMaterial[]>; candidates:CandidateStore } = { reload:async()=>{
  const pages:ModelReviewMaterial[]=[];for(let p=0;p<4;p++){const page=await loadModelReviewMaterials(p);pages.push(...page.materials);if(!page.hasMore)break;}return pages;
},candidates:nativeCandidateStore }) {
  const built=buildReviewedFormation(materials,review);
  const fresh=await ports.reload();
  const dependencies = new Set(built.selected.flatMap(({h})=>[h.source.raw.id, ...(h.source.elicitedBy ? [h.source.elicitedBy.sourceId] : [])]));
  for(const id of dependencies){
    const old=materials.find(m=>m.record.source.raw.id===id), next=fresh.find(m=>m.record.source.raw.id===id);
    if(!old || !next || JSON.stringify(old)!==JSON.stringify(next))throw Error('SOURCE_CHANGED_RELOAD');
  }
  const session=new CandidateReasoningSession();
  for(const {h} of built.selected){
    if(h.source.origin==='USER_CLARIFICATION'&&h.source.elicitedBy){const parent=materials.find(m=>m.record.source.raw.id===h.source.elicitedBy!.sourceId);if(!parent)throw Error('CLARIFICATION_PARENT_UNAVAILABLE');session.registerSource(parent.record.source);}
    session.registerSource(h.source);session.registerSemantic(h.semantic!);
  }
  const result=session.analyze({currentSourceId:review.currentSourceId,selectedHistoryIds:review.selections.filter(s=>s.sourceId!==review.currentSourceId).map(s=>s.sourceId),frame:built.frame,comparisons:built.comparisons});
  if(!result.candidateId)return {result,candidatePersisted:false};
  const doc=await ports.candidates.load();
  await ports.candidates.apply(doc.revision,foundationPublication(session,result.candidateId));
  return {result,candidatePersisted:true};
}
