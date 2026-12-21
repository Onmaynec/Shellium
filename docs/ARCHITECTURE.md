# Shellium — Architecture Proposal

Status: initial proposal, pre-alpha. This document describes planned behavior at the time it was written, not a list of shipped capabilities.

## Scope and principles

Primary targets: Windows 10/11 x64; Windows PowerShell 5.1 and PowerShell 7; CMD; Windows Terminal and the classic console. No patching of system binaries, default privilege elevation, network dependencies, or core telemetry. The terminal host controls fonts, background, transparency, and window rendering; the shell controls the prompt, input, and command execution. Shellium must not replace either by default.

## Components

- shellium-cli: command parsing, diagnostics, explicit configuration changes, and preview.
- shellium-core: versioned configuration, paths, profile selection, capability model, and errors.
- shellium-render: pure rendering of typed segments as plain text or supported ANSI sequences; sanitization of user strings, paths, and Git data against control characters and escape sequences; style reset; ASCII mode.
- shellium-integrations: enablement and restoration for each shell; separate Windows Terminal fragment generator.
- shellium-studio (later): TUI editor built on shared validation and rendering.
- Data providers (later): current directory, user, time, Git, runtime versions, and system metrics; bounded latency, caching of expensive queries, no arbitrary commands from themes.

Start with a single Rust package with module boundaries; split into workspace crates after interfaces stabilize. Proposed dependencies: clap, serde, toml, and a suitable path/Windows API library after compatibility and dependency review.

## Integration matrix

| Environment | Initial level | Later |
|---|---|---|
| PowerShell 5.1/7 | Explicit session prompt hook; preserve the previous prompt and provide fallback on errors | Managed current-user profile block, PSReadLine |
| CMD | Native PROMPT substitutions; session batch script | Separately installable Clink Lua adapter; no automatic injection or AutoRun changes |
| Windows Terminal | Separate user JSON profile fragments and Shellium schemas | Appearance settings based on host capabilities |
| Classic console | Plain text and VT support detection | Host settings where possible and with explicit consent |

Native CMD does not support arbitrary dynamic segments without an extension. Windows Terminal fragments cannot universally override arbitrary user profiles. Do not promise identical functionality everywhere. A child process cannot change its parent shell's environment: enablement must happen inside the shell through a verified script or module. Preserve PowerShell status where possible and check native exit codes separately.

## Data model

Proposed root: %LOCALAPPDATA%/Shellium (explicit override for portable use and tests). Files: shellium.toml, themes/, profiles/, state/. Version fields are required; validate before use; reject unknown keys with clear errors. Configuration is local and declarative. Initially, no command execution, eval, remote import, or plugin loading. Profiles select a theme and providers; themes declare segments, colors, and separators. No raw escape sequences in theme values.

## CLI contract (planned)

- shellium --version, --help
- shellium doctor [--json] (read-only)
- shellium config validate [--file PATH]
- shellium theme list / preview NAME
- Later: shellium init, install --shell, uninstall --shell, theme apply, profile switch, studio.

Human-readable and machine output are separated. Errors go to stderr with a non-zero exit code. Plain text when redirected, with no unexpected greeting. Missing configuration uses built-in defaults; corrupted configuration produces a clear error instead of silently being replaced.

## Security and reliability

Persistent installation is a separate phase. Preview exact changes, back up original bytes and encoding, apply atomically where possible, maintain an ownership manifest with hashes, detect external edits, refuse unsafe overwrites, and remove only Shellium-owned changes. Never weaken execution policy or overwrite AutoRun/profiles without warning. Diagnostics must not include secrets or history contents. Untrusted themes are data, not code. On errors, the previous prompt and command execution must remain available.

## Acceptance and testing

Unit tests: configuration and version validation, plain/ANSI rendering, escape-sequence sanitization, Unicode, and fallback mode. Integration tests: clean temporary directories, no writes by doctor/preview, invalid input, paths with spaces and non-ASCII characters. Windows CI: formatting, Clippy, and cargo test; smoke tests for Windows PowerShell 5.1, pwsh, and CMD after adapters exist. Manual Windows 10/11 and host matrix before declaring an integration stable. Measure prompt latency: target is under 50 ms for warmed p95 standard prompts after adapters are available.

## References

- [Microsoft: Shell integration](https://learn.microsoft.com/en-us/windows/terminal/tutorials/shell-integration)
- [Microsoft: JSON fragment extensions](https://learn.microsoft.com/en-us/windows/terminal/json-fragment-extensions)
- [Clink documentation](https://chrisant996.github.io/clink/)

## Open decisions

Approve the license, exact configuration schema, theme assets and fonts, and Clink optional-dependency policy before relevant releases. This proposal does not include third-party code.
