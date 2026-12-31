# tinyasr-wrappers

Platform-focused, 100% on-device desktop and mobile apps wrapping [TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) with the [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) runtime.

## Status

Early planning — the repository constitution is bootstrapped in [`specs/`](specs/). No application code has been written yet.

- **Next milestone:** Phase 1 — Apple Silicon Runtime & Stack Spike (verify `dkaraush/tinyasr` locally and select the UI/test stack)
- **Target platforms:** Apple Silicon macOS first, Android next, others later

## Goals

- **On-device first:** Audio decoding, VAD, language detection, and transcription run locally on the user's hardware with no cloud fallback.
- **Ergonomic UI:** Slick, responsive platform apps for both file transcription and live microphone streaming—not bare language bindings.
- **On-demand models:** Keep installers small by downloading `.tzf.gz` model packs from `TelegramMessenger/TinyASR` on demand instead of committing weights to git.

## Documentation

- [`specs/mission.md`](specs/mission.md) — Purpose, audience, design values, and non-goals
- [`specs/tech-stack.md`](specs/tech-stack.md) — Runtime contracts (`tinyasr` API v10), layout, and open tooling decisions
- [`specs/roadmap.md`](specs/roadmap.md) — Phased implementation plan
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — Workflow, commit convention, and repo rules
- [`CHANGELOG.md`](CHANGELOG.md) — Notable changes

## Upstream Credits

- Models: [`TelegramMessenger/TinyASR`](https://huggingface.co/TelegramMessenger/TinyASR) (Apache 2.0)
- Inference runtime: [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) (Apache 2.0)

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
