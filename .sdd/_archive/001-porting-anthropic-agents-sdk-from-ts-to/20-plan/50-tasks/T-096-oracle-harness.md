---
id: "C001-T-096"
title: "Opt-in Claude Code oracle harness, workflow and the Grep golden run"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-066, C001-T-076, C001-T-088]
implements: [C001-REQ-0107]
satisfies_ac: []
verified_by: [C001-TS-01015, C001-TC-099]
components: [C001-COMP-015, C001-COMP-014]
risk_refs: [C001-RISK-003, C001-RISK-007, C001-RISK-015]
estimate: L
report: { commit: 186506c, completed_at: 2026-12-08, notes: "commits edd6dfe 5edbe6c 45c76b2 d8b7e3f e96e203 186506c; outcomes in docs/parity-notes.md: TS-01015 parity note (oracle run 47821321013, Claude Code 2.1.332, Linux x86_64, max_tokens 16 and no thinking on both sides) and the Grep golden run match (47807710256); driver capped at 16 with required stop reason max_tokens and measured counts; ledger total $0.0094; done run: the first ci run after 186506c with every leg green, run R ci 47906816674 / 1 on 7c09efd; no commit of this task during T-139's counted runs" }
---

# C001-T-096 — Opt-in Claude Code oracle harness, workflow and the Grep golden run

## Intent

Build the opt-in differential harness of C001-DEC-003: run an `@oracle` scenario through the SDK or
the `oxigent` binary and through Claude Code CLI 2.1.332 with the same model, a real API key and the
same fixture repository; record the outcome as a match or as a parity note. The harness never runs
in the default CI and no crate depends on the Claude Code CLI (C001-CON-01). This task builds the
harness, the workflow, the Grep golden comparison and the first driver (C001-TS-01015) as its
self-test; the other 16 drivers are C001-T-107 and C001-T-108.

- **State on 2026-12-07 (critic CR-90):** the task is in progress. Commit edd6dfe built:
  - the runner (`oracle/runner.py`, `oracle/run.sh`): fresh fixture copies per side and attempt,
    the isolated oracle side and its version check, the tool-call check with 2 retries and
    "precondition not reached", the outcome comparison, the reports, the replacement of seeded
    expected tokens after a first dispatch, and the `blocked_by` field that keeps a driver from
    dispatching;
  - the cost estimate, the $80 ceiling and the partial report (`oracle/budget.py`) with the spend
    ledger (`oracle/spend-ledger.md`);
  - the gateway (`oracle/gateway.py`) in its forwarding and canned-response modes, with redacted
    header values and credential fingerprints;
  - the approval probe (`oracle/approval_probe.py`) and the SDK side (`oracle/sdk_side.rs`, an
    example of `oxigent-it`);
  - the Grep golden comparison (`oracle/grep_golden/`), the dummy-key and ceiling checks
    (`oracle/tests/test_oracle.py`), the driver format (`oracle/README.md`), `.gitattributes` and
    `.github/workflows/oracle.yml`;
  - the driver of C001-TS-01015, which holds `"blocked_by": "D-054"` and an oracle-only
    `oracle_env` entry `CLAUDE_CODE_MAX_OUTPUT_TOKENS` set to `"16"`.

  What remains is the D-054 work and the operator runs:
  - the gateway's rewrite mode: the `max_tokens` cap and the `thinking` removal, with their record;
  - the two driver fields, the `max_tokens` cap and the required stop reason, documented in
    `oracle/README.md`;
  - the runner checks of the rewrite mode, the harness-failure stop and the bound precondition
    (below), and the stub-upstream check of step 2;
  - the driver of C001-TS-01015: it sets the cap 16 and the required stop reason `max_tokens`, and
    loses `blocked_by` and the `oracle_env` entry `CLAUDE_CODE_MAX_OUTPUT_TOKENS`, so the two sides
    are set up the same way and differ only by the gateway's rewrite, which applies to both;
  - the operator runs of C001-TS-01015 and the Grep golden comparison, the measured token counts
    in the driver, and the outcomes in `docs/parity-notes.md`.

  The Targets mark what edd6dfe built "modify". Commit 5edbe6c then built the D-054 work of the
  list above (the rewrite mode, the two driver fields, the runner checks and their stub-upstream
  self-tests, and the driver of C001-TS-01015 with the cap 16, without `blocked_by` and without
  `CLAUDE_CODE_MAX_OUTPUT_TOKENS`); its Done-when items are checked against the operator run.
  What remains is the operator runs by the CI route below. This task needs the real API, not the
  Windows test step, so it does not wait for C001-T-139 or the session tasks: its operator runs
  and the commits that record them may come before or after C001-T-140 to C001-T-144 and
  C001-T-139 (`handoff.md`, rule "Defects D-052, D-053 and D-054"). None of its commits lands
  on the branch while the counted runs of C001-T-139 step 4 are under way, because any commit
  there restarts that count (C001-T-139, "Counted runs"). Its `done` report names, by run ID, the
  first `ci` run after its last commit in which every leg is green (every blocking leg while D-052
  is open, not the job `test-windows-cli`; `handoff.md`, rule "D-052 recurrence and the Windows CLI
  job", point 4); since no `ci` run has every leg green before C001-T-142 lands (`handoff.md`, rule
  "D-055 order and evidence"), the task is reported `done` no earlier than that (critic CR-101).
