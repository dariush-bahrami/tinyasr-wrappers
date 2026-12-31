# Validation: App Shell & On-Demand Model Manager

Implementation is complete and ready to merge when all applicable checks below pass.

## Automated Checks

- [ ] `cargo fmt --check` exits `0` with no formatting diffs
- [ ] `cargo clippy --workspace --all-targets` exits `0` with no warnings from workspace crates (note: upstream `vendor/tinyasr` may emit 1 pre-existing `dead_code` warning on `LangInfo::code0`)
- [ ] `cargo test --workspace` exits `0` with no failures
- [ ] `cd apps/desktop && npm run typecheck` exits `0` with no errors
- [ ] `cd apps/desktop && npm run lint` (Biome check) exits `0` with no errors
- [ ] `cd apps/desktop && npm test` (Vitest) exits `0` with no failures
- [ ] `cd apps/desktop && npm run build` (Vite production bundle) exits `0`
- [ ] `cd apps/desktop && npm run tauri build -- --no-bundle` (or full `tauri build` if fast) exits `0` producing a runnable Apple Silicon binary

### Specific Test Coverage Required

- [ ] `model_catalog.json` contains all 38 `.tzf.gz` ASR packs + `silero_vad.onnx.gz`, pinned revision SHA, 64-hex SHA-256 digests, and valid unique API v10 single-language codes for every ASR pack
- [ ] `validate_language_selection` accepts a valid single code (e.g., `fa` in `fa`, `en` in `en-fa`), and rejects `""`, `" "`, `"en,fa"`, unknown codes, and `"silero_vad"`
- [ ] `model_manager` mock-server test verifies downloading a pack auto-fetches `silero_vad.onnx.gz` when missing, verifies SHA-256, gunzips, and atomically installs both files
- [ ] `model_manager` mock-server test verifies SHA-256 mismatch fails loudly, deletes `.part`, and does not create an installed file
- [ ] `model_manager` test verifies cancelling an in-flight download stops transfer and cleans up `.part`
- [ ] `model_manager` test verifies deleting an installed pack removes the file and clears `selected_pack_id` / `selected_lang_code` when that pack was active
- [ ] `settings` test verifies atomic save/load round-trip and clamping/rejecting invalid thread counts (`0`, `>64`)
- [ ] Frontend tests cover Models filtering (including English + Persian/RTL labels), progress stages, single-language variant selection, and Transcribe placeholder empty/ready states

## Manual Checks

- [ ] Launch `TinyASR` desktop app (`npm run tauri dev` or built `.app`) on Apple Silicon macOS; verify clean window sizing (`980x680`, resizes cleanly down to `780x560`) and sidebar navigation (`Transcribe`, `Models`, `Settings`)
- [ ] Download a real model pack (`en-fa.tzf.gz` or `fa.tzf.gz`) inside the app: verify `silero_vad.onnx.gz` auto-fetches, progress stages advance (`Downloading` → `Verifying` → `Extracting` → `Installed`), and uncompressed files appear in `~/Library/Application Support/com.tinyasr.desktop/models/`
- [ ] Select a single language variant (e.g., `fa` / `فارسی` and `en` / `English`), quit and relaunch the app, and verify the installed status and active selection persist
- [ ] Verify Persian (`فارسی`) renders cleanly RTL (`dir="auto"`) alongside English in both light and dark system appearance
- [ ] Start a download of another pack and click **Cancel**: verify download stops and no stray `.part` file remains
- [ ] Delete an installed pack from the UI and verify the file is removed from disk and disk usage updates
- [ ] Open `Settings`, change thread count, verify persistence across relaunch, and verify the default models directory + reset button behavior

## Copy / Tone / UX Check

- [ ] UI copy is concise, accurate, and free of placeholder/Lorem ipsum text
- [ ] Empty state on `Transcribe` clearly explains that file transcription and live mic arrive in Phases 3–4 and directs users to `Models`
- [ ] No jargon leaks (e.g., friendly messages for checksum mismatch, offline/network errors, and permission errors)

## Not Required

- Running actual speech-to-text inference inside the UI (Phase 3)
- Live microphone permissions or capture (Phase 4)
- GitHub Actions CI workflow (deferred to Phase 5 or dedicated infra commit)
- macOS code signing, notarization, or DMG/Homebrew packaging (Phase 5)
- Android emulator/device build (Phase 6)

## Definition of Done

- [ ] All automated checks pass
- [ ] Manual checks verified (or any GUI-only check explicitly listed as unverified with reason)
- [ ] No downloaded models, `.part` files, scratch recordings, debug logs, or unused deps in the repo (`git status` clean of untracked artifacts)
- [ ] `requirements.md`, `plan.md`, `validation.md`, `specs/tech-stack.md`, and code agree
- [ ] `CHANGELOG.md` updated with `## YYYY-MM-DD` format from branch commits prior to merge
- [ ] Branch is ready to merge cleanly onto `main`
