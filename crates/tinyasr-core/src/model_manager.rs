use crate::CoreError;
use crate::catalog::{AssetKind, LanguageInfo, ModelAsset, ModelCatalog};
use flate2::read::GzDecoder;
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::NamedTempFile;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelStatus {
    NotInstalled,
    Downloading,
    Installed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelEntry {
    pub id: String,
    pub kind: AssetKind,
    pub filename: String,
    pub installed_filename: String,
    pub compressed_bytes: u64,
    pub installed_bytes: Option<u64>,
    pub sha256: String,
    pub architecture: Option<String>,
    pub languages: Vec<LanguageInfo>,
    pub status: ModelStatus,
    pub active: bool,
    pub active_lang_code: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStage {
    Downloading,
    Verifying,
    Extracting,
    Completed,
    Cancelled,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub pack_id: String,
    pub stage: DownloadStage,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Default)]
pub struct DownloadRegistry {
    tokens: Mutex<HashMap<String, CancellationToken>>,
}

impl DownloadRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn try_register(&self, pack_id: &str) -> Result<CancellationToken, CoreError> {
        let mut map = self.tokens.lock().await;
        if map.contains_key(pack_id) {
            return Err(CoreError::DownloadInProgress(pack_id.to_string()));
        }
        let token = CancellationToken::new();
        map.insert(pack_id.to_string(), token.clone());
        Ok(token)
    }

    pub async fn cancel(&self, pack_id: &str) -> bool {
        let map = self.tokens.lock().await;
        if let Some(token) = map.get(pack_id) {
            token.cancel();
            true
        } else {
            false
        }
    }

    pub async fn active_ids(&self) -> HashSet<String> {
        self.tokens.lock().await.keys().cloned().collect()
    }

    pub async fn remove(&self, pack_id: &str) {
        self.tokens.lock().await.remove(pack_id);
    }
}

pub fn build_http_client() -> Result<Client, CoreError> {
    Ok(Client::builder()
        .user_agent("tinyasr-desktop/0.1.0")
        .build()?)
}

pub fn installed_path(models_dir: &Path, asset: &ModelAsset) -> Result<PathBuf, CoreError> {
    let fname = asset.safe_installed_filename()?;
    Ok(models_dir.join(fname))
}

pub fn part_path(models_dir: &Path, asset: &ModelAsset) -> Result<PathBuf, CoreError> {
    let fname = asset.safe_filename()?;
    Ok(models_dir.join(format!("{fname}.part")))
}

pub fn list_models(
    catalog: &ModelCatalog,
    models_dir: &Path,
    active_pack_id: Option<&str>,
    active_lang_code: Option<&str>,
    downloading_ids: &HashSet<String>,
) -> Vec<ModelEntry> {
    catalog
        .assets
        .iter()
        .map(|asset| {
            let local_bytes = installed_path(models_dir, asset)
                .ok()
                .and_then(|p| std::fs::metadata(p).ok())
                .filter(|m| m.is_file())
                .map(|m| m.len());
            let is_downloading = downloading_ids.contains(&asset.id);
            let status = if is_downloading {
                ModelStatus::Downloading
            } else if local_bytes.is_some() {
                ModelStatus::Installed
            } else {
                ModelStatus::NotInstalled
            };
            let is_active = asset.kind == AssetKind::Asr
                && local_bytes.is_some()
                && active_pack_id == Some(asset.id.as_str());
            ModelEntry {
                id: asset.id.clone(),
                kind: asset.kind,
                filename: asset.filename.clone(),
                installed_filename: asset.installed_filename.clone(),
                compressed_bytes: asset.compressed_bytes,
                installed_bytes: local_bytes,
                sha256: asset.sha256.clone(),
                architecture: asset.architecture.clone(),
                languages: asset.languages.clone(),
                status,
                active: is_active,
                active_lang_code: is_active
                    .then(|| active_lang_code.map(str::to_string))
                    .flatten(),
            }
        })
        .collect()
}

