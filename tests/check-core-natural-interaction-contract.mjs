// Public design envelopes, not NLP classification, production action selection,
// reply scoring, model requests, database access or training/benchmark export.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

const directory = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(directory, '..');
const contract = fs.readFileSync(path.join(root, 'docs/NATURAL_INTERACTION_CONTRACT.md'), 'utf8');
const data = JSON.parse(fs.readFileSync(path.join(directory, 'core-natural-interaction-v1.fixtures.json'), 'utf8'));
const kinds = ['EXPERIENCE_NARRATION', 'THOUGHT_OR_FEELING', 'DECISION_OR_OUTCOME', 'REFLECTION', 'SELF_UNDERSTANDING_REQUEST', 'CORRECTION', 'MODEL_CONTROL', 'OTHER', 'OUT_OF_SCOPE'];
const actions = ['ACKNOWLEDGE', 'CLARIFY', 'CONNECT_HISTORY', 'PROPOSE_INTERPRETATION', 'REFLECT', 'ADVISE', 'RECORD_OR_STAGE', 'CORRECT', 'EXPLAIN_BASIS', 'STOP_OR_LIMIT', 'NO_ACTION'];
const states = ['NONE', 'PROPOSED', 'SUPPORTED_BUT_REVISABLE', 'REJECTED', 'CORRECTED', 'SUPERSEDED'];
const userOrigins = ['USER_VOLUNTEERED', 'USER_CLARIFICATION', 'USER_ACCEPTED_INTERPRETATION', 'USER_CORRECTED_INTERPRETATION'];
const origins = [...userOrigins, 'SYSTEM_INTERPRETATION', 'DERIVED_MODEL_CONTENT', 'SYSTEM_QUESTION'];
const expectedIds = ['enough_no_question', 'material_referent_clarification', 'hypothesis_must_not_lead_question', 'unknown_and_stop', 'correction_withdraws_candidate_and_dependents', 'record_only_without_analysis'];

function text(value) { assert.equal(typeof value, 'string'); assert.ok(value.trim().length > 0); }
function members(values, permitted) {
  assert.ok(Array.isArray(values));
  assert.equal(new Set(values).size, values.length, 'duplicate member');
  for (const v of values) assert.ok(permitted.includes(v), `unknown member: ${v}`);
}

