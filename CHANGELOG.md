# Changelog

## v1.0.0-rc.4 — Quality Gates and Builds

- Strict diagnostics for theme and profile directories, including entries hidden from ordinary listings.
- One resolved Cargo.lock for Windows/Linux per CI run; build, Clippy, and tests with --locked.
- RustSec audits the actual dependency resolution without suppressing errors.
- Local documentation-link and version-consistency checks.
- English PR template, contribution guidelines, and Dependabot configuration.
- New release descriptions are generated in English from CHANGELOG after verifying the exact tag.

## v1.0.0-rc.3 — Configuration Reliability and Acceptance

- Diagnostics check bookmark, favorite, and alias catalogs without exposing their values.
- Active-theme reset refuses redirected managed paths.
- File type is checked before opening configuration; shared path protection applies to the productivity catalog.
- Get-ShelliumHealth and the acceptance tool use the active session's binary and settings.
- Regression checks added; stable release remains in acceptance.

## v1.0.0-rc.2 — Pre-release Stabilization

- Fixed an ownership error while serializing the strict diagnostics report.
- Regression tests for valid and corrupted configurations in strict text and JSON modes.
- Dependent integration checks do not run after build or test failures.
- Resolved dependency tree and lock file are published as CI artifacts for analysis.
- Acceptance tool included in the Windows portable ZIP.

## v1.0.0-rc.1 — Stable Release Preparation

- Fixed disabling the default greeting; sequential backups of startup settings are preserved.
- Strict diagnostics exit code and read-only installed-file verification.
- Semantic RC package versions; tag publishing produces pre-releases only.
- Manual acceptance tool, stable-release checklist, and regression tests.
- Restores extra editor keys when presentation is disabled.

## v0.9.0 — Release Candidate

- Restored the broken installer; retained upgrade and rollback, added backup discovery.
- Syntax validation of all tracked PowerShell scripts in 5.1 and 7 before integration tests.
- Read-only configuration diagnostics without exposing contents, with regression tests.
- Shared protection against symlinks and reparse points for managed catalog and visual-settings paths.
- Studio main-menu scrolling and SHA-256 line-ending fix.
- Documented stable-release criteria and remaining manual checks.

## v0.8.0 — Distribution and Deployment

- Windows x64 portable ZIP, SHA-256 file, and manifest for every package file.
- Local installation wizard with integrity verification; CLI without Rust.
- Managed-file rollback with ownership checks, undo backup, and conflict protection.
- Distribution smoke tests in CI and tag-based pre-release publishing after successful checks.
- Package-manager preparation and distribution/recovery documentation.

## v0.7.0 — Extension Ecosystem

- Declarative Extension API v1, schema, and sample package.
- Local manager with explicit approval of exact content and refusal on validation errors.
- Approved reference commands with source attribution in CLI and Studio palette.
- Explicit theme import with extension prefix and application of presentation presets.
- Studio extensions section, PowerShell helper, Clink completion, and regression tests.
- Executable plugins and dynamic segment providers intentionally deferred.

## v0.6.5 — Unified Environment and Smart Routing

- Bilingual searchable catalog, F2 palette, live local system monitor.
- Conservative shell-signature analysis without writes and explicit recipe hints.
- Full-screen profile list with activation confirmation.
- Persistent Tab modes smart/complete/native and explicit error report.
- Reduced monitor redraw frequency, preserved visual-settings compatibility, and added tests.

## v0.6.4 — Studio 2.0 and Unified Shell

- Full-screen panel, live RGB editor with safe save under a new name and activation, visual settings, and help.
- Persistent extra-key configuration compatible with older files.
- Fixed cross-shell recipes, local-drive report, and startup help.
- Managed-file upgrade with pre-validation, backups, and attempted rollback without changing the profile.
- Classic fallback menu and tests; other editors retain line-based input.

## v0.6.3 — Visual Environment and Animation Engine

- Persistent visual settings and Studio section 9.
- Global wrappers replaced by routing individual commands through PSReadLine; native commands remain available to scripts.
- Real ICMP wait animation, bounded file tree, explicit Cargo build summary.
- Session-only CLI discovery, native argument handling, command/settings safety tests.

## v0.6.2 — Extended Presentation Engine

- Structured network and process reports, explicit ICMP and Git reports.
- Three session styles, shared headings, bars, and progress stages.
- Interactive systeminfo, ipconfig, and tasklist wrappers; native argument forwarding.
- Wrapper ownership through dynamic modules; expanded acceptance tests.
- Tab accepts PSReadLine prediction or falls back to ordinary completion.
- Existing user commands and native programs remain available.

## v0.6.1 — User Experience

- Russian Studio, numbered palettes and presets, named colors and HEX without prefix.
- Managed interactive greeting with a default fallback banner.
- Additional PowerShell presentation: staged system report, memory bar, and explicit directory view.
- Extra PSReadLine keys: Tab for prediction, Ctrl+A selection, and completion menu; restoration of known original bindings.
- Session CLI discovery and explicit CMD/PowerShell bridges without automatic retries.
- Additional Rust and PowerShell tests; interactive and visual acceptance remained open.

## v0.6.0 — Interactive Theme Studio

