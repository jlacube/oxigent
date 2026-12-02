---
id: "C001-T-066"
title: "Built-in tool set: default and explicit selection, classification and versioned descriptions"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-043, C001-T-051, C001-T-053, C001-T-054, C001-T-056, C001-T-058, C001-T-061, C001-T-064, C001-T-065, C001-T-123]
implements: [C001-REQ-0312, C001-REQ-0313, C001-REQ-0314, C001-REQ-0316, C001-REQ-0317, C001-REQ-0319, C001-REQ-0452]
satisfies_ac: []
verified_by: [C001-TS-03025, C001-TS-03026, C001-TS-03027, C001-TS-03029, C001-TS-03030, C001-TS-03031, C001-TS-03034, C001-TS-0498, C001-TS-01036]
components: [C001-COMP-004, C001-COMP-011, C001-COMP-012, C001-COMP-013, C001-COMP-014]
risk_refs: []
estimate: M
report: { commit: 2836fa8, completed_at: 2026-12-01, notes: "Default and explicit built-in selection, reference order, deny filter, versioned descriptions; test fix 102ebb5; CI green on 102ebb5" }
---

# C001-T-066 — Built-in tool set

## Intent

Offer the slice's eight built-in tools by default under the reference names, apply an explicit tool
selection and reject unknown names in it, answer calls to unavailable tools, classify each built-in
as read-only or mutating, offer Glob and Grep on every platform, and give every tool description a
version identifier (texts written from scratch, C001-CON-07).

- **Interfaces:** C001-IF-012 §1; C001-IF-013; C001-IF-001 §7.
- **Oracle:** C001-TS-03035 runs in C001-T-096.
- **Scenario from C001-T-019 (`60-test-plan.md` §8, critic CR-12):** C001-TS-01036 checks the init message of a one-shot query with the default tool set and the custom tool "echo", so it runs here (C001-TC-067).
- **WebFetch complete:** the set depends on C001-T-123 as well as C001-T-064, so the WebFetch tool it offers has the body cap, the decoding and the content-coding check.
- **Spec revision of 2026-12-02:** the deny filter after built-in registration and the init tool list are ratified as built (Q-ratifycode-01, C001-REQ-0717, C001-IF-012 §1); C001-TS-0725, which gained the init-message step, runs in C001-T-131. The task stays done.
- **DoD:** C001-DOD-001, C001-DOD-003, C001-DOD-004, C001-DOD-036 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/start.rs` › built-in registration and selection | Wires `oxigent-tools` into the facade: every built-in registered in the reference order, then custom tools, then the bare-deny filter; the init message lists the offered tools (as built, `2836fa8`; ratified by Q-ratifycode-01) |
| add | `crates/oxigent-tools/src/descriptions/*.txt` › versioned description texts | One file per tool whose first line is a `version:` header |
| add | `crates/oxigent/tests/tool_set.rs` › tests | Every scenario except C001-TS-03034; IF-013 schemas compiled once; C001-TS-01036 with the mocked model client |
| add | `crates/oxigent-tools/tests/tool_classes.rs` › tests | C001-TS-03034 through the dispatcher |

## Preconditions

- The listed built-in tool tasks, C001-T-123 and C001-T-043 done. C001-T-052 and C001-T-122 are not needed by the set.

## Step outline (no production code)

1. Register the eight built-ins by default (C001-REQ-0312) with reference names (C001-REQ-0317).
2. Apply an explicit selection (C001-REQ-0313); reject unknown names at options validation (C001-REQ-0314).
3. Answer calls to tools not offered with the error result of C001-REQ-0316.
4. Encode the read-only classification of C001-REQ-0319 used by the scheduler.
5. Offer Glob and Grep on Linux, macOS and Windows (C001-REQ-0452).
6. Version each description text and expose the versions for the evaluation report.

## Verification

- `cargo test -p oxigent --test tool_set`
- `cargo test -p oxigent-tools --test tool_classes`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-003, C001-DOD-004)
- [ ] Every description carries a version identifier
- [ ] Progress reported
