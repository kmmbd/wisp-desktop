# Security design and reporting

Pre-release design. No audited build or active disclosure channel exists yet. Before publication enable private vulnerability reporting on GitHub and verify the maintainer receives reports. Keep private details out of issues. Share only synthetic reproductions and redact identifiers.

| Exposure | Design control | Verification |
|---|---|---|
| Copied database or cache | Per-account random key protected by user-scoped DPAPI. SQLCipher for database and index. Use maintained authenticated encryption for files and separate key purposes. | Inspect database, journals, temporary files, caches and logs for synthetic plaintext markers. Test wrong user and missing key without overwriting files. |
| Unattended desktop | Optional Windows Hello privacy lock, redact notifications while locked | Check tray restore, detached windows, previews and deep links. Sync may continue. This does not deny access to processes running as the same user. |
| Hostile mail | Sanitize before restricted WebView2. Disable scripts, native bridge, forms, frames, downloads, file access and automatic navigation. Deny resource requests by default including CSS, fonts and redirects. | Use synthetic messages and a controlled request recorder. Verify no remote fetch on open. Isolate any trusted editor from incoming HTML. |
| Spoofed identities | Show actual address and differing Reply-To. Inspect destinations on hover. Never authorize exceptions from display name alone. | Test mismatched addresses, redirected links and keyboard access. |
| Attachments | Bound sizes, sanitize filenames, avoid automatic execution and extraction, preserve Windows origin protections. | Test cancellation, duplicate filenames, low storage and explicit opening. External apps may retain plaintext copies. |
| Release compromise | Protected tags, isolated signing, verified artifacts and authenticated update metadata | Reject tampered or downgraded packages and untrusted publishers. |

Treat OAuth tokens, cursors, calendar feed URLs and mailbox content as secrets. A missing key requires a recovery screen. Never automatically reset a database. Device-bound protection limits portability. Backup of local-only work remains deferred.

[WebView2 guidance](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security) · [SQLCipher design](https://www.zetetic.net/sqlcipher/design/) · [DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
