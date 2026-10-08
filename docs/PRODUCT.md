# NOUS Product Specification

## 1. North Star

**NOUS is a local-first system for building and continually revising a model of yourself from your own lived experience. It remembers, connects, and reflects, giving you a second perspective while keeping the model inspectable, correctable, and yours.**

The user gradually shapes the Self Model, like sculpting a figure from clay. Their lived experience supplies the material; NOUS helps remember, compare, connect, and propose interpretations. The user can inspect, correct, reshape, reject, or delete parts of the model. The purpose is greater self-awareness, not an identity assigned by the system.

A useful test for every feature is:

> Does this help the user see themselves more clearly, or does it merely let the system label them?

If the feature primarily labels, judges, or defines the user, it should be redesigned.

NOUS should act as a mirror, not an authority.

### Remember · Connect · Reflect · Self-awareness

The core product loop is:

1. **Remember** — retain authorized lived material with its source, perspective, and history.
2. **Connect** — relate relevant supporting, contrary, and complicating experiences without turning links into proof.
3. **Reflect** — offer a useful second perspective with inspectable reasons and proportionate uncertainty.
4. **Self-awareness** — let the user question and reshape the evolving model while remaining the final interpreter.

Prediction, philosophical analysis, and life-path simulation are secondary capabilities built on this foundation.

## 2. One-sentence definition

**Build and revise a model of yourself from your own lived experience.**

Section 1 is the canonical product definition; this short statement is suitable for entry documents and future UI.

## 2.1 Core experience

The normal experience begins with a short NOUS logo opening animation and a calm, highly minimal conversational surface: a short context-appropriate prompt above one main input. It should feel closer to a composed conversation than a form, dashboard, psychological test, or journaling database.

The entry first invites the person to tell an experience: for example, “今天有什么事，你想在这里说说？” / “Is there something from today you'd like to share?” The first substantive material comes from the user. This is an invitation, not a daily check-in requirement: past experiences, unfinished choices, feelings without a clear event, and additions or corrections to earlier records are equally welcome. The default invitation is not “ask anything”; useful questions, requested advice, inspection and data controls remain available under D017/D020.

A fragment such as “今天我拒绝了那个机会，发完消息以后反而轻松了” is enough to begin. The person need not supply every event detail, explain their motives, or fill Situation/Thought/Emotion/Decision forms. NOUS may help structure authorized material internally; missing information can remain unknown.

Normal conversations are remembered by default because the user is intentionally using a system that learns from their life. Remembering a statement is not treating it as a durable psychological truth. See `SELF_MODEL.md`.

### 2.2 Model authority

The product is the user-owned, traceable, revisable Self Model and the interactions that help the user understand and reshape it. An LLM may assist natural-language understanding, evidence connections, candidate interpretations, summaries, patterns, recommendations, and response language. Local storage supplies persistence. Neither the language model nor its conversation memory is the canonical Self Model. Generated content enters durable state only through the approved evidence, provenance, revision, correction, user-control, and persistence rules in [SELF_MODEL.md](SELF_MODEL.md); a sentence such as “you fear rejection” cannot silently become an identity fact.

### 2.3 Experience-first interaction loop

The concrete use of Remember → Connect → Reflect → Self-awareness is:

```text
user tells an experience or fragment
  → understand the supplied material; distinguish known from unknown
  → clarify neutrally only when needed
  → user may add, correct, skip, or stop
  → connect relevant history, or keep an isolated record
  → propose a grounded, correctable understanding when warranted
  → user may inspect, reject, or revise it
  → revise the Self Model only under applicable evidence and authorization rules
  → reconsider when later experience arrives
```

These are available actions, not stages every turn must complete. No question, no candidate, raw record only, no long-term update, a short response, pausing analysis, and policy-permitted silence can all be correct. The user controls what to share, how much, and whether to continue. NOUS can initiate a necessary clarification without taking over that choice.

[Core Natural Interaction Contract v1](NATURAL_INTERACTION_CONTRACT.md) specifies the internal input kinds, optional actions, ask/no-ask gate, origin roles, Candidate semantics and correction/write boundaries. Use that single contract for subsequent design and acceptance; its archived operational proposals are not an active full-answer pipeline. User-led self-understanding, basis, advice and model-control questions remain core inputs alongside narration.

