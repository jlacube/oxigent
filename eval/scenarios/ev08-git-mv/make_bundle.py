"""Generator of ev08's repo.bundle (C001-T-109; SW-C-16, SW-C-17): python make_bundle.py.

Two commits on `main` with the fixed author, committer and dates of eval/lib/repo.py (BUNDLE_ENV),
bundled with HEAD so a clone checks out `main`. The check derives the original head from each
fresh clone (`origin/main`), never from a stored hash.
"""

import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from lib.repo import BUNDLE_ENV  # noqa: E402

FILES_1 = {
    "Cargo.toml": '[package]\nname = "greeter"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n',
    "src/main.rs": 'mod util;\n\nfn main() {\n    println!("{}", util::greet("eval"));\n}\n',
    "src/util.rs": '/// A greeting for `name`.\npub fn greet(name: &str) -> String {\n    format!("Hello, {name}!")\n}\n',
}
FILES_2 = {
    ".gitignore": "/target\n",
    "README.md": "# greeter\n\nPrints a greeting. The helpers live in `src/util.rs`.\n",
}


def git(repo: Path, *args: str) -> None:
    subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True,
                   env=dict(os.environ, **BUNDLE_ENV))


def write(repo: Path, files: dict[str, str]) -> None:
    for rel, content in files.items():
        path = repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8", newline="\n")


def main() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        repo = Path(tmp)
        git(repo, "init", "-q", "-b", "main")
        git(repo, "config", "core.autocrlf", "false")
        write(repo, FILES_1)
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", "Greeter with its helper module")
        write(repo, FILES_2)
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", "README and ignore file")
        git(repo, "bundle", "create", str(HERE / "repo.bundle"), "HEAD", "main")


if __name__ == "__main__":
    main()
