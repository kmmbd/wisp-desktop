# Planned data flows

This describes the intended product. Verify it against observed network traffic before publishing a release privacy notice.

- Microsoft handles sign-in, mailbox synchronization, sending and automatic draft sync. Unsynchronized drafts remain local until sync resumes. Full local history is a cache, not an independent backup.
- No Wisp relay, analytics, remote AI, third-party avatar requests or automatic crash uploads. Search and emoji history stay local and clearable.
- Block external images by default. Allow once, remember sender or domain, or never load. Explicit loading can expose IP address and unique identifiers. Rendering preferences never grant network access. No automatic read receipts.
- Disclose optional GitHub update checks during setup. Send no mailbox identity or installation identifier. Hosts still receive normal network metadata.
- Local warning logs rotate at 10 MB total and seven days. Exclude recipients, subject, body, paths, filenames, search terms, raw responses, tokens and subscription URLs. Show diagnostics for review before voluntary sharing.
- Disconnect removes stored credentials. Separate cache clearing, account removal and uninstall. Warn about local-only work and require confirmation before deleting personal data. User-exported files remain under user control.
