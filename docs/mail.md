# Mail lifecycle

## Connect and cache

Use the system browser, personal Microsoft accounts, authorization code with PKCE, a short-lived loopback listener and validated state. Request openid, profile, offline_access, Mail.ReadWrite and Mail.Send as needed. Begin live verification with read-only scope. No embedded client secret. Serialize token refresh per account. Retain cached access on remote auth failure and pause remote work.

Keep appearance preferences separate from encrypted account data. Use opaque account directories under %LOCALAPPDATA%/Wisp. Separate messages, bodies, recipients, folders, conversations, contacts, sender rules, attachments, cache records, drafts, outbox, operations, cursors and search. Store provider-returned HTML unchanged alongside normalized text. Derive sanitized views as needed.

1. Discover folders and surface recent inbox summaries first. Merge early results by identity when the full scan catches up.
2. Request immutable Graph IDs consistently. Map them to local IDs. Track each folder separately. Apply each delta page and continuation together. Commit the final delta link only with the last page.
3. Prioritize unread and opened messages, then backfill all bodies. Record missing bodies explicitly. Offline readiness requires body and search coverage, independent of attachments.
4. Start polling at 20 seconds for active inbox and 60 seconds in tray. Stagger other folders. Refresh on restore or reconnection. Honor Retry-After and bound retries with jitter. Avoid concurrent scans of one folder.
5. On cursor reset, stage a fresh folder scan. Preserve pending edits. A folder removal may be a move. Reconcile before discarding bodies. On metered connections keep metadata current, pause historical downloads and fetch bodies or files on request. Allow override.

## Changes and search

A local action persists the desired change and job together. Coalesce only compatible unsubmitted field changes. Keep ordering for moves and deletions. Merge disjoint fields. Preserve conflicting draft versions. Never discard work after a remote deletion. Use an undo window before dispatching reversible deletes or archives.

Index subject, sender, recipients and normalized text. Exclude raw markup, filenames from general search and all attachment contents. Offer quoted phrases, from, to, subject, is:unread, is:flagged, has:attachment, before, after and folder. Parse a small grammar, bind query values and allowlist sort fields. Keep history optional, encrypted and clearable. Rebuild FTS from local text.

Fetch attachment metadata without payloads. Stream downloads into encrypted staging, then commit a complete entry. Evict after 30 days since access or least recently used above 1 GB, aiming for 850 MB. Both limits are configurable. Account separately for pins. Never evict active downloads, open files, pinned items, draft or outbox payloads. If disk space is exhausted, stop background writes and surface unsaved changes.

## Compose and send

Keep one draft identity across views. Locally checkpoint after about 750 ms idle, periodically during continuous typing and immediately on attachment, recipient, detach and close events. Debounce Graph draft sync. A late remote result must never overwrite a newer local revision. Copy attached content into durable encrypted draft storage before reporting it saved.

Support automatic collapsed quoting, selected passages only or none. Default to automatic. Reference Pane content never implicitly adds extra quotes or files. Offer separate new/reply signatures, missing subject and forgotten attachment warnings. Normalize pasted content. Generate conservative HTML and UTF-8 plain text from the same document. Preserve reply headers, embedded image references and filenames. Verify received copies.

| State | Allowed transition and recovery |
|---|---|
| Draft | Validate recipients and payloads. Freeze a revision and persist an undo deadline. |
| Undo window | Default 5 seconds, configurable 1–60 or off. Undo restores the draft. Send now ends the timer. Tray continues. Explicit Quit offers send, save draft or cancel exit. |
| Queued | Wait for connectivity. Still cancellable before submission. After a crash during countdown require confirmation. |
| Submitting | Persist remote draft identity and attempt state before dispatch. Prevent concurrent sends and stale draft sync. |
| Accepted | Graph acceptance is distinct from delivery. Reconcile using immutable ID and Sent Items with bounded delays. |
| Uncertain | After timeout or interrupted submission, reconcile first. Absence of an immediate sent copy proves nothing. Escalate unresolved cases for review. |
| Failed | Preserve payload and show an actionable error. Retry only after establishing safe retry conditions. |

Undo delays sending to recipients. Cloud draft sync may already have copied content to Outlook.com. Test MIME fidelity, large uploads, draft updates and sent identity together before fixing the submission path.

## Engineering references

[Delta queries](https://learn.microsoft.com/en-us/graph/delta-query-messages) · [Immutable IDs](https://learn.microsoft.com/en-us/graph/outlook-immutable-id) · [Reply drafts](https://learn.microsoft.com/en-us/graph/api/message-createreply) · [Send draft](https://learn.microsoft.com/en-us/graph/api/message-send) · [FTS5](https://www.sqlite.org/fts5.html)
