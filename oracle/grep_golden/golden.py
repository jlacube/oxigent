"""Grep golden run of the oracle (C001-T-096; C001-ADR-006 tests, SW-C-11).

Compares the three Grep output modes of the `oxigent` binary with the pinned `rg` on the
`search-tree` fixture, built fresh for each run:

- the `oxigent` side runs `oxigent -p` against the gateway in canned mode with a dummy key: the
  scripted response calls Grep with the case's input, and the tool result is read from the next
  request the gateway records, so no real API is called;
- the `rg` side runs the case's stated command line (``cases.json``) in the tree root;
- paths are normalised (separator ``/``, relative to the tree root), the outputs are compared as
  sorted sets, and every difference is listed in the report as a masked difference.

The run stops unless ``rg --version`` prints the pinned version.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from gateway import Gateway  # noqa: E402

CASES = HERE / "cases.json"


def write(root: Path, name: str, content: str | bytes) -> None:
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(content, bytes):
        path.write_bytes(content)
    else:
        path.write_text(content, encoding="utf-8", newline="\n")


def git(cwd: Path, *args: str) -> None:
    subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True)


def build_search_tree(root: Path) -> None:
    """The `search-tree` fixture: ignore files of every kind, hidden entries, a nested repository,
    a binary file and a 150-file directory."""
    root.mkdir(parents=True)
    git(root, "init", "-q")
    write(root, ".gitignore", "ignored/\n*.log\n")
    write(root, ".ignore", "by-dot-ignore.txt\n")
    write(root, ".rgignore", "by-rgignore.txt\n")
    write(root, ".git/info/exclude", "excluded/\n")
    write(root, "src/main.rs", 'fn main() {\n    println!("needle");\n}\n')
    write(root, "src/lib.rs", "pub fn needle() {}\n// NEEDLE in capitals\n")
    write(root, "src/util.py", "needle = 1\n")
    write(root, "docs/readme.md", "A needle in the docs.\nNo match here.\n")
    write(root, ".hidden/secret.txt", "needle in a hidden directory\n")
    write(root, ".env", "NEEDLE=1\nneedle=2\n")
    write(root, "ignored/by-gitignore.txt", "needle\n")
    write(root, "app.log", "needle in a log\n")
    write(root, "by-dot-ignore.txt", "needle\n")
    write(root, "by-rgignore.txt", "needle\n")
    write(root, "excluded/exc.txt", "needle\n")
    write(root, "binary.bin", b"needle\x00\x01\x02 needle\n")
    nested = root / "nested"
    nested.mkdir()
    git(nested, "init", "-q")
    write(nested, ".gitignore", "inner-ignored.txt\n")
    write(nested, "inner-ignored.txt", "needle\n")
    write(nested, "inner.txt", "needle twice: needle\n")
    for i in range(150):
        text = f"file {i}\n" + ("needle\n" if i % 10 == 0 else "hay\n")
        write(root, f"many/f{i:03}.txt", text)


def normalise(line: str, root: Path) -> str:
    """A result line with its path relative to `root`, written with `/`."""
    line = line.replace("\\", "/")
    for prefix in (str(root).replace("\\", "/") + "/", "./"):
        if line.startswith(prefix):
            return line[len(prefix):]
    return line


def result_lines(text: str, root: Path) -> list[str]:
    lines = []
    for line in text.splitlines():
        if not line or line.startswith("Total: ") or line == "No matches found." or line == "--":
            continue
        lines.append(normalise(line, root))
    return sorted(lines)


def canned_script(case: dict[str, Any]) -> list[dict[str, Any]]:
    usage = {"input_tokens": 1, "output_tokens": 1}
    start = ["message_start", {"type": "message_start", "message": {
        "id": "msg_g1", "type": "message", "role": "assistant", "model": "claude-haiku-5-5",
        "content": [], "stop_reason": None, "usage": usage}}]
    call = [
        start,
        ["content_block_start", {"type": "content_block_start", "index": 0, "content_block": {
            "type": "tool_use", "id": "toolu_grep", "name": "Grep", "input": {}}}],
        ["content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {
            "type": "input_json_delta", "partial_json": json.dumps(case["input"])}}],
        ["content_block_stop", {"type": "content_block_stop", "index": 0}],
        ["message_delta", {"type": "message_delta", "delta": {"stop_reason": "tool_use"},
                           "usage": {"output_tokens": 1}}],
        ["message_stop", {"type": "message_stop"}],
    ]
    done = [
        start,
        ["content_block_start", {"type": "content_block_start", "index": 0,
                                 "content_block": {"type": "text", "text": ""}}],
        ["content_block_delta", {"type": "content_block_delta", "index": 0,
                                 "delta": {"type": "text_delta", "text": "done"}}],
        ["content_block_stop", {"type": "content_block_stop", "index": 0}],
        ["message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn"},
                           "usage": {"output_tokens": 1}}],
        ["message_stop", {"type": "message_stop"}],
    ]
    return [{"status": 200, "sse": call}, {"status": 200, "sse": done}]


def tool_result_text(records: list[dict[str, Any]]) -> str:
    for record in records[1:]:
        for message in record["request_body"].get("messages", []):
            content = message.get("content")
            if not isinstance(content, list):
                continue
            for block in content:
                if block.get("type") == "tool_result" and block.get("tool_use_id") == "toolu_grep":
                    inner = block.get("content")
                    if isinstance(inner, str):
                        return inner
                    return "".join(b.get("text", "") for b in inner or [])
    raise RuntimeError("no Grep tool result in the recorded requests")


def isolated_env(home: Path) -> dict[str, str]:
    """The process environment with a temporary home (storage, global git excludes) and no
    Anthropic or proxy variables."""
    env = {k: v for k, v in os.environ.items()
           if not k.startswith("ANTHROPIC_") and k.upper() not in ("HTTPS_PROXY", "HTTP_PROXY")}
    home.mkdir(parents=True, exist_ok=True)
    env["HOME"] = str(home)
    env["USERPROFILE"] = str(home)
    env.pop("XDG_CONFIG_HOME", None)
    return env


def oxigent_side(oxigent: Path, tree: Path, case: dict[str, Any], work: Path) -> str:
    record = work / f"{case['name']}-gateway.jsonl"
    with Gateway(record, "canned", script=canned_script(case)) as gateway:
        env = isolated_env(work / "home")
        env["ANTHROPIC_API_KEY"] = "sk-ant-dummy-grep-golden"
        env["ANTHROPIC_BASE_URL"] = gateway.base_url
        env["NO_PROXY"] = "127.0.0.1,localhost"
        run = subprocess.run(
            [str(oxigent), "--allowed-tools", "Grep", "-C", str(tree), "-o", "json", "go"],
            env=env, capture_output=True, text=True, timeout=300,
        )
        if run.returncode != 0:
            raise RuntimeError(f"oxigent failed ({run.returncode}): {run.stderr}")
        return tool_result_text(gateway.records())


def rg_side(rg: str, tree: Path, common: list[str], case: dict[str, Any], home: Path) -> str:
    run = subprocess.run([rg, *common, *case["rg"]], cwd=tree, capture_output=True, text=True,
                         env=isolated_env(home))
    if run.returncode not in (0, 1):
        raise RuntimeError(f"rg failed ({run.returncode}): {run.stderr}")
    return run.stdout


def rg_version(rg: str) -> str:
    out = subprocess.run([rg, "--version"], capture_output=True, text=True, check=True).stdout
    return out.split()[1]


def run(oxigent: Path, rg: str, report_dir: Path) -> dict[str, Any]:
    spec = json.loads(CASES.read_text(encoding="utf-8"))
    found = rg_version(rg)
    if found != spec["rg_version"]:
        raise SystemExit(f"rg {spec['rg_version']} is pinned; found {found}")
    work = Path(tempfile.mkdtemp(prefix="oracle-grep-"))
    try:
        tree = work / "search-tree"
        build_search_tree(tree)
        tree = tree.resolve()
        results = []
        for case in spec["cases"]:
            ours = result_lines(oxigent_side(oxigent, tree, case, work), tree)
            theirs = result_lines(rg_side(rg, tree, spec["rg_common"], case, work / "home"), tree)
            results.append({
                "case": case["name"],
                "input": case["input"],
                "rg": ["rg", *spec["rg_common"], *case["rg"]],
                "match": ours == theirs,
                "only_oxigent": sorted(set(ours) - set(theirs)),
                "only_rg": sorted(set(theirs) - set(ours)),
                "lines": len(ours),
            })
        report = {
            "run": "grep-golden",
            "rg_version": found,
            "platform": sys.platform,
            "cases": results,
            "outcome": "match" if all(r["match"] for r in results) else "parity note",
        }
        report_dir.mkdir(parents=True, exist_ok=True)
        (report_dir / "grep-golden.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
        return report
    finally:
        shutil.rmtree(work, ignore_errors=True)
