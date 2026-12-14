# Extension SDK — API v1

Shellium 0.7.0 introduces declarative single-file UTF-8 TOML packages. Start with `examples/extensions/dev-workbench.toml`. No compiler or binary SDK is required. JSON Schema describes the parsed manifest; the Shellium validator makes the final decision (UTF-8 byte limits, safe text, reserved identifiers, permission matching, and theme ID prefixes).

## Lifecycle

From the repository directory, with the Shellium binary available:

```sh
shellium plugin validate examples/extensions/dev-workbench.toml
shellium plugin install examples/extensions/dev-workbench.toml
shellium plugin show dev-workbench
shellium plugin enable dev-workbench --approve
shellium palette cargo
shellium plugin import-theme dev-workbench dev-workbench-night
shellium theme apply dev-workbench-night
shellium plugin apply-presentation dev-workbench
shellium plugin disable dev-workbench
shellium plugin remove dev-workbench
```

All commands honor `--config PATH`. Install copies the validated manifest to `extensions/packages/ID.toml`, disabled by default. Enable is explicit and requires `--approve`; review the entire manifest first. Approval is an exact copy of the saved text manifest at `extensions/approved/ID.toml`. A changed or invalid manifest is excluded from discovery. Disable removes approval; remove deletes only the package and approval. To replace an installed package, disable/remove it, install the new version, and review it again. There is no in-place automatic update. Approvals are not signatures and do not protect against another process with write access to your files.

## Components and Permissions

- **palette:** up to 32 entries with a title, command, and optional keywords. Entries are untrusted reference text with source attribution. No automatic execution, routing, aliases, scripts, or handler registration. Review commands before use.
- **themes:** up to eight ThemeSpec v1 themes embedded in the validated manifest. Names must start with the extension ID and a hyphen. Explicit import copies a theme to the regular directory without overwriting; activation is a separate explicit action.
- **presentation:** one modern/minimal/mono preset and animation true/false. Explicit application changes only these two settings. Routing and keyboard preferences are preserved. Restart the shell.

Permissions must match components exactly, with no duplicates. schema_version and api_version are 1. Versions use numeric major.minor.patch format. Names and text cannot contain control or bidi characters. Each manifest is limited to 64 KiB; at most 64 packages may be installed. Invalid entries are not activated. Managed paths reject symlinks and reparse points; this does not protect against every race condition and assumes a trusted user directory. Imported themes and applied settings remain after a package is disabled/removed. Studio has an extensions menu; F2 and CLI search include approved components. `Get-ShelliumExtensions` lists installed packages in PowerShell.

API v1 has no network access, marketplace, native libraries, executable plugins, custom data providers, or new dynamic prompt segment types. Package themes can combine existing built-in segments. Animation presets use the existing engine rather than arbitrary scripts. A future executable API requires separate security design. Commands are never executed automatically.
