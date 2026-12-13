"""Проверка локальных ссылок и версии без сети."""
from pathlib import Path
import re
import sys
import tomllib
from urllib.parse import unquote

root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
readme = (root / "README.md").read_text(encoding="utf-8")
changes = (root / "CHANGELOG.md").read_text(encoding="utf-8")
errors = []
if f"v{version}" not in readme:
    errors.append("README: отсутствует текущая версия")
if not re.search(rf"(?m)^## v{re.escape(version)}(?:\s|$)", changes):
    errors.append("CHANGELOG: отсутствует раздел текущей версии")

paths = [root / "README.md", root / "CHANGELOG.md", *sorted((root / "docs").glob("*.md")), root / "distribution/README.md"]
for path in paths:
    content = path.read_text(encoding="utf-8")
    if not re.search(r"[А-Яа-яЁё]", content):
        errors.append(f"{path.relative_to(root)}: отсутствует русский текст")
    fenced = False
    for line_no, line in enumerate(content.splitlines(), 1):
        if re.match(r"^\s*(?:\x60{3,}|~{3,})", line):
            fenced = not fenced
            continue
        if fenced or line.startswith("    "):
            continue
        line = re.sub(r"\x60[^\x60]*\x60", "", line)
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
print(f"Проверено Markdown-файлов: {len(paths)}; версия: {version}")
