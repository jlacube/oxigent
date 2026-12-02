---
id: "C001-T-051"
title: "Bash tool: run, timeouts, exit-code classification and bounded output"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: blocked
depends_on: [C001-T-022, C001-T-039, C001-T-043, C001-T-049]
implements: [C001-REQ-0501, C001-REQ-0503, C001-REQ-0504, C001-REQ-0505, C001-REQ-0506, C001-REQ-0322, C001-REQ-0323]
satisfies_ac: []
verified_by: [C001-TS-0501, C001-TS-0502, C001-TS-0503, C001-TS-0504, C001-TS-0506, C001-TS-0507, C001-TS-0508, C001-TS-0510, C001-TS-0511, C001-TS-0512, C001-TS-03039, C001-TS-03040, C001-TS-03048, C001-TS-0765]
components: [C001-COMP-012]
risk_refs: []
estimate: L
report: { commit: c289ef9, completed_at: null, notes: "blocked: Spec defect D-010: the env row of C001-TS-0512 conflicts with C001-IF-011 §4.3 (env is not stripped); all other scenarios green in CI (991a0e5)" }
---

# C001-T-051 — Bash tool: run, timeouts, exit-code classification and bounded output

## Intent

Implement the Bash tool's core: run a command through the process runner and return its output and
exit code; apply the default timeout and a requested one up to the maximum; end a timed-out command
with an error result after its tree is gone; classify failing commands by the exit-code rule (using
the command model of C001-T-039); bound the output kept in the result and spill the rest into a
file capped at 64 MiB.

- **Interfaces:** C001-IF-012 §9; C001-IF-013 (Bash input); C001-IF-010 §7.
- **Oracle:** C001-TS-0509 runs in C001-T-096. `@slow` cases (C001-TS-0506, C001-TS-0508) run in the scheduled job.
- **Changed input through the callback (found in this pass; `60-test-plan.md` §8 rule 3):** C001-TS-0765 (from C001-T-045) asserts that the Bash tool ran the command a permission callback changed and returned its output; a stand-in cannot give that result, so it runs here with the real Bash tool and the callback of C001-T-045 (C001-M-03).
- **Spec revision of 2026-12-02 (defect D-010; Q-envexit-01, 10-spec questions-log Round 18):** for the exit-code rule of C001-REQ-0506 only, a leading `env` without options is stripped together with the `NAME=value` operands that follow it, after the stripping of C001-IF-011 §4.3 (C001-IF-012 §9 "`env` for the exit-code rule"); an `env` followed by an option keeps `env` as the command name. The permission analysis of C001-IF-011 §4.3 is unchanged. C001-TS-0512 gained the `env FOO=1 …` and `env FOO=1 BAR=2 …` rows and C001-TS-0511 the `env -u FOO diff …` row. The task resumes with that code change (step 4).
- **DoD:** C001-DOD-005, C001-DOD-003, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/bash/mod.rs` › Bash tool | Definition, input, run, result |
| add | `crates/oxigent-tools/src/bash/output.rs` › bounded output and spill | Head and tail kept, spill file with cap |
| modify | `crates/oxigent-tools/src/bash/mod.rs` › exit-code classification | `env` stripping for the exit-code rule only (C001-IF-012 §9, Q-envexit-01) |
| add | `crates/oxigent-tools/tests/bash_run.rs` › tests | Every scenario; C001-TS-0765 through the session with the mocked model client and a permission callback that answers allow with a changed input |

## Preconditions

- C001-T-022, C001-T-039, C001-T-043 and C001-T-049 done.
- `git` and `rg` on `PATH` on every `OS3` leg (C001-TC-050). The rows "rg zzz file.txt" and "git diff --exit-code" of C001-TS-0512 run them. A runner without them fails those rows against a correct implementation, so add the tool to the CI job rather than skipping the row (plan critic CR-24).

## Step outline (no production code)

1. Define the tool with the C001-IF-013 schema and its description text (written from scratch, versioned).
2. Run the command; merge output per C001-IF-012 §9; return exit code and output (C001-REQ-0501).
3. Apply timeouts with the tokio clock (C001-REQ-0503, C001-REQ-0504); on expiry stop the tree, then return the timeout error result (C001-REQ-0505).
4. Classify exit codes with the rule of C001-REQ-0506 on the command model: take the first subcommand after the stripping of C001-IF-011 §4.3, then strip a leading `env` that has no option and its `NAME=value` operands (C001-IF-012 §9); do this in the Bash tool's classification only, never in the permission analysis of C001-T-039.
5. Keep output within the bound and spill the rest (C001-REQ-0322) up to 64 MiB (C001-REQ-0323) into the spill directory of C001-T-054 (temporary directory until it lands).

## Verification

- `cargo test -p oxigent-tools --test bash_run`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash (C001-DOD-003, C001-DOD-005, C001-DOD-007)
- [ ] Progress reported
