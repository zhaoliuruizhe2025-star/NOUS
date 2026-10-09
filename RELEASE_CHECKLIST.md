# NOUS Beta publication checklist

This is a release gate, not a claim that a public release exists. Internal technical version: `0.1.0-beta.5`; public product name: **NOUS Beta**.

- [x] Publish only the independent source-snapshot history; never merge or mirror the private research repository.
- [x] Keep personal data, model weights, runtimes, local caches, credentials, and build logs out of the source tree.
- [x] Record exact model/runtime sources, hashes, and license links in `docs/LOCAL_AI_ASSETS.md`.
- [x] State that Core needs no model and Local Understanding is optional and experimentally qualified.
- [x] Bind the local provider to loopback, require a per-start key, avoid plaintext key arguments, and clean up the owned process.
- [ ] Rebuild Windows and Mac packages from the current security-fix commit; record SHA256 and architecture for each.
- [ ] Verify Windows NSIS first install, restart, uninstall/reinstall, and synthetic beta.4 upgrade in an isolated environment. A headless CI process launch is not GUI evidence.
- [ ] Verify the matching Windows installer’s one-click Gemma setup and CUDA READY on an isolated installed desktop. The existing native preview is separate evidence.
- [ ] Decide whether a public Mac binary should wait for Developer ID signing and notarization. The current ad-hoc DMG requires an Apple security exception and is for private testing.
- [ ] Approve the final release notes, checksums, and supported-hardware wording before any visibility change or public Release.

Only Windows RTX 5080 16 GB and Owner-tested Apple M4 Pro 24 GB have real Gemma placement evidence. Neither result qualifies other GPU models. The first untouched Semantic Provider qualification remains `LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED`. No model/runtime is bundled with the app.
