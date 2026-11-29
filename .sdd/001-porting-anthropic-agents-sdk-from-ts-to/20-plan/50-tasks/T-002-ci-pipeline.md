---
id: "C001-T-002"
title: "Set up the pull-request CI pipeline and quality gates on Linux, macOS and Windows"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0122, C001-NFR-004, C001-NFR-005, C001-NFR-010, C001-NFR-012, C001-NFR-013, C001-NFR-014, C001-NFR-015]
satisfies_ac: []
verified_by: [C001-TS-01042, C001-TS-01043]
components: [C001-COMP-001, C001-COMP-014, C001-COMP-015]
risk_refs: [C001-RISK-010, C001-RISK-021]
estimate: L
report: { commit: 915b8ee, completed_at: 2026-11-29, notes: "CI workflow with 11 PR jobs (13 checks), deny.toml bans, scripts/ci checks; PR #1 all green; required checks on main, no reviewer rule (P-01); native-tls negative test fails deny locally." }
---

# C001-T-002 — Set up the pull-request CI pipeline and quality gates on Linux, macOS and Windows

## Intent

Make every quality bar of the constitution and every CI-checked NFR run on each pull request from
the first commit, so that later tasks only add tests. The matrix covers Linux, macOS, Windows with
Git for Windows' Bash and a second Windows job without Git Bash (Q-winshell-01). The jobs that run
outside pull requests (`nfr`, `bench`, `audit`, `slow-tests`) are C001-T-102.

- **ADRs:** C001-ADR-001 point 8 (bans), C001-ADR-004 (feature drift check), C001-ADR-009 point 6 (release-build feature check: added here as the placeholder step `release-features` of the `deny` job, switched on by C001-T-092).
- **Provider rule (C001-CON-19; C001-NFR-004 metric (a) and method (a), recorded by C001-T-100 under Q-specrev-01):** this task bans `aws-lc-sys` while ring is the provider; ring passed C001-T-003, so the ban stays. Method (b), the CI source search for a process-wide `CryptoProvider` install, is added by C001-T-011 next to the `deny` job.
- **Licence and MSRV policy (P-01 decisions during C001-T-003, `docs/dependencies.md` "Decisions by P-01"):** `MIT-0` is in the `deny.toml` allow list; a crate without `rust-version` passes when it builds on the MSRV toolchain, which job `msrv` checks.
- **WSL alias on `windows-latest`:** this task found that the image ships `%LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe` (commit dafcdee); P-01 banned it in Q-wslalias-01 (C001-REQ-0522), built by C001-T-048.
- **DoD:** DOD-G-01, DOD-G-02, DOD-G-04, C001-DOD-018, C001-DOD-019, C001-DOD-025, C001-DOD-027 (report only; the gate is enforced in C001-T-095), C001-DOD-028, C001-DOD-029, C001-DOD-030.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `.github/workflows/ci.yml` › jobs `fmt`, `clippy`, `test` (matrix), `test-linux-root`, `test-windows-no-gitbash`, `msrv`, `deny`, `coverage`, `metadata`, `semver`, `doc` | Pull-request pipeline (`60-test-plan.md` §7); `deny` carries the placeholder step `release-features` |
| add | `deny.toml` › `[licenses]`, `[bans]`, `[advisories]` | Allow list (MIT, MIT-0, Apache-2.0, BSD-3-Clause for `encoding_rs`, ISC, Unicode-3.0, Zlib as verified); deny `openssl`, `openssl-sys`, `native-tls`, `aws-lc-sys`; deny copyleft |
| add | `xtask/` or `scripts/ci/` › metadata check | Fails when the cli crate depends on workspace crates other than `oxigent` and `oxigent-protocol` |
| add | `scripts/ci/signature-sheets` › check | Parses every `rust` block of C001-IF-001 and C001-IF-002 with `syn` (wired fully in C001-T-008) |

## Preconditions

- C001-T-001 done.

## Step outline (no production code)

1. Matrix job `test` on `ubuntu-latest`, `macos-latest`, `windows-latest` (Git for Windows present) running `cargo test --workspace --all-targets` and doctests; set a temp-dir case-sensitivity label so `@case-insensitive-fs` and `@case-sensitive-fs` tests select themselves.
2. Job `test-windows-no-gitbash`: remove Git's `bin` and `usr\bin` from `PATH`, unset `OXIGENT_GIT_BASH_PATH`, run the Bash tool and CLI test groups that carry the `windows-no-gitbash` tag.
3. Job `msrv` pinned to the declared `rust-version`; build and test the workspace.
4. Job `deny` running `cargo deny check licenses bans advisories sources`; plus `cargo tree -e features -i jsonschema` and `cargo tree -i aws-lc-sys` assertions; a `release-features` step that prints "not yet enabled" until C001-T-092.
5. Job `coverage` with cargo-llvm-cov producing a per-crate line-coverage report artifact.
6. Job `metadata` running the C001-NFR-013 check and asserting that every workspace package has `publish = false` (an empty `publish` list in `cargo metadata`; publish guard of `75-rollout.md`); job `semver` running cargo-semver-checks for `oxigent` and `oxigent-protocol`, reporting "not published" until a first release exists.
7. Job `test-linux-root`: in a Linux container running as user ID 0, run `cargo test -p oxigent-core --test modes -- linux_root_`: the root-gated module test of C001-T-042, and C001-TS-0714 and the root row of C001-TS-0721 added by C001-T-121, all with that prefix (record correction, `60-test-plan.md` §11 item 47; the job itself does not change). Skip with a printed notice while `crates/oxigent-core/tests/modes.rs` does not exist; once it exists, fail when 0 `linux_root_` tests ran, as for the `nogitbash_` filter.
8. Branch protection: every pull-request job required (`coverage` gate from C001-T-095 on); one reviewer required.

## Verification

- A draft pull request shows every pull-request job green on the skeleton of C001-T-001
- `cargo deny check` passes locally
- Introducing a test dependency on `native-tls` in a throw-away branch makes job `deny` fail

## Done when

- [ ] Every pull-request job listed in Targets runs on each pull request and passes on the skeleton
- [ ] The Windows job without Git Bash and the `test-linux-root` job run and are required
- [ ] The deny configuration bans OpenSSL, native-tls and `aws-lc-sys` (C001-NFR-004)
- [ ] Progress reported
