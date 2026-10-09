# NOUS beta

Internal version: `0.1.0-beta.5`. This is an experimental, open-source, local-first desktop application for recording lived experience and building an inspectable, revisable Self Model. **NOUS Core works without a large model.** Optional Local Understanding downloads a pinned Gemma 4 12B IT QAT Q4_0 model and platform-specific llama.cpp runtime only with the user's consent. Neither is inside the installers.

Gemma proposes limited interpretations of the current record. It cannot independently change the long-term Self Model. The historical Limited Semantic Provider qualification remains **NOT_QUALIFIED**. Semantic understanding can be wrong; NOUS is not a diagnostic or therapy tool.

| Platform | File | SHA256 |
| --- | --- | --- |
| Windows x64 | [NOUS-Beta-Windows-x64-Setup.exe](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-Windows-x64-Setup.exe) | `3D2DF985F4A39D77BCCA14543EA5277CA7149DE60A0C7C8B32FD193E109933EA` |
| Apple Silicon, experimental and **not notarized by Apple** | [NOUS-Beta-macOS-arm64.dmg](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-macOS-arm64.dmg) | `B704A0EDDF58362B8FF5135FB244F4A1B9B1F00BC44EBB38F3FB294487E604D4` |

Compare downloads with [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/SHA256SUMS.txt). See the [Windows guide](WINDOWS_BETA.md), [macOS first-launch guide](MAC_BUILD_HANDOFF.md), [privacy statement](PRIVACY.md), and [asset origins and licenses](docs/LOCAL_AI_ASSETS.md).

Windows RTX 5080 16 GB has native CUDA 49/49 model-placement evidence. The final NSIS installer passed an independent runner's current-user installation, headless startup, uninstall and reinstall with synthetic data retention. Interactive installed use, installed one-click Gemma setup, and a beta.4-to-beta.5 upgrade have **not** been fully verified. The installer is unsigned.

On Apple M4 Pro 24 GB, the Owner verified the installed app, Gemma Metal 49/49, automatic recovery, real semantic requests, source-linked Living Self nodes, and the corrected past/current attribution. Candidate acceptance and rejection were not exercised in that native round. Other Apple Silicon devices remain unverified. The DMG is ad-hoc signed, **not Developer ID signed or notarized**. For an unidentified-developer warning, follow the official [Apple Open Anyway instructions](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unidentified-developer-mh40616/mac) after verifying source and checksum. A damaged-app or invalid-signature error is different: stop and report it; do not bypass system protections.

The app keeps personal records and its Self Model locally; setup accesses external hosts to download model and runtime files, not to run cloud inference. Voluntary feedback or sharing is a separate user action. There is no automatic updater. This release includes Welcome, four optional calibration prompts, an Initial Portrait, daily recording, review of tentative understandings, and an interactive Living Self with a text alternative. Future research into a smaller local language model and embedding-assisted retrieval is **not included** in this beta.
