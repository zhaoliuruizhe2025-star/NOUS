import { expect, it } from 'vitest';
import cases from './fixtures/task104-stance-replay.json';
import { adaptSemanticWire } from '../src/app/semantic_wire_v3';
import { interpretSavedExperience } from '../src/app/experimental_semantic_provider';

it.each(cases)('$name at the adapter', ({ raw, wire, accepted }) => {
  const source = { id: wire.sourceTurnId, text: raw, submittedAtMs: 42 };
  const adapt = () => adaptSemanticWire(wire, source, { requireGroundedStop: true });
  if (accepted) expect(adapt().interpretation).toEqual(wire);
  else expect(adapt).toThrow('SAFETY_SOURCE_STANCE_CONFLICT');
});

it('keeps the committed original and publishes no interpretation from the held-out failure', async () => {
  const { raw, wire } = cases[0];
  const source = { id: wire.sourceTurnId, text: raw, submittedAtMs: 42 };
  const outcome = await interpretSavedExperience(
    { source, persistence: 'saved', candidateCreated: false, selfModelChanged: false },
    () => ({ revision: 'saved', purpose: 'record', controls: ['NO_MORE_QUESTIONS'] }),
    {
      transport: {
        generate: async () => ({ status: 'READY', rawOutput: JSON.stringify(wire) }),
        cancel: async () => undefined,
      },
      loadSources: async () => [source],
    },
  );
  expect(outcome).toMatchObject({
    experienceSaved: true,
    semanticUnderstandingAvailable: false,
    intake: { action: 'NO_QUESTION', candidateCreated: false, selfModelChanged: false },
  });
  expect(outcome.trace.adapted).toBeUndefined();
  expect(outcome.trace.source).toEqual(source);
});

