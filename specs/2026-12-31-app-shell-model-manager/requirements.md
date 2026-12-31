# Requirements: App Shell & On-Demand Model Manager

## Scope

Deliver an installable, runnable **TinyASR** dev build for Apple Silicon macOS using **Tauri v2 + React + TypeScript + Vite + Tailwind CSS**, backed by a reusable Rust core crate (`crates/tinyasr-core`) linked directly to the vendored `dkaraush/tinyasr` source subset (`vendor/tinyasr/`).

Users can launch the app, navigate between **Transcribe** (placeholder for Phases 3–4), **Models** (fully working), and **Settings** (storage & threads), browse the curated `TelegramMessenger/TinyASR` catalog, download/verify/gunzip/cache packs on demand (auto-fetching `silero_vad.onnx.gz` alongside the first pack), cancel or delete packs, and select an active model pack plus **exactly one** valid API v10 language/variant code.

### Model Catalog & Data Contract (`crates/tinyasr-core/data/model_catalog.json`)

Pinned to HuggingFace repository **`TelegramMessenger/TinyASR`**, revision **`0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`**.

| Field | Type / Format | Required | Notes |
|---|---|---|---|
| `catalog_version` | integer (`1`) | yes | Schema version for forward compatibility |
| `source_repo` | string | yes | `"TelegramMessenger/TinyASR"` (HuggingFace) |
| `source_revision` | string (40-char SHA) | yes | `"0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239"` |
| `runtime_commit` | string (40-char SHA) | yes | `"c2e03f26442ab2e4b9e14c3919a85eede2f86d84"` (`dkaraush/tinyasr`) |
| `assets[].id` | string | yes | Stable pack slug (e.g., `"en-fa"`, `"fa"`, `"en-ru-uk"`, `"silero_vad"`) |
| `assets[].kind` | `"asr"` \| `"vad"` | yes | `"vad"` marks the shared required `silero_vad.onnx.gz` asset |
| `assets[].filename` | string | yes | Compressed upstream filename (e.g., `"fa.tzf.gz"`) |
| `assets[].installed_filename` | string | yes | Uncompressed local filename (e.g., `"fa.tzf"`, `"silero_vad.onnx"`) |
| `assets[].url` | HTTPS URL string | yes | `https://huggingface.co/TelegramMessenger/TinyASR/resolve/<rev>/models/<filename>` |
| `assets[].compressed_bytes` | u64 | yes | Exact LFS size from HF tree API |
| `assets[].sha256` | string (64 hex chars) | yes | Exact LFS SHA-256 digest from HF tree API |
| `assets[].languages` | array of `{ code, name, native_name }` | yes | Empty for `"vad"`; exact API v10 single-language/script variant codes for `"asr"`, derived from upstream metadata (never guessed) |
| `assets[].architecture` | string \| null | no | Optional label (e.g., `"Zipformer"`, `"Zapformer"`) when verified from upstream config |

### Settings Contract (`settings.json` in OS app data dir)

| Field | Type / Format | Required | Notes |
|---|---|---|---|
| `models_dir` | string (absolute path) | yes | Defaults to `<app_data_dir>/models` (macOS `~/Library/Application Support/com.tinyasr.desktop/models`) |
| `threads` | integer (`>= 1`) | yes | Defaults to `min(4, hw.perflevel0.physicalcpu)` on Apple Silicon (fallback `min(4, available_parallelism)`) |
| `selected_pack_id` | string \| null | yes | Must reference an installed `"asr"` pack (cleared if that pack is deleted) |
| `selected_lang_code` | string \| null | yes | Must be **exactly one** valid code inside `selected_pack_id`'s `languages` array |

### Tauri Command & Event Surface (`apps/desktop/src-tauri`)

| Command / Event | Direction | Behavior |
|---|---|---|
| `get_app_state` | invoke | Returns resolved settings, default models dir, detected core/thread defaults, total disk used, active selection, and pinned upstream revisions |
| `list_models` | invoke | Returns all catalog entries joined with local install state (`not_installed`, `installed`, `downloading`), local file size, and whether active |
| `download_model(pack_id)` | invoke | Streams `.tzf.gz` (and auto-fetches `silero_vad.onnx.gz` first if missing) to `.part`, verifies SHA-256, gunzips to temp file, atomically renames into `models_dir`; rejects duplicate concurrent download for the same pack |
| `cancel_download(pack_id)` | invoke | Signals active download cancellation; removes partial temp files cleanly |
| `delete_model(pack_id)` | invoke | Deletes uncompressed pack file (rejects deleting `silero_vad` while any ASR pack remains installed unless forced, or cleans it up automatically when removing the last pack if desired—keep shared VAD by default); clears active selection if deleted |
| `select_model_language(pack_id, lang_code)` | invoke | Validates pack is installed and `lang_code` is a single valid code belonging to that pack (API v10 rule); persists selection |
| `update_settings({ models_dir?, threads? })` | invoke | Validates absolute writable directory (creates if missing) and `threads >= 1 && threads <= 64`; persists atomically |
| `model-download-progress` | event | Emits `{ pack_id, stage, bytes_downloaded, total_bytes, message? }` where `stage` is `downloading` \| `verifying` \| `extracting` \| `completed` \| `cancelled` \| `error` |