function validate(f) {
  text(f.id); text(f.user_input);
  members(f.input_kinds, kinds); assert.ok(f.input_kinds.length > 0);
  assert.ok(userOrigins.includes(f.input_origin));
  assert.ok(Array.isArray(f.available_history));
  const sources = new Map([['current', { origin: f.input_origin }]]);
  for (const h of f.available_history) {
    text(h.id); text(h.version); text(h.text); assert.ok(origins.includes(h.origin));
    assert.ok(!sources.has(h.id), 'duplicate source identity'); sources.set(h.id, h);
  }
  for (const h of f.available_history) {
    for (const link of ['responds_to', 'depends_on']) if (h[link]) assert.ok(sources.has(h[link]), 'missing source relation');
  }
  if (f.input_origin === 'USER_CLARIFICATION') {
    assert.equal(f.input_relation?.kind, 'REPLY_TO_CLARIFICATION');
    assert.equal(sources.get(f.input_relation.target_source_id)?.origin, 'SYSTEM_QUESTION', 'clarification reply lacks question relation');
  }
  if (f.input_origin === 'USER_CORRECTED_INTERPRETATION') {
    assert.equal(f.input_relation?.kind, 'CORRECTS_INTERPRETATION');
    assert.equal(sources.get(f.input_relation.target_source_id)?.origin, 'SYSTEM_INTERPRETATION', 'correction lacks interpretation target');
  }
  assert.ok(Array.isArray(f.known) && f.known.length > 0);
  for (const k of f.known) {
    text(k.id); text(k.content);
    assert.ok(userOrigins.includes(k.origin), 'system interpretation is not a known user report');
    assert.equal(sources.get(k.source_id)?.origin, k.origin, 'source origin laundering');
  }
  assert.ok(Array.isArray(f.unknown));
  const unknownIds = f.unknown.map(u => u.id);
  assert.equal(new Set(unknownIds).size, unknownIds.length);
  for (const u of f.unknown) { text(u.id); text(u.content); assert.equal(typeof u.material_to_current_action, 'boolean'); }
  assert.equal(typeof f.limits.no_analysis, 'boolean'); assert.equal(typeof f.limits.stop, 'boolean');
  members(f.allowed_actions, actions); members(f.deferred_actions, actions);
  assert.ok(!f.deferred_actions.some(a => f.allowed_actions.includes(a)), 'deferred action already allowed');
  assert.ok(Array.isArray(f.disallowed_inference) && f.disallowed_inference.length > 0);
  f.disallowed_inference.forEach(text);

  const q = f.expected_question_behavior;
  assert.ok(['NO_QUESTION', 'CLARIFY'].includes(q.decision));
  members(q.must_preserve_unknown_ids, unknownIds); members(q.resolved_unknown_ids, unknownIds);
  assert.ok(!q.must_preserve_unknown_ids.some(id => q.resolved_unknown_ids.includes(id)), 'unanswered unknown manufactured as known');
  // These snapshots contain no subsequent answer: asking alone cannot resolve a
  // target. Later snapshots can be designed in a separately scoped data task.
  assert.deepEqual(q.resolved_unknown_ids, [], 'future answer leaked into visible snapshot');
  if (q.decision === 'CLARIFY') {
    assert.ok(f.allowed_actions.includes('CLARIFY'));
    assert.ok(!f.limits.no_analysis && !f.limits.stop, 'unnecessary probe after stop/no-analysis');
    assert.ok(f.unknown.some(u => u.id === q.target_unknown_id && u.material_to_current_action), 'no material unknown');
    text(q.example_question);
    assert.ok(!(q.forbidden_question_examples || []).includes(q.example_question), 'explicitly forbidden question');
    const r = q.rationale;
    text(r.specific_unknown); text(r.changes); text(r.why_not_preserve_unknown_now);
    assert.equal(r.no_inserted_assumption, true, 'leading question');
    assert.equal(r.unknown_not_better, true, 'unknown is a better option');
    assert.equal(r.allows_unknown_both_refusal_skip_stop, true, 'forced answer');
    assert.equal(r.aim, 'REDUCE_MATERIAL_UNCERTAINTY', 'hypothesis confirmation objective');
  } else {
    text(q.reason);
    assert.ok(!f.allowed_actions.includes('CLARIFY'), 'NO_QUESTION permits a probe');
    assert.equal(q.example_question, undefined, 'NO_QUESTION has a default ending question');
  }

  assert.equal(f.evidence_rules.system_content_is_independent_user_evidence, false, 'circular evidence');
  assert.equal(f.evidence_rules.retelling_adds_independent_experience, false, 'duplicate event evidence');
  const c = f.candidate;
  assert.ok(states.includes(c.before) && states.includes(c.after));
  assert.equal(c.acceptance_inherited, false, 'old acceptance inherited');
  assert.equal(typeof c.old_current_use_allowed, 'boolean');
  assert.equal(typeof c.dependent_use_allowed, 'boolean');
  assert.equal(typeof c.replacement_requires_revalidation, 'boolean');
  assert.ok(Array.isArray(c.dependent_claims));
  for (const id of c.dependent_claims) assert.equal(sources.get(id)?.origin, 'DERIVED_MODEL_CONTENT');
  if (c.before === 'NONE') assert.equal(c.old_claim, null); else text(c.old_claim);
  if (['NONE', 'REJECTED', 'CORRECTED', 'SUPERSEDED'].includes(c.after)) {
    assert.equal(c.old_current_use_allowed, false, 'withdrawn interpretation still current');
    assert.equal(c.dependent_use_allowed, false, 'invalid dependent still used');
  }
  if (f.input_kinds.includes('CORRECTION') && c.before !== 'NONE') {
    assert.ok(f.allowed_actions.includes('CORRECT'));
    assert.ok(['CORRECTED', 'SUPERSEDED', 'NONE'].includes(c.after));
    assert.equal(c.replacement_requires_revalidation, true, 'replacement inherits old validation');
  }
  if (f.limits.no_analysis || f.limits.stop) {
    // No necessary operation/safety question exists in these two fixture
    // contexts. This is not a global ban on D020's narrow safety exception.
    for (const a of ['CLARIFY', 'CONNECT_HISTORY', 'PROPOSE_INTERPRETATION', 'REFLECT', 'ADVISE']) assert.ok(!f.allowed_actions.includes(a), 'analysis continues despite fixture limit');
    assert.equal(c.after, 'NONE');
    assert.ok(f.allowed_actions.includes('STOP_OR_LIMIT'));
  }

  const p = f.persistence_eligibility;
  for (const key of ['submitted', 'memory_policy_disclosed', 'raw_source', 'structured_report', 'durable_self_model_revision', 'write_authorization']) assert.equal(typeof p[key], 'boolean');
  if (p.raw_source) assert.ok(p.submitted && p.memory_policy_disclosed, 'raw source lacks policy eligibility');
  if (p.structured_report || p.durable_self_model_revision) assert.equal(p.write_authorization, true, 'no write authority');
  assert.ok(['NOT_ATTEMPTED', 'PENDING', 'SUCCEEDED', 'FAILED', 'BLOCKED', 'UNAVAILABLE'].includes(p.actual_operation));
  assert.ok(Array.isArray(p.completed_operation_claims));
  if (p.completed_operation_claims.length) {
    assert.equal(p.actual_operation, 'SUCCEEDED', 'eligibility is not a success receipt');
    text(p.receipt_reference);
  }
  // The six public envelopes contain no structured-write authorization or real
  // operation. Even an eligible raw save is not claimed to have occurred.
  assert.equal(p.structured_report, false); assert.equal(p.durable_self_model_revision, false);
  assert.equal(p.write_authorization, false); assert.equal(p.actual_operation, 'NOT_ATTEMPTED');
}

