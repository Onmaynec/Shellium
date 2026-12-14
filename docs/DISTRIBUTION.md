# Distribution and Deployment — 1.0.0-rc.4

## Windows x64 Package

A successful Windows CI run creates the `shellium-portable-windows-x64` artifact containing `shellium-1.0.0-rc.4-windows-x64.zip` and a separate `.sha256` file. The `v1.0.0-rc.4` tag starts the release workflow, which repeats all CI checks and publishes a GitHub pre-release only if they pass. Until then, use the CI artifact. Rust and Git are not required on the recipient's machine.

Download both files from the same trusted release or GitHub run, then independently compare SHA-256 before extracting:

```powershell
Get-FileHash .\shellium-1.0.0-rc.4-windows-x64.zip -Algorithm SHA256
Get-Content .\shellium-1.0.0-rc.4-windows-x64.zip.sha256
```

The first hexadecimal field must match. Extract to a new directory, open Windows PowerShell (5.1 or 7), navigate to the directory, and run:

```powershell
.\Setup.ps1 -Action Verify
.\Setup.ps1
```

The menu lets you open Studio, verify the installation, install, upgrade, or uninstall. For an explicit operation:

```powershell
.\Setup.ps1 -Action Install -Shell PowerShell
.\Setup.ps1 -Action Install -Shell Cmd
.\Setup.ps1 -Action Upgrade -Shell PowerShell
```

Close other active shells before upgrading and open a new one afterward. Installation is performed separately for each PowerShell edition. CMD uses the Shellium CMD shortcut in the Start menu. No administrator rights are required, no registry AutoRun or system PATH changes are made, and execution policy is not bypassed. If scripts are blocked, inspect the sources and follow your organization's approved policy; do not disable protection globally.

Portable CLI: `./target/release/shellium.exe studio`. The normal user configuration is used by default; for isolated data, pass `--config` with a separate local path. The archive includes documentation, examples, schemas, and integrations. Do not place personal data in the extracted package root: verification rejects unlisted files. The package is not Authenticode-signed; the checksum protects integrity relative to a trusted expected hash but does not authenticate the publisher. A modified verifier cannot attest to itself.

## Local Upgrade and Rollback

Download and extract a newer package, then verify the archive and manifest. Run `Setup.ps1 -Action Upgrade`. The managed installer verifies hashes and saves modified old files and the previous manifest under `installation-backups/upgrade-ID`. If the upgraded installation is healthy but you need the previous file set:

```powershell
.\installer\Manage-Shellium.ps1 -Action Rollback -Shell PowerShell -BackupId ID
```

Replace ID with the 32-character identifier from the backup path. The installer checks backup ownership, the current profile, current files, and old hashes. The profile is preserved, and a backup is created to undo the rollback. Only backups containing all required changed files are suitable (usually the immediately preceding upgrade). Settings, themes, and extension data are not rolled back. Close other shells. An interrupted write requires manual inspection and recovery; this is not crash-atomic transaction handling.

## Build and Publish

On a Windows x64 developer machine, run `cargo build --release`, then `.\distribution\Build-Package.ps1`. The packager compares the binary version with Cargo.toml, packages a controlled file list, validates package.json, and creates a ZIP and SHA-256 file. Existing outputs are not overwritten. CI checks extracted files, change detection, installation, upgrade, and rollback in a sandbox. Publishing is tag-based, not through an unrestricted update mechanism. During development, 0.x releases are pre-releases; RC candidates are also pre-releases.

Scoop and WinGet: packaging preparation only; submission and official package identifiers are not claimed. In the portable ZIP, the binary is at `target/release/shellium.exe`. Scoop may use the archive URL, SHA256, and bin path; the user separately confirms shell profile installation. A WinGet portable ZIP manifest requires a verified public release URL, hash, publisher/package ID, and validation. See `distribution/README.md`. There is no self-updater that downloads from the internet or automatically installs downloaded code.

See the [release candidate guide](RELEASE-CANDIDATE.md) for backup discovery and acceptance conditions.

Stable release requirements: [production readiness](PRODUCTION.md).
