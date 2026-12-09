"""Repository setup of an evaluation run (C001-T-097; SW-C-16, SW-C-17, CR-79).

A scenario's repository is either a directory `repo/` (copied) or a git bundle `repo.bundle`
(cloned), so history never travels as an embedded `.git`. Each run gets a fresh copy. Expected
hashes are derived from the fresh copy of each run, never stored from a checkout.
"""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

#: Fixed identity and dates of every bundle made for the suite (SW-C-16).
BUNDLE_ENV = {
    "GIT_AUTHOR_NAME": "eval",
    "GIT_AUTHOR_EMAIL": "eval@example.invalid",
    "GIT_COMMITTER_NAME": "eval",
    "GIT_COMMITTER_EMAIL": "eval@example.invalid",
    "GIT_AUTHOR_DATE": "2026-01-01T00:00:00Z",
    "GIT_COMMITTER_DATE": "2026-01-01T00:00:00Z",
}


def fresh_copy(scenario_dir: Path, target: Path) -> Path:
    """A fresh copy of the scenario's repository at `target`: a copy of `repo/`, or a clone of
    `repo.bundle`; an empty directory when the scenario has neither."""
    bundle = scenario_dir / "repo.bundle"
    directory = scenario_dir / "repo"
    if bundle.is_file():
        subprocess.run(["git", "clone", "--quiet", str(bundle), str(target)], check=True)
    elif directory.is_dir():
        shutil.copytree(directory, target)
    else:
        target.mkdir(parents=True)
    return target


def head(copy: Path) -> str | None:
    """The HEAD commit of a cloned copy, for checks that derive expected hashes from it."""
    out = subprocess.run(["git", "-C", str(copy), "rev-parse", "HEAD"], capture_output=True,
                         text=True)
    return out.stdout.strip() if out.returncode == 0 else None
