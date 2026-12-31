# TinyASR Wrappers

Platform-focused, 100% on-device speech-to-text apps powered by Telegram's [TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) models and the [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) runtime.

## Highlights

- **100% local & private:** Audio decoding, live microphone capture, and inference run entirely on your device. No cloud APIs, accounts, or telemetry.
- **Compact on-demand models:** Download only the language packs you need (~29–38 MiB `.gz` each), verified with SHA-256 against the pinned HuggingFace revision.
- **File transcription & live mic:** Drag-and-drop/pick WAV, MP3, M4A, AAC, OGG (Vorbis), and FLAC files, or record live with real-time partials, level meter, and pause re-decoding.
- **RTL & multilingual friendly:** Native `dir="auto"` rendering and clean mixed English/Persian (`فارسی`) display, copy, and `.txt` export.
- **Zero-dependency audio pipeline:** Pure Rust `symphonia` + `rubato` + `cpal` (no bundled `ffmpeg`).

## Install (Apple Silicon macOS)

### Option A: Prebuilt `.dmg` (unsigned/ad-hoc)

1. Download `TinyASR_0.1.0_aarch64.dmg` from **GitHub Releases** (tagged `v*` versions) or the `tinyasr-macos-arm64-dmg` artifact under **GitHub Actions** (macOS 11+, Apple Silicon `arm64`).
2. Open the `.dmg` and drag **TinyASR** to **Applications**.
3. Because release builds are currently unsigned/ad-hoc (not Apple-notarized yet), clear Gatekeeper's quarantine flag once if macOS blocks the first launch:
   ```bash
   xattr -cr /Applications/TinyASR.app
   ```

### Option B: Build from Source

Prerequisites:
- macOS Command Line Tools (`clang`, `swift`)
- Rust stable toolchain (`rustup`, `cargo`, `rustfmt`, `clippy`)
- Node.js 22+ and `npm`

```bash
cd apps/desktop
npm ci

# Run in development mode
npm run tauri dev

# Build unsigned macOS .app and .dmg bundles
npm run tauri build -- --bundles app,dmg
```

Outputs are written to `target/release/bundle/macos/TinyASR.app` and `target/release/bundle/dmg/TinyASR_0.1.0_aarch64.dmg`.

## Install (Android `arm64-v8a`, Sideload)

1. Download the `.apk` from **GitHub Releases** (tagged `v*` versions) or extract the `tinyasr-android-arm64-debug` artifact from GitHub Actions ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)).
2. Install on your phone:
   - Via USB debugging: `adb install app-arm64-debug.apk` (or `app-universal-debug.apk`)
   - Or copy the `.apk` to your phone and allow "Install unknown apps" for your file manager.
3. On first **Start Recording**, grant Android's **Microphone** permission prompt.

### Building Android Locally (Optional)

Requires JDK 17 (`JAVA_HOME`), Android SDK (`ANDROID_HOME`), NDK r28 (`NDK_HOME`), and `rustup target add aarch64-linux-android`:

```bash
cd apps/desktop
npm ci
npx tauri android init --ci
python3 ../../scripts/configure_android.py
npx tauri android build --apk --debug --target aarch64 --ci
```

## Performance & Memory (Apple Silicon M1 Pro, 4 threads)

Measured with `/usr/bin/time -l` on the compiled release binaries using cached `en-fa.tzf` + `silero_vad.onnx`:

| Workload | Input | Runtime | Speed | Peak RSS |
|---|---|---|---|---|
| File transcription (`tinyasr::Transcription`) | 6.59 s AAC `.m4a` (22.05 kHz mono) | 0.107 s | **61.6× RT** | **89.9 MiB** |
| Live streaming (`tinyasr::Session`) | 5.57 s streamed audio | 0.63 s | **8.9× RT** | **142.2 MiB** |

*(Phase 1 standalone Zapformer `fa.tzf` spike measured ~243 MiB peak RSS at 31.8× RT.)*

## Model Storage & Privacy

- Default macOS storage: `~/Library/Application Support/com.tinyasr.desktop/models/` (changeable in **Settings → Choose Folder**, or open directly via **Open Folder**).
- Downloaded archives (`.tzf.gz` + required `silero_vad.onnx.gz`) are verified against pinned SHA-256 digests from `TelegramMessenger/TinyASR` (`0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`) before gunzipping atomically.
- Transcripts stay in memory only until you click **Copy** or **Save `.txt`**. Raw microphone audio is never saved to disk.
- Downloaded models, test audio, and build artifacts are never committed to this repo.

