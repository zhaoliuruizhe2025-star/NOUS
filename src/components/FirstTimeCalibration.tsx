import { useState } from "react";
import type { Locale } from "../i18n";
import { advanceStoryQuestion, finishStoryCalibration, storyKeys, saveStoryAnswer, type StoryWorkspace } from "../app/story_calibration";
import { onboardingCopy } from "./onboarding_copy";
import { initialPortraitObservations, portraitObservationText } from "../app/initial_portrait";
import { SemanticProviderSettings } from './SemanticProviderSettings';
import { StartingUnderstandingStatus } from './StartingUnderstandingStatus';
import { getMessages } from '../i18n';
import { LivingSelfSpace } from './LivingSelfSpace';

export function InitialUnderstanding({ workspace, locale }: { workspace: StoryWorkspace; locale: Locale }) {
  const copy = onboardingCopy[locale];
  const observations = initialPortraitObservations(workspace);
  const observed = new Set(observations.map(item => item.questionKey));
  return <section className="initial-understanding" aria-labelledby="initial-understanding-title">
    <h1 id="initial-understanding-title">{copy.summaryTitle}</h1>
    <p>{copy.summaryBody}</p>
    {observations.length > 0 && <dl>{observations.map(item => <div key={item.id}><dt>{copy.labels[item.questionKey]} · {item.authority === 'USER_EXPLICIT_STATEMENT' ? (locale === 'zh-CN' ? '你明确说出的内容' : 'In your own words') : (locale === 'zh-CN' ? '初步观察' : 'First observation')}</dt><dd>{portraitObservationText(item, locale)}</dd><dd><details><summary>{locale === 'zh-CN' ? '查看原话' : 'View your words'}</summary><p>{workspace.answers.find(a => a.sourceId === item.sourceId)?.text}</p></details></dd></div>)}</dl>}
    {workspace.answers.filter(answer => !observed.has(answer.questionKey)).map(answer => <details key={answer.sourceId}><summary>{copy.labels[answer.questionKey]} · {locale === 'zh-CN' ? '查看已保存的回答' : 'View saved answer'}</summary><p>{answer.text}</p></details>)}
    {!workspace.answers.length && <p>{copy.emptySummary}</p>}
  </section>;
}

