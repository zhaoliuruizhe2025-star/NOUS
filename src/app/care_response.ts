import { invoke } from '@tauri-apps/api/core';
import type { Locale } from '../i18n';
import copy from './care_copy.json';
import rules from './care_rules.json';

export type CareKind = 'SAFETY' | 'PRESENCE' | 'ORDINARY' | 'CHECK_IN' | 'NONE';
type CareSignal = keyof typeof copy;
export type CareGuidance = Readonly<{ kind: CareKind; signal?: CareSignal }>;
const responses = rules.responses.map(({ signal, pattern }) => ({ signal: signal as CareSignal, pattern: new RegExp(pattern, 'u') }));
const reported = new RegExp(rules.reported, 'u');
const noReply = new RegExp(rules.noReply, 'u');
const noAnalysis = /^(?:no analysis(?: please)?$|(?:(?:please|now|for now)\s+){0,2}(?:don't|do not|stop|hold off on)\s+(?:analy[sz](?:e|ing)|interpret(?:ing)?|explain(?:ing)?)\b|(?:(?:请|麻烦你|现在|先|这次|暂时|please)\s*){0,3}(?:别|不要|不必|不用|停止|暂停)(?:再)?(?:替我|对我|给我)?(?:分析|解释|解读|剖析))/u;
const pauseInteraction = /^(?:(?:(?:please|let's|let us|can we|could we|i (?:want|need) to)\s+){0,2}(?:pause|stop)(?:\s+(?:this conversation|here|now|for now|for a moment))?|(?:(?:请|麻烦你|我们|我(?:想|希望)|可以|先|暂时|现在|这次)\s*){0,3}(?:暂停(?:对话)?|停一停|停一下|停下|到这里(?:就好)?)(?:一下|吧|就好|就行)?)$/u;
const quoteEnds: Readonly<Record<string, string>> = { '"': '"', '“': '”', '‘': '’', '「': '」', '『': '』' };

function directClauses(text: string) {
  // Remove quoted spans before splitting. Punctuation inside a quote must not
  // turn its second sentence into a direct statement by the current speaker.
  let unquoted = '';
  let close: string | undefined;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (close) {
      if (ch === close && (!["'", '’'].includes(ch) || !/[a-z]/iu.test(text[i + 1] ?? ''))) {
        close = undefined;
        // A quoted sentence's closing punctuation can also end the report.
        if (/[。.!！?？]/u.test(text[i - 1])) unquoted += '.';
      }
    } else {
      close = quoteEnds[ch] ?? (ch === "'" && (i === 0 || /[\s:：([{]/u.test(text[i - 1])) ? "'" : undefined);
      unquoted += close ? ' ' : ch;
    }
  }
  return unquoted.toLowerCase().replace(/’/gu, "'").split(/[。.!！?？]/u)
    .map(sentence => sentence.trim()).filter(sentence => !reported.test(sentence))
    .flatMap(sentence => {
      let direct = true;
      return sentence.split(/[，,；;\n]/u).map(part => {
        const clause = part.trim();
        const item = { clause, direct };
        // A silence override requires its own clause. Only an exact no-reply
        // instruction can introduce it without a separate sentence.
        direct = direct && noReply.test(clause);
        return item;
      });
    })
    .filter(({ clause }) => clause && !reported.test(clause));
}

export function careIntent(text: string) {
  const clauses = directClauses(text);
  const match = (pattern: RegExp, requireDirect = false) => clauses.some(({ clause, direct }) => (!requireDirect || direct) && pattern.test(clause));
  return {
    signal: responses.find(rule => match(rule.pattern, rule.signal === 'IMMEDIATE'))?.signal,
    noReply: match(noReply),
    noAnalysis: match(noAnalysis) || match(pauseInteraction),
    presence: match(responses.find(rule => rule.signal === 'PRESENCE')!.pattern),
  };
}

export type CareIntent = ReturnType<typeof careIntent>;
export const safetySignal = (intent: CareIntent) => intent.signal === 'IMMEDIATE' || intent.signal === 'SAFETY';

function guidanceFor(signal?: CareSignal): CareGuidance {
  if (!signal) return { kind: 'NONE' };
  const kind = signal === 'IMMEDIATE' || signal === 'SAFETY' ? 'SAFETY'
    : signal === 'PRESENCE' || signal === 'CHECK_IN' ? signal : 'ORDINARY';
  return { kind, signal };
}

export function fallbackCare(intent: CareIntent): CareGuidance {
  return guidanceFor(intent.signal);
}

export function careGuidanceText(guidance: CareGuidance, locale: Locale): string | undefined {
  return guidance.signal && copy[guidance.signal][locale];
}

export async function nativeCare(text: string): Promise<CareGuidance> {
  const reply = await invoke<{ kind: string; signal?: CareSignal | null }>('care_route', { text });
  if (!reply || (reply.signal != null && !Object.prototype.hasOwnProperty.call(copy, reply.signal))) {
    throw Error('CARE_REPLY_FORMAT');
  }
  const guidance = guidanceFor(reply.signal ?? undefined);
  if (guidance.kind !== reply.kind) throw Error('CARE_REPLY_FORMAT');
  return guidance;
}
