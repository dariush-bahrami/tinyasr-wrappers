use flate2::Compression;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;
use tinyasr_core::catalog::{AssetKind, ModelAsset, ModelCatalog};
use tinyasr_core::model_manager::{
    DownloadRegistry, DownloadStage, ModelStatus, build_http_client, delete_model, download_model,
    list_models,
};
use tinyasr_core::settings::{AppSettings, load_settings, save_settings, validate_threads};
use tinyasr_core::{CoreError, SILERO_VAD_ID, tinyasr_api_version};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn gzip_bytes(data: &[u8]) -> (Vec<u8>, String) {
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data).unwrap();
    let gz = enc.finish().unwrap();
    let sha = hex::encode(Sha256::digest(&gz));
    (gz, sha)
}

async fn spawn_mock_server(routes: HashMap<String, Vec<u8>>, delay_ms: u64) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let routes = Arc::new(routes);
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let routes = Arc::clone(&routes);
            tokio::spawn(async move {
                let mut req_buf = [0u8; 2048];
                let n = socket.read(&mut req_buf).await.unwrap_or(0);
                if n == 0 {
                    return;
                }
                let req = String::from_utf8_lossy(&req_buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/");
                if let Some(body) = routes.get(path) {
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = socket.write_all(header.as_bytes()).await;
                    if delay_ms > 0 {
                        for chunk in body.chunks(16) {
                            let _ = socket.write_all(chunk).await;
                            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                        }
                    } else {
                        let _ = socket.write_all(body).await;
                    }
                } else {
                    let _ = socket
                        .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                        .await;
                }
            });
        }
    });
    format!("http://{addr}")
}

fn mock_catalog(base_url: &str, vad_gz: (&[u8], &str), pack_gz: (&[u8], &str)) -> ModelCatalog {
    ModelCatalog {
        catalog_version: 1,
        source_repo: "test/repo".to_string(),
        source_revision: "0".repeat(40),
        runtime_commit: "1".repeat(40),
        assets: vec![
            ModelAsset {
                id: SILERO_VAD_ID.to_string(),
                kind: AssetKind::Vad,
                filename: "silero_vad.onnx.gz".to_string(),
                installed_filename: "silero_vad.onnx".to_string(),
                url: format!("{base_url}/silero_vad.onnx.gz"),
                compressed_bytes: vad_gz.0.len() as u64,
                sha256: vad_gz.1.to_string(),
                architecture: Some("Silero VAD".to_string()),
                languages: vec![],
            },
            ModelAsset {
                id: "en-fa".to_string(),
                kind: AssetKind::Asr,
                filename: "en-fa.tzf.gz".to_string(),
                installed_filename: "en-fa.tzf".to_string(),
                url: format!("{base_url}/en-fa.tzf.gz"),
                compressed_bytes: pack_gz.0.len() as u64,
                sha256: pack_gz.1.to_string(),
                architecture: Some("Zipformer".to_string()),
                languages: vec![
                    tinyasr_core::catalog::LanguageInfo {
                        code: "en".to_string(),
                        name: "English".to_string(),
                        native_name: "English".to_string(),
                    },
                    tinyasr_core::catalog::LanguageInfo {
                        code: "fa".to_string(),
                        name: "Persian".to_string(),
                        native_name: "فارسی".to_string(),
                    },
                ],
            },
        ],
    }
}

#[test]
fn embedded_catalog_is_valid_and_complete() {
    let cat = ModelCatalog::embedded().expect("embedded catalog should parse and validate");
    let asr_count = cat
        .assets
        .iter()
        .filter(|a| a.kind == AssetKind::Asr)
        .count();
    let vad_count = cat
        .assets
        .iter()
        .filter(|a| a.kind == AssetKind::Vad)
        .count();
    assert_eq!(asr_count, 38, "expected 38 ASR packs");
    assert_eq!(vad_count, 1, "expected 1 required VAD asset");
    assert!(cat.get("fa").is_some());
    assert!(cat.get("en-fa").is_some());
    assert!(cat.get("en-ru-uk").is_some());
    assert!(cat.get(SILERO_VAD_ID).is_some());
}

#[test]
fn vendored_tinyasr_reports_api_v10() {
    assert_eq!(tinyasr_api_version(), 10);
}

#[test]
fn language_selection_enforces_api_v10_single_code() {
    let cat = ModelCatalog::embedded().unwrap();
    assert!(cat.validate_language_selection("fa", "fa").is_ok());
    assert!(cat.validate_language_selection("en-fa", "en").is_ok());
    assert!(cat.validate_language_selection("en-fa", "fa").is_ok());

    for bad in ["", " ", "en,fa", "en ", "fr", "en,ru"] {
        assert!(
            cat.validate_language_selection("en-fa", bad).is_err(),
            "expected {bad:?} to be rejected"
        );
    }
    assert!(matches!(
        cat.validate_language_selection(SILERO_VAD_ID, "en"),
        Err(CoreError::NotAsrPack(_))
    ));
}

#[test]
fn settings_round_trip_and_thread_validation() {
    let tmp = tempdir().unwrap();
    let models_dir = tmp.path().join("models");
    let settings_path = tmp.path().join("settings.json");

    let mut s = AppSettings::with_defaults(&models_dir);
    assert!(s.threads >= 1 && s.threads <= 4);
    s.selected_pack_id = Some("en-fa".to_string());
    s.selected_lang_code = Some("fa".to_string());
    s.threads = 3;

    save_settings(&settings_path, &s).unwrap();
    let loaded = load_settings(&settings_path, &models_dir).unwrap();
    assert_eq!(loaded, s);

    assert!(validate_threads(0).is_err());
    assert!(validate_threads(65).is_err());
    assert_eq!(validate_threads(4).unwrap(), 4);
}

