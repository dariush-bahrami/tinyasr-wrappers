# Changelog

## 2026-12-31
- Added Phase 2 feature spec (`specs/2026-12-31-app-shell-model-manager/`), Cargo workspace (`Cargo.toml`, `Cargo.lock`), and vendored `dkaraush/tinyasr` source subset (`vendor/tinyasr/`, pinned to `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`).
- Added `scripts/generate_model_catalog.py` and `crates/tinyasr-core` with pinned HuggingFace `TelegramMessenger/TinyASR` catalog (`0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`, 38 ASR packs + 100 API v10 language/dialect/script codes + `silero_vad.onnx.gz`), SHA-256 verification, atomic download/gunzip/cancel/delete with `silero_vad` auto-fetch, settings persistence, and mock-server tests.
- Added Tauri v2 desktop app (`apps/desktop`) named `TinyASR` with React 19, TypeScript, Vite 6, Tailwind CSS 4, Biome, and Vitest: `Transcribe` placeholder, searchable `Models` manager with progress stages and single-language API v10 picker, `Settings` (storage folder picker/reset and CPU threads), system light/dark theme, and `dir="auto"` RTL Persian support.
- Updated `specs/tech-stack.md` and `README.md` with locked frontend tooling, global Rust setup, and verification commands.
- Initialized repository constitution (`specs/mission.md`, `specs/tech-stack.md`, `specs/roadmap.md`), Apache 2.0 license, `README.md`, `.gitignore`, `.editorconfig`, `.gitattributes`, `CONTRIBUTING.md`, `AGENTS.md`, and `CHANGELOG.md`.
- Completed Phase 1 Apple Silicon runtime and stack spike (`specs/2026-12-31-apple-silicon-runtime-spike/research.md`): verified `dkaraush/tinyasr` API v10 on M1 Pro (English and Persian) and locked Tauri v2, React + TypeScript + Vite, and vendored `tinyasr` source subset in `specs/tech-stack.md`.
- Added Phase 1 feature spec (`specs/2026-12-31-apple-silicon-runtime-spike/` including `research.md`) and updated `CONTRIBUTING.md` and `AGENTS.md` to align `CHANGELOG.md` and spike note placement with the SDD workflow.
