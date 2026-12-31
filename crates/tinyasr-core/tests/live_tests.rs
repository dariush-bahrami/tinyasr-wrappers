use std::f32::consts::TAU;
use std::path::PathBuf;
use std::sync::mpsc::sync_channel;
use tinyasr::{Event, Models, SAMPLE_RATE, Word};
use tinyasr_core::audio::decode_to_mono_16k;
use tinyasr_core::live::{LiveSessionRequest, LiveStage, LiveTranscriptState, run_live_session};
use tinyasr_core::mic::{ChunkResampler, RawAudioChunk, rms_level};
use tokio_util::sync::CancellationToken;

fn word(text: &str, start: f32, end: f32, join: bool) -> Word {
    Word {
        text: text.to_string(),
        start,
        end,
        join,
    }
}

#[test]
fn live_state_handles_commit_replace_partial_and_join() {
    let mut state = LiveTranscriptState::new();
    assert_eq!(state.committed_text(), "");
    assert_eq!(state.partial_text(), "");

    assert!(state.apply_events(vec![
        Event::Commit(vec![
            word("Hello", 0.0, 0.4, false),
            word("world.", 0.4, 0.9, false)
        ]),
        Event::Partial {
            open: vec![word("Testing", 1.1, 1.4, false)],
            tail: vec![word("live", 1.4, 1.7, false)],
        },
        Event::Eou { at: 0.9, p: 0.95 },
    ]));
    assert_eq!(state.committed_text(), "Hello world.");
    assert_eq!(state.partial_text(), "Testing live");

    // Partial updates do not mutate committed text.
    assert!(state.apply_events(vec![Event::Partial {
        open: vec![word("你", 1.1, 1.3, false), word("好", 1.3, 1.5, true)],
        tail: vec![],
    }]));
    assert_eq!(state.committed_text(), "Hello world.");
    assert_eq!(state.partial_text(), "你好");

    // Replace replaces all committed words.
    assert!(state.apply_events(vec![Event::Replace(vec![
        word("First", 0.0, 0.4, false),
        word("sentence.", 0.4, 0.9, false),
        word("Second.", 2.5, 3.0, false),
    ])]));
    assert_eq!(state.committed_text(), "First sentence. Second.");

    let result = state.into_result("en-fa", "en", 3.5, 0.7);
    assert_eq!(result.file_path, "");
    assert_eq!(result.file_name, "Live Recording (00:03)");
    assert_eq!(result.text, "First sentence. Second.");
    assert_eq!(result.segments.len(), 2);
    assert_eq!(result.segments[0].text, "First sentence.");
    assert_eq!(result.segments[1].text, "Second.");
    assert!(result.realtime_factor > 0.0);
}

#[test]
fn live_state_empty_finalize_produces_clean_result() {
    let state = LiveTranscriptState::new();
    let result = state.into_result("en-fa", "en", 0.0, 0.0);
    assert_eq!(result.text, "");
    assert!(result.segments.is_empty());
    assert_eq!(result.file_name, "Live Recording (00:00)");
}

#[test]
fn chunk_resampler_passthrough_and_stereo_48k_to_16k() {
    // 16 kHz mono passthrough clamps overdrive samples.
    let mut pass = ChunkResampler::new(SAMPLE_RATE, 1).expect("init 16k passthrough");
    let out = pass
        .push_interleaved(&[-1.5, -0.25, 0.0, 0.5, 1.8])
        .expect("push 16k");
    assert_eq!(out, vec![-1.0, -0.25, 0.0, 0.5, 1.0]);

    // 48 kHz stereo sine wave -> 16 kHz mono (~1/3 sample count).
    let mut stereo = ChunkResampler::new(48_000, 2).expect("init 48k stereo");
    let frames = 48_000usize; // 1.0 s
    let mut interleaved = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let s = (TAU * 440.0 * i as f32 / 48_000.0).sin() * 0.6;
        interleaved.push(s);
        interleaved.push(s);
    }

    let mut total_out = Vec::new();
    for chunk in interleaved.chunks(2048) {
        total_out.extend(stereo.push_interleaved(chunk).expect("push 48k chunk"));
    }

    // Allow small pipeline remainder from fixed 512-frame resampler chunks.
    assert!(
        (total_out.len() as isize - 16_000).abs() <= 600,
        "unexpected output length: {}",
        total_out.len()
    );
    assert!(total_out.iter().all(|s| (-1.0..=1.0).contains(s)));
    assert!(rms_level(&total_out) > 0.5);
}

