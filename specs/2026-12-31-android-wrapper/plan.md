# Plan: Android Wrapper

Tasks are globally numbered across 4 sequential groups. Do not start any group until specs are reviewed and committed on `phase-6-android-wrapper`.

## Group 1 — Android CLI Toolchain & Cross-Compile Sanity

1. Install minimal CLI Android build tools via Homebrew (`openjdk@17`, `android-commandlinetools`), accept SDK licenses, and install `platform-tools`, matching Android SDK platform & `build-tools`, and NDK r28 (`ndk;28.*`) via `sdkmanager`.
2. Add Rust target `aarch64-linux-android` via `rustup target add aarch64-linux-android`.
3. Verify `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`, and cross-compile `cargo check -p tinyasr-core --target aarch64-linux-android` (confirming `tinyasr`, `symphonia`, `rubato`, `reqwest` rustls, and `cpal` / Oboe build cleanly; if `cpal` needs `c++_shared` STL or a specific NDK env var, diagnose and record the exact requirement).

## Group 2 — Tauri v2 Android Init & Native Android Bridge

4. Run `npm run tauri android init` from `apps/desktop/` and inspect the generated `apps/desktop/src-tauri/gen/android/` Gradle project, `AndroidManifest.xml`, and `MainActivity.kt`.
5. Update `apps/desktop/src-tauri/tauri.conf.json` CSP for Android `https://tauri.localhost` (preserving desktop CSP safety) and check `capabilities/default.json` permissions.
6. Update `AndroidManifest.xml` to declare `INTERNET`, `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS`, and optional microphone `<uses-feature android:required="false" />`.
7. Add the minimal Android Kotlin bridge inside the Android app project + Rust `cfg(target_os = "android")` integration in `apps/desktop/src-tauri/src/` for:
   - Runtime `RECORD_AUDIO` permission check and prompt (awaiting user result before `start_live_transcription` opens `cpal`).
   - Streaming `content://` audio URI copy into `cacheDir` (returning `(temp_path, display_name)`) with guaranteed temp-file cleanup when `transcribe_file` finishes/cancels/errors.
   - Writing `.txt` transcripts to `content://` URIs via `ContentResolver.openOutputStream(uri, "wt")`.
8. Update `crates/tinyasr-core/src/mic.rs` error messages with `cfg(target_os = "android")` guidance, add `platform` to `AppStateSnapshot` in `apps/desktop/src-tauri/src/commands.rs`, and guard `open_models_folder` on Android.
9. Narrow `.gitignore` so customized Android source files (`AndroidManifest.xml`, `MainActivity.kt`, bridge Kotlin files, Gradle configs) can be tracked cleanly while ignoring build outputs, `.gradle/`, `local.properties`, `jniLibs/`, and `gen/schemas/`.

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
