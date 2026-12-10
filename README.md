# Shellium

**Your Shell. Your Rules.**

Windows shell customization framework for Command Prompt, Windows PowerShell and PowerShell 7, with optional Windows Terminal integration.

> Project status: design / pre-alpha. No installable release or working shell integration is available yet.

## Vision

- A consistent, themeable prompt and startup experience across supported shells.
- Declarative themes and profiles, managed locally through a single CLI.
- Optional developer context, shell productivity features and an interactive theme editor.
- Safe, reversible, user-scoped integration without replacing Windows system binaries.

## Proposed platform

Windows 10/11 x64; Rust core; PowerShell 5.1 and 7; native CMD baseline with optional Clink support. Windows Terminal appearance is managed independently of shell prompts.

## Development

The first milestone is **v0.1.0-alpha.1 — Foundation**. See the [architecture](docs/ARCHITECTURE.md) and [roadmap](docs/ROADMAP.md) for the proposed design and acceptance gates.

The intended license is MIT, subject to final project approval. Features and interfaces described here are planned, not implemented.

Shellium is an independent project, not affiliated with Microsoft or other similarly named projects.
