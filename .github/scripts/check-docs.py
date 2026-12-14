"""Validate local Markdown links, version consistency, and the repository English-only policy."""
from pathlib import Path
import re
import sys
import subprocess
import tomllib
from urllib.parse import unquote

root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
readme = (root / "README.md").read_text(encoding="utf-8")
changes = (root / "CHANGELOG.md").read_text(encoding="utf-8")
errors = []
if f"v{version}" not in readme:
    errors.append("README: current package version is missing")
if not re.search(rf"(?m)^## v{re.escape(version)}(?:\s|$)", changes):
    errors.append("CHANGELOG: current version section is missing")

# Enforce English-only text in every tracked, maintained text file. This intentionally
# checks source comments, test fixtures, examples, scripts, metadata, and documentation.
text_suffixes = {
    ".md", ".rs", ".ps1", ".psm1", ".psd1", ".cmd", ".lua", ".py",
    ".toml", ".json", ".yml", ".yaml", ".txt", ".xml", ".svg",
}
tracked = subprocess.run(
    ["git", "ls-files", "-z"],
    cwd=root,
    check=True,
    stdout=subprocess.PIPE,
).stdout.decode("utf-8").split("\0")
for relative in tracked:
    if not relative:
        continue
    path = root / relative
    if path.suffix.lower() not in text_suffixes or not path.is_file():
        continue
    try:
        content = path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        errors.append(f"{relative}: tracked text file is not UTF-8")
        continue
    if re.search(r"[\\u0400-\\u04FF]", content):
        errors.append(f"{relative}: contains non-English Cyrillic text")

# Validate local links in all maintained Markdown pages while the remaining
# documentation is migrated in follow-up commits.
paths = [root / "README.md", root / "CHANGELOG.md", *sorted((root / "docs").glob("*.md")),
         root / "CONTRIBUTING.md", root / ".github/pull_request_template.md",
         root / "distribution/README.md"]
for path in paths:
    content = path.read_text(encoding="utf-8")
    fenced = False
    for line_no, line in enumerate(content.splitlines(), 1):
        if re.match(r"^\s*(?:`{3,}|~{3,})", line):
            fenced = not fenced
            continue
        if fenced or line.startswith("    "):
            continue
        line = re.sub(r"`[^`]*`", "", line)
        for match in re.finditer(r"\[[^\]]+\]\(([^)\s]+)\)", line):
            link = match.group(1).split("#", 1)[0]
            if not link or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", link):
                continue
            target = (path.parent / unquote(link)).resolve()
            if not target.is_relative_to(root) or not target.exists():
                errors.append(f"{path.relative_to(root)}:{line_no}: {link}")
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
print(f"Checked {len(paths)} Markdown files; package version: {version}")
