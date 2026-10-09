# NOUS beta

[简体中文](README.zh-CN.md)

A local-first desktop app for building and revising a model of yourself from your own lived experience.

**Experimental Open-Source Beta.** Record experiences, feelings, thoughts, opinions, and beliefs in your own words. NOUS keeps their sources, connects relevant local history when there is a basis, and offers interpretations you can inspect, reject, or correct. Updating the long-term Self Model requires separate authorization. This is not a general AI chat assistant, psychological diagnosis, or therapy.

## Download

| Platform | Download | SHA256 |
| --- | --- | --- |
| Windows x64 | [NOUS-Beta-Windows-x64-Setup.exe](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-Windows-x64-Setup.exe) | `3D2DF985F4A39D77BCCA14543EA5277CA7149DE60A0C7C8B32FD193E109933EA` |
| Apple Silicon macOS — **experimental, not notarized by Apple** | [NOUS-Beta-macOS-arm64.dmg](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-macOS-arm64.dmg) | `B704A0EDDF58362B8FF5135FB244F4A1B9B1F00BC44EBB38F3FB294487E604D4` |

Compare the downloaded file against [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/SHA256SUMS.txt) before opening it. The installers contain neither Gemma weights nor llama.cpp runtime files.

## In the app

![NOUS welcome screen from an isolated native Windows verification with synthetic data](docs/images/native-welcome-synthetic.jpg)

![Living Self with source-linked initial observations from the same isolated native verification](docs/images/native-living-self-synthetic.jpg)

These are genuine native-app captures from the isolated internal beta.4 visual verification using synthetic answers, not the Owner's data. The released beta.5 retains these visual surfaces; its later changes are in setup, security, and semantic handling.

## Platforms and everyday use

| Platform | Status | Use |
| --- | --- | --- |
| Windows x64 | Experimental installer; internal version 0.1.0-beta.5 | One-click setup reached READY in an isolated native preview with 49/49 CUDA offload on RTX 5080 16 GB. The installer passed headless first-install and reinstall checks; interactive installed use and beta.4 upgrade remain unverified. The installer is unsigned. |
| macOS Apple Silicon | **Experimental build — Not notarized by Apple** | Owner accepted the repaired native path on M4 Pro 24 GB: Gemma Metal 49/49, automatic recovery, real semantic requests and validation, and correct past/current attribution. Candidate accept/reject remains untested. The DMG is ad-hoc signed, not Developer ID signed or notarized; see [MAC_BUILD_HANDOFF.md](MAC_BUILD_HANDOFF.md). |

The core app works without a model, CUDA, an account, or a cloud service. Recording, Today, Self, review, settings, export, and deletion remain local. Optional **Local Understanding** downloads pinned Gemma and a platform-specific llama.cpp runtime only after consent; neither is bundled. Existing manual configuration remains available. This experimental provider only extracts limited current-source meaning. The first untouched semantic-provider qualification result remains **LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED**. Native success on the two devices above does not establish support or performance on other GPUs. See [local AI assets and licenses](docs/LOCAL_AI_ASSETS.md).

NOUS has no developer account, cloud sync, or remote-reading service for your local experiences. The current code sends your words only to the model process on your own device, not to the asset-download hosts. Setup contacts external file hosts only after your consent to download model/runtime files. Data you deliberately export, share, or include in feedback is a separate choice. See [Privacy](PRIVACY.md). Semantic understanding can still be wrong.

## Install NOUS Beta on Windows

Download the Windows installer above, compare its SHA256, and run it. Open NOUS beta from the desktop or Start menu. You can begin recording in Core immediately. To add optional local AI, open **Settings → Local understanding → Set up local understanding**, review the hardware and download estimate, then approve the download. A compatible model and runtime are verified before they can run; you can skip this step. Gemma's GGUF is about 7 GB, and setup needs additional free space for the platform runtime and safe downloads. Hardware checks in the app determine whether setup can proceed. See the [Windows installation guide](WINDOWS_BETA.md) for data retention and upgrade details. The unsigned installer may prompt Windows security controls; do not disable them globally.

## macOS First Launch and Security

**Temporary guidance for the current NOUS Beta DMG:** it is ad-hoc signed, without Apple Developer ID signing or notarization. Apple has not certified NOUS. These steps do not replace future Developer ID signing and notarization.

