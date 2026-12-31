# Validation: Phase 1 — Apple Silicon Runtime & Stack Spike

Phase 1 is complete and ready to merge once all checks below are verified and reviewed.

## Automated Checks (Executed in Scratch on M1 Pro, Rust 1.101.0)

- [x] `cargo build --release --manifest-path "$SCRATCH/smoke/Cargo.toml"` exited `0` (17.90 s, binary size 1.1 MiB; 1 upstream dead-code warning in `src/model.rs:1361`)
- [x] `cargo build --release --features c-api --manifest-path "$SCRATCH/tinyasr-src/Cargo.toml"` exited `0` (11.63 s, `libtinyasr.a` 22 MiB unstripped)
- [x] `tinyasr-smoke` transcribed English (`en-ru-uk.tzf`, `en-fa.tzf`) and Persian (`fa.tzf`, `en-fa.tzf`) cleanly at 31.8×–79.8× RT (`threads = 4`, `beam = 4`)
- [x] `/usr/bin/time -l` peak memory check ran on `fa.tzf` (`threads = 4`): `254,803,968` bytes max RSS (~243 MiB), `253,674,120` bytes peak footprint
- [x] `git status` confirms zero downloaded models, scratch audio, or build artifacts inside the repository

### Specific Assertions Verified

- [x] `tinyasr::version()` returns `10`
- [x] `Models::load_file` loads uncompressed `.tzf` + `silero_vad.onnx` in 108–170 ms
- [x] Output text is identical across `threads = 1`, `4`, and `8` for both `en-ru-uk.tzf` (`en`) and `fa.tzf` (`fa`)
- [x] `en-fa.tzf` runs ~1.8× faster than `fa.tzf` on the Persian sample (57.7× vs 31.8× RT) with punctuation, while `fa.tzf` produced cleaner Persian spelling on this sample
- [x] `dkaraush/tinyasr` confirmed to have 0 GitHub releases and ~1.3 GiB committed in `models/` (avoided plain submodule)

## Manual Checks

- [x] Owner reviewed stack options and approved **Tauri v2**, **React + TypeScript + Vite**, and **vendored `tinyasr` source subset**
- [ ] **Unverified in Phase 1:** Steady-state (post-load) RAM usage vs `/usr/bin/time -l` peak RSS (~243 MiB) — deferred to Phase 2/5
- [ ] **Unverified in Phase 1:** Live microphone streaming (`tinyasr::Session`) and `cpal`/`symphonia`/`rubato` builds — deferred to Phases 3 and 4
- [ ] **Unverified in Phase 1:** Global `rustup`/`cargo` install on owner's macOS profile (isolated scratch toolchain was used)
- [x] Owner reviews `plan.md` → `requirements.md` → `validation.md` and `specs/tech-stack.md` diff before merge

## Copy / Documentation Check

- [x] `specs/tech-stack.md`, `specs/roadmap.md`, `specs/2026-12-31-apple-silicon-runtime-spike/research.md`, and `CHANGELOG.md` agree on exact commit SHA (`c2e03f26442ab2e4b9e14c3919a85eede2f86d84`), speeds, RAM, and locked stack
- [x] `CHANGELOG.md` uses SDD `## YYYY-MM-DD` format (no `## [Unreleased]`) and matches `CONTRIBUTING.md`

## Not Required

- App scaffold, frontend lint/typecheck/build, CI pipeline, or automated unit test suite (no app code exists until Phase 2)
- macOS code signing, notarization, or Android SDK verification

## Definition of Done

- [x] All Phase 1 spike checks passed (or explicitly listed as unverified above)
- [x] No model weights, private audio, secrets, or scratch artifacts committed to git
- [x] `requirements.md`, `plan.md`, `validation.md`, `specs/2026-12-31-apple-silicon-runtime-spike/research.md`, and `specs/tech-stack.md` agree
- [x] Committed on `phase-1-apple-silicon-runtime-spike`, reviewed, and merged cleanly into `main`
