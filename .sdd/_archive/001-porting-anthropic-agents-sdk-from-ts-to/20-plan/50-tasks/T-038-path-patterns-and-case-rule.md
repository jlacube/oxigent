---
id: "C001-T-038"
title: "Path patterns, path normalisation and the case rule"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-003, C001-T-037]
implements: [C001-REQ-0737, C001-REQ-0738]
satisfies_ac: []
verified_by: [C001-TC-036]
components: [C001-COMP-005]
risk_refs: [C001-RISK-018]
estimate: L
report: { commit: ef36451, completed_at: 2026-11-30, notes: "globset translator with ancestor matching, lexical and resolved path forms, case rule (macOS Unknown), macOS case-sensitive APFS CI volume; module-level TC-036 green on OS3" }
---

# C001-T-038 — Path patterns, path normalisation and the case rule

## Intent

Translate each gitignore-style Read and Edit pattern of C001-IF-011 §3 into one `globset` glob
(C001-ADR-006 item 6), normalise checked paths into their lexical and resolved forms (deepest
existing ancestor for new files), and decide the case rule per platform with `case_rule_at`
(C001-ADR-008): Windows insensitive, Linux sensitive, macOS `Unknown`, unknown applying both
comparisons with the stricter outcome.

- **Interfaces:** C001-IF-011 §3, §6 (failure path: `Unknown`), §8.
- **ADRs:** C001-ADR-006 item 6; C001-ADR-008 (contingency applied).
- **macOS case rule (Q-macoscase-01, 10-spec questions-log Round 12, "Stay on Unknown"):** C001-T-003 found that `nix` 0.32.0 `PathconfVar` has no `_PC_CASE_SENSITIVE` variant on Apple targets (`docs/dependencies.md`, C001-ADR-008 section). P-01 accepted the residual risk: `case_rule_at` returns `Unknown` on macOS for every path, both comparisons run and the stricter outcome applies; C001-IF-011 §6 is not revised for a probe. Architecture §6.1 "User files outside the project" records the residual risk; the parity note goes to C001-T-099 (C001-RISK-018). No raw `pathconf` call through `libc` (C001-CON-16). Revisit only when a pinned `nix` adds the variant, through a new change.
- **Scenarios run elsewhere (ordering gap found by the test designer; `60-test-plan.md` §8):** the path scenarios end in a permission outcome ("the callback is asked", "the call is denied", "the call runs silently"), which needs the permission engine of C001-T-043 and the callback of C001-T-045; both depend on this task. C001-TS-0748 to C001-TS-0751, C001-TS-0784, C001-TS-0785 and C001-TS-0799 therefore run as written in C001-T-119 (permission scenarios, batch 1), and C001-TS-0786 checks the written file and runs in C001-TC-057 (C001-T-057, C001-M-04). This task owns the module-level part of C001-TC-036: the translator, both path forms and the case rule, each checked as a match or no match per example row.
- **DoD:** C001-DOD-007 (`@case-insensitive-fs` on Windows and macOS, `@case-sensitive-fs` on Linux).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/pattern.rs` › translator to `globset` | `//p`, `/p`, `~/p`, relative and trailing-slash forms |
| add | `crates/oxigent-core/src/permission/path.rs` › lexical and resolved forms | Ancestor resolution, Windows and Git Bash forms |
| add | `crates/oxigent-core/src/permission/case_rule.rs` › `case_rule_at` | Windows insensitive, Linux sensitive, macOS `Unknown` (Q-macoscase-01); cached per check |
| add | `crates/oxigent-core/tests/path_patterns.rs` › tests and property tests | Module level: match or no match per example row of the path scenarios, directory pattern covers paths below it, translator never panics; C001-T-119 adds the scenarios as written to the same file |
| modify | `.github/workflows/ci.yml` › macOS job | Case-sensitive APFS disk image next to the default volume (C001-ADR-008 follow-up 1) |

## Preconditions

- C001-T-003 (nix variant missing, recorded) and C001-T-037 done; P-01's decision Q-macoscase-01 recorded by C001-T-100.

## Step outline (no production code)

1. Implement the translator with explicit glob options (`literal_separator`, `backslash_escape`); compile each layer's rules into one `GlobSet`.
2. Compute both path forms; resolve the deepest existing ancestor for paths that do not exist yet.
3. Implement `case_rule_at` (macOS always `Unknown`); lower-case pattern and path with `str::to_lowercase` under the insensitive rule; evaluate both under unknown and take the stricter result.
4. Match a path when it or an ancestor matches in either form (C001-IF-011 §8).
5. Add the macOS case-sensitive disk-image job and a failing-check case that yields unknown.

## Verification

- `cargo test -p oxigent-core permission::pattern permission::path permission::case_rule`
- `cargo test -p oxigent-core --test path_patterns`

## Done when

- [ ] The module-level part of C001-TC-036 passes on Linux, macOS and Windows, the case-tagged rows on their platforms; its scenarios count through C001-T-119 and C001-TC-057 (C001-DOD-007)
- [ ] On macOS, `case_rule_at` returns `Unknown` and the case-tagged rows give the stricter outcome on the default and the case-sensitive volume
- [ ] Progress reported
