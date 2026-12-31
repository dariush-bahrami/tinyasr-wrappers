use crate::CoreError;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, StreamConfig};
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tinyasr::SAMPLE_RATE;

/// Fixed input chunk size for streaming `rubato` resampling.
const RESAMPLE_CHUNK_SIZE: usize = 512;
/// Bounded channel depth between the audio capture callback and the recognition worker.
const CAPTURE_CHANNEL_CAPACITY: usize = 128;

#[cfg(target_os = "android")]
const MIC_PERMISSION_HINT: &str =
    "check Android Settings → Apps → TinyASR → Permissions → Microphone";
#[cfg(not(target_os = "android"))]
const MIC_PERMISSION_HINT: &str = "check System Settings → Privacy & Security → Microphone";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioInputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct RawAudioChunk {
    pub samples: Vec<f32>,
}

/// Converts interleaved hardware samples into clamped mono `16 kHz` `f32` chunks.
pub struct ChunkResampler {
    channels: usize,
    pending_mono: Vec<f32>,
    resampler: Option<SincFixedIn<f32>>,
}

impl ChunkResampler {
    pub fn new(source_sample_rate: u32, source_channels: usize) -> Result<Self, CoreError> {
        if source_sample_rate == 0 {
            return Err(CoreError::Microphone(
                "input device reported 0 Hz sample rate".to_string(),
            ));
        }
        let channels = source_channels.max(1);
        let resampler = if source_sample_rate == SAMPLE_RATE {
            None
        } else {
            let ratio = SAMPLE_RATE as f64 / source_sample_rate as f64;
            let params = SincInterpolationParameters {
                sinc_len: 64,
                f_cutoff: 0.92,
                interpolation: SincInterpolationType::Linear,
                oversampling_factor: 64,
                window: WindowFunction::BlackmanHarris2,
            };
            Some(
                SincFixedIn::<f32>::new(ratio, 1.1, params, RESAMPLE_CHUNK_SIZE, 1)
                    .map_err(|e| CoreError::Microphone(format!("resampler init failed: {e}")))?,
            )
        };
        Ok(Self {
            channels,
            pending_mono: Vec::with_capacity(RESAMPLE_CHUNK_SIZE * 2),
            resampler,
        })
    }

    pub fn push_interleaved(&mut self, interleaved: &[f32]) -> Result<Vec<f32>, CoreError> {
        if interleaved.is_empty() {
            return Ok(Vec::new());
        }

        if self.channels == 1 {
            self.pending_mono
                .extend(interleaved.iter().map(|s| s.clamp(-1.0, 1.0)));
        } else {
            let inv = 1.0_f32 / self.channels as f32;
            for frame in interleaved.chunks_exact(self.channels) {
                let sum: f32 = frame.iter().copied().sum();
                self.pending_mono.push((sum * inv).clamp(-1.0, 1.0));
            }
        }

        let Some(ref mut resampler) = self.resampler else {
            return Ok(std::mem::take(&mut self.pending_mono));
        };

        let mut output = Vec::new();
        while self.pending_mono.len() >= RESAMPLE_CHUNK_SIZE {
            let block: Vec<f32> = self.pending_mono.drain(..RESAMPLE_CHUNK_SIZE).collect();
            let resampled = resampler
                .process(&[block], None)
                .map_err(|e| CoreError::Microphone(format!("live resampling failed: {e}")))?;
            if let Some(ch0) = resampled.first() {
                output.extend(ch0.iter().map(|s| s.clamp(-1.0, 1.0)));
            }
        }
        Ok(output)
    }
}

/// Computes normalized RMS amplitude in `[0.0, 1.0]` for a slice of mono `f32` samples.
pub fn rms_level(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
    let rms = (sum_sq / samples.len() as f32).sqrt();
    // Apply mild perceptual gain so normal conversational speech fills the meter clearly.
    (rms * 3.0).clamp(0.0, 1.0)
}

