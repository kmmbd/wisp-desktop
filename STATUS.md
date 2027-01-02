# Wisp Desktop — Development status

**P0.1 and P0.2a are merged. Main baseline is `6df0b18`. P0.2b passed local window and shutdown checks. PR CI and merge are pending.**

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

- The maintainer confirmed Windows CI passed in 8m 05s and PR #3 merged at `6df0b18`. The archive identifies that commit. A separate post-merge CI result was not supplied.

## P0.2b.1 · Startup contract · 2 January 2027

- Default startup still runs the linkage probe and prints the development banner. Argument selection is now tested without launching a desktop process. Integration tests exercise smoke mode and invalid usage only.
- The maintainer completed local Windows validation and committed P0.2b.1 on `feat/native-gpui-window`. The validation script passed, including the default banner and debug and release smoke checks.
- Before window initialization, Git Bash reported 28M debug and 9.9M release executables. The 6.6G target directory included a 3.3G isolated P0.2a build. These figures describe disk usage only.

## P0.2b.2 · First window · 2 January 2027

- Windows default startup now requests a native, resizable GPUI window with a solid graphite surface. Smoke mode bypasses graphics. No new dependencies.
- Fixed the GPUI 0.3.0 close callback signature, awaited window creation and removed a redundant unit assignment. Local Windows formatting, locked offline check, Clippy with warnings denied, tests and both smoke builds passed. Debug and release printed `Wisp startup OK`.

## P0.2b.3 · Lifecycle observations · 2 January 2027

- The maintainer verified normal window behavior including drag, resize, minimize, restore, maximize, Snap and Alt+Tab. The screenshot shows a native title bar and centered text on graphite. Repeated release launches succeeded. Close and Alt+F4 returned zero on separate runs. The final process lookup found no Wisp process.
- Executables reported by `ls -lh` were 33M debug and 13M release. Cargo build times do not measure launch latency.
- One empty release window sample via PowerShell Get-Process showed 76.41 MiB private bytes, 54.27 MiB working set, 520 handles and 28 threads. The [idle inbox budget](docs/testing.md) needs testing with actual fixtures. Confirm MB versus MiB before comparing memory thresholds.
- **Investigate idle CPU.** One 15-second process CPU time delta divided by elapsed time measured 0.728% of one logical processor. This exceeds the proposed <0.1% threshold on that basis. No frame or GPU trace was collected. The sample alone cannot identify continuous redraw.

## Handover

Review Windows PR CI before merge. Record the resulting main commit and CI outcome when available. Before adding animated surfaces, repeat idle measurements after settling with the window visible, unfocused and minimized. Record active refresh rate, driver and sample ranges. Profile wakeups and frame activity if elevated usage persists. Keep existing budgets. Narrator, GPU use, frame pacing, tray cycles and representative inbox performance remain open.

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
