# NOUS Beta on Apple Silicon

**Experimental macOS build — Not notarized by Apple.** Download the [arm64 DMG from the official NOUS beta Release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-macOS-arm64.dmg). It was built on a GitHub macOS runner from commit `8a55823`; CI checked the original app and the app inside the mounted DMG with `codesign --verify --deep --strict`. Its SHA256 is `B704A0EDDF58362B8FF5135FB244F4A1B9B1F00BC44EBB38F3FB294487E604D4`. In the isolated `noustest` account on an M4 Pro with 24 GB unified memory, the Owner accepted Gemma Metal 49/49, one-click setup and recovery, actual semantic requests with valid Adapter and Contract results, the repaired 2024=`past` / original-record present=`current` attribution, raw-source revision and traceability, real Living Self nodes, persistence, data isolation, exit cleanup, and the absence of unauthorized long-term Self Model writes. Candidate accept/reject remains untested. This is evidence for that device, not a compatibility or performance promise for other Macs.

## Install and use

Download `NOUS-Beta-macOS-arm64.dmg` from the official Release above, compare its SHA256 with [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/SHA256SUMS.txt), open the DMG, and drag **NOUS Beta** to Applications. No Node.js, Rust, Xcode, or Codex is needed to run the packaged app. NOUS Core works without a model. In Settings, optional Local Understanding asks before downloading the GGUF and official macOS arm64 llama.cpp runtime. Windows CUDA executables are never selected on macOS. The model and runtime are stored separately from the personal SQLite database and are not included in the DMG.

## macOS First Launch / 首次启动与安全提示

**Temporary Beta instructions / 当前 Beta 的临时说明：** This DMG is ad-hoc signed, not signed with an Apple Developer ID and not notarized. Apple has not certified NOUS. This user-controlled first-launch exception does not replace Developer ID signing and notarization. You can wait for a notarized release instead.

1. **Verify the source and file / 核对来源与文件。** Download only from the [official NOUS GitHub Release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v0.1.0-beta.5), confirm the repository owner, and compare the downloaded DMG's full SHA256 with the checksum published for that exact release. `shasum -a 256 ~/Downloads/NOUS-Beta-macOS-arm64.dmg` calculates the hash without changing the file. If the source or hash is uncertain, stop.
2. **Install / 安装。** Open the DMG, drag **NOUS Beta** into **Applications / 应用程序**, and try opening that copy normally.
3. **Only for an unidentified-developer or not-checked warning / 仅适用于“无法验证开发者”或“Apple 无法检查是否包含恶意软件”。** Once you have checked the source and hash, open **System Settings / 系统设置 → Privacy & Security / 隐私与安全性 → Open Anyway / 仍要打开**, then personally confirm **Open / 打开** in the next prompt. This is an optional exception for this app, not a request to turn off macOS protections globally.
4. **If macOS says the app is damaged / 若提示“App 已损坏”。** Stop. The same applies to “will damage your computer” or a code-signature/resource-integrity error. These are different from an unidentified-developer warning and may indicate a broken, altered, or unsafe package. Recheck the SHA256, download again from the official source if appropriate, and report the issue. Do **not** force this app open with the exception above.

[Apple's English guide with real, non-personal screenshots of both the warning and Privacy & Security button](https://support.apple.com/en-us/102445) · [Apple 官方中文说明及真实界面截图](https://support.apple.com/zh-cn/102445). These illustrate macOS itself, not a NOUS-specific installation. The text steps above remain usable without images. Do not disable Gatekeeper or SIP, clear quarantine, or run bypass commands.

## macOS distribution security

The current DMG uses **ad-hoc signing**. It can provide internal code/resource consistency, but does **not** identify an Apple-registered developer and the app is **not notarized**. An invalid signature is a package defect, not a reason to override Gatekeeper. A public Mac installer intended to open normally needs Developer ID Application signing and Apple notarization; this is a separate release gate. See [Tauri signing](https://v2.tauri.app/distribute/sign/macos/) and [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).

For that gate, the Owner must separately obtain Apple Developer Program access and a Developer ID Application certificate. CI then needs protected certificate/notarization credentials, a signing build, verification of every nested executable and resource, notarization submission, ticket stapling, and a fresh Gatekeeper install check on a Mac. No certificate or Apple credential is present in this repository or current CI. Do not put them in a commit, log, artifact, or plaintext workflow variable.

## Build from source

On an Apple Silicon Mac with the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), clone this source repository and run `npm ci`, `npm run typecheck`, `npm test`, and `npm run tauri:build`. This source path needs development tools; the packaged DMG above does not. The development app uses `com.nous.desktop` and the installed Beta uses `com.nous.beta`.

The local provider binds to `127.0.0.1`, uses a temporary credential file in NOUS-managed app cache, and stops its child process on exit. Same-user processes may still read local files or memory; the temporary credential is a local isolation measure, not a defense against malware running as that user. See [PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md).

## Native semantic acceptance scope

The Owner's isolated `noustest` acceptance above closes the temporal repair's native retest; it does not qualify the provider for every input or hardware configuration. The recheck path operates on an existing saved receipt without inserting another raw experience. Candidate acceptance and rejection are a remaining coverage limit, and no Candidate or relationship line is required for each record. Do not use the test account's synthetic data as a substitute for private-user data or open the Owner's main-account database during release verification.
