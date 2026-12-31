# Contributing

Thanks for contributing to `tinyasr-wrappers`.

## Before You Start

Read the living specs so your change matches the project direction and constraints:

1. [`specs/mission.md`](specs/mission.md) — Goals and non-goals
2. [`specs/tech-stack.md`](specs/tech-stack.md) — Runtime contracts (`tinyasr` API v10) and exclusions
3. [`specs/roadmap.md`](specs/roadmap.md) — Current phase and priorities

## Spec-Driven Workflow

- Capture phase-scoped spike/research notes inside `specs/YYYY-MM-DD-<feature-name>/research.md`, and unscheduled standalone research in `specs/research/YYYY-MM-DD-<topic>.md`.
- Plan approved features under `specs/YYYY-MM-DD-<feature-name>/` (`requirements.md`, `plan.md`, `validation.md`).
- Keep `specs/tech-stack.md` and `specs/roadmap.md` updated in the same change whenever architecture, tooling, or phase status changes.

## Repository Rules

- **No model weights in git:** Never commit `.tzf`, `.tzf.gz`, `.tpar`, `.onnx`, `.safetensors`, or `.bin.gz` files.
- **No private audio or secrets:** Keep recordings, API keys, and `.env` files out of git.
- **On-device first:** Do not add cloud ASR APIs, cloud fallbacks, accounts, or telemetry.
- **Respect `tinyasr` API v10:** Mono `float32` 16 kHz audio in `[-1, 1]`, uncompressed model bytes at runtime, and exactly one language/variant code per recognition.

## Commit Messages

Follow [Conventional Commits v1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification):

```text
<type>[optional scope][optional !]: <description>
```

Common types: `feat`, `fix`, `docs`, `chore`, `refactor`, `perf`, `test`, `build`, `ci`, `style`, `revert`. Keep commits single-purpose and avoid mixing unrelated types.

## Pull Requests

- Describe what changed and why.
- List the exact build/test/verification checks you ran (and any checks you could not run).
- Update `CHANGELOG.md` under the matching `## YYYY-MM-DD` section (newest first) for user-visible changes.