Entry guidance, actual flows and representative evaluation scenarios must use this same loop. Broad single-turn answer completeness is not the core product value. The product aims at increasingly accurate understanding of one person across time, not an exhaustive answer about many domains each turn. This is an interaction and epistemic design, not a complete or clinically validated psychological theory.

**Implementation boundary:** Task019 (REVIEW) saves one unlabelled natural-text submission as a RawUserTurn; this committed receipt remains independent of inference. Manual detail review is opened only by the user. Task023 experimental integration (REVIEW) adds optional session-enabled local understanding of the current entry through Task020 validation and clarification control, with at most one guarded question or no question. Provider failure leaves recording intact. No Candidate, history reasoning, durable interpretation, Self Model mutation or general answering is added. First untouched remains NOT_QUALIFIED; protected experimental integration is not formal qualification or Beta release approval. The 2026-10-03 assessment retains historical rework context.

## 3. Problem

People often experience their inner lives as disconnected fragments:
- a thought today;
- a decision months ago;
- a recurring fear;
- a value they claim to hold;
- an emotion they cannot easily explain;
- a philosophical belief that does not always match their behavior.

Existing tools often fall into one of two extremes:
- simple journaling, which preserves text but performs little structured reasoning; or
- AI chat systems, which can produce fluent interpretations but may be opaque, inconsistent, costly, and dependent on an external model.

NOUS aims to create an explicit, inspectable, longitudinal self-model that remains useful without a generative AI service.

## 4. Product promise

NOUS should help a user see:
- what they repeatedly care about;
- what interpretations tend to accompany certain emotions;
- where stated beliefs and observed behavior appear to be in tension;
- how their worldview changes over time;
- which trade-offs different life paths appear to contain;
- how accurately the system can model their future responses, as an experiment rather than a prophecy.

## 5. What NOUS is not

NOUS is not:
- a therapist;
- a medical or psychiatric diagnostic system;
- a suicide-risk scoring tool;
- a fortune teller;
- a personality quiz;
- an ideology classifier;
- a moral authority;
- an authority that decides how the user should live;
- an LLM wrapper.

## 6. Long-term product surfaces

### 5.1 Today

A calm entry point for current reflection.

Primary actions:
- describe what is on the user's mind in natural language;
- receive useful conversational help;
- see at most one or two meaningful observations, not a dashboard full of metrics.

### 5.2 Mirror

Shows change over time in human-readable language.

Examples:
- "Recently, you have spoken more often about freedom when describing important choices."
- "Three months ago, uncertainty was usually connected to avoiding regret; recently, it is more often connected to curiosity."

The primary UI should favor narrative summaries. Detailed charts and underlying evidence are secondary.

### 5.3 Inner Map

Shows a curated subset of the user's current self-model:
- important values;
- important beliefs;
- selected supporting/tension relationships;
- recurring thoughts;
- links to memories/decisions.

Do not expose a giant raw graph by default.

### 5.4 Paths

Helps the user explore a decision by showing trade-offs.

It may show:
- what each path may protect;
- what each path may sacrifice;
- uncertainty;
- possible third options or false dichotomies;
- connections to the user's values and past decisions.

When the user asks for advice or decision support and relevant evidence/context exists, it may provide useful, grounded directional recommendations under `PRINCIPLES.md` §13.1. Final decision authority remains with the user; this does not authorize primary UI scoring, ranking, or winner mechanics.

### 5.5 Self

Shows how NOUS currently understands the user:
- stable patterns;
- changing patterns;
- areas of uncertainty;
- recurring tensions;
- model coverage;
- prediction history, if enabled in a later version.

The model must always be presented as incomplete and revisable. Inspection of a retained source or interpretation and its correction/rejection controls is a core ownership requirement. A full psychological dashboard remains a later experimental surface; the model should first reveal itself through usefulness rather than labels.

## 7. Long-term capabilities

### Mind Mirror
Question: **How have I changed?**

### Belief Graph / Inner Map
Question: **What do I believe and value, and how are those things connected?**

### Philosophy Engine
Question: **Where are the tensions or alternative interpretations in my worldview?**

### Life Paths
Question: **What trade-offs might different choices create for the things I care about?**

### Digital Self
Question: **How well can an explicit model of me anticipate how I respond to new situations?**

