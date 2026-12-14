# Package Manager Manifest Preparation

## Scoop

After a public release is available, generate a manifest using the actual version, URL, and SHA-256. The binary path inside the extracted archive is `target/release/shellium.exe`. Do not add post_install scripts that modify a shell profile. Users may explicitly run `Setup.ps1` from the package directory.

## WinGet

After a public release is available and the publisher/package identifier have been approved, prepare a portable ZIP manifest with Architecture x64, NestedInstallerType portable, and NestedInstallerFiles RelativeFilePath `target/release/shellium.exe`. Validate it with `winget validate` and follow the official submission process. Do not claim package availability before acceptance. Shell integrations are separate from the portable binary.

Manifests with placeholder checksums must not be distributed as installable packages.
