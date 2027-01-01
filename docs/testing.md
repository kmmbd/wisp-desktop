# Verification plan

Run synthetic smoke checks for offline startup, keyboard selection, draft recovery and safe exit whenever the relevant capability exists. Use controlled failures before dedicated account tests. Keep personal data out of CI.

| Risk | Required checks |
|---|---|
| P0 data loss | Kill before and after each transaction, upload or send transition. Replay deltas, expire cursors, move between folders, edit concurrently, exhaust disk. No duplicate send or lost pending work. |
| P0 privacy | Wrong key, locked restore, blocked resource requests, isolated editor, redacted reports, hidden recipients and no secret-bearing logs. |
| P1 compatibility | Receive HTML and plain text in Outlook.com, new and classic Outlook, Gmail web and mobile, Outlook mobile, Apple Mail and Thunderbird. Record versions. Check bold, lists, links, Unicode, RTL, quotes, signatures, CID images and filenames. |
| P1 UI | Preserve draft, cursor, scroll, focus and undo across detachment, resize and reference changes. Test keyboard, IME, Narrator, reduced motion and high contrast. |
| P1 cache | Open pinned ticket offline, evict unpinned files, cancel a large download. Verify no draft file was removed. |
| P2 desktop | No historical notification storm. Suppress duplicates and honor Do Not Disturb. Verify normal user install, update and removal. |

## Performance hypotheses

| Scenario | Target |
|---|---|
| Cold / warm cached inbox / tray restore | ≤500 / 150 / 200 ms |
| Tray / idle inbox / plain message / complex HTML | ≤30 / 80 / 120 / 200 MB |
| Cached plain message / first local results | ≤30 / 100 ms |
| Idle between syncs | Under 0.1% CPU and no continuous redraw |
| 165 Hz interaction | 6.06 ms frame interval. Report missed frames and input latency. |

Proposed primary memory metric is summed private bytes for the app and owned helpers. Report working sets and GPU usage separately. Record process launch to first interactive cached row, fresh boot and repeat runs separately. Measure at least ten warm samples, report sample counts, median and range. For scrolling report frame p50, p95 and p99 on fixed hardware. Flag repeatable 5% regressions and investigate above 10%. Never silently lower the targets.

Use empty, 100, 20k, 100k and 500k seeded fixtures. Primary reference is Windows 11, 4K OLED, 150% scaling, floating window, up to 165 Hz. Also check 1080p, 1440p and 5K, 100–250% scaling. Use a fixed backdrop for visual diffs, actual desktop for glass review. Establish screenshot baselines from approved running builds.
