# Shellium — roadmap

v0.9.0 passed all hosted CI including fixes for v0.8.0 distribution. v1.0.0-rc.2 is under production acceptance; stable v1.0.0 remains gated. Later versions are planned. Release only after their acceptance gates pass; versions may change.

| Version | Milestone | Acceptance gate |
|---|---|---|
| v0.1.0-alpha.1 | Foundation | Rust CLI, config schema v1, built-in theme preview, read-only doctor, tests and CI |
| v0.1.0-alpha.2 | PowerShell Session | Opt-in session prompt, fallback and restore, PS 5.1/7 checks |
| v0.1.0-alpha.3 | CMD Session | Native PROMPT baseline, capability detection, ASCII fallback, CMD smoke tests |
| v0.1.0-alpha.4 | Safe Installation | Explicit per-user install/uninstall, backup and conflict handling, idempotence |
| v0.2.0 | Theme Engine | Custom themes, segments, palettes, profiles, validation, catalog management |
| v0.3.0 | Terminal Appearance | User-owned Windows Terminal fragments, font/color/background settings, rollback |
| v0.4.0 | Developer Context | Git, language/runtime info, cached providers and measured latency |
| v0.5.0 | Smart Shell | Optional PSReadLine/Clink adapters, history and completion without collecting secrets |
| v0.6.0 | Theme Studio | TUI editor, live preview, import/export |
| v0.7.0 | Extension Model | Explicit trust model, permissions and compatibility; no unrestricted default execution |
| v0.8.0 | Distribution | Portable ZIP, checksums, documented upgrade and recovery |
| v0.9.0 | Release Candidate | Windows compatibility matrix, performance, security and accessibility review |
| v1.0.0 | Production Release | Stable documented interfaces, upgrade/rollback verified, all critical issues resolved |

## First milestone checklist

- [x] Rust project scaffold and CLI help/version.
- [x] Typed configuration and validation; no execution of config values.
- [x] Built-in plain and ANSI preview with safe text handling.
- [x] Read-only diagnostics with JSON output.
- [x] Tests and Windows CI.
- [x] Document limitations and local build instructions.

No persistent profile edits, registry modifications, Clink installation, or production release in alpha.1.
