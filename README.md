# Shellium

**Your Shell. Your Rules.**

Windows shell customization framework for CMD, Windows PowerShell and PowerShell 7.

**Current milestone: v0.1.0-alpha.4 — Safe Installation.** This is a developer preview, not a shell installer.

## Build

Install stable Rust via [rustup](https://rustup.rs/), then:

```sh
cargo build --release
cargo test --all-targets
```

On Windows the executable is `target\release\shellium.exe`. Build artifacts may be available on successful [GitHub Actions runs](https://github.com/Onmaynec/Shellium/actions).

## Usage

```sh
shellium --version
shellium doctor --json
shellium theme list
shellium theme preview cyberpunk
shellium theme preview matrix --ascii
shellium theme preview arctic --color always
shellium config validate --file examples/shellium.toml
shellium --config examples/shellium.toml theme preview
```

The five built-in themes are Obsidian, Arctic, Cyberpunk, Matrix and Minimal. Preview uses sample user, directory and branch data. Automatic color is disabled for redirected output, NO_COLOR, dumb terminals and unrecognized Windows hosts. Explicit --color always emits ANSI even when redirected.

## PowerShell session

From the repository root, after building:

```powershell
Import-Module .\integrations\powershell\Shellium.psd1
Enable-Shellium -BinaryPath .\target\release\shellium.exe -Theme cyberpunk
Get-ShelliumSession
Enable-Shellium -BinaryPath .\target\release\shellium.exe -Theme matrix -Ascii
Disable-Shellium
```

For a downloaded CI artifact, use the actual paths to the module and executable. If shellium.exe is on PATH, omit -BinaryPath. Omit -Theme to use TOML configuration; -ConfigPath selects a configuration file. Use -Color Never for classic hosts or -Color Always only on ANSI-capable hosts. Import alone changes nothing. Removing the module restores the previous prompt if Shellium still owns it.

See [PowerShell integration](docs/POWERSHELL.md) for details.

## CMD session

From the repository root in cmd.exe (after building):

```bat
set "SHELLIUM_CMD_THEME=cyberpunk"
call integrations\cmd\enable.cmd
target\release\shellium.exe cmd status
set "SHELLIUM_CMD_THEME=matrix"
call integrations\cmd\enable.cmd
call integrations\cmd\disable.cmd
```

Set `SHELLIUM_CMD_COLOR=never` for plain output; `always` only for ANSI-capable hosts. Unset the theme variable to use TOML defaults. No Clink is required. See [CMD integration](docs/CMD.md).

## Per-user installation (Windows)

From a PowerShell console, after building:

```powershell
.\installer\Manage-Shellium.ps1 -Action Plan -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Install -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Install -Shell Cmd
.\installer\Manage-Shellium.ps1 -Action Status -Shell Cmd
.\installer\Manage-Shellium.ps1 -Action Uninstall -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Uninstall -Shell Cmd
```

Run the PowerShell installation separately in each desired edition. CMD is launched from the Shellium CMD Start menu shortcut, not global AutoRun. See [installation documentation](docs/INSTALLATION.md) for limitations and recovery.

## Configuration

Optional default file: `%LOCALAPPDATA%\Shellium\shellium.toml`. Shellium does not create it automatically. See [example](examples/shellium.toml). Missing default configuration uses built-in defaults; invalid configuration fails visibly. An explicit file must exist. Diagnostics return JSON with exit status 1 for invalid/unreadable configuration.

## Scope and development

Shellium changes the PowerShell or CMD prompt only when explicitly enabled in the current session. No profile edits, registry changes, background service, telemetry or command execution from themes. Windows x64 is the target; Linux CI checks portable core behavior. Opt-in per-user installation is available through the PowerShell installer.

See [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md) and [changelog](CHANGELOG.md). The proposed MIT license remains pending approval.

Shellium is independent and not affiliated with Microsoft or similarly named projects.
