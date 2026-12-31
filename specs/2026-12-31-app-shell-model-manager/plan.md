# Plan: App Shell & On-Demand Model Manager

Tasks are grouped by layer and numbered sequentially so each group can be implemented and reviewed independently.

---

## Group 1: Toolchain, Workspace & Vendored Runtime

1. Install global `rustup` / `cargo` (`stable-aarch64-apple-darwin`) on macOS and confirm `rustc`, `cargo`, `rustfmt`, and `clippy` are on `PATH` (without breaking Node/npm).
2. Vendor the minimal `dkaraush/tinyasr` source subset pinned to `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` into `vendor/tinyasr/` (`Cargo.toml`, `src/`, `include/`, `LICENSE`, plus a short `VENDORED.md` recording origin SHA and update instructions — no `models/` or `web/`).
3. Create root `Cargo.toml` workspace referencing `vendor/tinyasr`, `crates/tinyasr-core`, and `apps/desktop/src-tauri`, and update `.gitignore` with Rust/Node/Tauri build outputs (`target/`, `node_modules/`, `apps/desktop/dist/`, `apps/desktop/src-tauri/gen/`).

---

## Group 2: Model Catalog & Core Rust Crate (`crates/tinyasr-core`)

4. Add `scripts/generate_model_catalog.py` to fetch the HuggingFace `TelegramMessenger/TinyASR` tree at pinned revision `0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`, read exact LFS sizes and SHA-256 digests for all 38 `.tzf.gz` packs plus `silero_vad.onnx.gz`, combine verified single-language/script variant codes from upstream metadata (`checkpoints/float32/*/config.json` and/or `dkaraush/tinyasr` metadata), and write `crates/tinyasr-core/data/model_catalog.json`.
5. Implement `crates/tinyasr-core/Cargo.toml` and `src/lib.rs` (error enum `CoreError`, pinned constants, direct `tinyasr` dependency to confirm linkage and expose `tinyasr_api_version`).
6. Implement `crates/tinyasr-core/src/catalog.rs` to deserialize embedded `model_catalog.json`, expose lookup helpers, and enforce API v10 single-language code validation (`validate_language_selection` rejects empty, whitespace, comma-separated lists, or codes absent from the pack).
7. Implement `crates/tinyasr-core/src/settings.rs` for atomic JSON persistence (`load_settings`, `save_settings`), default Apple Silicon thread calculation (`default_threads()` targeting `min(4, hw.perflevel0.physicalcpu)`), and directory validation.
8. Implement `crates/tinyasr-core/src/model_manager.rs`:
   - `list_models` joining catalog metadata with local disk state and sizes.
   - `download_model` with per-pack concurrency guard, auto-download of missing `silero_vad.onnx.gz`, streaming HTTPS download (`reqwest` with `rustls-tls`) into `.part`, cancellation via `tokio_util::sync::CancellationToken` (or `AtomicBool`), incremental SHA-256 verification (`sha2`), `flate2` gzip decompression into temp file, and atomic rename to final filename.
   - `delete_model` with path-traversal protection (`installed_filename` basename only) and selection-clearing behavior.
   - Progress callback trait/closure emitting `DownloadProgress` events (`downloading`, `verifying`, `extracting`, `completed`, `cancelled`, `error`).

---

## Group 3: Tauri v2 Desktop Host (`apps/desktop/src-tauri`)

9. Scaffold `apps/desktop/` for Tauri v2 (`apps/desktop/src-tauri/Cargo.toml`, `build.rs`, `src/main.rs`, `src/lib.rs`, `tauri.conf.json`, `capabilities/default.json`, minimal app icons). Set product name `TinyASR`, identifier `com.tinyasr.desktop`, default window `980x680` (min `780x560`), and strict CSP.
10. Implement shared app state (`Mutex<AppSettings>` + active download registry) and Tauri commands in `apps/desktop/src-tauri/src/commands.rs`:
    - `get_app_state`
    - `list_models`
    - `download_model` (spawns async task, emits `model-download-progress`)
    - `cancel_download`
    - `delete_model`
    - `select_model_language`
    - `update_settings`
    - Dialog plugin integration (`@tauri-apps/plugin-dialog` / `tauri-plugin-dialog`) for choosing a custom models directory in Settings.