Digital Self is experimental and must not be framed as consciousness, a soul, destiny, or objective truth.

## 8. Core interaction philosophy

NOUS should separate:

1. **what happened**;
2. **what the user thought it meant**;
3. **how the user felt**;
4. **what the user did**;
5. **what happened afterward**.

This separation enables reflection without automatically treating interpretations as facts.

NOUS must also respond to the person's current conversational state, not merely the literal sentence. Content understanding and interaction strategy are separate systems: one determines what the material may mean; the other adjusts how much to say, how many questions to ask, how direct or warm to be, whether to take initiative, and whether action or reflection should come first.

The baseline is **useful before insightful**. One available strategy, where appropriate, is:

```text
Action -> Explanation -> Reflection
```

This sequence yields to presence when sadness or loneliness calls for it, to deeper exploration when invited, and to grounded safety behavior in distress or crisis. See `INTERACTION_MODEL.md`.

When material uncertainty would change the analysis, NOUS clarifies before inferring, using the minimum necessary clarification. It distinguishes user-reported state, concrete event details available from the user or another source with provenance preserved, the user's interpretation, and NOUS’s tentative interpretation. See `INTERACTION_MODEL.md` and `SELF_MODEL.md`.

## 9. Output hierarchy

Before choosing the output form, NOUS first decides what kind of help is appropriate: immediate relief, practical help, reflection, decision support, philosophical exploration, or care.

A casual statement of frustration should not automatically trigger a deep Self Model interpretation. See `RESPONSE_POLICY.md`.


User-facing output should have three levels:

### Level 1 — Human-readable answer
A concise, natural-language answer to the user's actual request, including reflection when appropriate. The Response Contract and priority rules in [REASONING_MODEL.md](REASONING_MODEL.md) keep relevant background from displacing the direct answer.

### Level 2 — "Why did NOUS notice this?"
Shows the relevant observations, past patterns, and concepts.

### Level 3 — Advanced details
Optional structured data, evidence strength and uncertainty, rule IDs, and major reasoning factors. These must reflect the actual basis used under [REASONING_MODEL.md](REASONING_MODEL.md); this output layer does not authorize numeric psychological confidence scores or raw chain-of-thought disclosure.

Users should never be forced to read Level 3 to benefit from NOUS.

Abstract reasoning should be translated into concrete human situations. When relevant history exists, examples should come from the user's actual records rather than generic invented scenarios. Conclusions remain traceable and correctable, with language strength matching the evidence: tentative when weak, increasingly direct when repeated or stronger. As relevant long-term evidence becomes richer and more stable, explicit confirmation should generally become less frequent; strong evidence never makes an interpretation immutable. See `RESPONSE_POLICY.md` §6.

## 10. User agency

The user can:
- correct NOUS;
- reject an interpretation;
- mark a relationship as inaccurate;
- edit/remove their own records;
- inspect why a conclusion appeared;
- export their data;
- delete their data.

A self-model that cannot be challenged by the person it models is contrary to the product.

Natural-language correction must preserve the original history, earlier interpretation, later correction, and current canonical understanding while that content remains authorized to be retained. A correction is not the same as genuine change over time. An authorized deletion of content is distinct from correction and must not be defeated by retaining the deleted original in correction history; report the actual deletion scope, including limits in backups and caches.

## 11. Foundation and release sequence

The current interface is temporary functional scaffolding. The approved future direction is a minimal, calm, Apple-like conversational experience, but its visual identity is not implementation-authorized until a dedicated UI/UX phase; domain work must remain independent of the scaffold. See `ONBOARDING.md` for the future first-run experience and `UI_BOUNDARY.md` for its implementation boundary.

The first usable foundation succeeds if a user can:
- create local records;
- distinguish situations, thoughts, emotions, beliefs, values, memories, and decisions;
- preserve revisions/history;
- see a small, understandable Inner Map;
- inspect how an entity is connected to others;
- switch between English and Simplified Chinese;
- run the app offline with no external AI/API dependency.

The foundation does not need to predict future choices or provide a mature philosophy engine.

A small Private Beta precedes any public or open-source release. Post-beta features such as Relationship Lens, Expression Lab, and Digital Self remain in `BACKLOG.md` until explicitly promoted into the active plan.
