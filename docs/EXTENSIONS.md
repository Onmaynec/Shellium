# Extension SDK — API v1

Shellium 0.7.0 introduces single-file UTF-8 TOML declarative packages. Start from examples/extensions/dev-workbench.toml. No compiler or binary SDK is needed for these packages. The JSON schema describes the parsed manifest; Shellium's runtime validator is authoritative (UTF-8 byte limits, safe text, reserved identifiers, permission correspondence, namespaced theme IDs).

## Lifecycle

From the repository folder, with a built binary available as shellium:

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

All commands respect --config PATH. Install copies a validated manifest to extensions/packages/ID.toml, disabled by default. Enable is explicit, with --approve; first inspect the whole manifest. Approval is an exact copy of the stored textual manifest in extensions/approved/ID.toml. A changed or invalid manifest is excluded from discovery. Disable removes the approval; remove deletes only the package and approval. To replace an installed package, disable/remove, install the new version and review it again. No in-place automatic updates. Approvals are not signatures or a defense against another process with write access to your files.

## Contributions and permissions

- palette: up to 32 entries with title, command and optional keywords. Entries are untrusted reference text, labelled by source. No automatic execution, routing, aliases, scripts or registration of handlers. Review commands before using them.
- themes: up to eight validated inline ThemeSpec v1 themes. Names must begin with the extension ID followed by a hyphen. An explicit import copies a theme into the normal catalog without overwriting anything; explicit activation is separate.
- presentation: one preset choosing modern/minimal/mono and animation true/false. Explicit apply modifies those two settings only. Existing routing and keyboard preferences are preserved. Restart the shell to apply.

Permissions must exactly match contributions, with no duplicates. schema_version and api_version must both equal 1. Versions are numeric major.minor.patch. Names and text cannot include control characters or bidi controls. Each manifest <=64 KiB, max 64 installed packages. Invalid entries fail closed. Managed paths reject symlinks/reparse points; this is not race-proof and assumes a trusted user-owned configuration root. Imported themes and applied preferences survive disabling/removing the source package. Studio has a guided Extensions menu; F2 and CLI search include approved contributions. Get-ShelliumExtensions lists installed packages from PowerShell.

No network access, marketplace, native libraries, executable plugins, custom data providers or new dynamic prompt segment types in API v1. Existing built-in segments may be combined in package themes. Animation presets use the existing presentation engine, not arbitrary animation scripts. Future executable extension API requires a separate security design. No automatic command execution.
