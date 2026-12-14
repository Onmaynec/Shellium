# Release History Restoration

The `.github/release-history.json` registry contains 20 versions from v0.1.0-alpha.1 through v1.0.0-rc.3, with exact source commits and descriptions in Russian. The script validates the Cargo.toml version and that historical commits belong to main, does not move existing tags, and skips already published releases. Older versions are published as pre-releases with source archives. When verified CI artifacts are available for 0.9.0, RC.2, and RC.3, the script attempts to attach the original portable ZIP and checksum verified against the actual archive. Other binaries are not replaced with modern builds.

The automated GitHub Actions run 49056390302 received HTTP 403 Resource not accessible by integration when creating the first release. Registry validation succeeded, but publication did not. Automatic push triggering is disabled to avoid repeating a known blocked publication. Manual workflow dispatch remains available. The repository owner or an authorized maintainer must have release-creation access. Do not add tokens to source code.

## Owner Run

Git, GitHub CLI (gh), and Python 3.11+ are required. From the local Shellium repository in PowerShell:

```powershell
git pull --ff-only
gh auth login
gh auth status
$env:GH_REPO = 'Onmaynec/Shellium'
py -3 .github/scripts/publish-release-history.py
```

Use only your own authorized account with release-publishing permission. If gh is already authenticated to the intended account, logging in again is unnecessary. If access is denied, stop and check repository access settings. After permissions are fixed, rerunning continues with missing releases.

After completion, open https://github.com/Onmaynec/Shellium/releases and verify that all tags and descriptions are present. Stable v1.0.0 is not included: it has not been released.
