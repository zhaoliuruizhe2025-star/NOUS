import { expect,it } from 'vitest';
import { semanticPortrait } from '../src/app/portrait_semantics';
import { livingGraph } from '../src/app/living_self';
import { emptyStoryPreview } from '../src/app/story_calibration';
import type { WireV3 } from '../src/app/semantic_wire_v3';
const past='以前我以为努力能够保证结果',current='后来我逐渐相信努力只能降低风险';
const source={id:'starting-belief',text:`那几年，我花了很多时间准备。${past}，${current}。遇到不确定的结果时，我仍然会紧张。`,submittedAtMs:1};
const wire:WireV3={sourceTurnId:source.id,recommendedInteractionAction:'NO_QUESTION',items:[
 {id:'past',kind:'opinion',perspective:'user',modality:'reported',temporalScope:'past',meaning:'努力能够保证结果',support:{sourceTurnId:source.id,excerpt:past}},
 {id:'now',kind:'explicitBelief',perspective:'user',modality:'reported',temporalScope:'current',endorsement:'explicit',meaning:'努力只能降低风险',support:{sourceTurnId:source.id,excerpt:current}},
]};
it('organizes a long current-answer extraction into a concise sourced change, without personality inference',()=>{
 const result=semanticPortrait(source,wire,'belief','zh-CN');expect(result).toHaveLength(1);expect(result[0].title).toBe('努力与风险');expect(result[0].statement).toContain('从期待努力保证结果');expect(result[0].statement).not.toMatch(/不焦虑|人格|稳定/);
 const story={...emptyStoryPreview(),answers:[{questionKey:'belief' as const,sourceId:source.id,text:source.text,revision:1,supersedesSourceId:null}],sourceIds:[source.id]};
 const graph=livingGraph(story,undefined,undefined,'zh-CN',[{source,wire}]);expect(graph.nodes).toHaveLength(1);expect(graph.nodes[0].sources[0].text).toBe(source.text);expect(graph.relations).toEqual([]);
});
it('rejects mismatched sources and excludes third-party or hypothetical material',()=>{
 expect(semanticPortrait({...source,id:'other'},wire,'belief','en')).toEqual([]);
 const altered=structuredClone(wire);altered.items!.forEach(item=>{item.perspective='quotedThirdParty';item.kind='opinion';delete item.endorsement;});
 expect(semanticPortrait(source,altered,'belief','en')).toEqual([]);
});
it('does not manufacture an effort-change observation from a successful empty extraction',()=>{
 expect(semanticPortrait(source,{sourceTurnId:source.id,recommendedInteractionAction:'NO_QUESTION'},'belief','en')).toEqual([]);
});
it('does not add exclusivity or combine a negated past belief',()=>{
 const text=source.text.replace('只能降低','可以降低');const w=structuredClone(wire);w.items![1].support.excerpt=current.replace('只能降低','可以降低');w.items![1].meaning='努力可以降低风险';
 expect(semanticPortrait({...source,text},w,'belief','zh-CN')[0].statement).not.toContain('只能');
 const negated=structuredClone(w);negated.items![0].support.excerpt=past.replace('能够','不能');negated.items![0].meaning='努力不能保证结果';
 const revisedText=text.replace('能够','不能');
 expect(semanticPortrait({...source,text:revisedText},negated,'belief','zh-CN')).toHaveLength(2);
 const story={...emptyStoryPreview(),answers:[{questionKey:'belief' as const,sourceId:source.id,text:revisedText,revision:1,supersedesSourceId:null}],sourceIds:[source.id]};
 const graph=livingGraph(story,undefined,undefined,'zh-CN',[{source:{...source,text:revisedText},wire:negated}]);
 expect(graph.nodes).toHaveLength(1);
 expect(graph.nodes[0].sources[0].text).toBe(revisedText);
 expect(graph.relations).toEqual([]);
});
it('shows an explicitly reported response before a bare outcome when both came from one starting answer',()=>{
 const answer={id:'uncertainty-source',text:'一次申请没有通过，与预期不同。起初我以为自己能力不足。对照反馈发现材料解释不清。我修改材料再试。',submittedAtMs:2};
 const extraction:WireV3={sourceTurnId:answer.id,recommendedInteractionAction:'NO_QUESTION',items:[
  {id:'outcome',kind:'opinion',perspective:'user',modality:'reported',temporalScope:'past',meaning:'一次申请没有通过，与预期不同。',support:{sourceTurnId:answer.id,excerpt:'一次申请没有通过，与预期不同'}},
  {id:'first-reading',kind:'thought',perspective:'user',modality:'reported',temporalScope:'past',meaning:'起初我以为自己能力不足。',support:{sourceTurnId:answer.id,excerpt:'起初我以为自己能力不足'}},
  {id:'feedback',kind:'opinion',perspective:'user',modality:'reported',temporalScope:'past',meaning:'对照反馈发现材料解释不清。',support:{sourceTurnId:answer.id,excerpt:'对照反馈发现材料解释不清'}},
  {id:'response',kind:'decision',perspective:'user',modality:'reported',temporalScope:'past',meaning:'我修改材料再试。',support:{sourceTurnId:answer.id,excerpt:'我修改材料再试'}},
 ]};
 expect(semanticPortrait(answer,extraction,'uncertainty','zh-CN')).toHaveLength(4);
 const story={...emptyStoryPreview(),answers:[{questionKey:'uncertainty' as const,sourceId:answer.id,text:answer.text,revision:1,supersedesSourceId:null}],sourceIds:[answer.id]};
 const graph=livingGraph(story,undefined,undefined,'zh-CN',[{source:answer,wire:extraction}]);
 expect(graph.nodes).toHaveLength(1);
 expect(graph.nodes[0].statement).toContain('修改材料再试');
 expect(graph.nodes[0].sources[0].text).toBe(answer.text);
 expect(graph.relations).toEqual([]);
});
