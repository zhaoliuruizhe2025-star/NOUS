/** Task058 presentation only. Relation authority remains in the native Task056/057 engine. */
export interface ReflectionSource {
  sourceId:string; revision:number; itemId:string; excerpt:string; content:string;
  attribution:string; modality:string; kind:string; temporalScope?:string|null;
  eventAt:string|null; context:string|null; recordedAtMs:number|null; unknown:string[];
}
export interface ReflectionAnchor { sourceId:string; itemId?:string; sourceIds?:string[] }
export function anchoredSources(sources:ReflectionSource[],anchor?:ReflectionAnchor):ReflectionSource[] {
  return sources.filter(p=>explorable(p)&&(!anchor||(p.sourceId===anchor.sourceId&&(!anchor.itemId||p.itemId===anchor.itemId))));
}
export interface ReflectionCandidate {
  kind:string; sources:ReflectionSource[]; reason?:string; recallRules?:string[];
  associationId?:string; scope?:string;
}
export interface ReflectionSnapshot {
  format:string; selfModelWrites:boolean;
  base:{format:string;readOnly:boolean;selfModelWrites:boolean;propositions:ReflectionSource[];candidates:ReflectionCandidate[]};
  links:{id:string;state:string;confirmedBy:string;scope:string}[];
  additionalCandidates:ReflectionCandidate[];
}
export function checkReflection(d:ReflectionSnapshot) {
  if(d.format!=='TASK057_CONCEPT_MEMORY'||d.selfModelWrites!==false||d.base?.format!=='TASK056_NATIVE_DISCOVERY'||d.base.readOnly!==true||d.base.selfModelWrites!==false||!Array.isArray(d.base.propositions)||!Array.isArray(d.base.candidates)||!Array.isArray(d.links)||!Array.isArray(d.additionalCandidates))throw Error('SOURCE_CONTRACT_UNAVAILABLE');
  return d;
}
export const sourceKey=(p:ReflectionSource)=>JSON.stringify([p.sourceId,p.revision,p.itemId]);
export const explorable=(p:ReflectionSource)=>p.attribution==='user'&&p.modality==='reported'&&['opinion','explicitBelief'].includes(p.kind);
export function comparisonsFor(d:ReflectionSnapshot,p:ReflectionSource) {
  // A source/version key alone is insufficient if attribution, scope or content changed.
  const current=(s:ReflectionSource)=>d.base.propositions.some(v=>JSON.stringify(v)===JSON.stringify(s));
  if(!explorable(p)||!current(p))return [];
  return [...d.base.candidates,...d.additionalCandidates].filter(c=>
    Object.prototype.hasOwnProperty.call(reflectionCopy,c.kind)&&c.sources.length===2&&c.sources.every(current)&&
    c.sources.some(s=>sourceKey(s)===sourceKey(p))&&
    (!c.associationId||d.links.some(l=>l.id===c.associationId&&l.state==='ACTIVE')));
}
export type Copy=readonly [string,string];
/** Bounded explanations of existing engine outcomes, never semantic inference from strings. */
export const reflectionCopy:Record<string,{title:Copy;basis:Copy;limit:Copy;question:Copy}>={
 EXPLICIT_WITHDRAWAL_CANDIDATE:{title:['后来明确收回了这句话','The later words withdraw this view'],basis:['后来的记录引用这句话，并明确说不再相信它。','The later record quotes this statement and says it is no longer believed.'],limit:['收回保证不等于相信相反结论。事情何时发生、为什么改变、会持续多久，仍不知道。','Withdrawing a guarantee does not establish its opposite. Event dates, reasons and lasting scope remain unknown.'],question:['收回的是整句话，还是其中一个条件？','Is the whole statement withdrawn, or one condition?']},
 CONTINUATION:{title:['在这些记录里看法相近','These records express a similar view'],basis:['两次表达谈的是同一件事，适用情境也相近。','The two expressions concern the same claim in a similar context.'],limit:['记录之外是否也如此，还不知道。','We do not know whether this holds beyond these records.'],question:['有没有不适用的时候？','When might it not apply?']},
 EXPLICIT_REVISION:{title:['后来明确修订了看法','A later view revises an earlier one'],basis:['后来的记录明确指向前一句，并说明修订。','The later record points to the earlier one and revises it.'],limit:['只能说这部分有变化，不能推到所有看法。','This concerns the stated view, not every belief.'],question:['哪些保留了，哪些改变了？','What stayed, and what changed?']},
 DIFFERENT_CONTEXT:{title:['先看不同情境','First, look at the different contexts'],basis:['两段记录说的是不同条件下的事。','The records describe different conditions.'],limit:['情境不同，本身不能证明想法改变或互相矛盾。','Different contexts alone do not establish change or contradiction.'],question:['哪种条件对你最重要？','Which condition matters most to you?']},
 POSSIBLE_TENSION:{title:['有差异，关系还不清楚','A difference whose meaning is still open'],basis:['两段话值得对照，但还不能说它们互相矛盾。','These words are worth comparing, but they do not yet establish a contradiction.'],limit:['也许还有没有记录下来的条件。','An unrecorded condition may explain the difference.'],question:['什么条件下两种看法都可能成立？','When might both views make sense?']},
 RELATED_WORDING_REVIEW_ONLY:{title:['你曾把这两句话连在一起','You linked these words for review'],basis:['你确认它们有关，仍可再看原话。','You linked them as related, so the original words are worth revisiting.'],limit:['有关不等于相同，也不能证明变化或因果。','Related does not mean identical, changed or causal.'],question:['它们哪里相通，哪里不同？','Where do they meet, and where do they differ?']}
};
export const unknownReflection={title:['材料已找回，关系仍未知','Material recalled; the relation remains unknown'],basis:['检索或原文引用提供了查阅线索，没有证明命题相同。','Retrieval or a literal reference provides a reading lead, not proposition identity.'],limit:['不能判断延续、变化或冲突；不必强行找出联系。','Continuity, change and conflict remain undetermined; no connection is required.'],question:['如果要比较，是否需要补充适用情境？也可以停止。','Would comparing these require more context? You can stop here.']} as const;

