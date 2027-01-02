# Working on Wisp

Start at the [roadmap](ROADMAP.md). The workspace contains a single application crate, `wisp-app`, which builds the `wisp` executable.

Use the maintainer’s GitHub repository wisp-desktop. VS Code with rust-analyzer is the reference editor. Keep tools usable from the command line. At workspace initialization document the verified Rust MSVC toolchain, Windows SDK, native build prerequisites and exact GPUI revision. Commit Cargo.lock. Keep personal editor paths and credentials out of version control.

## One increment at a time

1. Agree on the milestone, affected requirement IDs, non-goals and acceptance evidence.
2. Review the [decision register](docs/decisions/README.md). Branch from main with a short name such as feat/inbox-virtualization.
3. Build the smallest testable change. Keep I/O off the UI thread, bound queues and isolate unsafe Windows calls behind documented safe wrappers.
4. Run relevant unit, contract, integration and failure tests. Validate real Windows behavior and record performance changes.
5. Review the diff, update the owning documentation and refine. Use Conventional Commits and squash reviewed pull requests. Keep main protected without requiring an unavailable second maintainer.

## Windows setup

Use the x64 MSVC Rust host with MSVC C++ build tools and the Windows SDK. On a fresh machine with rustup, explicitly install the pinned toolchain once while online. Skip installation if it is already present.

```bash
rustup toolchain install 1.101.0 --profile minimal --component rustfmt --component clippy
rustup show active-toolchain
```

At the repository root expect `1.101.0-x86_64-pc-windows-msvc`. The workspace pin leaves your global default unchanged.

## Editor and lint policy

Open the repository root in VS Code. Only rust-analyzer is needed for Rust formatting and editor diagnostics. The other recommended extensions are optional. Use **Format Document** to format Rust or run `cargo fmt --all`. Format checks leave files unchanged.

Use **Tasks: Run Test Task** for the regression suite or **Tasks: Run Task** → **Wisp: Validate** for the full sequence below. Tasks invoke Cargo directly. To run one test in a terminal, use `cargo test --locked --offline --test startup unknown_option_does_not_report_success`.

Each new crate should inherit workspace lints with `[lints]` and `workspace = true`. Unsafe code is denied by default. Keep any necessary Windows exception local to a reviewed wrapper and explain the safety invariants for each unsafe block. Clippy flags leftover `dbg!` calls. Full validation treats warnings as errors.

## Local checks

Run from the root with Rust 1.101.0, rustfmt and Clippy installed. Before the first build and after lockfile changes, run `cargo fetch --locked --target x86_64-pc-windows-msvc` online from the repository root. This also prepares the offline VS Code tasks. GPUI and gpui_platform are pinned to 0.3.0. Install the x64 SDK tools including rc.exe and fxc.exe for resources and Direct3D shaders. SDK 10.0.26100.0 was present on the reference machine. Cargo offline mode does not prevent rustup from provisioning a missing toolchain.

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo run --release --locked --offline -- --smoke-test
```

For core behavior, write a focused failing test first, implement the smallest change that passes, then refactor and rerun the suite. Reproduce bugs with regression tests when practical. Prefer observable outcomes over implementation details. Use manual checks for exploratory UI work and record the evidence.

## Windows CI

[Windows CI](.github/workflows/windows.yml) validates pushes to `main` and pull requests targeting `main`. Push and PR runs are separate. A newer run supersedes older runs for the same ref.

The Windows MSVC job installs the toolchain explicitly, then runs the five local checks and verifies the release output. Update the install command and host assertion alongside `rust-toolchain.toml` when changing Rust versions. CI fetches locked Windows dependencies before the offline Cargo checks. Use an empty target directory to repeat a clean build locally.

Review the Actions log for the latest commit before merging. Reproduce failures using the local commands above. Keep checkout pinned to a reviewed commit with read-only permissions and credentials disabled after checkout. Never give PR jobs signing or mailbox secrets.

## Future automation

As capabilities land, add cargo deny, cargo audit, secret scans, property tests, parser robustness tests, benchmarks and screenshot comparisons.

## Review checklist

- [ ] Scope, error states, risks and rollback recorded
- [ ] No user data, tokens, private URLs or machine paths in fixtures or logs
- [ ] Applicable failure recovery, accessibility, DPI, theme and performance checks reported
- [ ] New dependencies justified and license reviewed
- [ ] Unrun tests explicitly identified