## Supported Packs & Languages (38 packs, 100 API v10 codes)

Generated from [`crates/tinyasr-core/data/model_catalog.json`](crates/tinyasr-core/data/model_catalog.json). Under `tinyasr` API v10, each recognition uses **exactly one** language/dialect/script code.

| Pack | Architecture | Size (`.gz`) | Languages (`code`) |
|---|---|---|---|
| `am` | Zapformer | 35.0 MiB | Amharic (`am`) |
| `ar` | Zipformer | 29.8 MiB | Arabic (`ar`), Arabic (Egyptian) (`ar-EG`), Arabic (Levantine) (`ar-Levantine`), Arabic (Gulf) (`ar-Gulf`), Arabic (Iraqi) (`ar-IQ`), Arabic (Moroccan) (`ar-MA`), Arabic (Algerian) (`ar-DZ`), Arabic (Tunisian) (`ar-TN`), Arabic (Libyan) (`ar-LY`), Arabic (Sudanese) (`ar-SD`), Arabic (Yemeni) (`ar-YE`), Arabic (Mauritanian) (`ar-MR`) |
| `be` | Zapformer | 35.1 MiB | Belarusian (`be`) |
| `bg-sr-hr-bs-sl-mk` | Zapformer | 35.1 MiB | Bulgarian (`bg`), Serbian (Cyrillic) (`sr`), Serbian (Latin) (`sr_latn`), Croatian (`hr`), Bosnian (`bs`), Slovenian (`sl`), Macedonian (`mk`) |
| `bn` | Zapformer | 34.2 MiB | Bengali (`bn`) |
| `el` | Zapformer | 34.2 MiB | Greek (`el`) |
| `en-es-it-pt` | Zipformer | 30.7 MiB | English (`en`), Spanish (`es`), Italian (`it`), Portuguese (`pt`) |
| `en-fa` | Zipformer | 28.7 MiB | English (`en`), Persian (`fa`) |
| `en-km` | Zipformer | 28.7 MiB | English (`en`), Khmer (`km`) |
| `en-ru-uk` | Zipformer | 31.9 MiB | English (`en`), Russian (`ru`), Ukrainian (`uk`) |
| `fa` | Zapformer | 34.2 MiB | Persian (`fa`) |
| `fr-de` | Zipformer | 30.8 MiB | French (`fr`), German (`de`) |
| `gu-bn-pa-si-or-as` | Zapformer | 36.5 MiB | Gujarati (`gu`), Bengali (`bn`), Punjabi (`pa`), Sinhala (`si`), Odia (`or`), Assamese (`as`) |
| `he` | Zapformer | 36.0 MiB | Hebrew (`he`) |
| `hi-mr-ur` | Zipformer | 30.4 MiB | Hindi (`hi`), Hindi (Devanagari) (`hi-Deva`), Marathi (`mr`), Marathi (Devanagari) (`mr-Deva`), Urdu (`ur`) |
| `hu-fi-et` | Zapformer | 36.0 MiB | Hungarian (`hu`), Finnish (`fi`), Estonian (`et`) |
| `id-ms` | Zipformer | 29.9 MiB | Indonesian (`id`), Malay (`ms`) |
| `ja` | Zapformer | 37.0 MiB | Japanese (`ja`), Japanese (Hiragana) (`ja-Hira`), Japanese (Katakana) (`ja-Kana`) |
| `ka-hy` | Zapformer | 35.1 MiB | Georgian (`ka`), Armenian (`hy`) |
| `kk-ky` | Zapformer | 36.0 MiB | Kazakh (`kk`), Kyrgyz (`ky`) |
| `ko` | Zapformer | 36.0 MiB | Korean (`ko`) |
| `ku` | Zapformer | 35.1 MiB | Kurdish (Kurmanji) (`ku-Kurmanji`), Kurdish (Sorani) (`ku-Sorani`) |
| `lt-lv` | Zapformer | 35.1 MiB | Lithuanian (`lt`), Latvian (`lv`) |
| `mn` | Zapformer | 35.0 MiB | Mongolian (`mn`) |
| `my` | Zapformer | 34.2 MiB | Burmese (`my`) |
| `nl-sv-no-da-is-af` | Zapformer | 36.5 MiB | Dutch (`nl`), Swedish (`sv`), Norwegian (Bokmål) (`no-Bokmål`), Norwegian (Nynorsk) (`no-Nynorsk`), Danish (`da`), Icelandic (`is`), Afrikaans (`af`) |
| `pl-cs-sk` | Zipformer | 30.3 MiB | Polish (`pl`), Czech (`cs`), Slovak (`sk`) |
| `ro-sq` | Zapformer | 35.1 MiB | Romanian (`ro`), Albanian (`sq`) |
| `ta-te-kn-ml` | Zapformer | 37.0 MiB | Tamil (`ta`), Telugu (`te`), Kannada (`kn`), Malayalam (`ml`) |
| `tg` | Zapformer | 35.0 MiB | Tajik (`tg`) |
| `th-lo` | Zapformer | 35.1 MiB | Thai (`th`), Lao (`lo`) |
| `tk` | Zapformer | 35.1 MiB | Turkmen (`tk`) |
| `tr-az` | Zipformer | 29.9 MiB | Turkish (`tr`), Azerbaijani (`az`) |
| `tt-ba` | Zapformer | 36.0 MiB | Tatar (`tt`), Bashkir (`ba`) |
| `uz` | Zipformer | 32.6 MiB | English (`en`), Uzbek (Latin) (`uz-Latn`), Uzbek (Latin + Russian) (`uz-Latin-Russian`), Uzbek (Cyrillic) (`uz-Cyrl`) |
| `vi` | Zapformer | 35.1 MiB | Vietnamese (`vi`) |
| `yue` | Zapformer | 37.9 MiB | Cantonese (`yue`) |
| `zh` | Zipformer | 35.5 MiB | Chinese (Simplified) (`zh-Hans`), Chinese (Traditional) (`zh-Hant`) |

