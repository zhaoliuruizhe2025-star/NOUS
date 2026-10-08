import type { Locale } from '../i18n';
import type { HistoryAssessmentBundle, Dimension } from '../app/history_comparison';
import type { EvidenceSet } from '../app/candidate_reasoning_contract';

const copy = {
  'zh-CN': { why: '为什么拿这件过去来比较', different: '哪里不一样', unknown: '目前不能确定的地方',
    proposed: '这些比较基于用户原文和未确认的语义理解，不是心理事实。', captured: '记录时间不同；这本身不证明变化。',
    partial: '表述有重合，但不足以确定含义或情境相同。',
    labels: { SITUATION: '情境', PEOPLE: '涉及的人或关系', DECISION: '选择', EMOTION: '明确表达的情绪', EXPERIENCED_STATE: '身体或认知状态', BEHAVIOR: '行为', REASON: '用户说出的原因', OUTCOME: '结果', RESTRICTION: '当前限制' } },
  en: { why: 'Why compare this past experience', different: 'What differs', unknown: 'What remains uncertain',
    proposed: 'Comparisons use original words and unconfirmed interpretations, not psychological facts.', captured: 'Capture times differ; that alone does not establish change.',
    partial: 'Some wording overlaps, but common meaning or context is not established.',
    labels: { SITUATION: 'Situation', PEOPLE: 'People or relationships', DECISION: 'Decision', EMOTION: 'Explicit emotion', EXPERIENCED_STATE: 'Bodily or cognitive state', BEHAVIOR: 'Behavior', REASON: 'User-stated reason', OUTCOME: 'Outcome', RESTRICTION: 'Current limit' } },
} as const;
export function HistoryComparisonExplanation({ bundle, evidence, locale }: { bundle?: HistoryAssessmentBundle; evidence?: EvidenceSet; locale: Locale }) {
  if (!bundle || !evidence) return null;
  const c = copy[locale];
  const selected = bundle.assessments.filter(a => a.usable && ['SUPPORTING', 'COUNTEREVIDENCE', 'CONTEXT_DIFFERENCE'].includes(a.role) && a.sourceId !== evidence.currentSourceId);
  const quote = (sourceId: string, itemId: string) => evidence.entries.find(e => e.source.sourceId === sourceId)?.source.items.find(i => i.id === itemId)?.support.excerpt;
  return <section><p>{c.proposed}</p>{selected.map(a => {
    const comparison = bundle.comparisons.find(x => x.comparisonId === a.comparisonId);
    const entry = evidence.entries.find(e => e.source.sourceId === a.sourceId);
    if (!comparison || !entry) return null;
    const render = (fit: string[]) => comparison.dimensions.filter(d => fit.includes(d.fit) && d.dimension !== 'RESTRICTION').map(d => <div key={d.dimension}>
      <p>{c.labels[d.dimension as Dimension]}</p>{d.current.map((b, i) => { const text = quote(b.sourceId, b.itemId); return text ? <blockquote key={`c${i}`}>{text}</blockquote> : null; })}
      {d.historical.map((b, i) => { const text = quote(b.sourceId, b.itemId); return text ? <blockquote key={`h${i}`}>{text}</blockquote> : null; })}
      {d.fit === 'PARTIAL_MATCH' && <p>{c.partial}</p>}
    </div>);
    return <details key={a.assessmentId}><summary>{c.why}</summary><blockquote>{entry.source.raw.text}</blockquote>{render(['MATCH'])}
      {comparison.dimensions.some(d=>['DIFFERENT','PARTIAL_MATCH'].includes(d.fit))&&<><h4>{c.different}</h4>{render(['DIFFERENT', 'PARTIAL_MATCH'])}</>}
      {comparison.dimensions.some(d=>d.fit==='UNKNOWN')&&<><h4>{c.unknown}</h4><ul>{comparison.dimensions.filter(d => d.fit === 'UNKNOWN').map(d => <li key={d.dimension}>{c.labels[d.dimension]}</li>)}</ul></>}
      {comparison.temporal.captureDistanceMs !== 0 && <p>{c.captured}</p>}
    </details>;
  })}</section>;
}
