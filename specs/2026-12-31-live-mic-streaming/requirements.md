# Requirements: Live Mic Recording & Streaming

## Scope

Add real-time microphone recording and streaming speech recognition directly inside the **Transcribe** tab of the Apple Silicon macOS app (`apps/desktop`). Users can switch between **File** and **Microphone** modes inside **Transcribe**, pick an input device (defaulting to the system default microphone), start/stop live capture with a real-time input level meter and elapsed timer, watch finalized sentences render solidly alongside dimmed inline live partials (`Event::Partial { open, tail }`) powered by `tinyasr::Session`, and on **Stop** flush `Session::finish()` into the exact same transcript result view (**Timestamps**, **Copy**, **Save `.txt`**, **New File / Record Again**).

Reuses the existing warm `ModelCache`, API v10 single-language validation, `Word::join`-aware formatting, and `TranscriptResult` contract from Phase 3. File transcription continues to work unchanged and shares mutual exclusion with live recording (only one recognition job runs at a time).

### Core Live Audio & Streaming Contract (`crates/tinyasr-core`)

| Component / Function | Input / Output | Notes |
|---|---|---|
| `mic::list_input_devices()` | `()` → `Result<Vec<AudioInputDevice>, CoreError>` | Enumerates `cpal` input devices as `{ id: String, name: String, is_default: bool }` (stable string name/id). Gracefully reports `CoreError::Microphone` when no input device is available. |
| `mic::ChunkResampler` | `push_interleaved_f32(&[f32]) -> Vec<f32>` (plus `i16`/`u16` conversion helper) | Converts arbitrary hardware channel count and sample rate (e.g., 44.1 / 48 kHz stereo or mono) to mono `16_000 Hz` `f32` clamped to `[-1.0, 1.0]` using `rubato` (fast linear/sinc streaming chunking) with zero allocations on steady-state callback thread. Computes per-chunk RMS level (`0.0..=1.0`). |
| `mic::start_mic_capture(device_id, sample_tx, level_tx, error_tx)` | Starts `cpal` input stream on background capture thread, returns `MicStreamHandle` (dropped on stop) | Never runs inference on the CoreAudio real-time callback thread. Converts samples to `f32`, pushes through a bounded `std::sync::mpsc::sync_channel` (dropping oldest/excess only if completely stalled rather than blocking CoreAudio), and reports stream/permission failures via `error_tx`. |
| `live::LiveTranscriptState` | Consumes `Vec<tinyasr::Event>` → emits `LiveUpdate` | Tracks `committed_words: Vec<TranscriptWord>`, `partial_open: Vec<TranscriptWord>`, `partial_tail: Vec<TranscriptWord>`. Handles `Event::Commit` (append finalized words), `Event::Replace` (replace committed words), `Event::Partial { open, tail }` (replace live unfinalized words), and ignores/logs `Event::Eou`. Formats `committed_text` and `partial_text` respecting `Word::join`. |
| `live::run_live_session(...)` | `(models, pack_id, lang_code, sample_rx, stop_token, on_update)` → `Result<TranscriptResult, CoreError>` | Loads `tinyasr::Session::new(&models, lang_code, Options::default())`, drains queued 16 kHz mono PCM chunks (batching up to ~320 ms / 5120 samples per `push()` or draining immediately when idle), emits `LiveUpdate` whenever events arrive, calls `session.finish()` on stop, and produces a `TranscriptResult` (`file_path: ""`, `file_name: "Live Recording (HH:MM:SS)"`, `segments`, `duration_secs`, `elapsed_secs`, `realtime_factor`, `created_at_ms`). |

### Tauri Command, Event & Permission Contract (`apps/desktop/src-tauri`)

| Item | Direction / Location | Behavior |
|---|---|---|
| `Info.plist` (`NSMicrophoneUsageDescription`) | `apps/desktop/src-tauri/Info.plist` | Merged into `TinyASR.app/Contents/Info.plist` by Tauri so macOS presents the native microphone permission prompt ("TinyASR uses your microphone for local, on-device speech transcription. Audio never leaves your Mac."). |
| `list_input_devices()` | invoke | Returns `Vec<AudioInputDevice>` from `tinyasr_core::mic::list_input_devices()`. |
| `start_live_transcription(device_id: Option<String>)` | invoke | Validates active installed pack + API v10 single language code + `silero_vad.onnx`, rejects if file transcription or live recording is already active (`active_transcription` mutex), opens `cpal` input stream, spawns `spawn_blocking` worker running `Session`, and returns immediately. |
| `stop_live_transcription()` | invoke | Signals stop token, drops `MicStreamHandle` cleanly (releasing the hardware mic immediately), waits for `Session::finish()` on the worker thread, and emits final `completed` event carrying `TranscriptResult`. |
| `live-transcription-event` | event | Emits `{ stage, committed_text, partial_text, level, duration_secs, device_name, message?, result? }` where `stage` is `loading_model` \| `listening` \| `finalizing` \| `completed` \| `error`. |

### UI Contract (`apps/desktop/src/views/TranscribeView.tsx`)

