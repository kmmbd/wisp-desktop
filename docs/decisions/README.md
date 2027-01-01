# Decision register

Accepted means selected for planning. Proposed means the mechanism needs evidence. Deferred choices stay out of the first release. No selection implies measured performance.

## How to change course

1. Identify the failed requirement and reproduce it. Tune a parameter locally if the contract stays intact.
2. For a replacement, copy the [template](template.md) to the next number. Compare alternatives on the same fixtures, security constraints and hardware. Keep the prior option available until rollback is proven.
3. Link the successor in the previous record and update its status here. Update only affected specifications and tests. Preserve historical rationale.
4. Escalate changes to privacy, destructive behavior, data compatibility, licensing or release scope to the maintainer. Record the decision before migration. No full architecture review for a local swap.

| Record | Status | Requirements |
|---|---|---|
| [0001 · Windows 11](0001.md) | Accepted | W09 |
| [0002 · Rust first](0002.md) | Accepted | W02 W05 |
| [0003 · GPUI](0003.md) | Accepted | W02 W09 |
| [0004 · Modular monolith](0004.md) | Accepted | W01 W08 |
| [0005 · Local-first](0005.md) | Accepted | W01 W07 |
| [0006 · Protected storage](0006.md) | Accepted | W01 W10 |
| [0007 · Graph v1.0](0007.md) | Accepted | W03 W06 |
| [0008 · Folder deltas](0008.md) | Accepted | W01 W03 |
| [0009 · Persistent queues](0009.md) | Accepted | W03 W06 |
| [0010 · HTML isolation](0010.md) | Proposed | W04 |
| [0011 · Structured drafts](0011.md) | Accepted | W05 W06 |
| [0012 · One primary process](0012.md) | Accepted | W08 |
| [0013 · Material system](0013.md) | Accepted | W09 |
| [0014 · Privacy](0014.md) | Accepted | W04 W08 |
| [0015 · Apache 2.0](0015.md) | Accepted | W11 |
| [0016 · Installation](0016.md) | Accepted | W11 |
| [0017 · Verification](0017.md) | Proposed | W01 W02 W06 |
| [0018 · Dependencies](0018.md) | Proposed | W04 W11 |
