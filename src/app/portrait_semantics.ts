import type { WireV3 } from './semantic_wire_v3';
import { adaptSemanticWire } from './semantic_wire_v3';
import type { RawUserTurn } from './raw_user_turn';
import type { StoryKey } from './story_calibration';
import type { Locale } from '../i18n';
export interface SemanticPortrait { id:string; title:string; statement:string; excerpts:string[]; category?:'belief'|'opinion'|'thought' }
export function meaningTitle(text:string,key:StoryKey|undefined,locale:Locale):string{
 const zh=locale==='zh-CN';
 // Topics name explicit subject matter, never latent traits or psychological importance.
 if(/努力|effort/iu.test(text)&&/风险|结果|risk|outcome/iu.test(text))return zh?'努力与风险':'Effort and risk';
 if(/时间|time/iu.test(text)&&/家人|家庭|family/iu.test(text))return zh?'留给家人的时间':'Time for family';
 const titles={decision:zh?'重要决定中的权衡':'A meaningful trade-off',uncertainty:zh?'面对意外时的应对':'Responding to a surprise',belief:zh?'逐渐形成的看法':'A view taking shape',misunderstood:zh?'我希望被怎样理解':'How I want to be understood'};
 return key?titles[key]:(zh?'我表达过的看法':'A view I expressed');
}
/** Organizes a validated current-answer extraction. No cross-source inference or durable belief. */
export function semanticPortrait(source:RawUserTurn,wire:WireV3,key:StoryKey,locale:Locale):SemanticPortrait[]{
 let ambiguous:string[];try{ambiguous=adaptSemanticWire(wire,source,{requireGroundedStop:true,storedProjection:true}).alignmentAmbiguityItemIds;}catch{return []}
 if(wire.recommendedInteractionAction==='STOP_OR_LIMIT')return [];
 // This prompt asks about a misreading to avoid, never an endorsed trait.
 // Keep the intact answer rather than selecting a detached negative label.
 if(key==='misunderstood' && (wire.items?.length ?? 0)>0) return [{id:'misunderstood-context',title:meaningTitle(source.text,key,locale),statement:locale==='zh-CN'?`关于不希望被怎样误解，你写下了：「${source.text}」`:`Asked how you do not want to be misunderstood, you wrote: “${source.text}”`,excerpts:[source.text]}];
 const eligible=(wire.items??[]).filter(i=>i.perspective==='user'&&i.modality==='reported'&&!ambiguous.includes(i.id)&&['thought','opinion','explicitBelief','decision','reason','selfDescription','reflection'].includes(i.kind));
 const used=new Set<string>(), output:SemanticPortrait[]=[];const zh=locale==='zh-CN';
 const past=eligible.find(i=>i.temporalScope==='past'&&/努力|effort/iu.test(i.support.excerpt));
 const current=eligible.find(i=>i.temporalScope==='current'&&/努力|effort/iu.test(i.support.excerpt));
 // This narrowly named change is explicitly present in the source, not inferred from dates.
 if(past&&current&&/以前|过去|used to|earlier/iu.test(past.support.excerpt)&&/后来|现在|now/iu.test(current.support.excerpt)&&/保证|确保|guarantee/iu.test(past.support.excerpt)&&!/不|不能|并非|not|never/iu.test(past.support.excerpt)&&/降低风险|减少风险|reduce.{0,10}risk/iu.test(current.support.excerpt)&&source.text.indexOf(past.support.excerpt)<=source.text.indexOf(current.support.excerpt)){
  used.add(past.id);used.add(current.id);
  output.push({id:past.id+':'+current.id,title:zh?'努力与风险':'Effort and risk',statement:zh?'你描述了自己对努力和结果关系的理解发生变化：从期待努力保证结果，转向把努力看作降低风险的方式。':'You described a shift from expecting effort to guarantee an outcome to seeing it as a way to reduce risk.',excerpts:[past.support.excerpt,current.support.excerpt]});
 }
 for(const relation of wire.reportedRelations??[]){
  if(relation.kind!=='reportedChange')continue;
  const from=eligible.find(i=>i.id===relation.fromItemId),to=eligible.find(i=>i.id===relation.toItemId);
  if(!from||!to||used.has(from.id)||used.has(to.id))continue;
  used.add(from.id);used.add(to.id);
  output.push({id:from.id+':'+to.id,title:meaningTitle(relation.support.excerpt,key,locale),statement:zh?`你描述了看法的变化：从「${from.meaning}」，到「${to.meaning}」。`:`You described a change from “${from.meaning}” to “${to.meaning}.”`,excerpts:[relation.support.excerpt]});
 }
 for(const item of eligible){if(used.has(item.id))continue;const pastPrefix=item.temporalScope==='past'&&!/当时|以前|去年|那时|过去|past|then|earlier|last year/iu.test(item.meaning);output.push({id:item.id,title:meaningTitle(item.support.excerpt,key,locale),statement:(pastPrefix?(zh?'在那次经历中，':'In that experience, '):'')+item.meaning,excerpts:[item.support.excerpt],category:item.kind==='explicitBelief'?'belief':item.kind==='opinion'?'opinion':item.kind==='thought'?'thought':undefined});}
 // The space chooses one representative observation per answer. Keep every
 // validated excerpt available for that choice so a later explicit response
 // is not lost behind earlier context in a long answer.
 return output;
}
