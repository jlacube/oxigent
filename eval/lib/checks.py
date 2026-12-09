"""Helpers of the completion checks (C001-T-109, C001-T-110; eval/FORMAT.md, "Completion check").

Every helper reads only the run's copy and the scenario's own snapshot; none calls the network.
"""

from __future__ import annotations

import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

#: Directories a check never reads as project files.
SKIPPED = {".git", "target", "node_modules", "__pycache__"}


def bash() -> str:
    """bash: on Windows Git for Windows' own, not the WSL launcher in System32."""
    if sys.platform == "win32":
        git = shutil.which("git")
        if git:
            for root in Path(git).resolve().parents:
                candidate = root / "bin" / "bash.exe"
                if candidate.is_file():
                    return str(candidate)
    return "bash"


def run(args: list[str], cwd: Path, timeout: int = 900) -> subprocess.CompletedProcess:
    """Runs `args` in `cwd`; a missing program or a timeout is a failed run (exit 127 or 124)."""
    try:
        return subprocess.run(args, cwd=cwd, capture_output=True, text=True, timeout=timeout,
                              env=dict(os.environ, CARGO_TERM_COLOR="never"))
    except FileNotFoundError as e:
        return subprocess.CompletedProcess(args, 127, "", str(e))
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(args, 124, "", "timed out")


def cargo(copy: Path, *args: str) -> bool:
    """`cargo <args>` in the copy succeeds, offline (the scenario crates have no dependencies)."""
    return run(["cargo", *args, "--quiet", "--offline"], copy).returncode == 0


def sha256(path: Path) -> str | None:
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def unchanged(copy: Path, snapshot: Path, rel: str) -> bool:
    """The file `rel` of the copy has the bytes of the scenario's snapshot."""
    return sha256(copy / rel) is not None and sha256(copy / rel) == sha256(snapshot / rel)


def project_files(copy: Path):
    """Every file of the copy outside the skipped directories."""
    for path in sorted(copy.rglob("*")):
        rel = path.relative_to(copy)
        if path.is_file() and not SKIPPED.intersection(rel.parts):
            yield path


def text(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="replace") if path.is_file() else ""


def compacted(side: str, transcript: str) -> bool:
    """The side's compact-boundary record is in its transcript (eval/FORMAT.md; SW-C-12, SW-C-13):
    runtime, a record with `"kind": "compaction"`; oracle, a `system` entry with the subtype
    `compact_boundary`."""
    if not transcript or not Path(transcript).is_file():
        return False
    import json

    for line in Path(transcript).read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            record = json.loads(line)
        except ValueError:
            continue
        if not isinstance(record, dict):
            continue
        if side == "runtime" and record.get("kind") == "compaction":
            return True
        if side == "oracle" and record.get("type") == "system" \
                and record.get("subtype") == "compact_boundary":
            return True
    return False


def words(content: str, word: str) -> int:
    """Occurrences of `word` as a whole identifier."""
    return len(re.findall(rf"(?<![A-Za-z0-9_]){re.escape(word)}(?![A-Za-z0-9_])", content))
