# Requirements: Phase 1 — Apple Silicon Runtime & Stack Spike

> **Note:** Created retroactively after the spike ran directly on `main` before the branch/spec gate was enforced. Recorded accurately against the actual M1 Pro spike work and owner-approved decisions so `specs/` stays complete and a fresh agent can trace Phase 1 cleanly.

## Scope

Prove `dkaraush/tinyasr` (API v10) compiles and transcribes accurately on Apple Silicon (M1 Pro) using English and Persian `.tzf.gz` model packs from `TelegramMessenger/TinyASR`, evaluate cross-platform UI stack options, and lock the architecture and tooling baseline in `specs/tech-stack.md`.

### Spike Verification Surface

| Item | Format / Target | Required | Notes |
|---|---|---|---|
| Host hardware & tools | Apple Silicon `arm64` macOS | yes | Recorded M1 Pro (8 P-cores + 2 E-cores, 16 GiB RAM), macOS 27.2.1 |
| Runtime build | `dkaraush/tinyasr` (`rlib` + `staticlib` `--features c-api`) | yes | Pinned to commit `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` |
| Audio inputs | Mono `float32`, `16 kHz`, `[-1, 1]` WAV | yes | English (`say` + `afconvert`) and Persian (Wikimedia Commons `.ogg` + `afconvert`) |
| Language packs | `en-ru-uk.tzf.gz`, `en-fa.tzf.gz`, `fa.tzf.gz`, `silero_vad.onnx.gz` | yes | Downloaded to scratch storage only — never committed |
| Thread sweep | `threads = 1, 4, 8` (`beam = 4`) | yes | Measure load time, decode RTF, output determinism, and peak RSS |
| Stack comparison | Tauri v2 vs Flutter vs Native SwiftUI | yes | Supplemental trade-off note saved in `specs/2026-12-31-apple-silicon-runtime-spike/research.md` |

### Out of Scope

- App scaffolding (`vendor/tinyasr/`, `crates/`, `apps/desktop/`) — deferred to **Phase 2**
- On-demand model downloader UI and local cache manager — deferred to **Phase 2**
- Global `rustup`/`cargo` installation on the owner's machine — deferred until before Phase 2 implementation
- Non-WAV cross-platform decoder integration (`symphonia` + `rubato`) — deferred to **Phase 3**
- Live microphone streaming (`cpal` + `tinyasr::Session`) — deferred to **Phase 4**
- CI workflows, frontend lint/test packages, signing, notarization, and Android SDK setup — deferred to **Phases 2, 5, and 6**

## Decisions

- **Tauri v2** as the app shell — direct Rust crate linkage to `tinyasr` (zero C FFI glue, `#![deny(unsafe_code)]`), works on macOS with Command Line Tools only (no full Xcode required), small bundle, and reuses Rust crates/UI on Android later.
- **React + TypeScript + Vite** for the web frontend — mature ecosystem for polished UI ergonomics, drag-and-drop, animations, and native `dir="auto"` RTL/bidi support for Persian alongside English.
- **Vendor `dkaraush/tinyasr` source subset in `vendor/tinyasr/`** (`Cargo.toml`, `src/`, `include/`, `LICENSE`, ~343 KiB pinned to SHA `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`) — upstream publishes 0 GitHub releases and commits ~1.3 GiB of `models/` in git, so a plain `git submodule` is impractical.
- **`symphonia` + `rubato` + `cpal`** for the cross-platform Rust audio pipeline — avoids bundling `ffmpeg` and shares code between macOS and Android.
- **Default Apple Silicon thread count: `min(4, hw.perflevel0.physicalcpu)`** — 4 threads beat 8 threads on short clips (`en-ru-uk`: 67.2× vs 46.5× RT) and nearly matched 8 threads on longer Zapformer audio (`fa`: 31.8× vs 34.2× RT) with identical outputs.
- **Default git branch: `main`** — established at root commit `e16d3ab`.
- **Owner preferred languages: English and Persian** — smoke-test both (`en-ru-uk`, `en-fa`, `fa`) and treat RTL/`dir="auto"` support as a first-class UI requirement.

## Context

- Constitution: `specs/mission.md`, `specs/tech-stack.md`, `specs/roadmap.md`.
- Supplemental spike note: `specs/2026-12-31-apple-silicon-runtime-spike/research.md` (raw benchmark table, transcripts, upstream caveats, and UI comparison).
- Upstream repos: `dkaraush/tinyasr` (Apache 2.0, API v10) and `TelegramMessenger/TinyASR` (Apache 2.0).
- All spike downloads, isolated Rust toolchain (`1.101.0`), audio fixtures, and compiled artifacts stayed strictly in scratch storage outside this git repository.
