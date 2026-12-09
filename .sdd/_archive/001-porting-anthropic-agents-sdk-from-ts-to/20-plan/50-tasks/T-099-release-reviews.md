---
id: "C001-T-099"
title: "Release review records, CHANGELOG and parity notes"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-052, C001-T-091, C001-T-092, C001-T-095, C001-T-096, C001-T-097, C001-T-098, C001-T-107, C001-T-108, C001-T-112, C001-T-115, C001-T-117, C001-T-139, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144]
implements: [C001-REQ-0102, C001-REQ-0116, C001-REQ-0122, C001-REQ-0144, C001-REQ-0152, C001-REQ-0211, C001-REQ-0212, C001-REQ-0217, C001-REQ-0219, C001-REQ-0232, C001-REQ-0607, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-01003, C001-TS-01031, C001-TS-01042, C001-TS-01086, C001-TS-01099, C001-TS-02023, C001-TS-02025, C001-TS-1103]
components: [C001-COMP-001, C001-COMP-002, C001-COMP-009, C001-COMP-014, C001-COMP-015]
risk_refs: [C001-RISK-001, C001-RISK-003, C001-RISK-004, C001-RISK-005, C001-RISK-009, C001-RISK-018, C001-RISK-025, C001-RISK-028]
estimate: M
report: { commit: 00e9d0c, completed_at: 2026-12-09, notes: "review records for DOD-017, 021, 032, 033, 035, 036 in docs/reviews (independent review agents; DOD-032 fails -> D-066 open on C001-T-072); CHANGELOG and parity notes final; sdd trace 100 %" }
---

# C001-T-099 — Release review records, CHANGELOG and parity notes

## Intent

Produce the review-record evidence of the change and finish the user-facing records: logging and
diagnostic sites emit no secret (C001-DOD-017); no telemetry or update check (C001-DOD-021);
subprocesses only for the four allowed starts of C001-DOD-032 (the Bash tool, the key helper, on
Windows the session query, and the OS-version lookup, each through the process runner); extensible
enums and the error enum's traits (C001-DOD-033); the model table against Anthropic's pages within
the window of C001-DOD-035; prompts and descriptions written from scratch with versions
(C001-DOD-036); the CHANGELOG entry (DOD-G-05) and the parity notes (DOD-G-07). Each review is done
by a reviewer other than the implementer; independent AI review agents, each in a fresh context
with no part in the implementation, count as such reviewers, and P-01 sees the outcomes at the
implementation gate (Q-dodreview-01, 10-spec questions-log Round 57).

- **Outcome and follow-ups (2026-12-09; mailbox impl-0076, impl-0077, cnd-0065, cnd-0066):**
  the six review records are in `docs/reviews/` (70eb45b, 00e9d0c; reported in a10c4eb).
  - C001-DOD-032 failed: the OS-version lookup started a process outside the runner, defect D-066
    on C001-T-072. The spec revision of G2 2026-12-09 names the lookup as the fourth allowed start
    of C001-DOD-032 (`cmd /D /C ver` on Windows, `sw_vers -productVersion` on macOS, both through
    the runner). **Re-review:** once the D-066 follow-up of C001-T-072 is reported done, the
    C001-DOD-032 review runs again against the revised item and its record is updated; D-066
    closes on the C001-T-072 fix, its green `ci` run and the plan touch-up, and the re-review is
    evidence for the implementation gate (cnd-0065). This task keeps status `done`; the re-review
    commit names this task and D-066.
  - C001-DOD-017 passed with observations O1 (URL user info in ERR-CFG-016 and connection errors)
    and O2 (no key-helper key on the scrubber's list), fixed under C001-T-018 with the canary runs
    of C001-T-091 (Q-dod017obs-01); the record keeps its pass.

- **CLI session additions and D-052 (10-spec questions-log Rounds 48 to 51; C001-T-139 to
  C001-T-144):** the reviews cover them like every other site: the new diagnostic
  `session.transcript_unreadable` and the CLI's ERR-CLI-010 warning in the C001-DOD-017 list (they
  name a path and a reason, no secret); the public types `SessionSummary`, `Exchange` and
  `RecordedToolCall` declared `#[non_exhaustive]` in the C001-DOD-033 review; the CHANGELOG entry
  names `list_sessions`, `recent_exchanges`, `--list-sessions`, the resume display and the session
  line, and names as a change of standard error that line-based conversations whose session can
  be resumed now end with the session line, and that `-c` and `-r` runs at a terminal in the
  `text` format now show the resume display; standard output and the `json` and JSON-lines records
  are unchanged (`75-rollout.md`, "CLI session additions"; critic CR-96); the parity notes carry
  the CAP-09 row for C001-REQ-0931 to C001-REQ-0944 (Rust-specific, the session helpers of
  C001-DEC-005 narrowed by Q-sessionhelpers-01) and the outcome of D-052 when C001-T-139 ended
  with a cause outside the repository, with P-01's ruling on how CI treats it (Q-d052recur-01,
  20-plan questions-log Round 26).
