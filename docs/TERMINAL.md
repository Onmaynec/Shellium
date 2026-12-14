# Terminal Appearance and Personalization 0.3

The prompt theme and host appearance are independent. Windows Terminal appearance controls the profile's text area, font, cursor, colors, background, and transparency. Shellium does not replace the host, change the default terminal, alter window chrome, or edit settings.json. Classic conhost does not use Windows Terminal fragments.

## Presets and Commands

`terminal list`: obsidian, ocean, cyberpunk, matrix, ember, arctic, paper, violet. `terminal show NAME` prints TOML. `terminal new NAME FILE --from PRESET` creates an editable, non-reserved name. `terminal validate FILE` validates the file. `terminal preview NAME [--file FILE] [--shell cmd|powershell|pwsh]` outputs JSON (not a live host preview). `terminal export NAME OUTPUT` writes a new JSON fragment. For custom files, pass `--file FILE` and the same internal name. Install, status, backup, and remove operate by name and shell. Default shell is cmd. The pwsh profile requires PowerShell 7 to be installed and available. Fonts must already be installed; fonts are not downloaded.

Custom appearance supports 16 explicit RGB ANSI colors, foreground, background, selection, cursor, optional tab color, font family/size/weight, transparency 20–100, acrylic, cursor style, uniform padding, scrollbar, and an optional image using an absolute local-disk path (PNG/JPG/JPEG/BMP/GIF). Image availability and rendering are the user's responsibility. Network, device, and relative paths, interpolation, and arbitrary commands are prohibited. Example: `examples/studio.appearance.toml`. Host/version limitations and user overrides may affect the result. Target Windows Terminal version is 1.17+; transparency without blur requires Windows 11.

## Safe Installation

`terminal install NAME --shell SHELL` writes one UTF-8 JSON fragment to `%LOCALAPPDATA%/Microsoft/Windows Terminal/Fragments/Onmaynec.Shellium`. It creates a new named profile and scheme, not an updates entry. Default profiles are not replaced. Reopen Terminal and select the new profile. Windows Terminal may retain its own overrides or leftover profile entries in settings.json; Shellium intentionally does not remove them.

`terminal detect` shows known settings paths, not definitive installation detection. `terminal status NAME --shell SHELL` reports fragment path and ownership state. `terminal backup NAME OUTPUT --shell SHELL` copies its own fragment to a new file. `terminal remove NAME --shell SHELL` removes only an unchanged owned fragment or clears an incomplete receipt. Foreign and modified files are refused. Exact original content is stored separately from fragments under `%LOCALAPPDATA%/Shellium/terminal-receipts`. Installation is idempotent for identical content; to change presets, create a copy, remove, and install again. No global changes are made, and no settings.json backup is needed because that file is untouched. Concurrent external writes cannot be fully prevented. Do not edit receipts.

For integrated CMD, first run `Manage-Shellium.ps1 -Action Install -Shell Cmd`, then `terminal install NAME --shell cmd --integrated`. This launches the installed CMD adapter. PowerShell uses the ordinary current-user profile when Manage-Shellium is installed for the desired edition. Without adapters, profiles change appearance only. `--integrated` is available only for CMD.

## Welcome Screen

Commands: `startup list`, `startup preview developer`, `startup new developer FILE`, `startup validate FILE`, `startup enable developer [--file FILE]`, `startup status`, `startup render`, and `startup disable`. Greeting configuration is independent of prompt/host themes. It is stored beside shellium.toml (`startup.toml`) without overwriting an existing file. In the original 0.3, Disable saved settings to startup.disabled.toml and refused to overwrite an existing backup; the previous copy had to be moved before disabling again. Use `startup enable --file PATH` to restore saved settings. `startup render` prints nothing when no enabled file exists. The 0.3 adapters called render once at startup; manual sessions may call it explicitly. Older installations then required reinstalling. Current default greeting and sequential backup behavior are described in [Stable Release Preparation](PRODUCTION.md).

Custom greeting and up to 12 logo lines are plain text, not commands. Fields: user, host, platform, architecture, cpu_threads (available logical parallelism), version. The Rust banner at this stage has no hardware model, total RAM, or GPU. No external commands or network calls. ANSI preview considers host capabilities; `--color always` is explicit. Windows PowerShell 5.1 encoding may affect non-ASCII text. Use ascii=true for older hosts.

References: https://learn.microsoft.com/en-us/windows/terminal/json-fragment-extensions and https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-appearance.
