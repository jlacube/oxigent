#!/usr/bin/env python3
"""The MSRV release check of C001-T-095 (SW-B-22, Q-msrvdrift-01; C001-DOD-025): every manifest's
`rust-version` equals the latest stable Rust minus 2 minor releases.

Usage: msrv_equality.py [--stable X.Y.Z]

Reads the latest stable version from the Rust release channel
(https://static.rust-lang.org/dist/channel-rust-stable.toml), or takes it from --stable. Prints
one dated line for docs/release-record.md and fails when a declaration differs. A manifest with
`rust-version.workspace = true` takes the root manifest's value. The C001-M-07 release procedure
runs it on the preparation day and on the tag day (75-rollout.md).
"""
import argparse
import datetime
import pathlib
import re
import sys
import urllib.request

CHANNEL = "https://static.rust-lang.org/dist/channel-rust-stable.toml"
ROOT = pathlib.Path(__file__).resolve().parents[2]


def latest_stable() -> str:
    with urllib.request.urlopen(CHANNEL, timeout=30) as response:
        text = response.read().decode("utf-8")
    m = re.search(r'\[pkg\.rust\]\s*\nversion = "(\d+\.\d+\.\d+)', text)
    if not m:
        raise SystemExit("error: no [pkg.rust] version in the stable channel file")
    return m.group(1)


def declared() -> dict:
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^rust-version\s*=\s*"([^"]+)"', root, re.M)
    workspace = m.group(1) if m else None
    found = {"Cargo.toml": workspace}
    manifests = sorted(ROOT.glob("crates/*/Cargo.toml")) + sorted(ROOT.glob("tools/*/Cargo.toml"))
    manifests += sorted(ROOT.glob("scripts/ci/*/Cargo.toml"))
    for path in manifests:
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(ROOT).as_posix()
        if re.search(r"^rust-version\.workspace\s*=\s*true", text, re.M):
            found[rel] = workspace
        else:
            m = re.search(r'^rust-version\s*=\s*"([^"]+)"', text, re.M)
            found[rel] = m.group(1) if m else None
    return found


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stable", help="the latest stable version, instead of reading the channel")
    args = ap.parse_args()
    stable = args.stable or latest_stable()
    major, minor = (int(x) for x in stable.split(".")[:2])
    expected = f"{major}.{minor - 2}"
    found = declared()
    differ = {k: v for k, v in found.items() if v != expected}
    today = datetime.date.today().isoformat()
    verdict = "equal" if not differ else "differ"
    print(
        f"{today} MSRV check: latest stable {stable}, latest stable - 2 = {expected}, "
        f"declared {sorted(set(found.values()), key=str)} in {len(found)} manifest(s): {verdict}"
    )
    for path, value in sorted(differ.items()):
        print(f"  {path}: rust-version {value}")
    return 0 if not differ else 1


if __name__ == "__main__":
    sys.exit(main())