- **DoD:** C001-DOD-017, C001-DOD-021, C001-DOD-032, C001-DOD-033, C001-DOD-035, C001-DOD-036, DOD-G-05, DOD-G-06, DOD-G-07.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `docs/reviews/` › one review record per DoD item | Reviewer, date, scope, findings, outcome |
| modify | `docs/reviews/C001-DOD-032.md` › re-review (D-066) | After the D-066 follow-up of C001-T-072: a new independent review against the revised C001-DOD-032 (four starts, the OS-version lookup through the runner on Windows and macOS); the record keeps the first outcome and adds the re-review's reviewer, date, commit reviewed and outcome |
| modify | `CHANGELOG.md` › first entry | SDK and CLI app, the session-reading functions and the CLI session additions included; a "Changed" item names the change of standard error since alpha.6: the session line at the end of line-based conversations and the resume display of `-c` and `-r` runs at a terminal in `text`, with standard output and the `json` and JSON-lines records unchanged (CR-96) |
| modify | `docs/parity-notes.md` › final form | Reference versions, every Parity note of the requirements, every `@oracle` outcome (C001-T-096, C001-T-107, C001-T-108), the final evaluation result (C001-T-111, C001-T-112), ADR parity items (Grep `.gitignore` per the parity note of C001-REQ-0449; the process-tree residual risks of architecture §6.1 "Host machine resources" (Job Object assignment by suspended start, no residual risk on that point, C001-T-003 outcome); JSON Schema look-around and backreference rejection per the parity note of C001-REQ-0326; WebFetch `<meta charset>` not read per the parity note of C001-REQ-0632; mintty behaviour of C001-T-083; the macOS `Unknown` case rule accepted by P-01 in Q-macoscase-01 (architecture §6.1 "User files outside the project", C001-RISK-018); the Windows inherited "ignore Ctrl+C" caveat of C001-ADR-011 rule 8 and C001-RISK-028; the own HTML converter of C001-ADR-012 that replaced htmd (C001-T-005)) |

## Preconditions

- The listed tasks done (C001-T-139 to C001-T-144 for the CLI session additions and D-052;
  C001-T-052 for the directory report file of C001-IF-012 §9 and its residual case in architecture §6.1; C001-T-115 and C001-T-117, which run C001-TS-02023, C001-TS-02025 and C001-TS-01099 of this task's `verified_by`, `60-test-plan.md` §11 item 46).

## Step outline (no production code)

1. List every logging and diagnostic site with a grep of the sink calls; review each for secret values.
2. Review the dependency graph for telemetry or update checks and the code for subprocess starts: the four starts of C001-DOD-032, each through the process runner. Re-run this review after the D-066 follow-up of C001-T-072 is done.
3. Review the public API of `oxigent` and `oxigent-protocol` (rustdoc JSON) for `#[non_exhaustive]` and error traits.
4. Check the model table against Anthropic's published pages at most 7 days before the `v0.1.0-alpha.7` tag, as C001-DOD-035 states; the C001-M-07 release procedure re-checks the review date at tagging (`75-rollout.md`).
5. Review prompt and description texts for copied text; confirm version identifiers.
6. Write the CHANGELOG entry and finish the parity notes; run `sdd trace 001` for DOD-G-06.

## Verification

- `node <sdd> trace 001` shows every requirement traced to a passing test
- Each review record in `docs/reviews/` names its reviewer and outcome

## Done when

- [ ] Review records exist for C001-DOD-017, 021, 032, 033, 035 and 036
- [ ] The C001-DOD-032 review is re-run after the D-066 follow-up of C001-T-072 and passes with the OS-version lookup as the fourth start through the runner
- [ ] CHANGELOG and parity notes are complete (DOD-G-05, DOD-G-07), the CLI session additions with their change of standard error (CR-96) and the CAP-09 parity row of C001-REQ-0931 to C001-REQ-0944 included
- [ ] Progress reported
