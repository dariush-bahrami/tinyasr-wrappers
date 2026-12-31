use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tinyasr_core::catalog::ModelCatalog;
use tinyasr_core::model_manager::{
    DownloadRegistry, ModelEntry, delete_model as core_delete_model,
    download_model as core_download_model, list_models as core_list_models, total_disk_usage,
};
use tinyasr_core::settings::{
    AppSettings, default_threads, save_settings, validate_models_dir, validate_threads,
};
use tinyasr_core::{
    CoreError, PINNED_HF_REPO, PINNED_HF_REVISION, PINNED_RUNTIME_COMMIT, tinyasr_api_version,
};
use tokio::sync::Mutex;

pub const DOWNLOAD_PROGRESS_EVENT: &str = "model-download-progress";

pub struct AppState {
    pub catalog: Arc<ModelCatalog>,
    pub http_client: Client,
    pub downloads: Arc<DownloadRegistry>,
    pub settings: Mutex<AppSettings>,
    pub settings_path: PathBuf,
    pub default_models_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStateSnapshot {
    pub settings: AppSettings,
    pub default_models_dir: String,
    pub default_threads: u32,
    pub total_disk_bytes: u64,
    pub api_version: u32,
    pub hf_repo: String,
    pub hf_revision: String,
    pub runtime_commit: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSettingsPayload {
    pub models_dir: Option<String>,
    pub threads: Option<u32>,
    pub reset_models_dir: Option<bool>,
}

fn map_err(err: CoreError) -> String {
    err.to_string()
}

fn build_snapshot(state: &AppState, settings: &AppSettings) -> AppStateSnapshot {
    let models_dir = PathBuf::from(&settings.models_dir);
    AppStateSnapshot {
        settings: settings.clone(),
        default_models_dir: state.default_models_dir.to_string_lossy().into_owned(),
        default_threads: default_threads(),
        total_disk_bytes: total_disk_usage(&state.catalog, &models_dir),
        api_version: tinyasr_api_version(),
        hf_repo: PINNED_HF_REPO.to_string(),
        hf_revision: PINNED_HF_REVISION.to_string(),
        runtime_commit: PINNED_RUNTIME_COMMIT.to_string(),
    }
}

#[tauri::command]
pub async fn get_app_state(state: State<'_, AppState>) -> Result<AppStateSnapshot, String> {
    let settings = state.settings.lock().await;
    Ok(build_snapshot(&state, &settings))
}

#[tauri::command]
pub async fn list_models(state: State<'_, AppState>) -> Result<Vec<ModelEntry>, String> {
    let settings = state.settings.lock().await;
    let models_dir = PathBuf::from(&settings.models_dir);
    let active_ids = state.downloads.active_ids().await;
    Ok(core_list_models(
        &state.catalog,
        &models_dir,
        settings.selected_pack_id.as_deref(),
        settings.selected_lang_code.as_deref(),
        &active_ids,
    ))
}

#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    pack_id: String,
) -> Result<(), String> {
    if state.catalog.get(&pack_id).is_none() {
        return Err(CoreError::UnknownPack(pack_id).to_string());
    }
    let models_dir = {
        let settings = state.settings.lock().await;
        PathBuf::from(&settings.models_dir)
    };
    if state.downloads.active_ids().await.contains(&pack_id) {
        return Err(CoreError::DownloadInProgress(pack_id).to_string());
    }

    let client = state.http_client.clone();
    let catalog = Arc::clone(&state.catalog);
    let downloads = Arc::clone(&state.downloads);
    let pack_id_task = pack_id.clone();

    tauri::async_runtime::spawn(async move {
        let app_emit = app.clone();
        let _ = core_download_model(
            &client,
            &catalog,
            &models_dir,
            &downloads,
            &pack_id_task,
            move |progress| {
                let _ = app_emit.emit(DOWNLOAD_PROGRESS_EVENT, progress);
            },
        )
        .await;
    });

    Ok(())
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>, pack_id: String) -> Result<bool, String> {
    Ok(state.downloads.cancel(&pack_id).await)
}

#[tauri::command]
pub async fn delete_model(
    state: State<'_, AppState>,
    pack_id: String,
) -> Result<AppStateSnapshot, String> {
    let mut settings = state.settings.lock().await;
    let models_dir = PathBuf::from(&settings.models_dir);
    core_delete_model(&state.catalog, &models_dir, &pack_id).map_err(map_err)?;

    if settings.selected_pack_id.as_deref() == Some(pack_id.as_str()) {
        settings.selected_pack_id = None;
        settings.selected_lang_code = None;
        save_settings(&state.settings_path, &settings).map_err(map_err)?;
    }

    Ok(build_snapshot(&state, &settings))
}

#[tauri::command]
pub async fn select_model_language(
    state: State<'_, AppState>,
    pack_id: String,
    lang_code: String,
) -> Result<AppStateSnapshot, String> {
    state
        .catalog
        .validate_language_selection(&pack_id, &lang_code)
        .map_err(map_err)?;

    let mut settings = state.settings.lock().await;
    let models_dir = PathBuf::from(&settings.models_dir);
    let asset = state
        .catalog
        .get(&pack_id)
        .ok_or_else(|| CoreError::UnknownPack(pack_id.clone()).to_string())?;
    let dest = models_dir.join(asset.safe_installed_filename().map_err(map_err)?);
    if !dest.is_file() {
        return Err(CoreError::PackNotInstalled(pack_id).to_string());
    }

    settings.selected_pack_id = Some(pack_id);
    settings.selected_lang_code = Some(lang_code);
    save_settings(&state.settings_path, &settings).map_err(map_err)?;
    Ok(build_snapshot(&state, &settings))
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    payload: UpdateSettingsPayload,
) -> Result<AppStateSnapshot, String> {
    let mut settings = state.settings.lock().await;

    if payload.reset_models_dir.unwrap_or(false) {
        let dir =
            validate_models_dir(&state.default_models_dir.to_string_lossy()).map_err(map_err)?;
        settings.models_dir = dir.to_string_lossy().into_owned();
    } else if let Some(ref raw_dir) = payload.models_dir {
        let dir = validate_models_dir(raw_dir).map_err(map_err)?;
        settings.models_dir = dir.to_string_lossy().into_owned();
    }

    if let Some(threads) = payload.threads {
        settings.threads = validate_threads(threads).map_err(map_err)?;
    }

    // If the active pack is no longer present in the new models dir, clear selection.
    if let Some(ref active_id) = settings.selected_pack_id {
        let still_present = state
            .catalog
            .get(active_id)
            .and_then(|a| a.safe_installed_filename().ok())
            .is_some_and(|fname| PathBuf::from(&settings.models_dir).join(fname).is_file());
        if !still_present {
            settings.selected_pack_id = None;
            settings.selected_lang_code = None;
        }
    }

    save_settings(&state.settings_path, &settings).map_err(map_err)?;
    Ok(build_snapshot(&state, &settings))
}
