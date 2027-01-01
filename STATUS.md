# Wisp Desktop — Development status

**Next milestone: P0.1 — Rust workspace initialization**
**State: Ready to begin. No application code or measured performance baseline yet.**

## Baseline

- [kmmbd/wisp-desktop](https://github.com/kmmbd/wisp-desktop) · branch `main` · last confirmed commit before this handoff `b875134`.
- Two commits published. Product requirements, 18 architecture decisions, design references, Apache 2.0 license and repository configuration are in place.
- Development environment reported by the maintainer: Windows 11, VS Code with rust-analyzer, Git Bash and Rust. MSVC linking and Windows SDK availability still need a compilation test. GitHub CLI and CMake are deferred.
- Reference display: single 4K OLED at 150% scaling, floating window. Up to 165 Hz is a test target.

## Next session

Use the attached repository ZIP as the working snapshot. No GitHub connection is required. Read [AGENTS.md](AGENTS.md), [README](README.md), [roadmap](ROADMAP.md), [architecture](docs/architecture.md) and [P0](docs/P0.md). Check the [decision register](docs/decisions/README.md) for affected choices. Summarize the observed state and propose the first increment before implementing.

1. Verify the Rust MSVC host, compiler, Cargo, rustfmt and Clippy. Build and run a minimal Windows executable to confirm linking.
2. Select a Rust toolchain compatible with the intended GPUI revision. Initialize a minimal Cargo workspace with one application crate and commit Cargo.lock.
3. Configure formatting, linting, VS Code and Windows CI in reviewable increments. Record what actually ran and where.

**P0.1 exit criteria:** The workspace builds and runs on Windows. Formatting, Clippy and tests pass. Document any unverified checks. Keep GPUI rendering, real mailbox access and installer work outside this increment.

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
