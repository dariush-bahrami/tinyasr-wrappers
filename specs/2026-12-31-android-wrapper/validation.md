# Validation: Android Wrapper

## Automated Checks

```bash
# Rust Android cross-compilation check
cargo check -p tinyasr-core --target aarch64-linux-android

# Desktop Rust checks (no regressions)
cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check
cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings
cargo test --workspace

# Frontend checks (from apps/desktop/)
npm run typecheck
npm run lint
npm test
npm run build

# Android debug arm64-v8a APK build (runs in GitHub Actions `android-arm64` job)
python3 scripts/configure_android.py <temp-fixture-dir>   # local idempotency check
npm run tauri android init --ci
python3 scripts/configure_android.py
npm run tauri android build --apk --debug --target aarch64 --ci

# Verify built APK contents & permissions
ls -lh src-tauri/gen/android/app/build/outputs/apk/universal/debug/ src-tauri/gen/android/app/build/outputs/apk/arm64/debug/ 2>/dev/null || true
unzip -l <apk-path> | grep "lib/arm64-v8a/"
```

*(Also inspect merged manifest permissions via `aapt2 dump permissions <apk-path>` if `aapt2` is in `$ANDROID_HOME/build-tools/*/`.)*

## Required Automated Assertions

- **`Sidebar` / `App`:**
  - Desktop sidebar (`hidden md:flex`) and mobile bottom navigation (`md:hidden`) both expose **Transcribe**, **Models**, and **Settings** with `aria-current="page"`, pulsing active-job dot on **Transcribe**, and installed count badge on **Models**.
- **`SettingsView`:**
  - When `appState.platform === "android"`, **Choose Folder** and **Open Folder** buttons are hidden; storage path, disk usage, and **CPU Threads** remain visible and functional.
  - On macOS (`platform !== "android"`), existing **Choose Folder** / **Open Folder** / **Reset to Default** behaviors remain unchanged.
- **`TranscribeView`:**
  - When `appState.platform === "android"`, copy does not mention `"your Mac"` or `"System Settings → Privacy & Security → Microphone"`, and File mode shows **Choose Audio File** without desktop drag-and-drop framing.
  - Silence warning shows Android app-permissions guidance on Android and macOS System Settings guidance on macOS.
- **`ModelsView`:**
  - Existing inline **Delete → Confirm / Cancel**, **Retry**, **Activate**, and `isJobActive` lock assertions continue to pass.
- **No keyboard shortcut listeners:**
  - Confirm no `keydown` shortcut bindings were introduced in `apps/desktop/src/`.
- **Cross-compile & APK verification:**
  - `tinyasr-core` compiles for `aarch64-linux-android` with zero errors.
  - Output APK contains `lib/arm64-v8a/libtinyasr_desktop_lib.so` and declares `android.permission.INTERNET` and `android.permission.RECORD_AUDIO`.
  - No model weights, build outputs, `local.properties`, or `jniLibs/` binaries are tracked by `git status`.

## Manual Walkthrough Checks (On a Real Android Phone)

1. Install the APK on an `arm64-v8a` Android phone (`adb install <apk-path>` or copy and sideload).
2. Verify initial launch layout: clean loading state, bottom navigation bar clear of Android gesture bar, system light/dark theme respected, no horizontal scrolling.
3. Open **Models**, download `en-fa` (verifies `INTERNET`, SHA-256 verification, gunzip, and `silero_vad.onnx` auto-fetch inside app-private storage), activate English (`en`) or Persian (`fa`).
4. Open **Transcribe → File**, tap **Choose Audio File**, pick a recorded `.m4a` / `.mp3` / `.wav` from the phone (verifies `content://` URI streaming copy), check progress/transcript (`dir="auto"` for Persian), **Copy**, and **Save `.txt`** (verify file is non-empty!).
5. Open **Transcribe → Microphone**, tap **Start Recording**:
   - Confirm Android shows the runtime **Microphone** permission prompt.
   - Speak English/Persian; confirm level meter responds and live partials appear.
   - Tap **Stop**; confirm mic indicator turns off and final text supports **Timestamps / Copy / Save `.txt`**.
6. Deny microphone permission once and confirm a clear error banner points to Android App Permissions (no crash).
7. Open **Settings** and confirm **Choose Folder** / **Open Folder** are hidden, disk usage updates accurately, and **CPU Threads** works.

## Not Required

- Google Play Store signing, release keystore, or AAB bundle.
- Android emulator (AVD) testing on this Mac.
- `armeabi-v7a`, `x86`, or `x86_64` ABI builds.
- Background/screen-off foreground-service recording.
- Keyboard shortcuts (excluded by owner preference).
- Desktop macOS `.dmg` rebuild unless desktop Rust/UI behavior needs manual re-verification.

## Definition of Done

- Minimal Android CLI toolchain (`openjdk@17`, SDK, NDK r28, `aarch64-linux-android`) installed and documented.
- `tinyasr-core` and Tauri v2 Android app compile cleanly for `aarch64-linux-android` and produce a valid `arm64-v8a` APK with `INTERNET` and `RECORD_AUDIO` permissions.
- All macOS desktop automated checks pass with 0 workspace Clippy warnings and 0 Biome/TypeScript errors.
- Mobile-responsive bottom nav and Android platform behaviors pass Vitest assertions.
- `specs/tech-stack.md` and `README.md` reflect the Android setup, build steps, and sideload instructions accurately.
- APK path and exact phone-testing steps are reported clearly for the user to verify on real hardware before merging Phase 6.
