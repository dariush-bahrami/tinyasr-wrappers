mod commands;

use commands::AppState;
use std::sync::{Arc, Mutex as StdMutex};
use tauri::Manager;
use tinyasr_core::catalog::ModelCatalog;
use tinyasr_core::model_manager::{DownloadRegistry, build_http_client};
use tinyasr_core::settings::load_settings;
use tinyasr_core::transcribe::ModelCache;
use tokio::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data directory");
            let default_models_dir = app_data_dir.join("models");
            let settings_path = app_data_dir.join("settings.json");

            let _ = std::fs::create_dir_all(&default_models_dir);
            let settings = load_settings(&settings_path, &default_models_dir)
                .expect("failed to load settings");
            let catalog = Arc::new(ModelCatalog::embedded().expect("invalid embedded catalog"));
            let http_client = build_http_client().expect("failed to create HTTP client");

            app.manage(AppState {
                catalog,
                http_client,
                downloads: Arc::new(DownloadRegistry::new()),
                settings: Mutex::new(settings),
                settings_path,
                default_models_dir,
                model_cache: Arc::new(StdMutex::new(ModelCache::new())),
                active_transcription: Arc::new(Mutex::new(None)),
                active_mic: Arc::new(Mutex::new(None)),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_state,
            commands::list_models,
            commands::download_model,
            commands::cancel_download,
            commands::delete_model,
            commands::select_model_language,
            commands::update_settings,
            commands::open_models_folder,
            commands::transcribe_file,
            commands::cancel_transcription,
            commands::list_input_devices,
            commands::start_live_transcription,
            commands::stop_live_transcription,
            commands::write_transcript_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TinyASR");
}
