# Distribution & Deployment — 1.0.0-rc.2

## Ready-to-use Windows x64 package

A successful Windows CI run produces the artifact shellium-portable-windows-x64 with shellium-1.0.0-rc.2-windows-x64.zip and its .sha256 sidecar. A version tag v1.0.0-rc.2 triggers the release workflow, which runs all CI checks again and publishes a GitHub prerelease only if they succeed. Until that happens, use the CI artifact. No Rust or Git is required on a recipient's computer.

Download both files from the same trusted GitHub release/run, then compare the SHA-256 independently before extracting:

    Get-FileHash .\shellium-1.0.0-rc.2-windows-x64.zip -Algorithm SHA256
    Get-Content .\shellium-1.0.0-rc.2-windows-x64.zip.sha256

The first hex field must match. Extract to a new directory, open Windows PowerShell (5.1 or 7), change to that directory and run:

    .\Setup.ps1 -Action Verify
    .\Setup.ps1

Menu options allow Studio, installation/status, upgrade and removal. For an explicit operation:

    .\Setup.ps1 -Action Install -Shell PowerShell
    .\Setup.ps1 -Action Install -Shell Cmd
    .\Setup.ps1 -Action Upgrade -Shell PowerShell

Close other active shells before upgrade and use a fresh shell afterwards. Install separately in each PowerShell edition. CMD uses the Shellium CMD Start menu shortcut. No administrator requirement, registry AutoRun, system PATH changes or execution-policy bypass. If scripts are blocked by policy, review the source and follow your organisation's approved execution policy; do not disable security globally.

Portable CLI is .\target\release\shellium.exe studio. It uses normal user configuration by default; use --config with a separate local path for isolated data. The archive includes docs, examples, schemas and shell integrations. Do not place private data in the extracted package root: the verifier refuses unlisted files. The package itself is not an Authenticode signature; a checksum protects integrity relative to a trusted expected digest, not publisher identity. A modified verifier cannot authenticate itself.

## Local update and rollback

Download/extract a newer package and verify the archive and manifest. Run Setup.ps1 -Action Upgrade. The managed installer checks hashes and retains changed old files and the old manifest in installation-backups/upgrade-ID. If the upgraded installation is healthy but you want the previous payload:

    .\installer\Manage-Shellium.ps1 -Action Rollback -Shell PowerShell -BackupId ID

Replace ID with the 32-character identifier reported in the upgrade backup path. The manager checks backup ownership, current profile, current payload and old hashes. It preserves the profile and makes an undo backup. Only backups with all required differing files are usable (normally the immediately preceding upgrade). Config/theme/extension data is not rolled back. Close other shells before rollback. Interrupted writes require manual inspection and recovery; this is not a crash-atomic transaction.

## Build and publication

On a Windows x64 development machine: cargo build --release, then .\distribution\Build-Package.ps1. The builder checks the binary's version against Cargo.toml, packages a controlled file list, verifies package.json, emits a ZIP and SHA-256 file. Existing outputs are not overwritten. CI checks extracted files, tampering, install/upgrade/rollback in a sandbox. Publication uses a tag, not an unrestricted updater. Releases are prereleases during 0.x development.

Scoop and WinGet: packaging preparation only; no submission or official package IDs claimed. The portable ZIP keeps target/release/shellium.exe as the executable path. A Scoop bucket can use the ZIP URL, SHA256 and bin path; users must opt in separately to profile installation. A WinGet ZIP portable manifest needs a confirmed public release URL, hash, publisher/package ID and manifest validation. See distribution/README.md. No self-update from the internet and no automatic install of downloaded code.

See [Release candidate](RELEASE-CANDIDATE.md) for backup discovery and acceptance gates.

For final release gates see [Production preparation](PRODUCTION.md).