- Numbered eight-section panel without raw mode or new dependencies.
- Prompt editor with RGB, segment ordering, refreshed preview, and safe save under a new name.
- Appearance and startup editors with validation, preview, and explicit export/install.
- Profile and productivity management, theme import/export, diagnostics, and quick setup.
- Input/output scenario tests for cancellation, invalid changes, overwrite protection, and persistence.
- Full-screen navigation and enhanced host preview remained planned.

## v0.5.0 — Smart Shell and Productivity

- Local validated bookmark, favorite, and alias catalogs with add/list/show/remove and JSON.
- PowerShell bookmark navigation/completion, explicit alias invocation, favorite retrieval, and optional PSReadLine insertion key.
- Optional history prediction with restoration when conflict-free, session-history aggregates, and prompt-latency measurement.
- Session-level automatic profile selection through explicit context rules, caching, and fallback; provider cache clearing when rules are enabled/disabled.
- Human-readable Windows paths, integration tests for both PowerShell editions, and documentation.
- Optional static Clink completion adapter; Clink remains separately managed and editor behavior requires manual verification.

## v0.4.0 — Developer Context and System Intelligence

- Bounded project discovery, nested repository branch detection, and detached HEAD support.
- Explicit tool availability/version checks, on-demand tracked Git status, and project profile recommendations.
- Native Windows metrics: memory, battery, elevation, and optional CPU sampling.
- Workbench theme and eight additional configurable segments; live Git branch.
- Session-cached PowerShell project/system data with manual refresh. Duration from history markers; success indicator approximately reflects PowerShell success, not native numeric exit code.
- Optional native exit-code and CPU-sampling segments; unified explicit CMD/PowerShell environment setup.
- CMD retains its native subset; no background service, WMI, or automatic version queries.

## v0.3.0 — Terminal Appearance and Personalization

- Eight host presets; full ANSI palette, font, cursor, selection, transparency, acrylic, padding, scrollbar, tab color, and optional local background.
- Strict appearance TOML, template creation, validation, preview, and JSON-fragment export.
- Separate CMD, Windows PowerShell, and PowerShell 7 profiles through user Windows Terminal fragments; optional integrated launch of installed CMD.
- Read-only terminal detection, fragment status, exact-content ownership receipt, explicit backup and conflict-checked removal.
- Optional greeting with three presets, custom ASCII art/text, six local fields, validated colors, and ASCII mode.
- Greeting in new PowerShell and CMD installations; older installations required reinstall.
- Branded SVG and additional CLI integration tests.
- settings.json and registry remain unchanged; actual Windows Terminal rendering requires manual acceptance.

## v0.2.0 — Theme Engine

- Versioned declarative theme schema, RGB/ANSI validation, single-/multi-line layouts, marker, separator, and ordered segments.
- Twelve built-in themes, seven new RGB palettes, editable templates, compatibility reports, schema, and three examples.
- Local theme import/export/show/validate/list; profile create/show/list/switch; persistent apply/reset without rewriting base configuration.
- Live user, path, host, time, and date in PowerShell; native CMD path/time/date with safe encoding; Git in preview only.
- ASCII JSON bridge for PowerShell 5.1, no child process per prompt, bounded input, and strict validation.
- Five original CMD palettes retain rendering. Older managed installations require reinstall.

## v0.1.0-alpha.4 — Safe Installation

- Explicit Plan, Install, Status, and Uninstall operations for the current user.
- Console profile integration for each PowerShell edition; byte-for-byte backup and refusal on conflict.
- Separate CMD Start-menu shortcut, without AutoRun changes.
- Managed copies, SHA-256 ownership manifest, saved profile backup, atomic replacement, and idempotent install/uninstall.
- Read-only Windows VT-console detection in addition to WT_SESSION.
- Fixed PowerShell module-scope capture and prompt ownership validation; isolated installation tests.
- No global PATH, execution-policy changes, or in-place file upgrades at this stage.

## v0.1.0-alpha.3 — CMD Session

- Native CMD enable/restore scripts based on validated Rust plans.
- Five ANSI palettes, conservative plain mode, configuration/environment selection, JSON status.
- Safe original PROMPT preservation when changing themes; refusal for unsupported original values or external edits.
- Fixed PowerShell 5.1 ownership validation using a unique associated scriptblock marker instead of reference comparison.
- CMD smoke tests and Windows CI artifacts.
- No persistent installation, Clink injection, registry, or profile changes.

## v0.1.0-alpha.2 — PowerShell Session

- Explicit session module for Windows PowerShell 5.1 and PowerShell 7.
- Live user and directory, five palettes, ANSI/plain and ASCII modes.
- Rust theme resolution through JSON on activation, without a process per prompt.
- Re-enablement changes the theme without replacing the original copy; disable/unload restores the previous prompt if not externally modified.
- CI smoke tests for both PowerShell editions; module files in artifact.
- No profile/registry writes, live Git, installation, or CMD at this stage.

## v0.1.0-alpha.1 — Foundation

- Initial Rust CLI and library modules.
- Strict TOML v1 schema, five built-in themes, preview, and ASCII mode.
- Read-only diagnostics, structured JSON, no collection of secrets or settings contents.
- Sanitization of control and bidi characters in displayed context.
- CLI unit and integration tests, Windows/Linux CI, Windows artifact on successful build.

Pre-alpha limitations: preview uses demo data; no live prompt, persistent installation, user themes, or shell/host modification. Conservative ANSI detection. Dependencies were not yet pinned; binary availability depended on CI.
