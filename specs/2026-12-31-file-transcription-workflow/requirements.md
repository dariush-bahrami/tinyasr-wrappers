# Requirements: File Transcription Workflow

## Scope

Enable users on Apple Silicon macOS to drag-and-drop or pick a single local audio file (**WAV, MP3, M4A, AAC, OGG, FLAC**), decode and resample it locally to **mono 16 kHz `f32`** via `symphonia` + `rubato`, transcribe it off the UI thread with the vendored `tinyasr::Transcription` engine (using the active cached model pack + exact API v10 single language code), view progress/cancel controls, and copy or export the transcript as `.txt` with an optional segment timestamp toggle.

The **Transcribe** tab becomes the default landing screen when at least one ASR pack is installed (otherwise opens on **Models**).

### Core Audio & Transcription Contract (`crates/tinyasr-core`)

| Component / Function | Input / Output | Notes |
|---|---|---|
| `audio::decode_to_mono_16k(path)` | `Path` → `DecodedAudio { samples: Vec<f32>, duration_secs: f32, source_sample_rate: u32, source_channels: usize }` | Pure Rust `symphonia` decode + channel average to mono + `rubato` resample to `16_000 Hz` `f32` clamped to `[-1.0, 1.0]`. Supports WAV, MP3, M4A, AAC, OGG (Vorbis), FLAC. Fails with clear `CoreError::AudioDecode` on unsupported/corrupt/empty audio. |
| `transcribe::ModelCache` | Stores one loaded `Arc<tinyasr::Models>` keyed by `(pack_id, asr_path, vad_path, threads)` | Keeps the active model warm in memory between files; automatically reloads if the user changes pack, models dir, or thread count (or unloads if the active pack is deleted). |
| `transcribe::transcribe_samples(...)` | `(models, lang_code, samples, duration_secs, cancel_token, on_progress)` → `TranscriptResult` | Runs `tinyasr::Transcription::new(&models, lang_code, DEFAULT_BEAM)`, pushes PCM chunks (~2 s slices so cancellation is responsive), calls `finish()`, collects finalized `Vec<Word>` pieces from `Transcription`'s iterator, formats text respecting `Word::join`, groups words into timestamped `TranscriptSegment { start, end, text }`, and returns elapsed time + realtime factor (`duration / elapsed`). |
| `TranscriptWord` / `TranscriptSegment` | `{ text, start, end, join }` / `{ start, end, text }` | Times in seconds from start of audio. Formatted plain text respects `Word::join` (no spurious spaces for CJK/Khmer). |
| `TranscriptResult` | `{ file_path, file_name, pack_id, lang_code, text, segments, duration_secs, elapsed_secs, realtime_factor, created_at_ms }` | Returned on completion; stays in memory only (never auto-saved to disk or sent externally). |

### Tauri Command & Event Surface (`apps/desktop/src-tauri`)

| Command / Event | Direction | Behavior |
|---|---|---|
| `transcribe_file(file_path)` | invoke | Validates active installed pack + API v10 single language code + `silero_vad.onnx`, rejects if another transcription is already running, spawns background task (`spawn_blocking` for decode + inference), returns immediately. |
| `cancel_transcription()` | invoke | Signals cancellation token for the active job; cleans up cleanly and emits `cancelled` stage. |
| `transcription-progress` | event | Emits `{ stage, progress, position_secs, duration_secs, file_name, message?, result? }` where `stage` is `decoding` \| `loading_model` \| `transcribing` \| `completed` \| `cancelled` \| `error`. |
| `save_transcript_txt(default_filename, content)` | invoke (or frontend `plugin-dialog` `save` + Rust write) | Opens native Save dialog via `@tauri-apps/plugin-dialog` and writes UTF-8 `.txt` file via Rust `write_text_file(path, content)` (restricted to user-chosen absolute path). |

### Out of Scope

- Multi-file batch queue (one file at a time in Phase 3).
- `.srt`, `.vtt`, or JSON subtitle exports (Later / Unscheduled).
- Live microphone capture and `tinyasr::Session` streaming (Phase 4).
- Context biasing UI (`set_context` / `set_context_phrases`), `tinylid` auto-LID, or `tinypar` paragraphing (Later / Unscheduled).
- Persistent transcript history database (transcripts remain in memory until copied or exported).
- Extra desktop polish, keyboard shortcuts, and signed release packaging (Phase 5).

## Decisions

- **Pure-Rust `symphonia` + `rubato` audio pipeline** — Locked in `specs/tech-stack.md`; zero `ffmpeg` dependency and reusable on Android in Phase 6. Enable `symphonia` features for `wav`, `pcm`, `mp3`, `aac`, `isomp4` (M4A), `ogg`, `vorbis`, and `flac` (plus `opt-simd` if clean with no extra deps).
- **One file at a time with optional segment timestamp toggle** — Owner approved keeping the UI focused on single-file workflows, displaying clean readable text by default with a toggle to show `[MM:SS]` segment timestamps.
- **Warm in-memory `ModelCache` (single active model)** — Owner approved caching the active loaded model between files to avoid ~115–160 ms reload overhead; cache invalidates automatically when switching pack, changing `models_dir`, changing `threads`, or deleting the active pack.
- **Copy + Save `.txt` only** — Owner approved keeping `.srt`/`.vtt` deferred; **Save `.txt`** exports plain text or timestamped text matching the active toggle.
- **Landing tab rule** — Open on **Transcribe** when at least one ASR pack is installed; open on **Models** when none are installed (first-run guidance).
- **Chunked `push()` for responsive cancellation & progress** — Feed decoded mono 16 kHz audio into `Transcription` in bounded slices (checking cancellation between chunks and reporting `position() / duration()` progress) rather than blocking in one huge call.
- **Native Tauri drag-and-drop (`onDragDropEvent`)** — Uses OS file paths directly without copying audio bytes across IPC; pairs with `@tauri-apps/plugin-dialog` `open()` file picker.
- **RTL/bidi & `Word::join` formatting** — Transcript surface applies `dir="auto"` so Persian (`فارسی`) renders cleanly RTL alongside English, and text assembly honors `Word::join` from `tinyasr`.

## Context

- See `specs/mission.md`, `specs/tech-stack.md`, `specs/2026-12-31-apple-silicon-runtime-spike/research.md`, and `specs/2026-12-31-app-shell-model-manager/`.
- **Verified `tinyasr` Rust API:**
  - `tinyasr::Models::load_file(asr, vad)` + `set_threads(threads)`
  - `tinyasr::Transcription::new(&models, lang, tinyasr::DEFAULT_BEAM)`
  - `push(&[f32])`, `finish()`, `duration() -> f32`, `position() -> f32`, `Iterator<Item = Vec<Word>>`
  - `Word { text, start, end, join }` (`Event` is used by streaming `Session` in Phase 4)
- **Note on OGG Opus vs Vorbis:** `symphonia` 0.5 supports OGG Vorbis natively (Telegram voice notes often use `.ogg`/Opus; document clearly in error message if an Opus stream is unsupported by `symphonia` 0.5, or add a small pure-Rust check during implementation so users get an honest message instead of a panic).
- **Existing patterns to mirror:** Error enum `CoreError` in `crates/tinyasr-core/src/lib.rs`, atomic temp writes via `tempfile::NamedTempFile`, Tauri event pattern (`model-download-progress`), Biome formatting, strict TypeScript, Tailwind v4 system light/dark tokens.
