# Apple Silicon Runtime & Stack Spike

Date: 2026-12-31
Status: Complete — owner approved Tauri v2 + React/TS/Vite + vendored `tinyasr` source subset; locked in `specs/tech-stack.md`

## Machine & Installed Toolchain

- **Hardware:** Apple M1 Pro (`arm64`, 10 cores: **8 performance + 2 efficiency**, 16 GiB RAM), macOS 27.2.1
- **Available:** `git 2.56.1`, `clang 21.0.0`, `swift 6.4.2` (Command Line Tools), `node v26.14.0`, `npm 11.21.3`, `python3 3.9.6`, `brew 7.0.24`, `curl`, `gunzip`, `afconvert`
- **Not installed globally:** `rustc`/`cargo`/`rustup`, `cmake`, `flutter`/`dart`, `ffmpeg`, `pnpm`/`bun`/`deno`, full `Xcode.app`, Android SDK
- Spike built using an isolated `rustup`/`cargo` (`rustc 1.101.0`, `stable-aarch64-apple-darwin`) in scratch storage without modifying shell profiles or `$HOME`.

## Upstream Runtime Findings (`dkaraush/tinyasr`)

- **Pinned commit tested:** `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` (2026-12-29, Apache 2.0)
- **API version:** `10` (single language code per recognition, `Models::load_file`, `Transcription` iterator, `Session` streaming)
- **Dependencies:** Zero external crates (`[dependencies]` is empty), Rust 2024 edition, `#![deny(unsafe_code)]`, `crate-type = ["rlib", "staticlib"]`
- **GitHub Releases:** **0 releases** — no prebuilt binaries are published; building from source with Cargo is required.
- **Major repo caveat:** `dkaraush/tinyasr` commits **~1.3 GiB of `models/` inside git** (78 blobs totaling 1,303.5 MiB). Do **not** add it as a plain `git submodule`.
  - **Recommended integration:** Vendor only the tiny source subset (`Cargo.toml`, `src/`, `include/`, `LICENSE` — ~343 KiB compressed) into `vendor/tinyasr/` pinned to the upstream commit SHA, with a small update script or documented bump process.
  - Note: 1 minor upstream compiler warning (`dead_code` on `LangInfo::code0` in `src/model.rs:1361`).

## Build & Smoke Benchmark Results (M1 Pro)

- **Smoke binary** (`--release`, LTO thin, zero external deps): built in **17.90 s**, size **1.1 MiB**.
- **C API staticlib** (`--release --features c-api`): built in **11.63 s**, `libtinyasr.a` size **22 MiB** (unstripped).
- **Model sizes** (downloaded from `TelegramMessenger/TinyASR` to scratch, never committed):
  - `en-ru-uk.tzf.gz`: 31.85 MiB → 36 MiB unzipped (Zipformer, `["en", "ru", "uk"]`, `chunk_ms=320`)
  - `en-fa.tzf.gz`: 28.72 MiB → 33 MiB unzipped (Zipformer, `["en", "fa"]`, `chunk_ms=320`)
  - `fa.tzf.gz`: 34.16 MiB → 38 MiB unzipped (Zapformer, `["fa"]`, `chunk_ms=320`)
  - `silero_vad.onnx.gz`: 1.85 MiB → 2.1 MiB unzipped (required by `Models::load_file`)
- **Test audio:**
  - English (`en_sample.wav`, 9.44 s, generated via macOS `say -v Samantha` + `afconvert` to mono 16 kHz float32)
  - Persian (`fa_sample.wav`, 21.60 s, Wikimedia Commons `Ehsan Yarshater voice sample.ogg`, converted via `afconvert`, which decoded `.ogg` natively on macOS 27)
- **Peak memory (`fa.tzf`, 4 threads, `/usr/bin/time -l`):** `254,803,968` bytes max RSS (**~243 MiB**), `253,674,120` bytes peak footprint — higher than upstream README's ~100–120 MiB estimate; re-check steady-state memory in Phase 2/5.

| Model | Audio (len) | Lang | Threads | Load (ms) | Decode (s) | Speed | Notes |
|---|---|---|---|---:|---:|---:|---|
| `en-ru-uk.tzf` | EN (9.44 s) | `en` | 1 | 167.6 | 0.281 | 33.5× RT | Identical text across thread counts |
| `en-ru-uk.tzf` | EN (9.44 s) | `en` | 4 | 114.1 | 0.141 | **67.2× RT** | Best short-clip setting |
| `en-ru-uk.tzf` | EN (9.44 s) | `en` | 8 | 115.0 | 0.203 | 46.5× RT | Thread overhead hurt on 9.4 s clip |
| `en-fa.tzf` | EN (9.44 s) | `en` | 4 | 161.3 | 0.118 | **79.8× RT** | Added sentence period accurately |
| `fa.tzf` | FA (21.60 s) | `fa` | 1 | 169.5 | 1.479 | 14.6× RT | Identical text across thread counts |
| `fa.tzf` | FA (21.60 s) | `fa` | 4 | 115.3 | 0.680 | **31.8× RT** | Cleaner spelling, no punctuation |
| `fa.tzf` | FA (21.60 s) | `fa` | 8 | 116.6 | 0.631 | 34.2× RT | Minor gain over 4 threads |
| `en-fa.tzf` | FA (21.60 s) | `fa` | 4 | 108.3 | 0.374 | **57.7× RT** | ~1.8× faster + punctuation, slightly looser spelling |

