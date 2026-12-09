---
id: "C001-T-137"
title: "CLI test harness rules of the revised CAP-12 setup and the done CLI tests brought to the revised scenarios"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-085, C001-T-086, C001-T-087, C001-T-106]
implements: [C001-REQ-1206, C001-REQ-1208, C001-REQ-1214, C001-REQ-1216, C001-REQ-1221, C001-REQ-1222, C001-REQ-1226, C001-REQ-1227, C001-REQ-1228, C001-REQ-1231, C001-REQ-1232, C001-REQ-1246]
satisfies_ac: []
verified_by: [C001-TS-1215, C001-TS-1223, C001-TS-1235, C001-TS-1238, C001-TS-1239, C001-TS-1252, C001-TS-1253, C001-TS-1263, C001-TS-1266, C001-TS-1274, C001-TS-1316, C001-TS-1317, C001-TS-1325, C001-TS-1334]
components: [C001-COMP-015]
risk_refs: []
estimate: M
report: { commit: ddd12ce, completed_at: 2026-12-06, notes: "canonical <home> + opt-in OK mock answer in oxigent-it cli; 14 revised CAP-12 scenario tests updated (TS-1253 dontAsk); every cli_* file green on 3 platforms + no-gitbash (CI 47641177863)" }
---

# C001-T-137 — CLI test harness rules of the revised CAP-12 setup and the done CLI tests brought to the revised scenarios

## Intent

The spec G2 of 065fd8e revised the shared test setup of `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md`
and 14 CAP-12 scenarios whose tests were already written by done tasks (scenario sweep 2026-12-06,
rows SW-A-01 to SW-A-12). This task builds the two harness rules of that setup in the shared CLI
test support, the canonical `<home>` and the default end_turn "OK" answer after a run's script, and
brings the done tests of the 14 revised scenarios to their revised wording. It changes no
production code.

- **Decision:** Q-sweepcli-01 (20-plan questions-log Round 18, "One new M-06 task"; plan critic
  CR-74). The done tasks C001-T-079, C001-T-081, C001-T-085 and C001-T-087 keep their status and
  reports; their test files change here.
- **Placement:** the harness rules touch every CLI test file, so this task comes after the last task
  that writes a CLI scenario test of the four it depends on. Each revised scenario's other parts
  (prompts, trust handler, session flags, exit codes, warning sink) are in the closure through
  C001-T-085, C001-T-086, C001-T-087 and C001-T-106.
- **Scenarios of open tasks:** the revised C001-TS-1241, C001-TS-1243, C001-TS-1244, C001-TS-1248
  and C001-TS-1297 stay in C001-T-086, and C001-TS-1327 stays in C001-T-106 (their "Scenario sweep"
  notes). This task only narrows the folder check that `cli_trust.rs` shares between those five
  (step 4) once `<home>` is canonical.
- **Risk of the default answer:** an "OK" answer after the script could let a test pass that should
  have failed for want of a scripted response. Step 2 keeps the HTTP 500 default for every non-CLI
  test, and step 5 reruns the whole CLI suite so a test that relied on the 500 shows up and scripts
  its error explicitly.
- **Size:** M (Q-sweepcli-01: 0.5 to 1 day): two harness rules with self-tests, 14 test updates that
  follow the revised wording, one helper narrowed; test code only.
