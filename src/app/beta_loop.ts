import { clarificationDiagnostic } from './clarification_decision';
import { nativeHistoryStore } from './historical_retrieval';
import { invoke } from '@tauri-apps/api/core';
import { interpretSavedExperience, type ExperimentalIntakeResult } from './experimental_semantic_provider';
import { connectSavedExperience, correctHistoricalSource, loadCurrentConnectSources, type ConnectReceipt } from './historical_retrieval';
import { submitExperienceEntry, type SavedExperienceEntry } from './experience_entry';
import type { IntakeContext } from './semantic_intake_contract';
import { prepareLocalModel } from './model_profile';
import { nativeCandidateStore, type CandidateStore } from './durable_candidate';

export type PipelineState = 'SAVED' | 'SAVED_ONLY' | 'SEMANTIC_PENDING' | 'SEMANTIC_DONE' | 'CLARIFICATION_REQUIRED' | 'RETRIEVAL_PENDING' | 'COMPARISON_PENDING' | 'REASONING_PENDING' | 'NO_QUESTION' | 'NO_RELEVANT_HISTORY' | 'NO_USABLE_EVIDENCE' | 'NO_CANDIDATE' | 'CANDIDATE_READY' | 'FAILED_NON_FATAL' | 'COMPLETE';
export interface LoopSnapshot {
 receipt: SavedExperienceEntry; context: IntakeContext; semantic?: ExperimentalIntakeResult;
 retrieval?: ConnectReceipt['retrieval']; comparison?: ConnectReceipt['assessment'];
 reasoning?: ConnectReceipt['result']; graph?: unknown; candidatePersisted?: boolean;
 durableCandidateId?: string;
 clarificationDecision?: ReturnType<typeof clarificationDiagnostic>;
 presentation: { experienceSaved: true; semanticUnderstandingAvailable: boolean; candidateAvailable: boolean };
 clarificationResponse?: { origin: 'USER_CLARIFICATION'; question: string; parentSourceId: string; responseSourceId: string };
}
export interface BetaRun { id: string; sourceId: string | null; revision: number; state: PipelineState; updatedAt: number; snapshot: LoopSnapshot | null; diagnostic?: string }
export const complaints = ['NOT_MY_MEANING', 'IRRELEVANT_HISTORY', 'RETRIEVAL_MISS', 'SOURCES_DIFFER', 'GUESSED_REASON', 'LEADING_QUESTION', 'SCOPE_TOO_BROAD', 'UNNECESSARY_ANALYSIS', 'OTHER'] as const;
export type Complaint = typeof complaints[number];
export interface FeedbackRequest { id: string; runId?: string; candidateId?: string; revisionId?: string; category: Complaint; details?: string; effectEvent?: string; selectedSourceId?: string; denyRelation?: boolean }
export interface BetaFeedback extends FeedbackRequest { suspectedLayer: string; resolutionStatus: string; timestamp: number; independentEvidence: false; userText?: string }
export interface BetaWorkspace { format: 'BETA-v1'; authority: 'QUALITY_DIAGNOSTIC_NOT_EVIDENCE'; trainingData: false; runs: BetaRun[]; feedback: BetaFeedback[]; counts?: {total:number;layers:[string,number][];categories:[string,number][];statuses:[string,number][]} }
export interface BetaStore {
 load(): Promise<BetaWorkspace>; recover(): Promise<BetaWorkspace>;
 advance(request: { id: string; sourceId: string; expectedRevision?: number; state: PipelineState; snapshot?: LoopSnapshot; sourceRefs: string[]; diagnostic?: string }): Promise<{ revision: number }>;
 feedback(request: FeedbackRequest): Promise<BetaWorkspace>;
 enabled(value?: boolean): Promise<boolean>; export(full: boolean): Promise<string>;
}
export const nativeBetaStore: BetaStore = {
 load: async () => invoke('load_beta_workspace'), recover: async () => invoke('recover_beta_pipeline'),
 advance: async request => invoke('advance_beta_pipeline', { request }), feedback: async request => invoke('save_beta_feedback', { request }),
 enabled: async enabled => invoke('automatic_understanding', { enabled: enabled ?? null }), export: async full => invoke('export_beta_feedback', { full }),
};
const finalStates: PipelineState[] = ['SAVED_ONLY', 'NO_QUESTION', 'NO_RELEVANT_HISTORY', 'NO_USABLE_EVIDENCE', 'NO_CANDIDATE', 'CANDIDATE_READY', 'FAILED_NON_FATAL', 'COMPLETE'];
export const terminalState = (s: PipelineState) => finalStates.includes(s);
export interface LoopPorts {
 store: BetaStore;
 interpret: typeof interpretSavedExperience;
 connect: typeof connectSavedExperience;
 save: typeof submitExperienceEntry;
 deadlineMs: number;
 prepare?: () => Promise<unknown>;
 record?: typeof nativeHistoryStore.record;
}
/** One app instance owns optional requests; navigation/components never own their lifetime.
 * Shutdown recovery abandons pending work safely, never auto-retries a model generation. */
