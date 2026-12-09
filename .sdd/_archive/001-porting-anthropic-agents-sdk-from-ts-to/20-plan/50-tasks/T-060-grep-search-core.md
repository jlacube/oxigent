---
id: "C001-T-060"
title: "Grep tool: search core, ignore sources and filters"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-059, C001-T-100]
implements: [C001-REQ-0438, C001-REQ-0443, C001-REQ-0444, C001-REQ-0445, C001-REQ-0446, C001-REQ-0449, C001-REQ-0450, C001-REQ-0451, C001-REQ-0454]
satisfies_ac: []
verified_by: [C001-TS-0479, C001-TS-0480, C001-TS-0481, C001-TS-0487, C001-TS-0488, C001-TS-0489, C001-TS-0490, C001-TS-0494, C001-TS-0495, C001-TS-0496, C001-TS-0497, C001-TS-04507, C001-TS-04508, C001-TS-04509, C001-TS-04510]
components: [C001-COMP-011]
risk_refs: [C001-RISK-003]
estimate: L
report: { commit: 809491e, completed_at: 2026-12-01, notes: "Grep search core, ignore sources and filters; CI green on cb66691" }
---

# C001-T-060 — Grep tool: search core, ignore sources and filters

## Intent

Search file contents in-process with ripgrep's library crates (C001-ADR-006 item 3): ripgrep regex
syntax, exactly the three ignore sources of C001-IF-012 §8 with `require_git(false)`, hidden entries
searched and `.git` skipped, glob and type filters with an unknown type refused before searching,
case-insensitive and multi-line modes, the regex diagnostic for an invalid pattern, binary
detection, no memory maps, and no external `rg`.

- **Interfaces:** C001-IF-012 §8; C001-IF-013 (Grep input).
- **ADRs:** C001-ADR-006 items 3, 4 (parity note: `.gitignore` honoured outside git repositories).
- **Parity note (C001-REQ-0449 "Parity", recorded by C001-T-100 under Q-specrev-01):** `.gitignore` rules apply inside and outside a git repository, unlike ripgrep's default; the behaviour follows C001-REQ-0449 unchanged. C001-T-003 confirmed `require_git(false)` honours `.gitignore` outside a repository and `TypesBuilder` refuses an unknown type at build time, so neither `10-strategy.md` §5 fallback of C001-ADR-006 is needed (`docs/dependencies.md`, C001-ADR-006 section).
- **DoD:** C001-DOD-004, DOD-G-07.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/grep/search.rs` › walker, matcher, searcher | `grep-regex`, `grep-searcher`, `ignore` |
| add | `crates/oxigent-tools/tests/grep_core.rs` › tests | Every scenario |
| modify | `docs/parity-notes.md` › Grep section | `.gitignore` outside repositories |

## Preconditions

- C001-T-059 and C001-T-100 done.

## Step outline (no production code)

1. Build the walker with the three ignore sources and `require_git(false)` (C001-REQ-0449); skip `.git` by an entry filter. Test the `.gitignore` case in a temporary directory that no git repository encloses, asserting that precondition before the call (C001-TS-04510, critic CR-33).
2. Build the matcher with ripgrep syntax (C001-REQ-0438), `-i` (C001-REQ-0445) and multi-line with dot-all (C001-REQ-0446); return the regex diagnostic on error (C001-REQ-0450).
3. Apply the glob filter with override semantics (C001-REQ-0443) and the type filter from the default table (C001-REQ-0444); an unknown type gives ERR-TOOL-002 before any search (C001-REQ-0454).
4. Run in `spawn_blocking` with cancellation checks; memory maps never; no `rg` process (C001-REQ-0451).

## Verification

- `cargo test -p oxigent-tools --test grep_core`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-004)
- [ ] The parity note is recorded
- [ ] Progress reported
