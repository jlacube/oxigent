---
id: "C001-PLAN-ROLLOUT"
artifact: plan/rollout
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Rollout and rollback

CHG-001 is greenfield: there is no existing user, data or API to migrate. The project is
non-commercial and experimental (C001-CON-11, Q-legal-01), so rollout means tagged pre-releases in
the project repository only. **Nothing is published to crates.io, and no binary is distributed or
announced, before the RK-1 review** of the Commercial Terms (C001-RISK-001). Every crate manifest
carries `publish = false` from C001-T-001 until P-01 records that review's outcome; removing the
guard is a separate decision outside this change.

## Migration steps

No data or configuration migration applies. One implementer builds the milestones strictly in
sequence (Q-staffing-01): the next milestone starts only after this procedure has tagged the
previous one. Each milestone C001-M-01 to C001-M-07 ends with this release procedure, run by the
implementer:

1. Check the milestone exit criterion of `10-strategy.md` §3 on the head of the main branch: every
   test case of the milestone's "Test cases" column of `60-test-plan.md` §8 passes, with the
   extending tasks of the milestone done (the test cases numbered outside the ranges, such as
   C001-TC-105 for C001-M-01, included); every required CI job green on Linux, macOS, Windows and
   the Windows job without Git Bash; and the latest `nfr`, `bench` and `slow-tests` runs green for
   the test cases already implemented.
2. Set the workspace version to the milestone's pre-release: `0.1.0-alpha.1` for C001-M-01 up to
   `0.1.0-alpha.7` for C001-M-07 (semver pre-releases; no stability promise before `0.1.0`).
3. Move the CHANGELOG "Unreleased" entries under that version (DOD-G-05) and update
   `docs/parity-notes.md` with the milestone's parity items (DOD-G-07).
4. Create the annotated tag `v0.1.0-alpha.<n>` on that commit; CI attaches the coverage report, the
   `cargo deny` output and the test reports as build artifacts of the tag (`78-observability.md`).
5. Report the milestone to P-01 with the tag, the evidence links and, from C001-M-02 on, the p95
   values of the `bench` report (C001-T-104, C001-RISK-026). C001-M-01 is complete only with
   C001-T-100 done (spec revision, G2 and G3 approved again, C001-ADR-011 accepted); C001-M-02 is
   complete only with one passing `api-smoke` run against the real API (C001-T-105), its event log
   attached to the tag.
6. After C001-M-07, C001-T-101 archives the change; `0.1.0` (without a pre-release suffix) is only
   tagged by a later publish decision after the RK-1 review.

## Feature flags

Cargo features and runtime options that change shipped behaviour; their defaults are fixed by the
spec and the ADRs.

| Flag | Default | Purpose |
|---|---|---|
| Cargo feature `test-connector` (`oxigent-model`, forwarded by `oxigent` and `oxigent-cli`) | off | Test-only connection seam override (C001-ADR-009, C001-T-011); the `release-features` step of the `deny` job, switched on by C001-T-092, fails if it is on in a release build |
| Cargo feature `tracing` (`oxigent`) | off | Forwards the diagnostics sink to `tracing` (C001-T-018); without it, nothing is written anywhere without an application sink (C001-REQ-0152) |
| Runtime option `web_fetch_via_proxy` | false | WebFetch page requests use the proxy variables only when the application opts in (C001-REQ-0629, C001-T-063) |
| Manifest guard `publish = false` (every crate) | on | Blocks `cargo publish` until the RK-1 review (C001-T-001) |

## Rollback

| ID | Trigger | Steps | Linked to |
|---|---|---|---|
| C001-RB-001 | A pre-release tag turns out to fail its milestone exit criterion (a CI job red on a platform, a scenario regressed) | Never move or delete the tag. Record the tag as withdrawn in the CHANGELOG with the reason; revert the faulty task commits on the main branch or fix forward; tag the next pre-release number once the exit criterion holds again | C001-M-01, C001-M-02, C001-M-03, C001-M-04, C001-M-05, C001-M-06, C001-M-07 |
| C001-RB-002 | A check of C001-T-003, the C001-T-004 or C001-T-103 spike or the C001-T-005 gate fails after a crate was pinned | Revert the pin commit; apply the outcome rule of its `10-strategy.md` §5 row (fallback, or stop and raise to P-01); the architect writes the superseding ADR or C001-ADR-011; C001-T-100 words the affected items for the fallback | C001-T-003, C001-T-004, C001-T-005, C001-T-103, C001-T-100 |
| C001-RB-003 | P-01 rejects the revised spec or one of its items at the G3 re-approval or a later re-opening (G2 was approved again on 2026-11-29; C001-T-100) | Keep the approved wording for the rejected items; mark the dependent tasks (C001-T-011, C001-T-020, C001-T-034, C001-T-039, C001-T-047, C001-T-048, C001-T-052, C001-T-060, C001-T-063, C001-T-064, C001-T-083, C001-T-084, C001-T-087, and the scenario tasks C001-T-115, C001-T-116, C001-T-122 and C001-T-123, as far as they build or test a rejected item) `blocked` with the reason; the planner re-plans those tasks with P-01. C001-T-052 cannot follow the old fd-3 wording without `unsafe` code (C001-CON-16), so it stays blocked until P-01 decides. Under serial milestones C001-M-02 does not start until the rejection is resolved | C001-T-100, C001-T-052 |
| C001-RB-004 | A RustSec advisory or licence problem appears on a pinned crate after a pre-release | Update to a fixed version, or apply the ADR fallback (ring to aws-lc-rs per C001-ADR-001, crossterm_winapi per `10-strategy.md` §5 with a P-01 constraint decision); the weekly audit job (C001-T-102) shows the fix; tag the next pre-release | C001-T-102, C001-T-003 |
| C001-RB-005 | A crate is published to crates.io by mistake (the guard was bypassed) | Run `cargo yank --version <v>` for every published crate at once; tell P-01, who starts the RK-1 review; restore `publish = false` and find why the `metadata` job's guard check (C001-T-002) did not stop it | C001-T-001, C001-T-002 |

## Communication

- No public announcement, crates.io page or binary download before the RK-1 review.
- Each pre-release: CHANGELOG entry, parity-notes update and the milestone report to P-01 with the
  tag and evidence links (Migration step 5).
- Spec defects found during implementation go through `sdd defect add` (see `handoff.md`), never
  through code workarounds.
- A withdrawn pre-release (C001-RB-001) or a yanked crate (C001-RB-005) is recorded in the
  CHANGELOG with the reason and the replacement tag.
