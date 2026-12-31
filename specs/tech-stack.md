# Tech Stack

Platform-oriented on-device ASR desktop/mobile applications built on top of `dkaraush/tinyasr` and `TelegramMessenger/TinyASR`. Phase 1 spike (`specs/2026-12-31-apple-silicon-runtime-spike/research.md`) validated `tinyasr` on Apple Silicon M1 Pro and locked the stack below.

## Core

| Layer | Choice | Rationale |
|---|---|---|
| Inference engine | `dkaraush/tinyasr` (Apache 2.0, Rust 2024, API v10, `#![deny(unsafe_code)]`) | Zero external dependencies, fast ARM/x86/WASM SIMD CPU runtime with streaming + full-context modes, punctuation, timestamps, and Silero VAD. |
| Runtime integration | Vendored source subset in `vendor/tinyasr/` (`Cargo.toml`, `src/`, `include/`, `LICENSE` — ~343 KiB, pinned to `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`) | Upstream publishes 0 GitHub releases and commits ~1.3 GiB of `models/` in git, so a plain submodule is impractical. Vendoring keeps clones fast and builds reproducible. |
| Model source | HuggingFace `TelegramMessenger/TinyASR` (pinned revision `0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`) | 38 compact `.tzf.gz` packs (~29–38 MiB gzipped each, 100 API v10 language/dialect/script codes) + required `silero_vad.onnx.gz` with LFS SHA-256 digests; downloaded on demand via `crates/tinyasr-core/data/model_catalog.json`. |
| App shell | **Tauri v2** (Rust backend + system webview) | Direct Rust crate linkage to `tinyasr` (no C FFI glue), tiny installer, macOS CLT-only builds (no full Xcode needed), and future Android mobile support reusing Rust crates and UI. |
| Web UI | **React 19 + TypeScript 5 + Vite 6 + Tailwind CSS 4** | Mature ecosystem for polished UI, system light/dark themes, animations, drag-and-drop, and first-class RTL/bidi CSS (`dir="auto"`) for Persian alongside English. |
| Audio decoding & resampling | `symphonia 0.5.5` (`wav`, `pcm`, `mp3`, `aac`, `isomp4`, `ogg`, `vorbis`, `flac`) + `rubato 0.16.2` | Pure-Rust local decoding and sinc resampling to mono 16 kHz `f32` without bundling `ffmpeg` (OGG Opus not yet supported by `symphonia 0.5`). |
| Live mic capture | `cpal 0.15.3` | Cross-platform safe-Rust audio input (CoreAudio on macOS, Oboe/AAudio on Android) feeding `tinyasr::Session` off the UI thread. |
| Target platforms | Apple Silicon macOS (shipped) and Android `arm64-v8a` (Phase 6, shared Tauri v2 + React UI); others later | Reuses Rust core and web UI across desktop and mobile where practical. |
| Default git branch | `main` | Locked in root commit (`e16d3ab`). |

## Architecture & Directory Layout

Created incrementally as phases ship (do not scaffold empty platform dirs early):

- `specs/` — Living constitution (`mission.md`, `tech-stack.md`, `roadmap.md`), dated feature specs (`specs/YYYY-MM-DD-<feature-name>/` including optional `research.md`), and optional unscheduled notes in `specs/research/`.
- `vendor/tinyasr/` — Pinned upstream `dkaraush/tinyasr` source subset (`c2e03f26442ab2e4b9e14c3919a85eede2f86d84`, excluding `models/` and `web/`), with `VENDORED.md` update notes.
- `crates/tinyasr-core/` — Shared Rust crate wrapping the pinned model catalog (`data/model_catalog.json`), API v10 single-language validation, settings persistence, atomic download/SHA-256/gunzip/cancel/delete, pure-Rust audio decode/resample (`audio.rs`), warm `ModelCache`, chunked `Transcription` runner (`transcribe.rs`), `cpal` microphone capture (`mic.rs`), and streaming `Session` runner (`live.rs`).
- `scripts/generate_model_catalog.py` — Reproducible generator for `crates/tinyasr-core/data/model_catalog.json` from HuggingFace tree & config metadata.
- `apps/desktop/` — Tauri v2 app (React + TypeScript + Vite frontend in `apps/desktop/src/`, Tauri Rust host in `apps/desktop/src-tauri/`).

## Runtime Contracts (`tinyasr` API v10)

