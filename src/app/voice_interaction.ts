import type { Locale } from '../i18n';
import type { ExperimentalIntakeResult } from './experimental_semantic_provider';
import type { InteractionControl } from './semantic_intake_contract';

/** Presentation only: no raw/history input, model, persistence or action selection.
 * Content-bearing actions deliberately retain their approved text verbatim.
 * This layer cannot certify natural-language neutrality; Task020 owns that gate. */
export type VoiceAction =
 | {type:'SAVED_ONLY'|'NO_VISIBLE_RESPONSE'|'USER_STOP'|'RECORD_ONLY'|'NO_ANALYSIS'}
 | {type:'ACKNOWLEDGE';experienceSaved:true}
 | {type:'CLARIFY';question:string;validation:'VALID';guard:'ALLOWED'}
 | {type:'CANDIDATE_AVAILABLE'}
 | {type:'CANDIDATE_REVIEW';statement:string}
 | {type:'CORRECTION_ACCEPTED';transaction:'COMMITTED'}
 | {type:'SELF_MODEL_REVISION_PROPOSAL';statement:string}
 | {type:'SELF_MODEL_REVISION_AUTHORIZED';transaction:'COMMITTED'}
 | {type:'NON_FATAL_FAILURE';experienceSaved:true}
 | {type:'APPROVED_EXPRESSION';text:string;context:'practical'|'philosophical'|'reflection'|'care'};
export interface VoicePresentation {
 readonly authority:'PRESENTATION_ONLY'; readonly version:'NOUS-VOICE-ACTION-v1';
 readonly visibility:'VISIBLE'|'NO_VISIBLE_RESPONSE'; readonly action:VoiceAction['type'];
 readonly text?:string; readonly tone:'FUNCTIONAL'|'RESTRAINED'|'OPEN'|'WARM';
 readonly evidenceAuthority:false; readonly mutationAuthority:false;
}
const copy = {
 'zh-CN':{saved:'已保存在本地。',candidate:'NOUS提出了一条待你确认的理解，可以稍后看看。',
 correction:'纠正已保存。依赖旧理解的内容已标记为需要重新检查。',
 authorized:'已按你的授权更新，过去的版本仍可查看。',
 failure:'这段经历已经保存。进一步理解这次没有完成。'},
 en:{saved:'Saved locally.',candidate:'NOUS has an understanding for your review, whenever you want to look.',
 correction:'Your correction is saved. Related understandings have been marked for rechecking.',
 authorized:'Updated with your authorization. Earlier versions are still available.',
 failure:'Your experience is saved. Further understanding did not finish this time.'},
} as const;
export function presentVoice(action:VoiceAction,locale:Locale):VoicePresentation {
 let text:string|undefined,tone:VoicePresentation['tone']='FUNCTIONAL';const c=copy[locale];
 switch(action.type){
  case 'SAVED_ONLY':case 'NO_VISIBLE_RESPONSE':case 'USER_STOP':case 'RECORD_ONLY':case 'NO_ANALYSIS':break;
  case 'ACKNOWLEDGE':if(action.experienceSaved===true)text=c.saved;break;
  case 'CLARIFY':if(action.validation==='VALID'&&action.guard==='ALLOWED'&&action.question.trim())text=action.question;break;
  case 'CANDIDATE_AVAILABLE':text=c.candidate;break;
  case 'CANDIDATE_REVIEW':case 'SELF_MODEL_REVISION_PROPOSAL':text=action.statement;tone='RESTRAINED';break;
  case 'CORRECTION_ACCEPTED':if(action.transaction==='COMMITTED')text=c.correction;break;
  case 'SELF_MODEL_REVISION_AUTHORIZED':if(action.transaction==='COMMITTED')text=c.authorized;break;
  case 'NON_FATAL_FAILURE':if(action.experienceSaved===true)text=c.failure;break;
  case 'APPROVED_EXPRESSION':text=action.text;tone=action.context==='philosophical'?'OPEN':action.context==='care'?'WARM':action.context==='reflection'?'RESTRAINED':'FUNCTIONAL';break;
 }
 return Object.freeze({authority:'PRESENTATION_ONLY',version:'NOUS-VOICE-ACTION-v1',action:action.type,visibility:text?'VISIBLE':'NO_VISIBLE_RESPONSE',text,tone,evidenceAuthority:false,mutationAuthority:false});
}
/** Preserve the exact guarded question. Current user limits override stale display. */
export function clarificationPresentation(result:ExperimentalIntakeResult|undefined,controls:readonly InteractionControl[],locale:Locale):VoicePresentation {
 if(result?.intake.action!=='CLARIFY'||!result.intake.question||!result.semanticUnderstandingAvailable||result.trace.validation.state!=='VALID'||result.trace.guard?.reason!=='ALLOWED'||!result.trace.guard.evaluated||controls.some(c=>['RECORD_ONLY','NO_ANALYSIS','NO_MORE_QUESTIONS','STOP_RESPONSE'].includes(c)))return presentVoice({type:'NO_VISIBLE_RESPONSE'},locale);
 return presentVoice({type:'CLARIFY',question:result.intake.question,validation:'VALID',guard:'ALLOWED'},locale);
}
