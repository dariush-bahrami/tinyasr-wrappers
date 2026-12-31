use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub const MIN_THREADS: u32 = 1;
pub const MAX_THREADS: u32 = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub models_dir: String,
    pub threads: u32,
    #[serde(default)]
    pub selected_pack_id: Option<String>,
    #[serde(default)]
    pub selected_lang_code: Option<String>,
}

impl AppSettings {
    pub fn with_defaults(default_models_dir: &Path) -> Self {
        Self {
            models_dir: default_models_dir.to_string_lossy().into_owned(),
            threads: default_threads(),
            selected_pack_id: None,
            selected_lang_code: None,
        }
    }
}

/// Returns `min(4, hw.perflevel0.physicalcpu)` on Apple Silicon macOS,
/// falling back to `min(4, available_parallelism)` (at least 1).
pub fn default_threads() -> u32 {
    let cores = apple_silicon_perf_cores().unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(4)
    });
    cores.clamp(MIN_THREADS, 4)
}

#[cfg(target_os = "macos")]
fn apple_silicon_perf_cores() -> Option<u32> {
    let out = std::process::Command::new("sysctl")
        .args(["-n", "hw.perflevel0.physicalcpu"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let val = String::from_utf8(out.stdout)
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()?;
    (val > 0).then_some(val)
}

#[cfg(not(target_os = "macos"))]
fn apple_silicon_perf_cores() -> Option<u32> {
    None
}

pub fn validate_threads(threads: u32) -> Result<u32, CoreError> {
    if !(MIN_THREADS..=MAX_THREADS).contains(&threads) {
        return Err(CoreError::InvalidThreads(threads));
    }
    Ok(threads)
}

pub fn validate_models_dir(raw: &str) -> Result<PathBuf, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidModelsDir {
            path: raw.to_string(),
            reason: "path cannot be empty".to_string(),
        });
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(CoreError::InvalidModelsDir {
            path: raw.to_string(),
            reason: "path must be absolute".to_string(),
        });
    }
    std::fs::create_dir_all(&path).map_err(|e| CoreError::InvalidModelsDir {
        path: raw.to_string(),
        reason: e.to_string(),
    })?;
    // Verify writability with a temporary probe file.
    let probe = NamedTempFile::new_in(&path).map_err(|e| CoreError::InvalidModelsDir {
        path: raw.to_string(),
        reason: format!("directory is not writable: {e}"),
    })?;
    drop(probe);
    Ok(path)
}

pub fn load_settings(
    settings_path: &Path,
    default_models_dir: &Path,
) -> Result<AppSettings, CoreError> {
    if !settings_path.exists() {
        return Ok(AppSettings::with_defaults(default_models_dir));
    }
    let raw = std::fs::read_to_string(settings_path)?;
    let mut settings: AppSettings = serde_json::from_str(&raw)?;
    if !(MIN_THREADS..=MAX_THREADS).contains(&settings.threads) {
        settings.threads = default_threads();
    }
    if settings.models_dir.trim().is_empty() || !Path::new(&settings.models_dir).is_absolute() {
        settings.models_dir = default_models_dir.to_string_lossy().into_owned();
    }
    Ok(settings)
}

pub fn save_settings(settings_path: &Path, settings: &AppSettings) -> Result<(), CoreError> {
    validate_threads(settings.threads)?;
    if let Some(parent) = settings_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let parent = settings_path.parent().unwrap_or_else(|| Path::new("."));
    let mut tmp = NamedTempFile::new_in(parent)?;
    let json = serde_json::to_vec_pretty(settings)?;
    tmp.write_all(&json)?;
    tmp.write_all(b"\n")?;
    tmp.as_file().sync_all()?;
    tmp.persist(settings_path)
        .map_err(|e| CoreError::Io(e.error))?;
    Ok(())
}
