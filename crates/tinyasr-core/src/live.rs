use crate::CoreError;
use crate::mic::{ChunkResampler, RawAudioChunk, rms_level};
use crate::transcribe::{TranscriptResult, TranscriptWord, build_segments, format_words, now_ms};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use tinyasr::{Event, Models, Options, SAMPLE_RATE, Session};
use tokio_util::sync::CancellationToken;

/// Batch target (~320 ms at 16 kHz) matching `tinyasr`'s streaming chunk size.
const LIVE_BATCH_SAMPLES: usize = (SAMPLE_RATE as usize) * 32 / 100;
/// Timeout waiting for audio frames so stop checks and level ticks stay responsive.
const RECV_TIMEOUT: Duration = Duration::from_millis(40);
/// Minimum interval between level-only UI updates (~20 Hz).
const LEVEL_EMIT_INTERVAL: Duration = Duration::from_millis(50);
/// RMS threshold below which audio is considered digitally silent.
const SILENCE_RMS_THRESHOLD: f32 = 0.0005;
/// Sustained pure-silence duration before surfacing a non-blocking mic guidance flag.
const SILENCE_WARNING_SECS: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveStage {
    LoadingModel,
    Listening,
    Finalizing,
    Completed,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveTranscriptEvent {
    pub stage: LiveStage,
    pub committed_text: String,
    pub partial_text: String,
    pub level: f32,
    pub duration_secs: f32,
    pub device_name: String,
    pub silence_warning: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<TranscriptResult>,
}

/// Accumulates streaming `tinyasr::Event` updates into finalized and live partial text.
#[derive(Debug, Clone, Default)]
pub struct LiveTranscriptState {
    committed_words: Vec<TranscriptWord>,
    partial_open: Vec<TranscriptWord>,
    partial_tail: Vec<TranscriptWord>,
}

impl LiveTranscriptState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies events emitted by `Session::push()` or `Session::finish()`.
    /// Returns `true` when visible committed or partial text changed.
    pub fn apply_events(&mut self, events: Vec<Event>) -> bool {
        let mut changed = false;
        for event in events {
            match event {
                Event::Commit(words) => {
                    if !words.is_empty() {
                        self.committed_words
                            .extend(words.into_iter().map(TranscriptWord::from));
                        changed = true;
                    }
                }
                Event::Replace(words) => {
                    self.committed_words = words.into_iter().map(TranscriptWord::from).collect();
                    changed = true;
                }
                Event::Partial { open, tail } => {
                    let next_open: Vec<TranscriptWord> =
                        open.into_iter().map(TranscriptWord::from).collect();
                    let next_tail: Vec<TranscriptWord> =
                        tail.into_iter().map(TranscriptWord::from).collect();
                    if self.partial_open != next_open || self.partial_tail != next_tail {
                        self.partial_open = next_open;
                        self.partial_tail = next_tail;
                        changed = true;
                    }
                }
                Event::Eou { .. } => {}
            }
        }
        changed
    }

    pub fn committed_text(&self) -> String {
        format_words(&self.committed_words)
    }

    pub fn partial_text(&self) -> String {
        let mut combined = Vec::with_capacity(self.partial_open.len() + self.partial_tail.len());
        combined.extend(self.partial_open.iter().cloned());
        combined.extend(self.partial_tail.iter().cloned());
        format_words(&combined)
    }

    pub fn committed_words(&self) -> &[TranscriptWord] {
        &self.committed_words
    }

    pub fn into_result(
        self,
        pack_id: &str,
        lang_code: &str,
        duration_secs: f32,
        elapsed_secs: f32,
    ) -> TranscriptResult {
        let text = format_words(&self.committed_words);
        let segments = build_segments(&self.committed_words);
        let safe_elapsed = elapsed_secs.max(0.001);
        let file_name = format!("Live Recording ({})", format_recording_stamp(duration_secs));
        TranscriptResult {
            file_path: String::new(),
            file_name,
            pack_id: pack_id.to_string(),
            lang_code: lang_code.to_string(),
            text,
            segments,
            duration_secs,
            elapsed_secs: safe_elapsed,
            realtime_factor: duration_secs / safe_elapsed,
            created_at_ms: now_ms(),
        }
    }
}

fn format_recording_stamp(duration_secs: f32) -> String {
    let total = duration_secs.max(0.0).floor() as u64;
    let mins = total / 60;
    let secs = total % 60;
    format!("{mins:02}:{secs:02}")
}

pub struct LiveSessionRequest<'a> {
    pub models: &'a Models,
    pub pack_id: &'a str,
    pub lang_code: &'a str,
    pub device_name: &'a str,
    pub source_sample_rate: u32,
    pub source_channels: usize,
}

