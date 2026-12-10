# Changelog

## v0.1.0-alpha.1 — Foundation

- Initial Rust CLI and library modules.
- Strict schema v1 TOML configuration, five built-in themes, preview and ASCII fallback.
- Read-only diagnostics with structured JSON and no secret/config content collection.
- Control-character and bidi sanitization for rendered context.
- Unit and CLI integration tests, Windows/Linux CI, Windows build artifact on successful CI.

Pre-alpha limitations: preview uses sample data; no live prompt integration, persistent installation, custom theme files or shell/host setting changes. ANSI auto-detection is conservative. Dependencies are not yet locked; binary availability depends on CI.
