# Requirements: Ergonomics, Polish & Open-Source Packaging

## Scope

Finish the Apple Silicon macOS v1 experience so anyone can download, install, understand, and verify `TinyASR` effortlessly:

1. **Click-based daily UX polish (no keyboard shortcuts):**
   - Inline two-step confirmation before deleting an installed model pack (`Delete` → `Confirm Delete` / `Cancel`) so users cannot accidentally delete a ~35 MiB download.
   - **Open Folder** button in **Settings** to reveal `models_dir` in Finder (via a small dependency-free `open_models_folder` Tauri command).
   - Clear empty/loading/error polish across `App.tsx`, `ModelsView.tsx`, `TranscribeView.tsx`, and `SettingsView.tsx` (clean loading indicator on initial fetch, dismissible settings error banner, retry button on failed model download/load, visual active-recording indicator in the Sidebar when listening/transcribing from another tab, and disabling Delete/Settings edits gracefully while a job is running).
   - **No keyboard shortcuts** added (explicitly excluded per owner preference).
2. **Automated CI & verification:**
   - Add `.github/workflows/ci.yml` running on `push` / `pull_request` to `main`: Rust `fmt --check`, `clippy --no-deps --all-targets -- -D warnings`, `cargo test --workspace`, frontend `typecheck`, Biome `lint`, Vitest, Vite `build`, and verifying an Apple Silicon macOS `.app` bundle builds cleanly (`tauri build --bundles app`).
   - Run an M1 Pro performance & peak RSS sanity benchmark (`tinyasr::Transcription` + `tinyasr::Session` on cached `en-fa.tzf` + `silero_vad.onnx` via `/usr/bin/time -l`) and record actual measured numbers in `README.md` and `specs/tech-stack.md`.
3. **Reproducible Apple Silicon packaging & user-facing docs:**
   - Configure Tauri bundle metadata (`apps/desktop/src-tauri/tauri.conf.json`: `category`, `shortDescription`, `longDescription`, `targets: ["app", "dmg"]`) and build both unsigned/ad-hoc `TinyASR.app` and `TinyASR_0.1.0_aarch64.dmg`.
   - Document exact Gatekeeper workaround (`xattr -cr /Applications/TinyASR.app`) for unsigned/ad-hoc builds until signing/notarization is configured.
   - Expand `README.md` with install steps (DMG + build from source), model storage path, full **supported languages & packs table** (generated reproducibly from `crates/tinyasr-core/data/model_catalog.json` via a small helper or `scripts/generate_model_catalog.py` output), measured M1 Pro speed/RAM numbers, privacy guarantee, and upstream credits.
   - Keep the existing macOS app icon for now (no custom icon redesign in this phase).

### Contract Table

| Item | Location | Behavior |
|---|---|---|
| `open_models_folder()` | `apps/desktop/src-tauri/src/commands.rs` | Creates `models_dir` if missing and opens it with the OS file manager (`open` on macOS, `xdg-open` on Linux, `explorer` on Windows). Zero new crate dependencies. |
| Inline Delete confirmation | `apps/desktop/src/views/ModelsView.tsx` | Clicking `Delete` toggles that row into `Confirm` / `Cancel` inline buttons (never a blocking browser `window.confirm`). Only `Confirm` invokes `onDelete(packId)`. |
| Active job badge in Sidebar | `apps/desktop/src/components/Sidebar.tsx` | When a file transcription or live mic session is active, shows a subtle pulsing status dot on **Transcribe** so users who browse **Models**/**Settings** can see it's still running. |
| Dismissible error & loading states | `App.tsx`, `SettingsView.tsx`, `ModelsView.tsx` | Initial load shows a clean subtle spinner/state instead of blank screen; `SettingsView` error banner is dismissible; `ModelsView` displays a **Retry** button inside error alerts for failed downloads. |
| CI workflow | `.github/workflows/ci.yml` | Runs Rust + frontend checks on `macos-14` (`arm64`) with Cargo/npm caching and verifies `tauri build --bundles app`. |
| Bundle metadata & DMG | `apps/desktop/src-tauri/tauri.conf.json` | Adds `targets: ["app", "dmg"]`, `category: "Productivity"`, `shortDescription`, `longDescription`, `copyright`. Produces unsigned/ad-hoc `TinyASR.app` and `TinyASR_0.1.0_aarch64.dmg`. |
| User-facing `README.md` | `README.md` | Install (DMG + source + `xattr -cr` Gatekeeper note), model storage, complete supported-packs/languages table (38 packs, 100 codes), M1 Pro speed/RSS numbers, privacy note, contributing/license links. |

### Out of Scope

- **Keyboard shortcuts** (explicitly rejected as unergonomic by the owner).
- **Custom app icon redesign** (keeping existing icon for now per owner decision).
- **Apple Developer code signing, notarization, or auto-update server** (deferred to Later / Unscheduled).
- **Android wrapper / mobile packaging** (Phase 6).
- **Auto-LID (`tinylid`), paragraphing (`tinypar`), `.srt`/`.vtt` exports, context biasing, or transcript history DB** (Later / Unscheduled).

## Decisions

- **No keyboard shortcuts** — Owner explicitly stated shortcuts are not ergonomic; daily ergonomics instead focus on click-based safety (inline delete confirm), **Open Folder**, clearer loading/error/retry states, and live sidebar activity status.
- **Keep existing icon for now** — Owner approved keeping the current app icon so Phase 5 stays focused on ergonomics, CI, packaging, and documentation.
- **Zero-dependency `open_models_folder` command** — Invokes macOS `open` directly on the validated `models_dir` path instead of adding `tauri-plugin-opener`/`tauri-plugin-shell` and widening IPC capabilities.
- **Unsigned/ad-hoc `.app` + `.dmg` with explicit Gatekeeper docs** — Matches the repo constitution and lets contributors install locally via `xattr -cr` until signing/notarization is configured.
- **Single `macos-14` GitHub Actions job** — Matches the Apple Silicon primary target, catches macOS/CoreAudio/Tauri compile issues directly, and avoids multiplying CI maintenance.
- **Generate supported-languages table directly from `model_catalog.json`** — Guarantees zero drift between the catalog and `README.md` (38 `.tzf.gz` packs, 100 API v10 codes).

## Context

- See `specs/mission.md`, `specs/tech-stack.md`, `specs/roadmap.md`, and Phases 1–4 specs under `specs/`.
- `specs/roadmap.md` originally suggested "keyboard shortcuts" under Phase 5; this spec explicitly records the owner's decision to omit them and updates `specs/roadmap.md` when closing Phase 5 so constitution and history match.
- Existing patterns to mirror: Tailwind v4 tokens in `apps/desktop/src/index.css`, `dir="auto"` bidi support, Biome formatting, Vitest tests in `apps/desktop/src/test/app.test.tsx`, `Conventional Commits v1.0.0`, and `CHANGELOG.md` `## YYYY-MM-DD` format.
