# Architecture and replacement boundaries

One primary Rust process owns the session. Background work outlives the inbox window. Browser helpers may exist only while needed. Explicit Quit ends all application work after durable state is safe.

```mermaid
flowchart TD
    UI["GPUI views"] --> Core["Commands and mailbox state"]
    UI --> Native["Windows integration"]
    UI --> Render["Restricted message renderer"]
    Core --> Mail["Document and MIME model"]
    Core --> Store["Storage boundary"]
    Core --> Remote["Mailbox operations"]
    Store --> DB["Encrypted SQLite and FTS5"]
    Remote --> Graph["Graph v1.0"]
    Remote --> Fake["Synthetic test adapter"]
```

Arrows show runtime calls. Core owns the storage and mail interfaces. Concrete adapters depend on those contracts. The application assembles them. Keep these logical modules together until independent tests or builds justify separate crates.

| Owner | Owns | Must stay outside |
|---|---|---|
| wisp-app | Startup, single-instance routing, shutdown, dependency assembly | Message rules |
| wisp-ui | GPUI views, focus, selection, view state, themes | SQL, tokens, network |
| wisp-core | Local IDs, commands, sync policy, outbox transitions, revision checks | Framework objects and Graph payloads |
| wisp-mail | Versioned document, normalized text, sanitizer policy, MIME output | Editor DOM, RTF as canonical data |
| wisp-storage | SQLCipher, migrations, FTS5, attachment cache, durable jobs | User interface callbacks |
| wisp-graph | OAuth flow, HTTP, Graph translation, remote IDs and opaque cursors | Windows UI controls |
| wisp-windows | Native effects, protected credentials, notifications, tray, WebView2 host | Mailbox business logic |
| wisp-test-support | Synthetic fixtures and fake time, network and mailbox | Production dependency graph |

## Contracts worth keeping

| Boundary | Input and output | Required behavior when replacing it |
|---|---|---|
| Inbox | Folder, filter, cursor and limit → row summaries and next cursor | Stable ordering with local ID tie-break. No full bodies. |
| Reader | Message ID and selection revision → content or explicit unavailable state | Ignore stale completions. No implicit network permission. |
| Editor | Draft ID and versioned document ↔ edits, selection and revisions | Round-trip supported marks, links, lists, Unicode and attachment references. Keep undo history in the live session. |
| Storage | Expected revision and local mutation → committed revision and operation ID | Persist optimistic state and queue entry atomically. Reject stale writes. |
| Sync | Folder and opaque cursor → changes and continuation or reset | Replayed pages converge. Unknown provider fields stay in the adapter. |
| Delivery | Frozen send revision → accepted, retryable, failed or uncertain | Uncertain never becomes a blind resend. |
| Materials | Theme, surface role and OS preferences → resolved paint | Transparent, tinted and solid variants retain geometry, contrast and focus. |

Use these contracts at actual seams. Avoid generic plugin APIs or one trait per class. Stable local IDs survive moves. Keep brand display name separate from package identity, OAuth registration and storage paths.

## Execution

Render cached rows before network, index maintenance or HTML initialization. UI owns input and drawing. Bound network and parsing concurrency. Serialize database writes and use bounded paged reads. Prioritize user actions over backfill. Cancel obsolete reads, never discard committed operations. Batch UI notifications by changed IDs.

Minimize keeps the window. Close to tray saves recoverable state and releases heavy surfaces when possible. A detached composer remains usable. A second launch activates the existing session. Flush drafts and handle pending sends before exit. Test last-window teardown before relying on window recreation.

## Example pivot

If GPUI blur fails, change material resolution in wisp-windows first. Compare D1 and D8, Narrator and tray measurements. If editor accessibility alone fails, keep GPUI and replace the editor host. Run draft round trips and receipt tests. Neither change requires redesigning Graph sync. A change to the stored document format additionally needs a versioned migration and recovery test.
