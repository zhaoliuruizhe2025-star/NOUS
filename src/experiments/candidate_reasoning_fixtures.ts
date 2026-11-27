import type { FoundationPorts, FoundationRequest } from '../app/candidate_reasoning_intake';
import type { AnalysisInput, ComparisonReceipt, EvidenceRole, PipelineResult, SemanticProposal, SourceEnvelope } from '../app/candidate_reasoning_contract';
import { CandidateReasoningSession } from '../app/candidate_reasoning';
import { saveAndAnalyzeFoundation } from '../app/candidate_reasoning_intake';

export interface ArchitectureFixture {
  id: string;
  label: { en: string; 'zh-CN': string };
  current: SourceEnvelope;
  history: SourceEnvelope[];
  claim: string;
  analysis: AnalysisInput;
  expected: PipelineResult['outcome'];
  invalidation?: 'CORRECTION' | 'DELETION';
}
const source = (id: string, text: string, episodeId: string): SourceEnvelope => ({
  raw: { id, text, submittedAtMs: 1791072000000 }, origin: 'USER_VOLUNTEERED', episodeId,
  reportedTime: { isoDate: text.slice(0, 10), excerpt: text.slice(0, 10) },
});
const claim = '我发现计划一变，我就容易停下来。';
const current = source('current', `2026-10-04，公交临时改道，我就没去跑步。${claim}`, 'bus-route-changed');
const prior = source('prior', '2026-09-10，跑步的路线封了，那天我也没继续安排锻炼。', 'park-route-closed');
const counter = source('counter', '2026-09-20，跑步路线封了，我换了条路线，还是跑完了。', 'new-route-run');
const different = source('different', '2026-09-10，台风警报，我取消了户外活动，后来在家锻炼了。', 'typhoon-warning');
function receipt(s: SourceEnvelope, role: EvidenceRole): ComparisonReceipt {
  return { sourceId: s.raw.id, itemIds: [s.raw.id === 'current' ? 'relevance' : 'report'], role, aspect: 'RESPONSE',
    reason: role === 'COUNTEREVIDENCE' ? '用户报告计划改变后仍完成锻炼，限制“改变后停下”的说法。' : role === 'CONTEXT_DIFFERENCE' ? '危险天气改变了可行的活动；用户仍在家锻炼，不能等同普通路线改变。' : role === 'TEMPORAL_CHANGE' ? '这两次选择方向不同，但项目收入、压力和当时情境可能不同。' : '用户报告锻炼计划受扰后没有继续；比较限于这些具体锻炼经历。',
    context: role === 'CONTEXT_DIFFERENCE' || role === 'TEMPORAL_CHANGE' ? 'DIFFERENT_CONTEXT' : 'SAME_REVIEWED_CONTEXT', reviewedBy: 'CONTROLLED_ENGINEERING_FIXTURE' };
}
function fixture(id: string, labels: ArchitectureFixture['label'], history: SourceEnvelope[], roles: EvidenceRole[], expected: ArchitectureFixture['expected'], invalidation?: ArchitectureFixture['invalidation']): ArchitectureFixture {
  return { id, label: labels, current: structuredClone(current), history: structuredClone(history), claim,
    analysis: { currentSourceId: current.raw.id, selectedHistoryIds: history.map(s => s.raw.id), comparisons: [receipt(current, 'SUPPORTING'), ...history.map((s, i) => receipt(s, roles[i]))],
      frame: { claim, context: '一般锻炼计划受到路线变化影响', scope: 'POSSIBLE_RECURRING_PATTERN', relevanceItemId: 'relevance', goal: '检查这几次锻炼计划改变后的反应是否有关', explicitlyRequested: true, historyAllowed: true, excludedSourceIds: [] } }, expected, invalidation };
}
export const architectureFixtures: ArchitectureFixture[] = [
  fixture('fixture01', { en: 'Two related exercise experiences', 'zh-CN': '两次相关的锻炼经历' }, [prior], ['SUPPORTING'], 'CANDIDATE_PROPOSED'),
  fixture('fixture02', { en: 'Different context and outcome', 'zh-CN': '表面相似，情境和结果不同' }, [different], ['CONTEXT_DIFFERENCE'], 'INSUFFICIENT_EVIDENCE'),
  fixture('fixture03', { en: 'Supporting and contrary reports', 'zh-CN': '同时保留支持和反例' }, [prior, counter], ['SUPPORTING', 'COUNTEREVIDENCE'], 'CONFLICTING_EVIDENCE'),
  fixture('fixture04', { en: 'Possible change, insufficient evidence', 'zh-CN': '可能变化，但依据不足' }, [source('opportunity', '2026-07-03，我接了一个要加班的项目，那时额外收入很重要。', 'earlier-project')], ['TEMPORAL_CHANGE'], 'INSUFFICIENT_EVIDENCE'),
  fixture('fixture05', { en: 'User corrects an earlier report', 'zh-CN': '纠正旧经历使依赖失效' }, [prior], ['SUPPORTING'], 'USER_CORRECTION_REQUIRED', 'CORRECTION'),
  fixture('fixture06', { en: 'Deleted source purges derived content', 'zh-CN': '删除来源使派生内容失效' }, [prior], ['SUPPORTING'], 'USER_CORRECTION_REQUIRED', 'DELETION'),
];
const change = architectureFixtures[3];
change.claim = '我在想最近的取舍是不是变了。';
change.current = source('current', `2026-10-04，我拒绝了加班项目，拒绝以后轻松了。${change.claim}`, 'current-project-refusal');
change.analysis.frame = { ...change.analysis.frame, claim: change.claim, context: '这些加班项目', scope: 'POSSIBLE_TEMPORAL_CHANGE', goal: '检查两次项目选择是否足以说明变化' };
change.analysis.comparisons[0] = receipt(change.current, 'SUPPORTING');

