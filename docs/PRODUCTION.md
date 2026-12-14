# Shellium 1.0.0-rc.4 — Stable Release Preparation

CI run 49051811341 for version 0.9.0 passed on Windows and Linux, including both PowerShell editions, CMD, portable ZIP verification, and rollback of modified files in a sandbox. The candidate fixes greeting disablement, adds explicit installation verification, and makes diagnostics use strict exit codes. RC.1 failed to compile due to report ownership; RC.2 fixes that and checks valid/invalid configurations in strict text and JSON modes. CI stops dependent integration checks after a failure and preserves the resolved dependency tree and lock file in artifacts for analysis. These artifacts are not, by themselves, a vulnerability audit or a lock file committed to the repository. The portable archive includes a local acceptance tool. A stable release is not yet claimed.

## Manual Acceptance (Windows 10 and 11 x64)

Run as a regular user in Windows PowerShell 5.1 and PowerShell 7, in the classic console and Windows Terminal where applicable. Record the OS build and actual shell edition. The acceptance tool outputs only local version/build, diagnostics, and prompt timing; it does not collect host name, user name, IP, or command history.

```powershell
.\tests\acceptance.ps1 -Samples 20
```

Run it from an active Shellium session. Since RC.3, the report uses the binary and configuration of the active module rather than an arbitrary shellium.exe from PATH. Compare with 0.9.0 on the same machine; the first sample is not a measurement of new-process startup. Manually record startup timing and results:

- Clean installation and restart; check greeting, prompt, Studio and RGB preview, Tab/Ctrl+A, narrow window, and Esc recovery.
- Native systeminfo.exe, tasklist /FO CSV, and pipelines remain native; individual known commands are routed only in supported interactive PowerShell.
- Disable and re-enable the greeting: saved copies and absence of the default greeting after refusal.
- Status and Verify, upgrade, Backups, and Rollback; check preservation of the original profile. Do not test destructive scenarios on a valuable profile without a copy; use a sandbox.
- CMD shortcut and restoration of the original prompt; bridge recipes remain explicit.
- Check disabled animation, mono mode, and keyboard accessibility.

## Command Contracts

```sh
shellium health --json --strict
.\installer\Manage-Shellium.ps1 -Action Verify -Shell PowerShell
```

Health strict returns a non-zero code on warning/error while retaining the JSON report. Without strict, previous exit-code behavior is unchanged. Installer Verify does not write files and reports ActivationIntact, PayloadIntact, OriginalBackupIntact, and Healthy; automation should check Healthy. For an extracted ZIP, use `Setup.ps1 -Action VerifyInstallation`. No command repairs data.

Startup status retains enabled (a user startup.toml exists) and adds welcome_enabled (the default or custom greeting will appear). startup disable disables the built-in fallback greeting as well, preserving settings in startup.disabled.toml. Re-enabling with startup enable writes a new user configuration; subsequent disables create separate backups instead of overwriting the first.

## Release Conditions

- [x] Previous version 0.9.0 passed CI.
- [x] RC.2 passed Windows and Linux CI: [run 49052951853](https://github.com/Onmaynec/Shellium/actions/runs/49052951853), commit 3bd8c47. This is confirmation for RC.2, not manual acceptance.
- [x] RC.3 passed CI: [49059599315](https://github.com/Onmaynec/Shellium/actions/runs/49059599315).
- [ ] RC.4 passed CI on the PR and after merge.
- [ ] RC.4 RustSec audit completed successfully; warnings analyzed separately.
- [ ] Manual acceptance on Windows 10 and Windows 11.
- [ ] Performance comparison and defect analysis.
- [ ] Owner selects a license and adds LICENSE.
- [ ] Dependency analysis and vulnerability audit, artifact provenance, and signing policy.
- [ ] Owner approves the stable version and tag.

The tag workflow accepts numeric 0.x tags and semantic RC tags, publishing them only as pre-releases after CI. Stable 1.x tags are intentionally rejected until the owner updates the publishing policy after acceptance. Rust binary/package version is 1.0.0-rc.4; the PowerShell module uses numeric 1.0.0 with PSData prerelease rc4. No tag is created by this commit. Official package-manager registries and Authenticode signing are not claimed.