export class CognitiveLoop {
 private tasks = new Map<string, { controller: AbortController; run: BetaRun }>();
 private listeners = new Set<(run: BetaRun) => void>();
 private semanticTail:Promise<unknown> = Promise.resolve();
 constructor(private ports: LoopPorts = { store: nativeBetaStore, interpret: interpretSavedExperience, connect: connectSavedExperience, save: submitExperienceEntry, deadlineMs: 600000, prepare:prepareLocalModel, record: p => nativeHistoryStore.record(p) }) {}
 subscribe(listener: (run: BetaRun) => void) { this.listeners.add(listener); return () => { this.listeners.delete(listener); }; }
 private emit(run: BetaRun) { for (const l of this.listeners) l(structuredClone(run)); }
 async recover() { return this.ports.store.recover(); }
 cancel(sourceId?: string) { for (const t of this.tasks.values()) if (!sourceId || t.run.sourceId === sourceId || t.run.snapshot?.retrieval?.results.some(h => h.source.raw.id === sourceId)) t.controller.abort(); }
 forgetSource(sourceId:string) { for(const t of this.tasks.values()) {if(t.run.sourceId===sourceId||t.run.snapshot?.retrieval?.results.some(h=>h.source.raw.id===sourceId)||t.run.snapshot?.clarificationResponse?.parentSourceId===sourceId){t.run.snapshot=null;t.controller.abort();}} }
 async start(receipt: SavedExperienceEntry, context: IntakeContext, enabled: boolean, reuse?: ExperimentalIntakeResult, selectionFeedbackId?: string, response?: LoopSnapshot['clarificationResponse']): Promise<BetaRun> {
  // This method has no raw-save operation. Retry is deliberately the same saved receipt.
  if (receipt.persistence !== 'saved' || receipt.selfModelChanged || receipt.candidateCreated) throw Error('COMMITTED_RAW_RECEIPT_REQUIRED');
  this.cancel(receipt.source.id);
  const id = crypto.randomUUID(), controller = new AbortController();
  const run: BetaRun = { id, sourceId: receipt.source.id, revision: -1, state: 'SAVED', updatedAt: Date.now(), snapshot: { receipt: structuredClone(receipt), context: structuredClone(context), clarificationResponse: response, presentation: { experienceSaved: true, semanticUnderstandingAvailable: false, candidateAvailable: false } } };
  const task = { controller, run }; this.tasks.set(id, task);
  const signal = controller.signal;
  let writes=Promise.resolve();
  const checkpoint = (state: PipelineState, diagnostic?: string) => {
   const next=writes.then(async()=>{
   if (signal.aborted && state !== 'FAILED_NON_FATAL') throw Error('CANCELLED');
   const refs = [receipt.source.id, ...(run.snapshot?.retrieval?.results.map(h => h.source.raw.id) ?? []),...(response?.parentSourceId?[response.parentSourceId]:[])];
   const ack = await this.ports.store.advance({ id, sourceId: receipt.source.id, expectedRevision: run.revision < 0 ? undefined : run.revision, state, snapshot: run.snapshot!, sourceRefs: refs, diagnostic });
   run.revision = ack.revision;
   if(signal.aborted&&state!=='FAILED_NON_FATAL')throw Error('CANCELLED_AFTER_WRITE');
   run.state = state; run.diagnostic = diagnostic; run.updatedAt = Date.now(); this.emit(run);
   }); writes=next.catch(()=>undefined); return next;
  };
  let timer: ReturnType<typeof setTimeout> | undefined;
  // Deadline/cancel bound the whole optional chain, including a hung local index query.
  const stopped = new Promise<never>((_, reject) => {
   signal.addEventListener('abort', () => reject(Error('CANCELLED')), { once: true });
   timer = setTimeout(() => { controller.abort(); }, this.ports.deadlineMs);
  });
  const work = async () => {
   await checkpoint('SAVED');
   if (!enabled) { await checkpoint('SAVED_ONLY'); return; }
   await checkpoint('SEMANTIC_PENDING');
   // A single device worker, with queued saves remaining independent of readiness.
   const interpret = async () => {
    if(signal.aborted)throw Error('CANCELLED');
    if(this.ports.prepare)await this.ports.prepare().catch(()=>undefined);
    if(signal.aborted)throw Error('CANCELLED');
    if(typeof document!=='undefined')document.documentElement.dataset.modelBusy='true';
    try{return await this.ports.interpret(receipt, () => context, { signal, loadSources: () => loadCurrentConnectSources(receipt.source.id) });}
    finally{if(typeof document!=='undefined')delete document.documentElement.dataset.modelBusy;}
   };
   const pending = reuse ? Promise.resolve(reuse) : this.semanticTail.then(interpret,interpret);
   this.semanticTail=pending.catch(()=>undefined);
   const semantic = await pending;
   if (signal.aborted) throw Error('CANCELLED');
   run.snapshot!.semantic = structuredClone(semantic); run.snapshot!.clarificationDecision = clarificationDiagnostic(semantic); run.snapshot!.presentation.semanticUnderstandingAvailable = semantic.semanticUnderstandingAvailable;
   if (!semantic.semanticUnderstandingAvailable && semantic.intake.status !== 'LIMITED') { await checkpoint('FAILED_NON_FATAL', semantic.trace.providerStatus); return; }
   await checkpoint('SEMANTIC_DONE');
   if (semantic.intake.action === 'STOP_OR_LIMIT') {
    run.snapshot!.presentation.semanticUnderstandingAvailable = false;
    await checkpoint('SAVED_ONLY');
    return;
   }
   if (semantic.intake.action === 'CLARIFY' && semantic.intake.question) {
    if (semantic.trace.adapted) await this.ports.record?.({sourceId:receipt.source.id,wire:semantic.trace.adapted.interpretation,providerIdentity:semantic.trace.runtimeIdentity??{},authority:'UNCONFIRMED'});
    await checkpoint('CLARIFICATION_REQUIRED'); return; }
   const connected = await this.ports.connect(receipt, semantic, () => context, { signal, selectionFeedbackId, onStage: state => checkpoint(state),onProgress:partial=>{if(!signal.aborted&&run.snapshot){run.snapshot.retrieval=partial.retrieval;run.snapshot.comparison=partial.assessment;}} });
   if (signal.aborted) throw Error('CANCELLED');
   Object.assign(run.snapshot!, { retrieval: connected.retrieval, comparison: connected.assessment, reasoning: connected.result, graph: connected.session?.graph.list(), candidatePersisted: connected.candidatePersisted, durableCandidateId:connected.durableCandidateId });
   run.snapshot!.presentation.candidateAvailable = !!connected.candidatePersisted && !!connected.result.candidateId;
   await checkpoint(connected.diagnostic ? 'FAILED_NON_FATAL' : connected.candidatePersisted ? 'CANDIDATE_READY' : connected.result.outcome === 'NO_RELEVANT_HISTORY' ? 'NO_RELEVANT_HISTORY' : connected.assessment?.outcome === 'NO_USABLE_EVIDENCE' ? 'NO_USABLE_EVIDENCE' : context.purpose === 'record' ? 'NO_QUESTION' : 'NO_CANDIDATE', connected.diagnostic ? 'OPTIONAL_CONNECT_FAILURE' : undefined);
   if(typeof window!=='undefined')window.dispatchEvent(new Event('nous-semantics-changed'));
  };
  try { await Promise.race([work(), stopped]); }
  catch { controller.abort(); if (!terminalState(run.state)) {
   let recoveryTimer:ReturnType<typeof setTimeout>|undefined;
   try { await Promise.race([checkpoint('FAILED_NON_FATAL', 'INTERRUPTED_OR_NON_FATAL_FAILURE'),new Promise<never>((_,reject)=>{recoveryTimer=setTimeout(()=>reject(Error('DIAGNOSTIC_WRITE_TIMEOUT')),2500);})]); }
   catch { run.state = 'FAILED_NON_FATAL'; run.diagnostic = 'LOCAL_DIAGNOSTICS_UNAVAILABLE_RAW_SAVED'; this.emit(run); }
   finally {clearTimeout(recoveryTimer);}
  } }
  finally { clearTimeout(timer); this.tasks.delete(id); }
  return structuredClone(run);
 }
 /** Save the genuine answer as its own raw turn. No agreement/decline is volunteered evidence.
  * A bounded follow-up can interpret that answer; it cannot ask another question. */
 async answer(run: BetaRun, text: string): Promise<BetaRun> {
  if (run.state !== 'CLARIFICATION_REQUIRED' || !run.snapshot?.semantic?.intake.question || !text.trim()) throw Error('NO_ACTIVE_QUESTION');
  const receipt = await this.ports.save(`clarification-answer:${run.id}`, text);
  const context = { ...run.snapshot.context, revision: crypto.randomUUID(), controls: ['NO_MORE_QUESTIONS'] as IntakeContext['controls'] };
  try { await invoke('link_beta_clarification_answer',{runId:run.id,sourceId:receipt.source.id}); }
  catch { return { ...run, state:'FAILED_NON_FATAL', diagnostic:'ANSWER_SAVED_LINK_UNAVAILABLE', snapshot:{ ...run.snapshot, receipt, presentation:{experienceSaved:true,semanticUnderstandingAvailable:false,candidateAvailable:false} } }; }
  if(typeof window!=='undefined')window.dispatchEvent(new Event('nous-questions-changed'));
  const result = await this.start(receipt, context, true,undefined,undefined,{ origin: 'USER_CLARIFICATION', question: run.snapshot.semantic.intake.question, parentSourceId: run.sourceId!, responseSourceId: receipt.source.id });
  // Raw answer is indexed with UNKNOWN_ORIGIN by default, never promoted to a new
  // volunteered episode. Relation is recorded as diagnostic provenance, not evidence.
  // Parent was resolved in the same native transaction as answer provenance.
  return result;
 }
 async closeQuestion(run: BetaRun) { if (run.state !== 'CLARIFICATION_REQUIRED' || !run.sourceId) return; const ack=await this.ports.store.advance({ id: run.id, sourceId: run.sourceId, expectedRevision: run.revision, state: 'COMPLETE', snapshot: run.snapshot ?? undefined, sourceRefs: [run.sourceId], diagnostic:'QUESTION_SKIPPED' }); this.emit({...run,state:'COMPLETE',revision:ack.revision,diagnostic:'QUESTION_SKIPPED'}); if(typeof window!=='undefined')window.dispatchEvent(new Event('nous-questions-changed')); }
}
export const appCognitiveLoop = new CognitiveLoop();

