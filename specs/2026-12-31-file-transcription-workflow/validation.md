# Validation: File Transcription Workflow

Implementation is complete and ready to merge when all applicable checks below pass.

## Automated Checks

- [x] `cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check` exits `0` with no formatting diffs
- [x] `cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings` exits `0` with no warnings from workspace crates
- [x] `cargo test --workspace` exits `0` (31 `tinyasr` + 2 doctests + 7 `core_tests` + 7 `transcribe_tests` = 47 passed)
- [x] `cd apps/desktop && npm run typecheck` exits `0` with no errors
- [x] `cd apps/desktop && npm run lint` (Biome check) exits `0` with no errors (13 files)
- [x] `cd apps/desktop && npm test` (Vitest) exits `0` (12/12 tests passed)
- [x] `cd apps/desktop && npm run build` (Vite production bundle) exits `0`
- [x] `cd apps/desktop && npm run tauri build -- --bundles app` exits `0` producing `target/release/bundle/macos/TinyASR.app` (10.00 MiB arm64)

### Specific Test Coverage Required

- [x] `decode_to_mono_16k` handles mono 16 kHz WAV accurately, averages stereo 44.1 kHz WAV to mono and resamples to 16 kHz with expected duration and samples clamped to `[-1.0, 1.0]`
- [x] `decode_to_mono_16k` rejects empty/zero-length and corrupt files with `CoreError::AudioDecode`
- [x] `format_words` joins `join: true` tokens without inserting spaces and separates `join: false` tokens cleanly
- [x] `build_segments` groups words into segments with accurate `start`/`end` bounds, splitting on sentence punctuation and long pauses
- [x] `ModelCache` key check invalidates cached model when `pack_id`, `models_dir`, or `threads` change
- [x] Frontend tests verify `formatTimestamp`, `formatTranscriptOutput` (plain vs timestamped), `isSupportedAudioFile`, and all `TranscribeView` states (empty/no-model, ready, transcribing + Cancel, completed with Timestamps toggle & Copy & Persian RTL, error banner)
- [x] End-to-end verification decoded and transcribed a 6.31 s 22.05 kHz AAC `.m4a` via `en-fa.tzf` + `silero_vad.onnx` at **88.3× RT (0.071 s)** with verified warm `ModelCache` hit with downloaded `en-fa.tzf` + `silero_vad.onnx` via `tinyasr-core` (temp dir cleaned afterward)

## Manual Checks

- [ ] App opens on **Models** when no pack is installed, and opens on **Transcribe** once a pack is installed
- [ ] Drag-and-drop an audio file (e.g., `.mp3`, `.m4a`, or `.wav`) onto **Transcribe** and also test **Choose Audio File** picker
- [ ] Verify progress transitions cleanly (`Decoding` → `Loading model` → `Transcribing` → completed) and UI stays responsive
- [ ] Test **Cancel** during a longer file transcription; verify it stops cleanly and resets to ready
- [ ] Verify transcribing a second file with the same model skips reloading (`ModelCache` warm)
- [ ] Test Persian (`fa`) and English (`en`) transcripts render cleanly with `dir="auto"` (RTL for Persian), **Timestamps** toggle works, **Copy** copies matching text, and **Save `.txt`** writes a valid UTF-8 file
- [ ] Verify dropping an unsupported or corrupt file shows a friendly error message without crashing

## Copy / Tone / UX Check

- [ ] Empty, loading, cancelled, and error states are concise, friendly, and jargon-free
- [ ] Supported formats (`WAV, MP3, M4A, AAC, OGG, FLAC`) are clearly listed on the dropzone

## Not Required

- Batch/multi-file queue
- `.srt`, `.vtt`, or JSON export formats (Later / Unscheduled)
- Live microphone capture (Phase 4)
- Context biasing UI, `tinylid`, or `tinypar` (Later / Unscheduled)
- Code signing/notarization (Phase 5)

## Definition of Done

- [ ] All automated checks pass
- [ ] Manual checks verified (or GUI-only checks explicitly listed for owner walkthrough)
- [ ] No committed audio fixtures, downloaded models, `.part` files, or stray debug logs
- [ ] `requirements.md`, `plan.md`, `validation.md`, `specs/tech-stack.md`, and code agree
- [ ] `CHANGELOG.md` updated with `## YYYY-MM-DD` format from branch commits prior to merge
- [ ] Branch is ready to merge cleanly onto `main`
