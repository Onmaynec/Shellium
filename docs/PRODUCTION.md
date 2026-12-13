# Shellium 1.0.0-rc.2 — Production preparation

The 0.9.0 CI run 49051811341 passed Windows and Linux, including both PowerShell editions, CMD, portable ZIP verification and changed-payload rollback in a sandbox. This candidate fixes the welcome opt-out and adds explicit installation verification and strict health exit status. RC.1 failed compilation due to ownership of the health report; RC.2 corrects this and tests healthy/unhealthy strict text and JSON modes. CI now stops dependent integration steps after a failure and records the resolved dependency tree and lockfile as artifacts for review. These artifacts do not themselves constitute a vulnerability audit or a committed dependency lock. The portable archive now includes the local acceptance helper. No stable release is claimed.

## Manual acceptance (Windows 10 and 11 x64)

Run as a normal user in Windows PowerShell 5.1 and PowerShell 7, classic console and Windows Terminal where applicable. Record OS build and actual shell edition. The acceptance helper prints local version/build, health and prompt timing only; it does not collect host name, user name, IPs or command history.

    .\tests\acceptance.ps1 -Samples 20

Use from an active session with the Shellium executable on PATH. Compare against 0.9.0 on the same machine; the first sample is not a fresh process startup measurement. Manually record startup time and results of:

- Fresh install and restart; verify welcome, prompt, Studio navigation and RGB preview, keyboard Tab/Ctrl+A, narrow window and Esc restoration.
- Native systeminfo.exe, tasklist /FO CSV, and pipelines remain native; bare known commands route only in supported interactive PowerShell.
- Disable and re-enable startup; preserved backups and no default welcome after opt-out.
- Status and Verify, upgrade, Backups and Rollback; check original profile preservation. Do not test destructive cases on a valuable profile without a backup; use the sandbox test suite.
- CMD shortcut and original prompt restoration; bridge recipes remain explicit.
- Test animation off, mono mode and accessibility with a keyboard.

## Command contracts

    shellium health --json --strict
    .\installer\Manage-Shellium.ps1 -Action Verify -Shell PowerShell

Health strict exits nonzero for warning/error while preserving the JSON report. Without strict the established exit behavior is unchanged. Installer Verify is read-only and reports ActivationIntact, PayloadIntact, OriginalBackupIntact and Healthy; inspect Healthy in automation. For extracted ZIP use Setup.ps1 -Action VerifyInstallation. Neither command repairs data.

Startup status retains enabled (custom startup.toml exists) and adds welcome_enabled (default or custom welcome will appear). startup disable also disables the built-in fallback and retains settings in startup.disabled.toml. Re-enabling with startup enable writes a new custom configuration; subsequent disables create separate backups rather than overwriting the first.

## Publication gates

- [x] Previous 0.9.0 hosted CI passed.
- [ ] Candidate CI passed (record the exact commit/run).
- [ ] Windows 10 and Windows 11 manual acceptance.
- [ ] Compare performance and review defects.
- [ ] Maintainer selects license and commits LICENSE.
- [ ] Review dependencies and vulnerability audit, release asset provenance and signing policy.
- [ ] Maintainer approves stable version/tag.

The tag workflow accepts numeric 0.x tags and semantic RC tags, publishing them only as prereleases after CI. Stable 1.x tags are intentionally rejected until the maintainer updates the publication policy after acceptance. Rust binary/package version is 1.0.0-rc.2; PowerShell module uses numeric 1.0.0 with PSData prerelease rc2. No tag is created by this commit. No official package-manager listing or Authenticode signing is claimed.