- **DoD:** C001-DOD-012 (the CLI scenarios on the three platforms).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/src/cli/harness.rs` › `TempDir::new`, `CliRun::new`, `CliRun::home`, `CliOutput::home`, `CliProcess::home` | `<home>` is the canonical absolute path of the new directory, in the form the app writes (C001-IF-010 §3: links resolved, no 8.3 short names); `HOME`, `USERPROFILE` and the default working directory `<home>/repo` are set in that form. Today `harness.rs:92` keeps `std::env::temp_dir().join(name)` as created |
| modify | `crates/oxigent-it/Cargo.toml` › `oxigent-core` | Moved from `[dev-dependencies]` to `[dependencies]`, so the harness library uses `oxigent_core::store::key::canonical_path`, the function the CLI tests already call. A workspace crate, not a new crate (`handoff.md`, rule "No `unsafe` code") |
| modify | `crates/oxigent-it/src/mock_api/mod.rs` › response to a request after the script | Opt-in fallback: once the script is exhausted, each further `POST /v1/messages` gets an end_turn text "OK" response. Off by default, so every other test keeps the HTTP 500 "mock api: no scripted response left" of `mod.rs:419` |
| add | `crates/oxigent-it/src/cli/` › mock constructor for a run of oxigent | Builds one mock per run with the fallback on (CAP-12 test setup: "each run has its own script") |
| modify | `crates/oxigent-it/tests/cli_harness.rs` › harness self-tests | The home that a child reports equals `<home>` byte for byte; a run with an empty script and a run with one scripted response both get "OK" after the script; a mock built without the CLI constructor still answers HTTP 500 |
| modify | `crates/oxigent-it/tests/cli_args.rs` › tests of C001-TS-1252, C001-TS-1253, C001-TS-1263 | Revised wording (step 3); the `plan` row of C001-TS-1253 at `cli_args.rs:394` becomes `dontAsk` with "old" expected |
| modify | `crates/oxigent-it/tests/cli_json.rs` › tests of C001-TS-1215, C001-TS-1223 | Revised wording (step 3) |
| modify | `crates/oxigent-it/tests/cli_permission.rs` › tests of C001-TS-1235, C001-TS-1238, C001-TS-1239, C001-TS-1316, C001-TS-1317 | Revised wording (step 3) |
| modify | `crates/oxigent-it/tests/cli_sessions.rs` › tests of C001-TS-1266, C001-TS-1274, C001-TS-1325, C001-TS-1334 | Revised wording (step 3) |
| modify | `crates/oxigent-it/tests/cli_trust.rs` › helper `names` | Accepts only the canonical form of the folder, no longer the folder as created (step 4) |
| modify | `crates/oxigent-it/tests/cli_single_turn.rs` and any other `cli_*.rs` file | Per-file mock helpers switched to the constructor of the CLI support; any further test the harness rules change (step 5) |

## Preconditions

- C001-T-085, C001-T-086, C001-T-087 and C001-T-106 done (C001-T-086 and C001-T-106 after D-050 is
  settled, `handoff.md` rule "Handler tests of D-050").
- The spec G2 of 065fd8e is approved (CAP-12 test setup and the revised scenarios).

## Step outline (no production code)

1. **Canonical `<home>`.** In `TempDir::new`, create the directory, then keep its canonical form
   from `canonical_path` as `<home>`. Every place that sets `HOME`, `USERPROFILE` or the default
   working directory, and every `home()` accessor, uses that form. Add the self-test: a child
   prints its `HOME` (or `USERPROFILE`) and working directory, and both equal `<home>` and
   `<home>/repo` byte for byte on the three platforms.
2. **Default "OK" answer.** Add the opt-in fallback to the mock server: after the scripted responses,
   each further Messages request gets an end_turn text "OK" response, built like a scripted text
   response. Add the CLI mock constructor that turns it on, one mock per run of oxigent; the
   `in_home_of` runs already get their own mock. A test that scripts every request (C001-TS-1203,
   C001-TS-1260) is unchanged. Add the self-tests of the Targets row for `cli_harness.rs`.
3. **Revised scenarios.** Read each scenario in `acceptance.md` and bring its test to the text:

   | Scenario | Sweep row | What the revised text changes |
   |---|---|---|
   | C001-TS-1215, C001-TS-1223, C001-TS-1252, C001-TS-1274 | SW-A-10 | "The error text" is the error message the mock sends; the test expects that message |
   | C001-TS-1235 | SW-A-04 | The user settings file holds the ask rule "Bash(rm -rf build)" |
   | C001-TS-1238 | SW-A-08 | Every Bash call of the later run is scripted ("npm test"); the default "OK" ends each run |
   | C001-TS-1239, C001-TS-1263, C001-TS-1266 | SW-A-09 (C001-TS-1263 also SW-A-01) | The other folder exists before the run; C001-TS-1263 compares the environment block with the canonical path |
   | C001-TS-1253 | SW-A-05, SW-A-12 | Rows `default`, `acceptEdits`, `dontAsk`; the Read call before the Edit is already built (f18bb6c) |
   | C001-TS-1316, C001-TS-1317 | SW-A-02 | The calls name the canonical path, and the saved or listed rule is exactly that one line |
   | C001-TS-1325 | SW-A-03 | The message names the canonical form that the transcript of S1 records |
   | C001-TS-1334 | SW-A-07 | On Windows the variable is stored under exactly the row's name, and "the other three" are the other names |

   Remove test-side workarounds that the canonical `<home>` makes needless only where a test would
   otherwise compare a non-canonical form.
4. **Trust folder check.** Narrow `names` in `cli_trust.rs` to the canonical form of the folder.
   The trust tests of C001-T-086 (C001-TS-1241, C001-TS-1243, C001-TS-1244, C001-TS-1248,
   C001-TS-1297 and the others that call it) still pass.
5. **Whole CLI suite.** Switch every `cli_*.rs` file to the CLI mock constructor and run every CLI
   test file on Linux, macOS and Windows, and the `nogitbash_` CLI tests in the job without Git
   Bash. A test that fails because
   it relied on the HTTP 500 after its script now scripts that error explicitly. Any other failure is
   a defect in the module of the task that built the rule (`handoff.md`, rule "A scenario runs where
   all its parts exist"), raised with `sdd defect add`, not fixed silently.

## Verification

- `cargo test -p oxigent-it --test cli_harness`
- `cargo test -p oxigent-it --test cli_args`
- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-it --test cli_permission`
- `cargo test -p oxigent-it --test cli_sessions`
- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_single_turn`
- The `test` job runs every `cli_*.rs` file green on the three platforms, and `test-windows-no-gitbash` runs its `nogitbash_` CLI tests green

## Done when

- [ ] The harness self-tests pass on Linux, macOS and Windows: `<home>` is canonical, and a run of oxigent gets the end_turn "OK" answer after its script while a mock built without the CLI constructor still answers HTTP 500
- [ ] C001-TS-1215, C001-TS-1223, C001-TS-1235, C001-TS-1238, C001-TS-1239, C001-TS-1252, C001-TS-1253, C001-TS-1263, C001-TS-1266, C001-TS-1274, C001-TS-1316, C001-TS-1317, C001-TS-1325 and C001-TS-1334 pass as revised at G2 065fd8e, on the three platforms (C001-DOD-012); no `plan` row is left in the C001-TS-1253 test
- [ ] `names` in `cli_trust.rs` accepts only the canonical folder, and every test of `cli_trust.rs` passes on its platforms
- [ ] Every CLI test file passes on the three platforms with the new harness rules, and the `nogitbash_` CLI tests pass in `test-windows-no-gitbash`
- [ ] Progress reported
