# Changelog

## v1.0.0-rc.2 — Production stabilization

- Fix ownership error in strict health report serialization.
- Regression coverage for healthy and unhealthy strict text/JSON reports.
- Stop dependent integration checks after compilation or test failure.
- Publish resolved dependency tree and lockfile as CI review artifacts.
- Include the acceptance helper in the Windows portable ZIP.

## v1.0.0-rc.1 — Production preparation

- Fix disabling the default welcome and preserve successive startup backups.
- Strict health exit status and read-only installed payload verification.
- Semantic RC package versions and prerelease-only tag gate.
- Manual acceptance helper, production checklist and regression coverage.
- Restore optional editor keys when presentation is disabled.

## v0.9.0 — Release Candidate

- Reconstruct malformed installer; preserve upgrade and rollback and add backup discovery.
- Parse every tracked PowerShell script in 5.1 and 7 before integration tests.
- Read-only, redacted configuration health report and regression tests.
- Shared managed-path symlink/reparse-point guards for catalogs and visual settings.
- Scrollable Studio dashboard layout and corrected package checksum line ending.
- Document production acceptance gates and remaining manual checks.

## v0.8.0 — Distribution & Deployment

- Portable Windows x64 ZIP, SHA-256 sidecar and per-file package manifest.
- Local verified setup wizard and CLI without Rust.
- Managed payload rollback with ownership checks, undo backups and conflict protection.
- CI distribution smoke tests and tag-triggered prerelease publication gated on CI.
- Package-manager preparation and distribution/recovery documentation.

## v0.7.0 — Extension & Plugin Ecosystem

- Declarative extension API v1, schema and example package.
- Local package manager with explicit content-bound approval and fail-closed validation.
- Approved, source-labelled command references in CLI and Studio palette.
- Explicit import of namespaced themes and application of presentation presets.
- Studio Extensions menu, PowerShell status helper, Clink completion and regression tests.
- Executable plugins and dynamic segment providers are intentionally deferred.

## v0.6.5 — Unified Experience & Intelligent Routing

- Searchable bilingual command catalog, F2 palette, live local system monitor.
- Conservative read-only shell signature inspection and explicit recipe hints.
- Full-screen profile list and confirmed activation.
- Persistent smart/complete/native Tab modes and explicit error report.
- Reduced monitor repaint frequency, backwards-compatible visual settings and regression tests.

## v0.6.4 — Studio 2.0 & Universal Shell

- Full-screen dashboard, live RGB editor with safe save-as and activation, visual settings and help.
- Persistent keyboard enhancement preference, compatible with existing visual files.
- Fixed cross-shell recipes, local disk capacity report and welcome help.
- Managed payload upgrade with preflight, backups and best-effort rollback, no profile rewrite.
- Classic menu fallback and regression tests; other editors retain guided line input.

## v0.6.3 — Visual Experience & Animation Engine

- Persistent visual preferences and Studio section 9.
- Replace global command wrappers with exact standalone PSReadLine routing, preserving native commands for scripts.
- Real ICMP waiting animation, bounded file tree and explicit Cargo build summary.
- Session-only CLI discovery and native argument handling; regression tests for settings and command safety.

## v0.6.2 — Advanced Presentation Engine

- Structured network and process reports, explicit ICMP and Git reports.
- Three session presentation styles, reusable headers, gauges and progress stages.
- Scoped command wrappers for interactive systeminfo, ipconfig and tasklist; native argument forwarding.
- Dynamic module ownership for wrapper activation/deactivation; expanded acceptance tests.
- PSReadLine Tab prediction acceptance with ordinary completion fallback.
- Existing user commands and native executables remain available.

## v0.6.1 — Experience & Usability

- Russian Studio, guided numbered palettes and preset selection, named and bare HEX colors.
- Managed interactive welcome and default banner fallback.
- Optional PowerShell presentation with staged system report, memory gauge and explicit directory view.
- Opt-in PSReadLine Tab prediction acceptance, Ctrl+A selection and completion menu; restore known prior bindings.
- Session-only CLI discovery and explicit CMD/PowerShell bridges, no automatic execution retry.
- Additional Rust and PowerShell tests; interactive keyboard and visual acceptance pending.