/** Formal correction/relationship denial commits through Task025 first. A failed
 * optional feedback log never reverses a real correction or pretends it succeeded. */
export async function feedbackWithEffect(request: FeedbackRequest, effect: { type: 'correct'; version: number; text: string } | { type: 'dispute'; nodeId: string; text: string } | {type:'sourceCorrect';sourceId:string;text:string} | undefined, store: BetaStore = nativeBetaStore, candidates: CandidateStore = nativeCandidateStore) {
 let effectApplied = false;
 if (effect) {
  if(effect.type==='sourceCorrect') {
   const correction=await correctHistoricalSource(effect.sourceId,effect.text,'INTERPRETATION');
   if(!correction.correctionApplied)return {effectApplied:false,feedbackSaved:false};
   request={...request,effectEvent:`source-correction:${correction.receipt.source.id}`};effectApplied=true;
  }else{
  const doc = await candidates.load();
  const next = await candidates.apply(doc.revision, effect.type === 'correct' ? { type: 'review', candidateId: request.candidateId!, version: effect.version, action: 'CORRECT', details: effect.text } : { type: 'disputeConnection', nodeId: effect.nodeId, details: effect.text });
  request = { ...request, effectEvent: next.reviews[next.reviews.length - 1]?.eventId }; effectApplied = true;
  if(typeof window!=='undefined')window.dispatchEvent(new Event('nous-candidate-changed'));
  }
 }
 try { return { effectApplied, feedbackSaved: true, workspace: await store.feedback(request) }; }
 catch { return { effectApplied, feedbackSaved: false }; }
}
