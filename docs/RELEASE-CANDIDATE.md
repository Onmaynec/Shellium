# Shellium 0.9.0 — Release Candidate

This is a candidate in the source code, not the first stable release. Windows CI for 0.8.0 failed due to a malformed parameter declaration and duplicated installer logic. 0.9.0 restores the installer from previously verified sources, preserves rollback, and adds mandatory syntax parsing for Windows PowerShell 5.1 and PowerShell 7 before integration tests.

## Diagnostics

```sh
shellium health
shellium health --json
shellium --config C:\\path\\shellium.toml health --json
```

Read-only checks cover configuration, active selection, visual settings, startup, themes, profiles, and the extension registry. Output excludes local paths, file contents, and raw parser errors. Missing configuration uses defaults. Invalid or modified extensions are excluded and reported as warnings. No repairs are performed. JSON schema_version=1; healthy=false indicates a warning/error. In 0.9.0, the command returned success when a report was generated even if unhealthy; check healthy in automation. Strict mode was added later (see PRODUCTION.md). This is not a full security, installation, or permissions audit.

Managed theme, profile, and visual-settings paths reject existing symlinks and reparse points through the shared extension-registry check. This does not protect against every race condition and assumes a trusted user directory. Explicit reading of external configuration is supported. Redirected managed directories may need to be moved to ordinary local directories; there is no automatic migration.

## Finding Backups

```powershell
.\installer\Manage-Shellium.ps1 -Action Status -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Backups -Shell PowerShell
```

Backups reports candidate IDs, target, creation time, and whether changed files with matching hashes are present. Restorable is a preliminary hint, not a guarantee; Rollback rechecks ownership and integrity. Close other active sessions, then use `-Action Rollback -BackupId ID` only for the desired copy. Settings data is not rolled back. For an extracted package, `Setup.ps1 -Action Backups` also works.

## Acceptance Matrix

| Check | Required evidence |
|---|---|
| Rust | Linux and Windows: Clippy, tests, release build |
| PowerShell | Parse all tracked scripts in 5.1/7; session, productivity, presentation, and installation tests |
| CMD | Integration smoke tests |
| Distribution | Verified ZIP, tamper detection, installation, modified-file upgrade, backup discovery and sandbox rollback |
| Windows 10 x64 | Manual regular-user check (22H2), classic console and Windows Terminal; exact OS/build and PS versions |
| Windows 11 x64 | Manual regular-user check, startup, Studio resize/Esc, Ctrl+A/Tab, routing, native pipelines |
| Performance | Cold and warm Measure-ShelliumPrompt samples, same-hardware comparison; shell startup measured without fabricated values |
| Recovery | Preserve conflicting files, failed upgrade, rollback and uninstall with original profile |
| Publishing | License selection, support documentation, dependency and signing policy review, actual artifact and hash verification |

Do not mark manual acceptance complete based on CI alone. Cloud Windows runners do not prove Windows 10 Desktop compatibility. The RC does not include a full dependency vulnerability audit, code signing, external penetration testing, or an operational-readiness guarantee. LICENSE was absent at the time of this candidate; agree on a license with the owner before distributing as open source. No stable tag is created.
