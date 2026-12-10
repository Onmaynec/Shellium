# Shellium

**Your Shell. Your Rules.**

Windows shell customization framework for CMD, Windows PowerShell and PowerShell 7.

**Current milestone: v0.1.0-alpha.1 — Foundation.** This is a developer preview, not a shell installer.

## Build

Install stable Rust via [rustup](https://rustup.rs/), then:

```sh
cargo build --release
cargo test --all-targets
```

On Windows the executable is `target\release\shellium.exe`. Build artifacts may be available on successful [GitHub Actions runs](https://github.com/Onmaynec/Shellium/actions).

## Usage

```sh
shellium --version
shellium doctor --json
shellium theme list
shellium theme preview cyberpunk
shellium theme preview matrix --ascii
shellium theme preview arctic --color always
shellium config validate --file examples/shellium.toml
shellium --config examples/shellium.toml theme preview
```

The five built-in themes are Obsidian, Arctic, Cyberpunk, Matrix and Minimal. Preview uses sample user, directory and branch data. Automatic color is disabled for redirected output, NO_COLOR, dumb terminals and unrecognized Windows hosts. Explicit --color always emits ANSI even when redirected.

## Configuration

Optional default file: `%LOCALAPPDATA%\Shellium\shellium.toml`. Shellium does not create it automatically. See [example](examples/shellium.toml). Missing default configuration uses built-in defaults; invalid configuration fails visibly. An explicit file must exist. Diagnostics return JSON with exit status 1 for invalid/unreadable configuration.

## Scope and development

Foundation is read-only: no profile edits, registry changes, background service, telemetry or command execution from themes. Windows x64 is the target; Linux CI checks portable core behavior. Native Windows shell hooks are planned for later milestones.

See [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md) and [changelog](CHANGELOG.md). The proposed MIT license remains pending approval.

Shellium is independent and not affiliated with Microsoft or similarly named projects.
