---
id: "C001-T-004"
title: "Spike: brush-parser on every C001-IF-011 §4.1 construct"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0727, C001-REQ-0728, C001-REQ-0729]
satisfies_ac: []
verified_by: [C001-TC-005]
components: [C001-COMP-005]
risk_refs: [C001-RISK-006, C001-RISK-012]
estimate: M
report: { commit: 05457bb, completed_at: 2026-11-29, notes: "brush-parser 0.5.0 bash mode passes every IF-011 §4.1 construct (16 tests kept as adapter regression suite); spans give §4.4 text; decision adopt, T-039 proceeds." }
---

# C001-T-004 — Spike: brush-parser on every C001-IF-011 §4.1 construct

## Intent

Prove, before the permission engine is built on it, that `brush-parser` in bash mode parses every
construct C001-IF-011 §4.1 names with the fidelity deny rules need (C001-ADR-002, follow-up 1). The
spike decides between going on with the adapter (C001-T-039) and the ADR's fallback,
`tree-sitter-bash`.

- **Interfaces:** C001-IF-011 §4.1 to §4.4, §4.6.
- **ADRs:** C001-ADR-002 (fallback: `tree-sitter-bash`, then a superseding ADR by the architect).
- **DoD:** C001-DOD-007 (feeds), DOD-G-07 (parser differences recorded as parity notes).
- **Record correction (plan re-review, critic CR-12; `60-test-plan.md` §8 and §11 item 9):** this task owns the module-level part of C001-TC-005 (the construct table). C001-TS-0736 to C001-TS-0739 need the permission engine, the callback and a Bash call, so they run as written in the C001-TC-005 extension (`bash_rules.rs`), which C001-T-120 runs after C001-T-039 builds the adapter. The task stays done; its module-level tests exist.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/bash/spike_tests.rs` › construct table test | One case per §4.1 construct, kept as the adapter's regression suite |
| add | `docs/dependencies.md` › section "C001-ADR-002 spike" | Outcome per construct, position information available or not, decision |

## Preconditions

- C001-T-001 done; `brush-parser` version pinned by C001-T-003 (the hand-off orders C001-T-003 first; if its pin is not final yet, the spike pins a candidate version).

## Step outline (no production code)

1. Parse in bash mode: lists and pipelines (`;`, `&&`, `||`, `|`, `|&`, `&`), subshells, groups, `$( … )` nested inside double quotes, backquotes, here-documents with quoted and unquoted delimiters, `case` patterns, `[[ ]]`, `(( ))`, `<( … )` and `>( … )`, `&>` and the other redirections of §4.6, leading assignments.
2. Confirm that a trailing `&&`, an unterminated quote and an unterminated here-document are errors (C001-REQ-0729).
3. Check whether nodes carry source positions; if not, document how the §4.4 matching text is rebuilt from the words as written.
4. Walk each tree to list every simple command at any depth (C001-REQ-0727, C001-REQ-0728) and compare with the expected subcommand lists of C001-TS-0736 to C001-TS-0739.
5. Record the decision: adopt (C001-T-039 proceeds) or fallback (`tree-sitter-bash`, architect informed for a superseding ADR).

## Verification

- `cargo test -p oxigent-core permission::bash::spike`
- The outcome table in `docs/dependencies.md` covers every construct of C001-IF-011 §4.1

## Done when

- [ ] Every §4.1 construct has a passing or a documented failing case
- [ ] The adopt-or-fallback decision is recorded and the architect informed on fallback
- [ ] The construct tests stay in the repository as regression cases
- [ ] Progress reported
