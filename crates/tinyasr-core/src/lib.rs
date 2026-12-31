#![deny(unsafe_code)]

pub mod audio;
pub mod catalog;
pub mod live;
pub mod mic;
pub mod model_manager;
pub mod settings;
pub mod transcribe;

use thiserror::Error;

pub const PINNED_HF_REPO: &str = "TelegramMessenger/TinyASR";
pub const PINNED_HF_REVISION: &str = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239";
pub const PINNED_RUNTIME_COMMIT: &str = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";
pub const SILERO_VAD_ID: &str = "silero_vad";

/// Returns the vendored `tinyasr` runtime API version (expected: `10`).
pub fn tinyasr_api_version() -> u32 {
    tinyasr::version()
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("failed to parse model catalog: {0}")]
    CatalogParse(String),

    #[error("unknown model pack: {0}")]
    UnknownPack(String),

    #[error("invalid model filename: {0}")]
    InvalidFilename(String),

    #[error("model pack is not installed: {0}")]
    PackNotInstalled(String),

    #[error("cannot select language for non-ASR asset: {0}")]
    NotAsrPack(String),

    #[error(
        "invalid language code `{code}` for pack `{pack_id}` (API v10 requires exactly one supported code)"
    )]
    InvalidLanguageCode { pack_id: String, code: String },

    #[error("download already in progress for `{0}`")]
    DownloadInProgress(String),

    #[error("download cancelled for `{0}`")]
    DownloadCancelled(String),

    #[error("checksum mismatch for `{pack_id}`: expected {expected}, got {actual}")]
    ChecksumMismatch {
        pack_id: String,
        expected: String,
        actual: String,
    },

    #[error("cannot delete `{0}` while ASR models are still installed")]
    VadInUse(String),

    #[error("invalid models directory `{path}`: {reason}")]
    InvalidModelsDir { path: String, reason: String },

    #[error("invalid thread count {0}: must be between 1 and 64")]
    InvalidThreads(u32),

    #[error("could not decode audio file: {0}")]
    AudioDecode(String),

    #[error("microphone error: {0}")]
    Microphone(String),

    #[error("model load failed: {0}")]
    ModelLoad(String),

    #[error("transcription failed: {0}")]
    Transcription(String),

    #[error("another transcription is already running")]
    TranscriptionInProgress,

    #[error("transcription cancelled")]
    TranscriptionCancelled,

    #[error("invalid output path: {0}")]
    InvalidOutputPath(String),

    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("task error: {0}")]
    Task(String),
}