#[tokio::test]
async fn download_auto_fetches_vad_and_verifies_checksum() {
    let tmp = tempdir().unwrap();
    let vad_raw = b"fake-vad-onnx-bytes";
    let pack_raw = b"fake-tzf-model-bytes";
    let (vad_gz, vad_sha) = gzip_bytes(vad_raw);
    let (pack_gz, pack_sha) = gzip_bytes(pack_raw);

    let mut routes = HashMap::new();
    routes.insert("/silero_vad.onnx.gz".to_string(), vad_gz.clone());
    routes.insert("/en-fa.tzf.gz".to_string(), pack_gz.clone());
    let base_url = spawn_mock_server(routes, 0).await;

    let cat = mock_catalog(&base_url, (&vad_gz, &vad_sha), (&pack_gz, &pack_sha));
    let client = build_http_client().unwrap();
    let registry = Arc::new(DownloadRegistry::new());
    let stages = Arc::new(Mutex::new(Vec::new()));
    let stages_cb = Arc::clone(&stages);

    let dest = download_model(&client, &cat, tmp.path(), &registry, "en-fa", move |p| {
        if p.pack_id == "en-fa" {
            stages_cb.lock().unwrap().push(p.stage);
        }
    })
    .await
    .unwrap();

    assert_eq!(std::fs::read(&dest).unwrap(), pack_raw);
    assert_eq!(
        std::fs::read(tmp.path().join("silero_vad.onnx")).unwrap(),
        vad_raw
    );
    assert!(!tmp.path().join("en-fa.tzf.gz.part").exists());
    assert!(!tmp.path().join("silero_vad.onnx.gz.part").exists());

    let seen = stages.lock().unwrap().clone();
    assert!(seen.contains(&DownloadStage::Downloading));
    assert!(seen.contains(&DownloadStage::Verifying));
    assert!(seen.contains(&DownloadStage::Extracting));
    assert_eq!(seen.last(), Some(&DownloadStage::Completed));

    // Delete protects VAD while ASR pack exists, then succeeds once ASR pack is removed.
    assert!(matches!(
        delete_model(&cat, tmp.path(), SILERO_VAD_ID),
        Err(CoreError::VadInUse(_))
    ));
    assert!(delete_model(&cat, tmp.path(), "en-fa").unwrap());
    assert!(!dest.exists());
    assert!(delete_model(&cat, tmp.path(), SILERO_VAD_ID).unwrap());

    let listing = list_models(&cat, tmp.path(), None, None, &Default::default());
    assert!(
        listing
            .iter()
            .all(|m| m.status == ModelStatus::NotInstalled)
    );
}

#[tokio::test]
async fn download_rejects_checksum_mismatch_and_cleans_part() {
    let tmp = tempdir().unwrap();
    let (vad_gz, vad_sha) = gzip_bytes(b"vad");
    let (pack_gz, _) = gzip_bytes(b"bad-pack");

    let mut routes = HashMap::new();
    routes.insert("/silero_vad.onnx.gz".to_string(), vad_gz.clone());
    routes.insert("/en-fa.tzf.gz".to_string(), pack_gz.clone());
    let base_url = spawn_mock_server(routes, 0).await;

    let wrong_sha = "a".repeat(64);
    let cat = mock_catalog(&base_url, (&vad_gz, &vad_sha), (&pack_gz, &wrong_sha));
    let client = build_http_client().unwrap();
    let registry = Arc::new(DownloadRegistry::new());

    let err = download_model(&client, &cat, tmp.path(), &registry, "en-fa", |_| {})
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::ChecksumMismatch { .. }));
    assert!(!tmp.path().join("en-fa.tzf").exists());
    assert!(!tmp.path().join("en-fa.tzf.gz.part").exists());
}

#[tokio::test]
async fn download_cancellation_stops_transfer_and_cleans_part() {
    let tmp = tempdir().unwrap();
    let (vad_gz, vad_sha) = gzip_bytes(b"vad");
    // Incompressible deterministic payload so gzip stays large across multiple chunks.
    let mut state: u32 = 0x1234_5678;
    let big_payload: Vec<u8> = (0..4096)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as u8
        })
        .collect();
    let (pack_gz, pack_sha) = gzip_bytes(&big_payload);

    let mut routes = HashMap::new();
    routes.insert("/silero_vad.onnx.gz".to_string(), vad_gz.clone());
    routes.insert("/en-fa.tzf.gz".to_string(), pack_gz.clone());
    let base_url = spawn_mock_server(routes, 15).await;

    let cat = mock_catalog(&base_url, (&vad_gz, &vad_sha), (&pack_gz, &pack_sha));
    // Pre-install VAD so cancellation targets en-fa directly.
    std::fs::write(tmp.path().join("silero_vad.onnx"), b"vad").unwrap();

    let client = build_http_client().unwrap();
    let registry = Arc::new(DownloadRegistry::new());
    let reg_cb = Arc::clone(&registry);
    let models_dir = tmp.path().to_path_buf();
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let started_tx = Arc::new(Mutex::new(Some(started_tx)));

    let handle = tokio::spawn(async move {
        download_model(&client, &cat, &models_dir, &reg_cb, "en-fa", move |p| {
            if p.stage == DownloadStage::Downloading
                && let Some(tx) = started_tx.lock().unwrap().take()
            {
                let _ = tx.send(());
            }
        })
        .await
    });

    started_rx.await.unwrap();
    assert!(registry.cancel("en-fa").await);

    let err = handle.await.unwrap().unwrap_err();
    assert!(matches!(err, CoreError::DownloadCancelled(_)));
    assert!(!tmp.path().join("en-fa.tzf").exists());
    assert!(!tmp.path().join("en-fa.tzf.gz.part").exists());
}
