# Contributing

All changes must be proposed through a dedicated branch and pull request. Do not push routine development commits directly to `main`.

## Workflow

1. Open an issue describing the goal, scope, and acceptance criteria.
2. Create a branch using one of these prefixes: `feature/*`, `fix/*`, `docs/*`, or `release/*`.
3. Make focused changes and add or update tests and documentation.
4. Open a pull request against `main`.
5. Wait for all required CI checks and review before merging.

## Language policy

English is the only supported repository language. Write all documentation, comments intended for maintainers, issue titles and descriptions, pull request titles and descriptions, release notes, labels, and user-facing text in English.

Do not translate or rename compatibility-sensitive identifiers such as public command names, CLI flags, configuration keys, serialized values, environment variables, file formats, or API symbols unless the change is explicitly part of a separately reviewed compatibility migration.

## CI and quality checks

Pull requests must pass the dependency-resolution step, RustSec audit, documentation checks, and the Windows and Linux test jobs. CI resolves dependencies once per run and reuses the resulting lockfile with `--locked`. Do not bypass or suppress security audit failures without documenting and reviewing the reason.

Documentation checks validate repository-local Markdown links and the current version. They do not guarantee that external websites are available.

## Merging

Merge only after successful checks and review. Use a merge commit for `release/*` branches when the original commit sequence must be retained in the release-history registry. Configure required status checks through GitHub rulesets where repository permissions allow it; the existence of CI alone does not prevent direct pushes to `main`.

## Releases

After a release change has been merged and CI has passed, create a tag matching the version in `Cargo.toml`. The release workflow repeats validation and publishes the verified portable archive, SHA-256 checksum, and English release notes from `CHANGELOG.md`.

Do not describe CI artifacts or source archives as a published binary release. Stable `v1.0.0` requires a separate acceptance review and explicit license approval.

## Review checklist

- [ ] Behavior and compatibility impact are documented.
- [ ] Tests cover the change or the reason tests are not applicable is explained.
- [ ] Windows and Linux CI checks pass.
- [ ] PowerShell 5.1/7 and CMD behavior is considered where relevant.
- [ ] Documentation and repository metadata are in English.
- [ ] No secrets, credentials, or private user data are committed.
