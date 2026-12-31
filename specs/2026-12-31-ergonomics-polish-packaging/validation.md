# Validation: Ergonomics, Polish & Open-Source Packaging

## Automated Checks

```bash
# Rust formatting, lints, and workspace tests
cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check
cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings
cargo test --workspace

# Frontend checks (from apps/desktop/)
npm run typecheck
npm run lint
npm test
npm run build

# YAML syntax sanity check for CI workflow
python3 -c "import yaml, pathlib; yaml.safe_load(pathlib.Path('.github/workflows/ci.yml').read_text())" 2>/dev/null || ruby -ryaml -e "YAML.load_file('.github/workflows/ci.yml')"

# Performance & peak RSS sanity check (requires cached en-fa.tzf + silero_vad.onnx)
/usr/bin/time -l cargo test --release -p tinyasr-core --test transcribe_tests -- --ignored --nocapture
/usr/bin/time -l cargo test --release -p tinyasr-core --test live_tests -- --ignored --nocapture

# Release packaging (.app + .dmg, from apps/desktop/)
npm run tauri build -- --bundles app,dmg
/usr/libexec/PlistBuddy -c "Print :NSMicrophoneUsageDescription" ../../target/release/bundle/macos/TinyASR.app/Contents/Info.plist
ls -lh ../../target/release/bundle/macos/ ../../target/release/bundle/dmg/
```

## Required Automated Assertions

- **`ModelsView`:**
  - Clicking **Delete** does **not** immediately call `onDelete`; it reveals inline **Confirm** and **Cancel** buttons.
  - Clicking **Cancel** dismisses the confirmation without calling `onDelete`.
  - Clicking **Confirm** calls `onDelete(packId)`.
  - Clicking **Retry** inside a download error banner calls `onDownload(packId)`.
  - **Activate** / **Delete** controls are disabled when `isJobActive` is `true`.
- **`SettingsView`:**
  - **Open Folder** button calls `onOpenModelsDir`.
  - Error banner renders a dismiss button calling `onDismissError`.
  - Storage and thread controls are disabled when `isJobActive` is `true`.
- **`Sidebar`:**
  - Renders active-job indicator dot on **Transcribe** when `isJobActive` is `true` and hides it when `false`.
- **No keyboard shortcut listeners:**
  - Confirm no `keydown` shortcut bindings exist in `apps/desktop/src/`.
- **Packaging & CI:**
  - `.github/workflows/ci.yml` parses cleanly and runs Rust `fmt`/`clippy`/`test`, frontend `typecheck`/`lint`/`test`/`build`, and `tauri build --bundles app`.
  - Both `TinyASR.app` and `TinyASR_0.1.0_aarch64.dmg` build cleanly with `NSMicrophoneUsageDescription` present in `Info.plist`.

## Manual Walkthrough Checks

1. Launch rebuilt `TinyASR.app` and verify initial load looks clean (no flash of blank screen).
2. Open **Settings** and click **Open Folder** — confirm Finder opens the local `models` directory.
3. Open **Models** and click **Delete** on an installed pack — confirm inline **Confirm** / **Cancel** appears and **Cancel** leaves the pack untouched.
4. Start a live mic recording in **Transcribe**, switch to **Models** / **Settings**, and confirm:
   - The pulsing dot stays visible on **Transcribe** in the sidebar.
   - Delete / Activate / Settings edits are disabled until you stop recording.
5. Inspect the generated `.dmg` (`target/release/bundle/dmg/`) by double-clicking or verifying mount contents (`TinyASR.app` + `Applications` symlink).
6. Review `README.md` supported-languages table, install instructions, Gatekeeper note, and measured M1 Pro speed/RAM numbers.

## Not Required

- Keyboard shortcuts (explicitly excluded by owner preference).
- Custom app icon redesign (deferred; keeping existing icon).
- Apple Developer signing, notarization, or Homebrew formula publishing.
- Automated UI screenshot regression testing.
- Android packaging (Phase 6).

## Definition of Done

- All automated checks above pass with 0 workspace Clippy warnings and 0 Biome/TypeScript errors.
- `.github/workflows/ci.yml` is valid and matches local verification commands.
- `TinyASR.app` and `TinyASR_0.1.0_aarch64.dmg` build cleanly with `NSMicrophoneUsageDescription` present.
- `README.md` and `specs/tech-stack.md` accurately reflect measured M1 Pro performance/RSS numbers, supported languages (38 packs / 100 codes), and unsigned/ad-hoc packaging notes.
- No keyboard shortcut listeners added anywhere in `apps/desktop/src/`.
