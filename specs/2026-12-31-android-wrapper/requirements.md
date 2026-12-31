# Requirements: Android Wrapper

## Goal

Ship a sideloadable Android `arm64-v8a` APK of TinyASR that reuses the shared `tinyasr-core` Rust engine and React/TypeScript UI via **Tauri v2**, with full functional parity for on-demand model management, offline file transcription (`content://` URIs), live microphone streaming (runtime `RECORD_AUDIO` permission + `cpal`/Oboe), and transcript copy/save `.txt`.

## Scope

### In Scope
1. **GitHub Actions Android build (`ubuntu-latest`, pivoted from local download due to slow network):**
   - Run the Android `arm64-v8a` build in `.github/workflows/ci.yml` (`android-arm64` job) using preinstalled JDK 17 (`temurin`), Android SDK, NDK r28 (`ndk;28.*`), and Rust `aarch64-linux-android`.
   - Upload the built debug `arm64-v8a` APK as a GitHub Actions artifact for real-phone sideloading.
   - Document local CLI setup (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`) in `README.md` for contributors who want local builds.
2. **Tauri v2 Android project & reproducible bridge script (`scripts/configure_android.py`):**
   - Run `npx tauri android init --ci` on CI (or locally) to generate the Gradle/Android project matching `tauri-cli 2.13.1`, keeping `apps/desktop/src-tauri/gen/` ignored in `.gitignore`.
   - Run `python3 scripts/configure_android.py` immediately after `init` to idempotently:
     - Declare `INTERNET`, `RECORD_AUDIO`, and `MODIFY_AUDIO_SETTINGS` permissions in `AndroidManifest.xml` (plus `<uses-feature android:name="android.hardware.microphone" android:required="false" />`).
     - Add `TinyAsrBridge.kt` and wire it into `MainActivity.kt` via `onWebViewCreate(webView)` (`webView.addJavascriptInterface(bridge, "TinyAsrAndroid")`) + `onRequestPermissionsResult` — zero `unsafe` Rust or JNI crates required!
       - Checking & requesting runtime `RECORD_AUDIO` permission before starting `cpal`/Oboe live capture.
       - Streaming a picked `content://` audio URI into `cacheDir/tinyasr-input/<uuid>/<display_name>` (returning a real file path for `tinyasr-core`'s `symphonia` decoder while preserving the display name) and deleting the temp copy when the job ends.
       - Writing a `.txt` transcript cleanly via `ContentResolver.openOutputStream(uri, "wt")` when `save()` returns a `content://` URI (avoiding 0-byte truncation issues).
   - Expose `platform` (`"macos" | "android" | ...`) in `AppStateSnapshot` from `get_app_state`.
   - Update `open_models_folder` to return a clear unsupported error on Android (button hidden in UI on Android).
   - Keep `default_threads()` clamped to `1..=4` on Android (`apple_silicon_perf_cores()` already returns `None` off macOS).
   - Ensure `tauri.conf.json` CSP permits Android's `https://tauri.localhost` origin for IPC and local assets.
3. **Platform-aware Rust core polish (`crates/tinyasr-core/`):**
   - Update `mic.rs` permission guidance strings with `cfg(target_os = "android")` so errors point to **Android Settings → Apps → TinyASR → Permissions → Microphone** instead of macOS System Settings.
   - Verify `tinyasr`, `tinyasr-core`, `symphonia`, `rubato`, `reqwest` (`rustls-tls`), and `cpal 0.15` (Oboe/AAudio) all cross-compile cleanly to `aarch64-linux-android` with `#![deny(unsafe_code)]` preserved in `tinyasr` (and `tinyasr-core` except only if unavoidable — prefer keeping all JNI in the app crate `apps/desktop/src-tauri`).
4. **Mobile-responsive shared UI (`apps/desktop/src/`):**
   - Keep desktop layout identical at `>= md` (`768px`).
   - Below `md`, replace the left `<Sidebar>` with a bottom navigation bar (`Transcribe`, `Models`, `Settings`) with safe-area bottom inset (`viewport-fit=cover`), pulsing active-job dot on **Transcribe**, and installed count badge on **Models**.
   - Make `TranscribeView`, `ModelsView`, and `SettingsView` responsive and touch-friendly (compact mobile padding, no horizontal overflow, stacked model action rows on narrow viewports).
   - Platform-aware copy and controls when `appState.platform === "android"`:
     - Replace macOS-specific wording (`"your Mac"`, `"System Settings → Privacy & Security → Microphone"`) with Android/device-appropriate wording.
     - Hide desktop-only **Choose Folder** / **Open Folder** buttons in `SettingsView` (display app-private storage path and disk usage only).
     - Emphasize **Choose Audio File** instead of drag-and-drop framing in `TranscribeView` File mode.
     - Keep `dir="auto"` RTL Persian rendering, live partials, level meter, elapsed timer, timestamps toggle, **Copy**, **Save `.txt`**, inline **Delete → Confirm / Cancel**, **Retry**, and active-job guards intact.
     - No keyboard shortcuts (preserving owner preference from Phase 5).
5. **Packaging & Documentation:**
   - Build an unsigned/debug sideloadable `arm64-v8a` APK (`app-universal-debug.apk` or `app-arm64-debug.apk`) and record exact size, path, and `adb install` / sideload instructions.
   - Update `specs/tech-stack.md` and `README.md` with the Android architecture decision (Tauri v2 shared codebase), Android toolchain setup, and sideload instructions.
   - Keep macOS desktop builds and tests green (zero regressions).

### Out of Scope
- Google Play Store signing, release keystore generation, AAB publishing, or Play Store listing.
- Android emulator (AVD) installation and automated emulator UI testing.
- `armeabi-v7a` (32-bit ARM) or `x86` / `x86_64` APK splits (`arm64-v8a` only for Phase 6 v1).
- Foreground service / background recording with screen off.
- Kotlin/Jetpack Compose rewrite.
- Auto language detection (`tinylid`), paragraphing (`tinypar`), `.srt`/`.vtt` export, or OGG Opus decoding.

## Contracts & Key Interfaces

| Contract | Location | Behavior |
|---|---|---|
| `AppStateSnapshot.platform` | `commands.rs` / `types.ts` | Lowercase OS identifier (`std::env::consts::OS`, e.g., `"macos"`, `"android"`). |
| `resolve_audio_input(uri_or_path)` | `apps/desktop/src-tauri` (Android bridge) | On desktop, passes through filesystem path. On Android, copies `content://` URI stream to `cacheDir`, returns `(temp_path, display_name)`, and cleans up `temp_path` after job finishes. |
| `ensure_mic_permission()` | `apps/desktop/src-tauri` (Android bridge) | On Android, checks `RECORD_AUDIO`; if missing, triggers runtime permission dialog and awaits grant/deny before opening `cpal` input stream. Returns clear error if denied. |
| `write_transcript_file(target, content)` | `commands.rs` (Android bridge) | On desktop, writes atomically via `NamedTempFile`. On Android, writes `content://` URIs via `ContentResolver.openOutputStream(uri, "wt")` (UTF-8), avoiding 0-byte truncation. |
| `open_models_folder()` | `commands.rs` | Opens Finder/Explorer/`xdg-open` on desktop; returns unsupported message on Android. |
| `Sidebar` mobile layout | `apps/desktop/src/components/Sidebar.tsx` | Renders left sidebar at `md:` and above; renders bottom tab bar below `md:` with `env(safe-area-inset-bottom)` padding and identical badges/indicators. |

## Decisions & Rationale

- **Reuse Tauri v2 + React UI (chosen by owner):** Shares `tinyasr-core`, model catalog, RTL Persian UI, and bug fixes across macOS and Android from one codebase.
- **Minimal CLI toolchain via Homebrew (chosen by owner):** Uses `openjdk@17`, `android-commandlinetools`, and NDK r28 without installing full Android Studio; targets `arm64-v8a` for real-device sideloading.
- **Native Kotlin helper for Android OS boundaries (`RECORD_AUDIO`, `content://` read/write):** Rust cannot directly invoke Android runtime permission dialogs, and copying large `content://` audio files over JS IPC via `tauri-plugin-fs` wastes memory. Streaming through `ContentResolver` in Kotlin is fast, bounded-memory, and prevents 0-byte `.txt` writes.
- **No `unsafe` added to `tinyasr` or `tinyasr-core`:** Keep `tinyasr` `#![deny(unsafe_code)]` untouched; isolate any Android JNI/plugin glue inside `apps/desktop/src-tauri/`.
- **NDK r28 (`28.x`):** Required/recommended by Tauri v2 for modern Android 16 KB memory page alignment compatibility.
- **Debug/unsigned `arm64-v8a` APK:** Fastest reproducible artifact for sideloading and real-phone verification before investing in signing keystores.

## Context & Existing Patterns

- Constitution: [mission.md](../mission.md), [tech-stack.md](../tech-stack.md), [roadmap.md](../roadmap.md).
- Existing desktop/core files to extend carefully without breaking macOS:
  - `apps/desktop/src-tauri/src/lib.rs` (already has `#[cfg_attr(mobile, tauri::mobile_entry_point)]`)
  - `apps/desktop/src-tauri/src/commands.rs`
  - `apps/desktop/src-tauri/tauri.conf.json`
  - `apps/desktop/src-tauri/capabilities/default.json`
  - `crates/tinyasr-core/src/mic.rs`
  - `apps/desktop/index.html`
  - `apps/desktop/src/App.tsx`, `src/components/Sidebar.tsx`, `src/views/TranscribeView.tsx`, `src/views/ModelsView.tsx`, `src/views/SettingsView.tsx`, `src/lib/api.ts`, `src/lib/types.ts`
