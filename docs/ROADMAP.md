# Shellium — Roadmap

v0.9.0 passed all CI checks, including the distribution fixes from v0.8.0. v1.0.0-rc.4 is in acceptance; stable v1.0.0 has not been released. Later versions are planned. Releases are possible only after acceptance criteria pass; version numbers may change.

| Version | Milestone | Acceptance Criteria |
|---|---|---|
| v0.1.0-alpha.1 | Foundation | Rust CLI, v1 schema, theme preview, read-only diagnostics, tests and CI |
| v0.1.0-alpha.2 | PowerShell Session | Explicit prompt enablement, fallback and restoration, PS 5.1/7 checks |
| v0.1.0-alpha.3 | CMD Session | Native PROMPT, capability detection, ASCII, CMD smoke tests |
| v0.1.0-alpha.4 | Safe Installation | Explicit per-user install/uninstall, backups, conflict handling, idempotency |
| v0.2.0 | Theme Engine | User themes, segments, palettes, profiles, validation and catalogs |
| v0.3.0 | Terminal Appearance | User Windows Terminal fragments, fonts, colors, background and rollback |
| v0.4.0 | Developer Context | Git, languages and runtimes, caching, measured latency |
| v0.5.0 | Smart Shell | Optional PSReadLine/Clink adapters, history and completion without collecting secrets |
| v0.6.0 | Theme Studio | TUI editor, live preview, import and export |
| v0.7.0 | Extension Model | Explicit trust, permissions and compatibility; no unrestricted execution by default |
| v0.8.0 | Distribution | Portable ZIP, checksums, documented upgrade and recovery |
| v0.9.0 | Release Candidate | Windows compatibility matrix, performance, security and accessibility |
| v1.0.0 | Stable Release | Stable documented interfaces, verified rollback and upgrade, critical issues resolved |

## First Milestone Checklist

- [x] Rust project scaffold, CLI help and version.
- [x] Typed configuration and validation; values are not executed.
- [x] Built-in plain and ANSI preview with safe text.
- [x] Read-only diagnostics with JSON output.
- [x] Tests and Windows CI.
- [x] Documentation of limitations and local build.

Alpha.1 did not include persistent profile changes, registry changes, Clink installation, or a stable release.
