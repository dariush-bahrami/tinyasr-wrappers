# Agent Instructions

Repository conventions for coding agents working in `tinyasr-wrappers`.

## Source of Truth

Read these files before planning or making architectural changes:

- `specs/mission.md` — Product goals, platform-first framing, and explicit non-goals
- `specs/tech-stack.md` — Current stack, `tinyasr` API v10 contracts, exclusions, and known gaps
- `specs/roadmap.md` — Current phase and next milestones

## Rules

- **Platform wrappers, not language SDKs:** Organize work by platform (Apple Silicon first, Android next).
- **100% on-device:** Never introduce cloud ASR fallback, hosted inference, accounts, or telemetry.
- **Never commit weights or secrets:** Do not commit `.tzf*`, `.tpar*`, `.onnx*`, `.safetensors`, `.bin.gz`, private audio, or `.env*` files.
- **Keep dependencies minimal and pinned:** Record new runtime/UI framework decisions in the phase spec's `research.md` (or `specs/research/YYYY-MM-DD-<topic>.md` if unscheduled) before updating `specs/tech-stack.md`.
- **Single-purpose commits:** Follow [Conventional Commits v1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification) (`feat`, `fix`, `docs`, `chore`, `refactor`, `perf`, `test`, `build`, `ci`, `style`, `revert`).
- **Keep specs current:** Update `specs/` in the same change whenever architecture, tooling, or phase status shifts.
- **Verify changes:** Run relevant builds/tests for anything you change and explicitly report anything you could not verify.
