import { formatCount, type Messages, type Locale } from '../i18n';
import type { ConnectReceipt } from '../app/historical_retrieval';
import { HistoryComparisonExplanation } from './HistoryComparisonExplanation';
import type { EvidenceSet } from '../app/candidate_reasoning_contract';

export function LocalConnections({ receipt, messages, locale = 'en' }: { receipt?: ConnectReceipt; messages: Messages; locale?: Locale }) {
  const r = receipt?.retrieval, copy = messages.connect;
  if (!r || r.status === 'HISTORY_NOT_ALLOWED') return null;
  return <section className="local-connections">
    {r.indexState !== 'BUILDING' && receipt?.result.candidateId && receipt.candidatePersisted && <details>
      <summary>{copy.title}</summary><p>{copy.boundary}</p>
      {r.results.filter(h => receipt.assessment?.assessments.some(a => a.sourceId === h.source.raw.id && a.usable)).map(h => <article key={h.source.raw.id}>
        <p>{h.source.raw.text}</p>
        <small>{new Date(h.source.raw.submittedAtMs).toLocaleDateString()}</small>
        <ul>{[...new Set(h.signals.map(s => s.startsWith('STRUCTURED_OVERLAP') ? copy.structured : s.startsWith('SHARED_TOPIC') ? copy.topic : s === 'DIFFERENT_EXPLICIT_DECISION' ? copy.contrast : s.startsWith('EXPLICIT') ? copy.reference : s.startsWith('PREVIOUS_YEAR') ? copy.captureWindow : copy.lexical))].map(s => <li key={s}>{s}</li>)}</ul>
      </article>)}
      <HistoryComparisonExplanation bundle={receipt.assessment} evidence={receipt.session?.graph.read<EvidenceSet>(receipt.result.evidenceSetId!, 'EVIDENCE_SET')} locale={locale}/>
    </details>}
    {r.results.length>0&&<details className="capture-advanced"><summary>{copy.diagnostics}</summary><p>{copy.tracePrivacy}</p><p>{formatCount(locale, r.results.length, copy.found)}</p></details>}
  </section>;
}
