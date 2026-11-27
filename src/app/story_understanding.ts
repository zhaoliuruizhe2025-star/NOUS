import { appCognitiveLoop, nativeBetaStore, type BetaRun } from './beta_loop';
import { loadCurrentConnectSources } from './historical_retrieval';
import type { StoryWorkspace } from './story_calibration';
const active=new Set<string>();
export function mayResumeRun(run:BetaRun):boolean {
  return !!run.snapshot && run.snapshot.semantic?.trace.requestSubmitted === false &&
    !run.snapshot.context.controls.some(c=>['STOP_RESPONSE','RECORD_ONLY','NO_ANALYSIS'].includes(c)) &&
    run.state==='FAILED_NON_FATAL' && ['NOT_CONFIGURED','BUSY','INTERRUPTED_RETRY_EXPLICITLY'].includes(run.diagnostic??'');
}
/** Current answers only. One semantic pass per version, no resaving or historical reasoning. */
export async function understandStartingAnswers(workspace:StoryWorkspace,retryFailed=false){
 const history=await nativeBetaStore.load();
 for(const answer of workspace.answers){
  const latest=history.runs.filter(r=>r.sourceId===answer.sourceId).sort((a,b)=>b.updatedAt-a.updatedAt)[0];
  const explicitRetry=retryFailed&&latest?.state==='FAILED_NON_FATAL'&&!latest.snapshot?.context.controls.some(c=>['STOP_RESPONSE','RECORD_ONLY','NO_ANALYSIS'].includes(c));
  if(active.has(answer.sourceId)||(latest&&!mayResumeRun(latest)&&!explicitRetry))continue;
  active.add(answer.sourceId);
  void loadCurrentConnectSources(answer.sourceId).then(async sources=>{
   if(sources.length!==1)return;
   const context = answer.questionKey === 'misunderstood'
     ? 'The user is answering how they DO NOT want others to misunderstand them. A named unwanted label is not an endorsed self-trait. Preserve this question scope even when the answer is a fragment.'
     : answer.questionKey === 'belief' ? 'The user is discussing a belief or view and how it formed or changed. The question alone does not establish endorsement or stability.' : '';
   await appCognitiveLoop.start({source:sources[0],persistence:'saved',candidateCreated:false,selfModelChanged:false},{revision:crypto.randomUUID(),purpose:'record',goal:`Organize only the explicit content of this starting answer. No personality or cross-experience inference. ${context}`,controls:['NO_MORE_QUESTIONS']},true);
  }).finally(()=>active.delete(answer.sourceId)).catch(()=>undefined);
 }
}
export async function resumeWaitingUnderstanding(){
 const history=await nativeBetaStore.load();const latest=new Map<string,BetaRun>();
 for(const run of history.runs)if(run.sourceId&&(!latest.has(run.sourceId)||latest.get(run.sourceId)!.updatedAt<run.updatedAt))latest.set(run.sourceId,run);
 for(const run of latest.values())if(mayResumeRun(run)&&run.snapshot&&!active.has(run.sourceId!)){
  active.add(run.sourceId!);const snapshot=run.snapshot;
  void loadCurrentConnectSources(run.sourceId!).then(async sources=>{
   if(sources.length!==1||sources[0].text!==snapshot.receipt.source.text)return;
   await appCognitiveLoop.start(snapshot.receipt,snapshot.context,true);
  }).finally(()=>active.delete(run.sourceId!)).catch(()=>undefined);
 }
}