1. Obtain `NOUS-Beta-macOS-arm64.dmg` only from the [official NOUS GitHub Release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v0.1.0-beta.5). Check the repository owner and compare the **full SHA256** of your downloaded DMG with the checksum published for that exact release. In Terminal, `shasum -a 256 ~/Downloads/NOUS-Beta-macOS-arm64.dmg` computes the checksum; this command only reads the file. If the checksum or source cannot be confirmed, do not open it.
2. Open the DMG and drag **NOUS Beta** into **Applications**. Try to open the copied app normally.
3. If macOS says **“Apple cannot check it for malicious software”** or the developer **cannot be verified**, and you are satisfied with the source and checksum, you may choose the user-controlled exception described by Apple: **System Settings → Privacy & Security → Open Anyway**, then confirm **Open** when prompted. You can also decline and wait for a Developer ID signed, notarized release.
4. If macOS instead says the app **“is damaged”**, **“will damage your computer”**, or reports a code-signature/resource integrity error, **stop**. This is not the unidentified-developer warning. Verify the checksum, download a fresh copy from the official source if appropriate, and report the problem. Do not use a security exception to force it open.

[Apple’s official instructions and real, non-personal screenshots](https://support.apple.com/en-us/102445) show the warning and **Open Anyway** screen. They are Apple examples, not screenshots of NOUS. See the [detailed Mac installation guide](MAC_BUILD_HANDOFF.md). Do not disable Gatekeeper or SIP, remove quarantine, or run terminal bypass commands.

## Development

Install [Node.js](https://nodejs.org/), npm, Rust, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. From the repository root:

```sh
npm install
npm run tauri:dev
```

Windows developers may also use `Start-NOUS.bat`. This development command uses a separate app identifier from the installed Beta. For a fresh, isolated Welcome → four questions → first portrait → Home → Living Self walkthrough, use `Start-NOUS-FirstRun-Preview.bat` on Windows (`npm run tauri:preview` from a shell). Each preview launch gets a new database under ignored `work/first-experience-preview/`; it does not read the installed Beta's experiences or Self Model.

Quality checks:

```sh
npm run typecheck
npm run lint
npm test
npm run build
npm run tauri:check
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

Native release packaging:

```sh
npm run tauri:build
```

On Windows the platform configuration selects an NSIS installer. On Apple Silicon it selects an arm64 app and DMG. The CI workflow is manual and never publishes a Release automatically. The Mac package is ad-hoc signed without Developer ID signing or notarization. `0.1.0-beta.5` is the internal upgrade version, not the product name. See the [Windows guide](WINDOWS_BETA.md), [release manifest](BETA_RELEASE_MANIFEST.json), and [Mac guide](MAC_BUILD_HANDOFF.md).

## How it works

```text
Experience → optional Semantic Provider → Retrieval → Evidence
           → Reasoning → Candidate → Review → authorized Self Model revision
```

Each step may stop without a question, Candidate, or Self Model update. Source material and corrections remain inspectable. The local Gemma 4 12B IT QAT Q4_0 is a **Limited Semantic Provider** for the current record; deterministic Evidence, Reasoning, review, and authorization remain separate. Read the [product definition](docs/PRODUCT.md) and [architecture](docs/ARCHITECTURE.md) for the full boundaries.

## Lighter Local Understanding — In Development

Gemma 12B has substantial memory and storage requirements. Research directions include smaller local language models such as Qwen, parameter-efficient fine-tuning, a small language model with embedding-based history retrieval, and lower GPU or unified-memory needs. **None of these is included in this Beta.** There is no promised date or unverified performance claim.

## Data and release status

The installed Beta stores `nous.db` in the OS application configuration directory for `com.nous.beta`; on Windows this is normally `%APPDATA%\com.nous.beta\nous.db`. The development app uses `com.nous.desktop`. Uninstalling the app does not delete the user's database. Exports and backups are separate user-controlled files. See [PRIVACY.md](PRIVACY.md) and the [Windows Beta guide](WINDOWS_BETA.md).

The [release manifest](BETA_RELEASE_MANIFEST.json) records exact build commits and artifact hashes. There is no automatic updater or bundled model. Public availability does not make the ad-hoc-signed Mac DMG a notarized installer. Known limits include experimental semantic accuracy, untested Mac Candidate accept/reject in this native round, Windows installed GUI/model setup and beta.4 upgrade not fully exercised, and no compatibility guarantee for other GPUs. See the [Release notes](RELEASE_NOTES.md).

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before sending code or test data. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License

NOUS is licensed under the [Apache License 2.0](LICENSE).

Task031's visual direction was informed by [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) at commit `ce26fc25c0e5e8cab638f883de62d9a86ee5e45b` (MIT). The skill was used as a development tool; its repository and code are not vendored into NOUS. The shipped icon is an original NOUS asset generated from `src-tauri/icons/source.svg`, and the UI uses system fonts.