#[test]
fn chunk_resampler_rejects_zero_rate_and_rms_bounds() {
    assert!(ChunkResampler::new(0, 1).is_err());
    assert_eq!(rms_level(&[]), 0.0);
    assert_eq!(rms_level(&[0.0; 64]), 0.0);
    assert_eq!(rms_level(&[1.0; 64]), 1.0);
    assert!(rms_level(&[0.1, -0.1, 0.1, -0.1]) > 0.0);
}

#[test]
#[ignore = "requires cached en-fa.tzf and silero_vad.onnx in Application Support"]
fn live_session_e2e_with_cached_model() {
    let home = std::env::var("HOME").expect("HOME env");
    let models_dir =
        PathBuf::from(home).join("Library/Application Support/com.tinyasr.desktop/models");
    let asr_path = models_dir.join("en-fa.tzf");
    let vad_path = models_dir.join("silero_vad.onnx");
    assert!(asr_path.is_file(), "missing {}", asr_path.display());
    assert!(vad_path.is_file(), "missing {}", vad_path.display());

    // Generate spoken test clip via macOS `say` into a temporary AIFF/M4A file.
    let tmp = tempfile::tempdir().expect("tempdir");
    let m4a_path = tmp.path().join("live_test.m4a");
    let status = std::process::Command::new("say")
        .args([
            "-o",
            m4a_path.to_str().unwrap(),
            "--data-format=aac",
            "Hello from tiny ASR phase four, live microphone streaming works completely offline.",
        ])
        .status()
        .expect("run say");
    assert!(status.success(), "say failed");

    let decoded = decode_to_mono_16k(&m4a_path).expect("decode generated m4a");
    let mut models = Models::load_file(&asr_path, &vad_path).expect("load models");
    models.set_threads(4);

    let (sample_tx, sample_rx) = sync_channel::<RawAudioChunk>(256);
    let (_error_tx, error_rx) = sync_channel::<String>(4);
    let stop = CancellationToken::new();

    for chunk in decoded.samples.chunks(3200) {
        sample_tx
            .send(RawAudioChunk {
                samples: chunk.to_vec(),
            })
            .expect("queue chunk");
    }
    drop(sample_tx); // signals end of stream so run_live_session flushes and finishes

    let mut saw_listening = false;
    let mut saw_finalizing = false;
    let mut saw_text_event = false;
    let result = run_live_session(
        LiveSessionRequest {
            models: &models,
            pack_id: "en-fa",
            lang_code: "en",
            device_name: "Fixture Stream",
            source_sample_rate: SAMPLE_RATE,
            source_channels: 1,
        },
        &sample_rx,
        &error_rx,
        &stop,
        |evt| {
            if evt.stage == LiveStage::Listening {
                saw_listening = true;
                if !evt.committed_text.is_empty() || !evt.partial_text.is_empty() {
                    saw_text_event = true;
                }
            } else if evt.stage == LiveStage::Finalizing {
                saw_finalizing = true;
            }
        },
    )
    .expect("run live session");

    println!(
        "LIVE E2E: '{}' ({:.2}s in {:.2}s, {:.1}x RT)",
        result.text, result.duration_secs, result.elapsed_secs, result.realtime_factor
    );
    assert!(saw_listening);
    assert!(saw_finalizing);
    assert!(
        saw_text_event,
        "expected at least one partial/commit update"
    );
    assert!(result.text.to_lowercase().contains("streaming"));
    assert!(result.realtime_factor > 0.0);
}
