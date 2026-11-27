import { useEffect, useId, useMemo, useState, useSyncExternalStore } from 'react';
import { formatCount, getMessages, type Locale } from '../i18n';
import { loadRawUserTurns, type RawUserTurn } from '../app/raw_user_turn';
import { nativeCandidateStore, type CandidateWorkspace } from '../app/durable_candidate';
import { nativeSelfModelStore, type SelfModelWorkspace } from '../app/self_model';
import { nativeBetaStore, type BetaRun } from '../app/beta_loop';
import { canPublishPhilosophy, interactionBoundary } from '../app/interaction_boundary';
import { monthStart, temporalPerspective, type TimePeriod } from '../app/temporal_perspective';
import { useSpaceNavigation } from './ImmersiveSpace';
import { ClarificationInbox } from './ClarificationInbox';
import { selfModelCopy } from './self_model_copy';

type PeriodData = { turns: RawUserTurn[]; candidates: CandidateWorkspace; model: SelfModelWorkspace; runs: BetaRun[] };
const refreshEvents = ['nous-data-changed', 'nous-semantics-changed', 'nous-candidate-changed', 'nous-model-changed', 'nous-questions-changed', 'focus'];

export function PeriodSynthesis({ locale, excludedIds = [] }: { locale: Locale; excludedIds?: string[] }) {
  const zh = locale === 'zh-CN', navigation = useSpaceNavigation(), modelCopy = selfModelCopy[locale];
  const counts = getMessages(locale).timeLens;
  const q = (cn: string, en: string) => zh ? cn : en;
  const selectId = useId();
  const [period, setPeriod] = useState<TimePeriod>('week');
  const [data, setData] = useState<PeriodData>();
  const [error, setError] = useState(false), [retry, setRetry] = useState(0);
  const boundary = useSyncExternalStore(interactionBoundary.subscribe, interactionBoundary.get, interactionBoundary.get);
  const allowOptional = canPublishPhilosophy(boundary);
  const reviewAllowed = boundary.reason !== 'CARE' && !boundary.assessing;

  useEffect(() => {
    let live = true, sequence = 0;
    function refresh() {
      const ticket = ++sequence;
      const current = () => live && ticket === sequence;
      setData(undefined);
      setError(false);
      void (async () => {
        // Native workspace reads reconcile source and Candidate invalidation.
        const candidates = await nativeCandidateStore.load();
        const [turns, model, beta] = await Promise.all([loadRawUserTurns(), nativeSelfModelStore.load(), nativeBetaStore.load()]);
        if (current()) setData({ turns, candidates, model, runs: beta.runs });
      })().catch(() => { if (current()) setError(true); });
    }
    refreshEvents.forEach(event => window.addEventListener(event, refresh));
    void Promise.resolve().then(() => { if (live) refresh(); });
    return () => { live = false; refreshEvents.forEach(event => window.removeEventListener(event, refresh)); };
  }, [retry]);

  const excludedKey = JSON.stringify(excludedIds);
  const result = useMemo(() => data && temporalPerspective(data.turns, data.model, data.candidates, data.runs,
    JSON.parse(excludedKey) as string[], period, allowOptional), [data, excludedKey, period, allowOptional]);
  const olderMonths = result?.olderMonths ?? [];
  const months = period !== 'week' && period !== 'month' && !olderMonths.includes(period) ? [period, ...olderMonths] : olderMonths;
  const dateTime = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
  const date = (timestamp: number) => <time dateTime={new Date(timestamp).toISOString()}>{dateTime.format(timestamp)}</time>;
  const month = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' });
  const confirmationCount = (result?.interpretations.filter(v => v.lifecycle === 'PENDING').length ?? 0)
    + (result?.pending.length ?? 0) + (result?.questions.length ?? 0);

  return <section className="period-synthesis time-lens">
    <label htmlFor={selectId}>{q('时间范围', 'Period')} </label>
    <select id={selectId} value={period} onChange={e => setPeriod(e.target.value as TimePeriod)}>
      <option value="week">{q('这一周', 'This week')}</option>
      <option value="month">{q('这个月', 'This month')}</option>
      {months.map(key => <option key={key} value={key}>{month.format(monthStart(key))}</option>)}
    </select>
    <p>{q('按记录保存时间和版本授权时间回看。经历发生的时间和理解的适用时段需另行查看。', 'Browse by when records were saved or versions were authorized. Open an entry for any reported experience dates and the scope of a saved understanding.')}</p>
    {!data && !error && <p role="status">{q('正在找回记录…', 'Loading records…')}</p>}
    {error && <p role="alert">{q('暂时无法回看这些记录。', 'These records could not be loaded right now.')} <button onClick={() => setRetry(v => v + 1)}>{q('重试', 'Retry')}</button></p>}
    {result && <>
      <h3>{q('这段时间保存的记录', 'Records saved in this period')}</h3>
      <p role="status">{formatCount(locale, result.records.length, counts.records)}</p>
      {!!result.records.length && <ul className="time-lens__entries">{result.records.map(record => <li key={record.id}>
        <small>{q('保存于 ', 'Saved ')}{date(record.submittedAtMs)}</small>
        <p>{record.text.replace(/\s+/gu, ' ').trim().slice(0, 160)}</p>
        <button onClick={() => navigation.openSource(record.id)}>{q('查看原始记录', 'Open original record')}</button>
      </li>)}</ul>}

      {(!!result.revisions.length || !!result.changes.length) && <section>
        <h3>{q('已记录的自我模型修订', 'Recorded Self Model revisions')}</h3>
        <ul className="time-lens__entries">{result.revisions.map(({ version, authorizedAt, revisionType }) => {
          const status = modelCopy.statuses[version.lifecycleStatus as keyof typeof modelCopy.statuses] ?? modelCopy.review;
          const describe = version.statement && !['INVALIDATED', 'REVIEW_REQUIRED'].includes(version.lifecycleStatus)
            && (!version.evidence.some(e => !e.valid) || version.authoredSourceRefs.length > 0);
          return <li key={version.versionId}>
            <small>{q('授权于 ', 'Authorized ')}{date(authorizedAt)} · {revisionType ? modelCopy.types[revisionType] : modelCopy.accepted}</small>
            <p>{q('目前状态 ', 'Status today ')}{status}</p>
            {describe && <p>{version.statement}</p>}
            {reviewAllowed && <button onClick={() => navigation.openModel(version.versionId)}>{q('查看此版本', 'Inspect this version')}</button>}
            {reviewAllowed && version.supersedes && result.authorizedVersionIds.has(version.supersedes) &&
              <button onClick={() => navigation.openModel(version.supersedes!)}>{q('查看此前版本', 'Inspect preceding version')}</button>}
          </li>;
        })}
        {result.changes.map(change => <li key={change.id}>
          <small>{date(change.timestamp)}</small>
          <p>{change.eventType === 'SELF_MODEL_CORRECTION_EVENT' ? q('记录了纠正', 'Correction recorded') :
            q('依据状态有变动', 'Evidence status changed')}</p>
        </li>)}</ul>
      </section>}

      {reviewAllowed && !!result.current.length && <details>
        <summary>{q('与这些记录相关的当前理解', 'Current understanding linked to these records')}</summary>
        <ul>{result.current.map(v => <li key={v.versionId}>{v.statement} <button onClick={() => navigation.openModel(v.versionId)}>{q('查看当前版本', 'Inspect current version')}</button></li>)}</ul>
      </details>}

      {allowOptional && <>
        {!!result.interpretations.length && <details>
          <summary>{q('这段时间提出的暂定理解', 'Provisional interpretations proposed in this period')}</summary>
          <ul className="time-lens__entries">{result.interpretations.map(v => <li key={v.nodeId}>
            <small>{q('提出于 ', 'Proposed ')}{date(v.createdAt)} · {v.lifecycle === 'ACCEPTED' ?
              q('你已认可措辞', 'Wording accepted') : v.lifecycle === 'DEFERRED' ? q('已暂缓', 'Deferred') : q('等待核对', 'Awaiting review')}</small>
            <p>{v.content?.statement}</p>
          </li>)}</ul>
          <button onClick={() => navigation.open('understandings')}>{q('查看这些理解', 'Review these interpretations')}</button>
        </details>}
        <h3>{q('需要我确认', 'For me to confirm')}</h3>
        {confirmationCount === 0 && <p>{period === 'week' ? q('这一周没有需要你确认的内容。', 'Nothing from this week needs your confirmation.') :
          period === 'month' ? q('这个月没有需要你确认的内容。', 'Nothing from this month needs your confirmation.') :
            q('这段时间没有内容等你确认。', 'Nothing from this period needs your confirmation.')}</p>}
        {!!result.pending.length && <details>
          <summary>{q('等待长期保留决定的建议', 'Suggestions awaiting long-term authorization')}</summary>
          <ul>{result.pending.map(p => <li key={p.id}>{p.statement}</li>)}</ul>
          <button onClick={() => navigation.open('model')}>{q('查看长期理解', 'Review long-term understanding')}</button>
        </details>}
        {!!result.questions.length && <details>
          <summary>{formatCount(locale, result.questions.length, counts.questions)}</summary>
          {result.questions.map(id => <ClarificationInbox key={id} locale={locale} sourceOnly={id} onReview={() => navigation.open('understandings')}/>)}
        </details>}
        {!!result.failures && <p>{formatCount(locale, result.failures, counts.failures)}</p>}
      </>}
    </>}
  </section>;
}
