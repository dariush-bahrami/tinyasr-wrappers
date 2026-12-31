# Roadmap

Phases are intentionally small — each should be shippable and reviewable in one focused session.

---

## Phase 1: Apple Silicon Runtime & Stack Spike

**Goal:** Prove `dkaraush/tinyasr` inference on Apple Silicon and lock the UI/test stack in `specs/tech-stack.md`.

- [x] Document cross-platform UI options (e.g., Tauri, Flutter, native SwiftUI fallback) and `tinyasr` linking approach in `specs/2026-12-31-apple-silicon-runtime-spike/research.md`
- [x] Build `dkaraush/tinyasr` on Apple Silicon and run a reproducible smoke transcription on a sample audio file with a downloaded `.tzf.gz` pack
- [x] Choose and record the UI framework, repo directory layout, audio decoding approach, lint/test/build commands, and default branch decision in `specs/tech-stack.md`

---

## Phase 2: App Shell & On-Demand Model Manager (Complete)

**Goal:** Launch an installable dev build of the Apple Silicon app that downloads, caches, and selects TinyASR models on demand.

- [x] Scaffold the app shell with clean navigation and macOS-friendly window ergonomics
- [x] Implement on-demand download, gunzip, local caching, progress/cancel, and deletion of `.tzf.gz` packs from `TelegramMessenger/TinyASR`
- [x] Provide a model and exact single-language variant picker (enforcing API v10 single-code rule) with clear installed/available states

---

## Phase 3: File Transcription Workflow (Complete)

**Goal:** Drop or pick an audio file and get a clean, copyable/exportable on-device transcript.

- [x] Support drag-and-drop and file picker for common audio formats, decoding and resampling to mono 16 kHz float32 locally
- [x] Run `tinyasr_file_*` off the UI thread with progress indicator, cancellation, and error handling
- [x] Display formatted transcript output with one-click copy and `.txt` export

---

## Phase 4: Live Mic Recording & Streaming (Complete)

**Goal:** Record from the microphone and see real-time streaming transcripts with pause re-decoding.

- [x] Handle macOS microphone permission prompt, device selection/default input, and denied-permission guidance
- [x] Capture and resample live audio to mono 16 kHz float32 and stream into `tinyasr_session_*`
- [x] Render live partials cleanly alongside finalized text, with smooth start/stop, copy, and export controls

---

## Phase 5: Ergonomics, Polish & Open-Source Packaging (Complete)

**Goal:** Make the Apple Silicon app feel finished and easy for anyone to install and use.

- [x] Polish empty/error/loading states and visual hierarchy for daily use (keyboard shortcuts explicitly skipped per owner preference)
- [x] Add automated verification checks, performance/RAM sanity check, and user-facing `README.md` (install, model storage, supported languages, privacy note)
- [x] Package a reproducible Apple Silicon release build (unsigned/ad-hoc documented until signing/notarization is configured)

---

## Phase 6: Android Wrapper (Complete — real-device test deferred)

**Goal:** Bring the same on-device, on-demand TinyASR workflow to Android devices.

- [x] Decide UI reuse vs. native Android UI based on the Apple Silicon outcome and update `specs/tech-stack.md`
- [x] Integrate `dkaraush/tinyasr` ARM/NEON builds with on-demand `.tzf.gz` model management
- [x] Ship file transcription and live microphone capture tailored for mobile ergonomics (APK built and verified in CI; real-device test deferred per owner preference)

---

## Later (Unscheduled)

- Optional auto language detection via `tinylid.bin.gz` and paragraphing via `tinypar.tpar.gz`
- Subtitle/timestamp exports (`.srt`, `.vtt`, JSON with word timestamps)
- Context biasing UI (`title`, `description`, `caption`, `score`) for domain terms and names
- GPU/Metal backend comparison (e.g., `infosave/TinyASR-cmf`) if CPU performance or battery needs improvement
- Additional platforms: Linux, Windows, iOS, and Web/WASM
- Signed/notarized releases and in-app update checks
