# Working on Wisp

Start at the [roadmap](ROADMAP.md). This snapshot contains documentation only. There are no build commands to run yet.

Use the maintainer’s GitHub repository wisp-desktop. VS Code with rust-analyzer is the reference editor. Keep tools usable from the command line. At workspace initialization document the verified Rust MSVC toolchain, Windows SDK, native build prerequisites and exact GPUI revision. Commit Cargo.lock. Keep personal editor paths and credentials out of version control.

## One increment at a time

1. Agree on the milestone, affected requirement IDs, non-goals and acceptance evidence.
2. Review the [decision register](docs/decisions/README.md). Branch from main with a short name such as feat/inbox-virtualization.
3. Build the smallest testable change. Keep I/O off the UI thread, bound queues and isolate unsafe Windows calls behind documented safe wrappers.
4. Run relevant unit, contract, integration and failure tests. Validate real Windows behavior and record performance changes.
5. Review the diff, update the owning documentation and refine. Use Conventional Commits and squash reviewed pull requests. Keep main protected without requiring an unavailable second maintainer.

## Planned automation

Run cargo fmt --check, cargo check, cargo clippy and cargo test on supported targets. Include Windows builds and independent core tests where feasible. Add cargo deny, cargo audit, secret scans, property tests, parser robustness tests, benchmarks and screenshot comparisons as capabilities land. Pin CI actions to reviewed commits, grant minimum permissions and never expose signing or live credentials to pull requests.

## Review checklist

- [ ] Scope, error states, risks and rollback recorded
- [ ] No user data, tokens, private URLs or machine paths in fixtures or logs
- [ ] Applicable failure recovery, accessibility, DPI, theme and performance checks reported
- [ ] New dependencies justified and license reviewed
- [ ] Unrun tests explicitly identified