/** Explicit engineering semantics, not Gemma predictions or training examples. */
export function fixtureSemantic(s: SourceEnvelope, userClaim?: string): SemanticProposal {
  return { sourceId: s.raw.id, authority: 'UNCONFIRMED', providerIdentity: { provider: 'CONTROLLED_ENGINEERING_FIXTURE_NOT_LLM', version: 1 },
    wire: { sourceTurnId: s.raw.id, recommendedInteractionAction: 'NO_QUESTION', sufficientForCurrentPurpose: true,
      items: [{ id: userClaim ? 'relevance' : 'report', kind: userClaim ? 'reflection' : 'event', perspective: 'user', modality: 'reported',
        meaning: userClaim ?? s.raw.text, support: { sourceTurnId: s.raw.id, excerpt: userClaim ?? s.raw.text } }] } };
}
export function createFixturePorts(f: ArchitectureFixture) {
  const store = new Map(f.history.map(s => [s.raw.id, structuredClone(s.raw)]));
  const ports: FoundationPorts = {
    save: async (id, text) => {
      if (store.has(id) && store.get(id)!.text !== text) throw Error('Conflicting source identity');
      const raw = store.get(id) ?? { id, text, submittedAtMs: f.current.raw.submittedAtMs };
      store.set(id, raw);
      return { source: structuredClone(raw), persistence: 'saved', candidateCreated: false, selfModelChanged: false };
    },
    loadSources: async () => [...store.values()].map(r => structuredClone(r)),
    semantic: async receipt => fixtureSemantic({ ...f.current, raw: receipt.source }, f.claim),
  };
  return { ports, store };
}
export function fixtureRequest(f: ArchitectureFixture): FoundationRequest {
  return { id: f.current.raw.id, text: f.current.raw.text, currentMetadata: { origin: f.current.origin, episodeId: f.current.episodeId, reportedTime: f.current.reportedTime },
    history: f.history.map(s => ({ source: s, semantic: fixtureSemantic(s) })), analysis: f.analysis };
}
export async function runArchitectureFixture(f: ArchitectureFixture) {
  const session = new CandidateReasoningSession(() => 1791150000000);
  const { ports, store } = createFixturePorts(f);
  const receipt = await saveAndAnalyzeFoundation(session, fixtureRequest(f), { ports });
  return { session, ports, store, receipt };
}
export async function demonstrateInvalidation(f: ArchitectureFixture, run: Awaited<ReturnType<typeof runArchitectureFixture>>) {
  if (f.invalidation === 'DELETION') {
    run.store.delete(f.history[0].raw.id);
    run.session.reconcileSources(await run.ports.loadSources());
  } else if (f.invalidation === 'CORRECTION') {
    const targetId = run.session.sourceNodeId(f.history[0].raw.id);
    const saved = await run.ports.save('correction-source', '之前那条我说得不准确。那天我是改在家里锻炼了，不是没锻炼。');
    run.session.correct(targetId, { raw: saved.source, origin: 'USER_CORRECTED_INTERPRETATION', elicitedBy: { sourceId: f.history[0].raw.id, questionOrProposalId: targetId, neutral: false } });
  }
  return run.session.analyze(f.analysis);
}
