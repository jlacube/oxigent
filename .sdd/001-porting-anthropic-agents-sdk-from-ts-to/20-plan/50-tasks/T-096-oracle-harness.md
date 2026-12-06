---
id: "C001-T-096"
title: "Opt-in Claude Code oracle harness, workflow and the Grep golden run"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: in-progress
depends_on: [C001-T-066, C001-T-076, C001-T-088]
implements: [C001-REQ-0107]
satisfies_ac: []
verified_by: [C001-TS-01015, C001-TC-099]
components: [C001-COMP-015, C001-COMP-014]
risk_refs: [C001-RISK-003, C001-RISK-007, C001-RISK-015]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-096 — Opt-in Claude Code oracle harness, workflow and the Grep golden run

## Intent

Build the opt-in differential harness of C001-DEC-003: run an `@oracle` scenario through the SDK or
the `oxigent` binary and through Claude Code CLI 2.1.332 with the same model, a real API key and the
same fixture repository; record the outcome as a match or as a parity note. The harness never runs
in the default CI and no crate depends on the Claude Code CLI (C001-CON-01). This task builds the
harness, the workflow, the Grep golden comparison and the first driver (C001-TS-01015) as its
self-test; the other 16 drivers are C001-T-107 and C001-T-108.

- **Scenarios:** C001-TS-01015 here; C001-T-107 (CAP-01 to CAP-04) and C001-T-108 (CAP-05 to CAP-11) extend C001-TC-099.
- **Spend ceiling (SW-C-02; Q-oraclebudget-01, Q-oracleceiling-01, 20-plan questions-log Round 17):**
  both sides bill the API key. Before each dispatch the runner estimates the dispatch's cost from
  the pinned model's prices in the model table and the driver's expected token counts. It
  dispatches only while the recorded spend plus the estimate stays within one shared ceiling of
  $80 for all C001-M-07 real-API runs: this task, C001-T-107, C001-T-108 and the evaluation runs of
  C001-T-097 and C001-T-109 to C001-T-112. After each dispatch it adds the cost both sides report
  to a spend ledger kept in the repository (`oracle/spend-ledger.md`), which the `eval` runner
  shares. When the ceiling stops a run, the runner writes a partial report: the outcomes so far,
  the scenarios not run and the spend. The ceiling is the trigger of C001-RISK-015.
- **Oracle side isolated and pinned (SW-C-03):** each run gives Claude Code an empty configuration
  directory and a temporary home, with auto-update off, so the operator's settings, memory and
  plugins never reach a run. The runner stops before the first dispatch unless `claude --version`
  prints 2.1.332, and records the printed version and the setting names it used in the report.
