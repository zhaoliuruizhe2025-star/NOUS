import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { Locale } from '../i18n';
import { appCognitiveLoop, type BetaRun } from '../app/beta_loop';
import { reviewedEpisodeGroups } from '../app/source_episode_review';
export function SourceProvenanceReview({run,locale}:{run:BetaRun;locale:Locale}) {
 const sources=[run.snapshot?.retrieval?.current,...(run.snapshot?.retrieval?.results??[])].filter(x=>x!==undefined);
 const [groups,setGroups]=useState<Record<string,string>>({}),[busy,setBusy]=useState(false),[status,setStatus]=useState('');
 if(!run.snapshot?.semantic||!sources.some(s=>s.source.origin==='UNKNOWN_ORIGIN'))return null;
 const zh=locale==='zh-CN';
 async function save(){setBusy(true);try{const reviewed=reviewedEpisodeGroups(sources,groups);for(const s of sources.filter(s=>s.source.origin==='UNKNOWN_ORIGIN'&&reviewed[s.source.raw.id]))await invoke('review_beta_source_provenance',{sourceId:s.source.raw.id,origin:'USER_VOLUNTEERED',episodeId:reviewed[s.source.raw.id]});setStatus(zh?'这些说明已保存。':'These details were saved.');void appCognitiveLoop.start(run.snapshot!.receipt,run.snapshot!.context,true,run.snapshot!.semantic);}catch{setStatus(zh?'有些说明尚未确认保存，请刷新后检查。':'Some details may not have saved. Refresh to check.');}finally{setBusy(false);}}
 return <details><summary>{zh?'如果你想继续比较这些经历':'If you want to continue comparing these experiences'}</summary><p>{zh?'如果几条记录讲的是同一件事，请归为同一组。只有你主动讲述、确实不同的事情，才可以分别用于比较。对 NOUS 问题的回答或假设场景不要标为另一段经历；不确定就留空。':'If several records describe the same event, group them together. Only separate events you chose to share can count separately here. Do not mark answers to NOUS questions or hypothetical situations as another event; leave anything uncertain blank.'}</p>
 {sources.filter(s=>s.source.origin==='UNKNOWN_ORIGIN').map(s=><label key={s.source.raw.id}><p>{s.source.raw.text}</p><select value={groups[s.source.raw.id]??''} onChange={e=>setGroups({...groups,[s.source.raw.id]:e.target.value})}><option value="">{zh?'不确定 / 不进行这项确认':'Uncertain / leave unconfirmed'}</option><option value={`user-episode:${s.source.raw.id}`}>{zh?'这是我主动讲述的另一次经历':'A separate experience I volunteered'}</option>{sources.filter(other=>other.source.raw.id!==s.source.raw.id).map(other=><option key={other.source.raw.id} value={`user-episode:${other.source.raw.id}`}>{zh?'和这一条是同一次经历：':'Retelling this same experience: '}{other.source.raw.text.slice(0,100)}</option>)}</select></label>)}
 <button disabled={busy||!Object.values(groups).some(Boolean)} onClick={()=>void save()}>{zh?'保存这些说明，再比较':'Save these details and compare again'}</button><p role="status">{status}</p></details>;
}
