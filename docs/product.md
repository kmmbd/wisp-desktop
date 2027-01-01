# Product requirements

These are intended outcomes for the first stable release. The IDs remain stable across technical changes. Defaults may be adjusted after testing.

| ID | User outcome | Acceptance example |
|---|---|---|
| W01 | Cached mail opens without network or sign-in renewal | Disconnect and relaunch. Previously downloaded messages and search remain available after local unlock. |
| W02 | Navigation stays responsive on large folders | Scroll 20,000 rows, change selection rapidly and see only the final selected body. |
| W03 | Read and organize mail across devices | Read, flag, categorize, move, archive or delete offline. Restart, reconnect and reconcile changes. |
| W04 | Private reading works for plain text and HTML | A newsletter opens without external requests. Remember a display preference independently of image permissions. |
| W05 | Reply with context | Detach a quick reply, pin the original on the left and quote one paragraph. Preserve cursor, undo history, attachments and draft. |
| W06 | Send compatible mail safely | Test formatted messages at receiving clients. Undo before submission and recover ambiguous outcomes without duplicate retries. |
| W07 | Find mail locally | Search sender, recipients, subject and normalized body offline. Attachment bytes never enter the index. |
| W08 | Control background behavior | Closing to tray continues sync. Quit stops all Wisp activity. Locked notifications hide content. |
| W09 | Use an accessible, coherent Windows interface | Navigate with keyboard and Narrator, resize at fractional scaling and turn transparency and motion off. |
| W10 | Manage storage safely | Evict older cache entries while preserving pins, pending changes and draft files. |
| W11 | Install and upgrade as an ordinary user | Upgrade in place and verify unsent drafts, preferences and account state. |

## Starting preferences

- Group threads by default. Expand the relevant message only. Mark read on intentional display immediately, with a configurable 0–30 second delay or manual mode. Preloading never marks read. Cancel a pending timer on departure and respect manual unread until reopened.
- Archive moves to Archive. Delete moves to Deleted Items. Offer 10 seconds to undo either. Confirm permanent removal. No automatic trash cleanup by Wisp.
- Close to tray on, launch at sign-in off, notification sounds off. Group arrivals and suppress old mail during first sync. Proposed notification default is sender and subject when unlocked, private when locked. The taskbar indicator tracks arrivals since the last inbox visit separately from unread totals.
- Offer native mailto and .eml handling, a searchable command palette and Outlook-style shortcuts. External requests open a reviewable draft only. Never accept automatic sends or local file attachments from a link.
- Storage settings expose usage by category, pins, cache limits, sync progress, repair and index rebuild. Diagnostics are local and on demand.

## Scope boundary

The first release targets one Outlook.com account on Windows 11. No hosted Wisp backend, telemetry, remote AI, plugin system, attachment content indexing or enterprise administration. Preserve the route to a future calendar without building it now. See the [roadmap](../ROADMAP.md).
