<p align="center"><img src="assets/shellium.png" alt="Shellium" width="520"></p>

# Shellium

**Your shell. Your rules.**

Shellium is a Windows command-shell personalization platform for CMD, Windows PowerShell 5.1, and PowerShell 7. It provides prompt themes, terminal appearance profiles, developer context, productivity helpers, an interactive Studio, and a declarative extension system.

<sub>Current development stage: <strong>v1.0.0-rc.4</strong>. This is a release candidate, not a stable release.</sub>

## Highlights

- 13 built-in prompt themes, custom themes, profiles, and RGB palettes.
- Session-based PowerShell and CMD integrations with explicit enable/disable operations.
- Windows Terminal profile fragments and startup presentation presets.
- Developer context, opt-in tool/version inspection, and Git status reporting.
- Bookmarks, favorites, aliases, and optional PSReadLine/Clink helpers.
- Interactive Studio for themes, appearance, startup, profiles, and extensions.
- Declarative local extensions with explicit approval and no automatic command execution.
- User-scoped installation, integrity checks, backups, upgrade, and rollback workflows.

## Download and install

Use the portable ZIP and its SHA-256 checksum from a successful [GitHub Actions run](https://github.com/Onmaynec/Shellium/actions) or the [Releases](https://github.com/Onmaynec/Shellium/releases) page when a package is published. Verify the archive, extract it, and run `Setup.ps1` from PowerShell. Rust is not required to use a packaged build.

See the [distribution guide](docs/DISTRIBUTION.md) and [installation guide](docs/INSTALLATION.md).

## Build from source

Install stable Rust with [rustup](https://rustup.rs/), then run:

```powershell
cargo build --release --locked
cargo test --all-targets --locked
```

On Windows, the executable is `target\\release\\shellium.exe`.

## Quick start

```powershell
shellium --version
shellium doctor --json
shellium theme list
shellium theme preview cyberpunk
shellium theme preview matrix --ascii
shellium config validate --file examples/shellium.toml
```

## PowerShell integration

From the repository root after building:

```powershell
Import-Module .\\integrations\\powershell\\Shellium.psd1
Enable-Shellium -BinaryPath .\\target\\release\\shellium.exe -Theme cyberpunk
Get-ShelliumSession
Disable-Shellium
```

Importing the module alone does not change the session. The module restores the previous prompt when disabled or unloaded, provided the prompt is still owned by Shellium.

See the [PowerShell guide](docs/POWERSHELL.md).

## CMD integration

From the repository root in `cmd.exe` after building:

```bat
set "SHELLIUM_CMD_THEME=cyberpunk"
call integrations\\cmd\\enable.cmd
target\\release\\shellium.exe cmd status
call integrations\\cmd\\disable.cmd
```

Set `SHELLIUM_CMD_COLOR=never` for plain text, or `always` only when the host supports ANSI. Remove the theme environment variable to use the TOML configuration.

See the [CMD integration guide](docs/CMD.md).

## User-scoped installation

Run the installer from PowerShell:

```powershell
.\\installer\\Manage-Shellium.ps1 -Action Plan -Shell PowerShell
.\\installer\\Manage-Shellium.ps1 -Action Install -Shell PowerShell
.\\installer\\Manage-Shellium.ps1 -Action Install -Shell Cmd
.\\installer\\Manage-Shellium.ps1 -Action Status -Shell Cmd
```

PowerShell editions are installed separately. CMD is launched through the Shellium CMD shortcut; the global CMD AutoRun setting is not modified. Review the plan before installation.

## Studio and extensions

Run `shellium studio` to open the interactive Studio. Use `shellium plugin --help` to inspect the extension commands. Extensions are installed disabled and require explicit review and approval before their components become available. Shellium does not automatically execute extension commands.

See the [Studio guide](docs/STUDIO2.md), [extension SDK](docs/EXTENSIONS.md), and [architecture overview](docs/ARCHITECTURE.md).

## Configuration

The optional default configuration path is `%LOCALAPPDATA%\\Shellium\\shellium.toml`. Shellium does not create this file automatically. If it is absent, built-in defaults are used. An explicitly selected configuration file must exist and pass validation.

See [examples/shellium.toml](examples/shellium.toml).

## Documentation language

English is the sole language for project documentation, release notes, issue and pull request descriptions, contribution guidance, and user-facing repository text. Technical identifiers, command names, configuration keys, and compatibility-sensitive values remain unchanged.

## Scope and safety

Shellium changes a PowerShell or CMD prompt only after an explicit session activation. Persistent installation is a separate, opt-in operation. Theme and extension content is declarative; themes do not execute commands. Shellium has no background service or telemetry. Windows x64 is the primary target; Linux CI validates the portable core.

See the [roadmap](docs/ROADMAP.md), [changelog](CHANGELOG.md), and [contribution guide](CONTRIBUTING.md). The proposed license has not yet been approved.

Shellium is an independent project and is not affiliated with Microsoft.
