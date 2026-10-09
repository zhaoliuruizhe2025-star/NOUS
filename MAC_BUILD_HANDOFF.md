# NOUS Beta on Apple Silicon

The private-test arm64 DMG was built on a GitHub macOS runner. CI checked the original app and the app inside the mounted DMG with `codesign --verify --deep --strict`. The Owner reports that the previous candidate starts on an M4 Pro with 24 GB unified memory, downloads the pinned Gemma model, reaches Metal 49/49, restores its configuration after restart, and cleans up the owned runtime on exit. The rebuilt DMG with the temporary-key-file fix passed CI but has not yet been retested on that Mac. These results are not a compatibility or performance promise for other Macs.

## Install and use

After a release is approved, download `NOUS-Beta-macOS-arm64.dmg` from the authorized release, compare its SHA256 with that release's checksum, open the DMG, and drag **NOUS Beta** to Applications. No Node.js, Rust, Xcode, or Codex is needed to run the packaged app. NOUS Core works without a model. In Settings, optional Local Understanding asks before downloading the GGUF and official macOS arm64 llama.cpp runtime. Windows CUDA executables are never selected on macOS. The model and runtime are stored separately from the personal SQLite database and are not included in the DMG.

## macOS distribution security

The current DMG uses **ad-hoc signing**. This verifies internal code/resource consistency; it does **not** identify an Apple-registered developer and the app is **not notarized**. Gatekeeper may require the Owner to approve this private test in System Settings → Privacy & Security. Do not disable Gatekeeper, remove quarantine attributes, or re-sign the app to mask an invalid package. A public Mac installer intended to open normally needs Developer ID Application signing and Apple notarization; this is a separate release gate. See [Tauri signing](https://v2.tauri.app/distribute/sign/macos/) and [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).

For that gate, the Owner must separately obtain Apple Developer Program access and a Developer ID Application certificate. CI then needs protected certificate/notarization credentials, a signing build, verification of every nested executable and resource, notarization submission, ticket stapling, and a fresh Gatekeeper install check on a Mac. No certificate or Apple credential is present in this repository or current CI. Do not put them in a commit, log, artifact, or plaintext workflow variable.

## Build from source

On an Apple Silicon Mac with the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), clone the eventual public source repository and run `npm ci`, `npm run typecheck`, `npm test`, and `npm run tauri:build`. This source path needs development tools; the packaged DMG above does not. The development app uses `com.nous.desktop` and the installed Beta uses `com.nous.beta`.

The local provider binds to `127.0.0.1`, uses a temporary credential file in NOUS-managed app cache, and stops its child process on exit. Same-user processes may still read local files or memory; the temporary credential is a local isolation measure, not a defense against malware running as that user. See [PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md).
