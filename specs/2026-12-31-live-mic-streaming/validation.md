# Validation: Live Mic Recording & Streaming

## Automated Checks

```bash
# Rust formatting, lints, and workspace tests
cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check
cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings
cargo test --workspace

# Opt-in live session e2e test (requires cached en-fa.tzf + silero_vad.onnx)
cargo test -p tinyasr-core --test live_tests -- --ignored --nocapture

# Frontend checks (from apps/desktop/)
npm run typecheck
npm run lint
npm test
npm run build

# Tauri release bundle & Info.plist verification (from apps/desktop/)
npm run tauri build -- --bundles app
/usr/libexec/PlistBuddy -c "Print :NSMicrophoneUsageDescription" ../../target/release/bundle/macos/TinyASR.app/Contents/Info.plist
```

## Required Automated Assertions

- **`LiveTranscriptState`:**
  - `Event::Commit` appends finalized words to `committed_text()` and clears stale duplicates cleanly.
  - `Event::Replace` replaces all committed words.
  - `Event::Partial { open, tail }` updates `partial_text()` without mutating `committed_text()`.
  - `Word::join == true` suppresses spaces between joined syllables/characters.
  - `into_result(...)` produces non-empty `segments` when words exist, valid `duration_secs` / `elapsed_secs` / `realtime_factor`, and clean empty text on silence.
- **`ChunkResampler` & RMS:**
  - 48 kHz stereo → 16 kHz mono produces expected length ratio (`~1/3` samples), preserves tone frequency envelope, and clamps outputs to `[-1.0, 1.0]`.
  - 16 kHz mono passthrough keeps exact sample count and values.
  - `rms_level` returns `0.0` for silence and bounded `0.0..=1.0` for normal/overdrive audio.
- **Opt-in live `Session` e2e test:**
  - Streaming a spoken English `.m4a` fixture through `live::run_live_session` with cached `en-fa.tzf` + `silero_vad.onnx` emits at least one partial/commit update and finalizes into accurate text matching the spoken content.
- **Frontend Vitest suite:**
  - `File | Microphone` mode switch works cleanly and preserves `File` drop/pick behavior.
  - Device selector reflects `listInputDevices()` output, marks default mic, and passes selected `device_id` to `onStartLive`.
  - Listening view renders timer, level meter, solid committed text, dimmed inline partial text with `dir="auto"` (Persian RTL verified), and **Stop** triggers `onStopLive`.
  - Permission/no-signal error banner renders clearly and can be dismissed.

## Manual Walkthrough Checks

1. Launch rebuilt `TinyASR.app` with an installed pack (`en-fa` active).
2. Switch **Transcribe** to **Microphone**, verify system default mic appears in dropdown (and refresh updates list when toggling Bluetooth/USB mic if available).
3. Click **Start Recording** and verify macOS prompts for microphone permission citing local on-device transcription.
4. Speak a sentence in English (and try a short Persian sentence with `fa` selected):
   - Confirm the level meter reacts smoothly to voice volume and timer increments.
   - Confirm live partial words appear dimmed/italic and solidify on pause/end-of-turn.
   - Click **Stop** and verify the finalized transcript opens in the standard result view with **Timestamps**, **Copy**, and **Save `.txt`** working cleanly.
5. Verify **File** mode still drags/picks and transcribes an audio file cleanly right after a live mic session (confirming the warm `ModelCache` is reused and mic hardware was released — orange macOS mic indicator turns off after **Stop**).
6. Test denied permission (toggle TinyASR off in **System Settings → Privacy & Security → Microphone**) or mute/zero input: verify a clear actionable message appears without crashing or freezing.
7. Verify light and dark modes in `TranscribeView` (`File | Microphone` switch, level meter, dimmed partial contrast, RTL Persian text).

## Not Required

- Saving raw mic audio files to disk.
- Automated hardware microphone capture in CI (covered manually; resampler + `LiveTranscriptState` + `run_live_session` are tested deterministically in Rust).
- Global keyboard shortcuts, menu-bar icon, or background dictation outside the app window (Phase 5).
- macOS code signing, notarization, or DMG packaging (Phase 5).
- Android microphone permissions / `Oboe` testing (Phase 6).

## Definition of Done

- All automated checks above pass with 0 workspace Clippy warnings and 0 Biome/TypeScript errors.
- `TinyASR.app/Contents/Info.plist` contains `NSMicrophoneUsageDescription`.
- Opt-in live `Session` e2e test succeeds with cached `en-fa.tzf` + `silero_vad.onnx`.
- `TinyASR.app` builds cleanly and relaunches for owner walkthrough.
- `specs/tech-stack.md` and `README.md` reflect the pinned `cpal` version and live mic workflow.
