use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tinyasr::{DEFAULT_BEAM, Models, SAMPLE_RATE, Transcription, Word};
use tokio_util::sync::CancellationToken;

/// Chunk size (~2 seconds at 16 kHz) fed per `push()` call so cancellation stays responsive.
const PUSH_CHUNK_SAMPLES: usize = (SAMPLE_RATE as usize) * 2;
/// Pause gap threshold (seconds) used to break segments for readable optional timestamps.
const SEGMENT_PAUSE_SECS: f32 = 1.2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptWord {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub join: bool,
}

impl From<Word> for TranscriptWord {
    fn from(w: Word) -> Self {
        Self {
            text: w.text,
            start: w.start,
            end: w.end,
            join: w.join,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start: f32,
    pub end: f32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptResult {
    pub file_path: String,
    pub file_name: String,
    pub pack_id: String,
    pub lang_code: String,
    pub text: String,
    pub segments: Vec<TranscriptSegment>,
    pub duration_secs: f32,
    pub elapsed_secs: f32,
    pub realtime_factor: f32,
    pub created_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptionStage {
    Decoding,
    LoadingModel,
    Transcribing,
    Completed,
    Cancelled,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptionProgress {
    pub stage: TranscriptionStage,
    pub progress: f32,
    pub position_secs: f32,
    pub duration_secs: f32,
    pub file_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<TranscriptResult>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheKey {
    pub pack_id: String,
    pub asr_path: PathBuf,
    pub vad_path: PathBuf,
    pub threads: u32,
}

struct CachedModel {
    key: CacheKey,
    models: Arc<Models>,
}

/// Keeps one loaded `tinyasr::Models` instance warm in memory for fast repeated runs.
#[derive(Default)]
pub struct ModelCache {
    cached: Option<CachedModel>,
}

impl ModelCache {
    pub fn new() -> Self {
        Self { cached: None }
    }

    pub fn matches(&self, key: &CacheKey) -> bool {
        self.cached.as_ref().is_some_and(|c| &c.key == key)
    }

    pub fn is_loaded(&self) -> bool {
        self.cached.is_some()
    }

    pub fn invalidate(&mut self) {
        self.cached = None;
    }

    pub fn invalidate_if_pack(&mut self, pack_id: &str) {
        if self
            .cached
            .as_ref()
            .is_some_and(|c| c.key.pack_id == pack_id)
        {
            self.cached = None;
        }
    }

    /// Returns `(models, loaded_fresh)` reusing the cached instance when the key matches.
    pub fn get_or_load(&mut self, key: CacheKey) -> Result<(Arc<Models>, bool), CoreError> {
        if let Some(ref entry) = self.cached
            && entry.key == key
        {
            return Ok((Arc::clone(&entry.models), false));
        }

        // Drop previous model before loading the new one to avoid peaking RAM with two models.
        self.cached = None;

        let mut models = Models::load_file(&key.asr_path, &key.vad_path)
            .map_err(|e| CoreError::ModelLoad(e.to_string()))?;
        models.set_threads(key.threads as usize);
        let arc = Arc::new(models);
        self.cached = Some(CachedModel {
            key,
            models: Arc::clone(&arc),
        });
        Ok((arc, true))
    }
}

/// Formats words into clean text while honoring `Word::join` (no spurious spaces for CJK/Khmer).
pub fn format_words(words: &[TranscriptWord]) -> String {
    let mut out = String::new();
    for word in words {
        let piece = word.text.trim();
        if piece.is_empty() {
            continue;
        }
        if !out.is_empty() && !word.join {
            out.push(' ');
        }
        out.push_str(piece);
    }
    out
}

/// Groups recognized words into readable segments on sentence punctuation or long pauses.
pub fn build_segments(words: &[TranscriptWord]) -> Vec<TranscriptSegment> {
    let mut segments = Vec::new();
    let mut current: Vec<TranscriptWord> = Vec::new();

    for word in words {
        if word.text.trim().is_empty() {
            continue;
        }
        if let Some(prev) = current.last() {
            let pause = word.start - prev.end;
            if pause >= SEGMENT_PAUSE_SECS {
                segments.push(flush_segment(&current));
                current.clear();
            }
        }
        let ends_sentence = ends_with_sentence_punctuation(&word.text);
        current.push(word.clone());
        if ends_sentence {
            segments.push(flush_segment(&current));
            current.clear();
        }
    }

    if !current.is_empty() {
        segments.push(flush_segment(&current));
    }

    segments
}

fn flush_segment(words: &[TranscriptWord]) -> TranscriptSegment {
    let start = words.first().map(|w| w.start).unwrap_or(0.0);
    let end = words.last().map(|w| w.end).unwrap_or(start);
    TranscriptSegment {
        start,
        end,
        text: format_words(words),
    }
}

fn ends_with_sentence_punctuation(text: &str) -> bool {
    text.trim_end()
        .chars()
        .last()
        .is_some_and(|c| matches!(c, '.' | '!' | '?' | '؟' | '۔' | '。' | '！' | '？'))
}

pub struct TranscribeRequest<'a> {
    pub models: &'a Models,
    pub pack_id: &'a str,
    pub lang_code: &'a str,
    pub file_path: &'a Path,
    pub samples: &'a [f32],
    pub duration_secs: f32,
}

/// Runs full-context `tinyasr::Transcription` over mono 16 kHz PCM samples with chunked progress.
pub fn transcribe_samples<F>(
    req: TranscribeRequest<'_>,
    cancel: &CancellationToken,
    mut on_progress: F,
) -> Result<TranscriptResult, CoreError>
where
    F: FnMut(TranscriptionProgress),
{
    let file_name = req
        .file_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "audio".to_string());

    let started = Instant::now();
    let mut tx = Transcription::new(req.models, req.lang_code, DEFAULT_BEAM)
        .map_err(CoreError::Transcription)?;

    let mut committed: Vec<TranscriptWord> = Vec::new();
    let total_samples = req.samples.len().max(1);
    let mut processed_samples = 0usize;

    for chunk in req.samples.chunks(PUSH_CHUNK_SAMPLES) {
        if cancel.is_cancelled() {
            return Err(CoreError::TranscriptionCancelled);
        }
        tx.push(chunk);
        drain_events(&mut tx, &mut committed);
        processed_samples += chunk.len();

        let pos = tx
            .position()
            .max(processed_samples as f32 / SAMPLE_RATE as f32);
        let pct = (processed_samples as f32 / total_samples as f32).clamp(0.0, 0.95);
        on_progress(TranscriptionProgress {
            stage: TranscriptionStage::Transcribing,
            progress: pct,
            position_secs: pos.min(req.duration_secs),
            duration_secs: req.duration_secs,
            file_name: file_name.clone(),
            message: None,
            result: None,
        });
    }

    if cancel.is_cancelled() {
        return Err(CoreError::TranscriptionCancelled);
    }

    tx.finish();
    drain_events(&mut tx, &mut committed);

    let elapsed_secs = started.elapsed().as_secs_f32().max(0.001);
    let realtime_factor = req.duration_secs / elapsed_secs;
    let text = format_words(&committed);
    let segments = build_segments(&committed);
    let created_at_ms = now_ms();

    Ok(TranscriptResult {
        file_path: req.file_path.to_string_lossy().into_owned(),
        file_name,
        pack_id: req.pack_id.to_string(),
        lang_code: req.lang_code.to_string(),
        text,
        segments,
        duration_secs: req.duration_secs,
        elapsed_secs,
        realtime_factor,
        created_at_ms,
    })
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn drain_events(tx: &mut Transcription<'_>, committed: &mut Vec<TranscriptWord>) {
    for words in tx.by_ref() {
        committed.extend(words.into_iter().map(TranscriptWord::from));
    }
}
