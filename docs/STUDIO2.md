# Studio 2.0 & Universal Shell (0.6.4)

shellium studio opens a full-screen alternate-screen dashboard on a real TTY. Arrow keys select, Enter opens, F1 help, Esc back/exit. Ctrl+C exits the current screen. Requires 62 x 20 or larger. The full-screen mode uses Crossterm 0.29 and restores the normal screen, cursor and cooked input when leaving normally or on Rust error/unwind. An incompatible terminal or redirected I/O can use shellium studio --classic. No mouse support. Other editors (appearance, startup, profiles, catalog, transfer, diagnostics, quick setup) leave alternate-screen mode for the existing guided text menus and return after Enter.

RGB editor: select source theme with arrows. Up/down selects user/path/accent, left/right selects R/G/B, +/- changes value by 1 (Shift attempts step 16 depending on host key encoding), space toggles layout, N edits a new lowercase theme name, S requests save-as, A requests save-as and activation. Enter confirms; Esc cancels. Existing themes cannot be overwritten. ANSI base colors are approximated as RGB when edited; preview uses sample context, not live metrics. On a narrow display, preview may be clipped and monochrome. Theme activation takes effect when adapter is reloaded or a new shell starts.

Visual settings: arrows select, Enter/space change style, animation, routing and keyboard enhancements. Save explicitly. Existing visual.toml without keys is accepted with default true; CLI visual set --keys false changes only this flag. On next PowerShell start it disables Shellium's optional key bindings; routing remains a separate preference. Custom chords are preserved; no arbitrary chord remapping or Windows Terminal host-key changes.

Universal Shell: shellium bridge plan date|location|windows-version|files shows fixed executable/argv as JSON. shellium bridge run RECIPE runs explicitly in the appropriate Windows shell from the current directory, with no profile/AutoRun, no arbitrary string eval, no auto retry. Native output is inherited. For arbitrary commands use existing Invoke-ShelliumCmd / ps bridge with explicit choice; CMD auto-detection and shell switching are not implemented. A child shell does not change the parent directory.

Show-ShelliumVolumes [-AsObject] renders local fixed disks with free capacity and utilization. The startup help includes bridge and classic mode.

Installer: Manage-Shellium.ps1 -Action Upgrade -Shell PowerShell (or Cmd) replaces only changed managed payload files, not the profile or shortcut. Requires an intact installed state and matching manifest, prechecks the source and retains backups before writes. Same payload is a no-op. On a caught failure it attempts rollback of already replaced files; a process interruption or rollback failure needs manual recovery from installation-backups/upgrade-*. Close other shells before upgrading. Use Uninstall/Install for older activation blocks that need replacement. No automatic update/download; build first. No registry or execution policy edits. This is not a crash-atomic transaction.

Keyboard interaction and visual rendering need manual Windows acceptance. CI covers pure RGB calculation, legacy visual migration, fixed bridge plans, native bridge smoke test, routing invariants and no-op/conflict upgrade.

0.6.5 adds F2 command search, system monitor, profile activation and Tab modes. See [Unified Experience](UNIFIED.md).
