# Tech Stack

Platform-oriented on-device ASR desktop/mobile applications built on top of `dkaraush/tinyasr` and `TelegramMessenger/TinyASR`. The exact UI framework is intentionally deferred to a short Phase 1 spike so the project favors a cross-platform UI without locking in before verifying Apple Silicon ergonomics and Rust/C integration.

## Core

| Layer | Choice | Rationale |
|---|---|---|
| Inference engine | `dkaraush/tinyasr` (Apache 2.0, Rust 2024, C API `tinyasr.h` / `tinylid.h`, API v10) | Zero-dependency, fast SIMD CPU runtime (`NEON`/`dotprod`/`i8mm` on ARM, `AVX2`/`AVX-512` on x86_64, `SIMD128` on WASM) with streaming + full-context modes, punctuation, timestamps, and VAD. |
| Model source | `TelegramMessenger/TinyASR` (`.tzf.gz` INT4 packs + optional `tinylid.bin.gz`, `tinypar.tpar.gz`, `silero_vad.onnx.gz`) | 38 compact packs (~29–38 MiB gzipped each) covering 75 languages/script variants under Apache 2.0; downloaded on demand. |
| UI framework | **TBD in Phase 1 spike** (prefer cross-platform UI, e.g., Tauri over Rust/web UI vs. Flutter vs. native SwiftUI fallback) | Owner prefers a cross-platform UI if ergonomics, mic capture, and packaging stay strong; no hard restriction. |
| Target platforms | Apple Silicon macOS first; Android next; others later | Matches roadmap priority while leaving room to share UI across desktop/mobile if the spike validates it. |
| Build / test runner | **TBD alongside UI framework in Phase 1** | Will be pinned here as soon as the Phase 1 spike commits the Apple Silicon app stack. |

## Architecture & Directory Layout

Target top-level layout (created incrementally as phases ship; do not scaffold empty platform dirs early):

- `specs/` — Living constitution (`mission.md`, `tech-stack.md`, `roadmap.md`) and dated feature specs (`specs/YYYY-MM-DD-<feature-name>/`).
- `backlog/` — Research spikes and unscheduled trade-off notes (created when Phase 1 spike runs).
- Platform wrapper directories (e.g., `apps/` or `<platform>/`, finalized in Phase 1 based on whether the UI is shared across platforms or split per platform).
- Keep upstream `dkaraush/tinyasr` integration pinned to a specific commit/tag (submodule, vendored release, or Cargo dependency—decided in Phase 1).

## Runtime Contracts (`tinyasr` API v10)

- **Audio format:** Mono `float32`, `16 kHz`, normalized to `[-1, 1]`. Non-WAV inputs must be decoded and resampled locally before inference.
- **Model files:** Runtime expects **uncompressed** `.tzf` / `.tpar` bytes; the app downloads `.gz` archives on demand and gunzips them locally (prefer `tinyasr_load_file` disk-streaming where supported to avoid duplicating model RAM).
- **Language rule (API v10):** Pass **exactly one** valid language/variant code per recognition (never `NULL`, empty string, or comma-separated list). Use `tinylid_detect` first if auto-detection is enabled.
- **Modes:** `tinyasr_file_*` for recorded audio (full-context pass, bounded memory) and `tinyasr_session_*` for live mic streaming (real-time partials + pause re-decoding + Silero VAD/EOU).

## Data / Persistence

- No database or backend server.
- Downloaded models and app preferences live in standard per-OS user data/cache directories (e.g., macOS `~/Library/Application Support/...`), never inside the git repo.
- Transcripts stay in memory until the user explicitly copies or exports them (unless persistent history is added in a later phase).

## Testing & Verification

- **Phase 1 baseline:** Verify `dkaraush/tinyasr` builds cleanly on Apple Silicon and transcribes a known audio fixture with a downloaded `.tzf.gz` pack via exact CLI/automated smoke check.
- **App checks (locked in Phase 1):** Define exact lint, typecheck, unit test, and build commands here once the UI stack is chosen.

## Tooling & Coding Rules

- Keep dependencies minimal and versions pinned via lockfiles committed to git.
- Respect `specs/tech-stack.md` exclusions; record any new runtime/UI library decision in `backlog/` before updating this file.
- Never commit downloaded models, test recordings with private audio, API keys, or build artifacts.
- End git commit messages cleanly; keep `specs/` updated in the same change whenever architecture or tooling shifts.

## What We Are Not Using

- **Cloud ASR APIs or fallback** — Product promise is 100% on-device inference.
- **Bundled `.tzf.gz` / float32 weights in git or base installers** — Keeps repo and downloads small; models are fetched on demand.
- **Training/ML dependencies (PyTorch, `k2`, `icefall`)** — Out of scope; this repo consumes exported inference models only.
- **Language-only SDK packages as standalone targets** — Repo is organized around platform apps/wrappers, not Python/Node bindings.
- **Premature multi-platform abstractions** — Don't build heavy shared frameworks before Apple Silicon works well and Android is actually planned.

## Known Gaps / Future Considerations

- Exact cross-platform UI framework (and whether it also covers Android cleanly) is **open pending Phase 1 spike**.
- Test runner, linter, formatter, and CI workflow are **not yet configured**.
- Audio decoding/resampling library for compressed formats (MP3, M4A, OGG, FLAC, Opus) needs selection before Phase 3.
- Model download integrity verification (SHA-256 / manifest pinning) and upstream version-update handling need specification before Phase 2.
- macOS code signing, notarization, and release packaging (DMG/Homebrew) are deferred to Phase 5.
- Community GPU/Metal port (`infosave/TinyASR-cmf`) is unverified here; only spike if CPU runtime speed or battery usage falls short.
