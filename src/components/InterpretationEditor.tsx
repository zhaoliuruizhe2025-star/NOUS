import { useSpaceDraft, useSpaceInteraction } from './SpaceInteraction';
import { useState } from 'react';
import type { Locale } from '../i18n';
import type { LivingNode } from '../app/living_self';
import { reviewInterpretation, type InterpretationReview, type ReadingCategory } from '../app/interpretation_review';
import { interpretationCopy } from './interpretation_copy';

export function InterpretationEditor({ node, history, locale, onSaved }: { node: LivingNode; history: InterpretationReview[]; locale: Locale; onSaved: (reviews: InterpretationReview[]) => void }) {
  const c = interpretationCopy[locale];
  const [editing, setEditing] = useState<'text' | 'category'>(), [text, setText] = useState(node.statement);
  const [category, setCategory] = useState<ReadingCategory>(node.review?.category ?? node.category ?? (['belief','opinion','thought','portrait'].includes(node.kind) ? node.kind as ReadingCategory : 'unknown'));
  const [busy, setBusy] = useState(false), [error, setError] = useState(false), [saved, setSaved] = useState(false);
  const revisions = history.filter(r => r.nodeId === node.id);
  const currentCategory:ReadingCategory=node.review?.category??node.category??(['belief','opinion','thought','portrait'].includes(node.kind)?node.kind as ReadingCategory:'unknown');
  const {request}=useSpaceInteraction();
  useSpaceDraft(!!editing && (text!==node.statement || category!==currentCategory),()=>{setEditing(undefined);setText(node.statement);setCategory(currentCategory);});
  async function save(action: InterpretationReview['action']) {
    if (busy) return;
    setBusy(true); setError(false); setSaved(false);
    try {
      const result = await reviewInterpretation(node, history, action, action === 'CORRECT' ? text : node.statement, ['CORRECT','RECLASSIFY'].includes(action)?category:currentCategory);
      onSaved(result); setEditing(undefined); setSaved(true);
      window.dispatchEvent(new Event('nous-data-changed'));
    } catch { setError(true); } finally { setBusy(false); }
  }
  return <section className="interpretation-editor" aria-busy={busy}>
    <p>{c.categories[editing ? category : currentCategory]}</p>
    <div className="self-model__actions">
      {node.review?.action!=='CONFIRM'&&node.review?.action!=='CORRECT'&&<button disabled={busy} onClick={() => request(()=>void save('CONFIRM'))}>{c.confirm}</button>}
      <details className="interpretation-editor__more"><summary>{locale==='zh-CN'?'纠正或拒绝':'Correct or reject'}</summary>
        <button disabled={busy} onClick={() => request(() => { setText(node.statement); setCategory(currentCategory); setEditing('text'); setSaved(false); })}>{c.correct}</button>
        <button disabled={busy} onClick={() => request(()=>void save('REJECT'))}>{c.reject}</button>
        <button disabled={busy} onClick={() => request(() => { setCategory(currentCategory); setEditing('category'); setSaved(false); })}>{c.classification}</button>
      </details>
    </div>
    {editing && <form onSubmit={e => { e.preventDefault(); void save(editing === 'text' ? 'CORRECT' : 'RECLASSIFY'); }}>
      {editing === 'text' && <><p>{c.help}</p><label>{c.correction}<textarea autoFocus value={text} onChange={e => setText(e.target.value)} required disabled={busy}/></label></>}
      <label>{c.classification}<select value={category} onChange={e => setCategory(e.target.value as ReadingCategory)} disabled={busy}>{Object.entries(c.categories).map(([key,label]) => <option key={key} value={key}>{label}</option>)}</select></label>
      <button disabled={busy || !text.trim()}>{editing === 'text' ? c.save : c.saveCategory}</button><button type="button" disabled={busy} onClick={() => request(()=>setEditing(undefined))}>{c.cancel}</button>
    </form>}
    {error && <p role="alert">{c.failed}</p>}{saved && <p role="status">{c.saved}</p>}
    <details><summary>{c.history}</summary><h4>{c.understanding}</h4><p>{revisions[0]?.originalStatement ?? node.statement}</p>{revisions.map(r => <div key={r.revision}><p>{new Date(r.createdAtMs).toLocaleString(locale)} · {c.categories[r.category]} · {r.action === 'REJECT' ? c.rejected : r.action === 'CONFIRM' ? c.confirmed : r.action === 'CORRECT' ? c.corrected : c.reclassified}</p><p>{r.statement}</p></div>)}</details>
  </section>;
}
