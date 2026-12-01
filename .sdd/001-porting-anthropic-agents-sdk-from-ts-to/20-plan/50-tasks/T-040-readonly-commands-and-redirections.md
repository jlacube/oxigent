---
id: "C001-T-040"
title: "Read-only command set, network commands and redirection targets"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-038, C001-T-039]
implements: [C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736]
satisfies_ac: []
verified_by: [C001-TC-038]
components: [C001-COMP-005]
risk_refs: []
estimate: M
report: { commit: 99427d7, completed_at: 2026-11-30, notes: "read-only table with exclusions, network git forms kept out, redirection and tee file accesses; module-level TC-038; CI green" }
---

# C001-T-040 — Read-only command set, network commands and redirection targets

## Intent

Approve the built-in read-only commands of C001-IF-011 §5 without a prompt, apply its exclusions,
keep the network commands of §7 out of the set, and check redirection targets and `tee` arguments
as file accesses through the path checks of C001-T-038.

- **Interfaces:** C001-IF-011 §4.6, §5, §7.
- **Scenarios run elsewhere (ordering gap found by the test designer; `60-test-plan.md` §8):** C001-TS-0744 to C001-TS-0747 end in a permission outcome through a Bash call, which needs the permission engine of C001-T-043 and the callback of C001-T-045; both depend on this task. They run as written in C001-T-120 (permission scenarios, batch 2). This task owns the module-level part of C001-TC-038: the read-only, exclusion, network and redirection decision per example row.
- **DoD:** C001-DOD-007, C001-DOD-034 (feeds the published read-only list).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/bash/readonly.rs` › read-only set and exclusions | Data table from C001-IF-011 §5 |
| add | `crates/oxigent-core/src/permission/bash/redirect.rs` › redirection checks | Targets as reads or writes |
| add | `crates/oxigent-core/tests/bash_readonly.rs` › tests | Module level: decision per example row of C001-TC-038; C001-T-120 adds the scenarios as written, with the stub Bash tool, to the same file |

## Preconditions

- C001-T-038 and C001-T-039 done.

## Step outline (no production code)

1. Encode the read-only command table and its argument exclusions (C001-REQ-0733, C001-REQ-0734).
2. Encode the network command list and keep it out (C001-REQ-0735).
3. Treat output redirections and `tee` arguments as writes and input redirections as reads, checked by the path rules (C001-REQ-0736).

## Verification

- `cargo test -p oxigent-core --test bash_readonly`

## Done when

- [ ] The module-level part of C001-TC-038 passes on Linux, macOS and Windows; its scenarios count through C001-T-120 (C001-DOD-007)
- [ ] Progress reported
