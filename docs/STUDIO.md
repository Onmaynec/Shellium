# Interactive Theme Studio (0.6)

Run shellium studio, or shellium --config PATH studio for an isolated configuration. Use --color never for monochrome or --color always for ANSI output. The default auto respects the host's existing color capability. The UI uses numbered menus and Enter; it does not change terminal modes or require a full-screen renderer. EOF exits without saving an uncommitted draft. A command is never evaluated from input.

1. Prompt editor: choose a built-in or imported theme. Edit its name, three palette colors (ANSI, #RRGGBB or decimal RGB channels), layout, ordered segments, separator and markers. Each accepted edit refreshes the fixture preview. Save under a new custom name; built-ins and existing files cannot be overwritten. Activation is separate.
2. Terminal appearance: choose a preset or type file to load an existing TOML. Edit foreground/background/cursor, ANSI palette, font/size, opacity, acrylic, cursor shape, padding, tab color and image path. Preview shows color only; font, acrylic and background image are rendered by Windows Terminal, not simulated. Save TOML, export JSON or explicitly install an owned separate fragment. No default profile change.
3. Startup: preset or file; edit greeting, color, logo, ASCII and fields. Preview uses local system information. Save new TOML or enable when no startup file exists.
4. Profiles: list, create and activate profiles or themes. Activation changes active.toml after confirmation; existing running adapters must be re-enabled.
5. Productivity: list/add/remove bookmarks, favorites, aliases. Favorites remain data and are never executed.
6. Theme transfer: import validated TOML or export to a new file.
7. Diagnostics: read-only config/selection and system snapshot, no external tool execution.
8. Quick setup: choose prompt theme and optional startup, preview and confirm. It does not install adapters or Terminal profiles. It is not transactional: a startup write failure can leave the theme selected. Existing startup is preserved.
0. Exit.

All writes are explicit and require typing yes. Invalid field values retain the last validated draft; file/IO errors return to main menu. Explicit output paths and configuration roots are user-selected; use trusted local folders. There is no automatic rollback of previously confirmed changes. This release does not yet offer mouse interaction, arrow-key navigation, a graphical color wheel or a full-screen TUI. No new dependencies. Scripted I/O tests cover draft validation, cancellation, no overwrite, activation, catalog and export. Manual acceptance on Windows Terminal remains necessary.

Since 0.6.1 the menu is Russian, preset and palette choices support numbers, and confirmation accepts да or yes. See EXPERIENCE.md for managed startup and keyboard settings.

0.6.4: see [Studio 2.0](STUDIO2.md) for the full-screen dashboard and RGB editor; --classic retains this interface.
