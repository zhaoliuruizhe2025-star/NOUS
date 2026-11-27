/** Task054 QA-only port of the Task053 reviewed comparison rules. No model write. */
export interface MirrorSource {
  id:string; excerpt:string; meaning:string; recordedAt:number; semanticRevision:number; itemId:string;
  subject:'user'|'third-party'; modality:string; status:'active'; proposition:string;
  stance:string; eventAt:string|null; context:string|null; topic:string|null; revises:string|null;
  annotationAuthority:'REVIEWED_SYNTHETIC_RESEARCH_ONLY';
}
export interface MirrorScenario {id:string;title:string;earlier:string;later:string}
export interface MirrorSnapshot {format:'TASK054_LIVE_NATIVE_RESEARCH';schema:14;sources:MirrorSource[];scenarios:MirrorScenario[];readOnly:true;researchAnnotationsOnly:true}
export type MirrorKind='unknown'|'context'|'continuity'|'possible-tension'|'revision-candidate';
export interface MirrorComparison {kind:MirrorKind;why:string;unknown:string[];changed?:{from:string;to:string}}

export function compareMirror(earlier?:MirrorSource,later?:MirrorSource):MirrorComparison {
  if(!earlier||!later)return {kind:'unknown',why:'只有一项或没有可比较的有效来源。',unknown:['另一时段的可靠表达']};
  if(earlier.subject!=='user'||later.subject!=='user')return {kind:'unknown',why:'至少一项是他人的观点，不能归属给用户。',unknown:['用户本人立场']};
  if(earlier.modality!=='asserted'||later.modality!=='asserted')return {kind:'unknown',why:'假设、引用或未决定状态不足以证明观点变化。',unknown:['明确立场']};
  if(earlier.proposition!==later.proposition)return {kind:'unknown',why:'两项表达讨论的不是同一命题。',unknown:['可比较的命题']};
  if(earlier.context!==later.context)return {kind:'context',why:'命题相近，但适用情境不同；不能据此断言时间变化。',unknown:['跨情境是否仍成立']};
  if(!earlier.eventAt||!later.eventAt||earlier.eventAt>=later.eventAt)return {kind:'unknown',why:'缺少可靠的事件时间顺序；记录写入顺序不能代替经历时间。',unknown:['真实先后顺序']};
  if(earlier.stance===later.stance)return {kind:'continuity',why:'同一情境下两次来源表达一致；这仍不是长期人格结论。',unknown:['其他时间与反例']};
  if(later.revises!==earlier.id)return {kind:'possible-tension',why:'立场不同，但没有明确修订依据；可能是张力，也可能是未记录的条件差异。',unknown:['是否有意修订先前看法']};
  return {kind:'revision-candidate',why:'后项明确修订前项，且主体、命题、情境和事件时间可比较。仍需用户检查。',changed:{from:earlier.stance,to:later.stance},unknown:['是否适用于其他情境']};
}

// External, reviewed research lenses from Task053. They are never user evidence.
export const mirrorLenses=[
  {id:'stoic-agency',title:'可控与不可控',topic:'risk-and-effort',thesis:'区分自己能选择的行动与无法保证的结果。',argument:'这种区分可帮助讨论努力的边界，而不承诺结果。',objection:'过分强调内在控制，可能低估制度与资源限制。',question:'哪些行动可由你选择，哪些结果仍需保留不确定性？',source:'Epictetus, Enchiridion, §1',url:'https://www.gutenberg.org/files/45109/45109-h/45109-h.htm'},
  {id:'practical-ends',title:'目的与实践',topic:'risk-and-effort',thesis:'询问一项行动追求的目的，而非只比较结果好坏。',argument:'目标不同，努力与风险的取舍也可能不同。',objection:'目的本身可能相互冲突，不能由这一视角排出唯一答案。',question:'此时努力服务于什么目的？是否有另一个同样重要的目的？',source:'Aristotle, Nicomachean Ethics, I.1',url:'https://classics.mit.edu/Aristotle/nicomachaen.1.i.html'},
  {id:'individual-experiment',title:'个人尝试的空间',topic:'risk-and-effort',thesis:'在不伤害他人的边界内，个人可以检验不同生活方式。',argument:'自主尝试能带来经验，但不保证每种选择都值得承担。',objection:'尝试受到现实机会、责任与风险承受能力约束。',question:'哪些尝试可逆，哪些责任会改变选择？',source:'J. S. Mill, On Liberty, Chapter III',url:'https://www.gutenberg.org/files/34901/34901-h/34901-h.htm'}
] as const;
export const mirrorLensEnglish:Record<string,{title:string;thesis:string;argument:string;objection:string;question:string}>={
  'stoic-agency':{title:'What is within your control',thesis:'Distinguish actions you can choose versus outcomes you cannot guarantee.',argument:'This distinction can clarify the limits of effort without promising a result.',objection:'Too much emphasis on inner control can understate institutions and resource constraints.',question:'Which actions are yours to choose, and which outcomes remain uncertain?'},
  'practical-ends':{title:'Ends and practice',thesis:'Ask what an action seeks, rather than judging only its outcome.',argument:'Different ends can change how effort and risk are weighed.',objection:'Ends can conflict; this perspective cannot produce a single answer.',question:'What end does effort serve here? Is another end equally important?'},
  'individual-experiment':{title:'Room for individual experiments',thesis:'Within the boundary of not harming others, a person can try different ways of living.',argument:'Personal experiments can teach, without making every risk worthwhile.',objection:'Real opportunities, duties, and capacity for risk constrain experiments.',question:'Which experiments are reversible, and which duties change the choice?'}
};
export function lensesFor(source?:MirrorSource){return source?.subject==='user'&&source.modality==='asserted'&&source.status==='active'?mirrorLenses.filter(l=>l.topic===source.topic):[];}
