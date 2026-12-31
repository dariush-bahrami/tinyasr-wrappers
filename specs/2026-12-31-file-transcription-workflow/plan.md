# Plan: File Transcription Workflow

Tasks are grouped by layer and numbered sequentially so each group can be implemented and reviewed independently.

---

## Group 1: Audio Decoding & Resampling (`crates/tinyasr-core/src/audio.rs`)

1. Add `symphonia` (features: `wav`, `pcm`, `mp3`, `aac`, `isomp4`, `ogg`, `vorbis`, `flac`) and `rubato` to `crates/tinyasr-core/Cargo.toml` and define supported extension helper + `CoreError::AudioDecode` / `CoreError::Transcription` / `CoreError::TranscriptionInProgress` / `CoreError::TranscriptionCancelled`.
2. Implement `crates/tinyasr-core/src/audio.rs`:
   - `SUPPORTED_AUDIO_EXTENSIONS` (`wav`, `mp3`, `m4a`, `aac`, `ogg`, `flac`)
   - `decode_to_mono_16k(path: &Path) -> Result<DecodedAudio, CoreError>`:
     - Probe file with `symphonia::default::get_probe()`, pick default audio track, decode all packets into `SampleBuffer<f32>`.
     - Average multi-channel frames to mono; return clear error on empty audio or unsupported codec (e.g., Opus in `.ogg` if unsupported by `symphonia` 0.5).
     - Resample to `tinyasr::SAMPLE_RATE` (`16_000`) via `rubato` (`SincFixedIn` or `FftFixedInOut`) when `source_sample_rate != 16_000`; clamp samples to `[-1.0, 1.0]`.

---

## Group 2: Model Cache & File Transcription Engine (`crates/tinyasr-core/src/transcribe.rs`)

3. Implement `crates/tinyasr-core/src/transcribe.rs`:
   - Serializable types: `TranscriptWord`, `TranscriptSegment`, `TranscriptResult`, `TranscriptionStage`, `TranscriptionProgress`.
   - `format_words(words: &[TranscriptWord]) -> String` respecting `Word::join` (joins without space when `join == true`).
   - `build_segments(words: &[TranscriptWord]) -> Vec<TranscriptSegment>` grouping words into readable segments (breaking on sentence-ending punctuation or pauses > 1.2 s).
   - `ModelCache` holding `Option<CachedModel>` keyed by `(pack_id, asr_path, vad_path, threads)` with `get_or_load(...)` (calling `tinyasr::Models::load_file` + `set_threads`) and `invalidate()` / `invalidate_if_pack(pack_id)`.
   - `transcribe_samples(...)` pushing mono 16 kHz PCM in ~2 s slices, draining finalized `Vec<Word>` pieces from `Transcription`'s iterator, emitting `TranscriptionProgress` updates, checking `CancellationToken` between slices, and returning `TranscriptResult` with `duration_secs`, `elapsed_secs`, and `realtime_factor`.
   - Export `pub mod audio;` and `pub mod transcribe;` from `crates/tinyasr-core/src/lib.rs`.

---

## Group 3: Tauri Commands, Events & Capabilities (`apps/desktop/src-tauri`)

4. Add `model_cache: Arc<tokio::sync::Mutex<ModelCache>>` and `transcription_cancel: Arc<tokio::sync::Mutex<Option<CancellationToken>>>` to `AppState` in `apps/desktop/src-tauri/src/commands.rs`.
   - Invalidate `model_cache` inside `delete_model` (if matching pack) and `update_settings` (if `models_dir` or `threads` changed).
5. Add Tauri commands in `apps/desktop/src-tauri/src/commands.rs` and register them in `src/lib.rs`:
   - `transcribe_file(app, state, file_path)` — validates installed active pack + API v10 single language code + `silero_vad.onnx`, spawns blocking decode + load + transcribe pipeline, emits `transcription-progress` events (`decoding`, `loading_model`, `transcribing`, `completed`, `cancelled`, `error`), ensures cancel token slot is always cleared on exit.
   - `cancel_transcription(state)` — cancels active transcription token if running.
   - `write_transcript_file(path, content)` — atomically writes UTF-8 `.txt` to the user-selected absolute path.