### Observed Transcripts

- **`en-ru-uk.tzf` (`en`, 1/4/8 threads):** `Hello, this is a local speech recognition test running on Apple Silicon using tiny ASR, it works completely offline with zero cloud dependencies.`
- **`en-fa.tzf` (`en`, 4 threads):** `Hello, this is a local speech recognition test running on Apple Silicon using tiny ASR. It works completely offline with zero cloud dependencies.`
- **`fa.tzf` (`fa`, 1/4/8 threads):** `گنجیشک هفت تا بچه می‌ذاره یکیش بلبل درمیاد و می‌گفتن مادر منم بلبله چون هم خوش هیکل بود و شکیل بود و از هم صدای بسیار خوبی داشت و می‌همی زد`
- **`en-fa.tzf` (`fa`, 4 threads):** `گنجیشک هفت تا بچه می‌ذاره، یکیش بلبل درمیاد و می‌گفتن مادر منو بلبله، چون هم خوش‌یکل بود و شکیل بود و از هم صدای بسیار خوبی داشت و می‌میزه.`

### Practical Recommendations from Spike

1. **Default thread count:** Use `min(4, hw.perflevel0.physicalcpu)` as the initial default rather than all P-cores; 8 threads hurt short-clip latency and barely improved longer Zapformer runs.
2. **Persian / RTL support:** Because owner languages include English and Persian, treat `dir="auto"` / RTL bidi rendering and mixed-script copy/export as first-class UI requirements from Phase 2 onward.
3. **Model UX note:** Offer both `fa` (dedicated Zapformer, cleaner Persian spelling in this sample) and `en-fa` (bilingual Zipformer, ~1.8× faster and punctuated in this sample) plus `en-ru-uk` so users can choose speed/bilingual vs dedicated accuracy.

## Cross-Platform UI Stack Comparison

| Option | TinyASR linking | Apple Silicon ergonomics & setup | Android path (Phase 6) | Trade-offs |
|---|---|---|---|---|
| **Tauri v2 + Rust core + web UI** *(Recommended)* | Direct Rust crate (`tinyasr` `rlib`, zero C FFI, `#![deny(unsafe_code)]`) | Works with **Command Line Tools only** (no full Xcode needed for macOS); small bundle; Node v26 already installed (needs global `rustup`); native CSS `dir="auto"` RTL, drag-and-drop, animations | Tauri v2 supports Android mobile sharing the web UI and Rust crates (requires Android SDK/NDK later) | Uses system WKWebView on macOS rather than native AppKit controls; macOS mic permission plist/entitlements configured in Tauri |
| **Flutter + Rust (`flutter_rust_bridge` / C FFI)** | Extra FFI or codegen bridge to `libtinyasr.a` | Not installed locally (needs Flutter/Dart SDK); strong custom UI & RTL | Very mature Android/iOS story | Extra language (Dart) and bridge complexity when `tinyasr` is already pure Rust |
| **Native SwiftUI (`libtinyasr.a` C API v10)** | C header (`include/tinyasr.h`) | Best native macOS polish and `AVAudioEngine` integration; Swift 6.4 CLT present, though full Xcode.app is not installed | Separate Kotlin/Compose UI required (no UI reuse) | Fast for macOS-only, poor cross-platform reuse |

## Approved Stack

- **App shell:** **Tauri v2** (shared Rust core crates + cross-platform web UI)
- **Web frontend:** **React + TypeScript + Vite** (or Svelte + TypeScript + Vite if preferred)
- **TinyASR integration:** Vendored Apache-2.0 source subset in `vendor/tinyasr/` (pinned to commit `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`, excluding `models/` and `web/`)
- **Audio pipeline (reusable Rust):**
  - File decode: `symphonia` (pure Rust, cross-platform MP3/M4A/AAC/OGG/FLAC/WAV) + `rubato` (resampling to mono 16 kHz float32) — no `ffmpeg` dependency
  - Live mic: `cpal` (CoreAudio on macOS, AAudio/Oboe on Android)
- **Proposed repo layout:**
  - `vendor/tinyasr/` — pinned upstream Rust source (`~343 KiB`)
  - `crates/` — shared Rust crates (e.g., `tinyasr-core` wrapping model download/cache, audio decode, `Transcription`/`Session` workers)
  - `apps/desktop/` — Tauri v2 app (becomes reusable across macOS/Linux/Windows and later mobile entrypoints)
