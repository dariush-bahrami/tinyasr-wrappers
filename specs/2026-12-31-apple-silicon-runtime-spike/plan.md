# Plan: Phase 1 — Apple Silicon Runtime & Stack Spike

> **Note:** Created retroactively after spike execution to restore SDD compliance on `phase-1-apple-silicon-runtime-spike`. Tasks reflect the exact Phase 1 scope executed and approved.

---

## Group 1: Environment & Upstream Inspection

1. Audit Apple Silicon hardware (`uname`, `sysctl`, `sw_vers`) and installed toolchains (`git`, `clang`, `swift`, `node`, `npm`, `brew`, `rustup`, `flutter`, `xcodebuild`, Android SDK).
2. Inspect `dkaraush/tinyasr` release availability, repository blob sizes, `Cargo.toml`, `src/lib.rs`, `src/file.rs`, and `include/tinyasr.h` using a blobless sparse checkout (avoiding the ~1.3 GiB committed `models/` directory).
3. Install an isolated `rustup`/`cargo` (`stable-aarch64-apple-darwin`) inside scratch storage without modifying `$HOME` or shell profiles.

---

## Group 2: Model Fixtures & Smoke Test Harness

4. Download `en-ru-uk.tzf.gz`, `en-fa.tzf.gz`, `fa.tzf.gz`, and `silero_vad.onnx.gz` from `TelegramMessenger/TinyASR` into scratch storage and decompress them locally.
5. Prepare mono 16 kHz `float32` WAV fixtures in scratch storage: English (`say -v Samantha` + `afconvert`) and Persian (Wikimedia Commons `Ehsan Yarshater voice sample.ogg` + `afconvert`).
6. Create a minimal zero-dependency Rust smoke binary (`tinyasr-smoke`) calling `tinyasr::Models::load_file`, `set_threads`, and `Transcription`.

---

## Group 3: Build, Benchmark & Trade-Off Analysis

7. Build `tinyasr-smoke` (`--release`) and `libtinyasr.a` (`--release --features c-api`) on Apple M1 Pro, recording build times and binary/archive sizes.
8. Run English and Persian smoke transcriptions across `threads = 1, 4, 8` (`beam = 4`), check thread-count output determinism, and measure peak memory with `/usr/bin/time -l`.
9. Document hardware, findings, transcripts, upstream caveats, and UI stack comparison (Tauri v2 vs Flutter vs SwiftUI) in `specs/2026-12-31-apple-silicon-runtime-spike/research.md`.

---

## Group 4: Owner Decisions, Constitution & Changelog Sync

10. Confirm UI framework (**Tauri v2**), web frontend (**React + TypeScript + Vite**), and upstream integration (**vendor source subset**) with the project owner.
11. Record approved decisions, repo layout, threading default, RTL requirement, and known gaps in `specs/tech-stack.md`.
12. Check off Phase 1 items in `specs/roadmap.md`, convert `CHANGELOG.md` to SDD `## YYYY-MM-DD` format, align `CONTRIBUTING.md`, and present `plan.md` → `requirements.md` → `validation.md` for review before committing and merging to `main`.
