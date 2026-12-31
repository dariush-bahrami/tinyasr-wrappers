# Mission

Make Telegram's open-source TinyASR models easy to run completely on device across platforms—starting with Apple Silicon—through slick, ergonomic apps rather than bare language bindings.

## Purpose

TinyASR provides small, fast, Apache 2.0 INT4 speech recognition models (`TelegramMessenger/TinyASR`) and a zero-dependency CPU/WASM runtime (`dkaraush/tinyasr`), but end users and builders still need polished platform apps to download models, feed audio, and work with transcripts comfortably. This repo wraps TinyASR by **platform** (Apple Silicon, Android, and others over time), pairing native on-device inference with a clean, responsive UI.

Design values:
- **On-device first:** All audio decoding, VAD, language detection, and transcription run locally on the user's hardware.
- **Ergonomic over minimal:** Fast, uncluttered UI with sensible defaults, clear progress states, and effortless copy/export.
- **Open & lightweight:** Ship small installers and fetch `.tzf.gz` model packs on demand rather than bundling hundreds of megabytes of weights.
- **Right stack per platform:** Pick the best tooling as each platform is tackled; prefer a cross-platform UI where it preserves native feel and performance.

## Primary Audience

- Open-source users who want fast, private, offline speech-to-text on their own devices without setting up command-line tools or cloud APIs.
- Contributors adding or refining platform wrappers (starting with macOS Apple Silicon, then Android).

## Stakeholder Voices

- **End User:** Wants to pick a language/model, drop an audio file or hit record, and get accurate, copyable text fast—with zero cloud setup or privacy trade-offs.
- **Project Owner / Maintainer:** Wants platform-focused wrappers with a slick UI (preferring cross-platform UI where practical), clean open-source packaging, and flexibility to choose the best stack as each phase proves out.

## What Success Looks Like

A user on Apple Silicon can install the open-source app, download a TinyASR language pack on demand, transcribe either a dropped audio file or live microphone recording completely offline, and copy or export the resulting transcript with minimal friction.

## Non-Goals

- Language-only SDK wrappers (e.g., generic Python or Node bindings) as the primary deliverable—wrappers here are organized by platform.
- Cloud/server inference, cloud fallback, or hosted APIs.
- Model training, fine-tuning, or quantization pipelines (owned upstream by `TelegramMessenger/TinyASR`).
- User accounts, authentication, cloud sync, or usage telemetry.
- Checking `.tzf.gz` model bundles or float32 checkpoints into this git repository.
