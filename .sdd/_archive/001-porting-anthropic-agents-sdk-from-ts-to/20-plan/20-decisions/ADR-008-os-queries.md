---
id: "C001-ADR-008"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-008 — Effective-user-ID check and macOS case-sensitivity query

## Context and problem

The permission engine (C001-COMP-005) needs two OS queries that `std` does not offer:

- **Effective user ID** on Linux and macOS, to refuse `bypassPermissions` as root (C001-REQ-0708,
  C001-REQ-0713, ERR-PERM-002, C001-TS-0714).
- **Case sensitivity on macOS**, at the deepest existing ancestor of each checked path. C001-IF-011
  §6 specifies `pathconf(_PC_CASE_SENSITIVE)` through a safe wrapper. A failed check means
  "unknown": both comparisons, with the stricter outcome applied (C001-REQ-0737, C001-REQ-0738,
  C001-REQ-0742, Q-pathnorm-02).

C001-CON-16 rules out `unsafe` in workspace crates, so `libc::geteuid` and `libc::pathconf` cannot
be called directly. `nix` has safe wrappers for both functions. Its `pathconf` takes a closed
`PathconfVar` enum, and whether that enum holds Apple's `_PC_CASE_SENSITIVE` is not known at the
time of writing. Without a decision, the implementer would choose between an `unsafe` call, a
different mechanism that departs from the approved interface, or no check.

## Considered options

Analysis: [OA-008](OA-008-os-queries.md) (C001-OA-008), five candidates. Presented:

1. **`nix` for both** (4.30) — `unistd::geteuid().is_root()` and `unistd::pathconf` on macOS. If the
   variant is missing, the macOS check reports "unknown" until a `nix` release has it.
2. **`nix` + read-only `std` probe** (3.85) — macOS case sensitivity found by looking up a
   case-flipped entry of the ancestor and comparing device and inode. Needs a revision of
   C001-IF-011 §6.
3. **macOS always "unknown"** (3.50) — no query; the stricter outcome is applied on every macOS
   path. Needs a revision of C001-IF-011 §6.

Rejected in OA-008: `libc` with `unsafe` (against C001-CON-16) and `objc2-foundation` (large, and
likely `unsafe` at the call site).

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-osquery-01, Round 1 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "nix; macOS unknown fallback (Recommended)"

Chosen: **`nix` for both queries**, behind two internal functions of C001-COMP-005:
`running_as_root()` (Unix only; `false` on Windows, where C001-REQ-0708 does not apply) and
`case_rule_at(&Path) -> CaseRule { Sensitive, Insensitive, Unknown }`.

`case_rule_at` behaves as C001-IF-011 §6 specifies:

- macOS: `pathconf` on the ancestor; 0 gives `Insensitive`, 1 gives `Sensitive`, and an error or
  any other value gives `Unknown`.
- Windows: `Insensitive`.
- Linux and other Unix: `Sensitive`.

It is cached per ancestor within one permission check.

This is the specified mechanism through the safe wrapper that C001-ADR-003 already puts in the
tree. **Contingency:** if `PathconfVar` has no case-sensitive variant, the change goes upstream.
Until a release has it, `case_rule_at` returns `Unknown` on macOS, the spec's own failure path:
secure, though stricter than intended. P-01 then decides whether to stay there or revise
C001-IF-011 §6 for the probe (option 2). The margin to option 2 is 0.45, so there is no near tie.

**`unsafe`:** none in the project's code. `nix` holds the foreign calls.

## Consequences

- **Good:** no new crate (`nix` comes with C001-ADR-003). Both checks are cheap system calls, well
  inside the C001-NFR-001 budget. The "unknown" path never approves more than either comparison
  alone.
- **Bad:** delivery of the macOS check may depend on an upstream `nix` release. While it is
  missing, macOS users on the default case-insensitive volume get the stricter outcome for case
  variants: a prompt where a differently-cased path would have matched an allow rule or a working
  directory.
- **Components:** C001-COMP-005 (owner of both functions). C001-COMP-014 surfaces the typed
  `BypassNotAllowed { RunningAsRoot }` error before the first model request (C001-REQ-0708).
- **Constraints:** C001-CON-16 (met), C001-CON-17 (MSRV floor), C001-CON-12 (no `nix` type in a
  public signature).
- **Follow-up tasks:**
  1. macOS CI job with a case-sensitive APFS disk image (created and mounted on the runner) next to
     the default case-insensitive volume, covering the C001-IF-011 §6 table, including a check that
     fails (non-existent mount) and gives "unknown".
  2. Root test for C001-TS-0714 on the Linux runner (a container running as user ID 0).
- **Follow-up actions, to verify** (no web access during this decision):
  - whether `nix::unistd::PathconfVar` has a variant for `_PC_CASE_SENSITIVE` on Apple targets, and
    in which `nix` version;
  - the `nix` cargo features that gate `geteuid` and `pathconf`;
  - the `nix` version and `rust-version` against the project MSRV and the version pulled by
    `process-wrap` (one major version only);
  - `cargo deny check`.
- **Spec impact:** none while the chosen option holds. Option 2 or 3 would need a revision of
  C001-IF-011 §6 (reported to the conductor, not edited here).

## Verification outcome (C001-T-003)

Source: C001-T-003 (commit 6f4bc33), `docs/dependencies.md`, section "C001-ADR-008". Pinned:
`nix` 0.32.0, the version that `process-wrap` uses (C001-ADR-003), with no open RustSec advisory.

- **Effective user ID:** passes. `unistd::geteuid` needs the `nix` feature `user`.
- **macOS case sensitivity:** fails. `PathconfVar` in `nix` 0.32.0 has no case-sensitive variant on
  Apple targets. `libc` defines `_PC_CASE_SENSITIVE`, but the safe `pathconf` accepts only the
  enum. The contingency of this decision applies: on macOS, `case_rule_at` returns `Unknown`, the
  failure path of C001-IF-011 §6, with the stricter outcome.
- **P-01 decision:** Q-macoscase-01, Round 12 of the
  [10-spec questions log](../../10-spec/questions-log.md), answer (verbatim) "Stay on Unknown
  (Recommended)". This is an accepted residual risk, with a parity note and an entry in
  architecture.md §6.1. C001-IF-011 §6 is not revised. The option is revisited when a `nix`
  release adds the variant and `process-wrap` accepts that release (one `nix` major,
  C001-ADR-003).
- **Pinned feature names** (`10-strategy.md` §5, row "API or feature names differ"): `pathconf`
  needs `fs` and `feature`, and `geteuid` needs `user`. `[workspace.dependencies]` lists `fs`,
  `feature` and `user` explicitly, so `pathconf` stays available if `user` is ever dropped.
