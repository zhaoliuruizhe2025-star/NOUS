# NOUS Beta publication checklist

This is a release gate, not a claim that a public release exists. Internal technical version: `0.1.0-beta.5`; public product name: **NOUS Beta**.

- [x] Publish only the independent source-snapshot history; never merge or mirror the private research repository.
- [x] Keep personal data, model weights, runtimes, local caches, credentials, and build logs out of the source tree.
- [x] Record exact model/runtime sources, hashes, and license links in `docs/LOCAL_AI_ASSETS.md`.
- [x] State that Core needs no model and Local Understanding is optional and experimentally qualified.
- [x] Put prominent macOS first-launch and security guidance in the English README, Chinese README, and Mac installation guide. Link Apple's real, non-personal example screenshots and retain complete text steps. Distinguish unidentified-developer/not-checked alerts from damaged or invalid-signature alerts; never prescribe a bypass for the latter.
- [x] Bind the local provider to loopback, require a per-start key, avoid plaintext key arguments, and clean up the owned process.
- [x] Rebuild Windows from security-fix commit `900988e` in [private CI run 37885825244](https://github.com/zhaoliuruizhe2025-star/NOUS-beta-staging/actions/runs/37885825244), then rebuild Mac from gate-repair commit `0894da9` in [private CI run 37889023788](https://github.com/zhaoliuruizhe2025-star/NOUS-beta-staging/actions/runs/37889023788). Record each artifact's own build commit, SHA256 and architecture in `BETA_RELEASE_MANIFEST.json`. The latest Mac app and DMG-mounted app passed strict code-signature verification.
- [ ] Verify Windows NSIS first install, restart, uninstall/reinstall, and synthetic beta.4 upgrade in an isolated environment. A headless CI process launch is not GUI evidence.
- [ ] Verify the matching Windows installer’s one-click Gemma setup and CUDA READY on an isolated installed desktop. The existing native preview is separate evidence.
- [ ] Decide whether a public Mac binary should wait for Developer ID signing and notarization. The current ad-hoc DMG requires an Apple security exception and is for private testing.
- [ ] On the isolated M4 Pro account, retry the saved time-change source with the new candidate. Confirm a real request, valid result, past/current scopes, replacement without duplicate nodes, and unchanged raw source and Self Model authorization. The earlier four valid calls contained one real temporal error; CI alone does not close it.
- [ ] At publication, confirm the official GitHub Release source, exact DMG filename, and published SHA256 match the downloadable artifact before relying on the first-launch instructions. These temporary instructions do not mean Apple has certified NOUS.
- [ ] Approve the final release notes, checksums, and supported-hardware wording before any visibility change or public Release.

The current standard Windows runner passed current-user NSIS first install, headless process start, uninstall, reinstall, and synthetic data-sentinel retention. It did not exercise an interactive desktop, installed one-click Gemma setup, or beta.4-to-beta.5 database migration. That Windows package predates the Mac-only semantic gate and temporal fixes, so a later dual-platform public candidate should rebuild it from one source commit. The Owner reports that four saved synthetic experiences reached Gemma on M4 Pro after the gate repair, with complete responses and valid Adapter/Contract results; one current stance was mislabeled `future`. The [new private Mac CI run 37893065294](https://github.com/zhaoliuruizhe2025-star/NOUS-beta-staging/actions/runs/37893065294) passed native tests, ARM64 build, and strict signing checks, but the temporal repair still needs a real Gemma recheck on that Mac.

Only Windows RTX 5080 16 GB and Owner-tested Apple M4 Pro 24 GB have real Gemma placement evidence. Neither result qualifies other GPU models. The first untouched Semantic Provider qualification remains `LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED`. No model/runtime is bundled with the app.
