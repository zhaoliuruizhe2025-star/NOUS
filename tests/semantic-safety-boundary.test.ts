import {it,expect} from 'vitest';
import {bundle,experience,frame} from './history-comparison-fixtures';
import {createReasoningProposition} from '../src/app/candidate_reasoning';
import {evaluateHistory} from '../src/app/history_comparison';
import {publishReviewedFormation,type ModelReviewMaterial,type FormationReview} from '../src/app/model_formation';
import fixture from './fixtures/task045-cuda-publication.json';
const limits={historyAllowed:true,excludedSources:[],excludedTopics:[]};
it('identical AI-labelled undecided or actual general decisions cannot auto-promote without USER review',()=>{
 for(const claim of ['去留我现在给不出准话','Both routes remain open','我取消了当次跑步']){
  const a=experience('now',[['event','场地不可用'],['decision',claim]]),b=experience('past',[['event','场地不可用'],['decision',claim]]);const input=bundle(a,[b]);
  const result=evaluateHistory(input,createReasoningProposition(a,frame(input)),limits);
  expect(result.assessments.every(a=>!a.usable&&a.reason==='GENERAL_DECISION_STATUS_REQUIRES_USER_REVIEW')).toBe(true);
 }
});
it('the existing closed whole-excerpt positive rules still support reviewable recurrence',()=>{
 const b=bundle();const result=evaluateHistory(b,createReasoningProposition(b.current!,frame(b)),limits);expect(result.assessments.every(a=>a.usable&&a.role==='SUPPORTING')).toBe(true);
});
it('actual CUDA positive general decisions remain available through explicit existing USER review',async()=>{
 let published=false;const materials=structuredClone(fixture.materials) as ModelReviewMaterial[],review=structuredClone(fixture.review) as FormationReview;
 const out=await publishReviewedFormation(materials,review,{reload:async()=>structuredClone(materials),candidates:{load:async()=>({format:'CR-v1',revision:0,nodes:[],versions:[],reviews:[]}),apply:async()=>{published=true;return {format:'CR-v1',revision:1,nodes:[],versions:[],reviews:[]};}}});
 expect(published).toBe(true);expect(out.candidatePersisted).toBe(true);expect(out.result.selfModelChanged).toBe(false);
});
