# Plan: Live Mic Recording & Streaming

Tasks are globally numbered across 5 sequential implementation groups. Each group leaves the repository compiling and follows `requirements.md` and `specs/tech-stack.md`.

## Group 1: Core Streaming Resampler & Live Session State (`crates/tinyasr-core`)

1. Add `cpal = "0.15"` (or latest compatible 0.15.x pinned in `Cargo.lock`) to `crates/tinyasr-core/Cargo.toml` and add `CoreError::Microphone(String)` and `CoreError::LiveSessionInProgress` (or reuse `TranscriptionInProgress`) in `crates/tinyasr-core/src/lib.rs`.
2. Reuse/export word-formatting and segment-building helpers (`format_words`, `build_segments`, `now_ms`) from `crates/tinyasr-core/src/transcribe.rs` as `pub(crate)` so `live.rs` produces identical `Word::join`-aware text and timestamped segments.
3. Implement `crates/tinyasr-core/src/live.rs`:
   - `LiveStage` (`loading_model`, `listening`, `finalizing`, `completed`, `error`), `LiveTranscriptEvent`, and `LiveTranscriptState` (accumulating `Event::Commit`, `Event::Replace`, and `Event::Partial { open, tail }`, exposing `committed_text()`, `partial_text()`, and `into_result(...)`).
   - `run_live_session(...)` driving `tinyasr::Session::new(&models, lang_code, Options::default())`, draining incoming 16 kHz mono PCM chunks, emitting throttled `LiveTranscriptEvent` updates (including RMS level and duration), detecting sustained all-zero silence (`>= 3.0 s` warning flag or hint), calling `session.finish()` on stop, and returning `TranscriptResult`.

## Group 2: Cross-Platform Safe-Rust Mic Capture (`crates/tinyasr-core`)

4. Implement `crates/tinyasr-core/src/mic.rs` (`#![deny(unsafe_code)]` compliant):
   - `AudioInputDevice { id: String, name: String, is_default: bool }` and `list_input_devices()` using `cpal::default_host()`.
   - `ChunkResampler` converting arbitrary channel count and sample rate to mono `16_000 Hz` `f32` clamped to `[-1.0, 1.0]` using `rubato` (or clean linear fallback when `source_rate == 16_000`, avoiding unnecessary resampling overhead) plus `rms_level(&[f32]) -> f32`.
   - `MicStreamHandle` (Send-safe wrapper holding a stop flag and join handle to a dedicated capture thread so `cpal::Stream`, which is `!Send` on some platforms, stays confined to its thread and drops cleanly on Stop/Drop).
   - `start_mic_capture(device_id, sample_tx, error_tx)` handling `f32`, `i16`, and `u16` sample formats via `cpal::SampleFormat`, pushing non-blocking chunks to the bounded channel, and reporting stream/permission errors clearly.
5. Export `pub mod live;` and `pub mod mic;` from `crates/tinyasr-core/src/lib.rs`.

## Group 3: Tauri v2 Permissions, Commands & Event Stream (`apps/desktop/src-tauri`)

6. Create `apps/desktop/src-tauri/Info.plist` with `NSMicrophoneUsageDescription` explaining on-device local transcription and confirm `tauri build` merges it into `TinyASR.app/Contents/Info.plist`.
7. Add live mic commands and state in `apps/desktop/src-tauri/src/commands.rs` (and register in `apps/desktop/src-tauri/src/lib.rs`):
   - `list_input_devices`
   - `start_live_transcription(device_id: Option<String>)` (validates active pack + API v10 single language code + `silero_vad.onnx`, shares `active_transcription` mutex with `transcribe_file`, loads/reuses `ModelCache`, starts `mic::start_mic_capture` + `spawn_blocking` `live::run_live_session`, emits `live-transcription-event`)
   - `stop_live_transcription()` (stops capture handle so hardware mic releases immediately, signals session finish, returns cleanly)
   - Track active `MicStreamHandle` inside `AppState` and drop cleanly on stop/app exit.

## Group 4: Frontend Live Mic UI & State (`apps/desktop/src`)

8. Update `apps/desktop/src/lib/types.ts`, `apps/desktop/src/lib/format.ts`, and `apps/desktop/src/lib/api.ts` with `AudioInputDevice`, `LiveStage`, `LiveTranscriptEvent`, `listInputDevices()`, `startLiveTranscription(deviceId?)`, `stopLiveTranscription()`, and `onLiveTranscriptionEvent()`.
9. Update `apps/desktop/src/App.tsx`:
   - Fetch input devices when entering **Transcribe** (or on refresh click) and default to the system default device.
   - Subscribe to `live-transcription-event`, keeping live state (`liveEvent`, `liveError`, `isListening`, `isFinalizing`) cleanly separated from file progress while transitioning into `txResult` on `completed` so **Timestamps**, **Copy**, and **Save `.txt`** work identically.
   - Wire `startLiveTranscription`, `stopLiveTranscription`, and disable switching active model/settings while recording.
10. Update `apps/desktop/src/views/TranscribeView.tsx`:
    - Add `File | Microphone` segmented switch in the idle card (and keep it reachable after clearing a result).
    - Add microphone idle panel: device dropdown + refresh button + **Start Recording** button.
    - Add active listening panel: pulsing red indicator, elapsed timer (`MM:SS`), smooth level meter bar, device name, `dir="auto"` live transcript showing solid `committed_text` + dimmed/italic `partial_text`, and prominent **Stop** button.
    - Add finalizing indicator and permission/no-signal notice mentioning **System Settings → Privacy & Security → Microphone → TinyASR**.

## Group 5: Tests, Verification, Docs Sync & Release App Check

11. Add Rust unit tests in `crates/tinyasr-core/tests/live_tests.rs`:
    - `LiveTranscriptState` handling `Event::Commit`, `Event::Replace`, `Event::Partial { open, tail }`, `Word::join` (no spurious space for joined pieces), empty session finalize, and `TranscriptResult` segment building.
    - `ChunkResampler` converting stereo 48 kHz and mono 44.1 kHz sine waves to 16 kHz mono clamped to `[-1.0, 1.0]`, exact passthrough at 16 kHz, and `rms_level` bounds on silence vs loud tone.
    - `live::run_live_session` opt-in (`#[ignore]`) end-to-end check feeding a decoded `.wav`/`.m4a` sample in real-time-like chunks against cached `en-fa.tzf` + `silero_vad.onnx` and asserting non-empty committed transcript + `realtime_factor > 0`.
12. Add Vitest tests in `apps/desktop/src/test/app.test.tsx`:
    - Switching `File | Microphone` mode, selecting an input device, and calling `onStartLive(deviceId)`.
    - Rendering live listening state with level meter, timer, `dir="auto"` committed + dimmed partial text (including Persian), and **Stop** button calling `onStopLive`.
    - Rendering permission/no-signal error notice with dismiss action.
13. Update `specs/tech-stack.md` (pin exact `cpal` version and document `live.rs` / `mic.rs` / `Info.plist`) and `README.md`, run all Rust & frontend checks, rebuild `TinyASR.app`, verify `NSMicrophoneUsageDescription` in `TinyASR.app/Contents/Info.plist`, and relaunch `TinyASR.app` for live mic testing.
