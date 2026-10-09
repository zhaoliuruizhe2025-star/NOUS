# NOUS Beta publication checklist

This checklist records the pre-publication evidence and remaining coverage limits for the Owner-authorized first public release. Internal technical version: `0.1.0-beta.5`; public product name: **NOUS beta**.

- [x] Publish only the independent source-snapshot history; never merge or mirror the private research repository.
- [x] Keep personal data, model weights, runtimes, local caches, credentials, and build logs out of the source tree.
- [x] Record exact model/runtime sources, hashes, and license links in `docs/LOCAL_AI_ASSETS.md`.
- [x] State that Core needs no model and Local Understanding is optional and experimentally qualified.
- [x] Put prominent macOS first-launch and security guidance in the English README, Chinese README, and Mac installation guide. Link Apple's real, non-personal example screenshots and retain complete text steps. Distinguish unidentified-developer/not-checked alerts from damaged or invalid-signature alerts; never prescribe a bypass for the latter.
- [x] Bind the local provider to loopback, require a per-start key, avoid plaintext key arguments, and clean up the owned process.
- [x] Rebuild Windows from the final product code at `eeb2010` in [private CI run 37896995385](https://github.com/zhaoliuruizhe2025-star/NOUS-beta-staging/actions/runs/37896995385), and Mac from the same product code at `8a55823` in [private CI run 37893065294](https://github.com/zhaoliuruizhe2025-star/NOUS-beta-staging/actions/runs/37893065294). The commits differ only in release documents. Record each artifact's own build commit, SHA256 and architecture in `BETA_RELEASE_MANIFEST.json`. The Mac app and DMG-mounted app passed strict code-signature verification.
- [x] Verify current-user Windows NSIS first install, installed executable and registry version, headless process launch, uninstall/reinstall, and synthetic sentinel retention on the independent CI runner.
- [ ] Verify interactive Windows desktop use, installed one-click Gemma setup/restart, and a true synthetic beta.4 installer → beta.5 upgrade. A headless CI process launch is not GUI evidence.
- [ ] Verify the matching Windows installer’s one-click Gemma setup and CUDA READY on an isolated installed desktop. The existing native preview is separate evidence.
- [x] Owner authorized the experimental public Mac DMG with conspicuous ad-hoc-signing and notarization warnings. This does not make it Apple-trusted.
- [x] Owner accepted the repaired native path in the isolated M4 Pro account: real request, valid Adapter/Contract result, 2024=`past`, the original-record present=`current`, source-linked revision, and unchanged Self Model authorization. Candidate accept/reject is not yet covered.
- [ ] At publication, confirm the official GitHub Release source, exact DMG filename, and published SHA256 match the downloadable artifact before relying on the first-launch instructions. These temporary instructions do not mean Apple has certified NOUS.
- [x] Owner authorized public release with both platforms. Exact checksums and evidence limits remain visible in the release notes and manifest.

The final Windows candidate passed current-user NSIS first install, headless process start, uninstall, reinstall, and synthetic data-sentinel retention on a standard GitHub runner. It did not exercise an interactive desktop, installed one-click Gemma setup, or beta.4-to-beta.5 database migration. The [private Mac CI run 37893065294](https://github.com/zhaoliuruizhe2025-star/NOUS-beta-staging/actions/runs/37893065294) passed native tests, ARM64 build, and strict signing checks; the Owner subsequently accepted the temporal repair on M4 Pro. Candidate accept/reject remains untested there.

Only Windows RTX 5080 16 GB and Owner-tested Apple M4 Pro 24 GB have real Gemma placement evidence. Neither result qualifies other GPU models. The first untouched Semantic Provider qualification remains `LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED`. No model/runtime is bundled with the app.

The earlier [final publication gate](docs/BETA_5_FINAL_RELEASE_GATE.md) distinguished actual installer operations from remaining interactive and upgrade checks. Its Windows-first recommendation predates the Owner's explicit authorization to publish both packages with limitations disclosed.
