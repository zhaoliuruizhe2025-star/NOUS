import { useState } from "react";
import type { Locale } from "../i18n";
import { deleteStoryAnswer, storyKeys, saveStoryAnswer, type StoryKey, type StoryWorkspace } from "../app/story_calibration";
import { LivingSelfSpace } from "./LivingSelfSpace";
import { onboardingCopy } from "./onboarding_copy";

export function OnboardingContext({ initial, locale, onChange }: { initial: StoryWorkspace; locale: Locale; onChange: (value: StoryWorkspace) => void }) {
  const copy = onboardingCopy[locale], zh = locale === 'zh-CN';
  const [workspace, setWorkspace] = useState(initial), [editing, setEditing] = useState<StoryKey | null>(null);
  const [text, setText] = useState(""), [error, setError] = useState(false), [busy, setBusy] = useState(false);
  const apply = async (action: () => Promise<StoryWorkspace>) => {
    if (busy) return;
    setBusy(true); setError(false);
    try {
      const next = await action(); setWorkspace(next); onChange(next); setEditing(null);
      window.dispatchEvent(new Event('nous-data-changed'));
    } catch { setError(true); } finally { setBusy(false); }
  };
  return <section className="onboarding-context">
    <h1>{copy.settingsTitle}</h1><p>{copy.settingsBody}</p>
    <LivingSelfSpace locale={locale} portrait={workspace} initialOnly onOpen={()=>undefined}/>
    {storyKeys.map(key => {
      const answer = workspace.answers.find(item => item.questionKey === key);
      return <section key={key} className="onboarding-context__answer">
        <h2 id={'answer-' + key}>{copy.labels[key]}</h2>
        {answer && <p>{zh ? `首次回答 · 第${answer.revision}版${answer.revision > 1 ? ' · 你已修改' : ''}` : `Starting answer · revision ${answer.revision}`}</p>}
        {editing === key ? <>
          <textarea aria-labelledby={'answer-' + key} disabled={busy} value={text} onChange={event => setText(event.target.value)} />
          <div className="calibration-actions"><button className="primary-button" disabled={busy || !text.trim()} onClick={() => void apply(() => saveStoryAnswer(key, text))}>{copy.save}</button><button disabled={busy} className="text-button" onClick={() => setEditing(null)}>{copy.cancel}</button></div>
        </> : <>
          {answer ? <pre>{answer.text}</pre> : <p>{zh ? '还没有保存这段回答。' : 'No answer saved here yet.'}</p>}
          <div className="calibration-actions"><button disabled={busy} className="text-button" onClick={() => { setEditing(key); setText(answer?.text ?? ""); }}>{copy.edit}</button>{answer && <button disabled={busy} className="text-button" onClick={() => void apply(() => deleteStoryAnswer(key))}>{copy.removeConfirm}</button>}</div>
        </>}
      </section>;
    })}
    {error && <p role="alert">{copy.error}</p>}
  </section>;
}
