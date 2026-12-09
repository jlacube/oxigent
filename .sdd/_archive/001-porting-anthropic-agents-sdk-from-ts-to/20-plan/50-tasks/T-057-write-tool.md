---
id: "C001-T-057"
title: "Write tool and the prior-read rule"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-055]
implements: [C001-REQ-0414, C001-REQ-0415, C001-REQ-0416, C001-REQ-0417, C001-REQ-0418, C001-REQ-0419]
satisfies_ac: []
verified_by: [C001-TS-0430, C001-TS-0431, C001-TS-0432, C001-TS-0433, C001-TS-0434, C001-TS-0435, C001-TS-0436, C001-TS-0437, C001-TS-0438, C001-TS-0439, C001-TS-0440, C001-TS-0441, C001-TS-0442, C001-TS-0443, C001-TS-0444, C001-TS-0445, C001-TS-0446, C001-TS-0447, C001-TS-0448, C001-TS-0786]
components: [C001-COMP-011]
risk_refs: []
estimate: L
report: { commit: f8b01fe, completed_at: 2026-12-01, notes: "Write tool and the prior-read rule; macOS TS-0786 expectation fixed in ea1a997; CI green on cb66691" }
---

# C001-T-057 — Write tool and the prior-read rule

## Intent

Create or replace a whole file, creating missing parent directories, writing UTF-8, refusing to
write U+FFFD into a non-UTF-8 file, and requiring a prior read before overwriting by the rule the
model table selects (strict or relaxed).

- **Interfaces:** C001-IF-012 §5; C001-IF-013 (Write input); C001-IF-015 (prior-read rule per model).
- **Scenario from C001-T-038 (`60-test-plan.md` §8 rule 3, critic CR-12):** C001-TS-0786 checks the written file under a case variant of the working directory, so it runs here with the real Write tool (C001-TC-057).
- **DoD:** C001-DOD-004, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/write.rs` › Write tool | Definition, description, behaviour |
| modify | `crates/oxigent-tools/src/read_state.rs` › staleness check | Content hash and modification time |
| add | `crates/oxigent-tools/tests/write.rs` › tests | Every scenario |

## Preconditions

- C001-T-055 done.

## Step outline (no production code)

1. Write the whole file (C001-REQ-0414), creating parents (C001-REQ-0415), as UTF-8 (C001-REQ-0416).
2. Refuse U+FFFD into a file whose current content is not valid UTF-8 (C001-REQ-0417).
3. Apply the prior-read rule of the model in use (C001-REQ-0418, C001-REQ-0419) and update read state after writing.

## Verification

- `cargo test -p oxigent-tools --test write`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, C001-TS-0786 in its case-tagged blocks (C001-DOD-004, C001-DOD-007)
- [ ] Progress reported
