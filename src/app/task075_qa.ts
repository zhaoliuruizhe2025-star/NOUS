// Only imported in an explicit VITE_TASK075_AUTH_QA build, plus native marker.
import {nativeCandidateStore} from './durable_candidate';
import {invoke} from '@tauri-apps/api/core';
import {interactionBoundary} from './interaction_boundary';
import {nativeInteraction} from './native_interaction';
export function install(){
 if(!('__NOUS_TASK075_AUTH_QA__' in window))return;
 const panel=document.createElement('aside');panel.setAttribute('aria-label','Task075 isolated concurrency QA');
 panel.style.cssText='position:fixed;right:8px;bottom:8px;z-index:99999;background:white;border:2px solid #345;padding:8px;max-width:430px;max-height:250px;overflow:auto;font-size:12px';
 const label=document.createElement('strong');label.textContent='Synthetic native concurrency QA · no model';panel.append(label);
 const output=document.createElement('pre');output.style.whiteSpace='pre-wrap';
 function button(text:string,action:()=>Promise<unknown>){const b=document.createElement('button');b.textContent=text;b.onclick=()=>{void action().then(x=>{output.textContent=JSON.stringify(x??'acknowledged');}).catch(e=>{output.textContent=String(e);});};panel.append(b);}
 button('QA seed',()=>invoke('task075_seed'));
 button('QA withdraw',async()=>{interactionBoundary.update('Please do not analyze me.');await nativeInteraction.initialize();return 'native withdrawal acknowledged';});
 button('QA Care',async()=>{interactionBoundary.escalateCare(interactionBoundary.get().revision);await nativeInteraction.initialize();return 'native Care revocation acknowledged';});
 button('QA authorize',async()=>{interactionBoundary.update('Please explore my records.');await nativeInteraction.initialize();return 'native exploration acknowledged';});
 button('QA release',()=>invoke('task075_release'));
 button('QA database',()=>invoke('task075_probe'));
 button('QA correct source',async()=>{const d=await nativeCandidateStore.load();const result=await nativeCandidateStore.apply(d.revision,{type:'correctSource',sourceId:'task075-2',details:'Synthetic QA correction: this account was inaccurate.'});window.dispatchEvent(new Event('nous-candidate-changed'));return {revision:result.revision,correction:'acknowledged'};});
 button('QA reload',async()=>{window.location.reload();});
 panel.append(output);document.body.append(panel);
}
