# Contributing

NOUS is an experimental local-first Beta. Read `docs/PRODUCT.md`, `docs/PRINCIPLES.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/MASTER_PLAN.md`, and `AGENTS.md` before changing behavior. Keep changes small and preserve the user-owned Self Model, optional inference, correction, deletion, and local security boundaries.

Install Node/npm, Rust, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/). Use `npm install`, then `npm run tauri:dev`. Run `npm run typecheck`, `npm run lint`, `npm test`, `npm run build`, `npm run tauri:check`, and `cargo test --manifest-path src-tauri/Cargo.toml --lib` before proposing a core change. Some historical experiments have their own checks; follow their documented scope.

Use synthetic fixtures. Do not commit real experiences, Self Models, feedback, app databases, exports, secrets, runtime logs, model weights, local llama.cpp builds, or generated artifacts. Do not turn experimental provider output into a qualified claim or make a new cognitive feature through a packaging contribution.
