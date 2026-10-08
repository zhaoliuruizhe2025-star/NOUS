# NOUS Technical Architecture

## Task034 device readiness and first portrait (Owner-authorized correction)

`model_profile` persists only runtime path, GGUF path, CUDA backend, context4096 and the automatic switch. Asset identity is hash-pinned; discovery examines only the two previously verified repository-relative files. There is no GPU brand check, download, CPU fallback or global configuration change. A fresh native Preview may read the shared device profile, but its writes and experiences remain isolated. `CognitiveLoop` queues current-source extraction after background readiness; raw saving remains independent. Only unsubmitted, legally waiting work resumes automatically, and user stop/record-only limits win. Current-source extraction is projected into a readable, inspectable initial portrait using existing source storage, without a new durable psychological model. The owned child stops on disable and application exit. The original milestones below remain historical descriptions.

The production runtime uses `runtime_system.txt` to state the same finite extraction boundaries without duplicating the full generation schema in the prompt. Schema constraints still travel through `response_format`, and the deterministic adapter still validates exact sources, attribution and action legality. A trusted `NO_MORE_QUESTIONS` removes the CLARIFY branch before generation. Exact input-token counting reserves 32 tokens of headroom and 512–1536 output tokens inside context4096; oversized inputs and incomplete output fail closed without truncating or losing the saved source. Historical frozen prompts/results are preserved and are not re-qualified by these engineering checks.

Generation additionally constrains support IDs to the current source and excerpts to mechanical verbatim sentence spans, adjacent spans or the intact answer; this does not create semantic facts. Missing dispatch evidence after interruption requires explicit retry rather than assuming no generation was submitted. Actual native evidence and limitations are in the Task034 Owner corrections report.

## 1. Architectural goals

NOUS should be:
- local-first;
- offline-capable;
- inspectable;
- cross-platform;
- privacy-preserving;
- testable;
- modular enough to evolve from a structured reflection tool into a reasoning/simulation system.