- **Mode switch inside `TranscribeView`:** Clean segmented toggle `File | Microphone` at the top of the idle drop/record card (also accessible when switching back from a result via **New File** / **Record Again**).
- **Microphone idle state:** Shows selected input device dropdown (auto-selects system default; refresh button if user plugs/unplugs a headset) and a primary **Start Recording** button.
- **Listening state:** Shows recording indicator dot, elapsed timer (`MM:SS`), smooth input level meter (`0..1`), device name, live transcript panel (`dir="auto"` for RTL Persian + English) rendering `committed_text` in normal ink + `partial_text` inline in muted/italic ink, and a prominent **Stop** button.
- **Finalizing & Completed state:** Shows brief **Finalizing...** state while `Session::finish()` flushes the last sentence, then lands in the **exact same** result panel as file transcription (**Timestamps**, **Copy**, **Save `.txt`**, **New**).
- **Permission & silence guidance:** Displays a clear, actionable banner when microphone access fails or no audio signal (zero RMS for >3 seconds) is detected, mentioning **System Settings → Privacy & Security → Microphone → TinyASR**.
- **Mutual exclusion & cleanup:** Stopping/closing the window or switching models releases the mic handle cleanly; switching models while listening is disabled or stops cleanly first.

### Out of Scope

- Saving raw recorded audio (`.wav`/`.m4a`) to disk (audio stays in memory only, matching the privacy promise).
- Separate sidebar tab for Live Mic (lives inside **Transcribe** as approved).
- Persistent transcript history database (transcripts remain in memory until copied or exported).
- Auto language detection (`tinylid`), paragraph formatting (`tinypar`), context biasing UI, or `.srt`/`.vtt` exports (Later / Unscheduled).
- Global push-to-talk hotkeys, menu-bar mode, or code-signed/notarized installer packaging (Phase 5).
- Android `Oboe`/`AAudio` permission wiring (Phase 6 — `crates/tinyasr-core/src/mic.rs` keeps capture cross-platform ready).

## Decisions

- **Live Mic inside `TranscribeView` (`File | Microphone`)** — Owner approved keeping one unified workspace with a live level meter and timer rather than duplicating export/transcript controls in a separate sidebar tab.
- **Default system mic + device selector dropdown via `cpal`** — Owner approved `cpal` (already locked in `specs/tech-stack.md`) so users can switch between built-in mic, AirPods, or USB interfaces without leaving the app, while staying 100% safe Rust (`#![deny(unsafe_code)]`).
- **Solid finalized text + dimmed inline partials, flushing into Phase 3 result panel** — Owner approved showing `committed_text` solidly alongside dimmed/italic `partial_text` (`Event::Partial { open, tail }`) and calling `Session::finish()` on Stop to land in the existing **Timestamps / Copy / Save `.txt`** view.
- **Zero inference on the CoreAudio callback thread** — `cpal` callbacks must be lock-free and never block; the callback only converts samples to `f32` and tries to push into a bounded channel to the worker thread, which handles resampling, RMS level calculation, and `tinyasr::Session::push()`.
- **Throttled UI level/event updates** — Level meter updates are throttled (~20–25 Hz) and text events emit only when `Session::push()` returns events (plus ~1 s elapsed timer ticks on the UI or worker) so React never janks.
- **Exact `NSMicrophoneUsageDescription` in `src-tauri/Info.plist`** — Required on macOS so `TinyASR.app` triggers the native permission prompt instead of silently capturing zeros or aborting under TCC.
- **Honest TCC denial handling without ObjC `unsafe`** — Because `crates/tinyasr-core` enforces `#![deny(unsafe_code)]`, we do not call raw Objective-C `AVCaptureDevice` APIs. `cpal` stream creation triggers the macOS prompt; if opening fails or sustained silence (all-zero samples) occurs, the UI surfaces a friendly non-blocking notice pointing to **System Settings → Privacy & Security → Microphone**.
- **Shared mutual exclusion slot** — Reuse `AppState.active_transcription` (or wrap it in an enum tracking File vs Live) so users cannot accidentally run file transcription and live recording simultaneously against the same CPU budget.

## Context

- See `specs/mission.md`, `specs/tech-stack.md`, `specs/roadmap.md`, and `specs/2026-12-31-file-transcription-workflow/`.
- **Verified `tinyasr` API (`vendor/tinyasr/src/session.rs` & `lib.rs`):**
  - `tinyasr::Session::new(models: &Models, lang: &str, opt: Options) -> Result<Session<'_>, String>`
  - `Session::push(&mut self, x: &[f32]) -> Vec<Event>` (accepts any length of 16 kHz mono `f32` in `[-1, 1]`; buffers internally to 40 ms / 640-sample frames)
  - `Session::finish(&mut self) -> Vec<Event>` (flushes pending samples, finalizes open sentence, emits final `Commit` and optional `Replace`)
  - `tinyasr::Event::{ Commit(Vec<Word>), Replace(Vec<Word>), Partial { open: Vec<Word>, tail: Vec<Word> }, Eou { at: f32, p: f32 } }`
  - `tinyasr::Options::default()` (`clock: None` uses `std::time::Instant` on non-wasm targets; `beam: DEFAULT_BEAM (4)`, `low_cpu: false`)
- **Existing patterns to mirror:**
  - `CoreError` enum in `crates/tinyasr-core/src/lib.rs`
  - `format_words` / `build_segments` / `ModelCache` in `crates/tinyasr-core/src/transcribe.rs`
  - `transcription-progress` event pattern & `CancellationToken` lifecycle in `apps/desktop/src-tauri/src/commands.rs`
  - Tailwind v4 theme tokens (`--color-accent`, `--color-success`, `--color-danger`, `--color-ink`, `--color-ink-subtle`), `dir="auto"` RTL/bidi support, Biome formatting, and Vitest component tests in `apps/desktop/src/`.
