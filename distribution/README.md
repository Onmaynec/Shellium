# Package manager preparation

## Scoop

After a public release exists, generate a manifest with the actual release version, URL and SHA-256. The bin path inside the extracted archive is target/release/shellium.exe. Do not add profile-changing post_install scripts. Users may run Setup.ps1 explicitly from the package directory.

## WinGet

After a public release exists and publisher/package ID are agreed, prepare a ZIP portable installer manifest with Architecture x64, NestedInstallerType portable, and NestedInstallerFiles RelativeFilePath target/release/shellium.exe. Validate using winget validate and the official submission process. Do not claim an available package until accepted. Shell integration is separate from the portable binary.

No package-manager manifest with placeholder checksums is distributed as an installable package.
