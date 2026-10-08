import {expect,it} from 'vitest';
import {mayResumeRun} from '../src/app/story_understanding';
import type {BetaRun,LoopSnapshot} from '../src/app/beta_loop';
const run=(diagnostic:string,submitted=false,controls:string[]=[]):BetaRun=>({id:'run',sourceId:'synthetic',revision:1,state:'FAILED_NON_FATAL',updatedAt:1,diagnostic,snapshot:{context:{controls},semantic:{trace:{requestSubmitted:submitted}}} as unknown as LoopSnapshot});
it('only resumes saved work for which no model generation was submitted',()=>{
 for(const diagnostic of ['NOT_CONFIGURED','BUSY','INTERRUPTED_RETRY_EXPLICITLY'])expect(mayResumeRun(run(diagnostic))).toBe(true);
 for(const diagnostic of ['TIMED_OUT','INVALID_RESULT','FAILED','CANCELLED'])expect(mayResumeRun(run(diagnostic))).toBe(false);
 expect(mayResumeRun(run('INTERRUPTED_RETRY_EXPLICITLY',true))).toBe(false);
 const interrupted=run('INTERRUPTED_RETRY_EXPLICITLY');
 delete interrupted.snapshot!.semantic;
 expect(mayResumeRun(interrupted)).toBe(false);
 for(const control of ['STOP_RESPONSE','RECORD_ONLY','NO_ANALYSIS'])expect(mayResumeRun(run('NOT_CONFIGURED',false,[control]))).toBe(false);
 expect(mayResumeRun({...run('NOT_CONFIGURED'),state:'SAVED_ONLY'})).toBe(false);
});