## Verification Commands

```bash
# Rust workspace checks
cargo fmt -p tinyasr-core -p tinyasr-desktop -- --check
cargo clippy -p tinyasr-core -p tinyasr-desktop --no-deps --all-targets -- -D warnings
cargo test --workspace

# Frontend checks
cd apps/desktop
npm run typecheck
npm run lint
npm test
npm run build
```

CI runs all of these checks plus macOS `arm64` `.dmg` and Android `arm64-v8a` `.apk` builds in [`.github/workflows/ci.yml`](.github/workflows/ci.yml). Pushing a `v*` tag (e.g., `git tag v0.1.0 && git push origin v0.1.0`) publishes both bundles to **GitHub Releases** after both platform jobs pass.

## Known Limits

- **OGG Opus:** `symphonia 0.5` decodes OGG Vorbis, not OGG Opus (e.g., Telegram voice notes); dropping an Opus file returns a clear error instead of crashing.
- **Unsigned/ad-hoc macOS build:** Apple Developer signing, notarization, and in-app updates are deferred.
- **Single-language per pass:** Auto language detection (`tinylid`), paragraphing (`tinypar`), and `.srt`/`.vtt` exports are planned as future additions.

## Status

- **Phase 1 (Complete):** Apple Silicon runtime & stack spike.
- **Phase 2 (Complete):** App shell & on-demand model manager.
- **Phase 3 (Complete):** File transcription workflow.
- **Phase 4 (Complete):** Live mic recording & streaming.
- **Phase 5 (Complete):** Ergonomics, polish, CI, and Apple Silicon `.app`/`.dmg` packaging.
- **Phase 6 (Complete — real-device test deferred):** Android `arm64-v8a` wrapper (shared Tauri v2 + React UI, GitHub Actions APK build and `v*` GitHub Releases).
- **Upcoming:** Signed releases & platform polish.

## Documentation

- [Mission](specs/mission.md)
- [Tech Stack](specs/tech-stack.md)
- [Roadmap](specs/roadmap.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

## Upstream Credits & License

- Inference engine: [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) (Apache-2.0, vendored source subset in `vendor/tinyasr/`)
- Model weights: [`TelegramMessenger/TinyASR`](https://huggingface.co/TelegramMessenger/TinyASR) (Apache-2.0, downloaded on demand)
- Repository license: [Apache-2.0](LICENSE)
