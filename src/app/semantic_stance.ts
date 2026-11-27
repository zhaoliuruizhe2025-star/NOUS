import rules from './semantic_provider_assets/stance-boundaries.json';

type Span = { start: number; end: number; text: string };
type Item = { meaning: string; perspective: string; modality: string; endorsement?: string; support: { excerpt: string } };

const pattern = (source: string) => new RegExp(source, 'iu');
const clause = new RegExp(rules.clause, 'gu');
const independentClause = new RegExp(rules.independentClause, 'gu');
const quoted = new RegExp(rules.quote, 'giu');
const refusal = pattern(rules.inference);
const reported = pattern(rules.reported);
const negative = pattern(rules.negative);
const uncertainty = pattern(rules.uncertainty);
const certainty = pattern(rules.certainty);
const disavowal = pattern(rules.disavowal);
const stance = pattern(rules.stance);
const lead = pattern(rules.lead);
const contractions: Readonly<Record<string, string>> = rules.contractions;

function spans(text: string, expression: RegExp): Span[] {
  return Array.from(text.matchAll(expression), m => {
    const start = m.index + m[0].length - m[0].trimStart().length;
    const value = m[0].trim();
    return { start, end: start + value.length, text: value };
  }).filter(span => span.text.length > 0);
}

function normalized(text: string): string {
  return text.trim().toLowerCase().replace(lead, '').replace(/[.!?。！？]+$/u, '')
    .replace(/’/gu, "'").replace(/\b[a-z]+(?:'[a-z]+)?\b/gu, word => contractions[word] ?? word)
    .replace(/\byou\b/gu, 'i').replace(/\byour\b/gu, 'my')
    .replace(/\s+/gu, ' ').trim()
    .replace(/^i are /u, 'i am ').replace(/^i were /u, 'i was ').replace(/^你/u, '我').replace(/^i prefer (?:having|to have) /u, 'i prefer ');
}

const overlaps = (left: Span, right: Span) => left.start < right.end && right.start < left.end;

function opposed(source: string, meaning: string): boolean {
  const a = stance.exec(source), b = stance.exec(meaning);
  if (!a || !b || (a[3] ?? a[6]) !== (b[3] ?? b[6])) return false;
  const from = a[2] ?? a[5], to = b[2] ?? b[5];
  if (from === to && Boolean(a[1] ?? a[4]) !== Boolean(b[1] ?? b[4])) return true;
  return rules.opposingStances.some(([x, y]) => (x === from && y === to) || (y === from && x === to));
}

function samePredicate(left: string, right: string): boolean {
  const chineseAspect = (text: string) => text.replace(/([\u3400-\u9fff])了(?=[\u3400-\u9fff])/u, '$1');
  if (chineseAspect(left) === chineseAspect(right)) return true;
  const words = /^([a-z]+)( .*)$/u;
  const a = words.exec(left), b = words.exec(right);
  if (!a || !b || a[2] !== b[2]) return false;
  const inflects = (base: string, form: string) =>
    form === base + 's' || form === base + 'ed' || (base.endsWith('e') && form === base + 'd');
  return inflects(a[1], b[1]) || inflects(b[1], a[1]);
}

function unlicensedReversal(source: string, meaning: string, modality: string): boolean {
  if (opposed(source, meaning)) return true;
  const direct = (text: string) => text.replace(/^(?:i |我)/u, '');
  const negativeScope = (text: string) => {
    const m = negative.exec(text);
    return m?.[1] ?? m?.[2];
  };
  const sourceNegative = negativeScope(source), meaningNegative = negativeScope(meaning);
  if (sourceNegative && !meaningNegative && samePredicate(sourceNegative, direct(meaning))) return true;
  if (meaningNegative && !sourceNegative && samePredicate(meaningNegative, direct(source))) return true;

  if (modality !== 'reported') return false;
  const unknown = uncertainty.exec(source);
  const complement = unknown?.[1] ?? unknown?.[2] ?? unknown?.[3];
  if (!complement || uncertainty.test(meaning)) return false;
  const stripNot = (text: string) => text.replace(/\bnot /u, '');
  return stripNot(complement) === stripNot(meaning.replace(certainty, ''));
}

/** A bounded check on explicit operators and their cited clauses. An exact excerpt alone
 * does not authorize a paraphrase that changes the operator, scope or speaker. */
export function conflictsWithSourceStance(raw: string, item: Item): boolean {
  const excerpt = item.support.excerpt;
  if (!excerpt) return false;
  const sentences = spans(raw, clause);
  const segments = spans(raw, independentClause);
  const attribution = [...spans(raw, quoted)];
  const refusals: Span[] = [];
  // An explicit quotation ends at its closing mark, even if the user's own stance follows.
  for (const sentence of sentences) {
    const parts = segments.filter(part => overlaps(part, sentence));
    const refusalPart = parts.find(part => refusal.test(part.text));
    if (refusalPart) refusals.push({ ...refusalPart, end: sentence.end,
      text: raw.slice(refusalPart.start, sentence.end) });
  }
  for (const part of segments) {
    if (reported.test(part.text) && !attribution.some(quote => overlaps(quote, part))) attribution.push(part);
  }
  const protectedScope = [...refusals, ...attribution];
  const meaning = normalized(item.meaning);
  for (let start = raw.indexOf(excerpt); start >= 0; start = raw.indexOf(excerpt, start + excerpt.length)) {
    const support = { start, end: start + excerpt.length, text: excerpt };
    const cited = segments.filter(part => overlaps(part, support));
    const independent = cited.some(part => part.start >= support.start && part.end <= support.end &&
      !protectedScope.some(scope => overlaps(part, scope)) && normalized(part.text) === meaning);
    if (independent) continue;
    if (refusals.some(scope => overlaps(scope, support)) &&
        !(item.perspective === 'user' && refusals.some(scope => scope.start >= support.start &&
          scope.end <= support.end && normalized(scope.text) === meaning))) return true;
    if (attribution.some(scope => overlaps(scope, support))) {
      const separateDisavowal = item.perspective === 'user' && disavowal.test(meaning) &&
        cited.some(part => part.start >= support.start && part.end <= support.end &&
          !attribution.some(scope => overlaps(scope, part)) && disavowal.test(normalized(part.text)));
      if (!separateDisavowal && (item.perspective !== 'quotedThirdParty' || item.endorsement === 'explicit')) return true;
    }
    if (item.perspective === 'user' &&
        cited.some(part => unlicensedReversal(normalized(part.text), meaning, item.modality))) return true;
  }
  return false;
}

