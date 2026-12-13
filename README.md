<p align="center"><img src="assets/shellium.png" alt="Shellium" width="520"></p>

# Shellium

**Your Shell. Your Rules.**

Windows shell customization framework for CMD, Windows PowerShell and PowerShell 7.

**Current milestone: v1.0.0-rc.2 — Production preparation.** Includes optional per-user installation, prompt themes and Windows Terminal appearance fragments.

## Download & install (Windows x64)

Use the portable ZIP and SHA-256 sidecar from a successful [GitHub Actions run](https://github.com/Onmaynec/Shellium/actions) or [Releases](https://github.com/Onmaynec/Shellium/releases) when published. Verify the archive, extract and run `.\Setup.ps1` in PowerShell. No Rust required. See [Distribution guide](docs/DISTRIBUTION.md).

## Production candidate diagnostics

Run `shellium health --json --strict` to inspect configuration without writes. See [RC acceptance matrix](docs/RELEASE-CANDIDATE.md) for pending Windows compatibility, performance and release gates. The candidate is not yet a stable release. See [production acceptance](docs/PRODUCTION.md).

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

Thirteen built-in themes are available, including seven new RGB palettes. Preview uses sample user, directory and branch data. Automatic color is disabled for redirected output, NO_COLOR, dumb terminals and unrecognized Windows hosts. Explicit --color always emits ANSI even when redirected.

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

## Theme Engine 0.2

```powershell
shellium theme list
shellium theme show ocean
shellium theme capabilities ocean
shellium theme new my-theme my-theme.toml --from ocean
shellium theme preview ocean --color always
shellium theme validate examples/developer.theme.toml
shellium theme import examples/developer.theme.toml
shellium theme apply developer
shellium profile create work --theme developer --ascii
shellium profile switch work
shellium theme reset
```

Use the built executable path if it is not on PATH. Apply/switch persists a separate active selection; re-enable or reopen the shell to see changes. Custom themes and profiles are local TOML data, never scripts. See [Theme Engine](docs/THEMES.md) for the schema and shell limitations. Existing alpha installations must be uninstalled and installed again to update the managed binary and module.

## Terminal Appearance 0.3

Eight built-in host presets and custom appearance templates. The prompt theme and Windows Terminal profile are independent.

```cmd
target\release\shellium.exe terminal list
target\release\shellium.exe terminal detect
target\release\shellium.exe terminal preview ocean
target\release\shellium.exe terminal install ocean --shell cmd
target\release\shellium.exe terminal install violet --shell powershell
target\release\shellium.exe terminal status ocean --shell cmd
target\release\shellium.exe terminal remove ocean --shell cmd
target\release\shellium.exe startup preview developer
target\release\shellium.exe startup enable developer
```

Open Windows Terminal and select the new Shellium profile. For CMD with the installed prompt and startup screen, install the CMD adapter first and use `terminal install ocean --shell cmd --integrated` instead of the plain install. For PowerShell, install the current-user profile with the existing installer. Previously installed payloads need uninstall/reinstall to load the new startup renderer. See [appearance and startup guide](docs/TERMINAL.md).

## Developer Context 0.4

```powershell
.\target\release\shellium.exe context inspect --json
.\target\release\shellium.exe context tools
.\target\release\shellium.exe context tools --versions
.\target\release\shellium.exe context git --trusted
.\target\release\shellium.exe system --cpu --json
Enable-Shellium -BinaryPath .\target\release\shellium.exe -Theme workbench
Update-ShelliumContext
```

The workbench theme displays available live developer/system segments in PowerShell. Native CMD skips unsupported segments. Tool execution and full Git status are explicit only. See [Developer Context](docs/CONTEXT.md).

Unified setup (PowerShell): ` .\installer\Setup-Workspace.ps1 -Action Plan -Shell PowerShell` then use `-Action Install` after reviewing the plan. Use `-Shell Cmd` for integrated CMD. Existing installed binaries from older versions must be removed/reinstalled first.

## Smart Shell 0.5

From a PowerShell session with the current Shellium module enabled:

```powershell
Save-ShelliumBookmark work
Jump-Shellium work
Enable-ShelliumSmart
Get-ShelliumSmartStatus
Get-ShelliumHistoryStats
Measure-ShelliumPrompt

```

The CLI supports bookmark, favorite and alias catalogs. Optional PSReadLine prediction and favorite insertion never execute saved command text automatically. An optional Clink Lua adapter provides CMD command completion. See [Productivity](docs/PRODUCTIVITY.md) for commands, context rules and limitations.

## Interactive Theme Studio 0.6

Run `shellium studio` for the numbered interactive configuration hub. Edit prompt themes, RGB palettes, segments, terminal appearance and startup banners; manage profiles and productivity entries, import/export and inspect diagnostics. Explicit confirmation before writes. See [Studio guide](docs/STUDIO.md).

## Presentation Engine 0.6.2

Russian Studio, managed interactive startup, formatted system information, configurable PSReadLine keys and explicit cross-shell bridge. See [Experience guide (RU)](docs/EXPERIENCE.md) and [Presentation Engine](docs/PRESENTATION.md).

## Visual Experience 0.6.3

Persistent visual settings, interactive PSReadLine routing without shadowing native commands, bounded tree view and Cargo build summary. See [Visual guide (RU)](docs/VISUAL.md).

## Studio 2.0 (0.6.4)

Run `shellium studio` for an arrow-key dashboard and live RGB editor. `--classic` opens the previous menus. Fixed cross-shell recipes via `shellium bridge plan/run`, persistent keyboard preferences, disk report and managed `Upgrade` action. See [Studio 2.0](docs/STUDIO2.md).

## Unified Experience 0.6.5

Searchable command palette (F2), system monitor, shell signature inspection, persistent Tab modes and profile activation panel. See [Unified Experience](docs/UNIFIED.md).

## Extension SDK 0.7.0

Declarative local packages for command references, themes and presentation presets. Install disabled, review and explicitly approve. Run `shellium plugin --help` or open Studio → Extensions. See [Extension SDK](docs/EXTENSIONS.md) and [example package](examples/extensions/dev-workbench.toml).

## Configuration

Optional default file: `%LOCALAPPDATA%\Shellium\shellium.toml`. Shellium does not create it automatically. See [example](examples/shellium.toml). Missing default configuration uses built-in defaults; invalid configuration fails visibly. An explicit file must exist. Diagnostics return JSON with exit status 1 for invalid/unreadable configuration.

## Scope and development

Shellium changes the PowerShell or CMD prompt only when explicitly enabled in the current session. Session activation does not edit profiles. Explicit installation may add a managed profile block or shortcut; appearance installs only separate Terminal fragments. No registry changes, background service, telemetry or command execution from themes. Windows x64 is the target; Linux CI checks portable core behavior. Opt-in per-user installation is available through the PowerShell installer.

See [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md) and [changelog](CHANGELOG.md). The proposed MIT license remains pending approval.

Shellium is independent and not affiliated with Microsoft or similarly named projects.