- **Audio format:** Mono `float32`, `16 kHz`, normalized to `[-1, 1]`. Non-WAV inputs must be decoded and resampled locally before inference.
- **Model files:** Runtime expects **uncompressed** `.tzf` / `.tpar` bytes plus `silero_vad.onnx`; the app downloads `.gz` archives on demand and gunzips them locally (prefer `Models::load_file` disk-streaming).
- **Language rule (API v10):** Pass **exactly one** valid language/variant code per recognition (never `NULL`, empty string, or comma-separated list). Use `tinylid_detect` first if auto-detection is enabled.
- **Modes:** `tinyasr::Transcription` (`tinyasr_file_*`) for recorded audio (full-context pass, bounded memory) and `tinyasr::Session` (`tinyasr_session_*`) for live mic streaming (real-time partials + pause re-decoding + Silero VAD/EOU).
- **Threading default (Apple Silicon):** Default to `min(4, hw.perflevel0.physicalcpu)` threads rather than all P-cores; on M1 Pro, 4 threads outperformed 8 threads on short clips (67.2× vs 46.5× RT on `en-ru-uk`) and nearly matched 8 threads on longer Zapformer runs (31.8× vs 34.2× RT on `fa`). Output is byte-identical across thread counts.
- **RTL & multilingual UI:** Treat `dir="auto"` / bidi layout and mixed English/Persian copy/export as core UI requirements from Phase 2 onward.

## Data / Persistence

- No database or backend server.
- Downloaded models and app preferences live in standard per-OS user data/cache directories (e.g., macOS `~/Library/Application Support/...`), never inside the git repo.
- Transcripts stay in memory until the user explicitly copies or exports them (unless persistent history is added in a later phase).

## Testing & Verification

- **Phase 1 baseline (verified 2026-12-31 on M1 Pro, Rust 1.101.0):** `tinyasr` built in 17.90 s (1.1 MiB smoke binary; `libtinyasr.a` 22 MiB in 11.63 s) and accurately transcribed English (`en-ru-uk`, `en-fa`) and Persian (`fa`, `en-fa`) fixtures at 31.8×–79.8× RT (4 threads).
- **App checks (wired in Phase 2):**
  - Rust: `cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check`, `cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings`, `cargo test --workspace`
  - Frontend (`apps/desktop`): `npm run typecheck` (`tsc --noEmit`), `npm run lint` (Biome `1.9.4`), `npm test` (Vitest `3`), `npm run build` (Vite `6`)
  - Desktop build: `npm run tauri build -- --bundles app,dmg` (or dev launch via `npm run tauri dev`)
  - CI: `.github/workflows/ci.yml` (`macos-15` `arm64` checks + `.dmg` artifact; `ubuntu-latest` `android-arm64` job initializing Tauri Android, running `scripts/configure_android.py`, and uploading the debug `arm64-v8a` APK artifact)

## Tooling & Coding Rules

- Keep dependencies minimal and versions pinned via committed lockfiles (`Cargo.lock`, `package-lock.json`).
- Respect `specs/tech-stack.md` exclusions; record any new runtime/UI library decision in the phase spec's `research.md` (or `specs/research/YYYY-MM-DD-<topic>.md` if unscheduled) before updating this file.
- Never commit downloaded models, test recordings with private audio, API keys, or build artifacts.
- Follow Conventional Commits v1.0.0; keep `specs/` updated in the same change whenever architecture or tooling shifts.

## What We Are Not Using

- **Cloud ASR APIs or fallback** — Product promise is 100% on-device inference.
- **Bundled `.tzf.gz` / float32 weights in git or base installers** — Keeps repo and downloads small; models are fetched on demand.
- **Plain `git submodule` for `dkaraush/tinyasr`** — Pulls ~1.3 GiB of committed models from upstream.
- **Training/ML dependencies (PyTorch, `k2`, `icefall`) or bundled `ffmpeg`** — Out of scope / unnecessary with pure-Rust `symphonia`.
- **Language-only SDK packages as standalone targets** — Repo is organized around platform apps/wrappers, not Python/Node bindings.
- **Flutter / Electron / macOS-only SwiftUI for primary app** — Rejected in Phase 1 spike in favor of Tauri v2 + direct Rust linkage.

## Known Gaps / Future Considerations

- Upstream catalog update/refresh notifications (beyond pinned HF revision `0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`) are deferred to Later / Unscheduled.
- Peak RSS (measured via `/usr/bin/time -l` on compiled release binaries, M1 Pro, 4 threads): **89.9 MiB** on `en-fa.tzf` file transcription (6.59 s AAC `.m4a`, 61.6× RT), **142.2 MiB** on `en-fa.tzf` live streaming `Session` (5.57 s, 8.9× RT), and **~243 MiB** on Phase 1 standalone `fa.tzf` Zapformer spike.
- macOS code signing, notarization, and Homebrew formula publishing are deferred; unsigned/ad-hoc `.app` and `.dmg` bundles include `xattr -cr` Gatekeeper instructions in `README.md`. Android SDK/NDK setup is deferred to Phase 6.
- Community GPU/Metal port (`infosave/TinyASR-cmf`) is unverified here; only spike if CPU runtime speed or battery usage falls short.
