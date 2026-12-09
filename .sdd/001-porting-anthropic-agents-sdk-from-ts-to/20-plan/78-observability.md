---
id: "C001-PLAN-OBS"
artifact: plan/observability
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Observability

CHG-001 ships a library and a CLI app, not a service: there is no production monitoring and no
telemetry (constitution, Forbidden technologies; C001-NFR-006). Observability has two parts: the
runtime's own diagnostics sink, which applications observe, and the CI evidence that shows each NFR
holds.

## 1. Runtime signal: the diagnostics sink

- **One mechanism:** the `DiagnosticSink` trait of C001-IF-001 §12, built in C001-T-018. The runtime
  writes nothing to standard output, standard error or files unless the application installs a sink
  (C001-REQ-0152); levels filter what the sink receives.
- **Optional forwarding:** the non-default cargo feature `tracing` forwards diagnostics to the
  `tracing` ecosystem (C001-T-018, `75-rollout.md` Feature flags).
- **CLI app:** the `oxigent` binary installs its own sink that writes `warning:` lines and errors
  on standard error with untrusted text escaped (C001-T-087 with the escaping of C001-T-082;
  C001-IF-004).
- **No secrets:** diagnostic texts name sources, never values (C001-NFR-003); C001-T-091 captures the
  sink at its most detailed level as one of the canary outputs.

## 2. NFR evidence

One row per NFR: the signal that evidences it, the task that implements the signal, the DoD item it
fills and where the evidence is kept. "Fails the job" is the alert: a red required check blocks the
merge.

