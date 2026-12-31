# tinyasr-wrappers

Platform-focused, 100% on-device speech-to-text apps powered by Telegram's [TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) models and the [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) runtime.

## Status

- **Phase 1 (Complete):** Apple Silicon runtime & stack spike (`specs/2026-12-31-apple-silicon-runtime-spike/research.md`).
- **Phase 2 (Complete):** Tauri v2 desktop app shell (`TinyASR`) and on-demand model manager with SHA-256 verification and exact API v10 single-language selection.
- **Phase 3 (Complete):** Local file transcription (WAV, MP3, M4A, AAC, OGG Vorbis, FLAC) via drag-and-drop or picker with progress, cancellation, optional timestamps, Copy, and `.txt` export.
- **Phase 4 (In Progress):** Live microphone recording and streaming (`cpal` + `tinyasr::Session`) inside **Transcribe** with input device selection, level meter, elapsed timer, live partials, and macOS permission guidance.
- **Upcoming:** Polish & packaging (Phase 5), Android wrapper (Phase 6).

## Local Development (Apple Silicon macOS)

Prerequisites:
- macOS Command Line Tools (`clang`, `swift`)
- Rust stable toolchain (`rustup`, `cargo`, `rustfmt`, `clippy`)
- Node.js + `npm`

```bash
# Install frontend dependencies
cd apps/desktop
npm install

# Run desktop app in development mode
npm run tauri dev

# Build unsigned macOS .app bundle
npm run tauri build -- --bundles app
```

### Verification Commands

```bash
# Rust workspace checks
cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check
cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings
cargo test --workspace

# Frontend checks
cd apps/desktop
npm run typecheck
npm run lint
npm test
npm run build
```

## Model Storage & Privacy

All downloaded models (`.tzf` and `silero_vad.onnx`) are fetched on demand from the pinned HuggingFace `TelegramMessenger/TinyASR` revision, verified via SHA-256 before extraction, and stored locally (macOS default: `~/Library/Application Support/com.tinyasr.desktop/models/`). Audio and model weights are never committed to this repo or uploaded to any cloud service.

## Documentation

- [Mission](specs/mission.md)
- [Tech Stack](specs/tech-stack.md)
- [Roadmap](specs/roadmap.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

## Upstream Credits & License

- Inference engine: [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) (Apache-2.0, vendored source subset in `vendor/tinyasr/`)
- Model weights: [`TelegramMessenger/TinyASR`](https://huggingface.co/TelegramMessenger/TinyASR) (Apache-2.0, downloaded on demand)
- Repository license: [Apache-2.0](LICENSE)
