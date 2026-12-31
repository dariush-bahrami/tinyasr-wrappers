# Plan: Android Wrapper

Tasks are globally numbered across 4 sequential groups. Do not start any group until specs are reviewed and committed on `phase-6-android-wrapper`.

## Group 1 — Android Build Strategy Pivot (Local Download → GitHub Actions)

1. *(Pivoted per owner approval)* Cancel slow local Homebrew Android SDK/NDK download (`ghcr.io` ~150 KB/s, `dl.google.com` ~36 KB/s).
2. Add an `android-arm64` job to `.github/workflows/ci.yml` (`ubuntu-latest`, JDK 17 `temurin`, `android-actions/setup-android@v3`, NDK 28, Rust `aarch64-linux-android`) that builds, inspects (`unzip`, `aapt2`), and uploads the debug `arm64-v8a` APK artifact.

## Group 2 — Reproducible Android Bridge & Platform Polish

3. Update `apps/desktop/src-tauri/tauri.conf.json` CSP for Android `https://tauri.localhost`.
4. Add `scripts/configure_android.py` (invoked after `npx tauri android init --ci`) to idempotently:
   - Patch `AndroidManifest.xml` (`INTERNET`, `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS`, optional mic `<uses-feature>`).
   - Write `TinyAsrBridge.kt` (runtime `RECORD_AUDIO` request, streaming `content://` copy into `cacheDir`, safe temp cleanup, `ContentResolver.openOutputStream(uri, "wt")` writer).
   - Patch `MainActivity.kt` (`onWebViewCreate` binding `window.TinyAsrAndroid` + `onRequestPermissionsResult`).
5. Update `crates/tinyasr-core/src/mic.rs` with `cfg(target_os = "android")` permission hints, add `platform` to `AppStateSnapshot` in `apps/desktop/src-tauri/src/commands.rs`, and guard `open_models_folder` on Android.
6. Test `scripts/configure_android.py` idempotency locally against synthetic `AndroidManifest.xml` and `MainActivity.kt` fixtures.

## Group 3 — Mobile-Responsive Shared UI & Tests

10. Add `viewport-fit=cover` in `apps/desktop/index.html` and add `platform` to `apps/desktop/src/lib/types.ts` (with safe fallback default in mocks/tests).
11. Update `apps/desktop/src/components/Sidebar.tsx` and `apps/desktop/src/App.tsx` so viewports below `md` render a bottom tab bar with safe-area padding, active-job pulsing dot, and installed count badge while keeping the desktop left sidebar unchanged at `>= md`.
12. Make `TranscribeView.tsx`, `ModelsView.tsx`, and `SettingsView.tsx` responsive for phone widths and platform-aware when `platform === "android"` (hide **Choose Folder** / **Open Folder** on Android, device-neutral copy, Android mic permission guidance, clean touch targets, no drag-and-drop framing on Android, no keyboard shortcuts).
13. Update `apps/desktop/src/lib/api.ts` to support Android `content://` URIs in `pickAudioFile()` / `saveTranscriptTxt()` (preserving original display name and requesting mic permission cleanly before live capture).
14. Add Vitest tests in `apps/desktop/src/test/app.test.tsx` covering Android platform mode (hidden folder buttons, Android copy/guidance, bottom-nav rendering/badges) alongside existing desktop assertions.

## Group 4 — APK Build, Desktop Regression Checks & Docs

15. Run all desktop verification checks (`cargo fmt --check`, `cargo clippy --no-deps -- -D warnings`, `cargo test --workspace`, frontend `typecheck`, `lint`, `test`, `build`).
16. Build the `arm64-v8a` APK via `npm run tauri android build -- --apk --debug --target aarch64`, verify the APK exists, inspect its size/architecture (`libtinyasr_desktop_lib.so` inside `lib/arm64-v8a/`), and check `AndroidManifest.xml` permissions in the built APK (via `aapt2` / `apkanalyzer` if available).
17. Update `specs/tech-stack.md` (Android architecture decision locked to Tauri v2 shared codebase + NDK/SDK details) and `README.md` (Android prerequisites, build command, `adb install` / sideload steps, and verified limitations).
18. Present APK path, verification results, and phone-testing checklist so the user can sideload and test on a real Android device before merging Phase 6 into `main`.
