# NOUS Initial Design Decisions

This file records decisions already made so that later agents do not repeatedly reopen them without a concrete reason.

## D001 — North Star

NOUS helps a person gain a second perspective on themselves.

The product should make the user's own patterns more visible rather than define the user's identity for them.

Status: **Accepted**

## D002 — Product loop

Core loop:

**Remember → Connect → Reflect → Self-awareness**

Prediction is secondary.

Status: **Accepted**

## D003 — Modeling subject

The only deep modeling subject in v0.1 is the current user.

Other people are `PersonReference` context only unless a future, separately designed consensual multi-user feature is approved.

Status: **Accepted**

## D004 — Local-first

Core functionality and user data are local by default and do not require an external LLM/API.

Status: **Accepted**

## D005 — First desktop direction

Initial technical direction:

- Tauri 2
- React + TypeScript
- Rust/Tauri native layer
- SQLite
- Windows-first development
- macOS/Linux later

The exact TypeScript/Rust domain boundary remains revisable after the scaffold is inspected.

Status: **Accepted with boundary still open**

## D006 — Response routing

NOUS chooses among relief, practical help, reflection, decision support, philosophy, and care rather than deeply analyzing every message.

Status: **Accepted**

## D007 — Care over analysis

In significant distress, care takes priority over philosophical analysis, simulation, and prediction.

Status: **Accepted**

## D008 — Bilingual UI

User-facing UI supports English and Simplified Chinese.

Internal code/schema identifiers use English.

Status: **Accepted**

## D009 — Useful before insightful

Immediate usefulness takes priority over depth. `Action -> Explanation -> Reflection` is one available strategy where appropriate, not a universal template or required response format. Presence, philosophy, or care may require a different structure.

Status: **Accepted**

## D010 — Separate content understanding and interaction strategy

NOUS separates what the user's material may mean from how it should respond now. Interaction strategy adapts verbosity, question frequency, warmth, directness, initiative, solution priority, and reflection depth using non-clinical conversational-state signals.

Status: **Accepted**

## D011 — Temporary UI boundary

The current interface is functional scaffolding. A dedicated Product Experience / UI-UX milestone must occur before Private Beta and cover final visual identity, interaction flows, information hierarchy, bilingual typography, and replacement of temporary surfaces. Domain logic must remain independent of the scaffold.

Status: **Accepted**

## D012 — Governed task hierarchy

Development follows:

```text
Vision -> Architecture -> Epics -> Phases/Milestones -> Tasks -> Git checkpoints
```

Completed work remains historical. Changes require new explicit tasks. A task is complete only after implementation, passing checks, architectural review, user review, and an approved Git checkpoint.

Status: **Accepted**

## D013 — Private Beta before public release

NOUS will be evaluated with a small informed Private Beta before any public/open-source release. The Product Experience / UI-UX and Care / Safety implementation milestones are pre-beta gates. Beta feedback and safety/privacy review precede public release planning.

Status: **Accepted**

## D014 — Future features remain outside the active path

Relationship Lens is perspective expansion, not third-party mind-reading. Expression Lab is a post-beta feature that helps users express feelings they already have rather than fabricate them. Digital Self remains future experimental work. These remain deferred unless explicitly promoted and assigned approved tasks.

Life Paths is deferred from the first Private Beta as a scope reduction, not removed from the long-term NOUS product vision.

Status: **Accepted**

## D015 — Self Model expansion is staged by domain boundary

Task 003 is limited to user-owned Beliefs, Values, and their append-only revision records. Belief and Value carry `SelfSubject` ownership; their revisions inherit it through the parent ID rather than duplicating a subject field. Belief endorsement is a user-entered degree of endorsement, not truth, evidence strength, prediction confidence, or system certainty. Value importance is user-entered relative salience, not truth-confidence or moral ranking.

