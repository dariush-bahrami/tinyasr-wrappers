use std::f32::consts::PI;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tempfile::tempdir;
use tinyasr_core::CoreError;
use tinyasr_core::audio::{decode_to_mono_16k, is_supported_audio_extension};
use tinyasr_core::transcribe::{
    CacheKey, ModelCache, TranscriptWord, build_segments, format_words,
};

fn write_pcm16_wav(path: &Path, sample_rate: u32, channels: u16, frames: usize, freq_hz: f32) {
    let bits_per_sample: u16 = 16;
    let block_align = channels * (bits_per_sample / 8);
    let byte_rate = sample_rate * block_align as u32;
    let data_size = (frames * block_align as usize) as u32;
    let riff_size = 36 + data_size;

    let mut f = File::create(path).unwrap();
    f.write_all(b"RIFF").unwrap();
    f.write_all(&riff_size.to_le_bytes()).unwrap();
    f.write_all(b"WAVE").unwrap();
    f.write_all(b"fmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap(); // PCM
    f.write_all(&channels.to_le_bytes()).unwrap();
    f.write_all(&sample_rate.to_le_bytes()).unwrap();
    f.write_all(&byte_rate.to_le_bytes()).unwrap();
    f.write_all(&block_align.to_le_bytes()).unwrap();
    f.write_all(&bits_per_sample.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&data_size.to_le_bytes()).unwrap();

    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        let sample = (2.0 * PI * freq_hz * t).sin() * 0.5;
        let pcm = (sample * i16::MAX as f32) as i16;
        for _ in 0..channels {
            f.write_all(&pcm.to_le_bytes()).unwrap();
        }
    }
}

#[test]
fn supported_extension_check_is_case_insensitive() {
    assert!(is_supported_audio_extension(Path::new("clip.wav")));
    assert!(is_supported_audio_extension(Path::new("CLIP.MP3")));
    assert!(is_supported_audio_extension(Path::new("voice.m4a")));
    assert!(is_supported_audio_extension(Path::new("audio.aac")));
    assert!(is_supported_audio_extension(Path::new("note.ogg")));
    assert!(is_supported_audio_extension(Path::new("master.flac")));
    assert!(!is_supported_audio_extension(Path::new("notes.txt")));
    assert!(!is_supported_audio_extension(Path::new("video.mp4")));
}

#[test]
fn decode_mono_16k_wav_preserves_duration_and_range() {
    let tmp = tempdir().unwrap();
    let wav = tmp.path().join("mono16.wav");
    write_pcm16_wav(&wav, 16_000, 1, 16_000, 440.0);

    let decoded = decode_to_mono_16k(&wav).unwrap();
    assert_eq!(decoded.source_sample_rate, 16_000);
    assert_eq!(decoded.source_channels, 1);
    assert_eq!(decoded.samples.len(), 16_000);
    assert!((decoded.duration_secs - 1.0).abs() < 0.01);
    assert!(decoded.samples.iter().all(|s| (-1.0..=1.0).contains(s)));
}

#[test]
fn decode_stereo_44k_wav_downmixes_and_resamples_to_16k() {
    let tmp = tempdir().unwrap();
    let wav = tmp.path().join("stereo44.wav");
    write_pcm16_wav(&wav, 44_100, 2, 44_100, 440.0);

    let decoded = decode_to_mono_16k(&wav).unwrap();
    assert_eq!(decoded.source_sample_rate, 44_100);
    assert_eq!(decoded.source_channels, 2);
    assert!((decoded.samples.len() as isize - 16_000).abs() <= 5);
    assert!((decoded.duration_secs - 1.0).abs() < 0.02);
    assert!(decoded.samples.iter().all(|s| (-1.0..=1.0).contains(s)));
}

#[test]
fn decode_rejects_corrupt_and_empty_files() {
    let tmp = tempdir().unwrap();
    let corrupt = tmp.path().join("corrupt.wav");
    std::fs::write(&corrupt, b"not-a-valid-audio-file").unwrap();
    assert!(matches!(
        decode_to_mono_16k(&corrupt),
        Err(CoreError::AudioDecode(_))
    ));

    let empty = tmp.path().join("empty.wav");
    write_pcm16_wav(&empty, 16_000, 1, 0, 440.0);
    assert!(matches!(
        decode_to_mono_16k(&empty),
        Err(CoreError::AudioDecode(_))
    ));
}

