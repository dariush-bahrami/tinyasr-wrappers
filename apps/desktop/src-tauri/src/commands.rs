use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};
use tauri::{AppHandle, Emitter, State};
use tempfile::NamedTempFile;
use tinyasr_core::audio::decode_to_mono_16k;
use tinyasr_core::catalog::ModelCatalog;
use tinyasr_core::live::{LiveSessionRequest, LiveStage, LiveTranscriptEvent, run_live_session};
use tinyasr_core::mic::{
    AudioInputDevice, MicStreamHandle, list_input_devices as core_list_input_devices,
    start_mic_capture,
};
use tinyasr_core::model_manager::{
    DownloadRegistry, ModelEntry, delete_model as core_delete_model,
    download_model as core_download_model, installed_path, list_models as core_list_models,
    total_disk_usage,
};
use tinyasr_core::settings::{
    AppSettings, default_threads, save_settings, validate_models_dir, validate_threads,
};
use tinyasr_core::transcribe::{
    CacheKey, ModelCache, TranscribeRequest, TranscriptionProgress, TranscriptionStage,
    transcribe_samples,
};
use tinyasr_core::{
    CoreError, PINNED_HF_REPO, PINNED_HF_REVISION, PINNED_RUNTIME_COMMIT, tinyasr_api_version,
};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

pub const DOWNLOAD_PROGRESS_EVENT: &str = "model-download-progress";
pub const TRANSCRIPTION_PROGRESS_EVENT: &str = "transcription-progress";
pub const LIVE_TRANSCRIPTION_EVENT: &str = "live-transcription-event";

