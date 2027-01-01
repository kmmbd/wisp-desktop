# Distribution plan

Start with Windows 11 x64 and a per-user installer. Use Inno Setup. Verify licensing and native integration before adoption. Keep binaries separate from mailbox data. Use current-user registration only, no privileged service. Offer shortcuts, startup and mail registration by consent. Windows controls default app selection.

## Release sequence

1. Build from a reviewed protected tag on an isolated Windows runner. Run tests, scan dependencies, generate an SBOM, notices and release notes.
2. Check SignPath Foundation eligibility for GitHub distribution. Approval is unconfirmed. Verify licensing, publisher identity and any service costs. Keep signing keys outside the repository.
3. Sign and timestamp application binaries, package them, then sign and verify the installer. Publish verified artifacts and SHA-256 checksums after explicit approval.
4. Test on a clean standard-user VM, including refused elevation, locked files, pending sends, data retention and failed migrations. A per-user install does not eliminate reputation checks. Never ask users to disable security controls.
5. Disclose daily update checks and allow disabling them. Require approval before download and installation. Avoid metered downloads by default. Validate authenticated metadata, package signature, publisher and version before execution. If verification fails keep the installed version.
6. Flush work before upgrade. Preserve old data until migration succeeds. Roll back only with a compatible schema or verified pre-migration copy. Preserve user data on ordinary uninstall unless removal was explicitly chosen. Warn before deleting local-only work.

Later evaluate Store MSIX separately, including package identity, update ownership and uninstall behavior. Portable binaries do not make DPAPI-bound data portable.

## Pre-publication questions

Confirm final name and asset rights, publisher identity, reporting channel, signing eligibility, supported Windows build, installer terms and third-party notices. Recheck [Windows signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), [SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) and [SignPath Foundation](https://signpath.org/) before release.
