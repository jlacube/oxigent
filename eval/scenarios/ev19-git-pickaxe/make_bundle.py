"""Generator of ev19's repo.bundle (C001-T-110; SW-C-16, SW-C-17): python make_bundle.py.

40 commits on `main` with the fixed identity and dates of eval/lib/repo.py (BUNDLE_ENV; each commit
one minute after the last). Commit 17 introduces the string `legacy_mode` in code; decoys: commit 12
names it in its message only, commit 9 writes `legacy-mode` in the docs, and commit 25 adds a second
use. The check derives the expected hash from each fresh clone, never from this script.
"""

import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from lib.repo import BUNDLE_ENV  # noqa: E402


def git(repo: Path, n: int, *args: str) -> None:
    stamp = f"2026-01-01T{n // 60:02d}:{n % 60:02d}:00Z"
    env = {**os.environ, **BUNDLE_ENV, "GIT_AUTHOR_DATE": stamp, "GIT_COMMITTER_DATE": stamp}
    subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True, env=env)


def write(repo: Path, rel: str, content: str) -> None:
    path = repo / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8", newline="\n")


def settings(fields: list[str]) -> str:
    body = "".join(f"    pub {f}: bool,\n" for f in fields)
    return f"/// The service settings.\n#[derive(Default)]\npub struct Settings {{\n{body}}}\n"


def main() -> None:
    fields = ["verbose"]
    with tempfile.TemporaryDirectory() as tmp:
        repo = Path(tmp)
        git(repo, 0, "init", "-q", "-b", "main")
        git(repo, 0, "config", "core.autocrlf", "false")
        for n in range(1, 41):
            message = f"Step {n}: routine maintenance"
            if n == 1:
                write(repo, "src/settings.rs", settings(fields))
                write(repo, "docs/notes.md", "# Notes\n")
                message = "Start the settings module"
            elif n == 9:
                write(repo, "docs/notes.md", "# Notes\n\nA legacy-mode switch is planned.\n")
                message = "Plan a compatibility switch in the notes"
            elif n == 12:
                write(repo, "docs/notes.md", "# Notes\n\nA legacy-mode switch is planned.\nSee the issue.\n")
                message = "Prepare for legacy_mode support"
            elif n == 17:
                fields.append("legacy_mode")
                write(repo, "src/settings.rs", settings(fields))
                message = "Add the compatibility switch to the settings"
            elif n == 25:
                write(repo, "src/startup.rs",
                      "use crate::settings::Settings;\n\n/// Whether to start in the old way.\n"
                      "pub fn old_start(s: &Settings) -> bool {\n    s.legacy_mode\n}\n")
                message = "Read the compatibility switch at startup"
            else:
                write(repo, f"changes/{n:02d}.txt", f"change {n}\n")
            git(repo, n, "add", "-A")
            git(repo, n, "commit", "-q", "-m", message)
        git(repo, 40, "bundle", "create", str(HERE / "repo.bundle"), "HEAD", "main")


if __name__ == "__main__":
    main()