The product authority is [PRODUCT.md §1](PRODUCT.md#1-north-star): a user-owned, inspectable, revisable Self Model. LLMs are replaceable tools for understanding, reasoning proposals, evidence connections, summaries, recommendations, and expression; SQLite is persistence. Neither component alone defines NOUS. A generated interpretation is not canonical durable state. Approved evidence/provenance, validation, exact revisions, user control/acceptance where required, and successful authorized persistence govern that transition; see [SELF_MODEL.md](SELF_MODEL.md).

## 2. Initial stack

Task029 adds app-scoped optional orchestration across the existing 019–028 chain,
not a new cognitive layer. Additive schema11 owns CAS job recovery and local
quality feedback. Raw save remains independent; interrupted work is safely
abandoned for explicit retry using the original receipt. Real durable Candidate
publication and separate Task026 authorization remain necessary. Closed native
correction/relation denial and selected-history feedback reuse existing dependency
and comparison boundaries. Source-scoped deletion purges diagnostic copies;
explicit full/minimized exports warn before sharing. No telemetry, training,
additional model or expanded provider duties. See Loop
and Beta feedback. Prior handoffs remain below.

Task028 adds HC-v1 source comparison and proposition-bound assessment to the actual
indexed intake, before existing Task024 Evidence/Reasoning. Exact current-source
conditions and target define a bounded proposition; similarity/rank do not determine
support. Source fit, opposite same-object choices, context differences, unknowns and
episode lineages remain inspectable. Only actual Candidate ancestors persist this
optional CR-v1 provenance at schema10; native transactions validate it and existing
correction/deletion closure invalidates or purges it. No new model or Self Model
authorization. See Retrieved History Comparison & Evidence.
This supersedes the earlier automatic UNKNOWN-only Task027 path described below;
Task027 originals remain archived under `experiments/history-comparison-v1/prior-task027/`.

Task027 adds schema10 local FTS5/structured-feature history retrieval and a bounded,
explainable contrast lane. Raw-save/index lifecycle and correction/deletion are
transactional; current-turn freshness uses indexed single-source reads. Retrieved
history is only a comparison opportunity: automatic Task024 receipts are UNKNOWN,
not support, and often yield no Candidate. Explicit comparison still flows through
Task025 review and Task026 separate authorization. No embedding/cloud/LLM reranking
or Self Model as evidence. See Local Connect / Historical Retrieval.
Task026 pinned originals are retained under `experiments/local-connect-retrieval-v1/prior-task026/`.

Task026 adds schema9 SM-v1 time-scoped propositions alongside CR-v1 and legacy Belief/Value records. Native closed operations separately verify eligibility and explicit authorization; one SQLite transaction binds permission, versions, temporal relationships and dependencies. Current/history/review projections and source-deletion redaction are local; Self Model is context, never independent proof. See Authorized Revision & Temporal History. Task025's original handoff/code is hash-retained under `experiments/self-model-revision-v1/prior-task025/`; its historical no-write boundary is not rewritten into authorization.

Task025 adds a separate schema8 CR-v1 Candidate proposal/review workspace owned by native SQLite transactions, alongside the approved Task024 bounded deterministic foundation. Versioned reviews and dependency invalidation survive restart; raw deletion purges dependent content atomically. The human-readable Self review panel never promotes acceptance into independent evidence or a canonical Self Model write. See Candidate Review & Revision Boundary. No autonomous retrieval or long-term model dependency is introduced. Historical Task024 handoff bytes are retained in `experiments/candidate-review-durable-v1/prior-handoff/`.

Current preferred stack:

- **Desktop shell:** Tauri 2
- **UI:** React + TypeScript
- **Core/native layer:** Rust
- **Storage:** SQLite
- **Package manager:** npm unless the repository explicitly changes this
- **Development target:** Windows 11 first
- **Future supported targets:** macOS and Linux

This is an initial architecture, not permission for an agent to prematurely move all domain logic into Rust.

The TypeScript/Rust boundary should be decided incrementally based on:
- performance needs;
- data ownership;
- testability;
- code clarity;
- cross-platform behavior.

## 3. Layering

Preferred conceptual layers:

```text
┌─────────────────────────────┐
│ Presentation / Voice        │
│ React + i18n                │
├─────────────────────────────┤
│ Application Services        │
│ workflows / orchestration   │
├─────────────────────────────┤
│ Domain / Self Model         │
│ entities + domain rules     │
├─────────────────────────────┤
│ Reasoning Engine            │
│ graph / rule / later sim    │
├─────────────────────────────┤
│ Persistence                 │
│ SQLite + migrations         │
├─────────────────────────────┤
│ Tauri / OS Boundary         │
└─────────────────────────────┘
```

Care/safety is cross-cutting and can block higher-level reasoning/simulation behavior.

### 3.1 Content and interaction separation

The [experience-first loop](PRODUCT.md#23-experience-first-interaction-loop) frames these responsibilities. [Core Natural Interaction Contract v1](NATURAL_INTERACTION_CONTRACT.md) now defines the finite input/action semantics, clarification gate, origin roles, optional Candidate and correction/persistence separation for subsequent design. Narrative input need not have an explicit question, a Candidate, a history lookup or a write. Contract fields/states are semantic requirements, not new services, wire enums or tables. The current assessment recommends limited local semantic assistance; route B, model choice and concrete Candidate implementation changes remain **PROPOSED**, not an approved architecture replacement. The narrower Task018 recurrence path in §3.2 is one possible capability, not the universal turn pipeline.

User-response behavior has two distinct responsibilities:

```text
Input + relevant history
        |              |
        v              v
Content understanding  Interaction state signals
        |              |
        v              v
Semantic result        Interaction strategy
        |              |
        +-------> Response composition
```

- **Content understanding** identifies situations, observations, thoughts, emotions, relevant history, and possible meaning.
- **Interaction strategy** selects response mode and adjusts verbosity, questions, warmth, directness, initiative, solution priority, and reflection depth.

They should exchange explicit data and remain independently testable. Interaction state is temporary and must not automatically mutate the durable Self Model. The Care Layer can override ordinary strategy and block higher-risk output.

Task020 semantic intake foundation (REVIEW) implements a narrow TypeScript application boundary after a stored RawUserTurn: untrusted assessment → source/shape validation → clarification guard → transient action result. User reports remain quoted/attributed; inferences remain separate. Trusted current interaction limits, material need, safe unknown retention and source/context freshness can veto a provider proposal. The default instance has no provider and is not wired into Today: Task019 saving remains independent and no Candidate or durable write follows. This foundation does not implement natural-language intelligence, certify a question's semantic neutrality, or approve a model/runtime; see its verification scope.

Task021 SP-v1 (REVIEW) proposes the finite current-turn provider responsibility and an excerpt-based model-facing contract. Its adapter, corpus, independent semantic/structural dimensions and Owner gate are offline pre-integration tools. No Task020 production DTO/provider, UI, model or database changes are adopted; actual integration must separately preserve modality/attribution and current controls. The validation plan replaces no old experiment or runtime evidence.

**Task023 follow-up (REVIEW):** Experimental current-turn integration supersedes the provider-free boundary above only for explicit session opt-in. Task019 still commits raw source first. Replaceable local transport → strict v3 wire/action/source validation → complete source-linked interpretation plus Task020 projection → existing clarification guard produces a transient SEMANTIC_PROPOSAL and optional question. An owned loopback CUDA worker has finite deadlines, cancellation and fallback. No migration, derived write, history consumer or automatic startup inference is added. First untouched NOT_QUALIFIED remains true; integration does not confer qualification or production readiness. Session-only diagnostics retain raw/input/output/adapter/validator/guard provenance, not durable facts or training data.

Task021's pending Owner review is refined by the active identity: one canonical input/envelope source, verbatim Owner/runner projection, explicit per-case T before family split/re-freeze. The original package/validation plan is PRE_OWNER_REVIEW_FREEZE history for custody procedure; current review custody supersedes its initial split-first procedure. Genuine Skill previews remain separate from provider input/gold. No approval, real semantic intelligence or production integration follows from a rendered preview.

The conceptual reasoning order and validation responsibilities are defined in [REASONING_MODEL.md](REASONING_MODEL.md): Grounding → Modeling → Reasoning → Alignment → Expression, including Model Validation and Reasoning Validation. Response Contract and Self Model relevance guide selection; alignment checks the answer before expression. These are semantic responsibilities within the existing separation, not new runtime services or persistent entities. The pipeline does not require psychological modeling for unrelated factual requests or delay existing Care/Safety overrides.

### 3.2 Owner-approved recurrence and presentation boundaries

Semantic Understanding, Interaction Strategy, and Response Generation are separate responsibilities. **Candidate existence does not imply Candidate presentation. Understanding should increase discretion, not interruption.** A valid Candidate may inform an authorized response without being repeated; its use must remain relevant and explainable. Current need gates historical reasoning itself, not only the wording produced afterward. A practical request does not trigger psychological history analysis simply because a connection might exist.

The conceptual boundary is:

```text
RawUserTurn / current expression
  -> grounding
  -> eligible Thought meaning
  -> relevant history
  -> bounded Candidate reasoning
  -> Candidate validity result
  -> presentation permission / interaction strategy
  -> final response
```

These are responsibilities, not new services or durable entities. Care and immediate practical priorities can interrupt the path. The first Task 018 design covers user-requested, session-only Thought recurrence plus a minimal faithful reflection. Its presentation permission is bounded by that active explicit request and Care/practical constraints; general interaction strategy remains outside the task. There is no unsolicited presentation, background psychological scanning, or automatic advice.

Thought recurrence requires grounded cognitive content and sufficiently similar concrete meaning. Observation, Outcome, physical fact, and system inference do not silently become a user's Thought. Similar reasoning structure and higher-level Pattern abstraction remain separate from concrete Thought recurrence. Distinct records or Situation references do not themselves prove distinct experiences.

The occurrence of a reported Thought and its factual correctness remain distinct. Material contrary history and reliably associated later context must constrain the claim; later information does not erase an earlier Thought that actually occurred. Correction of an inaccurate representation is different from learning more afterward. Do not derive a temporal association from timestamps, adjacency, similar wording, shared context, or source IDs alone. Preserve reported temporal emotions without inventing unreported states. No temporal graph or domain-model expansion follows from these requirements.

Evaluation now separates **Runtime / Infrastructure**, **Semantic / Self-Model Behavior**, **Application / Structured Grounding**, **Interaction Behavior**, and **Voice Quality** under NOUS_BEHAVIORAL_BENCHMARK.md. No scalar combines them. The old Task 018 structured contract remains lower-level grounding/application evidence; Natural Gold action and wording judgments remain diagnostics without relabeling. Owner findings and P1–P6 remain preserved. Designing the new benchmark does not authorize execution or reinterpret old Candidate results.

## 4. Repository direction

The initial scaffold may resemble:

```text
NOUS/
├── AGENTS.md
├── README.md
├── CODEX_TASK_001.md
├── docs/
├── src/
│   ├── app/
│   ├── components/
│   ├── domain/
│   ├── features/
│   ├── i18n/
│   └── styles/
├── src-tauri/
│   ├── src/
│   └── migrations/
├── tests/
└── ...
```

Do not force this exact tree if Tauri's generated project structure requires minor differences. Preserve the conceptual separation.

The Task 001 UI is temporary scaffolding. Final visual identity, navigation, typography, color, animation, and composition remain frozen until a dedicated UI/UX phase. Domain and application logic must not depend on temporary visual components.

## 5. Database

Use SQLite for local persistence.

Requirements:
- versioned schema migrations;
- transactions for multi-step updates;
- foreign-key integrity;
- historical revision tables or equivalent append-only revision semantics;
- no silent destructive schema migration;
- local application data directory by default.

Do not place the primary database in an arbitrary working-directory path where accidental deletion is likely.

## 6. Network behavior

v0.1 should not require network access at runtime.

Do not add:
- analytics;
- telemetry;
- cloud sync;
- remote crash reporting;
- remote fonts;
- remote AI calls;
- automatic external content fetches.

If development tooling uses the network to install dependencies, that is separate from runtime behavior.

## 7. OS permissions and isolation

Runtime NOUS should:
- run without administrator/root privileges;
- use only its own application data by default;
- avoid background services;
- avoid auto-start;
- avoid arbitrary shell execution;
- access external files only through explicit user selection;
- not inspect unrelated processes/files.

## 8. Performance

Normal interaction should use incremental computation.

Avoid:
- rescanning the full history on every keystroke;
- constant background analysis;
- unbounded graph traversal;
- algorithms that can loop indefinitely on graph cycles.

Expensive future analyses should be explicitly triggered or efficiently cached.

### 8.1 Optional local semantic inference

**Core independence and execution.** NOUS core functionality must remain usable with no semantic model installed or loaded. Raw History, Self Model operations, correction, provenance, export, backup, deletion, and basic navigation do not depend on semantic inference. Semantic inference is an optional, local capability. Startup and ordinary navigation must not load a model. A qualified model should load on demand for an authorized analysis and be unloadable explicitly and after inactivity; permanent RAM or VRAM residency is not assumed. Heavy inference and preloading do not run continuously in the background by default. Loading, inference, cancellation, and unloading must not block core controls. Model absence, resource exhaustion, or runtime failure must not corrupt source data or turn an unsuccessful analysis into a claimed result.

**Replaceable application contract.** Candidate logic and any future Task 018 implementation consume a semantic application contract, not a particular model, tokenizer, prompt format, or runtime library. Conceptually, the contract accepts an authorized request, bounded current source/version references, relevant context and exclusions, resource limits, and cancellation identity. It distinguishes a supported semantic proposal, a successful zero-result analysis, insufficient grounding, unavailable capability, cancellation, and error. A model's output is a proposal for application validation, not authority to write durable knowledge or bypass source and safety checks. Different qualified model configurations may serve different devices through the same contract.

**Capability declaration.** A qualified configuration has a small evidence-backed declaration of its approved tasks, languages, scope limits, and operating profile. The declaration comes from recorded evaluation and owner approval. It is not the model's self-assessment or a guarantee of error-free reasoning. This requirement does not authorize a registry or configuration schema.

**Resource limits and coverage.** Lower-resource modes may narrow analysis or increase abstention. They may not weaken attribution, provenance, correction, deletion, safety, experience-distinction, or other epistemic safeguards. A smaller examined scope is not equivalent to broader analysis: preserve known selection limits, resource-driven truncation, examined versus actually used material, and material contrary or uncertain records. Claims must match the actual scope. Do not invent counts or semantic descriptions of unread history. Withhold a claim when an unresolved omission could materially undermine it.

The preferred optimization is cheap deterministic narrowing, then bounded semantic screening, then deeper semantic analysis only where necessary. Ownership, current validity, and user exclusions can narrow scope deterministically. Keyword overlap can propose records for inspection; it cannot establish shared meaning or justify hiding counterexamples. The experimental 12-Thought limit is a maximum examined scope, not a requirement to run expensive inference on every record. Progressive processing is an optimization, not a semantic shortcut.

**Proposed operating profiles.** These name device targets for evaluation, not qualified products or measured performance:

| Profile | Intended target and capability boundary |
| --- | --- |
| Lightweight | An ordinary 16 GB laptop without a discrete GPU is the product target. Core functionality works without a model. Optional inference must be measured and qualified on such a device before claiming support; narrower analysis and more abstention remain subject to every semantic safeguard. |
| Balanced | A mainstream device with measured memory and compute headroom. It may use a different qualified configuration while exposing the same application contract. |
| Performance | A more capable device, potentially with a discrete GPU. Additional analysis is permitted only when useful, qualified, and within the same epistemic boundaries. |

No model, runtime, configuration, or profile is currently qualified. A desktop result does not qualify the Lightweight laptop target. Do not set numerical acceptance thresholds without resource and user-experience measurements.

**Experimental measurements.** For each evaluated model/configuration, record model and runtime identity, quantization, backend, relevant prompt/pipeline settings, device, power mode, and declared workload. Measure or explicitly mark unavailable:

| Area | Required observations |
| --- | --- |
| Storage and loading | Model disk size including necessary assets; cold and warm load time. |
| Memory and compute | Peak system RAM, dedicated VRAM and shared GPU memory where applicable; swap/pagefile pressure; CPU and GPU utilization during load, inference, idle, cancellation, and unload. Avoid double-counting shared memory. |
| Latency and sustained use | Screening, deeper-analysis, and end-to-end inference latency; sustained resource use under a declared repeated workload; thermal behavior and sustained throttling. |
| Everyday device impact | Power and energy per operation where measurable; battery impact under a declared workload; observable fan behavior where measurable; responsiveness of core controls while loading, inferring, cancelling, and unloading. |
| Return to idle | Cancellation behavior, explicit and inactivity-triggered unload behavior, time to return to idle, and residual memory or utilization after unload. |

An unavailable measurement is reported as unavailable, not zero. Profile-specific resource and user-experience thresholds are set only after measurement. Qualification belongs to the specific model/configuration combination, including quantization, runtime/backend, and relevant prompt/pipeline settings. Memory pressure must not silently switch to an unqualified smaller model, quantization, or processing strategy. Use another configuration qualified for the device and task, or return an accurate unavailable or insufficient-grounding outcome.

**Independent qualification.** A model/configuration passes only if it independently satisfies approved semantic correctness gates and resource/user-experience gates on each claimed device profile. High average accuracy cannot compensate for critical errors in attribution, negation, experience identity, contrary material, correction, safety, or abstention. Low resource use cannot compensate for semantic hard failures. Abstaining on every case does not demonstrate product value. Qualification does not transfer automatically across languages, devices, models, quantizations, runtimes, or materially changed pipelines.

**Current research status and future acceptance.** Task 018 has qualification infrastructure and recorded B/C research, including local CUDA diagnostic evidence and measurement-v22. No model/configuration or Lightweight profile is qualified. Historical deterministic, Qwen/Gemma, Natural Gold, Stress, and structured application outcomes retain their original grades and limits; none is a result on the new behavioral benchmark. Its specification derives from product capabilities, not observed model errors. Runtime measurement and structured grounding are necessary evidence for their claimed scopes, not a complete NOUS suitability test. Before production use, require the applicable task-specific semantic/interaction gates, independent resource qualification, and product-aligned behavior/voice review. The Task 018 readiness gate still blocks production coding. This section authorizes no runtime installation, model run, or feature integration.

## 9. Core reasoning requirements

Graph/rule logic should be:
- deterministic where practical;
- unit-tested;
- cycle-safe;
- explainable;
- versioned when rule behavior changes.

A reasoning result should be able to return both:
- a semantic result;
- a structured reasoning trace suitable for "Why?" UI.

## 10. Backup and recovery

Before v1.0, NOUS should support:
- manual export;
- import;
- local backups;
- recovery from interrupted writes where practical.

The design should not make backup impossible.

## 11. Cross-platform policy

### Tier 1: Windows 11
Primary development and daily testing platform.

### Tier 2: macOS
Supported after Windows alpha stabilizes.

### Tier 3: Linux
Supported after Windows alpha stabilizes.

Avoid Windows-only domain code. OS-specific integration should live behind a narrow boundary.

## 12. Development prerequisites

For the preferred stack, development on Windows is expected to require:
- Git;
- Node.js LTS and npm;
- Rust stable with the MSVC toolchain;
- Microsoft C++ Build Tools;
- WebView2 runtime (normally already present on modern Windows);
- editor/IDE of choice.

Agents must not silently install or change these system-level prerequisites.

## 13. First architecture milestone

The first implementation milestone is intentionally small:

1. project builds;
2. Tauri desktop window launches;
3. React/TypeScript UI renders;
4. English/Chinese localization skeleton works;
5. a local SQLite connection can be initialized safely;
6. no external network service is required;
7. no Self Engine logic is implemented yet.

After that milestone is reviewed, domain implementation begins.

Status: **COMPLETE** at checkpoint `455e929 Complete NOUS Task 001 desktop scaffold`.

Tasks 002–017 have approved completion history, including Task 004 persistence/migrations, Task 005 lived-experience records, and Task 006 user-authored EvidenceLinks. MASTER_PLAN.md §7 is the current status source. Full natural interaction and durable derived interpretations remain unimplemented; further layer changes require bounded authorization.

Task024's separately authorized Candidate / Connect / Reasoning foundation adds session-only source/evidence/dependency contracts, controlled comparison, bounded deterministic Reasoning and an internal development vertical slice. It does not expand Task023's current-turn Semantic Provider, add durable derived storage or authorize Self Model mutation. Current status remains REVIEW; the earlier deliveries and their historical qualification results remain intact.

Task030's separately authorized Voice / Interaction Contract presents only an interaction action already legal under Task019–029. It has no independent semantic, evidence, Candidate, or Self Model authority. Task030 report records the disposable desktop smoke and its real Gemma contract-invalid clarification as an experimental limitation. Current handoff remains MASTER_PLAN.md §7; earlier paragraphs above describe their historical stages and are not current task blockers.
