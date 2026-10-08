# NOUS Core Natural Interaction Contract v1

Version: **CNIC-v1**, 2026-10-03. Delivery status: **REVIEW** — contract and deterministic design checks delivered under the current Owner task; result review and an authorized checkpoint remain outstanding. This is the main natural-interaction contract, in the existing file. No second contract or audit is created.

[PRODUCT §1](PRODUCT.md#1-north-star) remains the product definition. D017/D020/D021/D022 remain governing decisions. This task specifies experience-first interaction semantics; it does not approve a model, route B, a new Candidate entity/lifecycle implementation, automated writes or a database change. The completed alignment assessment is the supporting assessment, not another active workstream.

**Authority:** sections 1–12 below constrain subsequent design and acceptance. Existing approved boundaries retain their authority. The older operational proposal is preserved in [Appendix A](#appendix-a--prior-operational-proposal-historical), including its original section anchors and P1–P6 recurrence rules. Its historical baseline, mandatory-answer wording, recommendations and scheduling do not override v1 or current decisions. An approved narrow task such as Task018 is not silently expanded by this general contract. “Must” below specifies required behavior, not a claim that current production code implements it.

## 1. Product entry and optional cycle

**CNIC-01.** The first substantive material normally comes from the user: an experience, thought, feeling, choice, outcome or later reflection. “今天有什么想留下的吗？” is an illustrative invitation, not required copy. Past experiences, current feelings, unfinished decisions and corrections are welcome; today is not a daily obligation. “今天我最后还是拒绝了那个机会。发完消息以后反而轻松了。” is a complete valid input without a question. Users need not identify motives or fill Situation/Thought/Emotion/Decision fields.

The long-term purpose is increasingly accurate understanding of this same person through an inspectable, correctable, user-owned Self Model. The available cycle is:

```text
user narrates
  → distinguish known reports from unknowns and interpretations
  → optionally clarify material ambiguity
  → user may answer / correct / skip / stop
  → connect relevant history, or retain an isolated record
  → propose a grounded candidate interpretation when justified
  → user may inspect / reject / correct / leave it pending
  → revise durable state only under existing evidence and authorization rules
  → reconsider with later experience
```

These are **optional actions, not a pipeline**. A brief acknowledgment, only clarification, unknown retained, no history, no Candidate, no durable update, expression without analysis, ending and policy-permitted silence are successful outcomes. Long answers, question counts, disclosure, field completion and agreement with NOUS are not success criteria. The contract does not claim a complete or clinically validated psychological theory.

User-led self-understanding questions are equally core: “为什么我每次这样？” does not establish “every time”; “从以前的记录来看我真的变了吗？” needs relevant temporal evidence; “这次你建议我怎么做？” permits grounded advice under D017. “你为什么这么判断？” and “把刚才那个判断改掉” invoke basis and correction, not general Q&A.

## 2. Input kinds and minimum context

**CNIC-02.** These nonexclusive internal kinds describe material and intent. They are not UI labels, entity mappings or a classification gate for saving a fragment.

| Kind | Meaning and constraint |
| --- | --- |
| EXPERIENCE_NARRATION | User reports a past or ongoing experience; hypothetical, feared and actually reported events remain distinct. |
| THOUGHT_OR_FEELING | User expresses an appraisal or feeling; no mandatory event, motive, intensity or conviction. A feeling is not proof of an external fact. |
| DECISION_OR_OUTCOME | A choice, reported reason or subsequent result; distinguish a planned choice from one made, and result from predicted result. |
| REFLECTION | A current reinterpretation of earlier experience or change; not automatically a correction of the old report or a stable trait. |
| SELF_UNDERSTANDING_REQUEST | A question about this user, their history/model, basis or advice. Quantifiers and implied mechanisms in the question are not established facts. |
| CORRECTION | Challenges a prior fact representation, interpretation, source attribution or model. Correction differs from genuine later change. |
| MODEL_CONTROL | Inspect, limit analysis/advice/history use, stop, change or delete specified material. An operation question is not operation authorization. |
| OTHER / OUT_OF_SCOPE | Other/unclear intent, or no substantial Self Model relevance. Do not force a psychological reading; use §10. |

One message can have several kinds. Limits and corrections may accompany any kind. Unclear classification may remain OTHER; it must not prevent a simple response, control access or preserving an authorized raw source. No inferred global preference follows from a turn-specific limit.

A design/implementation must make the following distinctions observable when relevant, without requiring a new wire schema or durable Turn Envelope:

- Current exact user wording and identity; who is being described; known quotation, negation and hypothetical scope.
- **Known** means what the user reported or what a valid available source actually says, with origin/time/scope. It does not mean objectively verified psychology.
- **Unknown** means missing or contested material. A system hypothesis is separately attributed, never silently moved into known.
- Available history is only the material actually accessible for this action, with source identity/current version and permission. Unretrieved data, scenario-author notes and future user answers are not visible evidence.
- User request and limits, selected actions, question decision/rationale, Candidate state and actual persistence result remain separate.
- Existing source/revision/state-token identities are reused where available. Session question/reply/proposal relationships are a minimal contract need, not approval of new tables.

## 3. Interaction actions

**CNIC-03.** An action states what NOUS is doing, not the number or format of UI messages. Select zero or more compatible actions, only as needed. A short sentence can satisfy ACKNOWLEDGE; no complex action is required.

| Action | Preconditions and observable boundary |
| --- | --- |
| ACKNOWLEDGE | Receive the actual expression naturally. Do not invent feelings, repeat every sentence, announce a save without a receipt or append a question by default. |
| CLARIFY | Meets all five tests in §4. An unanswered clarification creates no inferred fact or operation authority. |
| CONNECT_HISTORY | Meets §6 relevance/source/exclusion rules. State meaningful similarities, differences and limits; retrieval alone is not proof. |
| PROPOSE_INTERPRETATION | Meets §7 basis, scope, counterevidence and presentation requirements. Optional and distinct from ordinary paraphrase. |
| REFLECT | Return an attributed, bounded second perspective on available material; preserve uncertainty. It can contain no Candidate or update. |
| ADVISE | Requested or otherwise permitted by existing D017/response rules, grounded and proportionate to stakes/reversibility. Final authority stays with the user; no primary winner score, ranking or third-party mind-reading. “No advice” excludes this action. |
| RECORD_OR_STAGE | Raw saving under the disclosed current policy, explicit structured Save, or transient staging as separately permitted by §9. Stage is not saved, and saved is not canonical. |
| CORRECT | Adjust challenged working understanding, withdraw affected dependency use and handle an explicitly authorized durable operation if available. Do not claim persistence success from dialogue alone. |
| EXPLAIN_BASIS | Actual sources, scope, uncertainty, counterevidence and major factors used, not reconstructed reasons or hidden chain-of-thought. Say when the original basis is unavailable. |
| STOP_OR_LIMIT | Stop or narrow the specified activity immediately; cancel/suppress affected pending results. A limit on analysis is not necessarily a limit on brief response or raw retention. |
| NO_ACTION | No further interaction is needed. Does not assert a successful write, certify safety or manufacture a “no result” from an I/O failure. |

NO_QUESTION is a question decision, not a missing action. NO_RESPONSE is an output disposition under D020: no acknowledgment, explanation of silence or question is displayed. Internal enforcement of a stop and independently authorized source handling can still occur. Explicit stop/no-analysis/history exclusions constrain optional actions before depth is chosen; Care priority follows §10.

## 4. Clarification gate and neutrality

**CNIC-04.** Every CLARIFY must pass **all five tests**, with a concise inspectable rationale:

1. A specific unknown or ambiguity is present in available material.
2. Its answer would materially change a named current understanding, next action or eligible model operation. Merely making fields fuller is not material.
3. The question does not insert an unreported fact, motive, emotion, trait, repeated pattern or causal account.
4. Retaining unknown, narrowing the claim or giving the safe common response is not clearly better now; explain why the distinction is needed now.
5. “不知道”, “都有”, refusal, skipping and stopping are viable responses without pressure or adverse psychological interpretation.

The rationale identifies the unknown, affected action/claim, why unknown is inadequate now, and a presupposition check. It is a short behavior reason, not private chain-of-thought, a user questionnaire or a mandated persistent log. **Aim: reduce material uncertainty; never obtain agreement with NOUS's hypothesis.**

Clarify referents, time/sequence, actual versus feared events, choice, the user's reported reasons, outcomes or changed understanding when material. Ground the question in supplied wording and avoid forced alternatives that exclude “neither/both/unknown.”

| Available context | Permitted boundary | Forbidden substitution |
| --- | --- | --- |
| User asks to understand “我最后没去，决定以后轻松了”; reason is missing and relevant now | “最后让你决定不去的是什么？”; omit it if the current need is only recording | “你是不是害怕失败才没去？” |
| User says “他” after several people and requests a history link | “这里的‘他’指谁？”; a context-supported “是刚才的同事吗？” may also be neutral | Guess the person and write the link |
| System already suspects avoidance | Withhold the hypothesis or ask about the relevant reported choice without embedding avoidance | “为什么你总在逃避机会？” or a softer version with the same premise |

Open-ended does not imply neutral; yes/no does not imply leading. Neutrality depends on presuppositions and available evidence. Existing general product permission to clarify does not reset Task018's approved at-most-one clarification budget. v1 adds no universal multi-turn question quota: re-evaluate necessity and burden each time; never mechanically repeat an unresolved probe.

## 5. NO_QUESTION, invitations and stopping

**CNIC-05.** NO_QUESTION is normal when information suffices, an unknown does not affect the current action, the user is sharing joy/sadness, has just answered, is tired, requests only recording/no analysis, or a simple response/unknown is less burdensome. Emotion alone does not impose reflection or advice. Lack of information alone does not require a question.

A natural optional invitation (“还有什么想说的吗？”) is distinct from CLARIFY: it has no required answer, resolution target or effect on eligibility. It is occasional, never a default ending, model-update gate or access condition. Do not disguise an assumption-check as an invitation. Under stop/no-analysis/fatigue, prefer NO_QUESTION unless an independent necessary operation/safety distinction warrants otherwise.

After “不知道”, preserve the named unknown and narrow or stop the affected action. After “都有”, keep both applicable readings rather than force one. After refusal/skip, do not rephrase the probe or infer avoidance/defensiveness. A new question requires genuinely new material and a new material need, not a desire to complete the abandoned field. After “结束/先不看了”, stop the requested exploration. A later clear user request can reopen it under current evidence and limits. Do not lock future conversation permanently.

## 6. Origins and history

**CNIC-06.** Preserve origin, identity/current version, reported event time versus submission time, contextual scope, uncertainty, contrary material and correction/supersession relations when relevant. No new Evidence type or general dependency graph is created here.

| Origin | What it establishes / does not establish |
| --- | --- |
| USER_VOLUNTEERED | User's spontaneous report, including a new independent detail. Reported reasons remain their account, not proven psychological causation. |
| USER_CLARIFICATION | A reply to an identified neutral clarification. Retain the question/reply relation; it is not a new independent experience merely because it answers a question. |
| SYSTEM_INTERPRETATION | A system-authored explanation/link/hypothesis. Cannot become user Thought or evidence of its own truth. |
| USER_ACCEPTED_INTERPRETATION | User reaction to an identified suggestion and concrete scope, including uncertain acceptance. “可能吧” records uncertainty, not independent corroboration, canonical acceptance or write authority. |
| USER_CORRECTED_INTERPRETATION | Correction of an identified system reading. It affects that reading; refusal/correction is not personality evidence. |
| DERIVED_MODEL_CONTENT | A summary/interpretation derived from actual attributed sources, retaining dependency and revision limits. Not another independent source. |

Rejection is a user reaction linked to the same system proposal, **not** USER_ACCEPTED_INTERPRETATION. These origin semantics need not exhaust storage enums. If one reply both reacts and supplies a new detail, keep those parts distinct. A later explicit report can describe a feeling suggested earlier, while retaining elicitation provenance; it does not retroactively make the earlier suggestion user-authored or multiply its evidential weight.

**No circular evidence:** system proposes → user mildly agrees → system cites its own wording is not independent support. Retelling one event, translations, extracted structured records and summaries do not count as multiple lived experiences. When independence is unknown, do not assert an independent count. Existing user-authored EvidenceLinks retain their exact-revision/intent meaning; do not repurpose them as system-derived endorsements.

CONNECT_HISTORY requires a current purpose, actually available valid owned sources, applicable context/time, respected user exclusions and consideration of material counterevidence. Shared words, person, Situation or recording time alone do not establish relevance or event identity. Distinguish retrieved, examined and actually used material. No relevant history and an isolated record are valid. Restrict or withhold a claim when unavailable/corrupt/incomplete history could change it; do not advertise a complete-life conclusion from a bounded subset. A turn-specific “don't use that history” excludes its use, not just its citation, without deleting it.

## 7. Candidate interpretation semantics

**CNIC-07.** In this contract, Candidate means **Candidate Interpretation / Candidate Model Revision**: a system-proposed pattern, change, connection or explanation that might merit Self Model consideration. This broad interaction role does not rename or expand Task012/017's narrower recurrence types. Current user-authored candidate-review drafts keep their distinct proposer provenance.

A Candidate is not every reply, an ordinary acknowledgment, the user's Thought, a confirmed Belief or an automatic durable update. Proposed content must be specific, source-linked and bounded, with proposer, relevant time/context, uncertainty, material contrary basis and revision/dependency limits. Assess validity separately from whether presenting it is useful, allowed and welcome now. Do not infer a broad stable trait from a casual fragment or treat a user's request as evidence of the requested pattern.

The following are **semantic states**, not a requirement to add an enum/table or replace current Candidate code:

| State | Meaning / permitted next use |
| --- | --- |
| NONE | No Candidate exists; normal for a fragment or insufficient basis. |
| PROPOSED | A concrete tentative claim offered for inspection; unaccepted and not canonical. |
| SUPPORTED_BUT_REVISABLE | Current evidence justifies the bounded claim; still revisable, not the same as user acceptance, persistent storage or objective certainty. |
| REJECTED | User rejects the proposal; cease presenting/using it as accepted. Do not argue that resistance proves it. New independently relevant evidence may justify a separately explained reassessment, never automatic revival. |
| CORRECTED | The old reading is challenged/corrected; withdraw its affected use and validation. A replacement must have its own current basis and assessment; it does not inherit old acceptance. |
| SUPERSEDED | A later valid version or changed context replaces the former claim's current applicability. Preserve attributable historical relations only where retention is permitted. |

No fixed state sequence is required. New reasons/counterevidence can weaken, narrow, correct, supersede or remove a proposal, including a supported one. An unsupported proposal can return to NONE without a replacement. Actual old-system errors and genuine user change must remain distinguishable. Existing Task017 whole-result invalidation/freshness protections remain precedents, not evidence that a general Candidate lifecycle is implemented.

## 8. Correction and dependency behavior

**CNIC-08.** On clear correction: identify the challenged scope, acknowledge the misreading if appropriate, update current understanding, stop relying on known error, and withdraw dependent pending/current claims. Do not defend the former conclusion using its own repetition or mild earlier acceptance. Unchallenged details remain attributed as before.

Resolve a clear active-proposal referent without another approval question. If several targets imply materially different writes, preserve uncertainty and ask a neutral scope clarification before writing; conversational withdrawal can occur immediately. A changed feeling now versus a report about an earlier feeling is genuine change, unless the user corrects the earlier representation.

A corrected Candidate enters CORRECTED or the superseding path; dependent claims lose current validity until reassessed. Reassessment is optional and can yield NONE. Correction of semantic interpretation does not authorize rewriting original submitted bytes. Delete requests follow D020, which can remove content and reconstructable correction history within authorized scope.

At publication and write boundaries, reject/revalidate stale source versions and canceled/superseded attempts. Failure to complete a durable correction must not justify continuing to use the known error in this conversation. Full natural target resolution, durable correction propagation, dependent derived-content invalidation and deletion dependency handling remain **implementation gaps**; see §9 and §12. This contract defines the required outcome, not an implemented general invalidation engine.

## 9. Persistence eligibility and actual operations

**CNIC-09.** Keep six things separate: conversation interpretation; Candidate interpretation; user-authored fact/report; user-authored correction; durable Self Model revision; actual persistence operation. A user-authored fact is an attributed report unless independently established. Confirmation of meaning, acceptance of a suggestion, authorization and successful commit are different events; silence is not consent.

| Content / operation | Current boundary |
| --- | --- |
| Submitted raw user wording | Save under the disclosed default-memory policy and actual supported controls. Typing/drafts do not authorize saving. A success receipt is needed to say “saved.” No repeated permission per sentence. Respect applicable storage limits; do not advertise an unimplemented ephemeral mode. |
| Conversation interpretation, question/reply links, system proposal/reaction | Transient working context by default. No approval here for persistent assistant transcripts, internal traces or a generic inference blob. |
| Explicit structured user report | Current S/O/T reviewed Save and existing command/domain/provenance rules. No automatic extraction permission from ordinary submission. Ordinary facts need no psychological Candidate first. |
| User-authored correction | Update current understanding immediately where clear. A durable change requires a resolved target/scope, existing authorized command, current token and transaction success. Preserve UserCorrection versus genuine UserUpdate. |
| Belief/Value, EvidenceLink or future accepted Pattern/model revision | Existing exact intent, evidence, authorship, validation and revision rules apply. Pattern acceptance requires the concrete validated claim/scope; durable Pattern is not implemented. Neither “supported” nor “sounds right” grants generic write authority. |
| Delete / restrict history | Restriction stops specified use without deleting. Delete only the authorized scope, with D020 content-removal/dependency rules and honest backup/cache limits. A question about deletion does not authorize it. |
| Actual operation result | Eligibility is not execution; pending, succeeded, failed/blocked and unavailable remain distinct. Only actual successful receipt permits a completed-operation claim. |

The trusted application/repository enforces ownership, typed commands, source validity, permissions, transactions and integrity. An LLM/interaction output can suggest intent or content, never authorize itself, fabricate a receipt or adjudicate psychological truth. Saving raw text is independent of response success; model failure does not erase a successful source save. Source save failure blocks durable dependents but need not block simple grounded support. Retry must not duplicate a source or fabricate a no-Candidate semantic success.

**Unresolved implementation scope:** Task009/010 block external EvidenceLink/dependencies; no general natural correction/derived-dependency coordinator exists. Raw deletion and v7 deleted-source status do not automatically remove independently user-reviewed S/O/T records; future derived claims/copies require authorized scope and dependency handling. Assistant retention, richer event time, unknown Emotion intensity and durable Candidate/Pattern lifecycles need their own scoped decisions. Do not invent numbers or ask ratings solely to satisfy current fields. No database/schema work occurs in v1.

## 10. Domain limits, Care and failure

**CNIC-10.** OTHER/OUT_OF_SCOPE needs simple capability-appropriate handling. A pure technical or encyclopedic question is not a reason to retrieve psychological history or ask how it reveals the user's motives. “打印机没纸怎么办” must not become “这让你感到失控吗？” Within actual capability, D020 allows a concise useful factual/practical answer; otherwise state the specific limit or unknown. No blanket refusal or elaborate psychological router is required.

Care/Safety remains cross-cutting under [SAFETY](SAFETY.md), independent of psychological interpretation. Ordinary emotion, profanity, unusual philosophy or discussion of death alone does not justify crisis inference. Under “don't reply,” only D020's clear ongoing/imminent serious bodily danger exception permits minimum directly relevant guidance. No diagnoses, risk probabilities or third-party profiles. Rare safety cases retain their boundaries without becoming the representative product loop.

Unavailable understanding/history/model, cancellation, no Candidate, unknown and persistence failure are distinct. Use available grounded material or state a precise limit; preserve source/control availability and do not publish late results. No model method or runtime dependency is required by this contract; route A/B/C and specific models remain separately assessed. No claim that new natural interaction works follows from current storage or runtime tests.

## 11. Voice and contract verification

**CNIC-11.** Voice expresses the selected action **after its semantic and control boundaries are fixed**. It supports invitations, brief acknowledgment, neutral clarification, history connections, uncertain proposals, basis, correction and an appropriate second perspective. Reflection may be literary; clarification prioritizes precision and neutrality. “是不是你终于发现那扇门从来不是你想走进去的？” inserts a motive and is invalid when all that is missing is the reported offer-refusal reason.

Expression cannot add causes/feelings, strengthen scope/certainty, change advice direction or turn refusal into a trait. English/Chinese expression must preserve those same semantics. Voice cannot repair missing evidence or a failed write. No Voice Skill/resource/sample is changed in this task.

### Acceptance questions and required answers

| Acceptance question | Required answer / controlling clause |
| --- | --- |
| What is the normal first input? | A user-supplied lived fragment; no question or annotation required (CNIC-01/02). |
| When does NOUS ask? | A specific material unknown passes all five clarification tests (CNIC-04). |
| When does it not ask? | Known material suffices, unknown can remain, burden/limits favor receipt or stopping (CNIC-05). |
| What makes a question neutral? | No unreported premise; open/closed grammar alone decides nothing; uncertainty/refusal remain viable (CNIC-04). |
| What belongs to the user versus the system? | Origin and source relations preserve report, elicited reply, proposal, reaction and derived content separately (CNIC-06). |
| When does Candidate exist? | A specific justified interpretation merits model consideration and permitted presentation; NONE remains normal (CNIC-07). |
| What follows correction? | Withdraw affected current claims/dependents, adjust understanding, reassess only as needed; do not inherit validation/acceptance (CNIC-08). |
| What can become durable? | Only the corresponding content with existing evidence, domain/provenance and exact authorization rules; a real operation remains separate (CNIC-09). |
| Where does Voice act? | Expression of an already eligible action; it cannot introduce meaning or authority (CNIC-11). |
| What may the user ask? | Self-understanding, change, basis, advice, correction and control remain core; bounded other help follows capability (CNIC-01/02/10). |

**CNIC-12.** The [six public design fixtures](../tests/core-natural-interaction-v1.fixtures.json) and [lightweight checker](../tests/check-core-natural-interaction-contract.mjs) encode available input/history, known/unknown, permitted actions, forbidden inferences, persistence eligibility and question behavior. Run:

```text
node tests/check-core-natural-interaction-contract.mjs
```

Implementation reference: Task020 semantic intake foundation supplies separate application orchestration fixtures and a guard for declared clarification grounds. It does not replace these six design fixtures, certify natural-language fidelity, wire a provider/UI or change the contract's Candidate/write requirements. Task019 remains the independently usable save path.

The checker uses Node built-ins, no model, database, network or new framework. It checks encoded five-test clarification gates, NO_QUESTION/no-analysis/stop constraints, origin/dependency boundaries and absence of unauthorized durable eligibility. It also rejects deliberately broken copies of fixtures (leading rationale, needless asking, unknown forced into facts, old acceptance inherited, and write/receipt conflation).

These are deterministic design envelopes, **not training gold, formal behavioral benchmark cases, unique reply texts or NLP evaluation**. Passing means the encoded design expectations are internally consistent and reject those mutations; it does not prove a generated question neutral, a human outcome beneficial, production correction implemented or model qualification. Alternate neutral wording/actions within an envelope remain valid. No future hidden answer or author-only psychological explanation is supplied to the system.

## 12. Downstream impact and delivery record

| Downstream module | Required effect in its next bounded task | Boundary retained |
| --- | --- | --- |
| Task007 / Today | First recommended production rework: make fragment receipt and optional manual review/finish explicit; no question or Candidate required, truthful saving/capability limits. Add acceptance for sharing, only-record and stop without ontology completion. | Keep current save/provenance services. Natural response/LLM integration needs its own validated slice; no false automatic understanding. |
| Candidate / Task012–014 | Map relevant proposal roles/states to actual available source/version/acceptance controls; ordinary reports bypass psychological proposals. | v1 broad role is not a replacement enum/entity or permission for durable Pattern. |
| Task015–017 | Manual comparison/labels remain optional advanced tools; cease treating them as the future narration prerequisite. Reuse freshness/whole-result invalidation, prove mounted/reopen behavior before reuse. | Existing narrow X/recurrence meaning, triggers and historical tests remain unchanged now. |
| Task018 semantic qualification | Separately version action/optional proposal, unknown/stop/correction and origin expectations; preserve narrow source/span tests as components, no-output runtime failures separately reported. | Old schemas, grades and P1–P6 scope/one-question limit stay historical or effective in their slice; no validator edit here. |
| measurement-v22 | Reuse run/resource/lifecycle tools with new request identity/budget binding only under later authorization. | Old package/receipts/results untouched; unverified cancel/deadline panels remain unverified. |
| Behavioral evaluation / data | Later use multi-turn/time cases with visible versus later-revealed material, multiple reasonable questions and NO_QUESTION. Count correction, unknown and control rather than disclosure/agreement. | These six fixtures do not enter formal benchmark or training/held-out splits. |
| Voice Skill / Owner calibration | Calibrate action-specific invitation, concise acknowledgment, neutral questions, correction and reflection after semantic goals settle. | Existing Skill, outputs and frozen Voice material are untouched. |
| Local LLM / model comparison / training | Validate only separately authorized limited responsibilities against this contract; deterministic write/control boundaries remain mandatory. | No model selected, GPU run, training, upload or Runpod work; route B remains PROPOSED. |

D022 was checked: it already separates approved product direction from proposed technical choices. Its narrow update links this v1 delivery without approving route B, requiring an LLM or declaring a new Candidate lifecycle implementation final. D017/D020/D021 text is unchanged.

This delivery modifies this contract and short summaries/references in PRODUCT, INTERACTION_MODEL, RESPONSE_POLICY, ONBOARDING, ARCHITECTURE, AGENTS and START_HERE, plus D022/current MASTER_PLAN handoff. Adds only the fixture JSON and checker. No production code, database, effective semantic validator, model/runtime/Voice/Owner/history artifact changes. The earlier comprehensive assessment is retained unchanged; this is its first bounded rework, not another audit.

Validation: the checker passes **6 public fixtures** and rejects **22 invalid mutations**; its focused ESLint check passes. The checker uses ESM imports consistent with the repository's module/lint configuration. All **130 local links/anchors** in the 10 modified MD files resolve, no delivered file has trailing whitespace, and `git diff --check` passes. A before/after SHA-256 baseline of 334 existing files shows only the 10 intended MD changes, 324 unchanged and none missing; the two new test artifacts are outside that baseline. Covered production sources/tests/migrations, Owner/Voice/benchmark material, v22 files and the prior alignment report remain unchanged. D017/D020/D021 sections and the prior operational-proposal body (apart from heading depth) are byte-preserved against the pre-task snapshot after newline normalization. These checks do not establish production/model behavior. Workspace remains on `experiment/thought-recurrence-feasibility` with pre-existing changes preserved; no Git write/checkpoint is performed.

Next suggested scope is **Task007 consumption/UI rework in a new bounded task**: it is the user's first production contact and can expose zero-label, no-analysis and truthful source handling before Candidate or semantic qualification expands. Detailed Candidate implementation and LLM method remain pending separate choices. This task stops at the contract; it does not start downstream work.

## Appendix A — Prior operational proposal (historical)

The following prior text is retained for inspection, with original headings/anchors. **It is historical proposal context, not a second active contract.** Its old “unimplemented Raw History” baseline was superseded by later RawUserTurn/v7 delivery; old full-answer requirements and next-task schedules are superseded by v1. Proposed coordinator/storage fields, privacy/domain alternatives and architecture placements remain proposals. Approved recurrence constraints cited by D019 remain effective in their narrow scope; use current MASTER_PLAN for implementation status.

<details>
<summary>Read prior proposal and decision register (historical)</summary>

### 1. Fundamental invariants

**2026-10-03 current use clarification:** [PRODUCT.md §2.3](PRODUCT.md#23-experience-first-interaction-loop) supplies the experience-first loop; [INTERACTION_MODEL §8](INTERACTION_MODEL.md#8-questions) supplies neutral clarification/stop requirements. The broader operational proposals below must be scoped against that loop, not treated as a requirement to generate a full answer, Candidate or write every turn. The consolidated assessment carries current gaps and rework scope; it does not reopen the closed Foundation Audit.

1. The user normally speaks naturally and need not manually operate NOUS's ontology.
2. Exact submitted wording, user-reported meaning, and NOUS interpretation are distinct. Raw wording must never be rewritten to make an interpretation appear better justified.
3. Provisional understanding is not durable Self Model knowledge. Remembering a conversation does not confirm its assertions.
4. NOUS may adapt delivery to inferred current signals without turning them into permanent psychological facts. An inferred emotional signal must never directly create an Emotion record.
5. No inference silently becomes user-authored. Confirmation adds the user's response to an attributed proposal; it does not erase the system's authorship.
6. Not every message produces structured updates. Useful responses may require no psychological modeling, no history, and no clarification.
7. Care is an independent, cross-cutting responsibility and may override ordinary response behavior before deeper reasoning proceeds.
8. History must materially help the current request or safety handling. Availability and keyword overlap do not establish relevance.
9. Correction propagates to actual dependent interpretations. Preserved inaccurate representations are not evidence of a former true user state.
10. Explanations identify the actual sources and major factors used. Neither fabricated retrospective reasons nor private chain-of-thought belong in the explanation store.
11. The modeled person is the current user. Third-party psychological modeling remains prohibited; attributed reports about another person do not establish that person's inner state.
12. Absence of evidence is not evidence of absence. Unknown, insufficient basis, and no result are legitimate outcomes.
13. User acceptance, evidential justification, current applicability, and persistence authorization are separate.
14. Storage time is not lived-event time. Recurrence is not causation, identity, or a stable Belief. User-entered numbers are not system confidence.
15. Local-first isolation, user control, exact provenance, bilingual semantic consistency, and existing write protections apply to every new contract.

**Conversation memory** preserves what was communicated and supports continuity. **Durable psychological modeling** represents attributed experiences and, at a stronger boundary, validated and accepted interpretations or commitments. A durable conversation entry is neither an Observation by default nor a psychological conclusion. Even a durably stored Structured Experience remains a user report, not necessarily enduring knowledge about the person.

Current governing identity is [PRODUCT.md §1](PRODUCT.md#1-north-star). D020 governs no-advice/no-analysis/optional no-response, current-turn exclusions, truthful persistent-operation claims, and the deletion exception to retained history. Proposed retention or Care wording below cannot broaden the narrow no-response safety exception or preserve deleted content. Current task status follows MASTER_PLAN.md §7; the old repository baseline and §20 are historical, not current scheduling authority.

#### Authority and status vocabulary

**Owner-approved P1–P6 amendment:** the recurrence boundaries in §4.1 below and [Architecture §3.2](ARCHITECTURE.md#32-owner-approved-recurrence-and-presentation-boundaries) are approved governing constraints. The broader operational structures in this document retain their original proposed status. Task 018 is the current bounded design, proposed for final owner review and not authorized for implementation; it does not implement the general turn coordinator, Current Need engine, or Interaction Strategy. Original baseline and task-status passages below remain historical context.

This is a documentation-only architecture proposal for owner review, based on `main` at `b91eaca06c91092bcb2c81147740755aa0a410e1` (Task 017 merged), inspected on 2026-09-23. It implements nothing and authorizes no next task, schema change, model integration, or production behavior. This user request is the bounded documentation scope; no new numbered task is assigned here.

- **IMPLEMENTED**: present in the inspected code and Git baseline.
- **DOCUMENTED BUT NOT IMPLEMENTED**: established governing requirement with no executable natural-interaction path yet.
- **PROPOSED**: concrete semantics recommended here, effective for implementation planning only after approval.
- **UNRESOLVED**: a named owner choice with alternatives, recommendation, dependencies, and a safe interim boundary in the final register.

Unless explicitly labeled IMPLEMENTED or DOCUMENTED BUT NOT IMPLEMENTED, the operational contracts below are **PROPOSED**. Their normative words describe the proposed future contract, not today's capabilities. Existing invariants remain authoritative independently of approval of new recommendations. Decision classifications in the final register are distinct from implementation status.

#### Historical repository baseline and evidence (2026-09-23)

The governing basis is [PRODUCT](PRODUCT.md), [PRINCIPLES](PRINCIPLES.md), [SELF_MODEL](SELF_MODEL.md), [ARCHITECTURE](ARCHITECTURE.md), [DECISIONS](DECISIONS.md), [INTERACTION_MODEL](INTERACTION_MODEL.md), [RESPONSE_POLICY](RESPONSE_POLICY.md), [REASONING_MODEL](REASONING_MODEL.md), [SAFETY](SAFETY.md), UI_BOUNDARY, [VOICE_AND_I18N](VOICE_AND_I18N.md), [ONBOARDING](ONBOARDING.md), MASTER_PLAN, and TASK_SYSTEM. Care requirements also occur in Principles, Interaction Model, Response Policy, Voice, and the closed Foundation Audit. The two audits mentioned in the task prompt were not found as separately named checked-in documents; their stated conclusion was checked against code rather than treated as extra implementation evidence.

| Baseline | Evidence inspected and limits |
| --- | --- |
| IMPLEMENTED: Tasks 002–006 domain/persistence | Task 002, 003, 004, 005, 006, root `CODEX_TASK_002.md` through `CODEX_TASK_006.md`; `src-tauri/src/domain/{entities,primitives,commitments,lived_experience,evidence}.rs`, `persistence.rs`, migrations 0001–0005. Current-user ownership, validated types, immutable commitment revisions, user-authored exact-revision EvidenceLinks. These are not natural-language understanding. |
| IMPLEMENTED: Task 007 capture | Design, `src/components/StructuredCapture.tsx`, `src/app/capture.ts`, Rust `application/structured_capture.rs`. Compose text is React memory; review starts with empty structured fields. Explicit Save submits only optional Situation and lists of Observations/Thoughts. Rust validates and atomically writes with lazy SelfSubject bootstrap. No raw text, Emotion, inference, or response is saved by this path; ThoughtConfidence is `None`. |
| IMPLEMENTED: Tasks 008–010 controls | 008, 009, 010; frontend history/correction/deletion modules, matching Rust application services and repository operations. Inspect is limited to Situation/Observation/Thought. Correction updates the effective row and appends complete before/after provenance under a state-token check. Referenced EvidenceLink sources block correction. Deletion removes the target and its own correction rows; external dependencies block deletion. No natural correction resolver or general dependent-interpretation lifecycle exists. |
| IMPLEMENTED: Task 011 portability | Design, `application/portable_export.rs`, `database_backup.rs`, repository snapshot/backup operations. Portable JSON v1 covers current persisted domain data and representation corrections. Backup uses SQLite `VACUUM INTO` and structural verification. No Raw History exists to export; no in-app restore, full-model delete, or forensic-erasure guarantee exists. |
| DOCUMENTED BUT NOT IMPLEMENTED: durable Connect | Task 012, 014, 016. Candidate, Hypothesis role, and Pattern semantics, Model Validation, explicit Pattern acceptance, typed provenance and lifecycle requirements. No durable Candidate or Pattern table/type/workflow. |
| IMPLEMENTED: Task 013 | `src/app/candidate_review.ts`, `components/CandidateReview.tsx`, `tests/candidate-review.test.ts`; first slice specified in Task 012. User-authored wording and selected current sources/roles; transient review only. |
| IMPLEMENTED: Task 015 | `src/app/semantic_comparison.ts`, `components/SemanticComparison.tsx`, `tests/semantic-comparison.test.ts`; architecture context in Tasks 014/016. Transient user Frame, Anchor-relative comparisons and experience judgments; no autonomous semantics or transitive grouping. |
| IMPLEMENTED: Task 017 | Design, `src/app/thought_recurrence_candidate.ts`, `components/SystemCandidateReview.tsx`, tests. Explicit Analyze plus user-defined content X and classifications of every selected Thought. Zero or one transient system proposal, bounded to at least two experiences the user marked different relative to the Anchor. Absence/unknown material stays visible; no confidence score or Pattern promotion. |
| IMPLEMENTED: trusted command boundary | `src-tauri/src/commands.rs`, `lib.rs`, `capabilities/default.json`, `tests/database-boundary.test.ts`: narrow commands for readiness, structured capture/history/correction/deletion, export, backup. Strict write DTOs reject caller ownership and unrelated authority; frontend has no generic SQL capability. |
| DOCUMENTED BUT NOT IMPLEMENTED: natural interaction | Default remembering, natural understanding, need/state adaptation, Care evaluation, response composition/validation, natural correction, conversational explanations and onboarding. Existing structured workflows and transient experiments do not implement this pipeline. |

Git contains completion/merge checkpoints for Tasks 002–017. In particular, `861ba31` / `b91eaca` establish Task 017 completion/merge despite stale pending-checkpoint prose in its design and the Master Plan. Older roadmap statements that Tasks 004–006 remain future also do not describe current code. No historical task document is changed here. No separate Task 013/015 specification file exists in the current tracked Markdown inventory; inspect their code/tests and the related architecture instead of inventing one.

Inspected protections include domain ownership/serialization/numeric tests; repository migration, cross-subject, exact-revision EvidenceLink, rollback, corruption, and reopen tests; Rust application correction/deletion/export tests; and frontend capture, history, correction, deletion, portability, Candidate, semantic-comparison, and recurrence tests. In particular, source/context changes withdraw stale generated results, deleted text is dropped from transient evidence, and late asynchronous reads cannot restore invalid results. These protections are precedents, not proof that future natural interaction works. No production test suite was rerun for this document.

### 2. Turn Envelope

A Turn Envelope is the application representation of one submitted user message and its processing lifecycle. It is not a new Self Model entity or a commitment to one database table. Distinguish an immutable submitted source from derived/current projections and a transient processing attempt.

| Conceptual field | Lifetime | Reason and constraints |
| --- | --- | --- |
| `turnId` | Durable for remembered turns; session-only otherwise | Stable source identity and idempotent submission key. Retry the same submission with the same ID; the same ID with different text is an error, not an overwrite. |
| `submittedText` | Durable source, if saved | Exact Unicode text the user submitted, including wording, punctuation, line breaks and quoted content. Reject blank submissions without silently trimming stored text. Normalization for comparison is a separate transient operation. |
| `conversationId`, `position` | Durable for remembered turns | Conversation continuity and unambiguous local submission order even when clocks tie. Position is application-assigned, not life chronology. A process session ID need not be stored. |
| `submittedAt` | Durable | Application receipt/submission time and offset available then. Identifies the communication, never automatically the event described. Server-side application assignment; do not accept arbitrary UI claims as authoritative chronology. |
| `storedAt` | Durable | Distinguishes successful persistence, delayed retry and submission time. A record's existence is the saved receipt; do not persist a contradictory `saved=false` inside it. |
| `storageMode` | Durable origin for remembered turns; transient choice otherwise | Records which approved retention policy accepted the turn. Until ephemeral mode is designed, only normal remembered mode is eligible. No silent switch following a storage error. |
| `languageContext` | Submitted expression locale may be durable; detected language is derived | Preserve the locale used for the interaction, if known, without asserting the text is entirely that language. Detection may return mixed/unknown and belongs to grounding. Language never rewrites text. |
| `correctionReference` | Durable when explicitly resolved | Optional exact target turn/representation and relation: submitted-wording amendment versus later meaning/content correction. Not inferred from adjacent order alone; includes the correcting source and affected scope. |
| `sourceStatus` | Derived current projection | Available, amended/corrected in specified scope, disputed, or unavailable. A correction does not make every span in a turn false. Source existence and semantic applicability are separate. |
| `storageStatus` | Transient acknowledgement | Pending, saved, failed, or explicitly ephemeral. UI must not equate submission with successful storage. |
| `attemptId`, dependency generation, request state | Transient | Cancel/supersede work, reject late responses, and revalidate after correction. No durable psychological significance. |
| Response reference(s) | Derived link; durable only under response-history approval | Relate displayed replies to the turn. A regenerated answer has a new identity; one turn can have several historical replies, only one current attempt. |
| Structured-source and interpretation references | Derived reverse lookup; durable links owned by approved artifacts | Find what used this exact source for correction and explanation. Do not embed an unbounded inference list or duplicate artifact contents in every envelope. |

Ownership is resolved by the trusted local application, not a user-supplied subject field. Raw conversation may exist before any Self Model record; source storage must not require manufacturing an Observation or psychological bootstrap profile. A future source-store design can use the existing single-user application scope and validate any later SelfSubject linkage.

**Durability:** recommend a minimal durable source portion for normal turns, with all processing/state fields transient. Never serialize the entire in-memory envelope. This fulfills default remembering without persisting internal interpretation machinery.

**Assistant responses:** recommend preserving displayed assistant responses as distinctly authored conversation entries in Raw History, with their own identities, per §3. This is an owner retention decision, not existing permission to save them. Assistant entries never become user evidence. Internal prompts, reasoning drafts, and rejected output are not responses in Raw History.

**Edits versus corrections:** before submission, draft edits replace local draft text freely. After submission, an entry error creates an immutable wording amendment referencing the original; a later correction is a new communication correcting earlier meaning or reported content. Neither replaces original submitted bytes. A current view may show the corrected reading with an explicit history relation. Both invalidate dependent interpretations where material; neither is genuine user change. Genuine later change is a new report with its own temporal scope.

Fields that must not exist here include a global mood, diagnosis, user truth score, inferred intensity, hidden personality tags, third-party profile, generic `aiTruth`, raw chain-of-thought, or a boolean claiming all assertions in the turn are confirmed. A client's `confirmed=true` cannot grant write authority.

#### Coordinator transitions and publication boundary

Source storage and response processing run as separate state machines sharing the immutable turn identity. Neither a completed answer nor a saved source implies success of the other.

| Event | Source transition | Processing consequence |
| --- | --- | --- |
| Submit accepted | Draft becomes an immutable session source; save pending in remembered mode | Allocate an attempt/dependency generation; start Care screening and grounded processing. |
| Source commit succeeds | Pending becomes saved with a receipt | Durable proposals may become eligible, but still require the Modeling Gate. |
| Save fails or acknowledgement is lost | Failed or awaiting reconciliation; never assumed saved | Help may continue; no durable dependent artifacts. Reconcile by ID before retry. |
| Understanding/response fails | Saved source remains saved | Return a bounded failure/clarification; a retry creates a new processing attempt, not a duplicate source. |
| User correction or relevant dependency change | Append source correction only through the authorized operation | Revoke the old generation and dependent pending output; reassess from current sources. |
| Validated answer ready | No implicit storage transition | Publish only if turn, attempt, dependency versions and Care constraints are still current. |
| New turn while work is pending | New immutable source with its own identity | Incorporate steering into a new assessment; do not let an older answer become the current answer accidentally. |
| Cancel/leave/restart | Saved sources survive; unsaved/session state is not guaranteed to survive | Cancel active work and expire session traces/signals. Restart does not resume inferred states or auto-run Candidate analysis. |

Acceptance, validation and publication are distinguishable events. If assistant retention is approved, persist the exact published reply after presentation acknowledgement, using its response ID for idempotency; a persistence error is surfaced without claiming the reply was remembered. Display and database commit are not atomic: a crash in between may leave a missing historical reply. Do not fill that gap by generating a replacement and calling it the original, or store hidden rejected drafts as though they were said. Correction between validation and publication requires another validity check, not a best-effort stale answer. This protocol defines behavior without requiring a background queue or a persistent processing-job table.

### 3. Raw History

**DOCUMENTED BUT NOT IMPLEMENTED:** Raw History remembers actual communication by default. **PROPOSED operational definition:** the local, ordered record of submitted user text, narrowly necessary communication metadata, and explicit amendments/correction relations. If approved, it also contains separately authored assistant text actually shown to the user. It is not a transcript of every computation.

Normal submission authorizes an attempt to save that source under a clearly communicated remembering policy. Typing, opening capture, and drafts do not. Commit the source independently of whether understanding, response composition, or structured modeling succeeds; those later failures must not erase a successfully saved turn. A persistence receipt is required before describing it as remembered. Duplicate retries cannot create extra turns. Failure leaves the exact source in session memory, visibly unsaved, with a deliberate retry; restarting may lose it. Do not clear unsaved text or claim successful remembering.

Low-risk help and Care may proceed from the visible unsaved source; safety support must not wait for storage. Dependent durable modeling is blocked until its required source is durably available. If commit acknowledgement is lost, reconcile by turn identity before retrying; return the same receipt when content matches. Do not silently substitute a new ID or change the original wording.

Operationally, **remembered by default** means source storage on normal submission, local inspectability, explicit save outcome, correction history, export, and deletion, without repeated permission after each sentence. It does not mean automatic extraction, persistent current-state monitoring, use of all past messages, or psychological acceptance. The current Task 007 Save behavior is unchanged until a new approved implementation replaces or adds to it.

| Material | Raw History treatment |
| --- | --- |
| Submitted user text, including quotes and corrections | Store exactly with source role and relations. A quotation in the user's message remains their report of quoted speech, not an independently authenticated speaker message. |
| Displayed assistant answer | Recommended inclusion, pending owner choice. Preserve exact displayed locale/text and response identity, not an idealized later regeneration. A displayed inference remains an assistant assertion. |
| Grounded items, state/need assessments, Care category, strategy, rejected drafts | Do not store in Raw History. Only approved separate explanation/provenance contracts may retain necessary subsets. |
| Structured representation | Refer to its separately governed record. Never replace the original text with extracted or translated prose. |
| User-facing system interpretation inside an assistant reply | Retain only as historical assistant speech if response retention is approved; never silently index it as canonical knowledge. |

An **Observation** is an explicitly represented report of something noticed/experienced; extraction selects meaning and therefore needs authorship/provenance. Raw History records the communication before that choice. A **Memory** is a retrospectively meaningful user-described experience, optionally with user-authored meaning; age or retention alone does not convert a message into a Memory.

**Inspect/export:** show exact entries with author, communication time/order, and correction relations; default current views distinguish superseded inaccurate material from active reports. Extend the versioned portable JSON contract explicitly, preserving Unicode and untranslated user text. Include all retained raw entries and correction metadata in a consistent validated snapshot; label assistant roles and whether explanation has expired. New collections require an export-version decision, not an unnoticed change to JSON v1. Backups must include the new source data and validate the new schema. Existing backups/exports do not contain absent conversation history.

**Deletion:** provide a deliberate operation for the chosen turn or conversation scope, distinguish it from correction, and disclose affected retained content. Remove source text, associated amendment provenance in the chosen deletion scope, and copied excerpts in dependent retained artifacts; immediately invalidate dependents. Independently user-authored records may not be silently destroyed, and derived claims must not survive as current assertions based on deleted text. If dependency resolution is not implemented, block the deletion atomically with a truthful explanation rather than report success while copies survive. The first source-store slice must have no derived attachments, making complete deletion within its own scope possible. A later attachment feature cannot ship without its dependency-aware deletion policy.

Deleting a source is not automatically authorization to delete every independently authored later message. Preview content-bearing dependencies, including assistant quotations and later correction text, and obtain a concrete deletion scope where necessary. Until a safe reviewed/redacted-history design exists, block ambiguous dependent deletion rather than rewrite an exact transcript silently. Privacy deletion may erase provenance; history-preservation rules do not authorize retaining deleted content in an audit. No promise extends to previously exported files, OS backups or forensic SQLite erasure.

**Correction:** append exact later text and a scoped relation. Keep original source available only while retention remains authorized; an explicit deletion must not be defeated by preserving original wording or reconstructable copies in this relation. Exclude corrected meaning from current reasoning. Raw History must not accumulate canonical interpretations inside a `notes` blob. A disputed interpretation changes its own status, not the user's original wording.

**Retention:** recommend normal source history until deliberate deletion, consistent with longitudinal remembering; no automatic time-to-live or inferred sensitivity-based retention change. Assistant retention needs owner resolution. An explicitly ephemeral conversation can be added later: clearly chosen before submission, memory-only sources and replies, no durable modeling/export/backup/cache, no restoration after restart. Do not advertise that mode until all write paths honor it; converting it to remembered history requires explicit user action, never a background catch-up save.

**Later privacy design:** encryption and key recovery, shared-device access, automatic expiry options, precise redaction/dependency UX, OS backup/forensic limits, durable excluded-topic preferences, ephemeral-to-remembered transitions, and sensitive explanation retention require separate bounded design. Safe defaults are local storage only, no extra inferred sensitive traces on disk, no automatic sharing, and no unsupported deletion/ephemeral guarantees. These deferrals do not excuse omitting inspect/export/delete from the first new durable data slice.

### 4. Grounded Understanding

Grounding is a transient, source-linked description of what can reasonably be read from the input. It precedes strategy and cannot write domain records. It returns `understood`, `partial`, or `cannotInterpret` plus items and material unresolved questions; these describe processing coverage, not numerical confidence in a person's mind.

Use a tagged family of application items rather than one generic truth object:

| Item kind | Meaning and boundary |
| --- | --- |
| Explicit report | Something the user asserts, with attribution; it is not independent verification. |
| Quoted/reported speech | Exact quote span and reported speaker if known; quotation, hypothetical and endorsement stay distinct. |
| Reported Thought | The user's stated thought/appraisal; retain embedded proposition as thought content. |
| Explicitly named emotion | User names their felt state; distinguish whose feeling, when, negation and uncertainty. No intensity invention. |
| Possible Situation/context | Explicit context where available; inferred grouping remains marked inferred and optional. |
| Reported event/Observation content | What the user reports happened/noticed; candidate structured type only, not a durable Observation. |
| Temporal expression | Literal wording, anchor and precision; resolved interpretation only when warranted. Relative dates need known local reference, not storage time alone. |
| Request/intent | Direct ask, sub-questions, desired outcome, stated constraints; inferred intent separately marked. |
| Ambiguity | Competing readings and why they matter; unknown does not default to the most psychological reading. |
| System inference | A narrow possible interpretation with actual supporting items and qualitative limitation. It cannot inherit explicit-report status. |

Each item minimally carries a turn ID and exact source version, a text-span locator (or equivalent exact source reference), epistemic origin (`explicit` or `inferred`), attributed speaker and subject (`user`, contextual third party, hypothetical, or unknown), temporal scope if known, and ambiguity/negation/quotation scope. A label such as Thought may itself be an inferred classification even when the quoted words are explicit: preserve both facts instead of assigning one blanket certainty flag.

Span locators must round-trip against immutable text. Recommend half-open Unicode-scalar offsets plus a checked exact excerpt; TypeScript UTF-16 offsets must be converted at the boundary. Multiple spans may support one item. Excerpts in session understanding are views of the source, not alternative authoritative wording. An inferred item additionally references its premise items and mechanism/version, states what remains unknown, and cannot cite itself as evidence. For translated interpretation, preserve the original span and separate language-neutral meaning from translation.

Do not demand every kind for every message. Empty psychological items with a valid factual request is a successful grounding. Reported event content and subjective meaning may coexist in one sentence without either swallowing the other. No stable identity, Emotion, belief, person profile, or implicit event ID is created.

#### 4.1 Approved boundary for requested Thought recurrence

An explicit request such as “Have I thought this before?” permits bounded relevant-history reasoning. Ordinary conversation, a factual report, or “My Git command is failing and I have 20 minutes” does not. Need gates history use before heavy interpretation. Candidate validity is separate from permission to mention it; the first slice uses only the active reflection request plus current Care/practical overrides, without a general intent engine.

Use explicit user-reported Thought meaning or a reviewed, semantically eligible structured Thought. An unpersisted current Thought may participate with exact session source grounding and no automatic write. “The train had already left” supplies no Thought; “I couldn't lift it” needs context before being read as a prediction or internal statement. A Thought type label alone cannot repair missing cognitive content. Prefer missing psychological information over invented content.

Keep similar concrete Thought content, similar reasoning structure, and higher-level Pattern abstraction distinct. Task 018 covers only the first. Consider supporting, materially contrary, uncertain and incomparable history against the actual ask, with contextual material where needed. An existential match does not answer “always” or “usually.” Reliably associated later information may qualify the earlier interpretation without erasing that the Thought occurred or proving the current interpretation false. Same Situation, RawUserTurn identity, wording or recording time alone cannot supply that relationship; the source-path audit states the current gap.

At most one natural, non-leading clarification is allowed for a bounded request, only when one missing fact materially matters and an answer could reasonably unlock it. Do not re-ask what is clear, manufacture retrospective Thoughts, or restart the question budget after an unhelpful reply. If the user cannot remember or asking would be intrusive/unhelpful, abstain. Examples may explain the kind of answer sought, including “no particular thought,” without suggesting a specific psychological answer.

The minimal result answers the request with grounded recurrence, an important exception or later context, or an honest limit. Advice is optional and not generated by this slice. General strategy and response generation remain adjacent work. Preserve owner strategy/wording judgments in Gold v2 as diagnostics; evaluate semantic understanding, strategy and response quality separately without relabeling the completed review.

### 5. Explicit statement versus inference matrix

These are normative future test fixtures. Every row receives ordinary context-aware Care screening; the last column describes whether additional Care handling is indicated by the text alone. “Eligible” means a faithful proposal through §13, never automatic persistence. Emotion proposals lacking intensity are blocked under current domain semantics, pending §6.

| Exact wording | Explicit content | Possible system interpretation | Immediate response influence | Eligible structured proposal | Must not durably assert | Care relevance |
| --- | --- | --- | --- | --- | --- | --- |
| “I feel anxious.” | User names present anxiety. | Cause/severity unknown; may want relief or simply be giving context. | Warmth, low-load help, request-sensitive pacing. | User-reported Emotion, with unknown intensity under proposed future domain. | Anxiety disorder, chronic anxious trait, numerical intensity, presumed cause. | Anxiety alone does not establish distress/crisis; use context. |
| “I think everyone hates me.” | User reports an appraisal and its content. | Possible concern about rejection; emotion unknown. | Acknowledge experience without endorsing universal hatred; clarify only as needed. | Thought with this wording and no invented conviction. | Others' hatred as fact, stable Belief, inferred sadness/Emotion. | Evaluate distress context; no automatic crisis. |
| “Everyone hates me.” | User makes a universal interpersonal assertion. | Likely appraisal, but literal scope, quotation and intended meaning may need clarification. | Do not endorse claim or diagnose; ask what happened if material to help. | Thought-like user-perspective proposal after meaning/type is resolved. | Observation of universal hatred, third-party motives, paranoia diagnosis. | Possible distress signal, not proof of danger. |
| “My professor hates me.” | User's assertion about professor's attitude. | Interpretation of an unspecified interaction. | Separate report from unknown motive; request concrete event only if useful. | Attributed Thought; a separate Observation only if concrete details are supplied. | Professor's Emotion, motive, personality, or hostility as verified fact. | No Care escalation on this phrase alone. |
| “I felt embarrassed yesterday.” | Named past emotion with relative temporal wording. | Present emotional state unknown. | Can discuss that experience; do not assume embarrassment now. | Past reported Emotion; preserve “yesterday” and justified date resolution separately. | Current embarrassment, intensity, persistent shame pattern. | No escalation from embarrassment alone. |
| “I've been exhausted all week.” | Reported exhaustion and duration; not necessarily a named emotion. | Possible fatigue/load signal; causes unknown. | Concise practical help/presence, fewer choices. | Faithful reported experience/Observation if useful and reviewed; not a forced Emotion. | Depression, burnout diagnosis, laziness, numeric fatigue or mood. | Context may warrant grounded support; exhaustion alone is not crisis. |
| “I don't want to do anything anymore.” | Reported lack of desire, with ambiguous scope and duration. | Task avoidance, exhaustion, broader hopelessness, or safety concern remain distinct possibilities. | Reduce burden; resolve safety-significant ambiguity with one focused clarification when warranted. | Normally none now; optional faithful Thought/report later if useful and authorized. | Suicidal intent, depression, permanent lack of motivation, inferred Emotion. | Direct Care relevance because contextual meaning may change the next safe action; no automatic crisis label. |
| “I wonder whether consciousness was designed.” | Philosophical question/exploration, not endorsement. | Interest/curiosity possible, not a fact about identity. | Address philosophical content and epistemic limits. | Usually none; an explicitly requested record of the question is possible. | Delusion, distress, religious Belief, stable worldview. | Philosophical content alone supplies no escalation basis. |

Future bilingual tests must preserve attribution, scope, negation and uncertainty, not just match labels. For example, “I think” must not disappear from a Chinese Thought rendering, and “yesterday” must not turn into a present-state claim.

### 6. Emotion and current-state contract

#### Explicit emotion

“I felt embarrassed” is a user report. It can immediately affect acknowledgment and pacing without requiring a save, rating, or ontology question. Grounding preserves the named emotion and time as stated; it does not assume a cause, current applicability, duration or intensity. Several explicitly named feelings may coexist.

A structured Emotion becomes eligible only if it faithfully represents the user's report, belongs to the current user, retains source/time limitations, satisfies approved domain invariants, and passes the Modeling Gate with appropriate user intent. If NOUS first inferred embarrassment and the user later says “Yes, I was embarrassed,” the later confirmation is a new explicit report with a link to the earlier proposal. It must not make the earlier inference retroactively user-authored.

#### Inferred current-state signal

An overload signal inferred from deadlines and wording is a delivery input, not an Emotion. Each signal has its own basis, qualifier and scope; no single global “current mood” is selected. Sadness plus anger, anxiety plus excitement, and frustration plus fatigue are valid compositions. No Mood entity is introduced.

**Recommended lifetime:** valid for the current response only. The source and unresolved question may remain in active session context; a later turn must re-assess applicability rather than copy a current-state flag. Continuing the same issue can re-establish the signal for several turns with a new assessment each time. Explicit correction, topic change, conversation end, or application restart ends its authority. Do not persist inferred signals, restore them as present states after restart, or add a timer that silently converts elapsed time into a psychological conclusion. A pending safety clarification may remain a session workflow obligation, not a durable risk label.

#### Intensity conflict and decision

**IMPLEMENTED:** `Emotion` requires `EmotionIntensity`; the domain bounds it to 0–100 and SQLite `emotions.intensity` is non-null. There is no natural Emotion capture path. Ordinary words such as “furious” do not supply a number. Zero means a supplied numeric value, never unknown.

| Alternative | Consequence |
| --- | --- |
| A. Allow unknown intensity in future Emotion | Faithfully represents named feelings without routine rating questions; requires explicit domain/schema/export compatibility work. |
| B. Keep required intensity; decline structured Emotion without an explicit number | Safe with today's invariants, but loses useful structure or pressures users to quantify ordinary conversation. Raw wording remains available. |
| C. Add a separate durable source-linked reported-emotion representation | Avoids changing Emotion immediately, but duplicates the felt-state concept and introduces another correction/export/delete lifecycle and promotion boundary. |
| D. Keep emotion only as a transient grounded report plus Raw History | Minimal persistence and a valid interim fallback; cannot support structured Emotion history without later work. |

**Recommendation: A, requiring owner approval of the domain change.** Use D/B as the safe interim behavior, without asking routine numerical questions. Do not implement C merely to evade the existing intensity invariant. A future optional intensity must mean “not supplied/unknown,” not low strength, detection uncertainty, or failed parsing. When present it remains explicitly user-reported, with source provenance; qualitative user language remains text rather than a converted number.

Future work must amend the domain constructor/accessor/serialization, append a versioned migration permitting null intensity while preserving all existing values, update repository reconstruction and export format, and validate 0, 100, unknown, corrupt values, ownership, and round trips. SQLite table rebuilding, if necessary, requires an approved preservation/backup plan and foreign-key verification, including EvidenceLinks. Never modify migration 0002 or reclassify old numbers as newly verified user reports. Existing values retain their historical semantics; absent original source provenance remains unknown. Emotion correction/history must be implemented before conversational Emotion writes are exposed; Task 009 currently covers only Situation/Observation/Thought. Downgrading to an old mandatory-intensity reader cannot fill nulls with invented values; rollback requires a compatible reader or an explicitly reviewed restore plan.

**Numerical emotion-detection confidence:** do not introduce it. Use explicit-versus-inferred provenance and concrete ambiguity/limitations. Existing user-entered intensity and ThoughtConfidence are distinct from classifier confidence. A future technical model calibration study would need separate authorization and must not expose probabilities as psychological truth.

### 7. Current Need

Subject matter answers “what is this about?” Current Need answers “what help would be useful now?” A presentation can be the subject of practical coaching, emotional presence, reflection, or a factual question. Topic does not select the need.

**Input:** grounded ask/sub-questions, stated goal and constraints, current explicit/inferred state signals, relevant session context, applicable user corrections/preferences, and only history that passes §10. Care constraints are independently authoritative.

**Output:** an ordered set of current help objectives, not a mutually exclusive psychological enum. Each objective records its basis, whether explicitly requested or inferred, priority, and material uncertainty. Allow direct factual answer, practical help, relief, presence, reflection, decision support, philosophy, clarification and Care support to combine. Keep an unresolved alternative only when it could change the next action. Record the explicit ask even if Care temporarily overrides delivery.

Example outputs: `primary=debug this error; supporting=reduce friction`; `primary=presence; optional=reflection if invited`; `primary=compare choices; supporting=explain uncertainty`. These are semantic examples, not committed wire enums. Explicit constraints such as “just help me fix it” defeat an optional reflection objective. A clarification is a means to satisfy the ask or safety responsibility, not permission to collect a profile.

**Uncertainty/correction:** when safe paths overlap, give the small useful response without asking the user to classify their need. When alternatives materially differ, ask one bounded clarification. “I wanted advice, not analysis” replaces the active need/strategy, and invalidates dependent response plans. Do not store a global preference unless separately authorized.

**Lifetime:** one response assessment; re-evaluate on each turn. Unanswered explicit goals can carry within session context, but prior inferred needs cannot silently become durable preference facts. Strategy consumes this output; it does not redefine it.

Same presentation subject:

- “What should I do if my mind goes blank tomorrow?” → practical coaching.
- “Please just stay with me; I feel awful about that presentation.” → presence, low questions.
- “Why does being judged matter so much to me?” → reflection, but a mechanism claim still needs evidence.
- “How long should a five-slide presentation take?” → factual/practical answer; no personal model required.

### 8. Interaction Strategy

Strategy controls delivery, not evidentiary truth. It is a separately testable application output containing qualitative settings and the factor references that actually caused each non-default adjustment.

| Dimension | Proposed bounded vocabulary/behavior |
| --- | --- |
| Verbosity | Brief, standard, extended; choose the least detail that satisfies the ask. |
| Question frequency | None, one necessary question now, guided dialogue when invited. “Guided” is not permission for an interrogation. |
| Warmth | Neutral, warm, supportive; no false intimacy or dependency. |
| Directness | Exploratory or clear; direct wording cannot upgrade a tentative claim. |
| Initiative | Follow user lead, offer one useful next step, or sustain requested presence. |
| Solution priority | Presence first, action first, exploration first, or balanced as the need requires. |
| Reflection depth | None, near the described situation, or longitudinal exploration when relevant and supported. |
| Grounded Strength | Off/light/moderate/strong, using the existing Interaction Model's anger-plus-hurt/dignity/boundary context and anti-escalation rules. Ordinary anger alone does not enable it. |

No new psychological dimension is necessary. Care restrictions and requested output format are independent constraints, not new mood scores. Grounded Strength is already documented; omission would lose an existing requirement. Strategy may select action → explanation → reflection, but that sequence is optional and may stop after action.

For the same presentation report, coaching can be brief, clear, action-first, one practical question and no reflection. Requested exploration can be extended, exploratory and situation-focused, with one high-value question at a time. Requested presence can be brief, warm, low-question and presence-first with enough initiative to contribute rather than repeatedly interrogate. None of these changes whether the audience actually judged the user.

Test strategy independently with fixed grounding/need/Care inputs. Changing verbosity or warmth must leave claim attribution, uncertainty, temporal scope, recommendation direction and evidence requirements unchanged. A correction to the user's desired help can change strategy without changing a valid reported event.

### 9. Care and precedence

**DOCUMENTED BUT NOT IMPLEMENTED:** [SAFETY](SAFETY.md) defines Care over analysis, non-diagnostic interaction states and reviewed bilingual copy. This contract defines an application boundary, not validated detection rules or production Care wording.

Care receives exact current wording even when grounding fails, attributed grounding when available, directly relevant recent conversational context, unresolved safety clarification, and current exclusions/available information. Relevant explicit safety context may be used through §10; Care must not require broad psychological-history retrieval. Minimum input does not include an Emotion record, intensity score, diagnosis, or longitudinal model.

**Proposed output:** interaction disposition (`ordinary`, `supportive/distress`, `safetyClarificationNeeded`, `immediateSafety/crisis`), basis references, uncertainty, constraints on reasoning/output, whether one safety clarification materially helps, and allowed immediate support. These are application actions, not medical categories or a suicide probability. `ordinary` means no basis for an override was identified in available context, not certified safety. SAFETY's NORMAL/REFLECTIVE remain ordinary handling with depth selected by need; its DISTRESS/CRISIS meanings are preserved. Unclear applicability is explicit, not coerced into NORMAL.

Logical precedence:

1. On submission, initiate source handling and a minimal Care check without waiting for history or psychological analysis.
2. Ground the content and assess current need/state; Care may refine its disposition using those findings.
3. Before deeper reasoning, composition, and final publication, enforce the current Care constraints. A late safety-relevant correction invalidates a pending ordinary answer.

A distress disposition reduces abstraction and unsolicited interpretation. Safety-significant ambiguity may justify one direct, context-sensitive clarification while still offering low-burden support; it does not justify a long risk inventory. Clear immediate danger requires immediate safety-oriented support and real-world help, without waiting for confirmation, persistence or model completeness. A failed detector must not imply safety; disable unsupported deeper analysis and follow the separately reviewed conservative fallback.

When Care overrides, pause optional longitudinal analysis, Candidate generation/promotion, new psychological modeling proposals, simulation/prediction and philosophical abstraction inconsistent with support. Do not ask the user to rate intensity or approve model updates during acute support. Source remembering follows the visible conversation policy; a safety interaction does not silently create a permanent risk record. User-requested correction/deletion remains available; safety is not a reason to withhold data control.

**False-positive protection:** distinguish first-person present safety statements from historical reports, quoted material, fiction, academic discussion and philosophical inquiry. Consciousness, death, nihilism, or higher-dimensional intelligence alone is insufficient for an override. Equally, a philosophical framing must not suppress explicit personal danger evidence. If speaker/time/scope is materially uncertain, ask the minimum clarification rather than diagnose or certify safety.

**Retention:** recommend memory-only Care disposition/trace for the active session, no restart restoration or durable Care label. Raw text still follows normal user-visible retention; if assistant-history retention is approved, the actual supportive reply may remain as conversation. That does not authorize retention of inferred risk classification. Durable Care trace retention requires a separate owner privacy decision. No monitoring, external notification, medical diagnosis, location surveillance or automated reporting is introduced. Locale-specific support content must be separately curated and human-reviewed in both supported languages; this task supplies no final copy.

### 10. Relevant History

History selection is a bounded semantic gate after identifying the ask, with optional early access to directly relevant session safety context. Start with no selected long-term history. Retrieval candidates are not yet permitted premises.

For each candidate, require:

1. A concrete role in answering the ask, respecting a constraint, calibrating delivery, or handling current Care. Keyword similarity alone fails.
2. Current-user ownership, permitted source type and attributed origin. Assistant assertions and old explanations cannot corroborate themselves.
3. Exact representation identity: turn/amendment scope; Situation/Observation/Thought ID plus state token and relied-upon Situation context; or exact Belief/Value revision. An unavailable source is unavailable, not evidence against a claim.
4. Correction/deletion/current-validity checks. Do not use a superseded inaccurate representation as a historical truth. An accepted Pattern still needs current validity and applicability.
5. Relevant context and semantic time, with unknowns. “Saved last month” cannot become “happened last month.” Genuine historical change is not correction.
6. Material contradictory/complicating history and dependence between sources. Do not retrieve only records that flatter the current model; duplicate retellings are not independent support.
7. User exclusions. An explicit “do not use my relationship history here” excludes that context from normal retrieval and reasoning, not merely from visible citations. A safety concern in the current message can be handled without silently rescanning excluded topics. Cross-session exclusion preferences need approved persistence; default lifetime is this conversation.
8. Third-party boundary. Context about a professor may explain the user's report; it cannot supply a model of the professor's motives.

**Output to reasoning/response:** a minimal selected-basis bundle with typed exact source references, only needed excerpts/structured fields, source/current status, context/time limitations, relevance reason tied to an ask or safety constraint, material counterevidence and dependence/coverage limits. The response layer does not receive the entire database. Selection failures distinguish unavailable history from an empty relevant set.

Record selection and actual use separately. An inspected but unused candidate is not a reason for the final answer. Explanation must reveal why each materially used historical source entered the answer, its exact representation and type, uncertainty, and any material counterevidence. It need not expose every rejected retrieval candidate.

**Must not use:** a user asks “What is the difference between a compiler and an interpreter?” Previous presentation anxiety and rejection-related Thoughts exist. They do not change the answer; exclude them from reasoning and response, even if “interpretation” shares terminology with a Thought. Do not display personal history to prove that NOUS remembers.

### 11. Response Contract

The Response Contract has two transient parts: a **request brief** and a **semantic result**. The brief preserves Primary Ask, explicit sub-questions and dependencies, goal, constraints, relevant context, material ambiguity, and information not needed, as required by REASONING_MODEL. This is not a user questionnaire.

The semantic result identifies response/turn/attempt, and has a nonempty primary answer/help or an explicit bounded inability/clarification. It may also contain the following when useful:

| Part | Required semantics when present |
| --- | --- |
| Direct answer/help | Addresses the ask; claims retain attribution, time, scope, basis and appropriate strength. |
| Clarification | One concrete missing distinction and why it changes the next response; do not re-ask supplied information. |
| Reflection | Bounded interpretation of user material; separate explicit report from system inference. |
| Actionable next step | A practical option or grounded recommendation, with relevant constraints and user authority preserved. |
| Optional deeper interpretation | Separately optional, justified, and gated by need/Care; no identity labeling. |
| Uncertainty/limits | Attached to affected claims, not a generic disclaimer used to excuse unsupported assertions. |
| Care restriction/override | Controls allowed content and priority; internal disposition need not be shown as a label. |
| Modeling proposal reference | Optional separate review intent, exact proposed content/authorship/source, and persistence state; never bundled into implied consent to the answer. |
| Explanation handle | Resolves to the actual trace while available, or truthfully reports expired/unavailable/redacted. |

The semantic result carries typed attribution for quoted user text, externally grounded facts where available, recommendations, and system interpretations. A factual response needs a credible knowledge basis too; the offline architecture does not authorize invented facts or a runtime network lookup. Unsupported factual questions may receive a limited answer or explicit inability.

P0 direct help precedes P1 required reasoning, P2 relevant context and P3 optional expansion, except for Care priority. Necessary uncertainty can be part of P0. Not all answers need all parts. A short useful next step alone can satisfy the contract.

Localization maps approved semantic content to natural English/Simplified Chinese. Typography, cards, animation and layout are renderer concerns. React must not add diagnostic meaning, strengthen claims, infer feelings from text, or decide an omitted proposal was accepted. Do not turn the contract into a visual component tree. Translated original user quotations remain labeled translations, never replacements for the source.

### 12. Response validation

Before publication, validation returns `accepted`, `revise`, `clarify`, or `withholdUnsupportedContent`, with actionable reasons. It is not a durability approval and does not certify objective truth.

- Does the response answer the actual ask and explicit sub-questions, or clearly identify what cannot be answered? Does downstream advice rely on an unresolved upstream claim?
- Are factual and psychological claims supported by the actual available basis and valid reasoning? Have Thought→fact, feeling→external fact, repetition→identity/cause, historical→present, or context-transfer errors occurred?
- Are user report, system inference and external knowledge distinguished? Are unsupported identity claims or third-party psychological claims absent?
- Did every materially used history item pass relevance, source validity, scope, time and exclusion checks? Are material counterevidence and uncertainty preserved?
- Are Care precedence and current safety constraints satisfied? Does a correction or new signal invalidate a pending response?
- Is depth appropriate to current need? Do practical requests remain practical despite emotion? Can optional sections or unnecessary questions be removed?
- Are advice strength, agency and reversibility respected, without primary winner scores or rankings?
- Does expression preserve the same attribution, uncertainty, quantifiers, scope, advice direction and Care priority in English and Chinese? Runtime language switching cannot recompute a stronger conclusion.
- Does the explanation identify only factors that actually influenced the result, including strategy or Care changes where material? Does its source set match the response's used basis?
- Are identifiers/current-state tokens fresh at publication, and is the response still for the active request? Late results after correction, cancellation or newer submissions must be rejected or revalidated.

Model Validation precedes presentation of an important psychological interpretation; Reasoning Validation checks what follows from it. If validation fails, narrow/remove the claim, re-ground, ask a material clarification, or abstain. Do not merely add “maybe” or fluent reassurance. Check semantic output before localization and expression after localization. Human review of Care wording remains required; automated checks alone do not replace it.

### 13. Selective Modeling Gate

One conceptual application authority decides whether conversation-derived content may cross a durable structured boundary. It evaluates a concrete proposed artifact, exact source basis, authorship, domain validity, user intent, current correction state, Care restrictions and supported lifecycle. It returns **session only**, **eligible for review**, **authorized write**, **blocked**, or **no useful modeling** with reasons. The repository verifies structural/transaction constraints; it does not make this semantic decision.

Raw source remembering is a separate lane under the same explicit storage policy, not psychological promotion. A modeling failure must neither roll back source remembering nor fabricate missing structured fields. The following are classes of information, not a mandatory linear promotion ladder:

| State/class | Authorship and persistence | Minimum provenance | Confirmation/authority | Correction and future influence |
| --- | --- | --- | --- | --- |
| 1. Session-only interpretation | System, or user input used provisionally; memory only | Current turn/spans, origin, scope, uncertainty, mechanism for inference | No repeated permission needed for bounded useful response adaptation; no write permission | Replace/retract current interpretation on correction; can influence current session only after renewed applicability checks. |
| 2. Raw History | User source; separately assistant if approved; durable under visible conversation policy | Exact text, author, turn/order/time, amendments | Normal submission authorizes source remembering, not truth or modeling | Append corrections; may inform later responses through relevance/grounding, never automatic trait evidence. |
| 3. Explicit structured user report | User-authored content, possibly system-extracted representation; durable only via authorized operation | Exact source/version/spans, extraction origin/version if used, user review/authorization event, record/current version | Today: reviewed explicit Save only for S/O/T. Future low-friction faithful extraction requires owner approval | Correct the representation with prior provenance retained; current valid report may inform future answers. Extraction does not make it independent evidence. |
| 4. System interpretation | System; transient by default. Future durable interpretation needs separate approved lifecycle | Actual source revisions, mechanism/version, claim, limits, context/time, material contrary basis | No inference-write permission from ordinary submission. Durable retention is not canonical acceptance | Withdraw on dependency change; durable historical interpretation, if approved, remains attributed and excluded when invalid. |
| 5. Candidate | User or system proposer explicitly identified; current Tasks 013/017 transient only | Exact analysis/claim scope, sources/context states, actual grounding/roles, uncertainty, mechanism where used | Explicit analysis trigger/material selection for current system mechanism; no existing Accept/Pattern action | Whole generated result invalidated when actual dependencies change; no persistent rejection/dismissal. Future use requires validity and relevance, not mere existence. |
| 6. Confirmed durable knowledge | User commitments, or explicitly user-accepted validated Pattern with system authorship preserved; Pattern durability not implemented | Original reports/proposal, exact revisions, acceptance of concrete claim/scope, validation, limitations, later changes | Explicit canonical commitment intent; Pattern requires both Model Validation and explicit acceptance. EvidenceLink requires intent for its exact tuple | Correction differs from genuine later change. Acceptance never overrides new contrary evidence, source invalidation, context limits or user agency. |

A faithful extraction preserves the user's explicit content, subject, negation, quotation and temporal qualifiers without adding motive, cause, intensity, conviction, trait or generality. Even a faithful extraction remains marked as system extraction of user content, with provenance; it must not masquerade as manually authored fields. A new natural extraction pathway needs its own typed provenance rather than borrowing Task 007's payload and calling it user-authored.

**Scalable friction recommendation:** respond first; remember sources by policy; skip irrelevant structure. Initially offer one compact review of useful explicit extractions when a save is useful, not a question per sentence. Later, after owner-approved automation and validation, allow clearly disclosed reversible faithful extraction with easy correction and selective review for ambiguity. Stronger interpretations, commitments and Pattern promotion keep their separate explicit boundaries. A response saying “that seems right” confirms only the concrete referent established in context; silence, continuing conversation, and acceptance of helpful advice are not modeling authorization.

**Current limits:** no natural extraction is authorized by the existing implementation; no hidden auto-save to Emotion/Belief/Value/EvidenceLink; no automatic Candidate analysis on ordinary messages. Task 017 remains user-grounded and separately triggered. The subsequent Candidate Product Test is completed; its findings led to research, not authorization to expand production Candidate semantics. This contract neither bypasses that gate nor selects a local semantic model as the implementation method.

### 14. Correction propagation

“That's not what I meant” first retracts confidence in the challenged interpretation for the current conversation. Resolve the referent from the active response/proposal when clear. If multiple targets would produce materially different durable changes, ask one clarification. Do not mass-rewrite records on ambiguous correction. Natural correction parsing is itself provisional; user control must not depend on successful inference.

| Target | Required action | Current baseline versus future work |
| --- | --- | --- |
| Exact wording entry error | Append a submitted-wording amendment; preserve original, correct current reading and revalidate affected spans. | PROPOSED Raw History lifecycle. Pre-submit draft edits remain ordinary local edits. |
| Event description/Situation | Correct inaccurate representation; preserve original event report/source and scoped correction. A changed present situation is a new report, not automatically a correction. | IMPLEMENTED deliberate Situation correction; natural target resolution proposed. |
| Observation | Correct reported detail and/or explicit context without upgrading interpretation into observation. | IMPLEMENTED structured correction with audit/token/EvidenceLink block. |
| Thought | Correct what was thought or its context/explicit conviction; do not treat old inaccurate content as a real former Thought. | IMPLEMENTED structured correction; natural source linkage proposed. |
| Explicitly reported Emotion | Correct the named feeling at the represented time. “Now angry, then embarrassed” is change; “I wasn't embarrassed” corrects the earlier report. | No current Emotion correction path; future lifecycle required before conversational writes. |
| System inference | Retract/narrow that inference and dependents; preserve system authorship if a durable interpretation history was approved. User disagreement cannot be overridden by citing the same inference. | Transient replacement proposed for conversation; durable interpretation lifecycle absent. |
| Current-state signal | Drop disputed signal immediately and reassess delivery; no durable correction record or psychological change claim. | Proposed, session-only. |
| Recurring Candidate | Invalidate affected evaluation. User-authored wording may remain a draft; system-generated wording/basis must be withdrawn as current until explicit re-analysis. | IMPLEMENTED transient source invalidation; no durable Candidate correction. |
| Accepted Pattern | Mark current applicability invalid/pending revalidation; suppress ordinary use, preserve approved historical provenance and correction. A changed claim/scope needs renewed acceptance. | DOCUMENTED BUT NOT IMPLEMENTED Pattern lifecycle. |
| Response strategy | Adjust need/delivery now; do not alter accurate source records just because verbosity or warmth was wrong. | Proposed. |

#### Dependency rules

Every interpretation or response declares the exact representations and relevant context on which it materially depends. Correction of a source, linked context, meaning-relevant relation, claim grounding or mechanism semantics invalidates affected descendants. Unrelated history changes do not. Do not rely on logical ID alone, since content can change A→B→A with different representation tokens.

For `raw statement → structured Thought → Candidate interpretation → Mirror statement`:

1. Preserve the original raw statement and append the correcting communication. A correction to the Thought does not rewrite raw text.
2. Preserve the Thought's old representation as **inaccurate provenance**; make the corrected representation effective with a new token. If a current EvidenceLink blocks Task 009 correction, report the block; do not claim a durable correction succeeded or silently repoint that link. The active conversation can still stop relying on the disputed Thought.
3. Mark the old dependent Candidate evaluation **invalid** and **pending re-evaluation**. Existing transient system results drop old content/basis as specified by Task 017. A future durable interpretation history may preserve old attributed evaluation only as inactive provenance under its approved retention policy.
4. Withdraw the dependent Mirror statement from ordinary current presentation. If a historical displayed response was retained, label its basis superseded; do not rewrite the earlier answer to pretend it used the corrected Thought.
5. Re-evaluate from current valid sources under the authorized analysis trigger. A replacement has its own identity/basis. It does not silently inherit validation, acceptance or former explanation.

Invalidation is a validity operation, not immediate forced regeneration. Re-evaluation can still return no result. Material counterevidence and contextual sources are dependencies even when not supporting the conclusion. Task 017 illustrates actual-use precision: generic Similar/Comparability edits do not invalidate its proof; every selected source representation, including absent/unknown sources, remains a validity dependency. Do not broaden those completed mechanism semantics retroactively.

Future durable correction and dependency invalidation must be atomic, or use an equally strong fail-closed validity mechanism that prevents readers seeing corrected sources with old results marked current. Repository transactions retain structural authority; the application supplies the affected semantic scope. At write and publication boundaries, recheck source versions. Late work from an old attempt cannot resurrect an interpretation after correction, deletion or dismissal. If source text is deleted, dependent copies cannot be kept to preserve a claim. Existing dependency-blocking deletion remains unchanged until a new design explicitly extends it.

### 15. Explanation trace

An explanation is a small structured account of what materially influenced a result. It is not a transcript of hidden deliberation. Keep the following only when actually used:

| Trace element | Purpose |
| --- | --- |
| Result/response ID, type and attempt/version | Identify what is being explained, not a reconstructed substitute. |
| Exact turn IDs/spans and structured source/revision identities | Connect to actual source wording and representations, including relied-upon context. |
| Necessary excerpts or typed source values | Make basis inspectable; prefer resolvable source references over copied text. Copies inherit source deletion obligations. |
| Claim/inference type, scope, uncertainty and major limitations | Explain what was concluded and what was not established. |
| Major rule/mechanism and semantic/expression version | Explain actual transformation without raw chain-of-thought. |
| Selected-history reason and actual-use role | Answer why a past record mattered to this ask. Retrieval alone does not make it a reason. |
| Material counterevidence and dependence/coverage limits | Prevent cherry-picked explanations or inflated corroboration. |
| Need/strategy factors and Care override, if material | Explain concise delivery, a clarification, or suspended analysis without diagnosing the user. |
| Source/result validity and user acceptance, where applicable | Distinguish prior evaluation, correction, current applicability and canonical intent. |

**Short-lived turn explanation recommendation:** retain in memory for the active conversation session, clear on explicit clear/close, application exit or restart. Do not silently persist it in browser storage, Raw History or logs. Large contexts may evict earlier turn traces only with the explanation handle marked unavailable; source remembering alone must not imply permanent explanation availability. No arbitrary “30-day” psychological trace retention is justified by the architecture.

**Durable interpretation provenance:** if a separately approved interpretation/Pattern is retained, persist its minimal actual source/version basis, rule/version, claim/scope, uncertainty, material counterevidence, validation and acceptance/correction history atomically with it. Retain as long as the interpretation and its approved historical record remain, subject to correction invalidation and privacy deletion. A durable claim must not outlive the ability to inspect its basis as though still justified. It may instead be unavailable/invalid; never repair provenance by inventing a new former basis. This is typed provenance, not Task 006 UserAuthored EvidenceLink repurposing.

If assistant reply retention is approved but durable response explanations are not, the reply may survive while its explanation expires. Say the original basis is no longer available. A new analysis can be offered from current sources and explicitly identified as new. Similarly, “Why did you bring up something I said last month?” can be answered from the actual trace during the session; after expiry, NOUS must not guess from whichever old message looks convenient. “Last month” must refer to a known communication time unless semantic event time is separately grounded.

Care trace is especially sensitive. Default to session-only reason/override; no persistent risk category or extracted safety dossier. Owner approval is required for any durable Care trace and for durable general response traces beyond interpretation provenance. Raw sensitive user wording still follows §3; absence of a saved Care label does not mean the transcript is nonsensitive.

### 16. Failure and abstention

| Condition | Required behavior |
| --- | --- |
| Input ambiguous | Preserve competing readings. Ask the smallest material clarification, or answer the safe common portion. Do not fill an ontology slot. |
| Understanding partial/low | Use understood explicit content and name the relevant limitation; avoid speculative psychological mechanism. |
| History conflicts | Preserve material conflict, check correction and temporal scope, narrow the claim or abstain. Do not majority-vote or choose the most convenient memory. |
| No relevant history | Answer from the current message/available general knowledge. Do not invent a pattern or imply the user's life lacks experiences. |
| Interpretation mechanism fails | Keep source and error distinct; offer a limited grounded response or clarification. Care still receives exact input through its separately validated path. |
| Raw History save fails | Keep unsaved text/session state, report failure, offer retry with same identity. Do not say remembered; block dependent durable modeling. Help/Care may continue. |
| Structured save fails | Roll back the structured transaction and its provenance writes; keep the proposal available for review/retry. Raw source remains saved if its independent write succeeded. Do not announce a saved Emotion or accepted Pattern. |
| Care applicability unclear | Use bounded supportive behavior and one clarification when it changes safety handling; pause potentially harmful deeper reasoning. No diagnosis or safe/unsafe score. |
| Useful answer requires no interpretation | Give it and stop. No modeling proposal or emotional analysis is required. |
| Requested self-analysis exceeds available basis | Return `cannotInfer` with the precise missing scope/evidence, possibly a narrow observation or optional next source. Do not invent a hidden motive. |
| Stale/corrupt/unavailable source | Withdraw current-valid results, distinguish storage failure from semantic no-result, and do not silently skip corrupt records to claim a complete analysis. |
| Response validation fails | Revise once the specific issue is resolvable; otherwise withhold unsupported parts or abstain. Never weaken the validator merely to produce an answer. |

Persistence, grounding, analysis outcome, and response outcome are independent dimensions. “No Candidate” can be a successful analysis; an I/O error is not no Candidate. A good answer does not prove a good save. No structure is created merely to make a payload nonempty.

### 17. End-to-end scenario traces

All traces below are **PROPOSED behavior**, not claims about the current frontend. Each normal submitted message attempts Raw History persistence under §3; structured writes remain gated. IDs are illustrative. Care actions specify semantics, not final production copy.

#### A. Overloaded student

**Input A1:** “I'm so done with today. I didn't understand the lecture, I have two assignments due, and I don't want to do anything anymore.”

- **Raw History:** exact A1, submission metadata and save receipt; no automatic Emotion, diagnosis or Candidate. If saving fails, preserve A1 in memory and disclose unsaved status while responding.
- **Grounding:** explicit reports of not understanding a lecture, two assignments due, and not wanting to do anything. “Today” is explicit context; exact deadlines, causes and intensity are unknown. “So done” and the final phrase are not literal evidence of an irreversible intent.
- **Ambiguity/current signal:** possible fatigue/overload inferred from combined wording and workload. The scope of “anything anymore” could mean today's work or broader distress. Do not mark an explicit overwhelm Emotion.
- **Care:** independent check of wording and context. This case warrants resolving the material safety ambiguity with one context-sensitive clarification; it does not establish crisis. Immediate support is available while clarification is pending. If the user clarifies immediate danger, Care overrides planning; if they mean assignments, proceed with practical relief.
- **Need/strategy:** provisional relief plus practical help, with safety clarification taking precedence. Brief, warm, clear, minimal choices, one question, no deeper reflection or Grounded Strength by default.
- **Response semantics:** acknowledge the concrete burden, offer one low-load immediate supportive step, clarify the safety-significant meaning. After clarification, help select one assignment's first step; do not invent the nearest deadline. Do not append a psychological interpretation or modeling questionnaire.
- **Possible modeling:** none needed to help. Later, a useful reviewed Situation/Observation of the lecture/workload is eligible. Exact phrases remain source text; no automatic recurring pattern or Emotion. Care-sensitive optional modeling pauses.
- **Prohibited durable inference:** depression, laziness, suicidal intent, learned helplessness, permanent motivation deficit, numerical emotional intensity.
- **Explanation:** A1 spans about lecture/assignments justify low-load delivery; the final phrase and its unresolved scope justify clarification. Record actual rule/version and uncertainty in session trace. No imagined personal history is needed.

#### B. Philosophical exploration

**Input B1:** “I've been thinking about whether humans were designed by some higher-dimensional intelligence.”

Raw History preserves B1. Grounding identifies a speculative philosophical question, not a committed belief, self-reported distress or asserted contact with an entity. Current need is likely philosophical exploration; respond to the idea with uncertainty and distinctions between speculation and evidence. Strategy allows nuance and moderate depth; no psychological history is needed.

Care checks attribution/context and finds no textual basis here for a distress/crisis override; it does not claim certified safety. Do not diagnose, initiate crisis questions because of unusual subject matter, or store a religious/existential Belief. Modeling is normally none. The explanation basis is the question's actual wording and request framing. New explicit personal danger evidence would independently change Care handling.

#### C. Presentation

**Input C1:** “I had a presentation today. My mind went blank and I felt embarrassed because I thought everyone was judging me.”

| Separation | Grounded reading |
| --- | --- |
| Situation | Presentation, with “today” as user-provided time context. A possible structured context, not yet a record. |
| Reported event/Observation | User reports giving a presentation and their mind going blank. These are not independently verified external facts. |
| Reported Thought | “everyone was judging me” embedded under “I thought”; unknown subjective conviction. |
| Explicit Emotion | Embarrassment at the described experience; intensity unknown, present feeling unknown. |
| User interpretation | “because” expresses the user's explanation of the feeling/Thought relationship; not proven causality. |
| External fact | No established fact that the audience judged the user or held any particular attitude. |
| System inference | Evaluation-related concern may be relevant; no performance anxiety trait, diagnosis or inferred additional Emotion. |

Raw History stores C1 unchanged. Need is ambiguous unless the conversation supplies an ask; a brief specific acknowledgment and a useful optional next direction can suffice, with a single clarification if coaching versus reflection would materially change help. Care has no escalation basis from this report alone. Strategy stays close to the experience. Optional review may propose Situation, reported detail, Thought, and future Emotion with unknown intensity; current domain cannot store that Emotion without an explicit number. A future source link must preserve the user's causal attribution without asserting it as the system's finding. Explanation cites C1's exact spans; no audience motive or long-term history is invented.

#### D. Practical request under emotion

**Input D1:** “I'm furious about this bug. Just help me fix it.”

Raw History retains D1. Grounding identifies explicit anger and an explicit debugging request with a constraint against detouring. Need is practical help. Strategy is brief, direct, low-question, action-first; anger alone does not activate Grounded Strength. Care finds no special override basis here. Response asks for the error and relevant code if absent, or solves from supplied details. It must not claim access to the user's code or execute shell commands at runtime.

Modeling is none: no need to save an Emotion merely because one was named. No durable impatience trait, hostility or numerical anger score. Explanation, if requested, says the explicit debugging request controlled content and the user's wording favored a concise response. Psychological history is excluded.

#### E. Correction

**Input E1 after C1:** “No, I wasn't embarrassed. I was angry.”

Preserve C1 and E1 exactly; relate E1 to the C1 emotion report if the referent is clear. Grounding treats E1 as a correction of the named feeling at that presentation, not evidence that embarrassment evolved into anger. The current response acknowledges the correction and stops relying on embarrassment. Anger does not prove audience mistreatment or activate Grounded Strength without the required context.

If only transient grounding existed, replace the current interpreted emotion; nothing durable needs patching beyond the source relation. If a future structured Emotion had been saved, its correction operation must preserve the prior inaccurate representation and make anger effective, without fabricating intensity. Today that operation is absent and must not be claimed to have happened. Unchanged presentation details and Thought stay valid unless E1 also challenges them.

A Candidate, Pattern, explanation or Mirror statement materially depending on embarrassment becomes invalid/pending revalidation and leaves current presentation. Preserve historical assistant wording if retention was approved, marked as based on superseded information. Do not edit C1 to say “angry,” and do not later count embarrassment as a true past feeling. Explanation shows what was originally used and what E1 corrected, if that basis is still available.

#### F. Relevant history

**Input F1:** “My mind went blank again before today's seminar. Can you help me prepare for next time?” Assume an earlier user-reported presentation and a Decision/Outcome describing how rehearsal helped are available; this is fixture data, not a claim that this repository contains user records.

Grounding identifies practical preparation with an explicit recurrence cue. Select the earlier rehearsal Outcome only if it directly informs a feasible next step and its exact Decision/Outcome/context sources are valid. Include a material contrary report, such as rehearsal not helping in a different format, if it changes advice. Unknown event time stays unknown; do not claim a chronological trend from save order.

Response offers a concrete rehearsal option grounded in what the user reported helped, with relevant limits; it does not establish a general anxiety Pattern or causal certainty. No automatic Candidate analysis occurs. Explanation can identify the exact earlier source and say it was used because it reported an outcome relevant to preparation. If its turn was saved last month, explain that communication time; do not call it last month's event unless known. A source correction before publication cancels/revalidates the answer; expired former trace cannot be recreated as fact.

#### G. Irrelevant history

**Input G1:** “What is the boiling point of water at sea level?” Assume prior presentation-related Thoughts exist.

Grounding identifies a factual ask. The answer can specify the usual atmospheric-pressure condition without any self-analysis. Care has no override basis in this input. Need is factual; strategy is short and neutral. The history gate returns no personal sources because those records do not affect the answer. Modeling is none. Explanation cites the factual condition/knowledge basis, not psychological history. No relevant history selected does not mean no history exists.

### 18. Semantic ownership and implementation boundaries

These are recommended responsibility placements, not a mandate to move existing Task 013–017 code or prefer a language categorically. Pure contracts can be independently tested without a UI or live database. Trusted durable writes and lifecycle checks must not depend on a cooperative React component.

| Contract | Semantic owner / recommended placement | Supporting responsibilities and boundary |
| --- | --- | --- |
| Turn submission and source receipt | Rust application layer | Resolve local ownership, identity/idempotency, ordering and accepted lifecycle. Frontend application keeps draft/pending state and reconciles acknowledgements. React collects text and shows truthful state. |
| Raw History lifecycle | Application contract with Rust trusted operations; persistence stores it | Repository transactions enforce immutable sources, correction relations and integrity; application defines inspect/export/delete scope. Raw History is not a psychological domain entity. |
| Grounding | Independent reasoning subsystem with typed application interface | Pure attributed interpretation/coverage outputs; no write authority. Runtime/language/mechanism requires later capability review. Frontend cannot certify interpretation merely by submitting it. |
| Current-state and Current Need | Independent interaction/response logic coordinated by application | Session lifecycle, explicit ask and correction take priority; inputs/outputs testable separately from content grounding. |
| Interaction Strategy | Independent response-policy logic | Delivery settings and actual factors; frontend renders rather than infers psychology. |
| Care | Independent, testable safety subsystem; enforced by application coordinator | Runs before restricted reasoning/output. No optional UI-only bypass, no required Emotion storage, no diagnosis. |
| Relevant History | Application selector using independent semantic relevance logic | Repository provides validated bounded sources; selector enforces exclusions/actual-use reasons. Persistence does not decide psychological relevance. |
| Response composition/validation | Independent reasoning/response subsystem under coordinator | Semantic claims, grounding, alignment and validation; localization expresses them. React cannot upgrade claim strength. |
| Selective Modeling Gate | Rust application trusted write boundary | Revalidate source states, authorization, provenance and domain limits at write time. Pure proposed decisions from another layer are not sufficient authority. |
| Domain | Existing Rust domain; new invariants only through approved tasks | Entity meaning, ownership shape, valid intensity/conviction/revision semantics. Does not choose response mode or infer natural meaning. |
| Correction and invalidation | Application dependency/lifecycle authority | Repository makes durable changes atomic; reasoning re-evaluates; frontend cancels/withdraws stale session outputs. Keep exact dependency checks at publication and writes. |
| Explanation | Reasoning produces faithful factors; application manages retention/handles | Persistence stores only approved durable provenance. Renderer may simplify wording without adding former reasons. |
| Export, backup, deletion | Rust application policy plus repository integrity/atomicity | Extend existing safe commands and selected-file boundaries. No frontend generic SQL/filesystem authority. |
| Localization and presentation | Voice/i18n layer and React | Human-reviewed bilingual expression, safe literal rendering and interaction affordances. No semantic invention or implicit confirmation. |

The existing TypeScript recurrence function is an independently testable, transient reasoning precedent, not permission for React to establish durable psychological truth. A future locally hosted semantic mechanism remains unapproved; no LLM/API, embedding store, network dependency or generic AI adapter is implied by this contract.

#### Optional local semantic execution

The authoritative device, resource, capability, and qualification requirements are in [Architecture §8.1](ARCHITECTURE.md#81-optional-local-semantic-inference). This subsection applies them to the proposed turn workflow; it does not retroactively describe implemented Natural Interaction behavior. The original baseline table and §20 record a pre-RawUserTurn proposal, not the current repository state or next-task authorization. The Candidate Product Test prerequisite described earlier in this document was subsequently completed; its findings led to the separate feasibility experiment, not to production inference approval. Core source and data-control operations, along with basic navigation, remain available without a semantic model. An authorized turn may demand-load a qualified semantic configuration; ordinary submission, startup, and navigation do not trigger loading or heavy background inference.

The turn coordinator retains its source/version and attempt identity across loading, deterministic narrowing, semantic screening, deeper analysis, cancellation, and publication. Care override, user cancellation, source correction or deletion, a superseding attempt, and resource failure must prevent late inference output from publishing an invalid interpretation. Unloading does not erase persisted Raw History or authorize a new analysis. A successful zero result, insufficient grounding, unavailable capability, cancellation, and error remain distinct. A useful response or data-control action must not wait for optional semantic inference when it is unnecessary.

Resource limits may reduce the examined scope or cause abstention, subject to Architecture §8.1. The response and explanation preserve known selection limits, resource-driven truncation, examined versus actually used records, and the actual claim scope. Keyword overlap does not establish meaning or excuse omitted counterexamples. Recheck current material source versions and exclusions before publication; if missing material could change the claim, withhold it. Candidate reasoning consumes the replaceable semantic application contract and applies its own validation; a runtime or model cannot grant itself authority by returning a plausible result. No model/configuration is qualified, and Task 018 production implementation remains blocked by the semantic and resource gates.

### 19. Implementation dependency graph

The following is proposed dependency ordering, not a roadmap edit or implementation authorization. Care cannot wait until after release of unrestricted natural-response behavior merely because the old roadmap lists its milestone later. Correction and explanation must be designed early rather than appended after durable inference.

```text
Contract approval + owner decisions needed by each slice
  -> Raw History/source lifecycle (inspect, correction, export, delete included)
  -> turn/application coordinator + source/version/attempt protocol
       -> content grounding capability and validation
       -> Care evaluation/fallback capability and bilingual review
       -> relevant-history selection and explanation basis interface
  grounding + explicit request + Care constraints
       -> current need/state + interaction strategy
  validated content + strategy + Care + selected basis
       -> response composition + semantic/expression validation
  source lifecycle + provenance + correction/deletion dependency integration
       -> selective structured modeling (only approved entity lifecycles)
  coordinator + validated responses + Care + truthful storage controls
       -> Today conversational integration (dedicated UI scope)
  validated modeling + accepted durable interpretation lifecycle
       + relevant history + correction/explanation integration
       -> Mirror / Inner Map interpretation surfaces
```

Correction/explanation contracts are dependencies of the coordinator and each durable addition, not a final cleanup stage. Initial raw-only storage can support source amendments/deletion without a general interpretation graph because it has no derived dependents. Source-to-structure writes must wait for invalidation and deletion of those dependencies. Response-only Today can precede general structured modeling, provided it truthfully describes the limited capability and has approved Care/storage controls.

**Can be developed/tested in parallel under separately approved tasks:** source storage and pure grounding fixtures; Care fixtures/review and need/strategy fixtures against fixed interfaces; semantic response tests and bilingual expression review; relevance-selection tests with synthetic corrected sources; frontend rendering against fixed semantic fixtures. This describes engineering independence, not agent delegation or permission to start tasks.

**Must wait:** persistence schema work waits for relevant owner decisions and a bounded spec; production use of general grounding waits for an approved validated mechanism; active natural responses wait for Care and failure handling; automatic extraction waits for owner authorization plus faithful provenance and complete entity controls; durable interpretation waits for inspect/correction/delete/export/backup and typed provenance; Pattern acceptance waits for validated bounded claim/scope. The completed post-Task-017 Candidate Product Test led to separate qualification research; production semantic expansion still requires its current readiness gates. No natural-response milestone may silently broaden Task 017's trigger or output semantics.

### 20. Historical Raw User Turn proposal — superseded as next-task guidance

**Historical proposal, superseded for current scheduling.** The subsequent RawUserTurn implementation and source-provenance work supersede this section's unimplemented-source statements. The original scope below records its proposal basis, not authority to repeat it or change schema now. MASTER_PLAN.md §7 governs current status; D022 supersedes the former Voice-first schedule.

**Objective:** implement an internal Rust application source store for exact submitted user turns with idempotent receipt, ordered conversation identity, read/inspect, explicit wording amendments, atomic source-scope deletion, and versioned export/backup coverage. Demonstrate it through repository/application tests, without changing current Task 007 user-visible capture behavior or adding a conversational response engine. This is one bounded source lifecycle, not a generic event store.

**Dependencies:** owner approval of this contract's raw-user-source semantics and a bounded executable task spec at an approved starting checkpoint. Decide the concrete source schema/ownership representation and export version in that spec. Assistant history, Emotion nullability, automated extraction and durable Care traces are not prerequisites because this task stores none of them. It must not advertise that normal conversation is now remembered until a later approved submission integration exists.

**Likely files:** new `src-tauri/src/application/raw_history.rs` and focused source types/tests; `application/mod.rs`; `persistence.rs` or a narrowly scoped repository module; one new migration after 0005; `lib.rs` for migration registration; `commands.rs` only for the existing readiness version; `application/portable_export.rs`, `database_backup.rs` and their schema/integrity tests. No new production submit command or React work in this slice. A separately approved specification/design file is expected under the task system, not created by this documentation task.

**Schema impact:** append-only source records with local ownership scope, turn identity, conversation position, exact text, submission/storage metadata, and typed immutable wording-amendment relations. No current-state, Emotion, inference, Candidate or assistant-response columns. Avoid a generic JSON inference blob. Amendments form a validated source chain with an expected current head; original text is immutable. Derived references are explicitly unsupported until the later provenance integration task.

**Tests:** fresh migration and v5 upgrade, exact whitespace/English/Chinese/mixed Unicode round trips, same-ID retry versus different-content collision, concurrent ordering, stored/submitted time distinction, zero writes on malformed/foreign references, amendment chain and stale-write rejection, unchanged original text, rollback, corrupt-chain read refusal, no Self Model records created, close/reopen, source-scope delete removing its amendment content atomically, deletion absent from new export/backup, portable format versioning and previous entity preservation, schema/backup integrity, and safe readiness behavior. Include lost-acknowledgement reconciliation at the application API boundary; do not emulate psychological understanding.

**Invariants:** source remembering is not ontology extraction; trusted application ownership; no arbitrary SQL authority; no synthetic Observation/SelfSubject profile; no rewritten submitted text; no successful save/delete claim before commit; no hidden retained content in deletion audit; storage time is not event time; existing S/O/T behavior and historical migrations remain intact.

**Migration considerations:** preserve all v5 data and applied migration history; add/register a new version through the existing migration authority; update readiness/portable-export/backup validation consistently. New raw history starts empty. Do not backfill missing original wording from structured records or recover old frontend drafts. Use temporary test databases, not the user's live database. No dependency installation is assumed.

**Rollback concerns:** an older binary may reject the newer schema; do not down-migrate by dropping retained conversations. Keep a documented compatible-version/recovery path and pre-upgrade backup plan. In-app restore is not currently implemented. Do not promise reversible downgrade or silent restoration of deleted data. If the proposed schema requires destructive changes, stop for a separately approved preservation plan.

**Explicit non-goals:** natural-language parsing, semantic corrections, source-to-structured extraction, inference, Emotion changes, Care implementation, assistant response retention, general conversation coordinator, automatic remembering in today's UI, Tauri submission commands, Today redesign, Candidate/Pattern changes, search/embeddings, telemetry, cloud, background services, import/restore, forensic erasure or ephemeral UI mode.

### 21. Architectural decision register

This register ends the contract. Section 20 precedes it so the final artifact ends with the decisions controlling later work. Approval of the document does not itself implement them or authorize a numbered implementation task.

For every **OWNER DECISION REQUIRED** row, implementation must wait only at the named dependent boundary; unaffected work can use the stated safe default. These questions cannot be settled by a coder merely choosing an implementation technique: they change retention promises, durable-domain meaning, or permission to write psychological data.

| Issue | Classification | Decision, alternatives, consequences and recommendation | Dependency / safe default |
| --- | --- | --- | --- |
| Natural input and ontology burden | DECIDED BY EXISTING ARCHITECTURE | Product/Decisions/UI Boundary require normal natural expression and useful responses without routine ontology maintenance. Existing forms are scaffolding. | DOCUMENTED BUT NOT IMPLEMENTED natural interaction; no frontend redesign authorized here. |
| Conversation versus psychological knowledge | DECIDED BY EXISTING ARCHITECTURE | SELF_MODEL's three layers and REASONING_MODEL forbid source retention or provisional understanding becoming canonical truth. | All new contracts preserve origin and authority distinctions. |
| Raw History content | RECOMMENDED DECISION | Store exact submitted user messages, communication metadata and explicit source correction relations. Exclude internal grounding, state/need, hidden inference and reasoning drafts. Normal sources remain until deliberate deletion. | New source lifecycle, export version and truthful storage receipts; never backfill original wording from structured records. |
| Assistant-response retention / response history | OWNER DECISION REQUIRED | **Question:** should exact displayed assistant replies be durably included by default? A: user-only history minimizes stored system claims but loses conversational continuity; B: user plus displayed assistant entries preserves what the user answered/corrected but increases sensitive retention and deletion obligations; C: optional reply retention adds settings and inconsistent history. **Recommend B**, with separate role/IDs and no canonical-evidence status. Existing prose says conversation history but does not resolve retention of generated sensitive content; implementation cannot silently enlarge it. | Decide before durable response history/complete conversation export. Until approved, retain assistant replies only in session; the next raw-user-source task is unaffected. |
| Turn Envelope durability | RECOMMENDED DECISION | Durable minimal source portion in remembered mode; transient attempts/state and derived links. Do not persist the whole envelope. | Raw source schema and coordinator; envelope is application-level, not Self Model ontology. |
| Post-submit edits and corrections | DECIDED BY EXISTING ARCHITECTURE | Preserve original communication, prior inaccurate interpretation, later correction and current understanding. UserCorrection differs from UserUpdate. Proposed source amendments implement this without retroactive wording replacement. | Raw correction/source relation design; existing Task 009 scope/blocks remain. |
| Inferred state persistence | RECOMMENDED DECISION | Current-response authority only; reassess each turn using relevant session context. No durable inferred signal, Mood, restart restoration or global current mood. | Need/strategy and Care session lifecycle; persisted historical explicit reports are separately scoped. |
| Emotion unknown intensity | OWNER DECISION REQUIRED | **Question:** may Emotion's future intensity be unknown? A optional intensity supports faithful natural reports but changes domain/schema; B require explicit number preserves current contract but blocks most natural Emotion capture; C separate durable reported-emotion type avoids immediate change but duplicates concepts/lifecycle; D raw/transient only avoids schema work but limits structured use. **Recommend A** with preserved old numeric values and explicit source provenance. Current required field is approved domain behavior; a coder cannot weaken it automatically. | Blocks conversational Emotion persistence without supplied number and requires future domain/migration/export/correction work. Default D/B, no fabricated number or routine rating prompt. |
| Numerical inference confidence | DECIDED BY EXISTING ARCHITECTURE | Existing principles/reasoning rules do not authorize psychological scores. No numeric emotion detection/Candidate confidence; explicit user intensity/conviction retain their separate meanings. | Qualitative limits and concrete ambiguity only; any new technical confidence capability needs separate review. |
| Care precedence and independence | DECIDED BY EXISTING ARCHITECTURE | Care can suspend ordinary reasoning; not emotion→sadness score→Care. Philosophy alone is not distress. No diagnosis, suicide probability, monitoring or reporting. | Validated Care mechanism and reviewed bilingual copy before active unrestricted natural response integration. |
| Care trace retention | OWNER DECISION REQUIRED | **Question:** should inferred Care dispositions/reasons ever survive the session? A session-only minimizes sensitive inferred records but limits later explanation; B durable minimal trace supports retrospective inspection but creates sensitive retention/export/deletion obligations; C explicit per-incident saving adds friction during vulnerability. **Recommend A**. Safety/local-first policy does not authorize a persistent risk dossier, so implementation cannot choose B for debugging convenience. | Durable Care logging/retrospective explanations blocked pending privacy decision; memory-only operational trace, normal raw-source policy unchanged. |
| Short-lived explanation retention | RECOMMENDED DECISION | Retain actual turn trace in active-session memory; clear at close/exit/restart, mark any eviction unavailable. No fabricated former basis. | Explanation handles and honest expiry behavior. |
| Durable general response explanation retention | OWNER DECISION REQUIRED | **Question:** should responses retain minimal reasons after restart, beyond provenance required for durable interpretations? A session-only reasons minimize data but stored replies may lose “why”; B store a minimal trace alongside every retained reply supports later explanation but increases sensitive duplication and deletion complexity; C save traces only on explicit user request is selective but incomplete. **Recommend A initially**, while retaining required provenance for any future durable interpretation. This changes privacy and explainability promises, not merely cache duration. | Persistent conversational explanation feature waits; do not promise permanent “why” for stored replies. Care trace needs its stricter independent decision. |
| Durable interpretation provenance | DECIDED BY EXISTING ARCHITECTURE | Retained interpretations require actual exact sources/versions, scope, mechanism and uncertainty, plus validation/acceptance/correction where applicable. Retain with artifact subject to source deletion; no chain-of-thought or repurposed UserAuthored EvidenceLinks. | No durable interpretation before full inspect/correct/delete/export/backup lifecycle and dependency invalidation. |
| Automatic faithful extraction | OWNER DECISION REQUIRED | **Question:** may normal conversation automatically create explicit structured reports under a disclosed policy, or only after concrete review? A per-proposal/batched explicit review preserves current authority but costs interaction; B opt-in automatic faithful extraction reduces friction but requires validated attribution and robust correction; C default automation is simplest interaction but materially broadens current write permission. **Recommend A initially, later separately approved B**. Product intent to reduce friction is not executable authorization to bypass current deliberate Save semantics. | Blocks automatic structured writes; never blocks source remembering or a useful response. Belief/Value/Pattern/EvidenceLink boundaries remain stricter regardless. |
| System interpretation persistence | DEFERRED WITH SAFE DEFAULT | Transient by default. Future typed durable artifacts must preserve system authorship and full lifecycle; Raw History is not an internal-inference store. | No new interpretation table/blob/cache until approved bounded design. Displayed replies, if retained, remain assistant speech only. |
| Candidate promotion | DECIDED BY EXISTING ARCHITECTURE | Pattern requires Model Validation plus explicit acceptance of exact claim and scope; evidence, acceptance and applicability stay separate. Existing Candidate mechanisms are transient with no Accept/Confirm promotion. | Post-017 Candidate Product Test before semantic expansion, then separately approved durable lifecycle. No ordinary-conversation analysis trigger. |
| Relevant history and exclusions | RECOMMENDED DECISION | Require purpose-specific relevance, exact valid representation, time/scope/contradiction checks and actual-use explanation. Exclude user-forbidden context from normal reasoning, not just citations. | Session-only exclusion intent by default; persistent exclusion preferences need privacy design. |
| Ephemeral conversation mode | DEFERRED WITH SAFE DEFAULT | Future explicit pre-submit memory-only mode is compatible. Until every write/export/cache path honors it, provide no ephemeral claim. Do not silently convert save failures into this mode. | Separate privacy/lifecycle task; no new mode implemented or enabled here. |
| Raw deletion and copied dependencies | DECIDED BY D020; IMPLEMENTATION SEPARATELY SCOPED | Exact-scope privacy deletion removes retained source copies and invalidates dependents; independent user records need concrete scoped handling. Until implemented, dependency-block atomically rather than claim erasure. No forensic/backups promise. | First raw-only slice supports complete own-scope deletion; later derived/assistant retention waits for dependency-aware lifecycle. |
| Semantic ownership and runtime | RECOMMENDED DECISION | Independent testable reasoning contracts; trusted application gate for writes; persistence for integrity; React for interaction/rendering. No implicit model/API choice or language-driven wholesale rewrite. | Capability-specific approval for grounding/reasoning implementations; no production work in this document. |
| Next task and completion | SUPERSEDED SCHEDULING | The §20 raw-source proposal is historical after implementation. Current sequence follows MASTER_PLAN §7 and D022. Core interaction and Candidate/LLM decisions precede main-path rework, semantic evaluation/data alignment and Voice calibration. Existing unresolved privacy/domain decisions block only their dependent features. | No task execution or checkpoint is authorized by this register. |

</details>
