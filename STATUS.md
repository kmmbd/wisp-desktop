# Wisp Desktop — Development status

**P0.1 merged into main at `35df9fc`. P0.2a — GPUI compilation passed local Windows validation. PR CI and merge are pending.**

## Evidence and handover · 1 January 2027

- Source snapshot on main at `1ff95f5`. This is the base commit before the workspace changes.
- P0.1a passed on Windows build 26300.10253, x86_64-pc-windows-msvc, Rust and Cargo 1.101.0. The maintainer verified a disposable project's offline debug build and launch, formatting, checking, Clippy, one integration test and release compilation. Exact MSVC and SDK versions remain unrecorded.
- P0.1b passed on the maintainer’s Windows machine with pinned Rust 1.101.0 MSVC. Formatting, locked offline checks and Clippy with warnings denied passed. Both startup integration tests passed. Debug and release printed `Wisp startup OK` with `--smoke-test`. Cargo accepted the lockfile and reported only `wisp-app`. No UI or performance baseline yet.
- P0.1c was pushed to `feat/rust-workspace`. VS Code reached the release smoke test and printed `Wisp startup OK`. Rust-analyzer showed no diagnostics. Individual task logs and Format Document were not independently verified.
- P0.1d Windows CI run #1 passed on branch commit `cc05549` in 34 seconds. The merge screenshot showed a pending check. Confirm the result for `35df9fc` in [Actions](https://github.com/kmmbd/wisp-desktop/actions). The PR run result was not captured.
- The temporary branch trigger has been removed. CI checks pushes to main and PRs targeting main.

## P0.2a evidence

- Baseline archive bcb0c08. Windows x64 MSVC Rust/Cargo 1.101.0 resolved the locked GPUI 0.3.0 pair offline after fetching. SDK 10.0.26100.0 contains x64 rc.exe and fxc.exe. Exact MSVC version remains unrecorded.
- The dependency-only check warned about unused gpui_platform. The subsequent linkage probe references the application factory on default Windows startup without calling it. Smoke mode bypasses the probe.
- The Windows release build including the Direct3D 11 renderer finished in 52.78 seconds. Release smoke printed `Wisp startup OK`. This is build time only.
- On 1 January 2027 the Windows validation script completed in a fresh target directory after a locked Windows fetch. Formatting, locked offline checks, Clippy with warnings denied, three startup tests and debug and release smoke checks passed. The isolated release build took 54.78 seconds. Cargo reused its dependency cache.
- Both direct dependencies are pinned to 0.3.0. The Windows backend enables D3D11 and GPUI defaults. The initial license metadata review leaves advisory and distribution notice checks outstanding.

## Handover

Review Windows MSVC CI on the PR targeting main before merging. Confirm the main run after merge. CI fetches locked Windows dependencies before offline checks.

After merge, start P0.2b with the first native window and explicit exit. Replace the temporary factory reference in the default path. Keep smoke mode independent of graphics initialization. Review [P0](docs/P0.md), ADR 0003 and ADR 0018. Use synthetic data only. Window rendering, accessibility, teardown and performance remain unverified.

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
