// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { PeriodSynthesis } from '../src/components/PeriodSynthesis';

vi.mock('@tauri-apps/api/core',()=>({invoke:vi.fn()}));
(globalThis as {IS_REACT_ACT_ENVIRONMENT?:boolean}).IS_REACT_ACT_ENVIRONMENT=true;
let root:Root,container:HTMLDivElement;
beforeEach(()=>{container=document.createElement('div');document.body.append(container);root=createRoot(container);vi.clearAllMocks();});
afterEach(async()=>{await act(async()=>root.unmount());container.remove()});

it('reviews only existing in-period sources and authorized understanding without writing evidence',async()=>{
 const now=Date.now();
 vi.mocked(invoke).mockImplementation(async(command)=>{
  if(command==='load_raw_user_turns')return [{id:'current',text:'这周我拒绝了额外工作。',submittedAtMs:now-86400000},{id:'old',text:'上个月的经历。',submittedAtMs:now-40*86400000}];
  if(command==='load_candidate_workspace')return {format:'CR-v1',revision:0,nodes:[],versions:[],reviews:[]};
  if(command==='load_self_model_workspace')return {format:'SM-v1',revision:1,proposals:[],versions:[{entryId:'entry',versionId:'version',version:1,statement:'已有的、经授权的理解',scope:'一次工作选择',temporalScope:{from:'2026-10-01',through:'2026-10-07'},epistemicStatus:'TENTATIVE',lifecycleStatus:'ACTIVE',evidence:[{sourceId:'current',origin:'USER_VOLUNTEERED',episodeId:'episode',reportedDate:'2026-10-06',excerpt:'这周我拒绝了额外工作',semanticNodeId:'s',rawNodeId:'r',role:'SUPPORTING',context:'SAME_REVIEWED_CONTEXT',valid:true}],sourceCandidateRefs:[],authorizationId:'auth',createdAt:1,updatedAt:2,supersedes:null,supersededBy:null,relatedEntries:[],dependencyRefs:[],authoredSourceRefs:[]}],authorizations:[{id:'auth',resultingVersionId:'version'}],authoredSources:[],events:[],relations:[]};
  throw Error(`unexpected write or command: ${command}`);
 });
 await act(async()=>root.render(<PeriodSynthesis locale="zh-CN"/>));
 const button=[...container.querySelectorAll('button')].find(item=>item.textContent==='开始回看')!;
 await act(async()=>button.click());
 expect(container.textContent).toContain('1 条已保存经历');
 expect(container.textContent).toContain('已有的、经授权的理解');
 expect(container.textContent).not.toContain('上个月的经历');
 await act(async()=>window.dispatchEvent(new Event('nous-data-changed')));
 expect(container.textContent).not.toContain('已有的、经授权的理解');
 expect(container.textContent).not.toContain('1 条已保存经历');
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual(['load_raw_user_turns','load_candidate_workspace','load_self_model_workspace']);
});
