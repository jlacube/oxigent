---
id: "C001-T-039"
title: "Bash analysis adapter and subcommand matching"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-004, C001-T-037, C001-T-100]
implements: [C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0731, C001-REQ-0732]
satisfies_ac: []
verified_by: [C001-TC-037, C001-TC-005]
components: [C001-COMP-005]
risk_refs: [C001-RISK-006, C001-RISK-012]
estimate: L
report: { commit: 7830ff7, completed_at: 2026-11-30, notes: "brush-parser adapter to the command model, wrapper and assignment stripping, specifier wildcards, subcommand matching; differential check against bash and no-panic proptests; CI green" }
---

# C001-T-039 — Bash analysis adapter and subcommand matching

## Intent

Turn the parser chosen by the C001-T-004 spike into the engine's own command model inside one
adapter module (C001-ADR-002), then match Bash rules on it: specifier wildcards, every subcommand
approved, deny and ask matching any subcommand, unparseable commands asking, fixed wrappers
stripped, leading assignments ignored for deny and ask and only safe ones allowed for allow.

- **Interfaces:** C001-IF-011 §4.1 to §4.5.
- **ADRs:** C001-ADR-002.
- **Adapter rule (C001-COMP-005, architecture §6.2 item (2); recorded by C001-T-100 under Q-specrev-01):** third-party parser types stay inside the Bash-analysis adapter. C001-T-004 adopted `brush-parser` 0.5.0 in bash mode (`ParserOptions { posix_mode: false, sh_mode: false, .. }`); every C001-IF-011 §4.1 construct passed, so the `tree-sitter-bash` fallback is not needed (`docs/dependencies.md` "C001-ADR-002 spike"). The 16 spike tests in `crates/oxigent-core/src/permission/bash/spike_tests.rs` stay as the adapter's regression suite; words inside substitutions are parsed with `brush_parser::word::parse` and substitution bodies again with the program parser, as the spike walker does.
- **Scenarios run elsewhere (ordering gap found by the test designer; `60-test-plan.md` §8):** the Bash-rule scenarios end in a permission outcome through a Bash call, which needs the permission engine of C001-T-043 and the callback of C001-T-045; both depend on this task. C001-TS-0735 and C001-TS-0740 to C001-TS-0743 (C001-TC-037) and C001-TS-0736 to C001-TS-0739 (the C001-TC-005 extension, from C001-T-004) therefore run as written in C001-T-120 (permission scenarios, batch 2), with the stub Bash tool. This task owns the module-level parts of C001-TC-037 and of the C001-TC-005 extension: the subcommand list, the wrapper and assignment handling and the specifier match per example row, the differential test and the property test.
- **DoD:** C001-DOD-007, C001-DOD-024 (no panic on any command text).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/bash/adapter.rs` › parser adapter | Only module that names parser types |
| add | `crates/oxigent-core/src/permission/bash/model.rs` › command model | Simple commands, assignments, words as written, redirections, nesting |
| add | `crates/oxigent-core/src/permission/bash/matcher.rs` › rule matching | §4.2 to §4.5 |
| add | `crates/oxigent-core/tests/bash_rules.rs` › tests, differential and property tests | Module level: subcommands and match result per example row of C001-TC-037 and of the C001-TC-005 extension; differential check against `bash -c 'printf "%s\n" …'` on CI runners; C001-T-120 adds the scenarios as written, with the stub Bash tool, to the same file |

## Preconditions

- C001-T-004 (adopt decision), C001-T-037 and C001-T-100 done.

## Step outline (no production code)

1. Map the parse tree to the command model; any parse error yields "unparseable" (C001-REQ-0729).
2. List every simple command at any depth (C001-REQ-0727, C001-REQ-0728).
3. Strip the fixed wrappers of §4.3 and leading assignments; allow matching accepts only the safe-variable list of §4.5 (C001-REQ-0730 to C001-REQ-0732).
4. Match specifiers with the wildcard rules of §4.4 (C001-REQ-0726).
5. Differential test on generated commands and a proptest that no input panics.

## Verification

- `cargo test -p oxigent-core permission::bash`
- `cargo test -p oxigent-core --test bash_rules`

## Done when

- [ ] The module-level parts of C001-TC-037 and of the C001-TC-005 extension pass on Linux, macOS and Windows; their scenarios count through C001-T-120 (C001-DOD-007)
- [ ] No parser type appears outside the adapter module
- [ ] Progress reported