/// Lists available microphone / audio input devices using the OS default audio host.
pub fn list_input_devices() -> Result<Vec<AudioInputDevice>, CoreError> {
    let host = cpal::default_host();
    let default_name = host.default_input_device().and_then(|d| d.name().ok());

    let devices = host
        .input_devices()
        .map_err(|e| CoreError::Microphone(format!("failed to enumerate microphones: {e}")))?;

    let mut out = Vec::new();
    for device in devices {
        let Ok(name) = device.name() else {
            continue;
        };
        let is_default = default_name.as_deref() == Some(name.as_str());
        out.push(AudioInputDevice {
            id: name.clone(),
            name,
            is_default,
        });
    }

    // Put the default microphone first for immediate visibility.
    out.sort_by(|a, b| {
        b.is_default
            .cmp(&a.is_default)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

/// Handle to a running microphone capture stream confined to a dedicated thread.
/// Dropping or calling `stop()` releases the hardware microphone immediately.
pub struct MicStreamHandle {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<()>>,
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: usize,
}

impl MicStreamHandle {
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for MicStreamHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct MicCapture {
    pub handle: MicStreamHandle,
    pub sample_rx: std::sync::mpsc::Receiver<RawAudioChunk>,
    pub error_rx: std::sync::mpsc::Receiver<String>,
}

/// Starts capturing audio from the requested input device (or system default when `None`).
pub fn start_mic_capture(device_id: Option<&str>) -> Result<MicCapture, CoreError> {
    let (sample_tx, sample_rx) = sync_channel::<RawAudioChunk>(CAPTURE_CHANNEL_CAPACITY);
    let (error_tx, error_rx) = sync_channel::<String>(4);
    let (ready_tx, ready_rx) = sync_channel::<Result<(String, u32, usize), CoreError>>(1);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop_flag);
    let requested = device_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let join_handle = thread::Builder::new()
        .name("tinyasr-mic-capture".to_string())
        .spawn(move || {
            let setup = open_device_and_stream(requested.as_deref(), sample_tx, error_tx);
            let (stream, device_name, sample_rate, channels) = match setup {
                Ok(ok) => ok,
                Err(err) => {
                    let _ = ready_tx.send(Err(err));
                    return;
                }
            };

            if let Err(err) = stream.play() {
                let _ = ready_tx.send(Err(CoreError::Microphone(format!(
                    "could not start microphone stream ({MIC_PERMISSION_HINT}): {err}"
                ))));
                return;
            }

            let _ = ready_tx.send(Ok((device_name, sample_rate, channels)));

            while !thread_stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(25));
            }
            // `stream` drops here, releasing the microphone hardware immediately.
        })
        .map_err(|e| CoreError::Microphone(format!("failed to spawn capture thread: {e}")))?;

    let (device_name, sample_rate, channels) = match ready_rx.recv() {
        Ok(Ok(info)) => info,
        Ok(Err(err)) => {
            let _ = join_handle.join();
            return Err(err);
        }
        Err(_) => {
            let _ = join_handle.join();
            return Err(CoreError::Microphone(
                "microphone capture thread exited unexpectedly".to_string(),
            ));
        }
    };

    Ok(MicCapture {
        handle: MicStreamHandle {
            stop_flag,
            join_handle: Some(join_handle),
            device_name,
            sample_rate,
            channels,
        },
        sample_rx,
        error_rx,
    })
}

fn find_input_device(device_id: Option<&str>) -> Result<(Device, String), CoreError> {
    let host = cpal::default_host();
    if let Some(target) = device_id {
        let devices = host
            .input_devices()
            .map_err(|e| CoreError::Microphone(format!("failed to list microphones: {e}")))?;
        for device in devices {
            if let Ok(name) = device.name()
                && name == target
            {
                return Ok((device, name));
            }
        }
        return Err(CoreError::Microphone(format!(
            "selected microphone `{target}` is no longer available"
        )));
    }

    let device = host
        .default_input_device()
        .ok_or_else(|| CoreError::Microphone("no microphone input device found".to_string()))?;
    let name = device
        .name()
        .unwrap_or_else(|_| "Default Microphone".to_string());
    Ok((device, name))
}

fn open_device_and_stream(
    device_id: Option<&str>,
    sample_tx: SyncSender<RawAudioChunk>,
    error_tx: SyncSender<String>,
) -> Result<(cpal::Stream, String, u32, usize), CoreError> {
    let (device, device_name) = find_input_device(device_id)?;
    let supported = device.default_input_config().map_err(|e| {
        CoreError::Microphone(format!(
            "could not read microphone configuration ({MIC_PERMISSION_HINT}): {e}"
        ))
    })?;
    let sample_rate = supported.sample_rate().0;
    let channels = supported.channels() as usize;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();

    let err_tx = error_tx.clone();
    let err_fn = move |err: cpal::StreamError| {
        let _ = err_tx.try_send(format!(
            "microphone stream error: {err} ({MIC_PERMISSION_HINT})"
        ));
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                let _ = sample_tx.try_send(RawAudioChunk {
                    samples: data.to_vec(),
                });
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                let samples = data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                let _ = sample_tx.try_send(RawAudioChunk { samples });
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &config,
            move |data: &[u16], _| {
                let samples = data
                    .iter()
                    .map(|&s| (s as f32 - 32768.0) / 32768.0)
                    .collect();
                let _ = sample_tx.try_send(RawAudioChunk { samples });
            },
            err_fn,
            None,
        ),
        SampleFormat::I32 => device.build_input_stream(
            &config,
            move |data: &[i32], _| {
                let samples = data.iter().map(|&s| s as f32 / i32::MAX as f32).collect();
                let _ = sample_tx.try_send(RawAudioChunk { samples });
            },
            err_fn,
            None,
        ),
        SampleFormat::F64 => device.build_input_stream(
            &config,
            move |data: &[f64], _| {
                let samples = data.iter().map(|&s| s as f32).collect();
                let _ = sample_tx.try_send(RawAudioChunk { samples });
            },
            err_fn,
            None,
        ),
        other => {
            return Err(CoreError::Microphone(format!(
                "unsupported microphone sample format: {other:?}"
            )));
        }
    }
    .map_err(|e| {
        CoreError::Microphone(format!(
            "failed to open microphone stream ({MIC_PERMISSION_HINT}): {e}"
        ))
    })?;

    Ok((stream, device_name, sample_rate, channels))
}
