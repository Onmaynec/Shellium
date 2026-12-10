# Shellium — architecture proposal

Status: proposed, pre-alpha. This document describes planned behavior, not shipped features.

## Scope and principles

Windows 10/11 x64 first; Windows PowerShell 5.1 and PowerShell 7; CMD; Windows Terminal and classic console host. No system binary patching, no elevation by default, no network dependency or telemetry for core functionality. A terminal host controls font, background, transparency and window rendering; a shell controls prompt, input and command execution. Shellium must not replace either by default.

## Components

- shellium-cli: command parsing, diagnostics, explicit configuration mutations and preview.
- shellium-core: versioned configuration, paths, profile selection, capability model and errors.
- shellium-render: pure rendering of typed segments to plain text or supported ANSI sequences; sanitize user/path/Git strings (control characters, escape sequences); reset styles; ASCII fallback.
- shellium-integrations: shell-specific activation and restoration; separate Windows Terminal fragment generator.
- shellium-studio (later): TUI editor using the same validation and renderer.
- Providers (later): current directory, user, time, Git, runtime versions and system metrics; bounded latency, cached expensive probes, no arbitrary shell commands from themes.

Start with a single Rust package with module boundaries; split into workspace crates when interfaces stabilize. Proposed dependencies: clap, serde, toml and an appropriate Windows path/API library, subject to compatibility and dependency review.

## Integration matrix

| Surface | Baseline | Later |
|---|---|---|
| PowerShell 5.1/7 | Explicit session-only prompt hook; preserve previous prompt and fallback on errors | Opt-in current-user profile block, PSReadLine integration |
| CMD | Native PROMPT substitutions; session-local activation via a batch script | Optional separately installed Clink Lua prompt adapter; no automatic injection/AutoRun changes |
| Windows Terminal | Generate separate user-scoped JSON fragments for Shellium-owned profiles/schemes | Appearance controls based on detected host capabilities |
| Classic console | Plain text and detected VT support | Best-effort host settings with explicit consent |

Native CMD cannot provide arbitrary dynamic prompt segments without an extension. Windows Terminal fragments cannot universally override arbitrary user profiles. Do not promise uniform feature parity. A child executable cannot modify its parent shell environment; activation must be performed inside the shell through reviewed script/module code. Preserve PowerShell command status where feasible and test native exit codes separately.

## Data model

Proposed config root: %LOCALAPPDATA%/Shellium (override explicitly for portable/test use). Files: shellium.toml, themes/, profiles/, state/. Version fields required; validate before use; unknown keys rejected with useful errors. Configuration is local and declarative. No executable commands, eval, remote imports or plugin loading in the first milestone. Profiles select a theme and enabled providers; themes declare segments, colors and separators. No raw escape sequences in theme values.

## CLI contract (planned)

- shellium --version, --help
- shellium doctor [--json] (read-only)
- shellium config validate [--file PATH]
- shellium theme list / preview NAME
- Later: shellium init, install --shell, uninstall --shell, theme apply, profile switch, studio.

Human output and machine output separated. Errors to stderr with nonzero exit status. Plain output when redirected, and no surprise startup banner. Missing config falls back to embedded defaults; malformed config yields an actionable error, not silent replacement.

## Safety and reliability

Persistent installation is a separate milestone. Preview exact changes, back up original bytes and encoding, apply atomically where supported, keep an ownership manifest with hashes, detect external edits, refuse unsafe overwrites, and remove only Shellium-owned changes. Never relax execution policy or overwrite existing AutoRun/profile entries silently. No secrets or history contents in diagnostics. Untrusted theme content is data, never code. Existing prompt and command execution must remain usable after failures.

## Acceptance and testing

Unit tests: config/version validation, plain/ANSI rendering, escape sanitization, Unicode and fallback. Integration tests: clean/temp directories, no mutation by doctor/preview, malformed input, paths with spaces and non-ASCII characters. Windows CI: formatting, Clippy and cargo test; Windows PowerShell 5.1, pwsh and CMD smoke tests once adapters exist. Manual Windows 10/11 host matrix before declaring integration stable. Target prompt latency is measured, not claimed: aim for <50 ms warm p95 for default prompt after adapters exist.

## References

- [Microsoft: shell integration](https://learn.microsoft.com/en-us/windows/terminal/tutorials/shell-integration)
- [Microsoft: JSON fragments](https://learn.microsoft.com/en-us/windows/terminal/json-fragment-extensions)
- [Clink documentation](https://chrisant996.github.io/clink/)

## Open decisions

Finalize license, exact configuration schema, theme assets/fonts and optional Clink dependency policy before respective releases. No third-party code is bundled by this proposal.
