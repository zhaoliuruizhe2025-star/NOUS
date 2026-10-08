import type { Locale } from '../i18n';
import type { StoryAnswer, StoryKey, StoryWorkspace } from './story_calibration';

export type PortraitKind = 'reportedShift' | 'heldView' | 'decisionReason' | 'reportedResponse' | 'selfOtherDistinction';
export interface PortraitObservation {
  id: string;
  kind: PortraitKind;
  questionKey: StoryKey;
  sourceId: string;
  basis: string[];
  authority: 'USER_EXPLICIT_STATEMENT' | 'PROVISIONAL_SELF_UNDERSTANDING';
}

// Narrow, source-exact projections of relationships the user expressed. A missing match stays unknown.
// These rules do not assess personality, stability, or independent support.
const clauses = (text: string) => text.split(/[，,。！？；;\n.!?]/u).map(value => value.trim()).filter(Boolean);
function observation(answer: StoryAnswer, kind: PortraitKind, basis: string[], authority: PortraitObservation['authority']): PortraitObservation {
  return { id: `${answer.sourceId}:${kind}`, kind, questionKey: answer.questionKey, sourceId: answer.sourceId, basis, authority };
}
export function initialPortraitObservations(workspace: StoryWorkspace): PortraitObservation[] {
  const output: PortraitObservation[] = [];
  for (const answer of workspace.answers) {
    // Ambiguous quotation/hypothetical attribution remains raw context, never a projected claim.
    if (/(?:如果|假如|假设|假定|举个例子|suppose|what if|hypothetically|for example)|[“”「」"]/iu.test(answer.text)) continue;
    const parts = clauses(answer.text);
    // A comma after the reporting verb can detach its proposition. Leave this
    // source to semantic extraction rather than presenting a dangling clause.
    if(parts.some(part=>/(?:相信|认为|接受|觉得|明白|意识到|believe|think|accept)$/iu.test(part)))continue;
    const adjacent = (first: string | undefined, second: string | undefined) => !!first && !!second && parts.indexOf(second) === parts.indexOf(first) + 1;
    if (answer.questionKey === 'belief') {
      const past = parts.find(part => /^(?:以前|过去|原来)我.{0,65}(?:觉得|认为|相信|以为)/u.test(part) || /^(?:I used to|Earlier I|I once).{0,80}(?:believ|thought|assum)/iu.test(part));
      const current = parts.find(part => /^(?:(?:现在|后来|如今)我|我现在).{0,65}(?:相信|认为|接受|觉得|明白|意识到)/u.test(part) || /^(?:Now I|I now).{0,80}(?:believ|think|accept)/iu.test(part));
      if (past && current && adjacent(past, current)) output.push(observation(answer, 'reportedShift', [past, current], 'PROVISIONAL_SELF_UNDERSTANDING'));
      else if (current && !/不(?:再)?(?:相信|认为|接受)|(?:do not|don't|no longer) (?:believ|think|accept)/iu.test(current)) output.push(observation(answer, 'heldView', [current], 'USER_EXPLICIT_STATEMENT'));
    }
    if (answer.questionKey === 'decision') {
      const choice = parts.find(part => /^(?:我)?(?:最后|最终).{0,65}(?:选|决定|留下|放弃|拒绝)/u.test(part) || /^(?:I finally|In the end I|Finally I)\b.{0,80}\b(?:chose|decided|stayed|left|declined)\b/iu.test(part));
      const reason = parts.find(part => /^(?:因为|主要是因为|原因是)/u.test(part) || /^because\b/iu.test(part));
      if (choice && reason && adjacent(choice, reason)) output.push(observation(answer, 'decisionReason', [choice, reason], 'PROVISIONAL_SELF_UNDERSTANDING'));
    }
    if (answer.questionKey === 'uncertainty') {
      const surprise = parts.find(part => /^(?:我)?(?:没想到|出乎意料)/u.test(part) || /^I (?:didn't expect|did not expect)\b/iu.test(part));
      const response = parts.find(part => /^(?:所以我|于是我|后来我|当时我)(?:先|决定|尝试|调整|去|开始|停下来|接受|问|处理|应对)/u.test(part) || /^(?:So I|Then I|I decided to)\b/iu.test(part));
      if (surprise && response && adjacent(surprise, response)) output.push(observation(answer, 'reportedResponse', [surprise, response], 'PROVISIONAL_SELF_UNDERSTANDING'));
    }
    if (answer.questionKey === 'misunderstood') {
      const other = parts.find(part => /^(?:别人|他们|朋友|同事|家人).{0,65}(?:以为|觉得|认为|说)/u.test(part) || /^(?:People think|Others assume|My friends think)\b/iu.test(part));
      const self = parts.find(part => /^(?:其实我|但我|而我|我自己).{1,80}/u.test(part) || /^(?:But I|I actually)\b/iu.test(part));
      if (other && self && adjacent(other, self)) output.push(observation(answer, 'selfOtherDistinction', [other, self], 'PROVISIONAL_SELF_UNDERSTANDING'));
    }
  }
  return output;
}

export function portraitObservationText(value: PortraitObservation, locale: Locale): string {
  const [first, second] = value.basis;
  if (locale === 'zh-CN') {
    switch (value.kind) {
      case 'reportedShift': return `你描述了看法从「${first}」到「${second}」的变化。`;
      case 'heldView': return `你目前明确表达了「${first}」。`;
      case 'decisionReason': return `在这次决定中，你把「${second}」作为「${first}」的理由。`;
      case 'reportedResponse': return `面对「${first}」这次意外，你报告自己「${second}」。这只描述了这件事。`;
      case 'selfOtherDistinction': return `你区分了他人的看法「${first}」与你自己的说法「${second}」。`;
    }
  }
  switch (value.kind) {
    case 'reportedShift': return `You described a shift from “${first}” to “${second}.”`;
    case 'heldView': return `You explicitly said “${first}.”`;
    case 'decisionReason': return `In this decision, you gave “${second}” as a reason for “${first}.”`;
    case 'reportedResponse': return `For the surprise “${first},” you reported “${second}.” This is limited to that event.`;
    case 'selfOtherDistinction': return `You distinguished another person's view, “${first},” from your own account, “${second}.”`;
  }
}
