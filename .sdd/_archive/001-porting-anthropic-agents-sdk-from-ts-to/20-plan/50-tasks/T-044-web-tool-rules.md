---
id: "C001-T-044"
title: "Web-tool permission rules and approval before any network request"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-043, C001-T-045]
implements: [C001-REQ-0602, C001-REQ-0603, C001-REQ-0604, C001-REQ-0605]
satisfies_ac: []
verified_by: [C001-TS-0603, C001-TS-0604, C001-TS-0605, C001-TS-0606, C001-TS-0607, C001-TS-0610, C001-TS-0611, C001-TS-0612, C001-TS-0613, C001-TS-0614]
components: [C001-COMP-005]
risk_refs: []
estimate: M
report: { commit: 73e1aec, completed_at: 2026-11-30, notes: "exact and wildcard domain rules on the WHATWG host, ask when nothing decides, deny without a callback, nothing fetched before approval; CI green" }
---

# C001-T-044 — Web-tool permission rules and approval before any network request

## Intent

Decide WebFetch and WebSearch calls under the user-initiated rule of the constitution: no request
before approval, ask when no user configuration decides, `domain:` rules matching the exact host
and wildcard rules matching subdomains. No built-in allow list exists.

- **Interfaces:** C001-IF-011 §3 (domain specifier).
- **Oracle:** C001-TS-0615 runs in C001-T-096.
- **Order inside C001-M-03 (ordering gap found by the test designer):** the web-rule scenarios expect the ask outcome to reach a registered callback ("the callback is asked") before any connection attempt; the callback is C001-T-045, so this task depends on it and follows it in the hand-off.
- **Scenarios run elsewhere:** C001-TS-0608 reads the project source of an untrusted folder and the second row of C001-TS-0609 the user settings file; both need the settings, trust and filter tasks C001-T-032 to C001-T-036, which come after this task, and run in the C001-T-119 extension of C001-TC-042 (`60-test-plan.md` §8, critic CR-19). This task checks the domain rules with rules in the options (C001-TS-0611 to C001-TS-0614).
- **Size:** M (10 scenarios).
- **DoD:** C001-DOD-006, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/web.rs` › domain matching | Exact and wildcard; host from the WHATWG parser of C001-T-062 once available, else `url` |
| add | `crates/oxigent-core/tests/web_rules.rs` › tests with a stub web tool | Approval before any connection attempt; C001-T-119 adds C001-TS-0608 and C001-TS-0609 |

## Preconditions

- C001-T-043 and C001-T-045 done.

## Step outline (no production code)

1. Match `domain:` specifiers on the exact host (C001-REQ-0604) and `*.` wildcards on subdomains (C001-REQ-0605).
2. With no user rule, mode or callback answer, ask (C001-REQ-0603); with nobody to ask, deny.
3. Assert with a stub web tool and a recording connector that no lookup or connection happens before approval (C001-REQ-0602).

## Verification

- `cargo test -p oxigent-core --test web_rules`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] Progress reported
