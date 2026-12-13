"""Extract English release notes for the exact version from CHANGELOG.md."""

from pathlib import Path
import re
import sys
import tomllib

root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
tag = sys.argv[1] if len(sys.argv) > 1 else ""
if tag != f"v{version}":
    raise SystemExit("Tag does not match Cargo.toml")

changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
match = re.search(
    rf"^## {re.escape(tag)}(?:\s|$)(.*?)(?=^## |\Z)",
    changelog,
    re.M | re.S,
)
if not match:
    raise SystemExit("Release notes for this version were not found")

release_notes = match.group(1).strip()
if not release_notes:
    raise SystemExit("Release notes section is empty")

print(release_notes)
print("\n---\n\nThis is a release candidate. Automated checks passed; manual acceptance is tracked separately.")
