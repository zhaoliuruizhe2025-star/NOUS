# NOUS

A local-first system for building and revising a model of yourself from your own lived experience.

**Status: Experimental Beta.** The Self Model is yours to inspect, correct, and delete. NOUS records your words first, connects relevant local history when useful, and offers optional, reviewable interpretations. A model proposal never becomes durable self-knowledge by itself. NOUS is not a diagnostic or therapy tool.

## Platforms and everyday use

| Platform | Status | Use |
| --- | --- | --- |
| Windows x64 | Internal beta.4 installed; NOUS Beta candidate uses internal version 0.1.0-beta.5 | One-click setup reached READY in an isolated native preview with 49/49 CUDA offload on RTX 5080 16 GB. The matching installer still needs isolated installation and upgrade validation. |
| macOS Apple Silicon | Ad-hoc-signed arm64 DMG for private testing | Owner reported successful installation and Gemma Metal 49/49 loading on M4 Pro 24 GB. Full app semantic processing is awaiting retest with the gate-repair candidate. The DMG is not Developer ID signed or notarized; see [MAC_BUILD_HANDOFF.md](MAC_BUILD_HANDOFF.md). |

The core app works without a model, CUDA, an account, or a cloud service. Recording, Today, Self, review, settings, export, and deletion remain local. Optional **Local Understanding** downloads pinned Gemma and a platform-specific llama.cpp runtime only after consent; neither is bundled. Existing manual configuration remains available. This experimental provider only extracts limited current-source meaning. The first untouched semantic-provider qualification result remains **LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED**. Native success on the two devices above does not establish support or performance on other GPUs. See [local AI assets and licenses](docs/LOCAL_AI_ASSETS.md).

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

On Windows the platform configuration selects an NSIS installer. On Apple Silicon it selects an arm64 app and DMG. The candidate workflow is manual and does not publish a GitHub Release. Candidate artifact names are `NOUS-Beta-Windows-x64-Setup.exe` and `NOUS-Beta-macOS-arm64.dmg`. The Mac candidate is ad-hoc signed for private testing, without Developer ID signing or notarization. `NOUS Beta` is the public name; `0.1.0-beta.5` remains the unique internal upgrade version. See the [Windows guide](WINDOWS_BETA.md), [release manifest](BETA_RELEASE_MANIFEST.json), and [Mac handoff](MAC_BUILD_HANDOFF.md).

## How it works

```text
Experience → optional Semantic Provider → Retrieval → Evidence
           → Reasoning → Candidate → Review → authorized Self Model revision
```

Each step may stop without a question, Candidate, or Self Model update. Source material and corrections remain inspectable. Read the [product definition](docs/PRODUCT.md) and [architecture](docs/ARCHITECTURE.md) for the full boundaries.

## Data and release status

The installed Beta stores `nous.db` in the OS application configuration directory for `com.nous.beta`; on Windows this is normally `%APPDATA%\com.nous.beta\nous.db`. The development app uses `com.nous.desktop`. Uninstalling the app does not delete the user's database. Exports and backups are separate user-controlled files. See [PRIVACY.md](PRIVACY.md) and the [Windows Beta guide](WINDOWS_BETA.md).

The current release manifest is [BETA_RELEASE_MANIFEST.json](BETA_RELEASE_MANIFEST.json). It identifies the installed internal Windows package separately from release candidates. There is no automatic updater or bundled model. A CI build and Owner's private Mac test do not make an ad-hoc-signed DMG a notarized public installer.

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before sending code or test data. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License

NOUS is licensed under the [Apache License 2.0](LICENSE).

Task031's visual direction was informed by [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) at commit `ce26fc25c0e5e8cab638f883de62d9a86ee5e45b` (MIT). The skill was used as a development tool; its repository and code are not vendored into NOUS. The shipped icon is an original NOUS asset generated from `src-tauri/icons/source.svg`, and the UI uses system fonts.
