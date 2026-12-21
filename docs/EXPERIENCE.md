# Shellium 0.6.1 — User Experience

This guide describes version 0.6.1 behavior. For current routing and key changes, see [Visual Environment](VISUAL.md) and [Unified Environment](UNIFIED.md).

## Persistent Integration

First build the project with `cargo build --release`. Select the theme with `shellium.exe theme apply workbench`. Then run `installer/Manage-Shellium.ps1 -Action Plan -Shell PowerShell` and `-Action Install -Shell PowerShell`. If an older installation exists, check Status and run Uninstall before Install; conflicting user files are not overwritten. Installation adds a protected block to the profile for the current PowerShell edition. In interactive ConsoleHost, it enables suggestions (if supported by the installed PSReadLine version), keys, formatting, and a greeting. These can also be enabled separately in ordinary PowerShell without installation. If the PowerShell profile is blocked by execution policy, installation does not change the policy. Use Shellium with the installed profile, not `-NoProfile`.

For CMD: run `Manage-Shellium.ps1 -Action Install -Shell Cmd`, then open the Shellium CMD shortcut or install a new Windows Terminal fragment: `shellium.exe terminal install obsidian --shell cmd --integrated`. If needed, manually select it as the default profile in Windows Terminal settings. Existing non-integrated profiles are not changed automatically. CMD is not registered through system AutoRun. PATH is extended only inside integrated CMD; the `doskey ps` macro is added only if the name is free. Uninstallation is performed by closing the session; the doskey macro may remain in a shared console session.

## Appearance and Keys

In an active PowerShell session: `Enable-ShelliumPresentation`, `Enable-ShelliumSmart`, `Enable-ShelliumKeys`. With no arguments, `systeminfo` in an interactive session displays a concise report in Russian with a memory indicator and Write-Progress stages. The original full report is `systeminfo.exe`. For machine processing, use the original program or `Show-ShelliumSystemInfo -AsObject`. The summary output through Write-Host is not intended for redirection or pipeline processing; use the explicit .exe for such scenarios. Disable animation with `Enable-ShelliumPresentation -NoAnimation`. The report does not show product IDs or IP addresses. `Show-ShelliumDirectory` provides formatted file output without changing standard `dir`. `shellium studio` / `Open-ShelliumStudio` open Studio from any directory when presentation mode is active; existing commands are preserved.

Tab accepts a history prediction, Ctrl+Space opens the standard completion menu, Ctrl+A selects the entire editable line, Ctrl+L clears the screen, and Ctrl+R searches history. Right-arrow and Shift+Tab remain unchanged. Tab intentionally no longer cycles through candidates; Ctrl+Space replaces that behavior. Unknown user bindings and Vi mode are not changed. `Disable-ShelliumKeys` restores previous built-in handlers if they have not been changed externally. Ctrl+A does not select the entire scrollback; that is a separate host feature. Clink/CMD do not receive these bindings.

## Between Shells

In PowerShell, `Invoke-ShelliumCmd 'dir /b'` runs an explicit CMD command string. In integrated CMD, `ps Get-Date` uses Windows PowerShell without a profile (for complex expressions, use `powershell.exe -NoProfile -Command` with proper quoting). Unknown commands are not automatically run in another shell; failed commands are not retried, and syntax is not rewritten. Changing directory in a child shell does not change the parent shell's directory.

Studio was localized for Russian users: presets and palettes were selected by number, and the color editor accepted localized color names, HEX, and RGB values. Confirmation accepted the localized affirmative response or yes. Some low-level Rust messages remained in English. This is not a full-screen TUI. Arbitrary command styling and fully transparent cross-shell routing are not implemented; expand only known commands incrementally. All changes are reversible through the managed installation.

Since 0.6.2: updated commands and fallback Tab completion are described in the [presentation engine](PRESENTATION.md).
