---
id: "C001-T-003"
title: "Verify and pin the ADR dependencies (to-verify items of C001-ADR-001 to C001-ADR-010)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0204, C001-REQ-0303, C001-REQ-0438, C001-REQ-0518, C001-REQ-0708, C001-REQ-0737, C001-REQ-1235, C001-REQ-1244, C001-NFR-004, C001-NFR-005]
satisfies_ac: []
verified_by: [C001-TS-02008, C001-TS-03005, C001-TS-0479, C001-TS-0534, C001-TS-0714, C001-TS-0748, C001-TS-1282, C001-TS-1311]
components: [C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-011, C001-COMP-013, C001-COMP-015, C001-COMP-016]
risk_refs: [C001-RISK-010, C001-RISK-011, C001-RISK-018, C001-RISK-019, C001-RISK-020, C001-RISK-027]
estimate: L
report: { commit: fd159ed, completed_at: 2026-11-29, notes: "All ADR to-verify items recorded in docs/dependencies.md; pins in workspace.dependencies; ADR-008 residual risk, ADR-010 event drain; MIT-0 allowed and MSRV-build rule per P-01; deny ok on pinned set." }
---

# C001-T-003 — Verify and pin the ADR dependencies

## Intent

Every ADR was decided without web access and lists facts "to verify". This task checks them all
before any task adds the crate, pins the versions, and records each outcome. When a check fails, it
applies the fallback the ADR names and reports the superseding need to the architect; it never
picks a new library on its own.

- **ADRs:** C001-ADR-001, C001-ADR-002, C001-ADR-003, C001-ADR-004, C001-ADR-005, C001-ADR-006, C001-ADR-007, C001-ADR-008, C001-ADR-009, C001-ADR-010.
- **DoD:** DOD-G-04, C001-DOD-018, C001-DOD-019, C001-DOD-025.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `docs/dependencies.md` › one section per ADR | Version, licence, `rust-version`, RustSec state, verified API names, outcome, fallback applied or not |
| modify | `Cargo.toml` › `[workspace.dependencies]` | Pinned versions and feature sets for every ADR crate |
| modify | `deny.toml` › allow list and ignores | Only licences actually present; any ignore names a recorded decision |

## Preconditions

- C001-T-001 done; network access to crates.io, docs.rs and the RustSec database.

## Step outline (no production code)

1. C001-ADR-001: reqwest 0.13 feature names (rustls without bundled provider, `stream`), `use_preconfigured_tls`, `dns_resolver`, `Proxy::custom`, `no_proxy`; rustls `builder_with_provider`; `rustls-platform-verifier` with explicit provider; ring advisory state and Windows MSVC build; MSRV of reqwest, rustls, ring; `cargo tree -i aws-lc-sys` empty. Fallback: aws-lc-rs provider (RK-11 cost recorded), `webpki-roots` verifier.
2. C001-ADR-002: `brush-parser` version, licence, MSRV, bash-mode options, dependency tree, RustSec; `cargo geiger` count recorded. The construct spike itself is C001-T-004.
3. C001-ADR-003: `process-wrap` version, features (tokio, process group, job object, kill-on-drop), suspended-start job assignment, group signalling; the `nix` and `windows` versions it pulls (one `nix` major in the tree).
4. C001-ADR-004: `jsonschema` with `default-features = false`; builder names for draft selection, format assertions off, in-memory retriever, `regex` pattern engine; `cargo tree -e features -i jsonschema` shows no `reqwest` and no `resolve-file`; JSON-Schema-Test-Suite smoke sample; `boon` maintenance state (report a near tie to the architect if it is active).
5. C001-ADR-005: `htmd` and the `html5ever` stack licences, MSRV, option names, release activity. The robustness gate itself is C001-T-005.
6. C001-ADR-006: `ignore`, `globset`, `grep-regex`, `grep-searcher`, `grep-matcher` licences (BSD-3-Clause for `encoding_rs`), MSRV against 1.89, `TypesBuilder` behaviour for an unknown type, `require_git(false)`.
7. C001-ADR-007: `lexopt` licence, MSRV, grouped short flags, `-Cdir`, `--flag=value`, `--`, non-UTF-8 arguments on Windows.
8. C001-ADR-008: whether `nix::unistd::PathconfVar` has `_PC_CASE_SENSITIVE` on Apple targets, `nix` features for `geteuid` and `pathconf`. Missing variant: record the contingency (macOS `Unknown`) and raise the conditional item of `10-strategy.md` §5.
9. C001-ADR-009: `url` behaviour on the spellings of C001-TS-0624 and C001-TS-0652; `idna` version includes the RUSTSEC-2024-0421 fix; hyper `CONNECT` upgrade API; no duplicate hyper or rustls versions; reqwest 0.13 connector hooks (report to the architect if a full custom connector exists, per C001-OA-005 sensitivity).
10. C001-ADR-010: `nix::sys::termios::tcflush` signature and feature; `winapi_util::console::mode`; `crossterm_winapi::Console` methods or a flush method; licences, MSRV and RustSec state of `crossterm_winapi`, `winapi`, `winapi-util`. A RustSec flag: raise the conditional item of `10-strategy.md` §5 (needs a C001-CON-16 revision).
11. Pseudo-terminal candidates for the CLI test harness (input to C001-T-103 and `C001-ADR-011`, which the architect writes): `portable-pty`, `conpty`, `expectrl` and the `nix` `pty` feature (`openpty`); per crate the licence (no copyleft), `rust-version`, RustSec state, whether its public API needs `unsafe` in the caller, ConPTY support on Windows, and any safe API that sends a console control event to a child.
12. Run `cargo deny check` on a scratch branch that adds every pinned crate; record the result.
13. For every check that fails, apply the outcome rule of its `10-strategy.md` §5 row (fallback, stop and raise to P-01, or accepted residual risk with a parity note). A failed check without a row: stop, mark this task `blocked` and raise it to the architect.
14. Hand the outcomes to C001-T-100 (spec revision): `encoding_rs` decoding API for WebFetch (Q-webfetchcharset-01), the Job Object assignment outcome of item 3, and every fallback applied above.

## Verification

- `cargo deny check licenses bans advisories`
- `cargo tree -i aws-lc-sys` prints nothing; `cargo tree -i openssl-sys` prints nothing
- `cargo +<msrv> check --workspace` with all pinned crates added on the scratch branch
- `docs/dependencies.md` has one completed section per ADR

## Done when

- [ ] Every to-verify item of the ten ADRs and every pseudo-terminal candidate has a recorded outcome in `docs/dependencies.md`
- [ ] Every failed check names the `10-strategy.md` §5 outcome rule applied; the architect was informed, and P-01 where the rule says so
- [ ] Pinned versions all declare a `rust-version` at or below the workspace MSRV
- [ ] `cargo deny check` passes with the pinned set
- [ ] Progress reported