pub fn total_disk_usage(catalog: &ModelCatalog, models_dir: &Path) -> u64 {
    catalog
        .assets
        .iter()
        .filter_map(|asset| {
            installed_path(models_dir, asset)
                .ok()
                .and_then(|p| std::fs::metadata(p).ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
        })
        .sum()
}

pub fn has_any_installed_asr(catalog: &ModelCatalog, models_dir: &Path) -> bool {
    catalog.assets.iter().any(|asset| {
        asset.kind == AssetKind::Asr
            && installed_path(models_dir, asset)
                .ok()
                .is_some_and(|p| p.is_file())
    })
}

/// Downloads, verifies SHA-256, gunzips, and atomically installs `pack_id`.
/// For ASR packs, automatically fetches `silero_vad.onnx.gz` first if not installed.
pub async fn download_model<F>(
    client: &Client,
    catalog: &ModelCatalog,
    models_dir: &Path,
    registry: &Arc<DownloadRegistry>,
    pack_id: &str,
    on_progress: F,
) -> Result<PathBuf, CoreError>
where
    F: Fn(DownloadProgress) + Send + Sync + 'static,
{
    let asset = catalog
        .get(pack_id)
        .ok_or_else(|| CoreError::UnknownPack(pack_id.to_string()))?
        .clone();

    let token = registry.try_register(&asset.id).await?;
    let on_progress = Arc::new(on_progress);
    let result = async {
        tokio::fs::create_dir_all(models_dir).await?;

        // Auto-fetch required shared Silero VAD alongside the first ASR pack.
        if asset.kind == AssetKind::Asr {
            let vad = catalog.vad_asset()?.clone();
            let vad_dest = installed_path(models_dir, &vad)?;
            if !vad_dest.is_file() {
                if token.is_cancelled() {
                    return Err(CoreError::DownloadCancelled(asset.id.clone()));
                }
                let vad_token = match registry.try_register(&vad.id).await {
                    Ok(t) => Some(t),
                    Err(CoreError::DownloadInProgress(_)) => None,
                    Err(e) => return Err(e),
                };
                if let Some(vt) = vad_token {
                    // Forward parent cancellation to VAD download.
                    let child_cancel = token.clone();
                    let vt_clone = vt.clone();
                    let forward = tokio::spawn(async move {
                        child_cancel.cancelled().await;
                        vt_clone.cancel();
                    });
                    let vad_res =
                        download_single_asset(client, models_dir, &vad, &vt, &on_progress).await;
                    forward.abort();
                    registry.remove(&vad.id).await;
                    vad_res?;
                } else {
                    // Another download is already fetching VAD; wait until it finishes or fails.
                    while registry.active_ids().await.contains(&vad.id) {
                        if token.is_cancelled() {
                            return Err(CoreError::DownloadCancelled(asset.id.clone()));
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    }
                    if !vad_dest.is_file() {
                        download_single_asset(client, models_dir, &vad, &token, &on_progress)
                            .await?;
                    }
                }
            }
        }

        download_single_asset(client, models_dir, &asset, &token, &on_progress).await
    }
    .await;

    registry.remove(&asset.id).await;

    if let Err(ref err) = result {
        let (stage, msg) = match err {
            CoreError::DownloadCancelled(_) => (DownloadStage::Cancelled, None),
            other => (DownloadStage::Error, Some(other.to_string())),
        };
        on_progress(DownloadProgress {
            pack_id: asset.id.clone(),
            stage,
            bytes_downloaded: 0,
            total_bytes: asset.compressed_bytes,
            message: msg,
        });
    }

    result
}

async fn download_single_asset<F>(
    client: &Client,
    models_dir: &Path,
    asset: &ModelAsset,
    token: &CancellationToken,
    on_progress: &Arc<F>,
) -> Result<PathBuf, CoreError>
where
    F: Fn(DownloadProgress) + Send + Sync + 'static,
{
    let dest = installed_path(models_dir, asset)?;
    let part = part_path(models_dir, asset)?;
    let _ = tokio::fs::remove_file(&part).await;

    let resp = tokio::select! {
        _ = token.cancelled() => {
            return Err(CoreError::DownloadCancelled(asset.id.clone()));
        }
        res = client.get(&asset.url).send() => res?.error_for_status()?,
    };

    let total_bytes = resp.content_length().unwrap_or(asset.compressed_bytes);
    let mut file = tokio::fs::File::create(&part).await?;
    let mut hasher = Sha256::new();
    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_emitted: u64 = 0;

    on_progress(DownloadProgress {
        pack_id: asset.id.clone(),
        stage: DownloadStage::Downloading,
        bytes_downloaded: 0,
        total_bytes,
        message: None,
    });

    while let Some(chunk_res) = tokio::select! {
        _ = token.cancelled() => {
            drop(file);
            let _ = tokio::fs::remove_file(&part).await;
            return Err(CoreError::DownloadCancelled(asset.id.clone()));
        }
        next = stream.next() => next,
    } {
        let chunk = match chunk_res {
            Ok(c) => c,
            Err(e) => {
                drop(file);
                let _ = tokio::fs::remove_file(&part).await;
                return Err(CoreError::Network(e));
            }
        };
        if let Err(e) = tokio::io::AsyncWriteExt::write_all(&mut file, &chunk).await {
            drop(file);
            let _ = tokio::fs::remove_file(&part).await;
            return Err(CoreError::Io(e));
        }
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        // Throttle progress events (~128 KiB steps) to avoid flooding the webview.
        if downloaded - last_emitted >= 128 * 1024 || downloaded >= total_bytes {
            last_emitted = downloaded;
            on_progress(DownloadProgress {
                pack_id: asset.id.clone(),
                stage: DownloadStage::Downloading,
                bytes_downloaded: downloaded,
                total_bytes,
                message: None,
            });
        }
    }

    tokio::io::AsyncWriteExt::flush(&mut file).await?;
    drop(file);

    on_progress(DownloadProgress {
        pack_id: asset.id.clone(),
        stage: DownloadStage::Verifying,
        bytes_downloaded: downloaded,
        total_bytes,
        message: None,
    });

    let actual_sha = hex::encode(hasher.finalize());
    if !actual_sha.eq_ignore_ascii_case(&asset.sha256) {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(CoreError::ChecksumMismatch {
            pack_id: asset.id.clone(),
            expected: asset.sha256.clone(),
            actual: actual_sha,
        });
    }

    if token.is_cancelled() {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(CoreError::DownloadCancelled(asset.id.clone()));
    }

    on_progress(DownloadProgress {
        pack_id: asset.id.clone(),
        stage: DownloadStage::Extracting,
        bytes_downloaded: downloaded,
        total_bytes,
        message: None,
    });

    let part_clone = part.clone();
    let dest_clone = dest.clone();
    let models_dir_clone = models_dir.to_path_buf();
    let token_clone = token.clone();
    let pack_id_clone = asset.id.clone();

    let extract_res = tokio::task::spawn_blocking(move || {
        extract_gzip_atomic(
            &part_clone,
            &dest_clone,
            &models_dir_clone,
            &token_clone,
            &pack_id_clone,
        )
    })
    .await
    .map_err(|e| CoreError::Task(e.to_string()))?;

    let _ = tokio::fs::remove_file(&part).await;
    extract_res?;

    on_progress(DownloadProgress {
        pack_id: asset.id.clone(),
        stage: DownloadStage::Completed,
        bytes_downloaded: downloaded,
        total_bytes,
        message: None,
    });

    Ok(dest)
}

fn extract_gzip_atomic(
    gz_path: &Path,
    dest_path: &Path,
    models_dir: &Path,
    token: &CancellationToken,
    pack_id: &str,
) -> Result<(), CoreError> {
    let input = File::open(gz_path)?;
    let mut decoder = GzDecoder::new(BufReader::new(input));
    let tmp = NamedTempFile::new_in(models_dir)?;
    let mut writer = BufWriter::new(tmp.as_file());
    let mut buf = [0u8; 64 * 1024];

    loop {
        if token.is_cancelled() {
            return Err(CoreError::DownloadCancelled(pack_id.to_string()));
        }
        let n = decoder.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
    }
    writer.flush()?;
    drop(writer);
    tmp.as_file().sync_all()?;
    tmp.persist(dest_path).map_err(|e| CoreError::Io(e.error))?;
    Ok(())
}

/// Deletes an installed model file and reports whether it existed.
/// Refuses to delete `silero_vad` while any ASR pack remains installed.
pub fn delete_model(
    catalog: &ModelCatalog,
    models_dir: &Path,
    pack_id: &str,
) -> Result<bool, CoreError> {
    let asset = catalog
        .get(pack_id)
        .ok_or_else(|| CoreError::UnknownPack(pack_id.to_string()))?;

    if asset.kind == AssetKind::Vad && has_any_installed_asr(catalog, models_dir) {
        return Err(CoreError::VadInUse(pack_id.to_string()));
    }

    let dest = installed_path(models_dir, asset)?;
    let existed = dest.is_file();
    if existed {
        std::fs::remove_file(&dest)?;
    }
    if let Ok(part) = part_path(models_dir, asset) {
        let _ = std::fs::remove_file(part);
    }
    Ok(existed)
}