Revision origins are limited to `InitialUserEntry`, `UserUpdate`, and `UserCorrection`. A correction is not psychological change. Future system proposals are separate traceable artifacts, not revision origins, and require user confirmation before they become canonical. Task 003 validates positive revision numbers only; Task 004 enforces cross-history uniqueness and strict sequencing unless a separately approved aggregate is introduced. A materially new commitment creates a new Belief or Value; when continuity is ambiguous, the user decides. An Observation is not Evidence, though it may later be referenced as an Evidence source and never automatically updates a commitment.

Evidence, Memory, Decision, and Outcome are deferred: Task 004 remains the persistence foundation; Task 005 groups Memory with Decision/Outcome as lived-experience records; Task 006 may introduce generic Evidence and explicit relationships after its source model is broad enough. A Thought never automatically becomes a Belief.

Status: **Accepted**

## D016 — Conversational product model and memory layers

The normal experience is a minimal conversational surface, not a manual psychological database. Raw History is remembered by default; relevant material may be represented as Structured Experience; only sufficiently supported material may enter the Durable Self Model. Everything can be remembered; not everything becomes who the person is. Bootstrap onboarding is short, conversational, and provisional; it does not produce a first-run personality report or early Self Model dashboard.

Status: **Accepted**

## D017 — Epistemic humility, correction, and directional help

**Owner-approved Round 2 amendment (F01):** The original advice clause below is superseded. When the user asks for advice or decision support and relevant evidence/context exists, NOUS may provide clear, useful, grounded directional recommendations under `PRINCIPLES.md` §13.1, without a permanent slight-leaning limit. Advice strength reflects stakes, reversibility, and evidence; final authority remains with the user. Commands, an imposed worldview, and primary UI scoring/ranking/winner mechanics are not authorized.

**Original decision, preserved for history:**

NOUS distinguishes user report, concrete event details available from the user or another source with provenance preserved, user interpretation, and tentative system interpretation. It clarifies before inferring with the minimum necessary clarification. Natural-language correction preserves history while revising the current canonical understanding; `UserCorrection` remains distinct from `UserUpdate`. NOUS may be directional but not directive: a slight, reasoned leaning is allowed, while commands and winner-ranking are not. It may surface relevant patterns and self-concept discrepancies lightly and gently.

Status: **Accepted, with the advice clause superseded by the owner-approved Round 2 amendment above.**

## D018 — Academic Foundation and experimental expression remain future work

Personal pattern comes before theory. Frameworks are lenses, not verdicts, and their evidence categories and provenance remain distinct. A future Academic Foundation is not an implementation authorization. Expression Lab remains post-beta/future and uses verified scientific principles, constrained composition, diversity tracking, and a scientific-integrity gate; its default style is restrained romanticism. Direct Self Model inspection and ambient expression are experimental future-facing surfaces.

Status: **Accepted**

## D019 — Owner-reviewed natural Thought recurrence boundaries

**Status: Accepted architecture and scope boundaries; Task 018 implementation is not authorized.**

Owner decisions P1–P6 separate Candidate validity from presentation; require
eligible grounded Thought and materially relevant contrary/later context; preserve
historical Thought occurrence separately from truth; limit recurrence to concrete
Thought meaning; and separate Semantic Understanding, Interaction Strategy and
Response Quality evaluation. Understanding should increase discretion, not
interruption. Completed owner answers remain evidence without silent relabeling.

The first Task 018 slice is user-requested and session-only, with at most one useful
non-leading clarification and a minimal reflection. General strategy, unsolicited
presentation, automatic advice, Pattern/trait inference, automatic capture,
Emotion transitions and generalized temporal persistence remain outside its scope.
The source audit requires a reviewed bounded later-context application contract;
no relationship is established merely by shared Situation, time, wording or source
IDs. No new domain schema is approved.

