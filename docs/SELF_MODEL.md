# NOUS Self Model

## 1. Purpose

The Self Model is the user's explicit, inspectable, revisable model built from lived experience under [PRODUCT.md §1](PRODUCT.md#1-north-star). It preserves sources, relationships, interpretations, and change over time, with user control over correction, rejection, reshaping, and deletion.

It is not a claim to reproduce consciousness, identity, or a soul.

The model should preserve the difference between:
- raw user input;
- structured observations;
- interpretations;
- longer-term beliefs/values;
- system-derived relationships.

An LLM may propose interpretations or relationships; its weights, chat context, or generated wording are not canonical durable state. Evidence, proposer/source provenance, exact revisions, validation, applicable user acceptance, and successful authorized persistence determine what may be retained. “You fear rejection” remains a proposal, not an automatic identity fact. A user-endorsed interpretation remains distinct from objective fact and remains revisable. This ownership contract adds no schema or automatic write path.

### 1.1 Three-layer memory model

Normal conversations are remembered by default. Repeated “Do you want me to remember this?” prompts would add friction inconsistent with NOUS’s purpose. This does not make every statement a durable claim about the user:

1. **Raw History** preserves what the person actually said and the concrete conversation/history as source material.
2. **Structured Experience** represents lived material as Situation, Observation, Thought, Emotion, Memory, Decision, and Outcome. Memory/Decision/Outcome are implemented through Task 005; automatic conversation capture and Emotion persistence remain separately scoped.
3. **Durable Self Model** holds Beliefs, Values, recurring patterns, and long-term tendencies or interpretations.

**Everything can be remembered. Not everything becomes who you are.** A casual statement must not automatically create a Belief, Value, trait, or long-term pattern.

### 1.2 Epistemic layers

For a reported experience, retain separate fields or provenance for:

- what the user explicitly reported;
- concrete event details available from the user or another source, with provenance preserved;
- the user’s interpretation;
- NOUS’s tentative interpretation.

A statement such as “My teacher is deliberately targeting me” is initially a Thought/interpretation, not an Observation. A system-considered emotion or mechanism remains a tentative system interpretation unless the user reports or confirms it.

When these records become reasoning premises, apply the epistemic distinctions in [REASONING_MODEL.md](REASONING_MODEL.md). Their type, provenance, context, and time constrain conclusions; storage or a confirmed wording does not establish objective truth. Model validation does not authorize automatic persistence or promotion into canonical knowledge.

