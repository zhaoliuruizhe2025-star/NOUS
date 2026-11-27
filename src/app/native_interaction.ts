import {invoke} from '@tauri-apps/api/core';
export interface DiscoveryTicket {session:string;sequence:number;request:number}
// Mirror the existing interaction boundary to native; this module does not classify intent.
let sequence=0,reason='ALLOW',assessing=false;
let beginSequence=0;
let latest:DiscoveryTicket|undefined;
let session:Promise<string>|undefined;
let acknowledged:Promise<void>=Promise.resolve();
function send(){
 const sent=sequence,r=reason,a=assessing;
 acknowledged=session!.then(async id=>{const ack=await invoke<number>('sync_interaction_authority',{session:id,sequence:sent,reason:r,assessing:a});if(ack!==sent)throw Error('AUTH_STALE');});
 void acknowledged.catch(()=>{}); // begin/publication observes the failure; no unhandled rejection.
}
export const nativeInteraction={
 update:(next:string,pending:boolean)=>{reason=next;assessing=pending;sequence++;if(session)send();},
 initialize:()=>{if(!session){session=invoke<string>('open_interaction_session');sequence++;send();}return acknowledged;},
 begin:async(purpose:'discovery'|'philosophy'='discovery'):Promise<DiscoveryTicket>=>{
  const generation=++beginSequence;latest=undefined;
  await nativeInteraction.initialize();const sent=sequence;await acknowledged;
  if(sent!==sequence||reason!=='ALLOW'||assessing)throw Error('DISCOVERY_NOT_AUTHORIZED');
  const ticket=await invoke<DiscoveryTicket>(purpose==='philosophy'?'begin_optional_philosophy':'begin_optional_discovery',{session:await session!,sequence:sent});
  if(generation!==beginSequence||sent!==sequence||ticket.sequence!==sent||ticket.session!==await session!||!Number.isSafeInteger(ticket.request))throw Error('AUTH_STALE');latest=ticket;return ticket;
 },
 cancelPhilosophy:(ticket:DiscoveryTicket)=>{
  if(latest===ticket)latest=undefined;
  void invoke('cancel_optional_philosophy',{ticket}).catch(()=>{});
 },
 current:async(ticket:DiscoveryTicket)=>{try{await acknowledged;return latest===ticket&&ticket.sequence===sequence&&reason==='ALLOW'&&!assessing;}catch{return false;}},
};

// Capture this document's token at dispatch. Await only the session itself.
export function invokeSourceWrite<T>(command: string, args?: Record<string, unknown>) {
 const active = session;
 return active ? active.then(dataSession => invoke<T>(command, {...args, dataSession})) : invoke<T>(command, args);
}

export async function clearLocalSelfModel() {
 if (!session) void nativeInteraction.initialize().catch(() => {});
 await invokeSourceWrite<void>('clear_local_self_model', {confirmed: true});
}
