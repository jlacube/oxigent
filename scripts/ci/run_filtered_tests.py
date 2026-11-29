#!/usr/bin/env python3
"""Run a filtered `cargo test` and fail when no test ran (C001-T-002).

Usage: run_filtered_tests.py <test-name-filter> [cargo test args...]

Skips with a printed notice while no Rust source under crates/ mentions the filter, so the job
passes before the tests carrying the prefix exist; once they exist, 0 executed tests fails.
"""
import pathlib
import re
import subprocess
import sys


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: run_filtered_tests.py <filter> [cargo test args...]", file=sys.stderr)
        return 2
    name_filter, extra = sys.argv[1], sys.argv[2:]
    sources = [
        p for p in pathlib.Path("crates").rglob("*.rs")
        if name_filter in p.read_text(encoding="utf-8", errors="replace")
    ]
    if not sources:
        print(f"notice: no test named '{name_filter}*' exists yet; skipped")
        return 0
    cmd = ["cargo", "test", *extra, "--", name_filter]
    print("+", " ".join(cmd), flush=True)
    r = subprocess.run(cmd, capture_output=True, text=True)
    sys.stdout.write(r.stdout)
    sys.stderr.write(r.stderr)
    if r.returncode != 0:
        return r.returncode
    passed = sum(int(n) for n in re.findall(r"test result: \w+\. (\d+) passed", r.stdout))
    print(f"{passed} test(s) matching '{name_filter}' passed")
    if passed == 0:
        print(f"error: 0 tests matching '{name_filter}' ran", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