Durable invariants live in [Architecture §3.2](ARCHITECTURE.md#32-owner-approved-recurrence-and-presentation-boundaries)
and turn behavior in [Natural Interaction Contract §4.1](NATURAL_INTERACTION_CONTRACT.md#41-approved-boundary-for-requested-thought-recurrence).
The findings record preserves owner
observations separately from these decisions. TASK_018_DESIGN.md
is proposed for final owner review; its readiness gates still block production coding.

## D020 — Owner Seeds bounded Foundation response and data-control boundaries

**Owner decision (2026-09-29): Accepted product behavior requirements; implementation remains separately scoped.** The original proposal is discussion history. Only the following three boundaries, as confirmed by the Owner, are adopted; other proposal suggestions and unresolved questions are not approved by association.

1. NOUS may directly provide general knowledge, factual organization, and ordinary grounded advice within its capability and evidence. High-risk individualized judgments about treatment, legal rights, major financial exposure, or bodily safety that depend on unverified professional conditions require specific unknowns, capability limits, and qualified verification. Professional terminology alone is not a refusal trigger. NOUS neither claims professional authority nor guarantees outcomes or acts, signs, decides, or assumes obligations for the user. The user's final authority is not a waiver of responsibility for unsupported system claims. First-use capability information is brief and accurate; later reminders address only limitations material to the current answer. D017's permission for clear grounded directional advice remains unchanged.
2. “No advice,” “no analysis,” and an explicit “do not reply” have distinct meanings. The last may yield genuine `NO_RESPONSE`, scoped to the message or until the user clearly invites a response; it is not an acknowledgment sentence or a permanent lock on later requests. Only clear, ongoing or imminent serious bodily danger may permit minimum directly relevant safety guidance over a no-reply request. Emotion, profanity, metaphor, or discussion of death alone is insufficient. `NO_RESPONSE` does not authorize additional psychological retention or a durable Self Model update.
3. A turn-specific restriction on using history is not deletion. Correction updates current understanding and invalidates reliance on the known error; persistent correction or deletion may be claimed complete only after the authorized operation succeeds. A deletion question is not itself authorization. Authorized deletion of content takes precedence over retaining that content in correction history: any operation record is limited to content-free time, category, success/failure status, and a necessary non-defeating operation identifier. Dependent references and conclusions must be reassessed; independently supported material is not automatically erased. Explain actual backup/cache reach and unavailable or failed operations without claiming complete deletion prematurely. This is a narrow exception to D016's default Raw History retention and D017's correction-history preservation, not a rewrite of those decisions.

No response routing, safety detection, persistence correction, deletion workflow, migration, or training-data approval is implemented by this decision. The Owner Seed responses and historical review records retain their prior status.

## D021 — User-shaped Self Model and engineering realignment

**Owner decision (2026-09-29): Accepted direction and bounded engineering correction.** Governing documentation, active status, product benchmark design, and export-state protections are authorized; no production feature, model run, training, migration or Git checkpoint is authorized.

1. [PRODUCT.md §1](PRODUCT.md#1-north-star) is the canonical definition: NOUS helps the user build and continually revise an inspectable, correctable, user-owned Self Model from lived experience. Remember → Connect → Reflect → Self-awareness operates through that model. LLM output proposes understanding, interpretations, evidence connections, summaries, patterns, recommendations and language; it is not canonical durable truth. Local storage is persistence. Approved evidence, provenance, revisions, correction, user acceptance/control and persistence rules govern durable state. D017/D020 remain unchanged.
2. MASTER_PLAN.md records approved implementation history, including completed Tasks 004–006 and 007–017. Historical task specifications and experiments remain unchanged. The next engineering task is the NOUS Voice Skill/spec; it is not implemented here and cannot override factual reasoning, evidence or safety.
3. measurement-v22 retains runtime/infrastructure semantics and all historical evidence. The old Task 018 structured suite remains lower-level reasoning/grounding/application-contract research; it is not the complete NOUS suitability test. The new behavioral benchmark specification separates runtime, semantic Self Model behavior, application grounding, interaction, and Voice results. Its current status is designed, not final frozen reference material or a qualification result. Observed cases are development/regression evidence; new held-out families/answers remain NOT YET AUTHORED.
4. Bulk training export is paused until document coherence, new specification freeze, the NOUS Voice Skill/spec, and realigned response-target review. Existing exact semantic correctness, Owner approval, validation, training authorization and held-out custody/family gates remain necessary. Existing proposals carry a current **LEGACY / NEEDS_REALIGNMENT** non-exportable overlay; receipts, approvals, Owner originals and Candidate grades are preserved, not silently rejected. The shared export pause enforces this state. It is not a new approval hierarchy or permission to train.

This replaces stale active product/status/qualification descriptions only. D015's staged task scope, D019/P1–P6's bounded Task 018 production scope, and frozen old protocol grading remain historical or applicable within their actual scope; none is retroactively rewritten. Completion of these working-tree changes still requires Owner result review and a separately authorized checkpoint under the existing task system.

## D022 — Experience-first entry and core interaction clarification

**Owner instruction (2026-10-03): Accepted product direction and bounded documentation/design-assessment scope.** This records the explicit current instruction, not approval of the assessment's technical recommendations. D017/D020 and D021's product, data-control and historical-evidence boundaries remain effective. D021's “Voice next” scheduling is superseded; its original wording above is preserved.

[PRODUCT.md §1](PRODUCT.md#1-north-star) remains the single product definition; [§2.3](PRODUCT.md#23-experience-first-interaction-loop) defines its concrete use. The entry invites lived experience, including past events, fragments, choices, feelings and corrections. Optional neutral clarification must resolve material ambiguity without inserting system assumptions. Unknown, refusal, stop, no candidate, no durable update and policy-permitted silence are valid. User endorsement of a system suggestion is distinct from independently supplied evidence and from persistence authorization.

The Owner authorizes necessary entry/use documentation synchronization, Candidate/LLM responsibility assessment, historical task/legacy/evaluation review and a dependency-ordered rework plan. The consolidated assessment reuses existing audits and findings. Candidate lifecycle/structure changes, local semantic route B and future implementation slices are **PROPOSED** pending Owner decision; no production code, database, effective evaluator, frozen package, historical grade, model run, training or Git write is authorized here.

The sequence is core interaction → Candidate/LLM responsibilities → actual main-path historical rework → semantic evaluation/data alignment → Voice specification and Owner calibration → separately authorized local validation → model comparison and training decisions. Existing Voice drafts are evidence to reuse, not approval or a reason to skip upstream work. Only actual blockers of the chosen slice must be resolved before validation resumes; completing every future feature is not required.

**Current bounded follow-up:** the Owner explicitly authorizes [Core Natural Interaction Contract v1](NATURAL_INTERACTION_CONTRACT.md), necessary summary/reference synchronization and six deterministic design fixtures. The contract delivery is **REVIEW**, not an approved production implementation or checkpoint. Its input/action and Candidate state semantics do not adopt route B, mandate an LLM, select a model or finalize a new persistent Candidate lifecycle. Those technical choices remain **PROPOSED / pending Owner approval**. This clarifies the follow-up scope; D017/D020/D021 and the original assessment remain unchanged.

## D023 — Protected experimental current-turn provider integration

**Owner instruction (2026-10-04):** close final sanity Owner review and, if no repeated systemic blocker is established, integrate the Limited Semantic Provider into Task020 without requesting approval again. Final7T/1F has a localized unknown-binding error retained as a known limitation; no new8/8 qualification rule. This authorizes Task023 and its bounded integration, not Candidate/Connect/Reasoning/Voice, training, Beta release or a Git checkpoint.

Raw experience is saved first and independently. Optional session-enabled local inference returns only an unconfirmed source-linked proposal. Deterministic wire/action validation and the existing Task020 guard retain interaction authority. Failure/cancellation means no question and no derived write, with the saved source intact. Experienced state and explicit emotion may coexist with events; raw words remain available. Private provenance stays in current-entry memory, without automatic upload or training collection.

Development v2 PASS and first untouched LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED remain historical facts. Experimental integration is not formal qualification or psychological reliability. Retain small regressions and use attributable real feedback instead of indefinitely expanding synthetic benchmarks. Real experiences require explicit authorization/redaction before research use. Current policy remains DO NOT TRAIN. Next recommendation is Candidate / Connect / Reasoning architecture only.
