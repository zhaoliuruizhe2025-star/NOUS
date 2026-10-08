// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { beforeEach,afterEach,expect,it,vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { LivingSelfSpace } from '../src/components/LivingSelfSpace';
import { emptyStoryPreview } from '../src/app/story_calibration';
vi.mock('@tauri-apps/api/core',()=>({invoke:vi.fn()}));
(globalThis as {IS_REACT_ACT_ENVIRONMENT?:boolean}).IS_REACT_ACT_ENVIRONMENT=true;
let root:Root,container:HTMLDivElement;
beforeEach(()=>{container=document.createElement('div');document.body.append(container);root=createRoot(container);vi.mocked(invoke).mockImplementation(async command=>command==='load_living_materials'?[]:command==='load_candidate_workspace'?{format:'CR-v1',revision:0,nodes:[],versions:[],reviews:[]}:{format:'SM-v1',revision:0,proposals:[],versions:[],authorizations:[],authoredSources:[],events:[],relations:[]})});
afterEach(async()=>{await act(async()=>root.unmount());container.remove()});
it('keeps unparsed starting statements out of the graph instead of inventing understanding',async()=>{
 const portrait={...emptyStoryPreview(),status:'COMPLETED' as const,answers:[{questionKey:'decision' as const,sourceId:'raw-1',text:'我选择了留下，原因是家人在这里。',revision:1,supersedesSourceId:null}]};
 await act(async()=>root.render(<LivingSelfSpace locale="zh-CN" portrait={portrait} onOpen={()=>undefined}/>));
 expect(container.querySelectorAll('.living-node')).toHaveLength(0);
 expect(container.querySelectorAll('svg line')).toHaveLength(0);
 expect(container.textContent).toContain('首次回答已保留，尚未整理出可以展示的观察');
 const textButton=[...container.querySelectorAll('button')].find(b=>b.textContent==='文字')!;
 await act(async()=>textButton.click());
 expect(container.querySelectorAll('.living-self__list button')).toHaveLength(0);
});
it('places a source-bound provisional shift in Self without a fabricated edge or authorization',async()=>{
 const portrait={...emptyStoryPreview(),status:'COMPLETED' as const,answers:[{questionKey:'belief' as const,sourceId:'raw-belief',text:'以前我认为努力应该确保成功，现在我相信努力只能降低风险。',revision:1,supersedesSourceId:null}]};
 await act(async()=>root.render(<LivingSelfSpace locale="zh-CN" portrait={portrait} onOpen={()=>undefined}/>));
 expect(container.textContent).toContain('根据回答整理 · 可修改');
 expect(container.textContent).toContain('你描述了看法从');
 expect(container.textContent).toContain('尚未成为长期理解');
 expect([...container.querySelectorAll('details')].find(d=>d.querySelector('summary')?.textContent==='查看原话')?.open).toBe(false);
 expect(container.querySelectorAll('svg line')).toHaveLength(0);
});
