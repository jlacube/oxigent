#!/usr/bin/env python3
"""Dependency-graph assertions of the `deny` job (C001-T-002).

- No `aws-lc-sys`, `openssl`, `openssl-sys` or `native-tls` in the graph (C001-NFR-004,
  C001-ADR-001 point 8).
- `jsonschema` resolves neither `reqwest` nor the `resolve-http` / `resolve-file` features
  (C001-ADR-004 feature-drift check); skipped while `jsonschema` is not in the graph.
"""
import subprocess
import sys

BANNED = ["aws-lc-sys", "openssl", "openssl-sys", "native-tls"]


def tree(*args: str) -> tuple[int, str]:
    r = subprocess.run(
        ["cargo", "tree", "--workspace", "--all-features", *args],
        capture_output=True, text=True,
    )
    return r.returncode, r.stdout + r.stderr


def absent(out: str) -> bool:
    return "did not match any packages" in out


def main() -> int:
    errors = []
    for name in BANNED:
        code, out = tree("-i", name)
        if absent(out):
            print(f"ok: {name} not in the graph")
        elif code == 0:
            errors.append(f"{name} is in the dependency graph:\n{out}")
        else:
            errors.append(f"cargo tree -i {name} failed unexpectedly:\n{out}")

    code, out = tree("-e", "features", "-i", "jsonschema")
    if absent(out):
        print("notice: jsonschema not in the graph yet; feature-drift check skipped")
    elif code != 0:
        errors.append(f"cargo tree -e features -i jsonschema failed:\n{out}")
    else:
        drift = [b for b in ('feature "resolve-http"', 'feature "resolve-file"', "reqwest") if b in out]
        if drift:
            errors.append(f"jsonschema feature drift (C001-ADR-004): {drift} reachable")
        else:
            print("ok: jsonschema without resolve-http, resolve-file or reqwest")

    for e in errors:
        print(f"error: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
