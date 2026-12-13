"""Publish historical source releases, with verified existing portable assets only."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

repo = os.environ["GH_REPO"]
entries = json.loads(Path(".github/release-history.json").read_text(encoding="utf-8"))

def call(*args, check=True):
    result = subprocess.run(args, text=True, capture_output=True)
    if check and result.returncode:
        # GitHub CLI masks the token; never print environment variables.
        print(result.stderr.strip(), flush=True)
        result.check_returncode()
    return result

def gh(*args):
    return call("gh", *args).stdout

def target(tag):
    rows = call("git", "ls-remote", "--tags", "origin", f"refs/tags/{tag}", f"refs/tags/{tag}^{{}}").stdout.splitlines()
    refs = {ref: sha for sha, ref in (row.split("\t") for row in rows)}
    return refs.get(f"refs/tags/{tag}^{{}}", refs.get(f"refs/tags/{tag}"))

# Preflight every version before any mutation.
for e in entries:
    tag, sha = e["tag"], e["sha"]
    if not re.fullmatch(r"v\d+\.\d+\.\d+(?:-(?:alpha|rc)\.\d+)?", tag) or not re.fullmatch(r"[a-f0-9]{40}", sha):
        raise SystemExit("Invalid release history record")
    call("git", "merge-base", "--is-ancestor", sha, "HEAD")
    cargo = call("git", "show", f"{sha}:Cargo.toml").stdout
    version = re.search(r'(?m)^version\s*=\s*"([^"]+)"', cargo)
    if not version or version.group(1) != tag[1:]:
        raise SystemExit(f"Version mismatch: {tag} {sha}")
    old = target(tag)
    if old and old != sha:
        raise SystemExit(f"Existing tag points elsewhere; refusing to move: {tag}")

for e in entries:
    tag, sha = e["tag"], e["sha"]
    existing = call("gh", "release", "view", tag, "--repo", repo, "--json", "url", check=False)
    if existing.returncode == 0:
        print(f"Already published: {tag} {existing.stdout.strip()}", flush=True)
        continue
    runs = json.loads(gh("api", f"repos/{repo}/actions/runs?head_sha={sha}&event=push&per_page=100"))["workflow_runs"]
    runs = [r for r in runs if r.get("path", "").split("@")[0] == ".github/workflows/ci.yml"]
    successful = next((r for r in runs if r.get("conclusion") == "success"), None)
    if successful:
        ci = f"CI для данного коммита: [успешно]({successful['html_url']}). Ручная приёмка отдельно."
    elif runs:
        r = runs[0]
        ci = f"CI для данного коммита: [{r.get('conclusion') or r['status']}]({r['html_url']}). Не считать проверенным бинарным выпуском."
    else:
        ci = "Успешная проверка CI этого коммита не подтверждена."
    with tempfile.TemporaryDirectory() as td:
        folder = Path(td)
        assets = []
        if successful and tag in {"v0.9.0", "v1.0.0-rc.2", "v1.0.0-rc.3"}:
            download = call("gh", "run", "download", str(successful["id"]), "--repo", repo, "--name", "shellium-portable-windows-x64", "--dir", td, check=False)
            archive = folder / f"shellium-{tag[1:]}-windows-x64.zip"
            digest = archive.with_suffix(".zip.sha256")
            if download.returncode == 0 and archive.is_file() and digest.is_file():
                fields = digest.read_text(encoding="ascii").strip().split()
                if len(fields) == 2 and fields[1] == archive.name and re.fullmatch(r"[a-fA-F0-9]{64}", fields[0]):
                    with archive.open("rb") as stream:
                        actual = hashlib.file_digest(stream, "sha256").hexdigest()
                    if actual.lower() == fields[0].lower():
                        assets = [str(archive), str(digest)]
        body = f"{e['notes']}\n\n---\n\nАрхивный предварительный выпуск, восстановленный по исходному коммиту [{sha[:7]}](https://github.com/{repo}/commit/{sha}). Дата публикации не является датой исходной разработки.\n\n{ci}\n\n"
        body += "В приложениях — проверенный portable ZIP Windows x64 и SHA-256 из CI этого коммита.\n" if assets else "Доступен архив исходного кода соответствующего тега; готовый проверенный бинарник не приложен.\n"
        if tag in {"v0.8.0", "v1.0.0-rc.1"}:
            body += "\n**Известный дефект:** эта версия не прошла полный CI. Для использования выберите более новый проверенный кандидат.\n"
        note = folder / "notes.md"
        note.write_text(body, encoding="utf-8")
        args = ["gh", "release", "create", tag, *assets, "--repo", repo, "--title", f"Shellium {tag} — {e['title']}", "--notes-file", str(note), "--prerelease", "--latest=false"]
        if target(tag):
            args += ["--verify-tag"]
        else:
            args += ["--target", sha]
        print(call(*args).stdout.strip(), flush=True)
        if target(tag) != sha:
            raise SystemExit(f"Tag verification failed after publication: {tag}")
