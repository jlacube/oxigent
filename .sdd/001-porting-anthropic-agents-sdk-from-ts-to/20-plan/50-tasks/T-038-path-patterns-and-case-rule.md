---
id: "C001-T-038"
title: "Path patterns, path normalisation and the case rule"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-003, C001-T-037]
implements: [C001-REQ-0737, C001-REQ-0738]
satisfies_ac: []
verified_by: [C001-TS-0748, C001-TS-0749, C001-TS-0750, C001-TS-0751, C001-TS-0784, C001-TS-0785, C001-TS-0786, C001-TS-0799]
components: [C001-COMP-005]
risk_refs: [C001-RISK-018]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-038 — Path patterns, path normalisation and the case rule

## Intent

Translate each gitignore-style Read and Edit pattern of C001-IF-011 §3 into one `globset` glob
(C001-ADR-006 item 6), normalise checked paths into their lexical and resolved forms (deepest
existing ancestor for new files), and decide the case rule per platform with `case_rule_at`
(C001-ADR-008): Windows insensitive, Linux sensitive, macOS by `pathconf`, unknown applying both
comparisons with the stricter outcome.

- **Interfaces:** C001-IF-011 §3, §6, §8.
- **ADRs:** C001-ADR-006 item 6; C001-ADR-008 (contingency: macOS `Unknown` if `nix` lacks the variant).
- **DoD:** C001-DOD-007 (`@case-insensitive-fs` on Windows and macOS, `@case-sensitive-fs` on Linux).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/pattern.rs` › translator to `globset` | `//p`, `/p`, `~/p`, relative and trailing-slash forms |
| add | `crates/oxigent-core/src/permission/path.rs` › lexical and resolved forms | Ancestor resolution, Windows and Git Bash forms |
| add | `crates/oxigent-core/src/permission/case_rule.rs` › `case_rule_at` | Through `nix` on macOS; cached per check |
| add | `crates/oxigent-core/tests/path_patterns.rs` › tests and property tests | Directory pattern covers paths below it; translator never panics |
| modify | `.github/workflows/ci.yml` › macOS job | Case-sensitive APFS disk image next to the default volume (C001-ADR-008 follow-up 1) |

## Preconditions

- C001-T-003 (nix variant outcome known) and C001-T-037 done.

## Step outline (no production code)

1. Implement the translator with explicit glob options (`literal_separator`, `backslash_escape`); compile each layer's rules into one `GlobSet`.
2. Compute both path forms; resolve the deepest existing ancestor for paths that do not exist yet.
3. Implement `case_rule_at`; lower-case pattern and path with `str::to_lowercase` under the insensitive rule; evaluate both under unknown and take the stricter result.
4. Match a path when it or an ancestor matches in either form (C001-IF-011 §8).
5. Add the macOS case-sensitive disk-image job and a failing-check case that yields unknown.

## Verification

- `cargo test -p oxigent-core permission::pattern permission::path permission::case_rule`
- `cargo test -p oxigent-core --test path_patterns`

## Done when

- [ ] All scenarios in `verified_by` pass, with the case-tagged examples on their platforms (C001-DOD-007)
- [ ] The macOS outcome of `case_rule_at` (queried or `Unknown` contingency) is recorded in `docs/dependencies.md`
- [ ] Progress reported
