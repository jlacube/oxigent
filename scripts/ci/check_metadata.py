#!/usr/bin/env python3
"""C001-NFR-013 and publish-guard check (C001-T-002).

Fails when the cli crate depends on workspace crates other than `oxigent` and
`oxigent-protocol`, or when a workspace package is publishable (its `publish` list in
`cargo metadata` is not empty; publish guard of 75-rollout.md).
"""
import json
import subprocess
import sys

CLI = "oxigent-cli"
ALLOWED = {"oxigent", "oxigent-protocol"}


def main() -> int:
    raw = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        check=True, capture_output=True, text=True,
    ).stdout
    packages = json.loads(raw)["packages"]
    members = {p["name"] for p in packages}
    errors = []

    cli = next((p for p in packages if p["name"] == CLI), None)
    if cli is None:
        errors.append(f"package {CLI} not found in the workspace")
    else:
        deps = {d["name"] for d in cli["dependencies"] if d["name"] in members}
        extra = sorted(deps - ALLOWED)
        print(f"{CLI} depends on workspace crates: {sorted(deps)}")
        if extra:
            errors.append(f"C001-NFR-013: {CLI} depends on {extra}; allowed: {sorted(ALLOWED)}")

    for p in packages:
        if p.get("publish") != []:
            errors.append(
                f"publish guard: {p['name']} has publish = {p.get('publish')!r}, expected false"
            )

    for e in errors:
        print(f"error: {e}", file=sys.stderr)
    if not errors:
        print(f"ok: {len(packages)} packages; cli within {sorted(ALLOWED)}; none publishable")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