- **Driver format (SW-C-04, SW-C-06, SW-C-09):** besides the fixture repository, the two invocations
  and the observable outcome, a driver names:
  - the tool call the scenario needs. The runner checks each side's transcript for it and retries a
    side up to 2 times when it is missing. When it is still missing, the outcome is "precondition
    not reached", neither a match nor a defect, and it goes to the parity notes with the
    transcripts;
  - the environment variables to remove on both sides (for example `ANTHROPIC_API_KEY` and
    `ANTHROPIC_AUTH_TOKEN` for a key-helper scenario);
  - an optional per-side setup hook run on the fresh copy before the invocation, which also checks
    what it set (for example modification times);
  - whether the gateway forwards or answers with a canned response;
  - the expected token counts of one dispatch per side, input and output (plan critic CR-81), which
    the cost estimate uses. A new driver is seeded with the stated default of 100 000 input and
    8 000 output tokens per side, a deliberately high figure so that the estimate errs towards
    stopping. After the driver's first dispatch, the runner replaces the field with the counts that
    run measured (the larger side's input and output tokens from the usage both sides report) and
    records the change in the report.
- **Forwarding recording gateway and approval probe (SW-C-05, SW-C-06):** each side reaches the
  real API through a local gateway that forwards and records every request and response. Header
  names are recorded; header values are redacted, and a credential header is recorded as a short
  fingerprint, so a driver can tell which credential a side sent without the secret entering a
  file (C001-NFR-003). A canned-response mode answers without forwarding, for a driver that runs
  with a dummy key. The approval probe records each permission request: on the oracle side through
  Claude Code's permission-prompt tool hook, an MCP tool that logs the request and answers as the
  driver says; on the SDK side through the permission callback.
- **Grep golden run (SW-C-11):** the `rg` command line is stated in `oracle/grep_golden/` per Grep
  mode (flags, glob and type options, the `--hidden` and ignore settings that match C001-ADR-006).
  The `rg` version is pinned and recorded. Paths are normalised (separator `/`, relative to the tree
  root), the outputs are compared as sorted sets, and every masked difference is listed in the
  parity note.
- **Line endings (SW-C-17):** `.gitattributes` sets `oracle/** text eol=lf` and `eval/** text eol=lf`.
  Lines after them mark every non-text fixture `binary`, so the LF rule never rewrites it (plan
  critic CR-77): `eval/**/*.bundle binary` and `oracle/**/*.bundle binary` for the git bundles of
  C001-T-109 and C001-T-110 (ev08, ev19), and one `binary` line per other non-text fixture type
  that `oracle/` or `eval/` holds (for example images or archives). Expected hashes are computed
  from the fresh copy of each run, never stored from a checkout. The report names the operator
  platform.
- **Size:** L (was M). The gateway, the approval probe, the spend ledger with the ceiling and the
  isolated oracle setup are more than one day of work on top of the runner (`40-work-breakdown.md`).
- **DoD:** C001-DOD-013 (started), DOD-G-07.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `oracle/` › harness runner, fixture-repository copy, outcome comparison, report writer | Outside the published crates; reads `ANTHROPIC_API_KEY` and the Claude Code path; per run an empty Claude Code configuration directory, a temporary home and auto-update off; stops unless `claude --version` prints 2.1.332 and records it (SW-C-03); transcript check, 2 retries and the "precondition not reached" outcome (SW-C-04) |
| add | `oracle/budget` › cost estimate, ceiling check and partial report | Estimate before each dispatch; stop at the shared $80 ceiling; partial report (SW-C-02) |
| add | `oracle/spend-ledger.md` › recorded spend of all C001-M-07 real-API runs | One line per dispatch: date, runner, scenario, side, cost; read by the `oracle` and `eval` runners |
| add | `oracle/gateway` › forwarding recording gateway | Forwards and records requests and responses; header values redacted, credential headers as fingerprints; canned-response mode (SW-C-05, SW-C-06) |
| add | `oracle/approval_probe` › approval probe | MCP permission-prompt tool on the oracle side, permission callback on the SDK side; each request logged and answered as the driver says (SW-C-05) |
| add | `oracle/drivers/` › driver format and the driver of C001-TS-01015 | One driver per scenario; fields of the driver-format note above, the expected token counts included (seeded default, replaced after the first dispatch; CR-81) |
| add | `oracle/grep_golden/` › golden comparison of the three Grep modes against `rg` on `search-tree` | C001-ADR-006 tests; stated `rg` command lines, pinned `rg` version, normalised paths, sorted-set comparison, masked differences listed (SW-C-11) |
| add | `.gitattributes` › LF rule and binary fixtures | `oracle/** text eol=lf`, `eval/** text eol=lf` (SW-C-17), then `eval/**/*.bundle binary`, `oracle/**/*.bundle binary` and a `binary` line for every other non-text fixture type under `oracle/` or `eval/` (CR-77) |
| add | `.github/workflows/oracle.yml` › manual dispatch job with secrets | Never on pull requests |
| modify | `docs/parity-notes.md` › outcome per `@oracle` scenario | Match, parity note or "precondition not reached", with the Claude Code version and the operator platform |

## Preconditions

- C001-T-066, C001-T-076 and C001-T-088 done; an API key and Claude Code CLI 2.1.332 available to the operator (P-01 or a delegate).

## Step outline (no production code)

1. Define the driver format: fixture repository, the two invocations, the observable outcome named by the scenario, the needed tool call, the environment removals, the optional setup hook, the gateway mode and the expected token counts per side (default 100 000 input and 8 000 output tokens until the first dispatch measures them; CR-81).
2. Build the gateway and the approval probe; check on a dummy key that no header value and no key reaches a recorded file.
3. Build the runner: isolated oracle setup and version check; copy the fixture repository per side; cost estimate from the driver's expected token counts and ceiling check before each dispatch; after a driver's first dispatch, write the measured token counts into its expected-token field; run both sides with the pinned model through the gateway; check each transcript for the needed call and retry up to 2 times; compare outcomes; write match, difference or "precondition not reached" with evidence; add the spend to the ledger; write a partial report when the ceiling stops the run.
4. Write the driver of C001-TS-01015 and run it end to end.
5. Add the Grep golden comparison against the pinned `rg`.
6. Add `.gitattributes` and record the outcomes in the parity notes.

## Verification

- Manual dispatch of the `oracle` workflow, or `oracle/run.sh C001-TS-01015` and `oracle/run.sh --grep-golden` on an operator machine
- A dry run with the ledger set just below $80 stops before the dispatch and writes the partial report

## Done when

- [ ] C001-TS-01015 and the Grep golden run have recorded outcomes in `docs/parity-notes.md`, with the Claude Code version 2.1.332 and the operator platform
- [ ] The driver format is documented for C001-T-107 and C001-T-108, with the expected-token field, its stated default and the rule that the first dispatch replaces it with the measured counts; the driver of C001-TS-01015 holds its measured counts after its first run (CR-81)
- [ ] `.gitattributes` marks the git bundles and every other non-text fixture under `oracle/` and `eval/` `binary` (CR-77)
- [ ] The spend ledger holds every dispatch of this task, and the ceiling check stops a dispatch that would pass $80
- [ ] No recorded file holds a header value or a key (gateway check on a dummy key)
- [ ] No published crate depends on the Claude Code CLI
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
