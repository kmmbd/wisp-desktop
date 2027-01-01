# Capability milestones

Planning sequence. Versions describe scope, not release dates. Each milestone closes with a review of evidence, regressions and open decisions. Investigate high-risk integrations early with disposable synthetic data.

| Milestone | Demonstration required before moving on |
|---|---|
| P0 / 0.1 | [GPUI feasibility](docs/P0.md) on Windows. Establish budgets and identify fallback needs. |
| 0.2 | Navigate synthetic inbox, keyboard, threads, contact cards, immersive reader and adaptive layouts. |
| 0.3 | Reopen encrypted fixture offline, search, migrate, simulate low disk and recover. |
| 0.4 | Dedicated Outlook.com test account syncs read-only. Resume interrupted backfill. |
| 0.5 | Verify folder moves, read state, undo and conflicts across devices. |
| 0.6 | Demonstrate restricted HTML and native Reader, remote content denial and idle release. |
| 0.7 | Round-trip formatted drafts, reference pane, signatures, emoji, warnings and draft conflicts. |
| 0.8 | Verify actual received mail, upload handling, delayed sends and uncertain outcomes. |
| 0.9 | Exercise lock, notifications, tray, offline startup, settings and diagnostics. |
| 0.10 | Install and upgrade as a standard user. Verify signing, migration recovery and uninstall. |
| 1.0 | Complete critical recovery, privacy, compatibility and performance reviews. Document limitations. |
| Later 1.x | Consider portable app, encrypted migration, live settings preview and reversible composer. |
| Calendar / v2 | Direct ICS subscriptions, timezone and recurrence handling, cancellations, rescheduling and native reminders. Protect feed URLs. Evaluate Graph calendars separately. |

No live account until synthetic tests pass. Use a dedicated test mailbox before personal mail. Confirm access separately before reading or mutating real user data.