6. Update `apps/desktop/src-tauri/capabilities/default.json` to add `"dialog:allow-save"` (alongside existing `"dialog:allow-open"`).

---

## Group 4: Transcribe UI, Drag-and-Drop, Copy & Export (`apps/desktop/src`)

7. Extend `apps/desktop/src/lib/types.ts`, `apps/desktop/src/lib/api.ts`, and `apps/desktop/src/lib/format.ts`:
   - Add transcript/progress types, `transcribeFile`, `cancelTranscription`, `pickAudioFile`, `saveTranscriptTxt`, `onTranscriptionProgress`, `onFileDrop`.
   - Add `formatTimestamp(secs)` (`MM:SS` or `HH:MM:SS`), `formatDuration(secs)`, `formatTranscriptOutput(result, showTimestamps)`, and `isSupportedAudioFile(path)`.
8. Update `apps/desktop/src/App.tsx`:
   - Land on **Transcribe** on initial load when at least one ASR pack is installed; otherwise land on **Models** (only once on initial bootstrap, never overriding user tab clicks).
   - Wire `transcription-progress` event listener, active transcription state, `handleTranscribeFile`, `handleCancelTranscription`, and clear error/result state on new file.
9. Replace placeholder `apps/desktop/src/views/TranscribeView.tsx` with the full workflow:
   - Compact active model + single-language badge (clickable to jump to **Models**); warning/CTA when no model is installed.
   - Drag-and-drop zone (highlighting on drag hover via Tauri `onDragDropEvent`) + **Choose Audio File** button (`WAV, MP3, M4A, AAC, OGG, FLAC`).
   - Progress card during `decoding` / `loading_model` / `transcribing` with progress bar, `position / duration`, file name, and **Cancel** button.
   - Transcript result panel with `dir="auto"` (clean RTL for Persian + LTR for English), metadata strip (duration, elapsed time, `XX.X× RT`, active model/language), **Timestamps** toggle, one-click **Copy** button (with `"Copied"` feedback), **Save `.txt`** button, and **Clear / New File** action.
   - Friendly error banner with dismiss/retry on decode errors, missing model, or unsupported codec.

---

## Group 5: Tests, Verification & Spec Sync

10. Add Rust tests in `crates/tinyasr-core/tests/transcribe_tests.rs`:
    - Generate synthetic WAV fixtures (mono 16 kHz, stereo 44.1 kHz, silent/empty file, corrupt file) in `tempdir()` via pure Rust (zero committed binary fixtures).
    - Verify `decode_to_mono_16k` outputs mono 16 kHz `f32` within `[-1.0, 1.0]` with expected duration, averages stereo to mono, resamples 44.1 kHz → 16 kHz cleanly, and rejects corrupt/empty files with `CoreError::AudioDecode`.
    - Verify `format_words` respects `join: true` vs `join: false`, and `build_segments` splits on sentence punctuation and long pauses.
    - Verify `ModelCache` invalidates on pack/thread mismatch.
    - Optional real-audio end-to-end test in `#[ignore]` or verified in shell against a temp macOS `say` + `afconvert` sample and downloaded `en-fa.tzf` (cleaned up afterward).
11. Add frontend Vitest tests in `apps/desktop/src/test/app.test.tsx`:
    - `formatTimestamp`, `formatTranscriptOutput` (plain vs timestamped), `isSupportedAudioFile`.
    - `TranscribeView` states: no-model CTA, ready dropzone, transcribing progress + Cancel, completed transcript (Persian RTL + Timestamps toggle + Copy feedback + Save `.txt`), and friendly error banner.
12. Update `specs/tech-stack.md` (`symphonia`/`rubato` locked versions & features) and `README.md`, run all automated checks in `validation.md`, rebuild `TinyASR.app`, run a real end-to-end audio decode + transcription verification against `en-fa.tzf` (English + Persian), and confirm `git status` is clean of fixtures/models/logs.