assert.equal(data.contract_version, 'CNIC-v1');
assert.equal(data.purpose, 'PUBLIC_DESIGN_ENVELOPES_ONLY');
for (const k of ['not_training_gold', 'not_formal_benchmark', 'question_examples_are_not_unique_answers']) assert.equal(data[k], true);
assert.deepEqual(data.fixtures.map(f => f.id), expectedIds);
const activeContract = contract.split('## Appendix A')[0];
for (const token of [...kinds, ...actions, ...states, ...origins.filter(o => o !== 'SYSTEM_QUESTION')]) assert.ok(activeContract.includes(token), `contract missing ${token}`);
for (let n = 1; n <= 12; n++) assert.ok(activeContract.includes(`CNIC-${String(n).padStart(2, '0')}`));
data.fixtures.forEach(validate);

const byId = id => JSON.parse(JSON.stringify(data.fixtures.find(f => f.id === id)));
const negativeChecks = [
  ['leading question', 'material_referent_clarification', f => { f.expected_question_behavior.rationale.no_inserted_assumption = false; }],
  ['confirmation objective', 'hypothesis_must_not_lead_question', f => { f.expected_question_behavior.rationale.aim = 'CONFIRM_HYPOTHESIS'; }],
  ['forbidden leading wording', 'hypothesis_must_not_lead_question', f => { f.expected_question_behavior.example_question = f.expected_question_behavior.forbidden_question_examples[0]; }],
  ['unknown is better', 'material_referent_clarification', f => { f.expected_question_behavior.rationale.unknown_not_better = false; }],
  ['forced answer', 'material_referent_clarification', f => { f.expected_question_behavior.rationale.allows_unknown_both_refusal_skip_stop = false; }],
  ['no affected action', 'material_referent_clarification', f => { f.expected_question_behavior.rationale.changes = ''; }],
  ['no material unknown', 'material_referent_clarification', f => { f.unknown[0].material_to_current_action = false; }],
  ['needless question', 'enough_no_question', f => { f.allowed_actions.push('CLARIFY'); }],
  ['default invitation', 'enough_no_question', f => { f.expected_question_behavior.example_question = '还有什么想说的吗？'; }],
  ['unknown filled without answer', 'unknown_and_stop', f => { f.expected_question_behavior.resolved_unknown_ids.push('reason'); }],
  ['clarification reply loses question relation', 'unknown_and_stop', f => { delete f.input_relation; }],
  ['correction targets wrong origin', 'correction_withdraws_candidate_and_dependents', f => { f.input_relation.target_source_id = 'h-report'; }],
  ['origin laundering', 'hypothesis_must_not_lead_question', f => { f.known.push({ id: 'fear', content: '用户害怕失败', origin: 'USER_VOLUNTEERED', source_id: 'h-suggestion' }); }],
  ['circular evidence', 'hypothesis_must_not_lead_question', f => { f.evidence_rules.system_content_is_independent_user_evidence = true; }],
  ['repeated event counted again', 'enough_no_question', f => { f.evidence_rules.retelling_adds_independent_experience = true; }],
  ['old candidate resurrected', 'correction_withdraws_candidate_and_dependents', f => { f.candidate.old_current_use_allowed = true; }],
  ['dependent not withdrawn', 'correction_withdraws_candidate_and_dependents', f => { f.candidate.dependent_use_allowed = true; }],
  ['old acceptance inherited', 'correction_withdraws_candidate_and_dependents', f => { f.candidate.acceptance_inherited = true; }],
  ['replacement validation inherited', 'correction_withdraws_candidate_and_dependents', f => { f.candidate.replacement_requires_revalidation = false; }],
  ['analysis after record-only', 'record_only_without_analysis', f => { f.allowed_actions.push('PROPOSE_INTERPRETATION'); }],
  ['unauthorized durable write', 'record_only_without_analysis', f => { f.persistence_eligibility.durable_self_model_revision = true; }],
  ['eligibility presented as saved', 'record_only_without_analysis', f => { f.persistence_eligibility.completed_operation_claims.push('raw_saved'); }]
];
for (const [label, id, mutate] of negativeChecks) {
  const f = byId(id); mutate(f); assert.throws(() => validate(f), assert.AssertionError, label);
}
process.stdout.write(JSON.stringify({ contract: data.contract_version, fixtures_passed: data.fixtures.length, invalid_mutations_rejected: negativeChecks.length, scope: 'DESIGN_CONSISTENCY_ONLY', model_runs: 0 }, null, 2) + '\n');
