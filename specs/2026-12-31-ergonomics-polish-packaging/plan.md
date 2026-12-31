# Plan: Ergonomics, Polish & Open-Source Packaging

Tasks are globally numbered across 4 sequential groups. Each group leaves the repository compiling and follows `requirements.md` and `specs/tech-stack.md`.

## Group 1: Desktop Ergonomics & State Polish (`apps/desktop`)

1. Add `open_models_folder` Tauri command in `apps/desktop/src-tauri/src/commands.rs` (registered in `apps/desktop/src-tauri/src/lib.rs`) using `std::process::Command` (`open` on macOS, `xdg-open` on Linux, `explorer` on Windows) with no new crate dependencies; expose `openModelsFolder()` in `apps/desktop/src/lib/api.ts`.
2. Update `apps/desktop/src/views/ModelsView.tsx`:
   - Add inline two-step delete confirmation (`Delete` → `Confirm` / `Cancel`) so accidental clicks cannot delete cached packs.
   - Add a **Retry** button inside error alerts alongside dismiss (`X`).
   - Disable **Delete** / **Activate** cleanly (with clear tooltip) when an active transcription or recording is running (`isJobActive` prop).
3. Update `apps/desktop/src/views/SettingsView.tsx`:
   - Add **Open Folder** button next to **Choose Folder** wired to `onOpenModelsDir`.
   - Make the error banner dismissible (`onDismissError`) and disable storage/thread edits cleanly while a transcription/recording is active (`isJobActive` prop).
4. Update `apps/desktop/src/components/Sidebar.tsx` and `apps/desktop/src/App.tsx`:
   - Show a clean initial loading state while `getAppState` / `listModels` resolve on startup.
   - Show a subtle pulsing status dot on **Transcribe** in `Sidebar.tsx` when `txProgress` or `liveEvent` is active.
   - Wire `openModelsFolder`, `isJobActive`, and dismissible `settingsError` (and do **not** add any keyboard shortcuts).

## Group 2: Tauri Bundle Metadata & GitHub Actions CI

5. Update `apps/desktop/src-tauri/tauri.conf.json`:
   - Set `bundle.targets` to `["app", "dmg"]`.
   - Add `bundle.category` (`"Productivity"`), `bundle.shortDescription`, `bundle.longDescription`, and `bundle.copyright`.
   - Verify `apps/desktop/src-tauri/Info.plist` (`NSMicrophoneUsageDescription`) remains merged into the built bundle.
6. Create `.github/workflows/ci.yml` running on `push` / `pull_request` to `main` on `macos-14` (`arm64`):
   - Rust `fmt --check`, `clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings`, `cargo test --workspace`.
   - Node 22 + `npm ci` in `apps/desktop`: `npm run typecheck`, `npm run lint`, `npm test`, `npm run build`.
   - Build unsigned `.app` bundle via `npm run tauri build -- --bundles app` to verify packaging compiles end-to-end.

## Group 3: Performance/RAM Sanity Check & User-Facing `README.md`

7. Run an Apple Silicon performance & peak RSS sanity benchmark using `/usr/bin/time -l` on the existing release opt-in e2e binaries (`transcribe_tests` file transcription + `live_tests` streaming `Session`) with cached `en-fa.tzf` + `silero_vad.onnx`; record real elapsed time, RT factor, and peak RSS.
8. Add a reproducible Markdown table check/snippet (reading `crates/tinyasr-core/data/model_catalog.json`) and expand `README.md` with:
   - What TinyASR is and privacy guarantee (100% on-device, zero telemetry/cloud calls).
   - Install instructions for Apple Silicon macOS (`.dmg` + Gatekeeper `xattr -cr` note + building from source).
   - Model storage path and custom folder option.
   - Complete supported packs & languages table (38 packs, 100 API v10 codes).
   - Measured M1 Pro performance & peak RSS numbers.
   - Known limits (`OGG Opus` unsupported by `symphonia 0.5`, unsigned/ad-hoc build until notarization) and verification commands.

## Group 4: Tests, Release `.app` + `.dmg` Build & Docs Sync

9. Expand `apps/desktop/src/test/app.test.tsx`:
   - Inline delete confirmation (`Delete` shows `Confirm`/`Cancel`; `Cancel` does not delete; `Confirm` calls `onDelete(packId)`).
   - `ModelsView` **Retry** button in error banner calls `onDownload(packId)` and disabled actions when `isJobActive` is true.
   - `SettingsView` **Open Folder** button calls `onOpenModelsDir`, error dismiss button works, and controls disable when `isJobActive` is true.
   - `Sidebar` renders pulsing activity indicator when `isJobActive` is true.
10. Run all Rust & frontend checks, build `TinyASR.app` and `TinyASR_0.1.0_aarch64.dmg` (`npm run tauri build -- --bundles app,dmg`), verify `NSMicrophoneUsageDescription` in `TinyASR.app/Contents/Info.plist`, verify bundle/DMG sizes and ad-hoc code integrity (`codesign --verify --deep` note), sync `specs/tech-stack.md` (with CI + peak RSS update), and relaunch `TinyASR.app` for owner check.