#[test]
fn format_words_respects_join_flag() {
    let words = vec![
        TranscriptWord {
            text: "Hello,".to_string(),
            start: 0.0,
            end: 0.4,
            join: false,
        },
        TranscriptWord {
            text: "world!".to_string(),
            start: 0.5,
            end: 0.9,
            join: false,
        },
    ];
    assert_eq!(format_words(&words), "Hello, world!");

    let joined = vec![
        TranscriptWord {
            text: "你".to_string(),
            start: 0.0,
            end: 0.2,
            join: false,
        },
        TranscriptWord {
            text: "好".to_string(),
            start: 0.2,
            end: 0.4,
            join: true,
        },
        TranscriptWord {
            text: "。".to_string(),
            start: 0.4,
            end: 0.5,
            join: true,
        },
    ];
    assert_eq!(format_words(&joined), "你好。");
}

#[test]
fn build_segments_splits_on_punctuation_and_long_pauses() {
    let words = vec![
        TranscriptWord {
            text: "سلام".to_string(),
            start: 0.0,
            end: 0.5,
            join: false,
        },
        TranscriptWord {
            text: "دنیا.".to_string(),
            start: 0.6,
            end: 1.0,
            join: false,
        },
        TranscriptWord {
            text: "این".to_string(),
            start: 1.1,
            end: 1.4,
            join: false,
        },
        TranscriptWord {
            text: "تست".to_string(),
            start: 3.0, // > 1.2s pause
            end: 3.4,
            join: false,
        },
        TranscriptWord {
            text: "است".to_string(),
            start: 3.5,
            end: 3.9,
            join: false,
        },
    ];
    let segs = build_segments(&words);
    assert_eq!(segs.len(), 3);
    assert_eq!(segs[0].text, "سلام دنیا.");
    assert!((segs[0].start - 0.0).abs() < 0.001);
    assert!((segs[0].end - 1.0).abs() < 0.001);
    assert_eq!(segs[1].text, "این");
    assert_eq!(segs[2].text, "تست است");
}

#[test]
fn model_cache_key_comparison_and_invalidation() {
    let cache = ModelCache::new();
    let key = CacheKey {
        pack_id: "en-fa".to_string(),
        asr_path: "/tmp/en-fa.tzf".into(),
        vad_path: "/tmp/silero_vad.onnx".into(),
        threads: 4,
    };
    assert!(!cache.is_loaded());
    assert!(!cache.matches(&key));
}

#[test]
#[ignore]
fn e2e_decode_and_transcribe_real_audio() {
    use tinyasr_core::transcribe::{TranscribeRequest, transcribe_samples};
    use tokio_util::sync::CancellationToken;

    let audio_path = std::env::var("TINYASR_E2E_AUDIO").expect("set TINYASR_E2E_AUDIO");
    let asr_path = std::env::var("TINYASR_E2E_ASR").expect("set TINYASR_E2E_ASR");
    let vad_path = std::env::var("TINYASR_E2E_VAD").expect("set TINYASR_E2E_VAD");
    let lang = std::env::var("TINYASR_E2E_LANG").unwrap_or_else(|_| "en".to_string());

    let decoded = decode_to_mono_16k(Path::new(&audio_path)).expect("decode failed");
    assert!(decoded.duration_secs > 1.0);
    println!(
        "DECODED: {} Hz / {} ch -> {:.2} s mono 16k ({} samples)",
        decoded.source_sample_rate,
        decoded.source_channels,
        decoded.duration_secs,
        decoded.samples.len()
    );

    let mut cache = ModelCache::new();
    let key = CacheKey {
        pack_id: "e2e".to_string(),
        asr_path: asr_path.into(),
        vad_path: vad_path.into(),
        threads: 4,
    };
    let (models, loaded_fresh_1) = cache.get_or_load(key.clone()).expect("model load failed");
    assert!(loaded_fresh_1);
    let (_, loaded_fresh_2) = cache.get_or_load(key).expect("cache hit failed");
    assert!(!loaded_fresh_2);

    let res = transcribe_samples(
        TranscribeRequest {
            models: &models,
            pack_id: "e2e",
            lang_code: &lang,
            file_path: Path::new(&audio_path),
            samples: &decoded.samples,
            duration_secs: decoded.duration_secs,
        },
        &CancellationToken::new(),
        |_| {},
    )
    .expect("transcription failed");

    println!(
        "TRANSCRIPT ({:.1}x RT, {:.3} s, {} segs): {}",
        res.realtime_factor,
        res.elapsed_secs,
        res.segments.len(),
        res.text
    );
    assert!(!res.text.trim().is_empty());
    assert!(!res.segments.is_empty());
}
