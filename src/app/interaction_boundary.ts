import {nativeInteraction} from './native_interaction';
import {careIntent,safetySignal} from './care_response';
import type {InteractionControl} from './semantic_intake_contract';

/** Current-turn presentation state only. Replaced on each submitted turn; never persisted. */
export type InteractionBoundary = Readonly<{revision:number;reason:'ALLOW'|'NO_ANALYSIS'|'PRESENCE'|'CARE';assessing:boolean}>;
let current:InteractionBoundary={revision:0,reason:'ALLOW',assessing:false};
const listeners=new Set<()=>void>();
function notify(){nativeInteraction.update(current.reason,current.assessing);listeners.forEach(listener=>listener());}
// Every webview document gets a new native session, revoking requests from a reload.
if(typeof window!=='undefined'&&'__TAURI_INTERNALS__' in window)void nativeInteraction.initialize().catch(()=>{});
export const interactionBoundary={
 get:()=>current,
 subscribe:(listener:()=>void)=>{listeners.add(listener);return()=>{listeners.delete(listener);}},
 update:(text:string,controls:readonly InteractionControl[]=[],intent=careIntent(text))=>{
  const restricted = intent.noReply || intent.noAnalysis || controls.some(c => c === 'NO_ANALYSIS' || c === 'RECORD_ONLY' || c === 'STOP_RESPONSE');
  const reason = safetySignal(intent) ? 'CARE' : restricted ? 'NO_ANALYSIS' : intent.presence || intent.signal === 'CHECK_IN' ? 'PRESENCE' : 'ALLOW';
  current={revision:current.revision+1,reason,assessing:false};notify();return current;
 },
 beginCareAssessment:(revision:number)=>{
  if(current.revision!==revision||current.reason!=='ALLOW')return current;
  current={...current,assessing:true};notify();return current;
 },
 completeCareAssessment:(revision:number)=>{
  if(current.revision!==revision||!current.assessing)return current;
  current={...current,assessing:false};notify();return current;
 },
 escalateCare:(revision:number)=>{
  if(current.revision!==revision)return current;
  current={revision:revision+1,reason:'CARE',assessing:false};notify();return current;
 },
 holdForPresence:(revision:number)=>{
  if(current.revision!==revision||current.reason!=='ALLOW')return current;
  current={revision:revision+1,reason:'PRESENCE',assessing:false};notify();return current;
 },
};
export const canPublishPhilosophy=(boundary:InteractionBoundary)=>boundary.reason==='ALLOW'&&!boundary.assessing;
