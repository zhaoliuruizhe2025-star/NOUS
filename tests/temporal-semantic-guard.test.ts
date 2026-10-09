import { describe, expect, it } from 'vitest';
import { adaptSemanticWire, type WireV3 } from '../src/app/semantic_wire_v3';
import type { RawUserTurn } from '../src/app/raw_user_turn';

const source = (text: string): RawUserTurn => ({ id: 'synthetic-time', text, submittedAtMs: Date.parse('2026-10-09T12:00:00Z') });
type WireItem = NonNullable<WireV3['items']>[number];
function item(excerpt: string, temporalScope: 'past' | 'current' | 'future' | 'unspecified',
  overrides: Partial<WireItem> = {}): WireItem {
  return { id: 'stance', kind: 'opinion', perspective: 'user', modality: 'reported', temporalScope,
    endorsement: 'unknown', meaning: 'A source-grounded position', support: { sourceTurnId: 'synthetic-time', excerpt }, ...overrides };
}
function adapt(text: string, proposal: WireItem) {
  const wire: WireV3 = { sourceTurnId: 'synthetic-time', recommendedInteractionAction: 'NO_QUESTION', items: [proposal] };
  return adaptSemanticWire(wire, source(text));
}

describe('bounded temporal validation of a current-source proposal', () => {
  it('keeps two separately sourced past and current views', () => {
    const text = '2024年我认为努力能保证结果。到了2026年10月，现在我相信努力只能降低风险。';
    const wire: WireV3 = { sourceTurnId: 'synthetic-time', recommendedInteractionAction: 'NO_QUESTION', items: [
      item('2024年我认为努力能保证结果', 'past'),
      item('现在我相信努力只能降低风险', 'current', { id: 'current', kind: 'explicitBelief', endorsement: 'explicit' }),
    ] };
    expect(adaptSemanticWire(wire, source(text)).interpretation.items?.map(value => value.temporalScope)).toEqual(['past', 'current']);
  });
  it('rejects a direct present stance labeled future without rewriting the model output or raw source', () => {
    const text = '2024年我认为努力能保证结果。到了2026年10月，现在我相信努力只能降低风险。';
    const proposal = item('到了2026年10月，现在我相信努力只能降低风险', 'future', { kind: 'explicitBelief', endorsement: 'explicit' });
    expect(() => adapt(text, proposal)).toThrow('Temporal scope conflicts');
    expect(proposal.temporalScope).toBe('future');
    expect(source(text).text).toBe(text);
  });
  it('preserves an explicitly future plan', () => {
    const text = '现在我计划明年再申请。';
    expect(adapt(text, item(text, 'future', { kind: 'decision' })).interpretation.items?.[0].temporalScope).toBe('future');
  });
  it('does not redate a past speaker’s prediction about their future', () => {
    const text = '2024年我当时说，现在我相信到2028年会有变化。';
    expect(adapt(text, item(text, 'past')).interpretation.items?.[0].temporalScope).toBe('past');
  });
  it('keeps third-party attribution outside the user-current guard', () => {
    const text = '朋友说，现在我相信明年会改变。';
    expect(adapt(text, item('现在我相信明年会改变', 'future',
      { perspective: 'quotedThirdParty', modality: 'quoted', endorsement: 'none' })).interpretation.items?.[0].perspective).toBe('quotedThirdParty');
  });
  it('leaves an expression without a reliable time cue unspecified', () => {
    const text = '我觉得这件事可能有别的解释。';
    expect(adapt(text, item(text, 'unspecified')).interpretation.items?.[0].temporalScope).toBe('unspecified');
  });
});
