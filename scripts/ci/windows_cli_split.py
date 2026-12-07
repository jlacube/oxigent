#!/usr/bin/env python3
"""Split the Windows test step while D-052 is open (C001-T-139, Q-d052windows-01).

Usage: windows_cli_split.py {blocking|cli} [cargo test args...]

- blocking: every target that `cargo test --workspace --all-targets` runs, except the `cli_*`
  test targets of oxigent-it (the Windows step of the `test` job);
- cli: exactly those `cli_*` test targets (the non-blocking `test-windows-cli` job).

Before running cargo, both modes print the target list of `cargo test --workspace --all-targets`
(every lib, bin, test, example and bench target of the workspace packages, from
`cargo metadata`), the targets each selection holds, and fail when a target of the list is in
neither selection (the every-target check, critic CR-108). The extra arguments (`--no-fail-fast`,
`--features ...`) go to cargo test unchanged.
"""
import json
import subprocess
import sys

CLI_PACKAGE = "oxigent-it"
CLI_PREFIX = "cli_"
# Target kinds that `cargo test --all-targets` selects; build scripts are not targets of it.
LIB_KINDS = {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}
KINDS = LIB_KINDS | {"bin", "test", "example", "bench"}


def kind_of(target: dict) -> str | None:
    kinds = set(target["kind"])
    if kinds & LIB_KINDS:
        return "lib"
    for kind in ("bin", "test", "example", "bench"):
        if kind in kinds:
            return kind
    return None


def workspace_targets() -> set[tuple[str, str, str]]:
    out = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=True, capture_output=True, text=True,
    ).stdout
    meta = json.loads(out)
    members = set(meta["workspace_members"])
    targets = set()
    for package in meta["packages"]:
        if package["id"] not in members:
            continue
        for target in package["targets"]:
            kind = kind_of(target)
            if kind is not None:
                targets.add((package["name"], kind, target["name"]))
    return targets


def is_cli(target: tuple[str, str, str]) -> bool:
    package, kind, name = target
    return package == CLI_PACKAGE and kind == "test" and name.startswith(CLI_PREFIX)


def show(title: str, targets: set[tuple[str, str, str]]) -> None:
    print(f"{title} ({len(targets)}):")
    for package, kind, name in sorted(targets):
        print(f"  {package} {kind} {name}")


def main() -> int:
    if len(sys.argv) < 2 or sys.argv[1] not in ("blocking", "cli"):
        print("usage: windows_cli_split.py {blocking|cli} [cargo test args...]", file=sys.stderr)
        return 2
    mode, extra = sys.argv[1], sys.argv[2:]

    expected = workspace_targets()
    cli = {t for t in expected if is_cli(t)}
    cli_names = sorted(name for _, _, name in cli)
    # The blocking selection is `--workspace --lib --bins --examples --benches` plus one
    # `--test <name>` per non-CLI test name. cargo selects a test target of any package whose
    # name is listed, so a test of another package that shares a `cli_*` name would be selected
    # by neither step; the check below catches that.
    blocking_test_names = sorted({n for _, k, n in expected - cli if k == "test"})
    blocking = {
        t for t in expected
        if t[1] != "test" or t[2] in blocking_test_names
    } - cli

    show("targets of cargo test --workspace --all-targets", expected)
    show("left out of the blocking Windows step, run by test-windows-cli", cli)
    missing = expected - blocking - cli
    if missing:
        show("error: targets in neither selection", missing)
        return 1
    if not cli:
        print(f"error: no {CLI_PREFIX}* test target in {CLI_PACKAGE}", file=sys.stderr)
        return 1
    print(f"every-target check passed: {len(blocking)} blocking + {len(cli)} cli = {len(expected)}")

    if mode == "blocking":
        cmd = ["cargo", "test", "--workspace", "--lib", "--bins", "--examples", "--benches"]
        for name in blocking_test_names:
            cmd += ["--test", name]
    else:
        cmd = ["cargo", "test", "-p", CLI_PACKAGE]
        for name in cli_names:
            cmd += ["--test", name]
    cmd += extra
    print("+", " ".join(cmd), flush=True)
    return subprocess.run(cmd).returncode


if __name__ == "__main__":
    sys.exit(main())
