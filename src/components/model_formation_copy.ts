export const formationCopy = {
  'zh-CN': {
    title:'从已有经历整理一条理解', intro:'选择2–4段愿意一起回看的经历。你核对来源与具体支持；NOUS只据此提出限定范围的候选，不推断人格。',
    coverage:(raw:number,current:number,stale:number,missing:number)=>`${raw} 段原话 · ${current} 段当前提取 · ${stale} 段需复核 · ${missing} 段尚未提取`,
    choose:'选择经历', original:'查看原始表达', noItems:'这段提取中没有可人工核对的想法、反思、决定、理由、观点、信念或价值；分类不等于长期命题。', locked:'这来自校准提问，不能当作独立主动经历。',
    source:'来源说明', volunteered:'这是我主动提供的经历，不是对 NOUS 问题的回答、引用或对解释的附和', episode:'给这次经历一个简短名称；同一事件的复述使用同一个名称', saveSource:'保存我的来源说明', sourceKnown:'已保存的经历分组',
    item:'本次具体认知', role:'它与待审理解的关系', roles:{UNKNOWN:'还不确定',SUPPORTING:'在所选情境下明确支持',COUNTEREVIDENCE:'存在反例',CONTEXT_DIFFERENCE:'情境不同'},
    same:'我核对过：适用情境相同', reason:'具体支持、限制或不同之处', date:'原文明确说出的事件日期', dateUnknown:'日期未明确（不能据存储日期补造长期时间范围）',
    current:'以这段表达作为候选原话', scope:'只在哪些情境下讨论这项理解？', reviewed:'我已对照原话核对选择是已作出、未定、打算还是假设，并核对以上依据；独立经历不是记录条数，确认本身也不是新证据。',
    publish:'提出待审理解（尚不写入长期模型）', cancel:'收起', error:'操作未完成。来源可能已变化，或尚不满足审核条件；请重新读取后核对。', reload:'重新读取',
    none:'这些材料目前没有形成合格候选。请保留未知、反例与情境差异，不必为了形成模型而改答案。',
    timeLimit:'事件时间尚未明确时，候选可以留待审核，但不能直接授权为长期命题。可在以后自然记录中补充真实日期；不需要重做首次回答。', next:'下一组', previous:'上一组',
  },
  en:{title:'Explore an understanding from existing experiences',intro:'Choose 2–4 experiences to revisit. Review their origins and specific support. NOUS proposes only a bounded candidate, not a personality claim.',
    coverage:(raw:number,current:number,stale:number,missing:number)=>`${raw} original records · ${current} current readings · ${stale} need review · ${missing} not extracted`,
    choose:'Choose experience',original:'Inspect original words',noItems:'This reading has no eligible reported thought, reflection, decision, reason, opinion, belief or value to review. A classification is not a long-term proposition.',locked:'An elicited calibration answer is not an independent volunteered episode.',
    source:'Source origin',volunteered:'I volunteered this experience; it is not an answer to NOUS, a quotation or agreement with a suggestion',episode:'Name this experience briefly; use the same name for retellings of one event',saveSource:'Save my origin statement',sourceKnown:'Saved episode group',item:'Specific cognition',role:'How it bears on the proposed understanding',roles:{UNKNOWN:'Unknown',SUPPORTING:'Direct support in the selected context',COUNTEREVIDENCE:'Counterevidence',CONTEXT_DIFFERENCE:'Different context'},same:'I reviewed the contexts as the same',reason:'Specific support, limitation or difference',date:'Event date explicitly reported in the source',dateUnknown:'No explicit date (capture time cannot fill the gap)',current:'Use this expression as the candidate wording',scope:'In which situations are we examining this understanding?',reviewed:'I checked each source, including whether a choice was made, remains open, intended or hypothetical. Record counts and confirmation do not add independent evidence.',publish:'Propose for review (no long-term write yet)',cancel:'Close',error:'Could not complete. Sources may have changed or review conditions are unmet. Reload and inspect.',reload:'Reload',none:'These materials do not currently form a qualified candidate. Unknowns, contrary evidence and different contexts can remain.',timeLimit:'Without explicit event chronology, a candidate may await review but cannot be authorized into the long-term model. Add real dates in a later natural account if useful; no onboarding reset is needed.',next:'Next group',previous:'Previous group'}
};
