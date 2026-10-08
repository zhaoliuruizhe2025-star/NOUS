import type { RetrievedHistory } from './historical_retrieval';
/** User's explicit same-event relationships form equivalence groups, not votes.
 * Cyclic/transitive retellings collapse; existing episode identities remain fixed. */
export function reviewedEpisodeGroups(sources:RetrievedHistory[],choices:Record<string,string>) {
 const parent=new Map(sources.map(s=>[s.source.raw.id,s.source.raw.id]));
 const root=(id:string):string=>{const p=parent.get(id);if(!p)throw Error('SOURCE_NOT_IN_REVIEW');return p===id?id:root(p);};
 for(const [id,target] of Object.entries(choices)){if(!target)continue;const other=target.replace(/^user-episode:/,'');const a=root(id),b=root(other);if(a!==b)parent.set(a,b);}
 const result:Record<string,string>={};
 for(const id of Object.keys(choices).filter(id=>choices[id])) {
  const group=sources.filter(s=>root(s.source.raw.id)===root(id));
  const prior=new Set(group.flatMap(s=>s.source.episodeId?[s.source.episodeId]:[]));
  if(prior.size>1)throw Error('EXISTING_EPISODES_REQUIRE_CORRECTION');
  result[id]=[...prior][0]??`user-episode:${group.map(s=>s.source.raw.id).sort()[0]}`;
 }
 return result;
}
