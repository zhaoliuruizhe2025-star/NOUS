# Limited Semantic Provider — clarification v3

Status: PROPOSED_FOR_OWNER_APPROVAL. Changes action-cardinality enforcement and temporary state vocabulary, not provider responsibility. No model or production provider is installed.

One current raw turn, source ID and trusted goal/purpose/restrictions only. Preserve explicit user reports, attribution, important unknowns and at most one necessary neutral clarification. No history, Candidate, pattern/personality, Self Model update, advice, Voice or general Q&A.

## Deterministic invariant and fallback

CLARIFY requires exactly one singular, structurally valid clarification object containing a nonblank proposedQuestion and an existing unknown/basis reference. Other existing actions (NO_QUESTION, WAIT_FOR_MORE, STOP_OR_LIMIT, ACKNOWLEDGE_ONLY) require the clarification property to be absent. Null, arrays, plural clarifications and explicitly undefined properties are not omission. Arrays cannot encode multiple questions. Text neutrality and whether one string contains several substantive questions still require semantic review, not punctuation counting.

Validate before binding/adapting/publishing. Illegal combinations are INVALID; never infer the intended action, promote to CLARIFY or strip a conflict. Task020 returns INVALID_ASSESSMENT/NO_QUESTION with transient validationFailure evidence. Offline v3 returns INVALID/NO_QUESTION with originalProviderOutput and raw source. Current stop controls retain priority. No question, Candidate/write or loss/change of independently saved Task019 raw turn. Diagnostics are internal local transient evidence; no automatic transcript/database logging, global storage or user-facing debug dump is added.

## State and emotion

Only one new temporary kind: experiencedState (Task020 USER_STATED_STATE) for reported bodily/cognitive states such as fatigue, heaviness, weakness or depleted attention. “我脑子很累”, “我精神很疲惫”, “我头很沉”, “我身体没力气”, “我感觉注意力完全用完了” do not automatically become emotion merely for describing inner experience. They remain subjective user reports, not medically verified physiology.

Emotion needs explicit emotion expression: sad/angry/afraid/anxious/relieved/happy/frustrated; 委屈/生气/难过/害怕/焦虑/轻松/开心 and other unambiguous expressions. These guide the provider; no keyword psychological classifier is implemented. Context/attribution still matter: “she said she was anxious” is not the user's anxiety.

Crying, shaking, tiredness, heart racing, breaking things or silence alone do not establish a specific emotion or psychological cause. Behavior/event, bodily response and state may coexist with explicitly stated emotion. “我很伤心，所以哭了” can have emotion and event; “我突然哭了” reports an event, specific emotion unknown, not absent. Missing emotion alone does not make clarification necessary.

## Multi-item provenance and future consumption

No turn-level exclusive ontology. Situation/event, emotion, thought, behavior/event, decision, reason, outcome and experiencedState may be separate needed items, even with overlapping excerpts from the same raw turn. Do not fill every category. Every item retains source linkage, meaning, perspective and modality; quotation and uncertainty are retained in meaning, not metadata only.

Raw wording is the highest-fidelity source. Offline v3 retains raw source + originalProviderOutput + full bound providerInterpretation (items/unknowns/action/question), alongside the Task020 role/span projection. Future authorized Connect/Retrieval/Reasoning must inspect complete provenance/uncertainty, not only tags. Repeated-excerpt alignment ambiguity remains explicit; first substring match is not proof of intended occurrence. No downstream modules implemented here.

## Historical and future evidence

Development v2 PASS and first untouched LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED remain unchanged. First untouched is EXPOSED_UNTOUCHED_V1: historical/regression evidence, not new generalization proof. Eight new sanity cases check engineering issues, not a new qualification gate or psychology benchmark. Owner approves direction, naturalness, envelopes and independent authorship before any separately authorized model run. DO NOT TRAIN; reconsider training/model replacement only after repeated stable independent/Beta capability gaps and exclusion of prompt/schema/adapter/validator/contract causes.

Beta error attribution requirement (design only): preserve source/proposal/version/validation/action evidence to investigate Raw User Turn → Semantic Provider → Connect/Retrieval → Reasoning → Candidate → Voice. Do not automatically blame Gemma. No telemetry or downstream implementation in this task.
