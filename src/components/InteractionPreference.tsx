import { useState } from 'react';
import type { Locale } from '../i18n';
import { saveInteractionPreference, deleteOnboardingAnswer, type OnboardingWorkspace } from '../app/onboarding';

export function InteractionPreference({ workspace, locale, onChange }: { workspace: OnboardingWorkspace; locale: Locale; onChange: (value: OnboardingWorkspace) => void }) {
  const answer = workspace.answers.find(a => a.questionKey === 'interaction');
  const [text, setText] = useState(answer?.text ?? ''), [busy, setBusy] = useState(false), [status, setStatus] = useState<'saved' | 'error' | null>(null);
  const zh = locale === 'zh-CN';
  async function apply(remove = false) {
    if (busy) return;
    setBusy(true); setStatus(null);
    try { const next = await (remove ? deleteOnboardingAnswer('interaction') : saveInteractionPreference(text)); onChange(next); setText(next.answers.find(a => a.questionKey === 'interaction')?.text ?? ''); setStatus('saved'); }
    catch { setStatus('error'); } finally { setBusy(false); }
  }
  return <section className="self-home__section interaction-preference">
    <h2>{zh ? '你希望怎样交流' : 'How you want to interact'}</h2>
    <p>{zh ? '在这里保留你希望NOUS怎样回应的说明，随时可以修改。当前保存为你的说明，不会自动改写推理或安全规则。' : 'Keep your preferences here and revise them anytime. These are saved as your instructions; they do not automatically rewrite reasoning or safety rules.'}</p>
    <label>{zh ? '交流偏好（可选）' : 'Interaction preferences (optional)'}<textarea value={text} disabled={busy} onChange={e => setText(e.target.value)} /></label>
    <div className="calibration-actions"><button disabled={busy || !text.trim()} onClick={() => void apply()}>{zh ? '保存偏好' : 'Save preferences'}</button>{answer && <button disabled={busy} onClick={() => void apply(true)}>{zh ? '删除这项偏好的所有版本' : 'Delete all versions of this preference'}</button>}</div>
    {status && <p role={status === 'error' ? 'alert' : 'status'}>{status === 'error' ? (zh ? '这次更改没有保存。请重试。' : 'This change was not saved. Please retry.') : (zh ? '已保存更改。' : 'Changes saved.')}</p>}
  </section>;
}
