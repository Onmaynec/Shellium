# Unified Experience & Intelligent Routing 0.6.5

Studio: shellium studio. F2 opens the searchable command palette (also a menu entry); type Russian/English keywords, use arrows, Enter displays a command, Esc returns. The palette never executes commands. CLI: shellium palette "память" or shellium palette systeminfo --json. PowerShell: Find-ShelliumCommand systeminfo.

The system monitor uses local Windows API snapshots with an approximately one-second refresh. CPU and RAM utilization, battery/power, platform and processor thread count. Space pauses, R refreshes, Esc exits. CLI shellium monitor; --once or redirected I/O returns a single JSON snapshot. Unsupported metrics are unavailable, not fabricated. The screen redraws on fresh data, resize or user input, not continuously.

Profiles now have a full-screen list and explicit activation confirmation. N opens the existing guided creation menu. Remaining text-based editors are unchanged. The classic mode remains available.

Routing: shellium route inspect --shell cmd -- Get-Date; for multi-word input quote the entire line after --, e.g. shellium route inspect --shell powershell -- "dir /b". Output contains verdict, suggested shell, reason, and an optional fixed bridge recipe. The PowerShell helper Get-ShelliumShellHint -Shell cmd -Line 'Get-Date' returns the same data. Only a small set of exact, standalone signatures is recognized. Ambiguous commands, expansions, quoting, pipes and redirections are not classified as safe. The classifier does not execute, rewrite, intercept errors, or retry commands. If a recipe is available, explicitly choose shellium bridge run RECIPE. Do not pass secrets to command-line inspection.

Tab modes are persisted in visual.toml: smart (prediction then completion), complete (standard forward completion), native (leave Tab alone). shellium visual set --tab native. The keys flag remains independent. Old config defaults to smart. Studio visual settings expose all three modes; reopen shell or re-enable presentation to apply. Unknown user bindings remain preserved. No arbitrary shortcut remapping.

Show-ShelliumError displays a selected PowerShell ErrorRecord (default latest error) with a colored message, category, ID and command name. It does not modify global error handling or intercept stderr. Error messages may contain private data; inspect before sharing.

New features do not require additional dependencies beyond those in 0.6.4. Existing integrated CMD receives CLI palette, monitor and route inspection; PowerShell-specific editor bindings are not installed in CMD. Cross-shell execution remains explicit. Full-screen rendering and interactive key handling need manual acceptance.