## v0.6.0 — Interactive Theme Studio

- Interactive numbered terminal hub with eight sections and no raw mode or new dependencies.
- Prompt theme editor with RGB input, segment ordering and refreshed preview; safe save-as.
- Terminal appearance and startup editors with validation, preview and explicit export/install.
- Profile and productivity management, theme import/export, diagnostics and quick setup.
- Scripted I/O tests for cancellation, invalid edits, non-overwrite and persistence.
- Full-screen keyboard navigation and richer host-rendered previews remain future work.

## v0.5.0 — Smart Shell & Productivity

- Validated local bookmark, favorite and alias catalogs with add/list/show/remove and JSON.
- PowerShell bookmark navigation/completion, explicit alias invocation, favorite retrieval and optional PSReadLine insertion key.
- Opt-in history prediction with conflict-aware restoration, session history aggregates and prompt latency benchmark.
- Session-only automatic context profile selection using explicit rules, cached resolution and fallback; clear all provider caches when rules are enabled or disabled.
- Human-readable Windows path cleanup, integration tests for both PowerShell editions and documentation.
- Optional Clink static command completion adapter; Clink remains separately managed and editor behavior requires interactive verification.

## v0.4.0 — Developer Context & System Intelligence

- Bounded filesystem project discovery, nested repository branch and detached HEAD detection.
- Explicit tool availability/version probes, opt-in tracked Git status, and project-to-profile recommendations.
- Native Windows RAM, battery, elevation and optional sampled CPU snapshot.
- Workbench theme and eight additional configurable segments; live Git branch support.
- PowerShell caches project/system data per session, with manual refresh. Command duration uses history timestamps; exit indicator is best-effort PowerShell success, not a numeric native exit code.
- Optional native exit code and sampled CPU segment; unified explicit workspace setup for CMD and PowerShell.
- CMD retains native subset. No background service, WMI or automatic version probes.

## v0.3.0 — Terminal Appearance & Personalization

- Eight host appearance presets; complete ANSI palette, font, cursor, selection, opacity, acrylic, padding, scrollbar, tab color and optional local background image settings.
- Strict custom appearance TOML, template creation, validation, preview and JSON fragment export.
- Dedicated CMD, Windows PowerShell and PowerShell 7 profiles using per-user Windows Terminal fragments; optional integrated installed CMD launcher.
- Read-only terminal detection, fragment status, exact-content ownership receipt, explicit backup and conflict-safe removal.
- Opt-in startup banner with three presets, custom ASCII art, greeting, six local information fields, validated colors and ASCII fallback.
- Startup integration for newly installed PowerShell profiles and CMD launchers; existing installations require reinstall.
- Branded SVG and additional CLI integration tests.
- Existing settings.json and registry are untouched; real Windows Terminal rendering remains a manual acceptance test.

## v0.2.0 — Theme Engine

- Declarative versioned theme schema, RGB/ANSI palette validation, one/two-line layouts, custom marker and separator, ordered segments.
- Twelve built-in themes, seven new RGB palettes; editable templates, compatibility reports, schema and three example themes.
- Local theme import/export/show/validate/list; profiles create/show/list/switch; persistent theme apply/reset without rewriting base configuration.
- PowerShell live user, path, hostname, time and date; native CMD path/time/date subset with safe token encoding; Git preview only.
- ASCII JSON bridge for PowerShell 5.1, no subprocess per prompt, bounded input and strict validation.
- Existing five CMD palettes retain their original rendering. Existing managed installations require uninstall/reinstall.

## v0.1.0-alpha.4 — Safe Installation

- Explicit per-user Plan, Install, Status, and Uninstall operations.
- Current-user console profile integration for each PowerShell edition; byte-preserving backup and conflict refusal.
- Dedicated CMD Start menu shortcut, no AutoRun registry modification.
- Managed payload copies, SHA-256 ownership manifest, retained profile backup, atomic file replacement and idempotent install/uninstall.
- Read-only Windows console VT mode detection in addition to WT_SESSION.
- Correct PowerShell module scope capture and prompt ownership lookup; isolated installation tests.
- No global PATH or execution-policy changes, no in-place payload upgrade yet.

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