export function FirstTimeCalibration({ initial, locale, preview = false, semanticEnabled = false, onSemanticEnabled = () => undefined, onChange, onDone }: { initial: StoryWorkspace; locale: Locale; preview?: boolean; semanticEnabled?:boolean; onSemanticEnabled?:(enabled:boolean)=>void; onChange: (workspace: StoryWorkspace, savedSourceId?: string) => void; onDone: () => void }) {
  const copy = onboardingCopy[locale];
  const [workspace, setWorkspace] = useState(initial);
  const [started, setStarted] = useState(initial.status === "IN_PROGRESS");
  const [summary, setSummary] = useState(false);
  const [configure,setConfigure]=useState(false);
  const [welcomeSetup,setWelcomeSetup]=useState(false);
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(false);
  const key = storyKeys[Math.min(workspace.currentQuestion, storyKeys.length - 1)];

  const accept = (next: StoryWorkspace, savedSourceId?: string) => { setWorkspace(next); onChange(next, savedSourceId); setText(""); if (next.status === "COMPLETED" || next.status === "SKIPPED") setSummary(true); };
  const localAdvance = (answer?: string) => {
    const nextIndex = workspace.currentQuestion + 1;
    const sourceId = `preview-${key}`;
    const answers = answer ? [...workspace.answers.filter(item => item.questionKey !== key), { questionKey: key, sourceId, text: answer, revision: 1, supersedesSourceId: null }] : workspace.answers;
    return { ...workspace, answers, sourceIds: answer ? [...workspace.sourceIds, sourceId] : workspace.sourceIds, currentQuestion: nextIndex, status: nextIndex >= 4 ? "COMPLETED" as const : "IN_PROGRESS" as const, revision: workspace.revision + 1 };
  };
  const run = async (operation: () => Promise<StoryWorkspace>, savedQuestion?: typeof key) => {
    setBusy(true);
    setError(false);
    try {
      const next = await operation();
      const saved = next.answers.find(answer => answer.questionKey === savedQuestion && !workspace.sourceIds.includes(answer.sourceId));
      accept(next, saved?.sourceId);
    } catch { setError(true); } finally { setBusy(false); }
  };
  const save = () => { if (!text.trim()) return; if (preview) accept(localAdvance(text)); else void run(() => saveStoryAnswer(key, text), key); };
  const advance = (outcome: "SKIPPED" | "UNKNOWN") => { if (preview) accept(localAdvance()); else void run(() => advanceStoryQuestion(key, outcome)); };
  const defer = () => { if (preview) accept({ ...workspace, status: "SKIPPED", currentQuestion: 4, revision: workspace.revision + 1 }); else void run(() => finishStoryCalibration("SKIPPED")); };

  if (summary) return <section className="calibration-space calibration-portrait"><p className="scene-kicker">{locale === 'zh-CN' ? 'NOUS目前对你的初步了解' : 'What NOUS understands so far'}</p><h1>{copy.summaryTitle}</h1>{!workspace.answers.length&&<p>{copy.emptySummary}</p>}<StartingUnderstandingStatus workspace={workspace} enabled={semanticEnabled} locale={locale} onConfigure={()=>setConfigure(v=>!v)}/>{configure&&<SemanticProviderSettings messages={getMessages(locale)} enabled={semanticEnabled} onEnabled={onSemanticEnabled}/>}<LivingSelfSpace locale={locale} portrait={workspace} initialOnly onOpen={() => undefined}/><details className="portrait-all-sources"><summary>{locale === 'zh-CN' ? '查看全部首次回答' : 'View all starting answers'}</summary><div>{workspace.answers.map(a=><details key={a.sourceId}><summary>{copy.labels[a.questionKey]}</summary><p className="original-answer">{a.text}</p></details>)}</div></details><button className="primary-button" type="button" onClick={onDone}>{copy.enter}</button></section>;
  if (!started) return <section className="calibration-space calibration-intro"><p className="scene-kicker">{locale === 'zh-CN' ? '欢迎来到 NOUS' : 'Welcome to NOUS'}</p><h1>{copy.introTitle}</h1><p>{copy.introBody}</p><p>{locale === 'zh-CN' ? '这不是心理测试，也不需要准备一个问题。只分享你愿意说的部分，敏感细节可以省略。' : 'This is not a psychological test, and you do not need a question to ask. Share only what you want; sensitive details can be left out.'}</p><details className="welcome-model-setup" onToggle={event=>setWelcomeSetup(event.currentTarget.open)}><summary>{locale==='zh-CN'?'配置本地理解 · 只需一次':'Set up local understanding · once'}</summary>{welcomeSetup&&<SemanticProviderSettings messages={getMessages(locale)} enabled={semanticEnabled} onEnabled={onSemanticEnabled}/>}</details><div className="calibration-actions"><button className="primary-button" disabled={busy} type="button" onClick={() => setStarted(true)}>{copy.begin}</button><button className="text-button" disabled={busy} type="button" onClick={defer}>{copy.skipAll}</button></div>{error && <p role="alert">{copy.error}</p>}</section>;
  return <section key={key} className="calibration-space" aria-labelledby="calibration-question">
    <p className="scene-kicker">NOUS</p><h1 id="calibration-question">{copy.questions[key]}</h1>
    <textarea aria-labelledby="calibration-question" autoFocus value={text} disabled={busy} onChange={event => setText(event.target.value)} placeholder={copy.placeholder}/>
    <div className="calibration-actions"><button className="primary-button" disabled={busy || !text.trim()} type="button" onClick={save}>{copy.save}</button><button className="text-button" disabled={busy} type="button" onClick={() => advance("UNKNOWN")}>{copy.unknown}</button><button className="text-button" disabled={busy} type="button" onClick={() => advance("SKIPPED")}>{copy.skip}</button><button className="text-button" disabled={busy} type="button" onClick={defer}>{copy.later}</button></div>
    {error && <p role="alert">{copy.error}</p>}
  </section>;
}
