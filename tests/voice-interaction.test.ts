import { describe, expect, it } from 'vitest';
import { clarificationPresentation, presentVoice, type VoiceAction } from '../src/app/voice_interaction';
import type { ExperimentalIntakeResult } from '../src/app/experimental_semantic_provider';

describe('Task030 presentation-only Voice contract (not semantic/training gold)',()=>{
 for(const locale of ['en','zh-CN'] as const){
  for(const type of ['SAVED_ONLY','NO_VISIBLE_RESPONSE','USER_STOP','RECORD_ONLY','NO_ANALYSIS'] as const)
   it(`${locale}: ${type} is silent`,()=>{expect(presentVoice({type},locale)).toMatchObject({visibility:'NO_VISIBLE_RESPONSE',text:undefined,mutationAuthority:false,evidenceAuthority:false});});
  it(`${locale}: clarification retains exact premise and words`,()=>{const question=locale==='en'?'What finally led you to decline?':'最后让你决定不去的是什么？';expect(presentVoice({type:'CLARIFY',question,validation:'VALID',guard:'ALLOWED'},locale).text).toBe(question);});
  it(`${locale}: candidate retains uncertainty and counterexample verbatim`,()=>{const statement=locale==='en'?'In these situations your tradeoff may differ, but the earlier example points another way.':'这几次经历里，你的权衡可能不同，但早先那次是一个反例。';expect(presentVoice({type:'CANDIDATE_REVIEW',statement},locale).text).toBe(statement);});
  it(`${locale}: failure identifies saved experience, no engine jargon`,()=>{const result=presentVoice({type:'NON_FATAL_FAILURE',experienceSaved:true},locale);expect(result.text).toMatch(locale==='en'?/experience is saved/:/经历已经保存/);expect(result.text).not.toMatch(/JSON|CUDA|validator|FTS|stack/i);});
  it(`${locale}: correction acknowledges committed correction without defending inference`,()=>{const text=presentVoice({type:'CORRECTION_ACCEPTED',transaction:'COMMITTED'},locale).text;expect(text).toMatch(locale==='en'?/rechecking/:/重新检查/);expect(text).not.toMatch(/because|因为|全部修好/);});
  it(`${locale}: philosophy and practical retain approved content, not new reasoning`,()=>{for(const context of ['philosophical','practical'] as const){const text='Approved expression';const r=presentVoice({type:'APPROVED_EXPRESSION',text,context},locale);expect(r.text).toBe(text);expect(r.tone).toBe(context==='practical'?'FUNCTIONAL':'OPEN');expect(r.mutationAuthority).toBe(false);}});
 }
 it('runtime misuse cannot claim uncommitted authorization or unsaved receipt',()=>{for(const action of [{type:'SELF_MODEL_REVISION_AUTHORIZED',transaction:'PENDING'},{type:'CORRECTION_ACCEPTED',transaction:'PENDING'},{type:'ACKNOWLEDGE',experienceSaved:false},{type:'CLARIFY',question:'x',guard:'REJECTED',validation:'VALID'}])expect(presentVoice(action as VoiceAction,'en').visibility).toBe('NO_VISIBLE_RESPONSE');});
 it('question display requires both actual validation and guard, with current stop overriding stale success',()=>{
  const result={semanticUnderstandingAvailable:true,intake:{action:'CLARIFY',question:'Which occasion?'},trace:{validation:{state:'VALID'},guard:{reason:'ALLOWED',evaluated:true}}} as ExperimentalIntakeResult;
  expect(clarificationPresentation(result,['ALLOW_CLARIFICATION'],'en').text).toBe('Which occasion?');
  for(const control of ['RECORD_ONLY','NO_ANALYSIS','NO_MORE_QUESTIONS','STOP_RESPONSE'] as const)expect(clarificationPresentation(result,[control],'en').visibility).toBe('NO_VISIBLE_RESPONSE');
  const invalid={...result,trace:{...result.trace,validation:{state:'INVALID'}}} as ExperimentalIntakeResult;
  expect(clarificationPresentation(invalid,[],'en').visibility).toBe('NO_VISIBLE_RESPONSE');
 });
 it('Voice does not alter, annotate or authorize a revision statement',()=>{const action={type:'SELF_MODEL_REVISION_PROPOSAL',statement:'Possibly, only in this context.'} as const;const before=JSON.stringify(action);const result=presentVoice(action,'en');expect(JSON.stringify(action)).toBe(before);expect(result.text).toBe(action.statement);expect(Object.isFrozen(result)).toBe(true);expect(result.mutationAuthority).toBe(false);expect(result.evidenceAuthority).toBe(false);});
});
