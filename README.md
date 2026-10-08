# NOUS

A local-first system for building and revising a model of yourself from your own lived experience.

**Status: Experimental Beta.** The Self Model is yours to inspect, correct, and delete. NOUS records your words first, connects relevant local history when useful, and offers optional, reviewable interpretations. A model proposal never becomes durable self-knowledge by itself. NOUS is not a diagnostic or therapy tool.

## Platforms and everyday use

| Platform | Status | Use |
| --- | --- | --- |
| Windows x64 | Internal beta.4 installed; NOUS Beta candidate uses internal version 0.1.0-beta.5 | One-click setup reached READY in an isolated native debug preview with 49/49 CUDA offload. The new installer has not been installed or upgrade-tested. |
| macOS Apple Silicon | Build workflow prepared; native use pending | Follow [MAC_BUILD_HANDOFF.md](MAC_BUILD_HANDOFF.md). Metal provider, signing, Gatekeeper, and native installation remain unverified. |

The core app works without a model, CUDA, an account, or a cloud service. Recording, Today, Self, review, settings, export, and deletion remain local. Automatic Understanding is optional and experimental. The beta.5 Windows source offers an explicitly confirmed download of pinned Gemma and llama.cpp CUDA assets, then verifies them before enabling the local provider; the existing manual configuration remains available. Neither weights nor runtime are bundled. The first untouched semantic-provider qualification result remains **LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED**. A Mac Metal source path exists but has no native validation, signed runtime, or public DMG yet. See [local AI assets and licenses](docs/LOCAL_AI_ASSETS.md).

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

On Windows the platform configuration selects an NSIS installer. On an Apple Silicon Mac it selects an app bundle and DMG; no Mac artifact is claimed until a real Mac build and test. The candidate workflow is manual and uploads unsigned artifacts only; it does not publish a GitHub Release. Public artifact names are `NOUS-Beta-Windows-x64-Setup.exe` and `NOUS-Beta-macOS-arm64.dmg`. `NOUS Beta` is the public name; `0.1.0-beta.5` remains the unique internal upgrade version. See the [Windows guide](WINDOWS_BETA.md), [release manifest](BETA_RELEASE_MANIFEST.json), and [Mac handoff](MAC_BUILD_HANDOFF.md).

## How it works

```text
Experience → optional Semantic Provider → Retrieval → Evidence
           → Reasoning → Candidate → Review → authorized Self Model revision
```

Each step may stop without a question, Candidate, or Self Model update. Source material and corrections remain inspectable. Read the [product definition](docs/PRODUCT.md) and [architecture](docs/ARCHITECTURE.md) for the full boundaries.

## Data and release status

The installed Beta stores `nous.db` in the OS application configuration directory for `com.nous.beta`; on Windows this is normally `%APPDATA%\com.nous.beta\nous.db`. The development app uses `com.nous.desktop`. Uninstalling the app does not delete the user's database. Exports and backups are separate user-controlled files. See [PRIVACY.md](PRIVACY.md) and the [Windows Beta guide](WINDOWS_BETA.md).

The current release manifest is [BETA_RELEASE_MANIFEST.json](BETA_RELEASE_MANIFEST.json). It identifies the installed internal Windows package separately from this source candidate. There is no automatic updater or bundled model. macOS remains `NATIVE_BUILD_PENDING`.

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before sending code or test data. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License

NOUS is licensed under the [Apache License 2.0](LICENSE).

Task031's visual direction was informed by [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) at commit `ce26fc25c0e5e8cab638f883de62d9a86ee5e45b` (MIT). The skill was used as a development tool; its repository and code are not vendored into NOUS. The shipped icon is an original NOUS asset generated from `src-tauri/icons/source.svg`, and the UI uses system fonts.