For the [experience-first loop](PRODUCT.md#23-experience-first-interaction-loop), preserve whether material was volunteered, added after neutral clarification, proposed by the system, accepted/rejected/corrected in response to that proposal, or derived as a summary/model judgment. A user saying “maybe” does not independently prove the system's explanation. Retellings of one experience are not new independent evidence; a system summary never becomes original user testimony through repetition. The user's reported reason remains an attributed account rather than established psychological causation.

Reuse exact sources, representation versions and correction history where available. Current RawUserTurn and manual source-reference mechanisms do not yet encode a complete assistant-proposal/reaction or semantic event lifecycle. Until separately scoped, keep such distinctions in transient interaction context; do not disguise system suggestions as user-authored Thoughts or invent a new durable entity to fill the gap. Confirming meaning, accepting a bounded interpretation and authorizing a write are separate; silence authorizes neither interpretation acceptance nor additional data operations.

## 2. Modeling subject and third-party boundary

### 2.1 SelfSubject

In v0.1 there is exactly one deep modeling subject:

- the current NOUS user.

Beliefs, Values, Thoughts, Emotions, Memories, Decisions, derived patterns, and predictions belong to this SelfSubject.

NOUS must not create a second full SelfSubject for an unconsenting real person.

### 2.2 PersonReference

Other people may appear in the user's records as lightweight contextual references.

Examples:
- partner;
- parent;
- friend;
- professor;
- coworker.

A `PersonReference` may contain only what is necessary to connect the user's own situations and memories, such as:
- id
- user-chosen display name or nickname
- relationship label
- optional notes explicitly entered by the user

A PersonReference must not own a psychological profile.

Do not attach durable inferred:
- Beliefs
- Values
- Emotions
- personality traits
- diagnoses
- behavioral predictions

to a third-party PersonReference.

### 2.3 Perspective rule

When the user says:

> "Alex does not care about me."

NOUS should represent the user's perspective, for example:

- Situation/Observation: Alex has not replied for three days.
- Thought: "Alex does not care about me."
- Emotion: sadness/anxiety.

It must not silently store:

- `Alex.belief = does_not_care_about_user`
- `Alex.emotion = indifference`
- `Alex.prediction = likely_to_leave`

The system models what the event means **to the user**.


## 3. Core entities

### 2.1 Observation

An `Observation` is a record of something the user reports noticing or providing.

Examples:
- "My friend did not reply for five hours."
- "I have an offer to study abroad."
- "I noticed I felt calmer after making the decision."

An Observation is not itself an `EvidenceLink`. It may be an eligible source under Task 006's approved matrix, but it does not automatically update a Belief or Value.

Suggested conceptual fields:
- id
- source
- content
- timestamp
- language
- userConfirmed
- createdAt

### 2.2 Situation

A `Situation` describes the context in which thoughts, emotions, and decisions occur.

Examples:
- receiving an offer;
- conflict with a friend;
- an upcoming exam;
- being alone late at night thinking about meaning.

Suggested fields:
- id
- description
- startTime / timestamp
- relatedObservations
- tags

### 2.3 Thought

A `Thought` is a relatively immediate interpretation, appraisal, prediction, or internal statement.

Examples:
- "If I leave, I may hurt people I love."
- "This might be my only opportunity."
- "Maybe this person does not care about me."

A Thought is not automatically an objective fact and is not necessarily a stable Belief.

Under the approved owner-review decisions, later information may undermine a Thought's interpretation without erasing the fact that it occurred. “I thought X, then learned more” differs from “I never thought X; the record was wrong.” A factual report or physical result must not silently become a Thought. Concrete Thought recurrence, shared reasoning structure, and higher-level Pattern abstraction are distinct; Task 018 covers only concrete recurrence. This semantic requirement adds no Thought-to-Outcome relationship or persistence model; see the source-path audit.

`ThoughtConfidence` is optional and means **the user's subjective conviction in that Thought at that time**. For example, a value of `80` for “He is intentionally ignoring me” means the user reported roughly 80/100 conviction then. It is not NOUS's confidence in interpreting the user, an objective probability that the thought is true, a calculated psychological score, or a probability of another person's motive.

A numeric value may be used only when the user explicitly provides or selects that degree of conviction. NOUS must not automatically invent or calculate it from ordinary language, including qualitative expressions of certainty. Normal conversation must not repeatedly ask for 0–100 ratings; a limited, skippable calibration question may ask about subjective conviction when genuinely useful. Thoughts do not require this field.

This owner-approved Round 2 clarification defines the field's meaning for future capture work; it does not authorize reinterpretation of existing stored values, changes to the scale or persistence, or a scoring/system-confidence mechanism.

Suggested fields:
- id
- content
- timestamp
- confidence (optional user-reported subjective conviction)
- relatedSituation
- relatedEmotions
- relatedBeliefs
- relatedMemories

### 2.4 Emotion

An `Emotion` represents a named felt state at a time or within a situation.

Examples:
- sadness;
- anxiety;
- guilt;
- anger;
- hope;
- excitement.

Suggested fields:
- id
- label
- intensity
- timestamp
- relatedSituation
- relatedThoughts

A single situation may contain multiple emotions.

### 2.5 Belief

A `Belief` is a relatively persistent proposition the current user endorses or has historically endorsed to some degree. It is not an objective fact or a system conclusion.

Examples:
- "A meaningful life is constructed through choices."
- "Important opportunities may not come again."
- "People are morally responsible for their actions."

A Belief is an identity and ownership anchor (`id`, `selfSubjectId`). Its changing content belongs in `BeliefRevision` records. BeliefRevision inherits ownership through its parent `beliefId` and does not duplicate `selfSubjectId` unless a future design demonstrates a need. A current-state projection may select the latest revision later; the domain history must never overwrite an earlier revision.

An optional user-entered `endorsement` may use a `0..=100` range. It means how strongly the user says they hold the proposition at that revision. It does not represent truth, evidence strength, prediction confidence, or system certainty. A user may leave it unquantified.

### 2.6 BeliefRevision

Represents a complete, append-only Belief state at one revision number.

Suggested fields:
- id
- beliefId
- positive revisionNumber
- proposition
- optional user-entered endorsement
- optional user-entered change note
- `RevisionOrigin`: `InitialUserEntry`, `UserUpdate`, or `UserCorrection`

`InitialUserEntry` is the first user-authored canonical state. `UserUpdate` records that the user's actual Belief changed over time. `UserCorrection` records that the previous representation was inaccurate, mistyped, or otherwise incorrectly recorded; it is not psychological change.

Task 003 validates positive `revisionNumber`; completed Task 004 provides cross-history uniqueness and sequencing at the persistence/application boundary. See current history in MASTER_PLAN.md, rather than treating old design future tense as current status.

Initial creation is a revision. A correction creates another user-authored revision rather than editing old history. System inference is not a `RevisionOrigin` variant: it must remain a separate future proposal/result with traceable sources, rule version, and uncertainty. It must not overwrite a user revision; only user confirmation may create a canonical revision.

A revision may reword, refine, correct, change endorsement, or record evolution of the same underlying commitment. If the core semantic commitment has materially changed into a different proposition, create a new Belief rather than forcing it into the old revision history. NOUS must not infer continuity automatically; when it is ambiguous, the user determines it.

### 2.7 Value

A `Value` is an enduring orientation or priority that matters to the current user, not a proposition that is true or false.

Examples:
- autonomy;
- family;
- stability;
- knowledge;
- authenticity;
- achievement;
- compassion.

Do not use truth-confidence as the primary meaning of a Value.

A Value is an identity and ownership anchor (`id`, `selfSubjectId`). Its label and priority state belong in `ValueRevision` records. ValueRevision inherits ownership through its parent `valueId` and does not duplicate `selfSubjectId` unless a future design demonstrates a need.

An optional user-entered `importance` may use a `0..=100` range to express relative salience at a revision. It is not moral ranking, truth-confidence, or an automatic system score. A user may name a Value without quantifying it.

### 2.8 ValueRevision

Suggested fields:
- id
- valueId
- positive revisionNumber
- user-facing label
- optional user-entered importance
- optional user-entered change note
- `RevisionOrigin`: `InitialUserEntry`, `UserUpdate`, or `UserCorrection`

The RevisionOrigin meanings and positive-only `revisionNumber` invariant are the same as for BeliefRevision; completed Task 004 enforces cross-revision uniqueness and strict sequencing at the persistence/application boundary. Value revisions preserve historical wording and priority rather than updating an old state in place. A revision may reword, refine, correct, change importance, or record evolution of the same underlying Value. If the core value has materially changed, create a new Value; user confirmation determines continuity when ambiguous.

### 2.9 Memory

A `Memory` is a user-described past experience that the user considers relevant to their current self.

NOUS does not assume autobiographical memory is a perfectly objective record.

A Memory is not merely a duplicate Situation: a Situation is context for a current thought, emotion, or decision, while a Memory is retrospectively meaningful and may be recorded long after the event. Completed Task 005 allows an optional real Situation reference; no synthetic link is required. Its approved fields, not the conceptual possibilities below, define the implemented type.

Suggested fields:
- id
- description
- eventTime / approximateTime
- recordedAt
- emotionalWeight
- relatedBeliefs
- relatedValues
- userMeaning

### 2.10 Decision

A `Decision` is a choice made by the user in a defined context.

A Decision may have no Outcome yet. It should not require a synthetic Situation, Memory, or Evidence record.

Suggested fields:
- id
- situationId
- description
- options
- chosenOption
- timestamp
- relatedValues
- relatedBeliefs
- anticipatedOutcome

### 2.11 Outcome

Represents what the user later reports happened after a Decision.

An Outcome must reference the Decision it follows. Decision and Outcome were implemented together in Task 005. The approved task/domain fields govern the implemented records; conceptual fields below do not authorize an extension.

Suggested fields:
- id
- decisionId
- description
- timestamp
- laterEvaluation
- relatedObservations

### 2.12 Evidence

Completed Task 006 implements `EvidenceLink`: a user-authored assertion that one exact approved source supports, contradicts, complicates, or contextualizes one exact BeliefRevision or ValueRevision. The source carries the content; the link preserves its author, relationship kind, and revision target. It is not an Observation itself, independent proof, a system inference, a hidden score, or permission to mutate a commitment.

The bounded legal matrix and actual fields are in the historical Task 006 design. General multi-source evidence and derived interpretation provenance remain separately scoped. A revision note is not Evidence, and a link never silently transfers to a later commitment revision.

## 4. Relationships

The implemented Evidence relationship kinds are `Supports`, `Contradicts`, `Complicates`, and `Contextualizes`, under Task 006's source/kind/target matrix. Direct domain references, such as Outcome → Decision, are not automatically evidential. Generic dependency, implication, association, causal influence, graph traversal, and derived Pattern provenance are not authorized by naming them here.

Commitment ownership remains:

```text
Belief         -> current SelfSubject
Value          -> current SelfSubject
BeliefRevision -> Belief (inherits ownership)
ValueRevision  -> Value (inherits ownership)
```

Approved typed sources may link only to exact commitment revisions through EvidenceLink; PersonReference is not a psychological evidence subject. Do not manufacture placeholder links or infer continuity or authority from a stored edge.

## 5. Important distinctions

### Thought vs Belief

Thought:
> "Maybe this person does not care about me."

Belief:
> "Close relationships are inherently unstable."

A recurring Thought may contribute evidence toward a Belief, but repeated occurrence alone must not automatically prove that Belief is true.

### Value vs Belief

Value:
> "Autonomy is important to me."

Belief:
> "People live better lives when they have autonomy."

These are related but not interchangeable.

### Observation vs Interpretation

Observation:
> "The message has not received a reply for five hours."

Interpretation:
> "They are ignoring me."

NOUS should preserve this distinction.

## 6. Conceptual processing loop

The actual user interaction is [PRODUCT.md §2.3](PRODUCT.md#23-experience-first-interaction-loop). The following is only a map of possible domain relationships; it is not an input form or required route from every record to a Self Model revision:

```text
Observation / Situation
        ↓
      Thought
        ↕
      Emotion
        ↓
     Decision
        ↓
      Outcome
        ↓
   New Observation
        ↓
      Evidence
        ↓
Self Model Revision
```

Additional influences include:

```text
Memory ───────→ Thought
Belief ───────→ Thought
Value ────────→ Decision
Emotion ──────→ Thought / Decision
Outcome ──────→ Memory / Evidence
```

This is not claimed to be a complete psychological theory. It is a practical computational model.

The arrows describe possible conceptual relationships, not proven causal steps, automatic promotions, or permission to persist. Their use in an actual conclusion must satisfy [REASONING_MODEL.md](REASONING_MODEL.md).

## 7. Temporal model

A person's current state must not erase their past state.

Example:

```text
Belief: "People have free will."

2026-09   user-entered endorsement 82
2027-02   user-entered endorsement 61
2027-10   user-entered endorsement 34
```

The current view can use the latest revision while Mirror can reconstruct earlier states.

## 8. Derived patterns

NOUS may derive patterns such as:
- recurring Thought patterns;
- repeated value trade-offs;
- contradictions/tensions;
- differences between stated Values and past Decisions;
- changing interpretations across similar Situations.

When a derived Pattern is durably stored under a separately approved future design, its inspectable provenance must preserve evidence references, the actual calculation/rule version where applicable, recording time as storage metadata, and uncertainty. This durability requirement does not authorize storing the transient Task 013 Candidate. A stored timestamp does not establish when the represented experience occurred.

Derived patterns must remain provisional and must not turn weak or isolated material into deterministic labels. A strong, relevant pattern may inform a light reminder or hypothesis, but it never overrides the user's correction or agency.

Future Pattern/Candidate/Hypothesis interpretations must satisfy the Model Validation, counterevidence, context scope, temporal validity, and conclusion-strength requirements in [REASONING_MODEL.md](REASONING_MODEL.md). Provisional means revisable; it does not require permanent tentative wording when evidence supports a clear conclusion. These conceptual validation dimensions define no new entity, table, or numeric confidence scale.

Under the approved Task 012 architecture, a Candidate is a reviewable possible recurring structure that may be proposed by the user or NOUS; the Task 013 first slice is user-initiated and transient. Hypothesis is a reasoning role, not a separate durable entity. A durable Pattern requires Model Validation and explicit user acceptance of both its claim and its bounded scope. Evidence assessment, user acceptance, and current applicability remain separate. Task 006 user-authored EvidenceLinks do not become derived Pattern provenance. Correction or deletion of an underlying source requires revalidation before an affected interpretation can be used again. Any future durable derived model must carry its own inspect, correction, change, delete, export, backup, and provenance obligations.

The approved Task 014 architecture withholds autonomous psychological-semantic Candidate generation without semantic grounding. Structural links and record counts cannot supply that meaning. A transient system proposal must identify its proposer, actual mechanism, examined representations, limits, and unknowns. Unlike Task 013 user-authored draft wording, its generated claim, scope, explanation, and grounding may themselves become invalid when a relied-upon source or context changes or is deleted. This creates no persistent Candidate, Pattern, dismissal, or semantic label.

The completed Task 016 architecture found that Task 015 comparisons support faithful summaries but do not by themselves identify a shared semantic aspect or validate a particular Candidate. Task 017 now implements one transient, deterministic user-grounded **Thought recurrence** Candidate mechanism: the user supplies the exact content X and claim-specific markings for every selected Thought; NOUS validates current sources, checks the Anchor-relative different-experience proof, and returns zero or one bounded system proposal with provenance and limitations. This does not introduce a durable Self Model entity, persistent label, accepted knowledge, or Pattern. User grounding is neither independent evidence nor user confirmation. Task 017 is COMPLETE at `861ba31`, merged at `b91eaca`; its later Product Test led to qualification research, not durable Pattern or production inference approval. A qualified local semantic mechanism remains separately scoped.

## 9. User correction

A user can reject or revise system interpretation. Task 013's first Candidate review retains this interaction only transiently; any future durable record of an interpretation or the user's response needs its own approved lifecycle.

When an interpretation is durably retained under a separately approved workflow, its provenance should preserve:
- what NOUS inferred;
- whether the user accepted/rejected it;
- the corrected interpretation, if provided.

User correction is valuable evidence and should not be treated as an error condition.

### 9.1 Correction without erasure

Users correct NOUS naturally: “That’s not right,” “You misunderstood me,” or “I cared about fairness, not what they thought of me.” A correction should adjust the current conversation and trigger reconsideration or downgrading of affected assumptions.

Preserve the original history, the prior interpretation, the later correction, and the current canonical understanding while those contents remain authorized to be retained. Do not rewrite history as if an earlier representation never existed. A correction must stop the known error from supporting prior conclusions. If the user separately authorizes deletion of content, a content-free revision relationship may remain only if it does not reconstruct or reveal the deleted material; the correction trail must not retain that original wording, a reconstructable summary, or a content-bearing link to it.

After deletion of a source, remove or invalidate references and summaries that reproduce the deleted content or depend solely on that source, and reassess affected derived interpretations. A conclusion that loses its only support cannot remain presented as supported fact; a conclusion with other independent support must be reassessed on that actual support. Deletion of one source does not by itself erase the entire Self Model. Retention of any content-free deletion operation metadata follows [PRINCIPLES.md §18](PRINCIPLES.md#18-your-self-belongs-to-you).

### 9.2 Correction versus change

`UserCorrection` means the recorded representation was inaccurate; it is not psychological change. `UserUpdate` records genuine temporal change. For example, anxiety before an exam followed by preparation and reduced anxiety is an initial state, action, later state, and outcome—not a correction. Historical emotions and psychological states remain valid historical records after a person changes.

## 10. v0.1 boundary

v0.1 models and stores the entities above, but does not need:
- advanced probabilistic prediction;
- automatic NLP extraction from unrestricted text;
- clinical inference;
- a complete psychological theory;
- autonomous philosophy reasoning.

Manual or semi-structured user entry is acceptable in the first prototype.