- **Oracle route (Q-oracleroute-01, 20-plan questions-log Round 24, "CI route"):** the operator
  runs go through `.github/workflows/oracle.yml` on GitHub Actions; the API key never enters a
  session. The workflow as built (edd6dfe) already installs the pinned versions: Claude Code
  2.1.332 (`npm install -g @anthropic-ai/claude-code@2.1.332`, then `claude --version`) and `rg`
  14.1.1 (the release archive of that version, then `rg --version`), from its `CLAUDE_CODE_VERSION`
  and `RG_VERSION` values, so no workflow step is added. It reads the key from the repository
  secret `ANTHROPIC_API_KEY` in its "Run" step only. In this order:
  1. P-01 adds the repository secret `ANTHROPIC_API_KEY` (GitHub repository settings, "Secrets and
     variables", "Actions"). It can be done before, during or after step 2.
  2. The implementer opens a pull request against `main` from a new branch cut from `main` that
     carries only `.github/workflows/oracle.yml`, byte-identical to the file on the milestone
     branch. It is reviewed and merged like every pull request. A `workflow_dispatch` workflow can
     be dispatched only once its file is on the default branch; this pull request is not a commit
     on the milestone branch, so it does not touch the counted runs of C001-T-139.
  3. The implementer dispatches the workflow with the milestone branch as its ref (for example
     `gh workflow run oracle.yml --ref <milestone branch> -f args=…`), so the run checks out the
     harness, the drivers and the code of that branch: first `--grep-golden` (no key needed, so it
     may run before step 1), then `C001-TS-01015` once the secret exists. The runner keeps its own
     checks: the version check, the cost estimate against the $80 ceiling, the forwarding checks
     and the precondition.
  4. The implementer downloads the `oracle-run` artifact and commits, under this task's ID, the
     ledger lines to `oracle/spend-ledger.md`, the measured token counts in the driver and the
     outcomes in `docs/parity-notes.md`, with the Claude Code version and the operator platform
     (the GitHub-hosted `ubuntu-latest` runner).

  The route changes nothing in what the driver tests.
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
  - an optional `max_tokens` cap: a positive number, or none (the default). With a cap, the gateway
    runs in its rewrite mode for both sides of that driver (below). The driver of C001-TS-01015
    sets 16 (D-054) through this field, never through an environment variable of one side: it
    drops the oracle-only `oracle_env` entry `CLAUDE_CODE_MAX_OUTPUT_TOKENS` and its `blocked_by`
    field (critic CR-93);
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
  with a dummy key.
- **Gateway rewrite mode (D-054; 10-spec questions-log Round 49, Q-d054-01, "Gateway caps it"):**
  C001-TS-01015's Given now says that the recording gateway sets `max_tokens` to 16 in every model
  request of both sides before it forwards it. No SDK option or CLI flag sets `max_tokens` (the SDK
  always sends the model table's `max_output_tokens`), so the cap lives in the gateway, not in
  either side. In forwarding mode with a driver's cap, the gateway replaces the `max_tokens` value
  of every `POST /v1/messages` body it receives from either side with the cap before it forwards
  the request; a body whose `max_tokens` is below the cap is rewritten too, so both sides send the
  same value. It leaves every other field and every other endpoint unchanged and records, per
  request, the value it received and the value it forwarded. The runner checks after each side's
  run that every recorded model request of that side was forwarded with the cap. The cap does not
  apply in canned-response mode. The conductor closes D-054 when the driver of C001-TS-01015 has
  run with the cap and its outcome is recorded.
- **Harness failure (critic CR-93):** the rewrite is the harness's own code, so a model request
  forwarded without the cap, or forwarded with a `thinking` field, is a harness failure, not a
  property of either runtime. The runner stops the run at once and records no outcome for it: no
  match, no parity note and no "precondition not reached". The fault is fixed in the gateway or
  the runner, and the driver runs again. A run that stopped this way does not close D-054.
- **Thinking removed in the rewrite mode (critic CR-130; 10-spec questions-log Round 52,
  Q-d054-02, "Gateway drops thinking"):** a thinking budget is at least 1024 tokens, so a request
  that kept a `thinking` parameter with `max_tokens` 16 would be rejected by the API, and the side
  would end with an API error instead of stop reason `max_tokens`. In the same mode, the gateway
  therefore also removes the top-level `thinking` field from every `POST /v1/messages` body of
  both sides before it forwards it, whatever its type (`enabled`, `adaptive` or `disabled`), and
  records per request whether the received body held one. A body without the field is forwarded
  without it. The runner checks after each side's run that every recorded model request of that
  side was forwarded without `thinking`, as for the cap; a miss is a harness failure (above).
- **Precondition of C001-TS-01015 (note under the scenario; SW-C-04 driver rule; critic CR-93):**
  once the forwarding checks pass, the runner looks, on each side, at the prompt request: the
  recorded model request whose last user message is the scenario's prompt ("Write a 500-word essay
  about rivers"; the last such request when the side retried it). Other model requests of the side
  do not count. The response to the prompt request must have stop reason `max_tokens`. When it
  has not (for example an HTTP 400 or a response that ended for another reason), or when a side
  recorded no prompt request, the outcome is "precondition not reached" with the gateway record
  of that side, never a match and never a parity note. The driver format gains an optional field
  that names the stop reason the prompt request of a side must reach, set to `max_tokens` by the
  driver of C001-TS-01015.
- **Approval probe (SW-C-05):** the approval probe records each permission request: on the oracle side through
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
  The rewrite mode of D-054 is one body rewrite in the gateway, one driver field and one runner
  check; with the thinking removal and the stop-reason precondition of Q-d054-02 it is two
  rewrites, two driver fields and three runner checks; it keeps L.
- **DoD:** C001-DOD-013 (started), DOD-G-07.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `oracle/runner.py`, `oracle/run.sh` › harness runner, fixture-repository copy, outcome comparison, report writer | Built in edd6dfe, kept: outside the published crates; reads `ANTHROPIC_API_KEY` and the Claude Code path; per run an empty Claude Code configuration directory, a temporary home and auto-update off; stops unless `claude --version` prints 2.1.332 and records it (SW-C-03); transcript check, 2 retries and the "precondition not reached" outcome (SW-C-04). Changed by the runner-checks row below |
| modify | `oracle/budget.py` › cost estimate, ceiling check and partial report | Built in edd6dfe, kept: estimate before each dispatch; stop at the shared $80 ceiling; partial report (SW-C-02) |
| modify | `oracle/spend-ledger.md` › recorded spend of all C001-M-07 real-API runs | Built in edd6dfe: one line per dispatch (date, runner, scenario, side, cost), read by the `oracle` and `eval` runners; gains the lines of this task's dispatches |
| modify | `oracle/gateway.py` › forwarding recording gateway | Built in edd6dfe: forwards and records requests and responses; header values redacted, credential headers as fingerprints; canned-response mode (SW-C-05, SW-C-06). Adds the rewrite mode that sets `max_tokens` of every `POST /v1/messages` body of both sides to the driver's cap and removes its `thinking` field before forwarding, recording the received and the forwarded `max_tokens` and whether a `thinking` field was removed (D-054, Q-d054-02) |
| modify | `oracle/approval_probe.py`, `oracle/sdk_side.rs` › approval probe | Built in edd6dfe, kept: MCP permission-prompt tool on the oracle side, permission callback on the SDK side; each request logged and answered as the driver says (SW-C-05) |
| modify | `oracle/README.md` and `oracle/drivers/C001-TS-01015.json` › driver format and the driver of C001-TS-01015 | Built in edd6dfe: one driver per scenario with the fields of the driver-format note above and the expected token counts (seeded default, replaced after the first dispatch; CR-81). Adds the optional `max_tokens` cap and the optional required stop reason of the prompt request to the format. The driver of C001-TS-01015 sets the cap 16 (D-054) and the required stop reason `max_tokens` (CR-130), and drops `blocked_by` and the `oracle_env` entry `CLAUDE_CODE_MAX_OUTPUT_TOKENS` (CR-93) |
| modify | `oracle/runner.py` › runner checks after each side | Every model request forwarded with the cap and without `thinking`, else a harness failure that stops the run with no outcome recorded (CR-93); then the response to each side's prompt request (the request whose last user message is the scenario's prompt) with the driver's required stop reason, else "precondition not reached" with the gateway record (CR-130, CR-93) |
| modify | `oracle/grep_golden/` › golden comparison of the three Grep modes against `rg` on `search-tree` | Built in edd6dfe, kept: C001-ADR-006 tests; stated `rg` command lines, pinned `rg` version, normalised paths, sorted-set comparison, masked differences listed (SW-C-11); the operator run records its outcome |
| modify | `.gitattributes` › LF rule and binary fixtures | Built in edd6dfe, kept: `oracle/** text eol=lf`, `eval/** text eol=lf` (SW-C-17), then `eval/**/*.bundle binary`, `oracle/**/*.bundle binary` and a `binary` line for every other non-text fixture type under `oracle/` or `eval/` (CR-77) |
| modify | `.github/workflows/oracle.yml` › manual dispatch job with secrets | Built in edd6dfe, kept: never on pull requests |
| modify | `docs/parity-notes.md` › outcome per `@oracle` scenario | Match, parity note or "precondition not reached", with the Claude Code version and the operator platform |

## Preconditions

- C001-T-066, C001-T-076 and C001-T-088 done.
- For the real-API run of step 4: the repository secret `ANTHROPIC_API_KEY` set by P-01, and `oracle.yml` on `main` (Intent, "Oracle route"; Q-oracleroute-01). The workflow installs Claude Code CLI 2.1.332 and `rg` 14.1.1 itself.

## Step outline (no production code)

Steps 1 to 3 and 5 to 6 are built as far as the state note says (edd6dfe); each step below does
what remains of it.

1. Add to the driver format (`oracle/README.md`) the optional `max_tokens` cap (D-054) and the optional required stop reason of the prompt request (CR-130, CR-93); the fields built in edd6dfe stay (fixture repository, the two invocations, the observable outcome, the needed tool call, the environment removals, the setup hook, the gateway mode, the expected token counts per side with their default of 100 000 input and 8 000 output tokens; CR-81).
2. Add the rewrite mode to the gateway; the dummy-key check of edd6dfe stays. Check the rewrite mode without the real API: with the gateway forwarding to a local stub upstream, a request whose body holds `max_tokens` 32000 and one that holds 8 reach the stub with 16, a request whose body holds `thinking` of type `enabled` with a budget of 1024 and one with type `adaptive` reach it without `thinking`, every other body field unchanged, and the record holds the received and forwarded values; a `count_tokens` request and a request in canned-response mode are not rewritten. Check the runner rules on the stub: a recorded model request forwarded without the cap or with `thinking` (a test fault injected in the gateway) stops the run with no outcome recorded; a side whose stub answers the prompt request with HTTP 400, or with a stop reason other than `max_tokens`, gives "precondition not reached" even when another request of that side ends in `max_tokens`.
3. Add the runner checks after each side to `oracle/runner.py` in this order: the forwarding checks (harness failure on a miss), then the prompt request's stop reason ("precondition not reached" on a miss), then the outcome comparison. The rest of the runner is built.
4. Change the driver of C001-TS-01015: set the cap 16 and the required stop reason `max_tokens`, and remove `blocked_by` and the `oracle_env` entry `CLAUDE_CODE_MAX_OUTPUT_TOKENS`. Run it end to end; the forwarding checks pass on both sides, then the prompt request of each side has a `max_tokens` response, before the outcomes are compared; otherwise the outcome is "precondition not reached". A harness failure is fixed and the driver runs again before any outcome is recorded.
5. Run the Grep golden comparison (built) against the pinned `rg` in a dispatched run of the `oracle` workflow (Intent, "Oracle route").
6. Record the outcomes in the parity notes (`.gitattributes` is built).

## Verification

- Manual dispatch of the `oracle` workflow on the milestone branch with `--grep-golden` and with `C001-TS-01015` (Q-oracleroute-01, "CI route")
- A dry run with the ledger set just below $80 stops before the dispatch and writes the partial report
- The gateway's rewrite-mode check against a local stub upstream (step 2), with no key and no network access beyond the loopback interface

## Done when

- [ ] C001-TS-01015 and the Grep golden run have recorded outcomes in `docs/parity-notes.md`, with the Claude Code version 2.1.332 and the operator platform; the C001-TS-01015 record shows every model request of both sides forwarded with `max_tokens` 16 and without `thinking` (D-054, Q-d054-02), and either a `max_tokens` response to the prompt request of each side or the outcome "precondition not reached" with the gateway record (CR-130, CR-93); no outcome comes from a run that stopped on a harness failure
- [ ] The driver of C001-TS-01015 sets the cap 16 and the required stop reason `max_tokens`, and holds neither `blocked_by` nor an `oracle_env` entry `CLAUDE_CODE_MAX_OUTPUT_TOKENS` (CR-93)
- [ ] The rewrite mode passes its stub-upstream check (step 2), the thinking removal, the harness-failure stop and the prompt-request precondition included, and the driver format documents the optional `max_tokens` cap and the optional required stop reason for C001-T-107 and C001-T-108
- [ ] The driver format is documented for C001-T-107 and C001-T-108, with the expected-token field, its stated default and the rule that the first dispatch replaces it with the measured counts; the driver of C001-TS-01015 holds its measured counts after its first run (CR-81)
- [ ] `.gitattributes` marks the git bundles and every other non-text fixture under `oracle/` and `eval/` `binary` (CR-77)
- [ ] The spend ledger holds every dispatch of this task, and the ceiling check stops a dispatch that would pass $80
- [ ] No recorded file holds a header value or a key (gateway check on a dummy key)
- [ ] No published crate depends on the Claude Code CLI
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] The `done` report names, by run ID, the first `ci` run after this task's last commit in which every leg is green; none of its commits landed while the counted runs of C001-T-139 were under way (critic CR-101)
- [ ] Progress reported
