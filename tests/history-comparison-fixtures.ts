import type { RetrievedHistory, HistoricalRetrievalResponse } from '../src/app/historical_retrieval';
import type { AnalysisFrame } from '../src/app/candidate_reasoning_contract';

/** Small architecture sources authored independently of any model output. */
export function experience(id: string, parts: [string, string][], options: { episode?: string; date?: string; at?: number } = {}): RetrievedHistory {
  const text = `${options.date ? `${options.date}: ` : ''}${parts.map(p => p[1]).join('；')}`;
  return { source: { raw: { id, text, submittedAtMs: options.at ?? (id === 'now' ? 200 : 100) }, origin: 'USER_VOLUNTEERED', episodeId: options.episode ?? id,
    ...(options.date ? { reportedTime: { isoDate: options.date, excerpt: options.date } } : {}) },
    semantic: { sourceId: id, authority: 'UNCONFIRMED', providerIdentity: { provider: 'TASK028_ARCHITECTURE_FIXTURE_NOT_MODEL' }, wire: { sourceTurnId: id, recommendedInteractionAction: 'NO_QUESTION',
      items: parts.map(([kind, excerpt], i) => ({ id: `item${i}`, kind, perspective: 'user', modality: 'reported', meaning: excerpt, support: { sourceTurnId: id, excerpt } })) } },
    semanticRevision: 1, rank: id === 'now' ? 0 : 1, retrievalScore: 999, signals: ['SHARED_TOPIC:work'], lane: 'SIMILARITY_OPPORTUNITY' };
}
export function bundle(current = experience('now', [['event', '这学期课很多'], ['decision', '我拒绝了额外的工作机会']], { date: '2026-10-04' }),
  history = [experience('past', [['event', '这学期课很多'], ['decision', '我拒绝了额外的工作机会']], { date: '2026-09-01' })]): HistoricalRetrievalResponse {
  return { status: 'POTENTIALLY_RELEVANT_HISTORY', current, results: history, indexState: 'READY', pending: 0, trace: { retention: 'SESSION_ONLY' } };
}
export function frame(b: HistoricalRetrievalResponse): AnalysisFrame {
  const target = b.current!.semantic!.wire.items!.find(i => ['decision','reflection','emotion','experiencedState','thought'].includes(i.kind))!;
  return { claim: target.support.excerpt, context: '当前明确描述的情境', relevanceItemId: target.id, scope: 'POSSIBLE_RECURRING_PATTERN', goal: '比较这类情境下的选择', historyAllowed: true, explicitlyRequested: true, excludedSourceIds: [] };
}
export const architectureCases = [
  'same context and decision', 'same context opposite decision', 'same behavior unknown reason', 'same word different context',
  'structured bilingual source fit', 'support and counter together', 'context difference withholds pattern', 'chronology does not prove change',
  'correction stales old assessment', 'deletion purges assessment', 'duplicate lineage is one episode', 'restriction blocks promotion', 'no usable evidence no Candidate',
];