### Out of Scope

- File audio decoding, resampling, and `tinyasr::Transcription` execution (Phase 3).
- Live microphone capture, permissions, and `tinyasr::Session` streaming (Phase 4).
- Optional `tinylid.bin.gz` auto-LID and `tinypar.tpar.gz` paragraphing assets (Later / Unscheduled).
- Runtime GitHub/HuggingFace catalog auto-refresh or automatic model update notifications (Later / Unscheduled).
- macOS code signing, notarization, DMG packaging, and Homebrew formula (Phase 5).
- Android build/SDK/NDK setup (Phase 6).

## Decisions

- **App name `TinyASR` with minimal sidebar (`Transcribe`, `Models`, `Settings`)** — Gives the desktop shell its real navigation structure now while keeping `Transcribe` as a clean placeholder that reflects the active model/language selection for Phases 3–4.
- **Pin model catalog to HuggingFace `TelegramMessenger/TinyASR` (`0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`) with SHA-256 verification** — During pre-spec verification, `TelegramMessenger/TinyASR` was confirmed on HuggingFace (not GitHub) with LFS SHA-256 digests on all 41 compressed assets. Note that a few `.tzf.gz` archives differ by ~10–27 bytes from `dkaraush/tinyasr/models` (different gzip metadata/packaging), so pinning URLs directly to the HuggingFace commit guarantees reproducible SHA-256 checks.
- **Auto-download `silero_vad.onnx.gz` with the first ASR pack** — `tinyasr::Models::load_file` requires `silero_vad.onnx` (~1.85 MiB gzipped); fetching it transparently eliminates a confusing setup step while still surfacing its status inside the Models view.
- **Install global `rustup`/`cargo` on the owner's Mac** — Approved by the owner to move beyond Phase 1's isolated scratch toolchain and enable normal local Cargo/Tauri development.
- **Frontend tooling: Tailwind CSS + Biome + Vitest** — Approved by the owner for fast linting/formatting, clean system light/dark styling, and quick unit/component testing with `dir="auto"` RTL/Persian support.
- **Vendored `dkaraush/tinyasr` source subset in `vendor/tinyasr/`** — Locked in `specs/tech-stack.md` to avoid cloning ~1.3 GiB of upstream git-committed models while keeping zero-FFI direct Rust linkage.
- **Atomic temp-file download + verify + gunzip** — Writing `.part` files and verifying SHA-256 *before* gunzipping and renaming prevents corrupted files from ever appearing as installed.
- **Do not check in downloaded models or private recordings** — Existing `.gitignore` already excludes `*.tzf*`, `*.onnx*`, `*.tpar*`, `*.bin.gz`.
- **Single-language API v10 enforcement in both backend and UI** — `select_model_language` rejects empty strings, whitespace, commas, or unknown codes on the Rust side, and the UI presents an explicit single-choice language/script selector per pack.

## Context

- See `specs/mission.md`, `specs/tech-stack.md`, and `specs/2026-12-31-apple-silicon-runtime-spike/research.md` for goals, architecture, and Phase 1 benchmarks.
- **Upstream discovery note:** `TelegramMessenger/TinyASR` lives on HuggingFace (`https://huggingface.co/TelegramMessenger/TinyASR`); `dkaraush/tinyasr` lives on GitHub (`c2e03f26442ab2e4b9e14c3919a85eede2f86d84`).
- **Existing repo files:** `README.md`, `LICENSE` (Apache 2.0), `.gitignore`, `.editorconfig`, `.gitattributes`, `CONTRIBUTING.md`, `AGENTS.md`, `CHANGELOG.md`, `specs/`. No app code exists yet.
- **UI & UX rules:**
  - Support system light and dark themes cleanly with high contrast and uncluttered macOS-friendly window ergonomics (`980x680` default, `780x560` minimum).
  - Apply `dir="auto"` to multilingual names, scripts, and selection summaries so Persian (`fa`, `فارسی`) renders cleanly RTL alongside English.
  - Surface clear empty, downloading, verifying, extracting, installed, cancelled, and error states with retry options.
- **Exact language metadata verification:** Generate `model_catalog.json` via a small reproducible script (`scripts/generate_model_catalog.py`) pulling HF LFS digests and upstream language/script definitions so every code in the catalog matches `tinyasr` API v10.