| NFR | Signal (log, metric, trace or alert) | Implemented by | DoD evidence | Collected in |
|---|---|---|---|---|
| C001-NFR-001 | Metric: criterion p95 SDK time per agent step; scenarios (a) and (b) from the C001-M-02 exit, information only, named in each milestone report (C001-RISK-026); scenarios (a) to (d) from C001-T-089; alert: from C001-T-089 on, the `bench` job fails when any p95 exceeds 5 ms on the Linux runner | C001-T-104 (early report), C001-T-089 (full benchmark and gate), on the seam of C001-T-009; job by C001-T-102 | C001-DOD-014 benchmark-report | `bench` job artifact `bench-report` (push to main, before each tag); macOS and Windows reports for information |
| C001-NFR-002 | Log: per run, time from interrupt or cancel to the later of last message and last process exit, with process IDs; metric: maximum per variant and platform; alert: any run over 1 000 ms fails the job. While D-052 is open, the Windows CLI runs stay in blocking legs (the smoke run in the Windows step of `test`, the loop in `nfr`): a harness timeout there is recorded in D-052 with its hang report and rerun by hand, and the green rerun attempt, named by "run ID / attempt", is the evidence; the `nfr008_kill` and `ts_0906` steps run even when this step fails (Q-d052blocking-01, C001-T-093). Since C001-T-146 every Windows start of the runner has `CREATE_NO_WINDOW` (C001-ADR-013): the first Windows loop on a commit with it is the check of C001-ADR-013 rule 6, item 3, recorded in `docs/dependencies.md`; a run over 1 000 ms there stops C001-T-146 under rule 7. A key-helper run stopped on interrupt or cancel (C001-T-145) has no latency bound (C001-REQ-0243) and no metric | C001-T-090 (process tree of C001-T-049, cancel of C001-T-030, CLI signals of C001-T-088); `nfr` job by C001-T-102, whose Windows `nfr002_latency` step C001-T-090 runs under `shell: pwsh` with the CLI variants in ConPTY mode and the Ctrl+C preflight of C001-T-077 first, so a failed delivery is logged as a runner or shell fault naming the inherited flag, never as a latency figure (C001-ADR-011 rules 3 and 5, C001-RISK-028) | C001-DOD-015 test-report | `nfr` job artifact `latency-report` per platform (push to main, nightly, before each tag) |
| C001-NFR-003 | Metric: canary occurrences (and 8-character substrings) per captured output kind; alert: any occurrence fails the job; review log of every logging site | C001-T-091 (Secret type C001-T-017, sink C001-T-018); review C001-T-099 | C001-DOD-016 test-report; C001-DOD-017 review-record | CI matrix artifact `canary-report`; `docs/reviews/` |
| C001-NFR-004 | Log: (a) `cargo deny check bans` and `cargo tree -i openssl-sys`, `-i native-tls`, `-i aws-lc-sys` output; (b) the `no-process-wide-provider` source search listing every rustls `CryptoProvider` install call found (C001-CON-19); alert: job `deny` fails on either | C001-T-002 (method (a)), C001-T-011 (method (b) and the explicit provider wiring) | C001-DOD-018 command-output | Job `deny` log on every pull request |
| C001-NFR-005 | Log: `cargo deny check advisories` per pull request and weekly `cargo audit`; alert: a red scheduled run notifies the repository owner | C001-T-002 (`deny`), C001-T-102 (weekly `audit`); pins and ignores recorded by C001-T-003 | C001-DOD-019 command-output | Job `deny` log; scheduled workflow `audit` log |
| C001-NFR-006 | Log: recording connector and recording proxy entries (host, address, port, request target) per scripted session; metric: connections and requests to other hosts; alert: any such entry fails the `test` job; `test-connector` on in a release build fails the `release-features` step of the `deny` job | C001-T-092 (seam and recording proxy C001-T-011, WebFetch C001-T-062 and C001-T-063; switches on the `release-features` step that C001-T-002 adds as a placeholder); review C001-T-099 | C001-DOD-020 test-report; C001-DOD-021 review-record | `test` job artifact `network-report`; `deny` job log; `docs/reviews/` |
| C001-NFR-007 | Log: every path created under `~/.oxigent/` with its mode bits after a scripted session under umask 0022; alert: a group or other bit fails the job | C001-T-093 (file creation of C001-T-031; the Bash spill file written owner-only by C001-T-093 itself, D-053) | C001-DOD-022 test-report | CI artifact `file-mode-report` (Linux, macOS) |
| C001-NFR-008 | Log: per kill-injection run the seed, kill point (drawn after the child's first reported record, C001-NFR-008 Method), records reported complete and records restored; metric: share of passing runs over 200 per platform; alert: one failing run fails the job | C001-T-093 (transcript writer C001-T-067, resume C001-T-069); `nfr` job by C001-T-102 | C001-DOD-023 test-report | `nfr` job artifact `kill-injection-report` per platform (push to main, nightly, before each tag) |
| C001-NFR-009 | Metric: cases run and panics per input kind (10 000 cases each); log: failing seeds persisted as regression cases; alert: any panic fails the job | C001-T-094 | C001-DOD-024 test-report | CI artifact `proptest-report`; regression seed files in the repository |
| C001-NFR-010 | Log: MSRV job toolchain version, build and test result, `rust-version` of each manifest; alert: job `msrv` fails | C001-T-002 (evidence finished by C001-T-095) | C001-DOD-025 command-output | Job `msrv` log |
| C001-NFR-011 | Metric: records validated against the versioned schema over total records, per format and scripted run, the session-list records against C001-IF-016 included; alert: one invalid record fails the job | C001-T-081 (renderers and the single-turn runs; harness C001-T-008), C001-T-084 (the line-based run, C001-TS-1216), C001-T-088 (the interrupted-turn run); all in C001-TC-083 (D-043); C001-T-142 (the two `--list-sessions` runs of the revised method and the records of C001-TS-1336, C001-TS-1361 and C001-TS-1378) | C001-DOD-026 test-report | CI matrix artifact `schema-report` |
| C001-NFR-012 | Metric: line coverage per library crate (cargo-llvm-cov); alert: the gate fails below 80 % from C001-T-095 on, reported only before | C001-T-002 (report), C001-T-095 (gate, and the `terminal-reasons` step of C001-TS-01055) | C001-DOD-027 coverage-report | Job `coverage` artifact per pull request and per tag |
| C001-NFR-013 | Log: `cargo metadata` check listing the cli crate's workspace dependencies; alert: job `metadata` fails on any crate other than `oxigent` and `oxigent-protocol` | C001-T-002 (layout C001-T-001) | C001-DOD-028 command-output | Job `metadata` log |
| C001-NFR-014 | Log: cargo-semver-checks output for `oxigent` and `oxigent-protocol` ("not published" until a first release); alert: job `semver` fails on an unrecorded break | C001-T-002 (evidence finished by C001-T-095) | C001-DOD-029 command-output | Job `semver` log |
| C001-NFR-015 | Metric: result of each matrix job (Linux, macOS, Windows with Git Bash, Windows without Git Bash); alert: any red job blocks the merge (required checks). While D-052 is open, the `cli_*` test targets of `oxigent-it` run on Windows in the non-blocking job `test-windows-cli` instead of the Windows leg of `test`; its red attempts block nothing and are recorded as D-052 evidence. C001-T-139's restoring commit brings them back before its counted runs (Q-d052windows-01), and a hang during the count restores the split until C001-T-139 is back at step 4. A hung attempt of a blocking leg (the Windows CLI runs of `nfr002_latency`, the Linux and macOS `cli_*` targets) is recorded in D-052 and rerun by hand; its green rerun attempt counts for the other tasks' evidence, never as a counted run (Q-d052blocking-01). Log: on a CLI test that reaches its harness timeout, the hang report (transcript, child state, harness actions, mock requests); the Windows test steps run every test binary after a failure (`--no-fail-fast`). Metric (D-057, Q-winconsole-02): the closing count of C001-T-139, jobs without a CLI harness timeout among the jobs of its temporary count workflow on the count commit, 100 required before the restoring commit; a hang resets it. The Windows step of `test` builds the console-check helper program before its tests (C001-T-146, C001-ADR-014), and a failed build fails the step | C001-T-002; C001-T-139 (hang report, `--no-fail-fast`, the Windows CLI job, the closing count and the restore, D-052, D-057); C001-T-146 (the helper build step and the console checks of C001-TC-124 in the blocking Windows leg) | C001-DOD-030 test-report (on Windows, from the closing count and the counted runs on the restored configuration, or as P-01's ruling on an outside-cause defect states) | GitHub Actions run summary of every pull request and tag; artifact `cli-hang-report` of a failed Windows leg and `cli-hang-report-cli` of a failed `test-windows-cli` attempt; the hang-report artifacts and "run ID / job" list of the count workflow in C001-T-139's report |
| C001-NFR-016 | Metric: scenarios completed by the runtime over scenarios completed by the oracle, 20 scenarios, 3 runs per side, 2-of-3 majority; log: per-run outcome with model ID and prompt versions; alert: ratio under 80 % recorded as a failed evaluation | C001-T-097 (harness), C001-T-109 and C001-T-110 (scenarios), C001-T-111 (run and report), C001-T-112 (rework and re-run, or the defect to P-01); oracle harness C001-T-096 | C001-DOD-031 test-report | `eval` workflow artifact `evaluation-report`; `docs/evaluation/`; summary in `docs/parity-notes.md` |

## 3. CI dashboards

The job list follows `60-test-plan.md` §7.

- **Pull-request pipeline** (`.github/workflows/ci.yml`, C001-T-002): required checks `fmt`,
  `clippy`, `test` (three-OS matrix; its Windows leg starts `cargo test` under `shell: pwsh` from
  C001-T-077 on, C001-ADR-011 rule 5), `test-linux-root`, `test-windows-no-gitbash`, `msrv`, `deny`
  (with the `release-features` step, on from C001-T-092), `coverage` (gate from C001-T-095),
  `metadata`, `semver`, `doc`. The GitHub Actions run summary is the dashboard of record; branch
  protection makes every job required.
- **Push and pre-tag jobs** (`ci.yml`, C001-T-102): `nfr` (latency and kill-injection loops; push
  to main, nightly, manual dispatch before each tag; the Windows `nfr002_latency` step under
  `shell: pwsh` from C001-T-090 on) and `bench` (push to main, manual dispatch
  before each tag). Checked before each milestone tag.
- **Scheduled workflow** (`scheduled.yml`, C001-T-102): weekly `audit` and `slow-tests` (the `@slow`
  scenarios, also dispatched before each tag). A red scheduled run notifies the repository owner.
- **Manual workflows with secrets, never on pull requests:** `api-smoke.yml` (C001-T-105, real-API
  smoke run at the C001-M-02 tag and the WebSearch check of C001-T-065), `oracle.yml` (C001-T-096,
  `@oracle` runs extended by C001-T-107 and C001-T-108), `eval.yml` (C001-T-097, the evaluation of
  C001-T-111 and C001-T-112).
- **Per-tag evidence:** each pre-release tag (`75-rollout.md` Migration step 4) keeps the reports of
  section 2 as artifacts; C001-T-095 and C001-T-099 link them from the DoD evidence of C001-M-07.
