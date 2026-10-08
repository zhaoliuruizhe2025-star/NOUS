import { expect, it } from 'vitest';
import { understandingStatus } from '../src/components/StructuredCapture';
import type { BetaRun } from '../src/app/beta_loop';
import type { ExperimentalIntakeResult } from '../src/app/experimental_semantic_provider';
const run=(state:BetaRun['state']):BetaRun=>({id:'run',sourceId:'saved',revision:1,state,updatedAt:1,snapshot:null});
const semantic:ExperimentalIntakeResult={experienceSaved:true,semanticUnderstandingAvailable:true,intake:{status:'ASSESSED',action:'NO_QUESTION',reason:'ALLOWED',candidateCreated:false,selfModelChanged:false},trace:{kind:'SEMANTIC_PROPOSAL',authority:'UNCONFIRMED',retention:'SESSION_ONLY',adapterVersion:'SP-APP-v3.1-INTEGRATION',contractVersion:'SP-WIRE-v3',source:{id:'saved',text:'My words',submittedAtMs:1},validation:{state:'VALID'},fallback:false,providerStatus:'READY'}};
it('explains preserved over-context words without blaming model setup',()=>{
 const oversized:ExperimentalIntakeResult={...semantic,semanticUnderstandingAvailable:false,trace:{...semantic.trace,providerStatus:'UNAVAILABLE',validation:{state:'NOT_RUN',reason:'Exact current turn exceeds context budget; no truncation or generation'}}};
 expect(understandingStatus(run('FAILED_NON_FATAL'),oversized,'zh-CN')).toMatch(/完整保存.*长度/);
 expect(understandingStatus(run('FAILED_NON_FATAL'),oversized,'en')).toMatch(/complete words are saved.*length/);
});
it('distinguishes successful understanding without a proposal, failure, review and record-only',()=>{
 for(const locale of ['en','zh-CN'] as const){
  const none=understandingStatus(run('NO_CANDIDATE'),semantic,locale)!;
  expect(none).not.toMatch(/失败|failed/i);expect(none).toMatch(/暂时没有新的理解|no new understanding/);
  expect(understandingStatus({...run('FAILED_NON_FATAL'),diagnostic:'TIMED_OUT'},undefined,locale)).toMatch(/超时|timed out/);
  expect(understandingStatus(run('CANDIDATE_READY'),semantic,locale)).toMatch(/审核|review/);
  expect(understandingStatus(run('SAVED_ONLY'),undefined,locale)).toMatch(/仅记录|record-only/);
  expect(understandingStatus(run('NO_CANDIDATE'),undefined,locale)).not.toMatch(/已识别|was understood/);
 }
});
