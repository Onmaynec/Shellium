# Unified Environment and Smart Routing 0.6.5

**Studio:** `shellium studio`. F2 opens the search palette (also available as a separate menu item); enter Russian or English keywords, use arrows, and press Enter to view a command; Esc returns. The palette never executes commands. CLI: `shellium palette "memory"` or `shellium palette systeminfo --json`. PowerShell: `Find-ShelliumCommand systeminfo`.

The system monitor uses local Windows API snapshots refreshed about once per second. It displays CPU/RAM load, battery/power, platform, and thread count. Space pauses, R refreshes, Esc exits. CLI: `shellium monitor`; `--once` or redirected input/output returns one JSON snapshot. Unsupported metrics are unavailable, not fabricated. The screen redraws on new data, resize, or input, not continuously.

Profiles now have a full-screen list and explicit activation confirmation. N opens the existing creation menu. Other text editors are unchanged. Classic mode is available.

**Routing:** `shellium route inspect --shell cmd -- Get-Date`; for multiple words, quote the entire string after --, e.g. `shellium route inspect --shell powershell -- "dir /b"`. Output contains verdict, suggested shell, reason, and optional fixed recipe. PowerShell helper `Get-ShelliumShellHint -Shell cmd -Line 'Get-Date'` returns the same data. Only a small set of exact standalone signatures is recognized. Ambiguous commands, substitutions, quotes, pipelines, and redirections are not classified as safe. The classifier does not execute, rewrite, intercept errors, or retry commands. If a recipe is available, explicitly choose `shellium bridge run RECIPE`. Do not pass secrets when analyzing a command line.

Tab modes are stored in visual.toml: smart (prediction, then completion), complete (ordinary forward completion), native (leave Tab unchanged). `shellium visual set --tab native`. The keys flag is independent. Older settings default to smart. Studio visual settings include all three modes; open a new shell or re-enable presentation to apply. Unknown user bindings are preserved. Arbitrary remapping is unavailable.

`Show-ShelliumError` displays a selected PowerShell ErrorRecord (last error by default) with colored message, category, ID, and command name. It does not change global error handling or intercept stderr. Messages may contain personal data; review them before sharing.

New features require no dependencies beyond 0.6.4. Integrated CMD receives CLI palette, monitor, and signature analysis; PowerShell editor bindings are not installed in CMD. Cross-shell execution remains explicit. Full-screen rendering and keys require manual acceptance.
