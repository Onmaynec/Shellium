# Interactive Theme Studio (0.6)

This guide describes the classic interface. Run `shellium studio --classic`, or `shellium --config PATH studio --classic` for a separate configuration (the original 0.6 used `shellium studio`). `--color never` enables monochrome mode; `--color always` enables ANSI. Auto is the default and considers host capabilities. Numbered menus and Enter do not change terminal mode and do not require full-screen rendering. EOF exits without saving an unconfirmed draft. Input commands are not executed.

1. **Prompt editor:** choose a built-in or imported theme. Edit name, three colors (ANSI, #RRGGBB, or decimal RGB channels), layout, segment order, separator, and markers. Each accepted edit updates the demo preview. Save under a new name; built-in and existing themes are not overwritten. Activation is separate.
2. **Terminal appearance:** choose a preset or enter `file` to load TOML. Edit foreground, background, cursor, ANSI palette, font/size, transparency, acrylic, cursor shape, padding, tab color, and image path. Preview shows color only; font, acrylic, and background are rendered by Windows Terminal, not simulated. Save TOML, export JSON, or explicitly install a separate custom fragment. The default profile is unchanged.
3. **Startup:** choose a preset or file; edit greeting, color, logo, ASCII, and fields. Preview uses local system data. Save a new TOML or enable if no file exists.
4. **Profiles:** list, create, and activate profiles or themes. Activation after confirmation changes active.toml; running adapters must be enabled again.
5. **Productivity:** list/add/remove bookmarks, favorites, and aliases. Favorites remain data and are not executed.
6. **Theme transfer:** import validated TOML or export to a new file.
7. **Diagnostics:** configuration/selection and a system snapshot, without writes or launching external tools.
8. **Quick setup:** prompt theme and optional greeting, preview, and confirmation. Does not install adapters or Terminal profiles. It is not transactional: a greeting-write error may leave the theme selected. Existing greetings are preserved.
0. **Exit.**

Writing is explicit and requires entering `yes`. Invalid fields retain the last validated draft; file/I/O errors return to the main menu. The user selects paths and configuration roots; use trusted local directories. There is no automatic rollback of previously confirmed actions. The original 0.6 lacked mouse, arrow-key navigation, a graphical color wheel, and full-screen TUI. It added no dependencies. Input/output scenario tests cover draft validation, cancellation, overwrite protection, activation, catalogs, and export. Manual Windows Terminal acceptance is required.

Since 0.6.1, the menu was localized for Russian users; presets and palettes were selected by number, and confirmation accepted the localized affirmative response or yes. See [User Experience](EXPERIENCE.md).

Since 0.6.4, [Studio 2.0](STUDIO2.md) provides a full-screen panel and RGB editor; `--classic` retains this interface.
