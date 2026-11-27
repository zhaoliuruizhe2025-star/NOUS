export type PriorityIndex = 0 | 1;

export interface PathOption {
  title: string;
  benefit?: PriorityIndex;
  cost?: PriorityIndex;
}

export interface PathDraft {
  context: string;
  options: [PathOption, PathOption];
  priorities: [string, string];
}

export interface PastDecision {
  id: string;
  description: string;
  recordedAtMs: number;
  reportedDate?: string | null;
  outcomes: { id: string; description: string; recordedAtMs: number; reportedDate?: string | null }[];
}

function normalized(text: string) {
  return text.trim().normalize('NFKC').toLowerCase().replace(/\s+/gu, ' ');
}

export function canCompare({options}: PathDraft) {
  const [first, second] = options.map(({title}) => normalized(title));
  return !!first && !!second && first !== second;
}

export function comparePaths(draft: PathDraft) {
  const priorities = draft.priorities.map(value => value.trim());
  const options = draft.options.map(option => ({
    title: option.title.trim(),
    benefit: option.benefit === undefined ? '' : priorities[option.benefit],
    cost: option.cost === undefined ? '' : priorities[option.cost],
  }));
  const [first, second] = options;
  const priorityConflict = !!first.benefit && !!first.cost &&
    normalized(first.benefit) !== normalized(first.cost) &&
    normalized(first.benefit) === normalized(second.cost) &&
    normalized(first.cost) === normalized(second.benefit);
  return { context: draft.context.trim(), options, priorityConflict };
}
import type { Locale } from '../i18n';
import { careGuidanceText, careIntent, fallbackCare, nativeCare, type CareKind } from './care_response';


const careOrder: Record<CareKind, number> = { SAFETY: 3, PRESENCE: 2, CHECK_IN: 2, ORDINARY: 1, NONE: 0 };

export async function checkPathCare(draft: PathDraft, locale: Locale) {
  const fields = [draft.context, ...draft.options.map(option => option.title), ...draft.priorities]
    .map(field => field.trim()).filter(Boolean);
  const intents = fields.map(careIntent);
  const quiet = intents.some(intent => intent.noReply);
  const paused = intents.some(intent => intent.noAnalysis);
  const direct = intents.map(intent => fallbackCare(
    paused && intent.signal === 'CHECK_IN' && intent.presence ? { ...intent, signal: 'PRESENCE' } : intent,
  ));
  const immediate = intents.findIndex(intent => intent.signal === 'IMMEDIATE');
  if (immediate >= 0) return { reply: { ...direct[immediate], text: careGuidanceText(direct[immediate], locale) }, blocked: true };
  if (quiet) return { blocked: true, silent: true };
  // Route each field independently so a quotation or attribution in another
  // field cannot mask a Care signal. Ordinary relief permits explicit comparison.
  const checked = await Promise.allSettled(fields.map(nativeCare));
  const replies = [...direct, ...checked.flatMap(result => result.status === 'fulfilled' ? [result.value] : [])]
    .filter(reply => !paused || reply.kind !== 'CHECK_IN');
  const priority = replies.sort((a, b) => careOrder[b.kind] - careOrder[a.kind])[0];
  if (priority && careOrder[priority.kind] >= 2) return { reply: { ...priority, text: careGuidanceText(priority, locale) }, blocked: true };
  if (paused) return { blocked: true };
  if (checked.some(result => result.status === 'rejected')) throw Error('LIFE_PATHS_CARE_UNAVAILABLE');
  return { blocked: false };
}
