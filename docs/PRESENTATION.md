# Presentation Engine 0.6.2

Historical guide for version 0.6.2; the current implementation differs (see the note at the end).

In interactive Windows PowerShell / PowerShell 7, after `Enable-Shellium` and `Enable-ShelliumPresentation`, the short commands `systeminfo`, `ipconfig`, `tasklist`, and `shellium` are available. The first three wrappers display a report only when called plainly with no arguments. For scripts, pipelines, redirection, and strict compatibility, always invoke the original .exe. The ipconfig and tasklist reports are summaries, not copies of system output. tasklist shows 20 processes by working-set size.

Explicit commands:
- `Show-ShelliumSystemInfo [-AsObject] [-NoAnimation]`
- `Show-ShelliumDirectory [-Path PATH] [-Force]`
- `Show-ShelliumNetwork [-AsObject]`
- `Show-ShelliumProcesses [-Top 20] [-AsObject]`
- `Show-ShelliumPing -ComputerName HOST [-Count 4] [-AsObject]` (1–10 requests, ICMP, 1500 ms per request excluding DNS)
- `Show-ShelliumGitStatus [-Path PATH] -Trusted` (trusted local repository only; does not change Git settings)

`Set-ShelliumPresentationStyle -Style modern|minimal|mono [-NoAnimation]` changes the current session mode. modern uses colored headings and indicators; minimal uses compact values; mono avoids forced colors. NoAnimation disables Write-Progress stages. No artificial delays are added. `Get-ShelliumPresentationStatus` reports active wrappers and style. Command bindings belong to separate dynamic PowerShell modules; `Disable-ShelliumPresentation` removes Shellium-owned wrappers and preserves external changes. On conflict, it leaves the changed command in place and warns.

Tab first attempts to accept the PSReadLine suggestion, then invokes ordinary completion if the buffer has not changed. Ctrl+Spacebar opens the menu. Ctrl+A selects the editable line, not the entire screen. Unknown user bindings are preserved. Interactive keys require manual testing.

To update an installed version, build the new binary, check installation status, run Uninstall and Install for the relevant PowerShell edition, then open a new session. Installation does not change system PATH, enable CMD AutoRun, or bypass execution policy. Do not force removal when the profile conflicts. CMD and Clink do not receive the PowerShell Presentation Engine; automatic execution of foreign syntax is not implemented. dir, ping, and git are not intercepted automatically. The style is not persisted across sessions yet.

**Since 0.6.3:** the wrappers described above were replaced by interactive editor routing. Current behavior is described in the [Visual Environment](VISUAL.md).
