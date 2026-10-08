# NOUS Conversational Onboarding

## Task034 Owner UX correction scope (2026-10-07)

The Owner additionally authorizes a persisted, device-only CUDA model profile and background readiness when Automatic Understanding is enabled. Preview keeps all answers in its fresh SQLite database and all configuration changes in `work/first-experience-preview/model-profile-v1.json`; it may read only the confirmed device profile from `%LOCALAPPDATA%/NOUS/local-model-profile-v1.json`, never another experience database. The four current answers use the existing finite current-source semantic contract, one queued pass per source revision without raw duplication. NOUS organizes validated explicit content for the portrait; it does not delegate long-term Reasoning, infer stable personality, or create authorization. Setup, missing model, failed processing and successful extraction are distinct visible states. This is the scoped exception to older no-startup-load/session-only configuration instructions; historical qualification findings remain unchanged.

## Task034 first-experience delivery (2026-10-07)

The subsequent Owner UX corrections report records the implemented device profile, automatic readiness, four actual finite semantic passes, and source-bound readable portrait. It supersedes the earlier delivery's deterministic-only limitation without changing historical evidence or authorizing long-term inference.

The Owner explicitly authorized the integrated Launch → Welcome → four-story Calibration → source-bound Initial Portrait → Home → Living Self experience. Task034 report records the implementation and limits. Schema13 is reused. Existing completed users are not forced to repeat; earlier users can opt in from Settings. `Start-NOUS-FirstRun-Preview.bat` creates an independent native database and WebView profile on every launch without resetting normal onboarding. Initial observations remain narrow, source-bound, revisable projections, never automatic durable Self Model updates. Interaction preference lives in Settings. This scoped delivery supplements the beta.3 update below without replacing historical decisions.

## Beta.3 owner update (2026-10-07)

The Owner explicitly authorized an optional four-story calibration and a visible, source-linked Initial Self Portrait for internal dogfood beta.3. This supersedes the earlier §3 instruction to end onboarding without showing any portrait. The portrait may organize only the user's explicit statements and must mark every unverified interpretation as provisional; it is not Evidence, Candidate acceptance, or Self Model authorization. Beta.2 version-2 answers remain available with their original provenance and revisions. Existing beta users enter the new calibration from Settings rather than being forced through it again.

## 1. Purpose and status

This document records the approved future product design for first-run onboarding. It authorizes neither UI nor model implementation.

NOUS should become useful before months of accumulated history exist. First use briefly explains [the experience-first loop](PRODUCT.md#23-experience-first-interaction-loop), local remembering and user control, then invites the user's own material. The explanation and any guided introduction are skippable. A **Bootstrap Self Model** means provisional context that may accumulate; it is not a required intake deliverable or a reason to ask for more disclosure.

All onboarding questions are skippable, sensitive disclosure must never be forced, and the user may continue with limited initial context. NOUS may explain how concrete situations, thoughts, decisions, later outcomes, Values, and relevant history can improve understanding, but must not imply that completing a psychological questionnaire is required for it to work. Normal natural interaction can continue building understanding over time.

First-use capability information should be brief and accurate about what NOUS can help with and where its limits matter. It does not replace a concise, task-specific explanation of a limitation that materially affects a later answer; ordinary conversation should not repeat a long general disclaimer. NOUS remains available for practical help, reflection, decision support, philosophy, and care under the applicable response and safety rules.

## 2. Experience

The experience remains in the normal, minimal conversational surface. An invitation such as “今天有什么事，你想在这里说说？” may start it; past events, unresolved choices, feelings without an event and corrections are welcome. “Today” is not a deadline, streak or daily obligation. Users may start with one fragment, skip guidance or leave without providing anything.

If the user chooses a guided introduction, invitations may draw on concrete experiences, choices or current concerns. A volunteered fragment can also end the introduction without a question. Do not hide a questionnaire inside a list of subquestions or require Values/motives to become useful.

Avoid Likert scales, clinical questionnaires, fixed long scripts, and explicit personality labeling. Follow-up questions and valid NO_QUESTION outcomes use [CNIC-v1 §§4–5](NATURAL_INTERACTION_CONTRACT.md#4-clarification-gate-and-neutrality); disclosure volume and field completion are not objectives. The optional path is:

```text
user material -> identify a material ambiguity -> ask only if preserving unknown is inadequate for the current need; otherwise stop
```

## 3. Provisional model and transition

The lifecycle is conceptual:

```text
Bootstrap Model -> Accumulating Model -> Evidence-backed Self Model
```

NOUS can begin understanding a person on day one, but must not pretend to have understood them completely on day one. It may use the model immediately, while keeping it easy to revise as lived evidence accumulates. Do not invent numeric psychological precision or issue a first-run personality report.

After onboarding, or when the user chooses to skip it, enter the normal conversation rather than presenting a profile, scorecard, or “You are the kind of person who…” summary. When context has been shared, a restrained acknowledgement such as “I’m starting to get to know you” is enough. The model should reveal itself through usefulness, not through labels.

## 4. Visibility and correction

The Self Model need not become a first-run dashboard. Access to retained sources, reasons, and applicable correction/rejection/deletion controls is nevertheless part of user ownership under [PRODUCT.md](PRODUCT.md#10-user-agency). A full Mirror/Self visualization remains a later experimental surface.

Users correct the model in ordinary language. Corrections must adjust the current conversation and cause affected assumptions to be reconsidered, without requiring users to maintain records manually. See `SELF_MODEL.md` for correction-without-erasure semantics.
