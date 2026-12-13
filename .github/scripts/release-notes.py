"""Извлекает русскоязычное описание точной версии из CHANGELOG."""
from pathlib import Path
import re
import sys
import tomllib

tag = sys.argv[1]
root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
if tag != f"v{version}":
    raise SystemExit("Тег не соответствует Cargo.toml")
content = (root / "CHANGELOG.md").read_text(encoding="utf-8")
match = re.search(rf"(?ms)^## {re.escape(tag)}(?:[ \t]+[^\n]*)?\n(.*?)(?=^## |\Z)", content)
if not match or not match.group(1).strip():
    raise SystemExit("Отсутствует описание версии")
print(match.group(1).strip())
print("\n---\n\nПредварительный выпуск. Автоматические проверки пройдены; ручная приёмка отдельно.")