pub struct AppState {
    pub catalog: Arc<ModelCatalog>,
    pub http_client: Client,
    pub downloads: Arc<DownloadRegistry>,
    pub settings: Mutex<AppSettings>,
    pub settings_path: PathBuf,
    pub default_models_dir: PathBuf,
    pub model_cache: Arc<StdMutex<ModelCache>>,
    pub active_transcription: Arc<Mutex<Option<CancellationToken>>>,
    pub active_mic: Arc<Mutex<Option<MicStreamHandle>>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStateSnapshot {
    pub platform: String,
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
        platform: std::env::consts::OS.to_string(),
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
    if state.active_transcription.lock().await.is_some() {
        return Err(
            "Stop the active transcription or recording before deleting a model.".to_string(),
        );
    }
    let mut settings = state.settings.lock().await;
    let models_dir = PathBuf::from(&settings.models_dir);
    core_delete_model(&state.catalog, &models_dir, &pack_id).map_err(map_err)?;

    if let Ok(mut cache) = state.model_cache.lock() {
        cache.invalidate_if_pack(&pack_id);
    }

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
    if state.active_transcription.lock().await.is_some() {
        return Err(
            "Stop the active transcription or recording before changing settings.".to_string(),
        );
    }
    let mut settings = state.settings.lock().await;
    let prev_dir = settings.models_dir.clone();
    let prev_threads = settings.threads;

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

    if (settings.models_dir != prev_dir || settings.threads != prev_threads)
        && let Ok(mut cache) = state.model_cache.lock()
    {
        cache.invalidate();
    }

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

#[tauri::command]
pub async fn open_models_folder(state: State<'_, AppState>) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        let _ = state;
        return Err("Opening the private models folder is not supported on Android.".to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let dir = {
            let settings = state.settings.lock().await;
            PathBuf::from(&settings.models_dir)
        };
        std::fs::create_dir_all(&dir).map_err(|e| CoreError::Io(e).to_string())?;

        #[cfg(target_os = "macos")]
        let mut cmd = {
            let mut c = std::process::Command::new("open");
            c.arg(&dir);
            c
        };
        #[cfg(target_os = "windows")]
        let mut cmd = {
            let mut c = std::process::Command::new("explorer");
            c.arg(&dir);
            c
        };
        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        let mut cmd = {
            let mut c = std::process::Command::new("xdg-open");
            c.arg(&dir);
            c
        };

        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("failed to open models folder: {e}"))
    }
}

#[tauri::command]
pub async fn transcribe_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
) -> Result<(), String> {
    let (pack_id, lang_code, asr_path, vad_path, threads) = {
        let settings = state.settings.lock().await;
        let pack_id = settings.selected_pack_id.clone().ok_or_else(|| {
            "Select an installed model and language before transcribing.".to_string()
        })?;
        let lang_code = settings
            .selected_lang_code
            .clone()
            .ok_or_else(|| "Select a language variant before transcribing.".to_string())?;

        state
            .catalog
            .validate_language_selection(&pack_id, &lang_code)
            .map_err(map_err)?;

        let models_dir = PathBuf::from(&settings.models_dir);
        let asr_asset = state
            .catalog
            .get(&pack_id)
            .ok_or_else(|| CoreError::UnknownPack(pack_id.clone()).to_string())?;
        let asr_path = installed_path(&models_dir, asr_asset).map_err(map_err)?;
        if !asr_path.is_file() {
            return Err(CoreError::PackNotInstalled(pack_id).to_string());
        }
        let vad_asset = state.catalog.vad_asset().map_err(map_err)?;
        let vad_path = installed_path(&models_dir, vad_asset).map_err(map_err)?;
        if !vad_path.is_file() {
            return Err(
                "Silero VAD file is missing. Reinstall the model pack from Models.".to_string(),
            );
        }

        (pack_id, lang_code, asr_path, vad_path, settings.threads)
    };

    let path = PathBuf::from(&file_path);
    if !path.is_file() {
        return Err(CoreError::AudioDecode(format!("file not found: {file_path}")).to_string());
    }

    let token = {
        let mut active = state.active_transcription.lock().await;
        if active.is_some() {
            return Err(CoreError::TranscriptionInProgress.to_string());
        }
        let t = CancellationToken::new();
        *active = Some(t.clone());
        t
    };

    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "audio".to_string());
    let model_cache = Arc::clone(&state.model_cache);
    let active_slot = Arc::clone(&state.active_transcription);

    tauri::async_runtime::spawn(async move {
        let app_for_job = app.clone();
        let file_name_job = file_name.clone();
        let token_job = token.clone();

        let join_res = tokio::task::spawn_blocking(move || -> Result<_, CoreError> {
            let _ = app_for_job.emit(
                TRANSCRIPTION_PROGRESS_EVENT,
                TranscriptionProgress {
                    stage: TranscriptionStage::Decoding,
                    progress: 0.0,
                    position_secs: 0.0,
                    duration_secs: 0.0,
                    file_name: file_name_job.clone(),
                    message: None,
                    result: None,
                },
            );

            let decoded = decode_to_mono_16k(&path)?;
            if token_job.is_cancelled() {
                return Err(CoreError::TranscriptionCancelled);
            }

            let key = CacheKey {
                pack_id: pack_id.clone(),
                asr_path,
                vad_path,
                threads,
            };
            let models = {
                let mut cache = model_cache
                    .lock()
                    .map_err(|_| CoreError::Task("model cache lock poisoned".to_string()))?;
                if !cache.matches(&key) {
                    let _ = app_for_job.emit(
                        TRANSCRIPTION_PROGRESS_EVENT,
                        TranscriptionProgress {
                            stage: TranscriptionStage::LoadingModel,
                            progress: 0.0,
                            position_secs: 0.0,
                            duration_secs: decoded.duration_secs,
                            file_name: file_name_job.clone(),
                            message: None,
                            result: None,
                        },
                    );
                }
                cache.get_or_load(key)?.0
            };

            if token_job.is_cancelled() {
                return Err(CoreError::TranscriptionCancelled);
            }

            let app_emit = app_for_job.clone();
            let result = transcribe_samples(
                TranscribeRequest {
                    models: &models,
                    pack_id: &pack_id,
                    lang_code: &lang_code,
                    file_path: &path,
                    samples: &decoded.samples,
                    duration_secs: decoded.duration_secs,
                },
                &token_job,
                move |p| {
                    let _ = app_emit.emit(TRANSCRIPTION_PROGRESS_EVENT, p);
                },
            )?;
            Ok(result)
        })
        .await;

        {
            let mut active = active_slot.lock().await;
            *active = None;
        }

        match join_res {
            Ok(Ok(result)) => {
                let _ = app.emit(
                    TRANSCRIPTION_PROGRESS_EVENT,
                    TranscriptionProgress {
                        stage: TranscriptionStage::Completed,
                        progress: 1.0,
                        position_secs: result.duration_secs,
                        duration_secs: result.duration_secs,
                        file_name,
                        message: None,
                        result: Some(result),
                    },
                );
            }
            Ok(Err(CoreError::TranscriptionCancelled)) => {
                let _ = app.emit(
                    TRANSCRIPTION_PROGRESS_EVENT,
                    TranscriptionProgress {
                        stage: TranscriptionStage::Cancelled,
                        progress: 0.0,
                        position_secs: 0.0,
                        duration_secs: 0.0,
                        file_name,
                        message: None,
                        result: None,
                    },
                );
            }
            Ok(Err(err)) => {
                let _ = app.emit(
                    TRANSCRIPTION_PROGRESS_EVENT,
                    TranscriptionProgress {
                        stage: TranscriptionStage::Error,
                        progress: 0.0,
                        position_secs: 0.0,
                        duration_secs: 0.0,
                        file_name,
                        message: Some(err.to_string()),
                        result: None,
                    },
                );
            }
            Err(err) => {
                let _ = app.emit(
                    TRANSCRIPTION_PROGRESS_EVENT,
                    TranscriptionProgress {
                        stage: TranscriptionStage::Error,
                        progress: 0.0,
                        position_secs: 0.0,
                        duration_secs: 0.0,
                        file_name,
                        message: Some(format!("transcription task failed: {err}")),
                        result: None,
                    },
                );
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn cancel_transcription(state: State<'_, AppState>) -> Result<bool, String> {
    let active = state.active_transcription.lock().await;
    if let Some(ref token) = *active {
        token.cancel();
        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
pub async fn list_input_devices() -> Result<Vec<AudioInputDevice>, String> {
    tokio::task::spawn_blocking(core_list_input_devices)
        .await
        .map_err(|e| format!("failed to list microphones: {e}"))?
        .map_err(map_err)
}

#[tauri::command]
pub async fn start_live_transcription(
    app: AppHandle,
    state: State<'_, AppState>,
    device_id: Option<String>,
) -> Result<(), String> {
    let (pack_id, lang_code, asr_path, vad_path, threads) = {
        let settings = state.settings.lock().await;
        let pack_id = settings.selected_pack_id.clone().ok_or_else(|| {
            "Select an installed model and language before recording.".to_string()
        })?;
        let lang_code = settings
            .selected_lang_code
            .clone()
            .ok_or_else(|| "Select a language variant before recording.".to_string())?;

        state
            .catalog
            .validate_language_selection(&pack_id, &lang_code)
            .map_err(map_err)?;

        let models_dir = PathBuf::from(&settings.models_dir);
        let asr_asset = state
            .catalog
            .get(&pack_id)
            .ok_or_else(|| CoreError::UnknownPack(pack_id.clone()).to_string())?;
        let asr_path = installed_path(&models_dir, asr_asset).map_err(map_err)?;
        if !asr_path.is_file() {
            return Err(CoreError::PackNotInstalled(pack_id).to_string());
        }
        let vad_asset = state.catalog.vad_asset().map_err(map_err)?;
        let vad_path = installed_path(&models_dir, vad_asset).map_err(map_err)?;
        if !vad_path.is_file() {
            return Err(
                "Silero VAD file is missing. Reinstall the model pack from Models.".to_string(),
            );
        }

        (pack_id, lang_code, asr_path, vad_path, settings.threads)
    };

    let token = {
        let mut active = state.active_transcription.lock().await;
        if active.is_some() {
            return Err(CoreError::TranscriptionInProgress.to_string());
        }
        let t = CancellationToken::new();
        *active = Some(t.clone());
        t
    };

    let capture = match start_mic_capture(device_id.as_deref()) {
        Ok(c) => c,
        Err(err) => {
            let mut active = state.active_transcription.lock().await;
            *active = None;
            return Err(err.to_string());
        }
    };

    let device_name = capture.handle.device_name.clone();
    let source_sample_rate = capture.handle.sample_rate;
    let source_channels = capture.handle.channels;
    {
        let mut mic_slot = state.active_mic.lock().await;
        *mic_slot = Some(capture.handle);
    }

    let model_cache = Arc::clone(&state.model_cache);
    let active_slot = Arc::clone(&state.active_transcription);
    let mic_slot = Arc::clone(&state.active_mic);
    let sample_rx = capture.sample_rx;
    let error_rx = capture.error_rx;

    tauri::async_runtime::spawn(async move {
        let app_job = app.clone();
        let device_job = device_name.clone();
        let token_job = token.clone();

        let join_res = tokio::task::spawn_blocking(move || -> Result<_, CoreError> {
            let key = CacheKey {
                pack_id: pack_id.clone(),
                asr_path,
                vad_path,
                threads,
            };
            let models = {
                let mut cache = model_cache
                    .lock()
                    .map_err(|_| CoreError::Task("model cache lock poisoned".to_string()))?;
                if !cache.matches(&key) {
                    let _ = app_job.emit(
                        LIVE_TRANSCRIPTION_EVENT,
                        LiveTranscriptEvent {
                            stage: LiveStage::LoadingModel,
                            committed_text: String::new(),
                            partial_text: String::new(),
                            level: 0.0,
                            duration_secs: 0.0,
                            device_name: device_job.clone(),
                            silence_warning: false,
                            message: None,
                            result: None,
                        },
                    );
                }
                cache.get_or_load(key)?.0
            };

            let app_emit = app_job.clone();
            run_live_session(
                LiveSessionRequest {
                    models: &models,
                    pack_id: &pack_id,
                    lang_code: &lang_code,
                    device_name: &device_job,
                    source_sample_rate,
                    source_channels,
                },
                &sample_rx,
                &error_rx,
                &token_job,
                move |event| {
                    let _ = app_emit.emit(LIVE_TRANSCRIPTION_EVENT, event);
                },
            )
        })
        .await;

        // Release hardware mic and active job slot regardless of outcome.
        {
            let mut mic = mic_slot.lock().await;
            *mic = None;
        }
        {
            let mut active = active_slot.lock().await;
            *active = None;
        }

        match join_res {
            Ok(Ok(result)) => {
                let _ = app.emit(
                    LIVE_TRANSCRIPTION_EVENT,
                    LiveTranscriptEvent {
                        stage: LiveStage::Completed,
                        committed_text: result.text.clone(),
                        partial_text: String::new(),
                        level: 0.0,
                        duration_secs: result.duration_secs,
                        device_name,
                        silence_warning: false,
                        message: None,
                        result: Some(result),
                    },
                );
            }
            Ok(Err(err)) => {
                let _ = app.emit(
                    LIVE_TRANSCRIPTION_EVENT,
                    LiveTranscriptEvent {
                        stage: LiveStage::Error,
                        committed_text: String::new(),
                        partial_text: String::new(),
                        level: 0.0,
                        duration_secs: 0.0,
                        device_name,
                        silence_warning: false,
                        message: Some(err.to_string()),
                        result: None,
                    },
                );
            }
            Err(err) => {
                let _ = app.emit(
                    LIVE_TRANSCRIPTION_EVENT,
                    LiveTranscriptEvent {
                        stage: LiveStage::Error,
                        committed_text: String::new(),
                        partial_text: String::new(),
                        level: 0.0,
                        duration_secs: 0.0,
                        device_name,
                        silence_warning: false,
                        message: Some(format!("live transcription task failed: {err}")),
                        result: None,
                    },
                );
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn stop_live_transcription(state: State<'_, AppState>) -> Result<bool, String> {
    let stopped_mic = {
        let mut mic = state.active_mic.lock().await;
        mic.take().is_some()
    };
    let cancelled = {
        let active = state.active_transcription.lock().await;
        if let Some(ref token) = *active {
            token.cancel();
            true
        } else {
            false
        }
    };
    Ok(stopped_mic || cancelled)
}

#[tauri::command]
pub async fn write_transcript_file(path: String, content: String) -> Result<(), String> {
    let dest = PathBuf::from(path.trim());
    if !dest.is_absolute() {
        return Err(CoreError::InvalidOutputPath("path must be absolute".to_string()).to_string());
    }
    let parent = dest.parent().ok_or_else(|| {
        CoreError::InvalidOutputPath("missing parent directory".to_string()).to_string()
    })?;
    std::fs::create_dir_all(parent).map_err(|e| CoreError::Io(e).to_string())?;

    let mut tmp = NamedTempFile::new_in(parent).map_err(|e| CoreError::Io(e).to_string())?;
    tmp.write_all(content.as_bytes())
        .map_err(|e| CoreError::Io(e).to_string())?;
    tmp.as_file()
        .sync_all()
        .map_err(|e| CoreError::Io(e).to_string())?;
    tmp.persist(&dest)
        .map_err(|e| CoreError::Io(e.error).to_string())?;
    Ok(())
}