---

## Group 4: React + TypeScript + Vite Frontend (`apps/desktop/src`)

11. Configure `apps/desktop/package.json` (pinned lockfile), `tsconfig.json` (strict mode), `vite.config.ts`, `biome.json`, `vitest.config.ts`, and Tailwind CSS v4 with system light/dark design tokens and `dir="auto"` utility support.
12. Add typed Tauri bridge (`apps/desktop/src/lib/api.ts` and `src/lib/types.ts`) mirroring Rust command/event contracts, plus byte/size formatting helper (`src/lib/format.ts`).
13. Build app shell (`apps/desktop/src/App.tsx`, `src/components/Sidebar.tsx`) with minimal macOS-friendly navigation across **Transcribe**, **Models**, and **Settings**, showing active model/language pill and empty-state prompt when no pack is installed.
14. Build views:
    - `src/views/TranscribeView.tsx` — clean Phase 2 placeholder noting Phases 3–4 (file drop & live mic), displaying active pack/language (with `dir="auto"`), and linking directly to **Models** if none selected.
    - `src/views/ModelsView.tsx` — search/filter (All / Installed / English / Persian / query by language name or code), shared `silero_vad.onnx` status chip, model rows with size, language chips, Install / Cancel / Delete actions, live progress bar with stage (`Downloading` / `Verifying` / `Extracting`), and exact single-language variant selector enforcing API v10.
    - `src/views/SettingsView.tsx` — models directory display, folder picker + reset to default, total disk usage, CPU thread count control with Apple Silicon default note (`min(4, P-cores)`), and pinned upstream revision metadata.

---

## Group 5: Tests, Verification & Spec Sync

15. Add Rust unit & integration tests in `crates/tinyasr-core/tests/` covering:
    - Catalog schema validity (all 38 ASR packs + 1 VAD asset, valid 64-hex SHA-256, HTTPS URLs, non-empty unique language codes for every ASR pack, zero duplicate IDs).
    - API v10 single-language validation (accepts valid single code, rejects empty, whitespace, comma-separated list, unknown code, VAD pack selection).
    - Settings persistence round-trip, default thread clamping, and invalid path/thread rejection.
    - `model_manager` download/verify/gunzip/cancel/delete tests against a local mock HTTP server (`tiny_http` or `tokio::net::TcpListener` in dev-dependencies): happy path (auto-fetches `silero_vad` + pack), SHA-256 mismatch cleans up `.part` and leaves target untouched, cancellation removes `.part`, and delete clears active selection.
    - `tinyasr` smoke check confirming vendored crate links and reports expected API version (`10`).
16. Add frontend Vitest tests (`apps/desktop/src/**/*.test.tsx`) covering:
    - Size formatting helper and filter/search matching (including Persian `fa` / `فارسی` and English `en`).
    - `ModelsView` state rendering (available, downloading stage progress, installed, single-language variant picker invoking `select_model_language`, error retry).
    - `TranscribeView` empty vs. selected model states (with `dir="auto"`).
    - `SettingsView` thread clamping and storage display.
17. Update `specs/tech-stack.md` with the locked frontend packages (`Tailwind CSS`, `Biome`, `Vitest`), exact verified commands, and global Rust toolchain status, plus `README.md` with local dev run instructions. Run every automated check in `validation.md` plus a live `tauri dev` launch smoke test and one real end-to-end download of `fa.tzf.gz` (or `en-fa.tzf.gz`) + `silero_vad.onnx.gz` verifying SHA-256 and decompression.
