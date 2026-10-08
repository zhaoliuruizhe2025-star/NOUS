import { invoke } from '@tauri-apps/api/core';
import type { ProviderSnapshot } from './experimental_semantic_provider';
export interface LocalModelProfile { version:1; runtimePath:string; modelPath:string; backend:'CUDA'|'Metal'; context:4096; automatic:boolean }
export interface LocalModelView { profile?:LocalModelProfile; candidate?:LocalModelProfile; preview:boolean; snapshot:ProviderSnapshot }
export const localModelProfile=async(restore=false)=>invoke<LocalModelView>('local_model_profile',{restore});
export const pickModelFile=(kind:'runtime'|'model')=>invoke<string|null>('pick_local_model_file',{kind});
export const confirmModelProfile=(runtimePath:string,modelPath:string)=>invoke<LocalModelView>('confirm_local_model_profile',{runtimePath,modelPath});
export const setModelAutomatic=(enabled:boolean)=>invoke<void>('set_local_model_automatic',{enabled});
// Only readiness is shared. No user source or inference output is held here.
let preparing:Promise<ProviderSnapshot>|undefined;
export function prepareLocalModel():Promise<ProviderSnapshot>{
  if(!preparing)preparing=invoke<ProviderSnapshot>('prepare_local_model').finally(()=>{preparing=undefined;});
  return preparing;
}
