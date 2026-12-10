# Changelog

## v0.1.0-alpha.3 — CMD Session

- Native CMD session activation and restore scripts with Rust-generated, validated plans.
- Five ANSI palettes, conservative plain fallback, config/environment selection, JSON status.
- Preserve original safe PROMPT across theme changes; reject unsupported original values and external modifications.
- Fix PowerShell 5.1 ownership check using a session-specific bound scriptblock marker instead of reference identity.
- CMD smoke tests and Windows CI artifact packaging.
- No persistent installation, Clink injection, registry or profile changes.

## v0.1.0-alpha.2 — PowerShell Session

- Explicit session-only PowerShell module for Windows PowerShell 5.1 and PowerShell 7.
- Live user and location prompt, five palettes, ANSI/plain and ASCII modes.
- JSON theme resolution via Rust at activation; no process creation on each prompt.
- Re-enable changes theme without replacing the original backup; disable/unload restores the previous prompt unless changed externally.
- Windows CI smoke tests for both PowerShell editions and module files in build artifact.
- No profile/registry writes. No live Git, install command or CMD support yet.

## v0.1.0-alpha.1 — Foundation

- Initial Rust CLI and library modules.
- Strict schema v1 TOML configuration, five built-in themes, preview and ASCII fallback.
- Read-only diagnostics with structured JSON and no secret/config content collection.
- Control-character and bidi sanitization for rendered context.
- Unit and CLI integration tests, Windows/Linux CI, Windows build artifact on successful CI.

Pre-alpha limitations: preview uses sample data; no live prompt integration, persistent installation, custom theme files or shell/host setting changes. ANSI auto-detection is conservative. Dependencies are not yet locked; binary availability depends on CI.
