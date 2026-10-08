import { describe, it, expect, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { writeFileSync } from 'node:fs';
import { compareSources, evaluateHistory, assessEvidence, assessmentReceipts, type ComparisonLimits } from '../src/app/history_comparison';
import { CandidateReasoningSession, createReasoningProposition } from '../src/app/candidate_reasoning';
import { foundationPublication, type CandidateStore } from '../src/app/durable_candidate';
import type { EvidenceSet, SourceEnvelope } from '../src/app/candidate_reasoning_contract';
import { connectSavedExperience, type LocalHistoryStore } from '../src/app/historical_retrieval';
import type { ExperimentalIntakeResult } from '../src/app/experimental_semantic_provider';
import { HistoryComparisonExplanation } from '../src/components/HistoryComparisonExplanation';
import { experience, bundle, frame, architectureCases } from './history-comparison-fixtures';
const limits: ComparisonLimits = { historyAllowed: true, excludedSources: [], excludedTopics: [] };
function prepared(b = bundle(), l = limits) {
  const f = frame(b), p = createReasoningProposition(b.current!, f), assessed = evaluateHistory(b, p, l), session = new CandidateReasoningSession(() => 300);
  const selected = [b.current!, ...b.results];
  for (const h of selected) { session.registerSource(h.source); session.registerSemantic(h.semantic!); }
  const input = { currentSourceId: b.current!.source.raw.id, selectedHistoryIds: b.results.map(h => h.source.raw.id), frame: f, comparisons: assessmentReceipts(assessed, selected), historyAssessment: assessed };
  return { session, input, assessed, result: session.analyze(input), b };
}
const opposite = () => experience('other', [['event', '这学期课很多'], ['decision', '我接受了额外的工作机会']]);

describe('Task028 two-stage architectural comparison; no model benchmark', () => {
  it('13 bounded architecture scenarios are declared', () => expect(architectureCases).toHaveLength(13));
  it('all comparison dimensions are explicit with exact source/provenance refs', () => {
    const b = bundle(), c = compareSources(b.current!, b.results[0], limits);
    expect(c.dimensions).toHaveLength(9); expect(c.authority).toBe('SOURCE_COMPARISON_NOT_EVIDENCE');
    expect(c.dimensions[0]).toMatchObject({ dimension: 'SITUATION', fit: 'MATCH', historical: [{sourceId:'past', itemId:'item0', semanticRevision:1}] });
  });
  it('same context/decision creates proposition-bound support and a bounded Candidate', () => {
    const t = prepared(); expect(t.result.outcome).toBe('CANDIDATE_PROPOSED');
    expect(t.assessed.assessments.map(a => a.role)).toEqual(['SUPPORTING','SUPPORTING']);
    expect(t.assessed.assessments.every(a => a.propositionId === t.assessed.proposition!.propositionId)).toBe(true);
  });
  it('same context/opposite explicit decision is counterevidence', () => {
    const t = prepared(bundle(undefined, [opposite()])); expect(t.assessed.assessments[1].role).toBe('COUNTEREVIDENCE'); expect(t.result.outcome).toBe('CONFLICTING_EVIDENCE');
  });
  it('same behavior never invents a shared reason or emotion', () => {
    const c = experience('now',[['event','我哭了'],['reason','因为我很伤心'],['emotion','我很伤心']]), h = experience('past',[['event','我哭了']]);
    const x=compareSources(c,h,limits); expect(x.dimensions.find(d=>d.dimension==='REASON')?.fit).toBe('UNKNOWN'); expect(x.dimensions.find(d=>d.dimension==='EMOTION')?.fit).toBe('UNKNOWN'); expect(x.dimensions.find(d=>d.dimension==='BEHAVIOR')?.fit).toBe('MATCH');
  });
  it('incorrect emotion labeling of fatigue does not become source-fit emotion', () => {
    const c=experience('now',[['event','课程很多'],['emotion','我脑子很累']]);
    expect(compareSources(c,c,limits).dimensions.find(d=>d.dimension==='EMOTION')?.fit).toBe('UNKNOWN');expect(createReasoningProposition(c,frame(bundle(c,[c])))).toBeUndefined();
  });
  it('keywords leaving work/leaving party are incomparable contexts', () => {
    const b=bundle(experience('now',[['event','我离开了聚会'],['decision','我决定回家']]),[experience('past',[['event','我离开了工作岗位'],['decision','我决定回家']])]);
    expect(prepared(b).result.reason).toBe('NO_USABLE_EVIDENCE');
  });
  it('bilingual structured source fit does not require common raw keywords', () => {
    const b=bundle(undefined,[experience('past',[['event','My course load is high'],['decision','I declined the extra work offer']])]);
    expect(prepared(b).assessed.assessments[1].role).toBe('SUPPORTING');
  });
  it('proposed meaning overlap alone remains PARTIAL and cannot be promoted', () => {
    const b=bundle();b.results[0].semantic!.wire.items![0].support.excerpt='这学期'; b.results[0].semantic!.wire.items![0].meaning=b.current!.semantic!.wire.items![0].meaning;
    expect(compareSources(b.current!,b.results[0],limits).dimensions[0].fit).toBe('PARTIAL_MATCH');expect(prepared(b).result.reason).toBe('NO_USABLE_EVIDENCE');
  });
  it('same action with a different or unspecified object does not support the proposition',()=>{
    for(const target of ['我拒绝了聚会邀请','I declined the extra offer']) {
      const t=prepared(bundle(undefined,[experience('past',[['event','这学期课很多'],['decision',target]])]));
      expect(t.assessed.assessments[1].role).toBe('UNKNOWN');expect(t.result.reason).toBe('NO_USABLE_EVIDENCE');
    }
  });
  it('context aliases cannot discard an explicit qualification',()=>{
    const t=prepared(bundle(undefined,[experience('past',[['event','这学期课很多，但收入更高'],['decision','我拒绝了额外的工作机会']])]));
    expect(t.assessed.assessments[1].role).toBe('UNKNOWN');
  });
  it('support and counterevidence coexist without majority voting', () => {
    const t=prepared(bundle(undefined,[bundle().results[0],opposite()]));expect(t.assessed.assessments.map(a=>a.role)).toEqual(['SUPPORTING','SUPPORTING','COUNTEREVIDENCE']);expect(t.result.candidateId).toBeUndefined();
  });
  it('explicit context difference prevents transfer into a pattern', () => {
    const t=prepared(bundle(undefined,[experience('past',[['event','当时没什么课'],['decision','我接受了额外的工作机会']])]));expect(t.assessed.assessments[1].role).toBe('CONTEXT_DIFFERENCE');expect(t.result.outcome).toBe('INSUFFICIENT_EVIDENCE');
  });
  it('additional explicit reason differences remain context limitations', () => {
    const c=experience('now',[['event','这学期课很多'],['decision','我拒绝了机会'],['reason','因为我睡眠不足']]),h=experience('past',[['event','这学期课很多'],['decision','我拒绝了机会'],['reason','因为收入不够']]);
    const t=prepared(bundle(c,[h]));expect(t.assessed.assessments[1].role).toBe('CONTEXT_DIFFERENCE');expect(t.result.candidateId).toBeUndefined();
  });
  it('missing historical reason remains UNKNOWN even with the same decision', () => {
    const b=bundle();b.current!.source.raw.text+='；因为课很多';b.current!.semantic!.wire.items!.push({id:'reason',kind:'reason',perspective:'user',modality:'reported',meaning:'because coursework',support:{sourceTurnId:'now',excerpt:'因为课很多'}});
    const c=compareSources(b.current!,b.results[0],limits);expect(c.dimensions.find(d=>d.dimension==='REASON')?.fit).toBe('UNKNOWN');
  });
  it('capture time alone gives no event order and cannot prove change', () => {
    const b=bundle(experience('now',[['event','这学期课很多'],['decision','我拒绝了机会']]),[experience('past',[['event','这学期课很多'],['decision','我拒绝了机会']])]);
    expect(compareSources(b.current!,b.results[0],limits).temporal.eventOrder).toBe('UNKNOWN');const t=prepared(b);t.input.frame.scope='POSSIBLE_TEMPORAL_CHANGE';
    const p=createReasoningProposition(b.current!,t.input.frame),a=evaluateHistory(b,p,limits);expect(t.session.analyze({...t.input,historyAssessment:a,comparisons:assessmentReceipts(a,[b.current!,...b.results])}).outcome).toBe('INSUFFICIENT_EVIDENCE');
  });
  it('source-reported chronology is distinct from capture ordering', () => expect(compareSources(bundle().current!,bundle().results[0],limits).temporal.eventOrder).toBe('OLDER'));
  it('no proposition means no evidence assessment', () => {
    const b=bundle();expect(assessEvidence(undefined,compareSources(b.current!,b.results[0],limits),b.results[0])).toBeUndefined();
    expect(evaluateHistory(b,undefined,limits)).toMatchObject({outcome:'NO_USABLE_EVIDENCE',assessments:[]});
  });
  it('retrieval score cannot change any comparison fit or evidence role', () => {
    const b=bundle(),before=prepared(b).assessed.assessments;b.results[0].retrievalScore=-999999;expect(prepared(b).assessed.assessments).toEqual(before);
  });
  it('duplicate lineage has one independently eligible historical episode', () => {
    const b=bundle(),duplicate=structuredClone(b.results[0]);duplicate.source.raw.id='duplicate';duplicate.semantic!.sourceId='duplicate';duplicate.semantic!.wire.sourceTurnId='duplicate';duplicate.semantic!.wire.items!.forEach(i=>i.support.sourceTurnId='duplicate');b.results.push(duplicate);
    const t=prepared(b),set=t.session.graph.read<EvidenceSet>(t.result.evidenceSetId!,'EVIDENCE_SET');expect(set.entries.filter(e=>e.independentSupportEligible)).toHaveLength(2);expect(new Set(set.entries.map(e=>e.evidenceLineageId)).size).toBe(2);
  });
  it('unknown episode identity does not become independent evidence',()=>{
    const b=bundle();b.results[0].source.episodeId=undefined;expect(prepared(b).result.outcome).toBe('INSUFFICIENT_EVIDENCE');
  });
  it.each([{...limits,historyAllowed:false},{...limits,excludedTopics:['work']},{...limits,excludedSources:['past']}])('defends against restriction-violating retrieval: %j',l=>{
    const b=bundle();b.results[0].source.raw.text+=' 工作';const t=prepared(b,l);expect(t.result.reason).toBe('NO_USABLE_EVIDENCE');expect(t.assessed.assessments[1].role).toBe('UNKNOWN');
  });
  it('literal current no-work-history request cannot be bypassed',()=>{
    const b=bundle();b.current!.source.raw.text+='；这次别拿工作经历来比较';expect(prepared(b).result.reason).toBe('NO_USABLE_EVIDENCE');
  });
  it('forged assessment cannot enter Task024 Evidence Set',()=>{
    const t=prepared();t.input.historyAssessment.assessments[1].role='COUNTEREVIDENCE';expect(()=>t.session.analyze(t.input)).toThrow('Forged/stale');
  });
  it('Task028 receipts without boundary cannot be laundered as user comparisons',()=>{
    const t=prepared();expect(()=>t.session.analyze({...t.input,historyAssessment:undefined})).toThrow('boundary required');
  });
  it('source correction stales comparison and assessment ancestors',()=>{
    const t=prepared(),correction:SourceEnvelope={raw:{id:'correction',text:'那次其实是接受了。',submittedAtMs:400},origin:'USER_CORRECTED_INTERPRETATION',elicitedBy:{sourceId:'past',questionOrProposalId:t.session.sourceNodeId('past'),neutral:false}};
    t.session.correct(t.session.sourceNodeId('past'),correction);expect(t.session.graph.get(t.result.candidateId!)?.validity).toBe('STALE');expect(t.session.graph.list().find(n=>n.kind==='GROUNDING')?.validity).toBe('STALE');
  });
  it('source deletion purges every reconstructable comparison payload',()=>{
    const t=prepared();t.session.reconcileSources([t.b.current!.source.raw]);expect(t.session.graph.get(t.result.candidateId!)?.payload).toBeUndefined();expect(t.session.graph.list().find(n=>n.kind==='GROUNDING')?.payload).toBeUndefined();
  });
  it('comparison/evidence provenance persists only in Candidate ancestors',()=>{
    const t=prepared(),op=foundationPublication(t.session,t.result.candidateId!);expect(op.type).toBe('publish');
    if(op.type==='publish'){expect(op.nodes.find(n=>n.kind==='GROUNDING')?.payload).toMatchObject({historyAssessment:{version:'HC-v1',proposition:{origin:'TASK024_SOURCE_BOUNDED_PROPOSITION'}}});
      if(process.env.NOUS_EXPORT_TASK028==='1')writeFileSync('tests/fixtures/task028-comparison-publication.json',JSON.stringify(op,null,2));}
  });
  it('Candidate explanation contains only relevant evidence in human-readable language',()=>{
    const t=prepared(),e=t.session.graph.read<EvidenceSet>(t.result.evidenceSetId!,'EVIDENCE_SET');const html=renderToStaticMarkup(<HistoryComparisonExplanation locale="zh-CN" bundle={t.assessed} evidence={e}/>);
    expect(html).toContain('为什么拿这件过去来比较');expect(html).not.toContain('<h4>哪里不一样</h4>');expect(html).not.toContain('retrievalScore');expect(html).not.toContain('comparison:');expect(html).toContain('用户说出的原因');
  });
  it('successful primary intake connects real store results through Task028 and native publication',async()=>{
    const b=bundle(),store:LocalHistoryStore={record:vi.fn(async()=>{}),retrieve:vi.fn(async()=>b),advanceIndex:async()=>0},candidates:CandidateStore={load:async()=>({format:'CR-v1',revision:0,nodes:[],versions:[],reviews:[]}),apply:vi.fn(async()=>({format:'CR-v1' as const,revision:1,nodes:[],versions:[],reviews:[]}))};
    const semantic={semanticUnderstandingAvailable:true,trace:{validation:{state:'VALID'},adapted:{interpretation:b.current!.semantic!.wire},runtimeIdentity:b.current!.semantic!.providerIdentity}} as ExperimentalIntakeResult;
    const r=await connectSavedExperience({source:b.current!.source.raw,persistence:'saved',selfModelChanged:false,candidateCreated:false},semantic,()=>({revision:'r',purpose:'understand',goal:'比较课程负担下的选择',controls:['ALLOW_CLARIFICATION']}),{store,candidates});
    expect(r.result.outcome).toBe('CANDIDATE_PROPOSED');expect(r.candidatePersisted).toBe(true);expect(candidates.apply).toHaveBeenCalledOnce();expect(r.result.selfModelChanged).toBe(false);
  });
});
