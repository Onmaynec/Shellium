# Terminal Appearance & Personalization 0.3

Prompt themes and host appearance are independent. Windows Terminal appearance controls the profile's text area, font, cursor, colors, background image and transparency. Shellium does not replace the host, change the default terminal, change window chrome, or modify settings.json. Classic conhost does not consume Windows Terminal fragments.

## Presets and commands

terminal list: obsidian, ocean, cyberpunk, matrix, ember, arctic, paper, violet. terminal show NAME prints TOML. terminal new NAME FILE --from PRESET creates an editable non-reserved name. terminal validate FILE checks the file. terminal preview NAME [--file FILE] [--shell cmd|powershell|pwsh] outputs JSON (not a live host preview). terminal export NAME OUTPUT writes a new JSON fragment. For custom files, use --file FILE and the same internal name. Install, status, backup and remove work by name and shell. The default shell is cmd. The pwsh profile requires PowerShell 7 installed and discoverable. Font must already be installed; no fonts are downloaded.

Custom appearance supports 16 explicit RGB ANSI entries, foreground, background, selection, cursor color, optional tab color, face/size/weight, opacity 20–100, acrylic, cursor style, uniform padding, scrollbar and optional absolute local drive image (PNG/JPG/JPEG/BMP/GIF). Image file availability and rendering are the user's responsibility. Network/device/relative paths, interpolation and arbitrary commands are not accepted. Example: examples/studio.appearance.toml. Host/version limitations and user profile overrides can change rendering. Target Windows Terminal 1.17+; unblurred transparency requires Windows 11.

## Safe installation

terminal install NAME --shell SHELL writes one UTF-8 JSON fragment under %LOCALAPPDATA%/Microsoft/Windows Terminal/Fragments/Onmaynec.Shellium. It creates a new named profile and scheme, never an updates entry. Existing default profiles are not replaced. Reopen Terminal and select the new profile. Windows Terminal may persist its own overrides or orphaned profile records in settings.json; Shellium intentionally does not delete them.

terminal detect reports known settings locations (not a definitive installation detector). terminal status NAME --shell SHELL reports the fragment path and ownership state. terminal backup NAME OUTPUT --shell SHELL copies the owned fragment to a new file. terminal remove NAME --shell SHELL removes only an unchanged owned fragment, or clears an incomplete receipt. It refuses foreign or modified files. Exact original generated content is stored in %LOCALAPPDATA%/Shellium/terminal-receipts, separate from the fragment folder. Install is idempotent for identical contents; to change a preset, back up, remove, then install again. No global changes and no settings.json backup needed because that file is not touched. Concurrent external writers cannot be fully excluded. Do not edit receipt files.

For integrated CMD, first use Manage-Shellium.ps1 -Action Install -Shell Cmd, then terminal install NAME --shell cmd --integrated. It launches the installed CMD adapter. For PowerShell, normal current-user profile startup applies when installed with Manage-Shellium in that edition. Without these adapters the profiles are appearance-only. The --integrated option is CMD-only.

## Startup screen

startup list, startup preview developer, startup new developer FILE, startup validate FILE, startup enable developer [--file FILE], startup status, startup render and startup disable. The startup configuration is opt-in, independent of prompt/host themes. It is written beside shellium.toml (startup.toml) and never overwrites an existing file. Disable saves the previous configuration to startup.disabled.toml and refuses to overwrite an existing backup; move the old backup yourself before disabling again. Use startup enable --file PATH to restore a saved configuration. Rendering with no enabled file is silent. Newly installed adapters invoke render once at launch; manual sessions can invoke it explicitly. Older installations require uninstall/reinstall; no in-place upgrade.

Custom greeting and up to 12 custom logo lines are plain text, not commands. Available fields: user, host, platform, architecture, cpu_threads (available logical parallelism), version. No hardware model, total RAM or GPU detection in this release. No external commands or network calls from the Rust banner. ANSI preview respects host capabilities; --color always is explicit. Native PowerShell 5.1 encoding can affect non-ASCII startup text. Use ascii=true for legacy hosts.

References: https://learn.microsoft.com/en-us/windows/terminal/json-fragment-extensions and https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-appearance.
