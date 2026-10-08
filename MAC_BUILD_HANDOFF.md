# NOUS Apple Silicon native build handoff

**Status: Apple Silicon source path and build workflow prepared on Windows; `MAC_NATIVE_BUILD_PENDING`.** No `.app`, DMG, Metal placement, Gatekeeper behavior, or native Mac UX has been verified. The source now separates the Metal `llama-server` archive and profile from Windows CUDA assets and requires observed full Metal offload before READY. Whether that exact runtime starts under macOS signing and Gatekeeper rules is unknown. Core use requires no model. The manually dispatched `beta-build-candidates.yml` workflow prepares an **unsigned, unnotarized candidate** only; a CI artifact is not an install or Metal validation result.

## Start from a public GitHub clone

Use an Apple Silicon Mac (M1 or newer) with a current supported macOS release. The packaged app's minimum macOS version has not yet been verified. Ensure free space for Node and Rust builds. Install Xcode Command Line Tools (`xcode-select --install`), a supported Node.js/npm release, Rust via rustup, and the [Tauri macOS prerequisites](https://v2.tauri.app/start/prerequisites/). Do not install CUDA. On an Apple Silicon Terminal, `uname -m` should print `arm64`; do not treat a Rosetta build as native evidence.

After the Owner publishes the repository, copy its HTTPS clone command from GitHub. Then, inside the cloned `NOUS` directory:

```sh
npm install
npm run tauri:dev
```

The development app uses identifier `com.nous.desktop`. It has its own Application Support/app configuration directory. The installed Beta uses `com.nous.beta`. Confirm the resolved directory on the Mac; Tauri SQL stores `nous.db` under `app_config_dir`, normally `~/Library/Application Support/com.nous.desktop` for dev and `~/Library/Application Support/com.nous.beta` for Beta. Do not use a real personal database for migration tests.

On a Mac built from this source, Settings offers a clearly marked **unvalidated Apple Silicon Metal attempt**: it uses the same pinned Gemma GGUF and an official b11146 macOS arm64 archive, both checked by size and SHA256. It refuses Intel/low-memory devices and does not execute a Windows `.exe` or CUDA DLL. Do not call the flow supported until a native test confirms downloading, dynamic libraries, placement, app signing/Gatekeeper behavior, restart, and cleanup. Gemma weights and llama.cpp are not included in the source or packages. If macOS blocks the downloaded runtime, keep using Core; do not bypass system security to claim success.

After dev testing, run:

```sh
npm run typecheck
npm run lint
npm test
npm run build
npm run tauri:check
cargo test --manifest-path src-tauri/Cargo.toml --lib
npm run tauri:build
```

`npm run tauri:build` uses the macOS platform configuration for `.app` and `.dmg`. Inspect the actual output architecture (`arm64`) and artifacts. For a local unsigned test, open the resulting `.app` only after evaluating macOS Gatekeeper prompts yourself; do not bypass system security automatically. Downloaded executable code requires separate signature and Gatekeeper design before one-click Metal can be shipped. Do not publish a DMG or claim signing/notarization until they are verified. Future installed use is Applications → NOUS Beta.

## First native test record

Use an isolated synthetic account or empty Beta data directory. Record pass/fail, macOS version, hardware, command output, actual database path, and screenshots only when they contain no private data:

1. Clone the public repository and perform a clean dependency install.
2. Launch `tauri:dev`; inspect Welcome, all four story questions, the first portrait, Home, and Living Self. Use synthetic answers.
3. Save one synthetic experience, close, reopen, and verify persistence.
4. Inspect Today, the text and 3D Self views, review, and Settings with synthetic data. Drag, zoom, focus a node, and inspect its source; confirm that lines exist only for actual reported/authorized relationships.
5. Confirm the Application Support path, empty first-run state, and dev/Beta isolation.
6. Check Retina rendering, trackpad use, light/dark modes, reduced motion, and continuous transitions.
7. Confirm that Core recording/export/deletion still work without a model. With explicit test consent and isolated data, attempt the Metal setup; capture its exact result and full-offload evidence or failure.
8. Build `.app`/DMG on the Mac; verify architecture, signing state, Gatekeeper behavior, install/relaunch, and data retention without mislabeling unsigned builds.
9. Run a real local Metal semantic-provider smoke and record actual placement, restart, exit cleanup, and failure fallback. The Windows CUDA result and Windows compilation of Mac-gated source are not Mac evidence.

Keep all real personal data and local model files out of the repository. Update the release manifest only with observed native evidence. A GitHub Actions source check is not a substitute for these tests.