/** No topic or worldview inference: this bridge only uses a validated native relation kind. */
export function withdrawalBridge(kind:string|undefined,lensId:string):Copy|null {
 if(kind!=='EXPLICIT_WITHDRAWAL_CANDIDATE')return null;
 const bridges:Record<string,Copy>={
  'stoic-agency':['原话只证明旧的保证被撤回。可进一步问：被撤回的是对结果的保证，还是行动本身的价值？现有来源没有回答。','The source only establishes withdrawal of the old guarantee. Is the guarantee about the outcome withdrawn, or the value of acting too? The sources do not answer.'],
  'practical-ends':['撤回旧判断之后，行动追求的目的是否仍在？来源没有说明目的，因此这一视角只能提出检验问题。','After withdrawing the old claim, does the purpose of acting remain? The sources do not identify that purpose; this lens can only pose the question.'],
  'individual-experiment':['撤回原句没有说明用户是否尝试了另一种做法。本视角只帮助思考可选择的尝试，不推断已有决定。','Withdrawing the sentence does not show whether the user tried another approach. This lens can help examine possible experiments without inferring a decision.']
 };
 return bridges[lensId]??null;
}

/** Editorial applications and objections are labelled separately from the original texts. */
export const lensPractice:Record<string,{problem:Copy;why:Copy;premise:Copy;argument:Copy;conditions:Copy;objection:Copy;question:Copy}>={
 'stoic-agency':{
 problem:['我能选择什么，不能保证什么？','What can I choose, and what cannot I guarantee?'],
 why:['如果一句话把努力和结果连在一起，可以先分开看。','If effort and outcome are tied together, it may help to separate them.'],
 premise:['我们能作出选择，却不能保证每个结果。','We can make choices, but cannot guarantee every outcome.'],
 argument:['爱比克泰德先问：这件事中，什么取决于我的判断和行动？然后才看外界结果。','Epictetus asks what depends on our judgment and action before considering the outcome.'],
 conditions:['外部限制仍然真实；有些处境需要改变环境。','Outside constraints are real; some situations call for changing the environment.'],
 objection:['只谈个人选择，可能忽略资源、制度和他人的影响。','Focusing on individual choice can miss resources, institutions and other people.'],
 question:['这句话里，哪些是你能选择的，哪些是你希望发生的？','In these words, what can you choose, and what do you hope will happen?']},
 'practical-ends':{
 problem:['这项行动为了什么？','What is this action for?'],
 why:['如果只盯着结果，可能忘了最初为何要做。','A result can distract from why the action mattered in the first place.'],
 premise:['行动通常为了某种值得追求的事；过程和产物也可能各有价值。','An action seeks something worthwhile; the activity and its product can matter differently.'],
 argument:['亚里士多德先问行动的目的，再问某个结果是否真的实现了它。','Aristotle asks what the action is for, then whether a result serves that end.'],
 conditions:['你的目的需要由你说出；这套想法不能替你排序。','Only you can name your ends; this view cannot rank them for you.'],
 objection:['一件事可能有几个同样重要、却难以兼顾的目的。','One action may serve several important ends that are hard to balance.'],
 question:['这件事对你究竟为了什么？一个结果能代表它吗？','What is this for, to you? Can one result capture that?']},
 'individual-experiment':{
 problem:['我是否有探索另一种生活方式的空间？','Is there room to try another way of living?'],
 why:['重视自由，也可以想想它给你留下了哪些尝试的空间。','Valuing freedom can invite a question about what room you have to try another way.'],
 premise:['人可以尝试不同生活方式，也要顾及受影响的人。','People can try different ways of living while considering those affected.'],
 argument:['密尔认为，尝试不同的生活方式，能帮助人发现真正适合自己的东西。','Mill suggests that trying different ways of living can reveal what genuinely suits a person.'],
 conditions:['现实责任、资源与风险会限制可尝试的范围。小范围尝试是这里的提问，不是原典引文。','Responsibilities, resources and risk limit what can be tried. The small experiment is our question, not a quotation.'],
 objection:['不是每个人都有相同的尝试机会，代价也可能落在别人身上。','Not everyone has the same chances to experiment, and others may bear the cost.'],
 question:['有没有你愿意了解的小尝试？什么代价会让你停下来？','Is there a small possibility you would like to explore? What cost would make you stop?']}
};

/** Limited editorial routing over an exact current user expression. No worldview inference. */
export function relevantLensIds(source:ReflectionSource):string[] {
 if(!explorable(source))return [];
 const words=source.excerpt;
 const effort=/(准备|努力|prepar|effort)/iu.test(words);
 const outcome=/(成功|结果|保证|success|outcome|guarantee)/iu.test(words);
 const freedom=/(自由|freedom|autonomy)/iu.test(words);
 return [...(effort&&outcome?['stoic-agency','practical-ends']:[]),...(freedom?['individual-experiment']:[])];
}
