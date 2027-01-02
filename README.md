# Wisp · wisp-desktop

A Windows 11 mail client for one personal Outlook.com mailbox. Open a cached inbox quickly, keep the original message in sight while replying, and work offline without sending mail through an intermediary.

**Development baseline 0.1 · 2 January 2027** — the first native GPUI window on Windows passed local launch and exit checks. The inbox, mailbox and benchmarks are still pending. Wisp is a working name pending clearance. [Project repository](https://github.com/kmmbd/wisp-desktop)

![Frosted Graphite inbox concept](docs/design/renders/D1.png)

## Run the startup check

Use Windows 11 x64 with the Rust MSVC toolchain and Windows SDK. Rustup may need network access once to install the pinned toolchain and components. From the repository root, prepare dependencies online with `cargo fetch --locked --target x86_64-pc-windows-msvc` after cloning or changing Cargo.lock. Then run `cargo run --locked --offline -- --smoke-test`. Expect `Wisp startup OK` and a successful exit. See [Contributing](CONTRIBUTING.md) for all checks.

## Launch the Windows shell

After preparing dependencies, run `cargo run --release --locked --offline` without arguments. Expect a resizable Wisp window with a solid graphite background. Minimize keeps it open. Close or Alt+F4 should end the process until tray support is implemented. Use the headless startup check above for CI.

## Start here

| Question | Authoritative document |
|---|---|
| What must a user be able to do? | [Product requirements](docs/product.md) |
| What should it look like? | [Design system and 12 reference renders](docs/design/README.md) |
| Which components may change independently? | [Architecture and contracts](docs/architecture.md) |
| Why was each choice made and when should it change? | [Decision register](docs/decisions/README.md) |
| How do we protect mail and recover interrupted work? | [Mail lifecycle](docs/mail.md), [security](SECURITY.md), [privacy](PRIVACY.md) |
| How do we measure success? | [Verification plan](docs/testing.md) |
| What comes first? | [Roadmap](ROADMAP.md), [first milestone brief](docs/P0.md) |
| How will we ship? | [Distribution](docs/release.md) |
| How do we work together? | [Contributing](CONTRIBUTING.md), [agent guidance](AGENTS.md) |

## Change policy

Keep the user outcome stable. Change a default in its owning document. Replace a technical choice through its decision record and rerun only the affected checks plus the shared smoke tests. Reopen product scope only if the change affects a promised behavior, privacy boundary, durable data or supported platform.

Original project work is intended for [Apache 2.0](LICENSE). Concept images illustrate the design. Third-party marks and example content are not production assets. Review branding and asset rights before publication.
