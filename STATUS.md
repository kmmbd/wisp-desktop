# Wisp Desktop — Development status

**P0.1c — Development tooling validated on Windows. Next up is P0.1d — Windows CI and handover.**

## Evidence and handover · 1 January 2027

- Source snapshot on main at `1ff95f5`. This is the base commit before the workspace changes.
- P0.1a passed on Windows build 26300.10253, x86_64-pc-windows-msvc, Rust and Cargo 1.101.0. The maintainer verified a disposable project's offline debug build and launch, formatting, checking, Clippy, one integration test and release compilation. Exact MSVC and SDK versions remain unrecorded.
- P0.1b passed on the maintainer’s Windows machine with pinned Rust 1.101.0 MSVC. Formatting, locked offline checks and Clippy with warnings denied passed. Both startup integration tests passed. Debug and release printed `Wisp startup OK` with `--smoke-test`. Cargo accepted the lockfile and reported only `wisp-app`. No UI or performance baseline yet.
- P0.1c adds Rust 2024 formatting, inherited safety and debug lints, explicit rustup setup and VS Code tasks. Verified configuration syntax, lint inheritance settings and task agreement with the [local checks](CONTRIBUTING.md#local-checks). Cargo and VS Code were unavailable in the preparation environment.
- On Windows run `Wisp: Validate` from the repository root. Confirm both tests pass and the release executable prints `Wisp startup OK`. Check Format Document on a Rust file. Preserve local VS Code overrides when merging or reverting the tooling files.
- Next is P0.1d Windows CI and handover. Preserve test-first development for core behavior. GPUI and gpui_platform 0.3.0 remain unverified candidates for the later shell experiment. Keep real accounts and installer work out of P0.
- Reference display is a single 4K OLED at 150% scaling with a floating window. Up to 165 Hz is a test target.

## Decisions to preserve

- Rust-first modular monolith, GPUI shell and one primary process. Keep Windows integration, rendering and storage replaceable behind narrow interfaces.
- Preserve Frosted Graphite, independent reading surface color and the left-hand Reference Pane. Use the [design gallery](docs/design/README.md) for visual decisions.
- Use synthetic fixtures. Future mail work follows the [mail lifecycle](docs/mail.md) and [security plan](SECURITY.md). No telemetry or Wisp-hosted backend.
- Next feasibility checks include Windows glass fallback, high-DPI text, window teardown, tray memory and editor/HTML integration. Reopen only affected decisions when evidence warrants it.

## Handoff routine

Update this file with completed work, test results, blockers and the next increment. Commit before exporting. In Git Bash at the repository root, run:

```bash
git status --short
git archive --format=zip --prefix=wisp-desktop/ --output=../wisp-desktop-source.zip HEAD
git rev-parse --short HEAD
```

Upload the ZIP in the next chat and include the printed commit ID. The archive contains committed files only. Mention pending edits separately and keep credentials and personal mail out of uploads.
