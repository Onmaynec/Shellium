# Shellium 0.9.0 — Release Candidate

This is a source release candidate, not the first stable release. The 0.8.0 Windows CI failed because the installer parameter declaration was malformed and part of the script was duplicated. 0.9.0 reconstructs the installer from the previous validated source, retains rollback support, and adds a parser gate in Windows PowerShell 5.1 and PowerShell 7 before integration tests.

## Diagnostics

    shellium health
    shellium health --json
    shellium --config C:\path\shellium.toml health --json

Read-only checks of configuration, active selection, visual preferences, startup settings, themes, profiles and extension registry. Output avoids local paths, file contents and raw parser errors. A missing config uses defaults. Invalid or changed extensions are excluded and reported as a warning. No repairs are attempted. JSON schema_version=1; healthy=false denotes warning/error. The command returns success when the report is produced, even if unhealthy; check the healthy field in automation. This is not a complete security scan, installation verification or permission audit.

Managed theme/profile paths and visual preferences now reject existing symlinks and reparse points, using the same guard as the extension registry. These checks are not race-proof and assume a trusted user-owned configuration directory. Explicit external config reads remain supported. Existing redirected managed directories may need relocation to regular local directories; no automatic migration.

## Backup discovery

    .\installer\Manage-Shellium.ps1 -Action Status -Shell PowerShell
    .\installer\Manage-Shellium.ps1 -Action Backups -Shell PowerShell

Backups reports candidate identifiers, target, creation time and whether differing payload files are available and hash-matched. Restorable is a preflight hint, not a guarantee; Rollback rechecks ownership and integrity. Close other active sessions, then use -Action Rollback -BackupId ID only for the intended backup. Config data is not reverted. For an extracted package, Setup.ps1 -Action Backups also works.

## Release acceptance matrix

| Gate | Required evidence |
|---|---|
| Rust | Linux and Windows clippy, tests and release build |
| PowerShell | Parse all tracked scripts in 5.1/7; session, productivity, presentation and installation suites |
| CMD | Integration smoke tests |
| Distribution | Verified ZIP, tamper rejection, install, changed-payload upgrade, backup discovery and rollback in sandbox |
| Windows 10 x64 | Manual normal user test (22H2), classic console and Windows Terminal; record exact OS/build and PS versions |
| Windows 11 x64 | Manual normal user test, startup, Studio resize/Esc, Ctrl+A/Tab, command routing, native pipeline behavior |
| Performance | Measure-ShelliumPrompt cold and warm samples, compare before/after on same hardware; measure shell startup, no invented latency targets |
| Recovery | Conflict preservation, failed upgrade, rollback and uninstall with original profile |
| Publication | Decide project license, document support scope, review dependency audit and signing policy, verify actual release asset and hash |

Do not mark a manual gate complete based on CI alone. Hosted Windows runners do not establish Windows 10 desktop compatibility. RC does not include a full dependency vulnerability audit, code signing, external penetration testing or a guarantee of production readiness. No LICENSE file was present at the time of this candidate; choose a license with the maintainer before distributing as open source. No stable tag is created by this change.