/// Runs a live `tinyasr::Session`, draining raw hardware chunks until `stop` is cancelled
/// or the sender disconnects, then flushes `Session::finish()` into a `TranscriptResult`.
pub fn run_live_session<F>(
    req: LiveSessionRequest<'_>,
    sample_rx: &Receiver<RawAudioChunk>,
    error_rx: &Receiver<String>,
    stop: &CancellationToken,
    mut on_event: F,
) -> Result<TranscriptResult, CoreError>
where
    F: FnMut(LiveTranscriptEvent),
{
    let mut session = Session::new(req.models, req.lang_code, Options::default())
        .map_err(CoreError::Transcription)?;
    let mut resampler = ChunkResampler::new(req.source_sample_rate, req.source_channels)?;
    let mut state = LiveTranscriptState::new();
    let mut pending_16k: Vec<f32> = Vec::with_capacity(LIVE_BATCH_SAMPLES * 2);

    let started = Instant::now();
    let mut last_level_emit = Instant::now() - LEVEL_EMIT_INTERVAL;
    let mut total_samples_16k: u64 = 0;
    let mut latest_level: f32 = 0.0;
    let mut silent_samples_16k: u64 = 0;
    let mut silence_warning = false;

    on_event(LiveTranscriptEvent {
        stage: LiveStage::Listening,
        committed_text: String::new(),
        partial_text: String::new(),
        level: 0.0,
        duration_secs: 0.0,
        device_name: req.device_name.to_string(),
        silence_warning: false,
        message: None,
        result: None,
    });

    loop {
        if let Ok(stream_err) = error_rx.try_recv() {
            return Err(CoreError::Microphone(stream_err));
        }

        if stop.is_cancelled() {
            // Drain any remaining queued audio briefly before finalizing.
            while let Ok(chunk) = sample_rx.try_recv() {
                let resampled = resampler.push_interleaved(&chunk.samples)?;
                if !resampled.is_empty() {
                    total_samples_16k += resampled.len() as u64;
                    pending_16k.extend_from_slice(&resampled);
                }
            }
            break;
        }

        match sample_rx.recv_timeout(RECV_TIMEOUT) {
            Ok(chunk) => {
                let resampled = resampler.push_interleaved(&chunk.samples)?;
                let mut text_changed = false;
                if !resampled.is_empty() {
                    latest_level = rms_level(&resampled);
                    if latest_level < SILENCE_RMS_THRESHOLD {
                        silent_samples_16k += resampled.len() as u64;
                    } else {
                        silent_samples_16k = 0;
                    }
                    silence_warning =
                        (silent_samples_16k as f32 / SAMPLE_RATE as f32) >= SILENCE_WARNING_SECS;
                    total_samples_16k += resampled.len() as u64;
                    pending_16k.extend_from_slice(&resampled);
                }

                // Coalesce any additional immediately queued chunks before calling push().
                while let Ok(extra) = sample_rx.try_recv() {
                    let more = resampler.push_interleaved(&extra.samples)?;
                    if !more.is_empty() {
                        let extra_level = rms_level(&more);
                        latest_level = latest_level.max(extra_level);
                        if extra_level < SILENCE_RMS_THRESHOLD {
                            silent_samples_16k += more.len() as u64;
                        } else {
                            silent_samples_16k = 0;
                        }
                        silence_warning = (silent_samples_16k as f32 / SAMPLE_RATE as f32)
                            >= SILENCE_WARNING_SECS;
                        total_samples_16k += more.len() as u64;
                        pending_16k.extend_from_slice(&more);
                    }
                }

                if pending_16k.len() >= LIVE_BATCH_SAMPLES {
                    let events = session.push(&pending_16k);
                    pending_16k.clear();
                    text_changed = state.apply_events(events);
                }

                if text_changed || last_level_emit.elapsed() >= LEVEL_EMIT_INTERVAL {
                    last_level_emit = Instant::now();
                    on_event(LiveTranscriptEvent {
                        stage: LiveStage::Listening,
                        committed_text: state.committed_text(),
                        partial_text: state.partial_text(),
                        level: latest_level,
                        duration_secs: total_samples_16k as f32 / SAMPLE_RATE as f32,
                        device_name: req.device_name.to_string(),
                        silence_warning,
                        message: None,
                        result: None,
                    });
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if !pending_16k.is_empty() {
                    let events = session.push(&pending_16k);
                    pending_16k.clear();
                    if state.apply_events(events) {
                        last_level_emit = Instant::now();
                        on_event(LiveTranscriptEvent {
                            stage: LiveStage::Listening,
                            committed_text: state.committed_text(),
                            partial_text: state.partial_text(),
                            level: latest_level,
                            duration_secs: total_samples_16k as f32 / SAMPLE_RATE as f32,
                            device_name: req.device_name.to_string(),
                            silence_warning,
                            message: None,
                            result: None,
                        });
                    }
                } else if last_level_emit.elapsed() >= Duration::from_millis(250) {
                    last_level_emit = Instant::now();
                    latest_level *= 0.6;
                    on_event(LiveTranscriptEvent {
                        stage: LiveStage::Listening,
                        committed_text: state.committed_text(),
                        partial_text: state.partial_text(),
                        level: latest_level,
                        duration_secs: total_samples_16k as f32 / SAMPLE_RATE as f32,
                        device_name: req.device_name.to_string(),
                        silence_warning,
                        message: None,
                        result: None,
                    });
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    on_event(LiveTranscriptEvent {
        stage: LiveStage::Finalizing,
        committed_text: state.committed_text(),
        partial_text: state.partial_text(),
        level: 0.0,
        duration_secs: total_samples_16k as f32 / SAMPLE_RATE as f32,
        device_name: req.device_name.to_string(),
        silence_warning: false,
        message: None,
        result: None,
    });

    if !pending_16k.is_empty() {
        let events = session.push(&pending_16k);
        pending_16k.clear();
        state.apply_events(events);
    }
    let finish_events = session.finish();
    state.apply_events(finish_events);

    let duration_secs = total_samples_16k as f32 / SAMPLE_RATE as f32;
    let elapsed_secs = started.elapsed().as_secs_f32().max(0.001);
    Ok(state.into_result(req.pack_id, req.lang_code, duration_secs, elapsed_secs))
}
