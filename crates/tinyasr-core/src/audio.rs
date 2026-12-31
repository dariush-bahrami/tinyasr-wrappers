use crate::CoreError;
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use std::fs::File;
use std::io::ErrorKind;
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

pub const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &["wav", "mp3", "m4a", "aac", "ogg", "flac"];
pub const TARGET_SAMPLE_RATE: u32 = tinyasr::SAMPLE_RATE;

#[derive(Debug, Clone)]
pub struct DecodedAudio {
    pub samples: Vec<f32>,
    pub duration_secs: f32,
    pub source_sample_rate: u32,
    pub source_channels: usize,
}

pub fn is_supported_audio_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            SUPPORTED_AUDIO_EXTENSIONS
                .iter()
                .any(|s| s.eq_ignore_ascii_case(ext))
        })
}

/// Decodes a local audio file into mono 16 kHz `f32` PCM samples normalized to `[-1.0, 1.0]`.
pub fn decode_to_mono_16k(path: &Path) -> Result<DecodedAudio, CoreError> {
    if !path.is_file() {
        return Err(CoreError::AudioDecode(format!(
            "file not found: {}",
            path.display()
        )));
    }

    let file = File::open(path).map_err(|e| CoreError::AudioDecode(e.to_string()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(&ext.to_ascii_lowercase());
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| match e {
            SymphoniaError::Unsupported(msg) => CoreError::AudioDecode(format!(
                "unsupported audio format ({msg}). Supported formats: WAV, MP3, M4A, AAC, OGG (Vorbis), FLAC."
            )),
            other => CoreError::AudioDecode(other.to_string()),
        })?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| CoreError::AudioDecode("no playable audio track found".to_string()))?;

    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| match e {
            SymphoniaError::Unsupported(msg) => CoreError::AudioDecode(format!(
                "unsupported audio codec ({msg}). Note: OGG Opus files (such as Telegram voice notes) are not yet supported by the pure-Rust decoder; try WAV, MP3, M4A, AAC, OGG Vorbis, or FLAC."
            )),
            other => CoreError::AudioDecode(other.to_string()),
        })?;

    let mut mono_samples: Vec<f32> = Vec::new();
    let mut source_sample_rate: Option<u32> = track.codec_params.sample_rate;
    let mut source_channels: Option<usize> = track.codec_params.channels.map(|c| c.count());
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => break,
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(err) => {
                if mono_samples.is_empty() {
                    return Err(CoreError::AudioDecode(err.to_string()));
                }
                // Stop gracefully if a container ends abruptly after valid frames.
                break;
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(SymphoniaError::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(CoreError::AudioDecode(err.to_string())),
        };

        let spec = *decoded.spec();
        let channels = spec.channels.count();
        if channels == 0 {
            continue;
        }
        source_sample_rate.get_or_insert(spec.rate);
        source_channels.get_or_insert(channels);

        let capacity = decoded.capacity() as u64;
        let needs_new_buf = sample_buf
            .as_ref()
            .is_none_or(|b| b.capacity() < decoded.frames() * channels);
        if needs_new_buf {
            sample_buf = Some(SampleBuffer::<f32>::new(capacity, spec));
        }

        if let Some(buf) = sample_buf.as_mut() {
            buf.copy_interleaved_ref(decoded);
            let interleaved = buf.samples();
            if channels == 1 {
                mono_samples.extend(interleaved.iter().map(|s| s.clamp(-1.0, 1.0)));
            } else {
                let inv = 1.0_f32 / channels as f32;
                for frame in interleaved.chunks_exact(channels) {
                    let sum: f32 = frame.iter().copied().sum();
                    mono_samples.push((sum * inv).clamp(-1.0, 1.0));
                }
            }
        }
    }

    if mono_samples.is_empty() {
        return Err(CoreError::AudioDecode(
            "audio file contains no decodable samples".to_string(),
        ));
    }

    let sr = source_sample_rate
        .ok_or_else(|| CoreError::AudioDecode("missing sample rate metadata".to_string()))?;
    if sr == 0 {
        return Err(CoreError::AudioDecode(
            "invalid sample rate (0 Hz)".to_string(),
        ));
    }
    let ch = source_channels.unwrap_or(1);

    let samples = if sr == TARGET_SAMPLE_RATE {
        mono_samples
    } else {
        resample_mono(&mono_samples, sr, TARGET_SAMPLE_RATE)?
    };

    let duration_secs = samples.len() as f32 / TARGET_SAMPLE_RATE as f32;
    Ok(DecodedAudio {
        samples,
        duration_secs,
        source_sample_rate: sr,
        source_channels: ch,
    })
}

fn resample_mono(input: &[f32], src_rate: u32, dst_rate: u32) -> Result<Vec<f32>, CoreError> {
    let ratio = dst_rate as f64 / src_rate as f64;
    let chunk_size = 1024usize;
    let params = SincInterpolationParameters {
        sinc_len: 128,
        f_cutoff: 0.95,
        interpolation: SincInterpolationType::Cubic,
        oversampling_factor: 128,
        window: WindowFunction::BlackmanHarris2,
    };

    let mut resampler = SincFixedIn::<f32>::new(ratio, 1.1, params, chunk_size, 1)
        .map_err(|e| CoreError::AudioDecode(format!("resampler init failed: {e}")))?;

    let expected_len = ((input.len() as f64) * ratio).round() as usize;
    let mut output = Vec::with_capacity(expected_len + resampler.output_frames_max());
    let mut pos = 0usize;

    while pos < input.len() {
        let end = (pos + chunk_size).min(input.len());
        let mut chunk = vec![0.0_f32; chunk_size];
        let copy_len = end - pos;
        chunk[..copy_len].copy_from_slice(&input[pos..end]);
        pos = end;

        let out = resampler
            .process(&[chunk], None)
            .map_err(|e| CoreError::AudioDecode(format!("resampling failed: {e}")))?;
        if let Some(ch0) = out.first() {
            output.extend(ch0.iter().map(|s| s.clamp(-1.0, 1.0)));
        }
    }

    output.truncate(expected_len);
    Ok(output)
}
