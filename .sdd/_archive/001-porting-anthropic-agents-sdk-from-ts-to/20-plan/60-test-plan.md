---
id: "C001-PLAN-TEST"
artifact: plan/test-plan
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Test plan

Every acceptance scenario of the twelve capabilities (1103 scenarios in
`10-spec/20-capabilities/*/acceptance.md`) maps to at least one test case below. A test case (TC)
is one test module, or one tagged group in a module, owned by one task of `50-tasks/`. The mapping
follows the tasks' `verified_by` lists as of this writing; a planner change to a task's
`verified_by` needs the same change here. C001-T-001, C001-T-002, C001-T-003, C001-T-009,
C001-T-099, C001-T-100, C001-T-101, C001-T-102, C001-T-103 and C001-T-105 list scenarios that test
cases of other tasks run or that a CI job of §7 runs; they own no test case of their own. A test
case that later tasks extend names them in its Task column after the owning task ("extended by").
A scenario runs in a test case, or an extension, of the first task whose `depends_on` closure has
every part its steps need (`query()`, `Client::connect`, the options builder, the turn loop, a
tool, or a part of a later milestone); the earlier task that builds the rule keeps module-level
tests of it, which run no scenario. A test case whose Task column says "module level only" runs no
scenario itself: the scenarios of its row run in the extension that its Task column names, in the
file its Location column names. §8 gives the reading rules and the full list.

## 1. Scope and levels
| Level | Meaning | Count | Runner |
|---|---|---|---|
| unit | Crate-internal or crate-level test without the session runtime: value types and their schema validation, property tests, compile-fail tests (`trybuild`), doctests with the documentation link check (C001-TC-101), the `@unit` scenario of the WebFetch proxy path (C001-TC-102), the JSON form of the permission values (C001-TC-105). The `@unit` scenario C001-TS-02096 of request assembly runs at module level in the integration test case C001-TC-012 (§4.2, §5) and adds no test case to this count; nor does the `@unit` scenario C001-TS-0948 of the start without a home directory, which runs at module level in C001-TC-068 (§4.5, §12), nor the `@unit` scenario C001-TS-0974 of the session-reading functions without a home directory, which runs at module level in C001-TC-119 (§4.8) | 7 | `cargo test` in the `test` and `doc` jobs |
| integration | Drives the runtime through crate APIs: session task, tools, model client, settings, sessions; with the mocked model client or the mock Messages API server, temporary directories and real child processes. Also holds the module-level parts of test cases whose scenarios run in an extension (§8; C001-TC-003, C001-TC-005, C001-TC-006, C001-TC-008, C001-TC-012, C001-TC-014, C001-TC-029 to C001-TC-031 and C001-TC-035 to C001-TC-039 keep their value, parser, matcher, converter, golden-body, arithmetic, loader and validation checks there), the criterion benchmark of C001-NFR-001 (C001-TC-091), the suite-wide coverage, MSRV and semver checks (C001-TC-098), and the test-first confirmation runs of C001-TC-110 and C001-TC-111 (§12); the session-reading test cases C001-TC-117 to C001-TC-119 (§4.8); the D-057 test cases C001-TC-123 (key-helper interrupt and cancel) and C001-TC-124 (the console checks, Windows only) (§4.9); the D-066 test case C001-TC-125 (the OS-version lookup, §4.10) | 99 | `cargo test` in the `test` job; NFR loops in the `nfr` job; `cargo bench` in the `bench` job |
| e2e | CLI end-to-end: runs the built `oxigent` binary through the harness of C001-T-077 (pipes or pseudo-terminal) against the standalone mock Messages API server; C001-TC-120 to C001-TC-122 (§4.8) also hold unit-level checks of the CLI app's resume-display, session-listing and conversation-end code, as C001-TC-084 and C001-TC-085 do | 16 | `cargo test -p oxigent-it --test cli_*` in the `test` job |
| manual | Opt-in oracle: differential run against Claude Code CLI 2.1.332 with a real API key (C001-DEC-003) | 1 | manual `oracle` workflow |
| eval | Opt-in evaluation: task-success suite of C001-NFR-016 | 1 | manual `eval` workflow |

Coverage: 1103 of 1103 scenarios mapped (lint TR-08). 1086 scenarios run in the default CI; the 17
`@oracle` scenarios run only in C001-TC-099. Quality-gate checks without scenarios (C001-NFR-004,
C001-NFR-005, C001-NFR-010, C001-NFR-013) are CI jobs of §7, not test cases. The opt-in real-API
smoke run of C001-T-105 (C001-TS-02001 against the real Messages API, early evidence for
C001-RISK-007) is the manual job `api-smoke` of §7, not a test case; its tests follow the
`real_api_` naming rule of §5 (D-051).

Kill loops (critic CR-32). The 200-run kill loops of C001-NFR-008, C001-TC-096 in
`nfr008_kill.rs` and C001-TS-0906 in C001-TC-070 (`resume.rs`), are `#[ignore = "nfr"]` in the
default test jobs and run in the `nfr` job of §7 on Linux, macOS and Windows; expected time about 4
minutes per loop and platform (about 1 s per run: child start, a 5-turn session with 50 ms per
mocked answer, resume and compare), at most 10 minutes. The default `test` job keeps a smoke run of
5 iterations of C001-TS-0906 on `OS3`, expected under 15 s per platform.

## 2. Fixtures
| Fixture | Content | Built by | Used by |
|---|---|---|---|
| `mock-model` | Mocked model client behind the non-default feature `mock` of `oxigent-model`: scripted raw events, delays on the tokio clock, failures; records every request | C001-T-009 | every `@mock-model` scenario; benchmark; NFR loops |
| `mock-api` | Mock Messages API server on `127.0.0.1:0` serving `POST /v1/messages`, with a script DSL, a request log with headers and bodies, and a standalone binary for CLI tests; a hold step that keeps a scripted answer until the test releases it (C001-TS-1345, C001-TS-1372 row 5; §4.8) | C001-T-012; the CLI task of §4.8 adds the hold step when the script DSL has none | every `@mock-http` scenario; facade and CLI tests |
| `sse` | Recorded SSE streams in `crates/oxigent-it/fixtures/sse/`: text, tool use, thinking, refusal, `max_tokens`, unknown event types, cut stream | C001-T-012 | model, turn-loop and partial-message tests |
| `test-tools` | `DelayedTool`, `PanickingTool`, `FailingTool`, `CancellationProbe`, recording permission and trust handlers, recording `DiagnosticSink` in `crates/oxigent-it/src/` | C001-T-021 (the permission handler against a stub of the trait that C001-T-045 completes; §8 "Known weak spots") | dispatch, interrupt, permission, trust and canary tests |
| `workspace` | Temporary home and working directory per test (`<home>`, W, `<T>`), with `HOME`/`USERPROFILE` overridden and a fresh `~/.oxigent/`; settings layers written as files | C001-T-031, C001-T-032 | every test that touches settings, trust, sessions or files |
| `encodings` | Text files in UTF-8, UTF-8 with BOM, UTF-16 LE/BE with BOM, Latin-1, invalid UTF-8, NUL bytes; binary-extension samples | C001-T-055 | Read, Write and Edit tests |
| `search-tree` | Directory tree with `.gitignore`, `.ignore`, nested repositories, files with set modification times (`filetime`), a 150-file directory | C001-T-059, C001-T-060 | Glob and Grep tests; oracle Grep golden run against `rg` |
| `markdown` | HTML fixtures of C001-TS-0618 plus lists, tables, links, nested code, entities; 100 000 nested `div` elements; a 10 MiB page | C001-T-005 | converter gate and WebFetch tests |
| `net` | `test-connector` table (host names to RFC 5737 addresses, addresses to local HTTP and HTTPS servers), a test root certificate, a recording proxy that refuses and records every request | C001-T-011 (`test-connector` table, test root certificate, recording proxy in `crates/oxigent-it/src/recording_proxy.rs`); C001-T-047 adds a forwarding mode to the recording proxy (records each request and forwards it to its target; C001-TS-0856), which C001-T-062 and C001-T-063 use as the forwarding test proxy of CAP-06; C001-T-062 and C001-T-063 add the local servers, pages and redirect chains of their tests; C001-T-092 adds the per-session host report to the recording proxy | WebFetch, proxy, base-URL, proxy-value, turn-start reload and C001-NFR-006 tests |
| `helpers` | Key-helper scripts (POSIX `sh` and Windows variants): print, fail, sleep 9 s or 11 s before printing (either side of the 10 s warning of C001-REQ-0209; the key helper has no timeout), print a canary; C001-T-091 adds the slow canary helper of C001-NFR-003, which prints a canary after 11 s (Q-helpertimeout-01, sweep SW-B-06) | C001-T-050; C001-T-091 (slow canary helper) | key-helper, canary and network tests |
| `console-check` | The console-check helper program of the CAP-05 "Console checks" convention (in `tools/console-check/`, C001-ADR-014 rule 1; Q-consoletest-01): a Windows console program outside the workspace crates, so the workspace keeps `unsafe_code = "forbid"` (C001-CON-16), with the console probe, the console-list reader and the Git Bash wrapper of C001-TS-07546; built by the Windows step of §7 before the tests; and the test support `crates/oxigent-it/src/console.rs` that starts the runtime test process with `CREATE_NEW_CONSOLE` or `DETACHED_PROCESS` and applies the rule "holds no process of the tree" | C001-T-146 | C001-TC-124 |
| `schemas` | The JSON Schemas of `10-spec/50-interfaces/`, registered in memory under their `$id` by the C001-T-008 harness; `cli-session-list.schema.json` (C001-IF-016) copied into `schemas/v1/`, which the `metadata` job compares byte for byte with the spec copy, and registered in the same harness (§4.8) | C001-T-008; the CLI task of §4.8 (C001-IF-016) | protocol, settings, transcript, trust-record, CLI output and session-list validation |
| `pty` | `CliRun` builder (environment, directory, stdin as pipe, pseudo-terminal or closed) and signal delivery (SIGINT/SIGTERM, Windows console control events); the CLI harness rules below (one script per run, default "OK" answer, canonical `<home>`); for the session additions (§4.8) a terminal of 200 columns (CAP-12 test setup: no checked line of a resume display wraps) and two mixed modes, standard input a pseudo-terminal with standard error captured to a file, and standard input a pipe with standard error on the pseudo-terminal, both with standard output captured apart from the terminal as in the `pty` capture mode of C001-T-083 (CR-92), each with a preflight that reports per platform what the child sees (§11 item 83); on a wait that times out, the hang diagnostics of D-052 (§7) | C001-T-077; C001-T-137 (the CLI harness rules, in `crates/oxigent-it/src/cli/`); the CLI task of §4.8 (the 200 columns and the mixed modes); the D-052 investigation task (the hang diagnostics) | every CLI end-to-end test |
| `session-files` | Writer of C001-IF-009 transcripts for a working directory under a given storage directory (the project directory of C001-IF-010 §3 with its `project.json` and `sessions/`): `n` exchanges P1/R1 to P`n`/R`n`, any list of records, a record cut before its line feed, a set modification time (whole seconds, set with the standard library's `File::set_modified` after the last write; no new crate); and a file-tree snapshot (path, kind, size, content and modification time of every entry, and its file mode on Linux and macOS through `std::os::unix::fs::PermissionsExt`; access times not compared). The `capture_` and `listing_` unit tests of `oxigent-cli` (C001-TC-120, C001-TC-121) write the same records through a writer in their test module; `oxigent-cli` takes no dependency, not even a dev-dependency, on `oxigent-it` or `oxigent-core` (C001-NFR-013, C001-DOD-028; CR-95) | the SDK task of §4.8 (in `crates/oxigent-it/src/`) | C001-TC-117 to C001-TC-122 |
| `kill-child` | The test binary of `nfr008_kill.rs` re-run in child mode (no bin target; plan critic CR-82): the child runs a scripted multi-turn session and reports each completed transcript record on a pipe | C001-T-093 | C001-TC-096 |
| `proptest` | One generator per malformed-input kind; kept seeds in `crates/oxigent-it/proptest-regressions/` | C001-T-094 | C001-TC-097 and the property parts of unit tests |
| `oracle-repo` | Fixture repository copied per oracle run, driver per `@oracle` scenario; the driver format checks each side's transcript for the tool call its scenario names, re-runs a side that lacks it up to the driver's retry limit and then records "precondition not reached" (C001-TC-099 data, sweep SW-C-04) | C001-T-096 (harness, driver of C001-TS-01015); C001-T-107 and C001-T-108 (the other drivers) | C001-TC-099 |
| `eval-repos` | Scenario repositories and completion checks of §9 under `eval/scenarios/`; a scenario that needs git history ships it as a git bundle cloned into each fresh copy, and each check receives the side and that side's transcript path (§9, sweep SW-C-13, SW-C-16) | C001-T-097 (runner, `ev00-selftest`); C001-T-109 (ev01 to ev10); C001-T-110 (ev11 to ev20) | C001-TC-100 |

Session persistence in the CAP-01 harness (critic CR-68, D-018). The test conventions of C001-CAP-01
set session persistence off, while the runtime default is on from C001-T-067 on. The shared
session configuration that the CAP-01 test cases build with `mock-model` and `mock-api` (in
`crates/oxigent-it/tests/support/mod.rs` and in the option builders of `crates/oxigent/tests/*.rs`;
critic CR-33) therefore sets persistence off;
C001-T-067 sets this default when it turns persistence on. A CAP-01 scenario that needs a
transcript sets persistence on in its Given and in its test (C001-TS-01088, C001-TS-01089 in
C001-TC-068); C001-TS-01099 (C001-TC-016) states persistence off as the conventions set it.

CLI harness rules (CAP-12 test setup as approved at G2, 065fd8e; spec CR-122; sweep SW-A-01,
SW-A-08). Every CLI end-to-end test of C001-TC-079 to C001-TC-090 follows the three rules of
the CAP-12 test setup. C001-T-137 builds the rules in `crates/oxigent-it/src/cli/` and brings the
done tests of the CAP-12 scenarios revised at G2 up to date (plan critic CR-74, Q-sweepcli-01,
20-plan questions-log Round 18); a test written after C001-T-137 applies them from the start:

- **One script per run.** Each run of `oxigent` gets its own `mock-api` script. In a scenario with
  several runs (C001-TS-1238, C001-TS-1244 and the other scenarios with a later run) the requests
  of a run are answered and counted against that run's script only.
- **Default answer "OK".** After the responses scripted for a run, and in a run that has none, the
  mock answers each further request of that run with an end_turn response holding the text "OK",
  so an unscripted request never meets the HTTP 500 of the `mock-api` script DSL and its retries. A
  scenario that scripts the answer to every request (C001-TS-1203, C001-TS-1260) replaces the rule.
  The shared CLI test support of `crates/oxigent-it/src/cli/` appends this default to each run's
  script, so no test writes it by hand.
- **Canonical `<home>`.** The harness takes the canonical absolute path of the temporary home
  (C001-IF-010 §3: links resolved, so under `/private/var` on macOS, no 8.3 short names on
  Windows), sets `HOME`, `USERPROFILE` and the working directory in that form, and builds every
  `<home>`-based path of a mock tool call, a settings file and an expected value from it. An
  expected trust question, trust record, saved rule, environment block or error message is
  compared with that form.

## 3. Environments
| Label | Meaning |
|---|---|
| `OS3` | Job `test`: `ubuntu-latest`, `macos-latest`, `windows-latest` with Git for Windows' Bash on `PATH` |
| `win-nogb` | Job `test-windows-no-gitbash`: Windows with Git's `bin` and `usr\bin` removed from `PATH` and `OXIGENT_GIT_BASH_PATH` unset |
| `unix` | Linux and macOS legs of `OS3` only (`#[cfg(unix)]`) |
| `win-gb` | Windows leg of `OS3` only, Git Bash present |
| `linux` | Linux runner only |
| `linux-root` | Linux container step running as user ID 0 (C001-TS-0714 and the root row of C001-TS-0721) |
| `fs-ci` / `fs-cs` | Example blocks for a case-insensitive file system (Windows, macOS default volume) or a case-sensitive one (Linux), selected by the temp-directory case label that C001-T-002 sets |
| `paused-clock` | tokio clock paused (`start_paused`) and advanced by the test; the WebFetch cache clock injected |
| `mock-model` / `mock-api` | Fixtures of §2 |
| `test-connector` | Tests built with `oxigent-model/test-connector` (C001-ADR-009 point 6), only from the unpublished test crate `oxigent-it` or with `--features oxigent-model/test-connector` on `oxigent-tools` tests; the CLI test binary is built with the feature into its own target directory so release builds never unify it |
| `pty` | Pseudo-terminal harness of C001-T-077 (ConPTY on Windows) |
| `scheduled` | Weekly `slow-tests` job and the run before each milestone tag |
| `manual` | Manual workflow with secrets (`ANTHROPIC_API_KEY`, Claude Code CLI 2.1.332 path); never on pull requests |

In `win-nogb` the test groups of the Bash tool (C001-TC-048, C001-TC-050, C001-TC-052, C001-TC-053)
and of the CLI also run: every Bash call asserts the typed shell-not-found result (ERR-TOOL-001,
C001-NFR-015); only the `@windows-no-gitbash` scenarios assert their own outcomes.

## 4. Test cases
Column TS names the first scenario of the test case; column "Further TS" names the others it runs.

### 4.1 C001-M-01 Foundation
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-001 | C001-TS-01042 | C001-TS-01043 | unit | `crates/oxigent-it/tests/downstream_compat.rs` with `tests/ui/` (`trybuild`) | A downstream fixture crate with a wildcard match and one without; probe variants under `cfg(oxigent_semver_probe)` on the message enum (C001-T-006) and on the system-subtype and error enums (C001-T-018), visible in the public API under that cfg: C001-T-095 drops the `#[doc(hidden)]` they carry, because cargo-semver-checks leaves hidden items out (Q-semverminor-01); cargo-semver-checks step run with `--release-type minor` between the normal and the probe rustdoc, expecting no failure, since the tool prints no "minor" verdict (C001-T-095; sweep SW-B-18). Compile-fail part pinned to the declared toolchain (sweep SW-B-20, plan critic CR-76): the `.stderr` files of `tests/ui/` are written with the declared `rust-version`, and the pinned `trybuild` compile-fail comparison runs in the `msrv` job (Linux, declared toolchain); on any other toolchain the compile-fail tests skip with a printed notice naming both versions; raising the declared version regenerates the `.stderr` files in the same change | `linux` (compiler output pinned to one platform); the compile-fail comparison in the `msrv` job on the declared toolchain, skipped with a printed notice on every other toolchain; the semver step executes in the `semver` job and skips with a printed notice where cargo-semver-checks is not installed | C001-T-006; extended by C001-T-018, C001-T-095 |
| C001-TC-002 | C001-TS-01032 | C001-TS-01033, C001-TS-01034, C001-TS-01035, C001-TS-01110 | unit | `crates/oxigent-protocol/tests/round_trip.rs` | `proptest` generators of every variant, unknown fields and variants, non-ASCII text; the four fixtures of C001-TS-01033, the tool-result block with the unknown content item `future_item` included, which reads as `UserContentBlock::Unknown` holding the whole block (Q-serdeasbuilt-01); an assistant message JSON with "future_field": true on the message object, the inner "message" object, its text block and its "usage" object, each serialised again and compared field by field (C001-TS-01110: kept on the first two, dropped on the last two) | `OS3` | C001-T-006 (C001-TS-01032, C001-TS-01034, C001-TS-01035); extended by C001-T-125 (C001-TS-01033 as revised and C001-TS-01110, in the same file; §12) |
| C001-TC-003 | C001-TS-01055 | — | integration | Module level: `crates/oxigent-protocol` modules `result`, `system`. Scenario as written: a step of the `coverage` job in `.github/workflows/ci.yml` | Module level, which runs no acceptance scenario: the subtype and terminal-reason values of C001-IF-002 §5, one variant and serialised name each, and the pairings of its table. Scenario as written: once the Linux `coverage` run of the suite has ended, the terminal reason of every result message that the recording helpers wrote during that run, checked against the nine values; C001-DOD-001 takes this scenario out of the three-platform rule (Linux coverage job only; spec CR-120, sweep SW-B-21). Recording helpers, the list that the Given of C001-TS-01055 refers to: `run` and `result_of` in `crates/oxigent-it/tests/support/mod.rs`, `collect` and `result_of` in `crates/oxigent-core/tests/common/mod.rs`, and the helpers of `crates/oxigent-core/tests/common/settings.rs` that read result messages (as C001-T-095 lists them; plan critic CR-82); each writes the terminal reason of each result message it returns to the per-run file of the C001-T-095 recording hook. Result messages that other tests read without these helpers (the facade tests of `crates/oxigent/tests/` with their own builders, the CLI runs of `crates/oxigent-it/tests/cli_*.rs`) are not recorded and are outside the scenario. The other scenarios of this rule need limits, interrupts or the key helper and run where §8 says | Module level `OS3`; the scenario `linux` | C001-T-007 (module level only; runs no scenario); extended by C001-T-095 (C001-TS-01055, in C001-M-07; §8) |
| C001-TC-004 | C001-TS-01034 | C001-TS-01035, C001-TS-01111 | unit | `crates/oxigent-protocol/tests/schema_messages.rs` | `schemas` (`message.schema.json`); `jsonschema` configured per C001-ADR-004; for C001-TS-01111 an assistant, a user, a stream-event and a system status message with `parent_tool_use_id` or `status` None and the other field of each example row, written with `Message::to_json`, the top-level `null` and the other field checked on the JSON value, validated, and read back equal (Q-serdeasbuilt-01; the system status message is C001-T-007's, the harness C001-T-008's, §8). The stream-event row runs as written with the event `{"type":"ping"}`, with no substitute event type: C001-T-125 first copies the revised `10-spec/50-interfaces/message.schema.json` over `schemas/v1/message.schema.json` (`ping` among the known stream event types, D-014, Q-pingevent-01; any later type except `error` accepted, Q-streamevent-01; the `metadata` job compares the two byte for byte), and C001-TS-01111 runs only after that copy, because the harness of C001-T-008 validates against `schemas/v1/`. The existing schema checks of this test case still pass against the revised copy | `OS3` | C001-T-008; extended by C001-T-125 (C001-TS-01111, in the same file, which already holds the schema harness, rather than a new `null_fields.rs`; the schema copy of D-014 first; §12) |
| C001-TC-005 | C001-TS-0736 | C001-TS-0737, C001-TS-0738, C001-TS-0739 | integration | Module level: `crates/oxigent-core/src/permission/bash/spike_tests.rs` and `crates/oxigent-core/tests/bash_rules.rs`. Scenarios as written: `crates/oxigent-core/tests/bash_rules.rs` | Module level, which runs no acceptance scenario: one case per C001-IF-011 §4.1 construct through the parser, kept as the adapter's regression suite (C001-T-004); subcommands and match result per example row through the adapter (C001-T-039). Scenarios as written: the permission outcomes of these constructs with the recording permission callback and the stub Bash tool (rule 3 of §8) | `OS3`; the scenarios `mock-model` | C001-T-004 (module level only; runs no scenario); extended by C001-T-039 (module level only, per example row, in `bash_rules.rs`) and C001-T-120 (every scenario of the row, in `bash_rules.rs`); both in C001-M-03; §8 |
| C001-TC-006 | C001-TS-0618 | C001-TS-0619 | integration | Module level: `crates/oxigent-tools/tests/markdown_gate.rs`. Scenarios as written: `crates/oxigent-tools/tests/web_fetch_tool.rs` | `markdown`; conversion on a thread with the default stack size. Module level, which runs no acceptance scenario: the converter on the HTML fixtures. Scenarios as written: WebFetch calls whose secondary request `mock-api` records | Module level `OS3`; scenarios `OS3`, `test-connector`, `mock-model`, `mock-api` | C001-T-005 (module level only; runs no scenario); extended by C001-T-064 (every scenario of the row, in `web_fetch_tool.rs`, in C001-M-04; §8) |
| C001-TC-105 | C001-TS-07501 | C001-TS-07502 | unit | `crates/oxigent-protocol/tests/permission_json.rs` | One permission-update value per kind and destination of C001-TS-07501 with its expected JSON compared as parsed values; the rejected JSON texts of C001-TS-07502 (reference camelCase spellings, `cliArg`, an empty specifier, an unknown behaviour); validity against the `$defs` `PermissionUpdate` of `message.schema.json` through `schemas` (D-001, Q-permjson-01) | `OS3` | C001-T-007 (serde round trip and rejection); extended by C001-T-008 (the schema-validity assertions) |

### 4.2 C001-M-02 Model client and agent loop
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-007 | C001-TS-01003 | C001-TS-01004 | integration | `crates/oxigent-it/tests/in_process.rs` | Child processes of the test process sampled every 10 ms during each `query()`: a scripted "echo" tool call through the mocked model client (C001-TS-01003); `query()` over HTTP with the request log of `mock-api` showing exactly one `POST /v1/messages` (C001-TS-01004) | `OS3`, `mock-model`, `mock-api` | C001-T-028 |
| C001-TC-008 | C001-TS-02023 | C001-TS-02024, C001-TS-02025, C001-TS-02099 | integration | Module level and C001-TS-02099: `crates/oxigent-model/tests/table.rs`. Scenarios as written: `crates/oxigent-it/tests/model_selection.rs` | `schemas` (`model-table.schema.json`); alias table. Module level, which runs no acceptance scenario: every alias resolves to its model ID, a non-alias value passes unchanged, no model gives the table's default; the `thinking.disabled` rule and the `price_tiers` of each entry read as typed values, the tier lookup per threshold (Q-modeltable-01, D-002; C001-T-126). C001-TS-02099: the release's table file validated as released, with "reviewed": "2026-12-02", without "reviewed", with "reviewed": "02/12/2026", with a model holding `price_tiers` and no `prices`, and with `thinking.disabled` "sometimes", each edit made on a parsed copy in memory. Scenarios as written: one `query()` per alias, the model option per example and no model option, checked in the request log of `mock-api` and in the init message | Module level and C001-TS-02099 `OS3`; scenarios `OS3`, `mock-api` | C001-T-010 (module level only; runs no scenario); extended by C001-T-115 (C001-TS-02023, C001-TS-02024, C001-TS-02025, in `model_selection.rs`; §8) and C001-T-126 (C001-TS-02099 and the module-level checks of the new table fields, in `table.rs`, in C001-M-04; §12). C001-T-126 first copies the revised `10-spec/50-interfaces/model-table.schema.json` over `schemas/v1/model-table.schema.json` (its first commit; the `metadata` job compares the two byte for byte), and C001-TS-02099 runs only after that copy: the harness of C001-T-008 validates against `schemas/v1/`, whose old schema refuses the new fields |
| C001-TC-009 | C001-TS-02008 | C001-TS-02009, C001-TS-02010, C001-TS-02075, C001-TS-02085, C001-TS-02086, C001-TS-02087, C001-TS-02089 | integration | Module level: `crates/oxigent-model` modules `net`, `proxy`, `tls`, `net::redirect` and a self-test of `crates/oxigent-it/src/recording_proxy.rs`. Scenarios as written: `crates/oxigent-it/tests/start_checks.rs` | Module level, which runs no acceptance scenario: the proxy rule function called directly on merged environments (case precedence, empty values, `NO_PROXY` suffixes and `*` with no exemption from the value check, the `env` settings key merged in, and the proxy values of the scenario examples), giving ERR-CFG-021 marked not retryable and naming the first rejected variable in the order of C001-IF-014 §2; Display and Debug output of the error checked for the value; a second evaluation with a changed merged environment giving the same error; base-URL selection (option over variable, empty counts as unset); the redirect rule for 300, 301, 302, 303, 307, 308 and 399; the recording proxy records and refuses one request. Scenarios as written: base-URL option and `ANTHROPIC_BASE_URL` per example; the `net` recording proxy refusing every request (C001-TS-02009, C001-TS-02075); proxy values per example of C001-TS-02085, C001-TS-02086, C001-TS-02087 and C001-TS-02089, the canary proxy URL and a listener on 127.0.0.1:1080 that records connections; proxy variables set through the merged session environment, never the process environment; the `query()` and `Client::connect` entries of C001-TS-02086; Display and Debug output of the error checked for the value; the request log of `mock-api` and the query stream checked for API retry messages | Module level `OS3`, the seam tests `test-connector`; scenarios `OS3`, `mock-api`, `test-connector`, the upper-case and lower-case block of C001-TS-02087 `unix` | C001-T-011 (module level only; runs no scenario); extended by C001-T-115 (every scenario of the row as written in `start_checks.rs`; it depends on C001-T-028, the first task with `query()`, `Client::connect`, the HTTPS transport of C001-T-013 and the turn loop of C001-T-023 together, as for C001-TC-103) |
| C001-TC-103 | C001-TS-02092 | C001-TS-02093 | integration | `crates/oxigent-it/tests/api_redirect.rs` | `mock-api` scripted with HTTP 300, 301, 302, 303, 307, 308 and 399 answers whose `Location` names a second recording server R on another `127.0.0.1` port (C001-TS-02092), and a 307 to a path on the same server with a bearer token from `ANTHROPIC_AUTH_TOKEN` (C001-TS-02093); request logs of the mock server and of R with their headers; default retry policy, asserting no API retry message | `OS3`, `mock-api` | C001-T-028 (the first task with the HTTPS transport of C001-T-013 and the turn loop of C001-T-023 together); C001-T-011 keeps only the unit tests of the redirect rule in `crates/oxigent-model/src/net/redirect.rs` (part of C001-TC-009), which run no scenario |
| C001-TC-010 | C001-TS-01044 | — | integration | Module level: `crates/oxigent-it` module `mock_api`. Scenario as written: `crates/oxigent-core/tests/partial_messages.rs` | `sse` text stream. Self-test of the server, which runs no acceptance scenario. Scenario as written: partial messages on and the seven raw events of response 1 | `OS3`, `paused-clock`; the scenario `mock-model` | C001-T-012 (module level only; runs no scenario); extended by C001-T-024 (C001-TS-01044, in `partial_messages.rs`; §8) |
| C001-TC-011 | C001-TS-02001 | C001-TS-02003, C001-TS-02079 | integration | Module level: `crates/oxigent-model` modules `http`, `sse`, `auth`, `base_url`; `crates/oxigent-model/tests/sse_props.rs`. Scenarios as written: `crates/oxigent-it/tests/http_client.rs` | Module level, which runs no acceptance scenario: header assembly for a given API key and bearer token, header values marked sensitive and absent from `Debug`, the base-URL check on the forms of the scenario examples (ERR-CFG-016 naming the URL), the SSE parser on the `sse` fixtures; 10 000 malformed streams. Scenarios as written: header capture of `mock-api` over a tool round with the API-key and with the bearer-token option; the base-URL option together with an invalid `ANTHROPIC_BASE_URL`. The option and start-error scenarios of this rule run in C001-TC-025 and its `env`-key scenario in C001-TC-032 (§8) | Module level `OS3`; scenarios `OS3`, `mock-api` | C001-T-013 (module level only; runs no scenario); extended by C001-T-115 (every scenario of the row, in `http_client.rs`; §8) |
| C001-TC-012 | C001-TS-02033 | C001-TS-02034, C001-TS-02035, C001-TS-02036, C001-TS-02037, C001-TS-02055, C001-TS-02056, C001-TS-02057, C001-TS-02058, C001-TS-02082, C001-TS-02095, C001-TS-02096 | integration | Module level and C001-TS-02096 (`@unit`, a unit-level check of this integration test case, §1 and §5): `crates/oxigent-model/tests/request.rs`. Scenarios as written: `crates/oxigent-it/tests/request_shape.rs` | Module level, which runs no acceptance scenario: one golden JSON request body per thinking, effort, unsupported-parameter and cache-marker case, and per `thinking.disabled` rule ("accepted", absent, "rejected", "up_to_effort_high") and effort level (Q-modeltable-01, D-002). For C001-TS-02095: one release-table model per `thinking.disabled` rule whose entry offers every effort level, the thinking mode disabled, the request log of `mock-api` and the recording diagnostics sink checked for the code "model.unsupported_parameter" and the parameter it names. For C001-TS-02096 (`@unit`; D-015, Q-ts02096level-01): no `query()`, no `mock-api` and no diagnostics sink; a model table in the C001-IF-015 form that the test builds in place of the release table, checked valid against `model-table.schema.json` through `schemas`, whose entry for the model in use has `thinking.disabled` "up_to_effort_high" and the effort levels "low", "medium" and "high"; the request assembly function of C001-COMP-002 called for that model with that table, the thinking mode disabled and the effort option "max"; the assembled body checked for no effort parameter and the thinking parameter `{"type": "disabled"}`, and the left-out parameters that request assembly returns checked for exactly one entry with the code "model.unsupported_parameter" naming the effort parameter and none naming the thinking parameter. Scenarios as written: two- and three-request queries and `Client` turns against `mock-api` with its request log; a 40-message conversation; 120 s of `paused-clock` time between turns (C001-TS-02055); recording diagnostics sink. Its builder scenario runs in C001-TC-025 and its project-context scenario in C001-TC-074 (§8) | Module level and C001-TS-02096 `OS3`; scenarios `OS3`, `mock-api`, `paused-clock` | C001-T-014 (module level only; runs no scenario); extended by C001-T-116 (every scenario of the row except C001-TS-02095 and C001-TS-02096, in `request_shape.rs`; §8) and C001-T-127 (C001-TS-02095 in `request_shape.rs` with its golden bodies in `request.rs`, and C001-TS-02096 at module level in `request.rs`, in C001-M-04; §12) |
| C001-TC-013 | C001-TS-02040 | C001-TS-02041, C001-TS-02042, C001-TS-02043, C001-TS-02044, C001-TS-02045, C001-TS-02046, C001-TS-02047, C001-TS-02048, C001-TS-02049, C001-TS-02052, C001-TS-02053, C001-TS-02071, C001-TS-02083, C001-TS-01114 | integration | Module level: `crates/oxigent-model/tests/retry.rs`. Scenarios as written: `crates/oxigent-it/tests/retry_http.rs` | Scripted 429, 500, 529, connection resets and `retry-after` values. Module level, which runs no acceptance scenario: the retry driver called directly against `mock-api`: classification per C001-IF-014 §7, attempt counts, backoff delays and their jitter bounds, `retry-after` floors, the header timeout, no retry after a forwarded content event, policy validation. Scenarios as written: `query()` against `mock-api` with the result and API retry messages of the stream; 50 runs for C001-TS-02083. For C001-TS-01114 (critic CR-59), partial messages on: request 1 answered with HTTP 200 whose event stream holds `message_start` and then an `error` event of type "overloaded_error", request 2 with a successful response; every stream-event message checked for an event type other than "error", and the result message for subtype "success". The stream events of request 1 before the failure are not asserted: the synthetic `message_stop` that closes the cut stream before the retry is C001-REQ-0125 (C001-TS-01047). Its builder scenarios run in C001-TC-025 (§8) | `OS3`, `mock-api`, `paused-clock` | C001-T-015 (module level only; runs no scenario); extended by C001-T-117 (every scenario of the row except C001-TS-01114, in `retry_http.rs`; §8) and C001-T-125 (C001-TS-01114, in the same file, in C001-M-04; §8, §12) |
| C001-TC-014 | C001-TS-02059 | C001-TS-02060, C001-TS-02061, C001-TS-02062, C001-TS-02063, C001-TS-02064, C001-TS-02065, C001-TS-02066, C001-TS-02067, C001-TS-02097, C001-TS-02098 | integration | Module level: `crates/oxigent-model` modules `usage`, `cost`. Scenarios as written: `crates/oxigent-core/tests/usage_cost.rs` | Usage blocks keyed by response ID; model-table prices. Module level, which runs no acceptance scenario: usage counted once per response ID, per-model accumulation, cost from the table prices with web-search requests, an unpriced model reported, the tier of a request chosen by its prompt tokens (input plus cache read plus cache creation) against the `price_tiers` threshold (Q-modeltable-01, D-002). Scenarios as written: one- and two-turn sessions with scripted usage, a refusal fallback (C001-TS-02061, C001-TS-02064, C001-TS-02067), recording diagnostics sink; "claude-haiku-5-5" of the release's table with scripted usage of 99 999, 100 000 and 100 001 prompt tokens per example row (C001-TS-02097) and a two-request turn of 50 000 and 150 000 input tokens (C001-TS-02098), expected costs computed from the table's prices in the test, within 1e-9 USD | Module level `OS3`; scenarios `OS3`, `mock-model` | C001-T-016 (module level only; runs no scenario); extended by C001-T-118 (every scenario of the row except C001-TS-02097 and C001-TS-02098, in `usage_cost.rs`; the fallback through the edge C001-T-029 → C001-T-025 in its closure, §8) and C001-T-128 (C001-TS-02097, C001-TS-02098 and the module-level tier checks, in C001-M-04; §12) |
| C001-TC-015 | C001-TS-02004 | C001-TS-02005, C001-TS-02006, C001-TS-02007, C001-TS-02011, C001-TS-02012, C001-TS-02013, C001-TS-02068, C001-TS-02069 | integration | Module level: `crates/oxigent-core/tests/credential.rs`. Scenarios as written: `crates/oxigent/tests/facade.rs` and `crates/oxigent/tests/key_helper.rs` | Precedence table; environment set per test through the merged session environment, never the process environment. Module level, which runs no acceptance scenario: the precedence function on each row of the table, empty values skipped, `CLAUDE_CODE_OAUTH_TOKEN` ignored, no source giving the missing-credential result. Scenarios as written: no credential source and only `CLAUDE_CODE_OAUTH_TOKEN` set, for `query()` and `Client::connect` (`facade.rs`); the rows with the key-helper option or the settings `apiKeyHelper` key, a project settings file of an untrusted workspace and an unlisted user settings file (`key_helper.rs`) | `OS3`, `mock-api` | C001-T-017 (module level only; runs no scenario); extended by C001-T-114 (C001-TS-02007, C001-TS-02012, C001-TS-02013 in `facade.rs`, in C001-M-02) and C001-T-050 (C001-TS-02004, C001-TS-02005, C001-TS-02006, C001-TS-02011, C001-TS-02068, C001-TS-02069 in `key_helper.rs`, in C001-M-04); §8 |
| C001-TC-016 | C001-TS-01086 | C001-TS-01087, C001-TS-01097, C001-TS-01098, C001-TS-01099, C001-TS-01100, C001-TS-01103, C001-TS-01109 | integration | `crates/oxigent` modules `error` (C001-TS-01086, compile-time check), `diagnostics`; `crates/oxigent-core` module `diagnostics`. C001-TS-01109: `crates/oxigent/tests/error_scope.rs`. C001-TS-01087: an error-surface check added to the signature-sheet checker `scripts/ci/signature-sheets` (C001-T-008), which already reads the rustdoc JSON, run in the `doc` job. Query scenarios: `crates/oxigent-it/tests/diagnostics.rs` | `test-tools` recording sink; module-level checks of record fields, levels, routing and redaction on given records. C001-TS-01087: the rustdoc JSON of `oxigent` that the `doc` job builds with its pinned nightly; every public function and method defined in `oxigent` that returns `Result`, and the item type of every public stream, listed, the items re-exported from `oxigent-protocol` left out (Q-errscope-01, D-003); each error type compared with `oxigent::Error`, and the five items the scenario names asserted present. C001-TS-01109: an application function written against the public API only that applies `?` to `Message::from_json` on `[1, 2]` and to `"Bash(".parse::<PermissionRule>()`, the variant, `code()` and Display text compared per example row. Query scenarios: a model without a price (the warning of C001-T-016), a retried request with a canary API key (C001-TS-01098), standard output and standard error of a child test binary (C001-TS-01099, C001-TS-01100). Its persistence scenarios run in C001-TC-068 and its no-panic outline in C001-TC-097 (§8) | `OS3`; C001-TS-01087 `linux` (`doc` job, rustdoc JSON format pinned to one toolchain); the query scenarios `mock-model`, `mock-api` | C001-T-018 (C001-TS-01086 and the module-level checks); extended by C001-T-132 (C001-TS-01087 in the `doc` job, C001-TS-01109 in `error_scope.rs`, in C001-M-04; §12) and by C001-T-117 (C001-TS-01097, C001-TS-01098, C001-TS-01099, C001-TS-01100, C001-TS-01103 in `diagnostics.rs`; §8) |
| C001-TC-017 | C001-TS-01001 | C001-TS-01002, C001-TS-01005, C001-TS-01037, C001-TS-01038, C001-TS-01039, C001-TS-01049, C001-TS-01051, C001-TS-01052, C001-TS-01053, C001-TS-01054, C001-TS-01056, C001-TS-01102 | integration | `crates/oxigent-core/tests/session_stream.rs` | Scripted sessions of one to three turns; two concurrent queries; for the extensions `echo` rounds, a `future_reason` stop and failed requests (C001-T-023), max-turns, budget and usage values (C001-T-029). The interrupt rows of C001-TS-01054 and C001-TS-01056 run in C001-TC-028 and the key-helper row of C001-TS-01054 in C001-TC-049; the exhaustive-match, default-tool-set and cancel scenarios of the former row run in C001-TC-022, C001-TC-067 and C001-TC-028 (§8) | `OS3`, `mock-model` | C001-T-019 (C001-TS-01001, C001-TS-01002, C001-TS-01037, C001-TS-01039); extended by C001-T-023 (C001-TS-01038, C001-TS-01049, C001-TS-01102) and C001-T-029 (C001-TS-01005, C001-TS-01051, C001-TS-01052, C001-TS-01053 and the other rows of C001-TS-01054 and C001-TS-01056), in the same file; §8 |
| C001-TC-018 | C001-TS-03001 | C001-TS-03002, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03007, C001-TS-03009, C001-TS-03044, C001-TS-03045 | integration | Module level: `crates/oxigent-core/tests/tool_schema.rs`. Scenarios as written: `crates/oxigent-core/tests/tool_calls.rs` (session level) and `crates/oxigent/tests/custom_tools.rs` (options builder) | 2020-12 and draft-07 schemas, an unknown `$schema`. Module level, which runs no acceptance scenario: the name rule, dialect selection, and the schema compile and validate functions of `crates/oxigent-core/src/tools/schema.rs`, including for C001-REQ-0325 and C001-REQ-0326 (those scenarios as written are in C001-TC-107): the reference forms of the C001-TC-107 table compiled with the recording connector installed (external ones refused with ERR-CFG-009 naming the tool, no lookup, no connection and no file read recorded; in-document ones resolved); look-around and backreferences refused in `pattern` and `patternProperties`, the accepted expressions compiled; `^(a+)+$` validated against 100 000 characters "a" followed by "!" in less than 1 s on the real clock. Scenarios as written: custom tools "lookup_order" and "tuple_tool" registered in the session configuration with scripted calls (`tool_calls.rs`); "lookup_order" and "add" registered through the options builder and the `tool()` constructor, names and schemas per example (`custom_tools.rs`). Its built-in-tool scenario runs in C001-TC-055 (§8) | `OS3`, `mock-model`; the reference checks `test-connector` | C001-T-020 (module level only; runs no scenario); extended by C001-T-113 (C001-TS-03002, C001-TS-03007, C001-TS-03009, C001-TS-03045 in `tool_calls.rs`) and C001-T-116 (C001-TS-03001, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03044 in `custom_tools.rs`); §8 |
| C001-TC-107 | C001-TS-03050 | C001-TS-03051, C001-TS-03052, C001-TS-03053, C001-TS-03054 | integration | `crates/oxigent-it/tests/schema_rules.rs` | Custom tools "ref_tool" and "pat_tool" registered through the options builder of C001-T-027; the reference table of C001-TS-03050 and C001-TS-03051 (https, http and `file` URIs, a relative file reference, in-document `$defs`, `definitions`, anchor and embedded `$id`) with a page server behind the recording connector and files in a temporary directory; the look-around, backreference and accepted patterns of C001-TS-03052 and C001-TS-03053; `^(a+)+$` with a scripted "pat_tool" call whose input is 100 000 characters "a" followed by "!", run through `query()` on the real clock (C001-TS-03054) | `OS3`; C001-TS-03050 and C001-TS-03051 `test-connector`; C001-TS-03054 `mock-model` | C001-T-116 (it depends on C001-T-028, the first task whose dependencies hold the options builder of C001-T-027 together with the tool trait, dispatch and turn loop of C001-T-020, C001-T-022 and C001-T-023); C001-T-020 keeps the module-level checks (C001-TC-018) |
| C001-TC-019 | C001-TS-03024 | — | integration | Module level: `crates/oxigent-it` modules `tools`, `handlers`, `sink`. Scenario as written: `crates/oxigent/tests/interrupt.rs` | `test-tools` self-tests, which run no acceptance scenario. Scenario as written: the drop guard and `ToolContext::cancelled()` of a running handler under each event of the outline | `OS3`, `paused-clock`; the scenario `mock-api` | C001-T-021 (module level only; runs no scenario); extended by C001-T-030 (C001-TS-03024, in `interrupt.rs`; §8) |
| C001-TC-020 | C001-TS-03010 | C001-TS-03014, C001-TS-03015, C001-TS-03016, C001-TS-03017, C001-TS-03018, C001-TS-03022, C001-TS-03023, C001-TS-03032, C001-TS-03033, C001-TS-03036 | integration | `crates/oxigent-core/tests/dispatch.rs` | `test-tools` delayed, panicking and failing tools; cancellation probe. Module level, which runs no acceptance scenario: the dispatcher called directly with test-tool calls: read-only calls concurrent, mutating calls one at a time in call order, one result per call in call order, a handler error or panic as an error result, a cancelled handler's future dropped. Scenarios as written: scripted responses whose calls the turn driver runs, with request 2 and the result message checked. Its permission scenarios run in C001-TC-041 and C001-TC-043 and its cancellation scenario in C001-TC-028 (§8) | `OS3`, `mock-model`, `paused-clock` | C001-T-022 (module level only; runs no scenario); extended by C001-T-113 (every scenario of the row, in the same file; §8) |
| C001-TC-021 | C001-TS-01006 | C001-TS-01007, C001-TS-01009, C001-TS-01010, C001-TS-01011, C001-TS-01012, C001-TS-01013, C001-TS-01014, C001-TS-01016, C001-TS-01018, C001-TS-01020, C001-TS-01040, C001-TS-01041, C001-TS-02038, C001-TS-02039, C001-TS-02050, C001-TS-02051, C001-TS-02072 | integration | `crates/oxigent-core/tests/turn_loop.rs`; the HTTP scenarios in `crates/oxigent-it/tests/api_errors.rs` | `sse` per stop reason; thinking blocks with signatures; `mock-api` answering HTTP 400 and failures without a status, a `Client` turn after an API failure. Its permission, max-turns and fallback scenarios run in C001-TC-041, C001-TC-027 and C001-TC-023 (§8) | `OS3`, `mock-model`; C001-TS-02050, C001-TS-02051 and C001-TS-02072 `mock-api` | C001-T-023; extended by C001-T-115 (C001-TS-02050, C001-TS-02051, C001-TS-02072 in `api_errors.rs`; §8) |
| C001-TC-022 | C001-TS-01031 | C001-TS-01045, C001-TS-01046, C001-TS-01047, C001-TS-01048, C001-TS-01112, C001-TS-01113 | integration | `crates/oxigent-core/tests/partial_messages.rs` | `sse` delta kinds, unknown events, cut streams; the exhaustive match of C001-TS-01031; the transport-failure row of C001-TS-01047, whose interrupt and cancel rows run in C001-TC-028 (§8). For C001-TS-01112 and C001-TS-01113 (Q-streamevent-01, D-014), partial messages on: response 1 scripted through the mocked model client with the later event of each example row (`{"type":"future_event","data":{"n":1,"note":"later"}}`, `{"type":"future_event"}`, `{"type":"block_annotation","index":0,"label":"cite"}`) right after `message_start`, or with two `ping` events (after `message_start` and after the delta "Hi"); the stream-event messages compared in order with the scripted events, the later event compared field by field as a parsed JSON value, the JSON of its stream-event message validated against `message.schema.json` through `schemas` (the helper of C001-T-008 included by path, as in `trust.rs`; the `schemas/v1/` copy revised by C001-T-125, §4.1 C001-TC-004), no stream-event message of type "ping", and the result message checked for subtype "success" and `is_error` false. The same file holds the C001-T-024 extension of C001-TC-010 | `OS3`, `mock-model` | C001-T-024; extended by C001-T-125 (C001-TS-01112, C001-TS-01113, in the same file, after its schema copy, in C001-M-04; §8, §12) |
| C001-TC-023 | C001-TS-02026 | C001-TS-01019, C001-TS-02027, C001-TS-02028, C001-TS-02029, C001-TS-02030, C001-TS-02031, C001-TS-02032 | integration | `crates/oxigent-core/tests/fallback.rs`; the scenarios of the extension in `crates/oxigent-it/tests/fallback_http.rs` | Refusal stop reason; persistent overload; builder with fallback lists (C001-TS-02026, C001-TS-02027); per-model usage over two turns of a `Client` (C001-TS-02028, mocked model client); `mock-api` answering 529 or 503 for one model | `OS3`, `mock-model`, `paused-clock`; C001-TS-02030 to C001-TS-02032 `mock-api` | C001-T-025 (C001-TS-01019, C001-TS-02029 and the module-level checks of the fallback walk); extended by C001-T-118 (C001-TS-02026, C001-TS-02027, C001-TS-02028, C001-TS-02030, C001-TS-02031, C001-TS-02032 in `fallback_http.rs`, through C001-T-029 and its edge to C001-T-025; §8) |
| C001-TC-024 | C001-TS-1005 | C001-TS-1006, C001-TS-1007, C001-TS-1008, C001-TS-1048, C001-TS-1049, C001-TS-1050, C001-TS-1051, C001-TS-1052, C001-TS-1053, C001-TS-1054, C001-TS-1055 | integration | Module level: `crates/oxigent-core/tests/context_account.rs`. Scenarios as written: `crates/oxigent-core/tests/compaction.rs` | Context windows of the model table; configured thresholds. Module level, which runs no acceptance scenario: the compaction threshold for listed and unlisted models, from the option and from a settings value, capped at the model default, the minimum of 100 000, and after a switch of model. Scenarios as written: models "test-model-1m", "test-model-200k" and an unlisted model, thresholds in the options and in the user settings file, a switch to the fallback model, each checked by whether the next request is a summary request | Module level `OS3`; scenarios `OS3`, `mock-model` | C001-T-026 (module level only; runs no scenario); extended by C001-T-124 (every scenario of the row, in `compaction.rs`, in C001-M-05; §8) |
| C001-TC-025 | C001-TS-01091 | C001-TS-01092, C001-TS-01093, C001-TS-01094, C001-TS-01095, C001-TS-01096, C001-TS-02002, C001-TS-02073, C001-TS-02074, C001-TS-02076, C001-TS-02077, C001-TS-02078, C001-TS-02081 | integration | `crates/oxigent/tests/facade.rs`; compile-fail case in `crates/oxigent/tests/ui/`, compared only in the `msrv` job on the declared toolchain (gate `OXIGENT_PINNED_TOOLCHAIN=1`, C001-T-095; CR-76) | `workspace` relative and missing directories; the option and start-error scenarios of CAP-02 (§8): `Debug` output of the options with a canary key, base-URL, retry-policy and thinking-budget values per example, an invalid `ANTHROPIC_BASE_URL` for `query()` and `Client::connect`. The user-info rows (the last six of C001-TS-02076, the last three of C001-TS-02078; Q-dod017obs-01, 10-spec Round 57) check the shown form with `***@` and that the `Display` and `Debug` texts of the error hold "@" only as part of "***@"; the masked rows now include the malformed values of `errors.md` "URLs in texts", rule 1 (a value without a leading `<scheme>://`, a password holding `@` or white space; the CAP-02 note under C001-TS-02076); they fail on the code as built until the O1 row of C001-T-018 lands. The same file holds the C001-T-114 extension of C001-TC-015 | `OS3`, `mock-api` | C001-T-027 (C001-TS-01091 to C001-TS-01096); extended by C001-T-114 (C001-TS-02002, C001-TS-02073, C001-TS-02074, C001-TS-02076, C001-TS-02077, C001-TS-02078, C001-TS-02081 in the same file; §8); the user-info rows by the O1 follow-up of C001-T-018 (open) |
| C001-TC-026 | C001-TS-01021 | C001-TS-01022, C001-TS-01023, C001-TS-01024, C001-TS-01025, C001-TS-01027, C001-TS-01028, C001-TS-01029, C001-TS-01030, C001-TS-01101, C001-TS-01104, C001-TS-01105, C001-TS-01106 | integration | `crates/oxigent/tests/client_turns.rs`; compile-fail case in `crates/oxigent/tests/ui/` | Base64 PNG, JPEG, GIF and WebP samples; empty and malformed image data. C001-TS-01026 interrupts a turn and runs in C001-TC-028 (D-004, §8) | `OS3`, `mock-api` | C001-T-028 |
| C001-TC-027 | C001-TS-01057 | C001-TS-01017, C001-TS-01058, C001-TS-01059, C001-TS-01060, C001-TS-01062, C001-TS-01063, C001-TS-01064, C001-TS-01065, C001-TS-01066, C001-TS-01067, C001-TS-01068, C001-TS-01069 | integration | `crates/oxigent-core/tests/limits.rs` | Scripted usage per response; max-turns and budget values; `pause_turn` continuations bounded by the limit (C001-TS-01017); fallback lists with unpriced models (C001-TS-01068, through the new edge to C001-T-025, §8) | `OS3`, `mock-model` | C001-T-029 |
| C001-TC-028 | C001-TS-01070 | C001-TS-01026, C001-TS-01047, C001-TS-01050, C001-TS-01054, C001-TS-01056, C001-TS-01071, C001-TS-01072, C001-TS-01073, C001-TS-01074, C001-TS-01075, C001-TS-01076, C001-TS-01077, C001-TS-01078, C001-TS-01079, C001-TS-01080, C001-TS-01081, C001-TS-01082, C001-TS-01083, C001-TS-01084, C001-TS-01085, C001-TS-01107, C001-TS-01108 | integration | `crates/oxigent/tests/interrupt.rs` | `test-tools` delayed tool; clones of one `Client`; the interrupt and cancel rows of C001-TS-01047 with partial messages on (through the new edge to C001-T-024); a cancelled `slow_echo` query (C001-TS-01050); the rows "interrupt while response 1 streams" and "interrupt while a slow_echo call runs" of C001-TS-01054 and the row `error_during_execution` / `aborted_tools` of C001-TS-01056 (§8); a user message "After interrupt" sent while a `slow_echo` call of 60 000 ms runs, then the interrupt (C001-TS-01026, moved from C001-TC-026 by D-004); C001-TS-01074 with its rows `max_tokens` and max-turns 1 only, the spent-budget row removed (Q-budgetrow-01, D-005). The same file holds the C001-T-030 extension of C001-TC-019 | `OS3`, `mock-api`, `paused-clock` | C001-T-030 |

### 4.3 C001-M-03 Permissions, settings and workspace trust
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-029 | C001-TS-0809 | C001-TS-0837 | integration | `crates/oxigent-core/tests/store.rs` | `workspace`. Module level, which runs no acceptance scenario: project-key vectors, two concurrent writers, modes under umask 0022. Scenarios as written: two tenants with their own storage directories started at the same time, a trust record per storage directory, the callback and a stub Bash tool (C001-TS-0809); saved permissions and the trust record, modes 0600 and 0700 under umask 0022 (C001-TS-0837). Its storage-directory scenario with a transcript and CLAUDE.md files runs in C001-TC-074 (§8) | `OS3` (mode bits `unix`); C001-TS-0809 `mock-model` | C001-T-031 (module level only; runs no scenario); extended by C001-T-036 (C001-TS-0809) and C001-T-046 (C001-TS-0837), in the same file; §8 |
| C001-TC-030 | C001-TS-0801 | C001-TS-0802, C001-TS-0803, C001-TS-0804, C001-TS-0805, C001-TS-0806, C001-TS-0807, C001-TS-0810 | integration | `crates/oxigent-core/tests/settings_sources.rs` | `workspace` settings layers; Claude Code files made read-only to prove no write. Module level, which runs no acceptance scenario: the file path of each source (user, project, local, saved-permission file) for the default and a configured storage directory and for a primary working directory and a subdirectory of it; the raw JSON of each loaded layer; a missing file as an empty layer; the Claude Code user-level and managed-policy files never opened. Scenarios as written: the layer rules and keys of each source observed through stub tools (rule 3 of §8), the recording permission handler and the first model request. Its CLI-run scenario runs in C001-TC-088 and its saved-local-update scenario C001-TS-0824 in C001-TC-044 (§8) | `OS3`; the scenarios `mock-model` | C001-T-032 (C001-TS-0810 and the module-level checks); extended by C001-T-035 (C001-TS-0802 to C001-TS-0807) and C001-T-036 (C001-TS-0801), in the same file; §8 |
| C001-TC-031 | C001-TS-0821 | C001-TS-0822, C001-TS-0825, C001-TS-0826, C001-TS-0827, C001-TS-0854 | integration | `crates/oxigent-core/tests/settings_validate.rs` | `schemas` (`settings.schema.json`); one file per invalid-entry kind. Module level, which runs no acceptance scenario: each invalid-entry kind of C001-TS-0821 dropped from the typed layer with one warning of code "settings.invalid_entry" naming the file and the key, each text of C001-TS-0822 giving an empty layer and one warning naming the file, the programmatic layer of C001-TS-0825 parsed into a typed layer. Scenarios as written: deny and allow outcomes through the stub Bash tool and the recording permission handler | `OS3`; the scenarios `mock-model` | C001-T-033 (C001-TS-0827, C001-TS-0854 and the module-level checks); extended by C001-T-035 (C001-TS-0821, C001-TS-0822, C001-TS-0825) and C001-T-036 (C001-TS-0826), in the same file; §8 |
| C001-TC-032 | C001-TS-0812 | C001-TS-0813, C001-TS-0814, C001-TS-0815, C001-TS-0816, C001-TS-0817, C001-TS-0819, C001-TS-0828, C001-TS-0847, C001-TS-02080, C001-TS-02088 | integration | `crates/oxigent-core/tests/settings_merge.rs` | Precedence and list cases; a user settings file whose `env` key sets `HTTPS_PROXY` to a value without a scheme (C001-TS-02088) or `ANTHROPIC_BASE_URL` to "gateway.local" (C001-TS-02080); the trust record of C001-TS-0812 and C001-TS-0817 written as a fixture file (their outcomes do not depend on trust: `model` and `hooks` are no sensitive keys). Its two scenarios that observe a Bash tool result run in C001-TC-053 (§8) | `OS3`; C001-TS-02080 and C001-TS-02088 `mock-api` | C001-T-034; extended by C001-T-036 (C001-TS-0814, C001-TS-0828, C001-TS-0847, in the same file; §8) |
| C001-TC-033 | C001-TS-0833 | C001-TS-0834, C001-TS-0835, C001-TS-0836, C001-TS-0838, C001-TS-0839, C001-TS-0840, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0851, C001-TS-0852, C001-TS-0853, C001-TS-0855 | integration | `crates/oxigent-core/tests/trust.rs` | `test-tools` recording trust handler; `schemas` (`trust-record.schema.json`); a folder reached through a link. The trust decision as a value per row (module level, C001-T-035); the permission outcome of an untrusted folder needs the filter of C001-T-036, which withholds the cloned repository's allow rules (§8) | `OS3`; the permission outcomes `mock-model` | C001-T-035 (C001-TS-0835, C001-TS-0839, C001-TS-0840, C001-TS-0851, C001-TS-0853, C001-TS-0855 and the module-level checks of the trust decision); extended by C001-T-036 (C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852, in the same file; §8) |
| C001-TC-034 | C001-TS-0829 | C001-TS-0830, C001-TS-0831, C001-TS-0832, C001-TS-0843, C001-TS-0848, C001-TS-0849 | integration | Engine-level rows: `crates/oxigent-core/tests/sensitive_keys.rs`. Query-level rows (C001-TS-0830, C001-TS-0843, row 4 of C001-TS-0848, row 4 of C001-TS-0832, row 2 of C001-TS-0849): `crates/oxigent/tests/sensitive_keys.rs`. The `apiKeyHelper` row of C001-TS-0832: `crates/oxigent/tests/key_helper.rs` | Each sensitive key in each project layer; trusted and untrusted runs. The key-helper parts (the "no key helper runs" step of C001-TS-0830, the `apiKeyHelper` row of C001-TS-0832, the key-helper step of the last row of C001-TS-0848) need the key helper of C001-T-050 (§8 "Known weak spots", rule 4); C001-TS-0831 rewrites the file after turn 1 and needs the turn-start reload of C001-T-047 | `OS3` | C001-T-036 (every scenario except C001-TS-0831, without the key-helper parts); extended by C001-T-047 (C001-TS-0831, in C001-M-03) and C001-T-050 (the key-helper parts, with a real script helper, in C001-M-04: the steps of C001-TS-0830 and C001-TS-0848 in `crates/oxigent/tests/sensitive_keys.rs`, the `apiKeyHelper` row of C001-TS-0832 in `crates/oxigent/tests/key_helper.rs`); §8 |
| C001-TC-035 | C001-TS-0722 | C001-TS-0728, C001-TS-0729, C001-TS-0732, C001-TS-0733, C001-TS-0734, C001-TS-07503 | integration | `crates/oxigent-core/tests/rule_grammar.rs` | Module level, which runs no acceptance scenario: grammar table, the parsed rule per example row, the parenthesis rule of C001-IF-011 §2 (`Bash(echo (x))` parses with the specifier `echo (x)`; `Bash(echo ( )` and `Bash(echo ))` refused; Q-ruleparens-01), the star check before the grammar (allow `*`, `Web*` and `Web*(x` ignored; deny or ask `Web*` refused; Q-ratifycode-01), `proptest` arbitrary strings (no panic). Scenarios as written: rule sources in the options, the programmatic layer and the settings files, stub tools under the built-in names, the test tool "deploy", the recording permission handler; the seven rows of C001-TS-0734, the parenthesis and `Web*` rows included; the three allow rules of C001-TS-0729 with the recording diagnostics sink counting one warning per rule; the disallowed-tools rule "Bash(echo (x))" and a stub Bash call "echo (x)" (C001-TS-07503) | `OS3`; the scenarios `mock-model` | C001-T-037 (module level only; runs no scenario); extended by C001-T-119 (every scenario of the row except C001-TS-0729, C001-TS-0734 and C001-TS-07503, in the same file; §8) and C001-T-129 (C001-TS-0729 and C001-TS-0734 as revised, C001-TS-07503, and the parenthesis cases of the module-level grammar table, in the same file, in C001-M-04; §12); rows 5 and 6 of C001-TS-0732 (Bash rules that name a redirection, critic CR-83) run in C001-TC-109 (C001-T-134, M-05; §8, §12) |
| C001-TC-036 | C001-TS-0748 | C001-TS-0749, C001-TS-0750, C001-TS-0751, C001-TS-0784, C001-TS-0785, C001-TS-0799 | integration | `crates/oxigent-core/tests/path_patterns.rs` | Module level, which runs no acceptance scenario: match or no match per example row of the pattern table, `proptest` for the translator. Scenarios as written: rules from settings files, linked directories created per row, the recording permission handler. Its scenario that checks the written file runs in C001-TC-057 (§8) | `OS3`; C001-TS-0784 example blocks `fs-ci` and `fs-cs`; the scenarios `mock-model` | C001-T-038 (module level only; runs no scenario); extended by C001-T-119 (every scenario of the row, in the same file; §8) |
| C001-TC-037 | C001-TS-0735 | C001-TS-0740, C001-TS-0741, C001-TS-0742, C001-TS-0743 | integration | `crates/oxigent-core/tests/bash_rules.rs` | Module level, which runs no acceptance scenario: command table, subcommands and match result per example row, differential check against `bash -c 'printf "%s\n" …'`, `proptest`. Scenarios as written: the stub Bash tool (rule 3 of §8) and the recording permission handler. The same file holds the C001-T-039 and C001-T-120 extensions of C001-TC-005 | `OS3`; the scenarios `mock-model` | C001-T-039 (module level only; runs no scenario); extended by C001-T-120 (every scenario of the row, in the same file; §8) and C001-T-133 (rows 6 and 7 of C001-TS-0743, `LANG=$X make release` and `LANG=C NOT_ON_LIST=1 make release`, in the same file, in C001-M-05; critic CR-93, §12) |
| C001-TC-038 | C001-TS-0744 | C001-TS-0745, C001-TS-0746, C001-TS-0747 | integration | `crates/oxigent-core/tests/bash_readonly.rs` | Module level, which runs no acceptance scenario: the read-only, exclusion, network and redirection decision per example row. Scenarios as written: read-only command set, network commands and redirection targets through the stub Bash tool and the recording permission handler | `OS3`; the scenarios `mock-model` | C001-T-040 (module level only; runs no scenario); extended by C001-T-120 (every scenario of the row, in the same file; §8); rows 7 to 9 of C001-TS-0747 (`>&2`, D-037; redirections only, critic CR-82) run in C001-TC-112 (C001-T-134, M-05; §8, §12) |
| C001-TC-039 | C001-TS-0752 | C001-TS-0753, C001-TS-0754, C001-TS-0755, C001-TS-0756, C001-TS-0757, C001-TS-0759, C001-TS-0760, C001-TS-0761, C001-TS-0787 | integration | `crates/oxigent-core/tests/working_dirs.rs` | `workspace` with added directories and protected names. Module level, which runs no acceptance scenario: the decision per example row. Scenarios as written: stub Read, Write, Edit, Glob, Grep and Bash tools. Its scenario about a CLAUDE.md file in an added directory runs in C001-TC-074 (§8). For the C001-T-135 extension: the rows `/home/u/.bash_aliases` and `/home/u/.bashrc.d/10-path.sh` of C001-TS-0756 under the `workspace` home, which is an additional working directory as the scenario states (D-034) | `OS3`; C001-TS-0787 example blocks `fs-ci` and `fs-cs`; the scenarios `mock-model` | C001-T-041 (module level only; runs no scenario); extended by C001-T-120 (every scenario of the row, in the same file; §8) and C001-T-135 (Q-readonlypaths-01; the two D-034 rows of C001-TS-0756, in the same file, in C001-M-05; rule 4 of §8, §12) |
| C001-TC-040 | C001-TS-0701 | C001-TS-0702, C001-TS-0703, C001-TS-0704, C001-TS-0706, C001-TS-0707, C001-TS-0708, C001-TS-0709, C001-TS-0710, C001-TS-0711, C001-TS-0712, C001-TS-0713, C001-TS-0714, C001-TS-0715, C001-TS-0716, C001-TS-0717, C001-TS-0718, C001-TS-0719, C001-TS-0720, C001-TS-0721 | integration | `crates/oxigent-core/tests/modes.rs` | Each mode with and without the bypass opt-in; module-level outcome per mode and call kind with a root-gated module test (`linux_root_` prefix). Scenarios of the extension: mode sources in the options, programmatic settings, settings files and saved permissions, the recording permission handler, an open `Client` where the scenario uses one. Its scenario that checks the written file content runs in C001-TC-058 (§8) | `OS3`, `mock-model`; C001-TS-0714 and the root row of C001-TS-0721 `linux-root` | C001-T-042 (C001-TS-0701, C001-TS-0719 and the module-level checks); extended by C001-T-121 (every other scenario of the row, in the same file; §8); the `bypassPermissions` rows of Q-bypassunresolved-01 run in C001-T-134's test cases (M-05; §8, §12): rows 4 of C001-TS-0711 and 3 of C001-TS-0712 (`make > $OUT`) in C001-TC-112, rows 5 of C001-TS-0711 and 4 of C001-TS-0712 (65 nested subshells) in C001-TC-110 |
| C001-TC-041 | C001-TS-0723 | C001-TS-0724, C001-TS-0726, C001-TS-0727, C001-TS-0730, C001-TS-0731, C001-TS-0782, C001-TS-0783, C001-TS-01008, C001-TS-03011, C001-TS-03028 | integration | `crates/oxigent-core/tests/decision_order.rs`; C001-TS-01008, C001-TS-03011 and C001-TS-03028 in `crates/oxigent-core/tests/dispatch.rs` | Rules in every layer; denial records; the stage order per example row of C001-TS-0723 and C001-TS-0730 with the ask outcome as a value (module level, C001-T-043); a deny rule on the test tool "echo" and on the custom tool "lookup_order" (C001-TS-01008, C001-TS-03011; §8); module level, which runs no acceptance scenario: bare and scoped deny rules on stub tools filter the tool definitions (C001-REQ-0717). Its spill-file scenario C001-TS-0792 runs in C001-TC-054, and C001-TS-0725, which observes the built-in definitions and the init message's tool list, in C001-TC-067 (§8) | `OS3`, `mock-model` | C001-T-043; extended by C001-T-119 (C001-TS-0723, C001-TS-0730 in `decision_order.rs`; §8) |
| C001-TC-042 | C001-TS-0603 | C001-TS-0604, C001-TS-0605, C001-TS-0606, C001-TS-0607, C001-TS-0608, C001-TS-0609, C001-TS-0610, C001-TS-0611, C001-TS-0612, C001-TS-0613, C001-TS-0614 | integration | `crates/oxigent-core/tests/web_rules.rs` | Stub web tool; the recording connector asserts no connection attempt before approval; for the extension, an untrusted W with the project source (C001-TS-0608) and a user settings file listed in the setting sources (the second row of C001-TS-0609) | `OS3`, `mock-model`, `test-connector` | C001-T-044; extended by C001-T-119 (C001-TS-0608, C001-TS-0609, in the same file, through the new edge C001-T-119 → C001-T-044; §8) |
| C001-TC-043 | C001-TS-0763 | C001-TS-0764, C001-TS-0766, C001-TS-0767, C001-TS-0768, C001-TS-0769, C001-TS-0770, C001-TS-0771, C001-TS-0788, C001-TS-0789, C001-TS-0793, C001-TS-0794, C001-TS-03012, C001-TS-03013, C001-TS-07504, C001-TS-07505, C001-TS-07507, C001-TS-07509, C001-TS-07510, C001-TS-07511, C001-TS-07512, C001-TS-07513, C001-TS-07514 | integration | `crates/oxigent-core/tests/callback.rs` | `test-tools` recording permission handler with scripted answers and changed inputs; a callback that counts its calls for an invalid "lookup_order" input and one that denies every call (C001-TS-03012, C001-TS-03013; §8). Its changed-input scenario C001-TS-0765 runs in C001-TC-050 (§8). Under the `workspace` root, a directory link to an existing directory, a symbolic link on Unix and a directory junction on Windows (no symbolic-link privilege needed), with the file and subdirectory of the note under C001-TS-07504; the recording handler checks the two rules of the one suggested update in order (C001-TS-07504; Q-suggestforms-01, D-008); a callback that answers the first call with allow and its suggestions and every later call with deny, a Read and a stub Write call through the link in turns 1 and 2 (C001-TS-07505); the temporary root canonicalised so that the rows whose forms are equal keep one rule on macOS; the recording handler checks an empty suggestion list and the decision reason for the four ask-rule rows and the protected-path row of C001-TS-07507, a stub Write tool in mode "acceptEdits" (Q-askrulesuggest-01, CR-46). For the C001-T-046 extension: a callback that answers allow with the suggested update, destination changed to "session" (C001-TS-0764, C001-TS-0794); the four rows of C001-TS-0788 each reaching the callback (Q-callbackrows-01, Q-callbackrows-02; D-006, D-007): row 2 in mode "default" with the deny rule `Edit(//work/proj/secrets/**)`, rows 3 and 4 with the block-outside settings applied through the programmatic settings, row 4 with the ask rule "Read(//work/proj/a.txt)". For the C001-T-133 extension (D-012, D-013, D-020 and the parenthesis drop): the recording permission handler, a stub Bash tool and a stub Read tool under the built-in names (rule 3 of §8); allow rules with and without a leading assignment, the assignments-only call `LANG=C` under "Bash(LANG=C)" and "Bash(*)" (rows 14 and 15 of C001-TS-07509, critic CR-93), and the deny or ask rule "Bash(make)" beside "Bash(FOO=bar make)" with the decision reason checked (C001-TS-07509, C001-TS-07510); a callback that answers the first call with allow and its suggestions, destination changed to "session", and deny for every later call, the turn 2 call approved without a callback call and the ordered rule list of turn 1 checked (C001-TS-07511, C001-TS-07513, C001-TS-07514); on Linux and macOS the targets under the real `/tmp` with a file name unique per run (the macOS `/tmp` link to `/private/tmp` gives the two-form rows), `/data` standing for a directory under the temporary root outside W with no link on its path; on Windows two directories with names unique per run directly under `C:\`, in place of `C:\tmp` and `C:\data`, so that no 8.3 short name lies on the path; the files `in.txt`, `a(b.txt`, `a(1).txt`, `a{b}.txt` and `ab.txt` there; the unquoted `$OUT`, the protected `.git/config` target and the text `make ")"` (C001-TS-07512) | `OS3`, `mock-model`; the `@linux`, `@macos` and `@windows` blocks of C001-TS-07511 to C001-TS-07514 on their leg only | C001-T-045; extended by C001-T-046 (C001-TS-0764, C001-TS-0788, C001-TS-0794, in the same file; §8) and C001-T-130 (C001-TS-07504, C001-TS-07505, C001-TS-07507, in the same file, in C001-M-04; §12) and C001-T-133 (C001-TS-07509 to C001-TS-07514, in the same file, in C001-M-05; §8, §12), without rows 1, 6 and 7 of each block of C001-TS-07511 (`make > /tmp/x`, `FOO=bar make > /tmp/x`, `make >&/tmp/x`) and rows 4 and 5 of the every-platform block of C001-TS-07512 (`make >&"$LOG"`, `> out.txt`), which need the words-only matching text of D-019, the `>&WORD` write of D-037 or the redirections-only rule of critic CR-82 and run in C001-TC-112 (C001-T-134; critic CR-90) |
| C001-TC-044 | C001-TS-0772 | C001-TS-0773, C001-TS-0774, C001-TS-0775, C001-TS-0776, C001-TS-0777, C001-TS-0778, C001-TS-0779, C001-TS-0780, C001-TS-0781, C001-TS-0790, C001-TS-0791, C001-TS-0795, C001-TS-0796, C001-TS-0797, C001-TS-0798, C001-TS-0824 | integration | `crates/oxigent-core/tests/updates.rs` | Updates per destination; two child processes saving 50 project updates each at the same time, each recording per save the `permissions.save_failed` warnings and the time taken; the check counts saved rules plus warnings to 100 and each warned save at 5 s or more, so a lock timeout passes and a silent loss fails (C001-TS-0790; Q-ts0790-01, critic CR-55, D-011); a "local" permission update saved by a session with the settings sources [user, project, local] and no `.claude` folder, both folders checked afterwards (C001-TS-0824; §8); stub tools under the built-in names (rule 3 of §8); for the extension, an open `Client` whose user settings file gains a deny rule between turn 1 and turn 2 (C001-TS-0798) | `OS3`, `mock-model` | C001-T-046; extended by C001-T-047 (C001-TS-0798, in the same file; §8) |
| C001-TC-045 | C001-TS-0844 | C001-TS-0845, C001-TS-0846, C001-TS-0856, C001-TS-0857, C001-TS-0858, C001-TS-0859, C001-TS-0860, C001-TS-02090, C001-TS-02091 | integration | `crates/oxigent-core/tests/reload.rs`; Bash-output steps in `crates/oxigent-it/tests/reload_bash.rs` | Settings edited between turns; a broken file; session overlays; an additional directory added after turn 1 (C001-TS-0858); `env` entries rewritten after turn 1: base-URL and marker values that keep their query-start value (C001-TS-0856), `HTTP_PROXY` added with the forwarding mode of the `net` recording proxy (C001-TS-0857), `NO_PROXY` added (C001-TS-0859), `HTTP_PROXY` written into an untrusted project file (C001-TS-0860), the canary proxy URL and a value without a scheme (C001-TS-02090), an empty value restoring the session (C001-TS-02091). In `reload.rs` the turn 2 of C001-TS-0856 and C001-TS-0857 is scripted without the Bash call and asserts their request-routing steps (no request at "127.0.0.1:9666"; the forwarding proxy records each turn 2 request). `reload_bash.rs` runs both scenarios as written, with the Bash calls `echo "[$MARKER]"` (standard output "[v1]") and `echo "[$HTTP_PROXY]"` (standard output "[]") | `OS3`, `mock-model`; C001-TS-0856, C001-TS-0857, C001-TS-0859, C001-TS-0860, C001-TS-02090 and C001-TS-02091 `mock-api` | C001-T-047 (C001-M-03, every step except the Bash-output steps of C001-TS-0856 and C001-TS-0857); extended by C001-T-053 (C001-M-04, `reload_bash.rs`: C001-TS-0856 and C001-TS-0857 with their Bash-output steps) and C001-T-136 (C001-M-06, regression only, no scenario: the Windows letter-case rule of the turn-start proxy merge, unit tests in `crates/oxigent/src/start.rs` and a `#[cfg(windows)]` child-process test in `crates/oxigent/tests/reload.rs`; §11 item 79) |

### 4.4 C001-M-04 Built-in tools
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-046 | C001-TS-0513 | C001-TS-0536, C001-TS-0537, C001-TS-0539, C001-TS-0540, C001-TS-0542, C001-TS-0544, C001-TS-0546, C001-TS-0552, C001-TS-0564 | integration | `crates/oxigent-core/tests/shell_location.rs` | `SHELL` values; a portable Git copy; a fake WSL launcher first on `PATH`; the WSL app-execution alias under `%LOCALAPPDATA%\Microsoft\WindowsApps\`, or a stand-in file there when the image lacks it, configured in two letter cases (C001-TS-0564) | `OS3`; C001-TS-0513 and C001-TS-0544 `unix`; the others `win-gb` (C001-TS-0546 block "Git Bash found") | C001-T-048 |
| C001-TC-047 | C001-TS-0538 | C001-TS-0541, C001-TS-0543, C001-TS-0545, C001-TS-0546 | integration | `crates/oxigent-core/tests/shell_location.rs` (`nogitbash_` group) | A configured path without `bash.exe`; the WSL launcher first on `PATH` | `win-nogb` (C001-TS-0546 block "Bash not offered") | C001-T-048 |
| C001-TC-048 | C001-TS-0505 | C001-TS-0534, C001-TS-0535, C001-TS-0551 | integration | `crates/oxigent-core/tests/process_tree.rs` | Shell with two sleeping children, a stopped child, a SIGTERM-ignoring child; PID existence checks | `OS3`; C001-TS-0551 `unix` | C001-T-049 |
| C001-TC-049 | C001-TS-02014 | C001-TS-02015, C001-TS-02017, C001-TS-02018, C001-TS-02019, C001-TS-02020, C001-TS-02021, C001-TS-02022, C001-TS-02084, C001-TS-01054 | integration | `crates/oxigent/tests/key_helper.rs` | `helpers`; scripted 401 from `mock-api`; the row "the key helper fails 3 times before request 1" of C001-TS-01054 (§8); for C001-TS-02020 the helper `sleep <seconds>; echo key-slow-9d1e` from the key-helper option (9 s and 11 s) and from the `apiKeyHelper` key of the user settings file (11 s), run concurrently on the real clock, the recording sink checked for the warning text naming the credential source and for no record holding "key-slow-9d1e" or the command (Q-keyhelpertext-01, D-009). The same file holds the C001-T-050 extension of C001-TC-015 | `OS3`, `mock-api`; C001-TS-02020 on the real clock (child processes); the C001-TS-01054 row `mock-model` | C001-T-050 |
| C001-TC-050 | C001-TS-0501 | C001-TS-0502, C001-TS-0503, C001-TS-0504, C001-TS-0507, C001-TS-0510, C001-TS-0511, C001-TS-0512, C001-TS-03039, C001-TS-03040, C001-TS-03048, C001-TS-0765 | integration | `crates/oxigent-tools/tests/bash_run.rs` | Commands with exit codes, standard error, large output; short timeouts; for C001-TS-0511 and C001-TS-0512 W with "file.txt" and "other.txt", for C001-TS-0512 W a git repository with one commit and "file.txt" changed in the working tree, `git` and `rg` on `PATH` of every `OS3` leg, the rows with a leading `env` and assignments counted as valid and `env -u FOO diff …` as `command_failed` (Q-envexit-01, D-010); C001-TS-0765 through the session with a permission callback that answers allow with a changed input, the Bash result checked for the changed command's output (§8) | `OS3`; C001-TS-0765 `mock-model` | C001-T-051 |
| C001-TC-051 | C001-TS-0506 | C001-TS-0508 | integration | `crates/oxigent-tools/tests/bash_run.rs` (`#[ignore = "@slow: the scheduled job runs it"]`; tests `bash_run_default_timeout_ts_0506` and `bash_run_a_timeout_above_the_maximum_is_capped_ts_0508`) | Real 120 000 ms default timeout and the 600 000 ms cap | `scheduled` on `OS3` | C001-T-051 |
| C001-TC-052 | C001-TS-0514 | C001-TS-0515, C001-TS-0516, C001-TS-0517, C001-TS-0518, C001-TS-0519, C001-TS-0521, C001-TS-0522, C001-TS-0523, C001-TS-0524, C001-TS-0547, C001-TS-0548, C001-TS-0549, C001-TS-0550, C001-TS-0557, C001-TS-0558, C001-TS-0559, C001-TS-0560, C001-TS-0561, C001-TS-0562, C001-TS-0563, C001-TS-0565, C001-TS-0569 | integration | `crates/oxigent-tools/tests/bash_state.rs`; the missing-working-directory row of C001-TS-0561 in `crates/oxigent-tools/tests/bash_start_dir.rs` | `workspace` with `sub`, added directory, sibling `proj-evil`, symbolic links; `~/.bashrc` and `~/.zshrc`; commands that end the shell, `exec`, kill it, unset or repoint the report variable (C001-TS-0519, C001-TS-0557); timeout and interrupt of a sleeping command (C001-TS-0558); report-file contents per example (C001-TS-0559, C001-TS-0560); a child test process whose temporary directory variables name a fresh empty directory D, with W removed between calls, a non-executable `SHELL` file named `bash` and a configured Git Bash path naming a text file `bash.exe` (C001-TS-0561); `OXIGENT_CWD_FILE` through the `env` option, the `env` settings key, the process environment, `env_unset` and an empty base environment, with a decoy file (C001-TS-0562); two `Client` sessions over W1 and W2 with overlapping commands (C001-TS-0563); a directory, symbolic links (to a file naming W/sub, to an empty file, dangling) and a FIFO put at the report path, with a 10 000 ms timeout asserting that the call ends (C001-TS-0565); W under `%TEMP%` with the `/tmp` mount precondition checked and a mount-form report written by the command (C001-TS-0569) | `OS3`; C001-TS-0515, C001-TS-0548, C001-TS-0550 and the link and FIFO block of C001-TS-0565 `unix`; C001-TS-0547, C001-TS-0569 and the non-UTF-8 block of C001-TS-0559 `win-gb`; the "fails to start" blocks of C001-TS-0561 `unix` and `win-gb`; C001-TS-0549 `fs-ci`; C001-TS-0558, C001-TS-0561 and C001-TS-0563 `mock-model` | C001-T-052 (every scenario of the row except the missing-working-directory row of C001-TS-0561); extended by C001-T-122 (that row, in `bash_start_dir.rs`; rule 4 of §8) |
| C001-TC-104 | C001-TS-0566 | C001-TS-0567, C001-TS-0568 | integration | `crates/oxigent-tools/tests/bash_start_dir.rs` | `workspace` with `sub`; the session's current directory removed or replaced by a regular file by the test between calls, and deleted by the command `rm -rf "$PWD"` in a child test process whose `SHELL` names bash (C001-TS-0566); W/sub removed, then `cd /` (C001-TS-0567); W removed with the session in W or W/sub and a marker path under `<T>` (C001-TS-0568). The same file holds the C001-T-122 extension of C001-TC-052 (the missing-working-directory row of C001-TS-0561) | `OS3`, `mock-model`; the block of C001-TS-0566 where the command deletes its own directory `unix` | C001-T-122 |
| C001-TC-053 | C001-TS-0525 | C001-TS-0526, C001-TS-0527, C001-TS-0528, C001-TS-0529, C001-TS-0531, C001-TS-0532, C001-TS-0533, C001-TS-0553, C001-TS-0554, C001-TS-0555, C001-TS-0556, C001-TS-0818, C001-TS-0820 | integration | `crates/oxigent-tools/tests/bash_env.rs` | `env` option and `env` settings key overlays; NUL and `=` in entries; `printenv FOO` with the `env` key of the user settings file over a host value (C001-TS-0818) and with two concurrent queries whose programmatic settings differ, the host environment checked before and after (C001-TS-0820; §8). Its transcript scenario runs in C001-TC-068 (§8) | `OS3`; C001-TS-0818 and C001-TS-0820 `mock-model` | C001-T-053 |
| C001-TC-054 | C001-TS-03019 | C001-TS-03021, C001-TS-03037, C001-TS-03041, C001-TS-03042, C001-TS-03043, C001-TS-03047, C001-TS-03049, C001-TS-0792 | integration | `crates/oxigent-core/tests/spill.rs` | Oversized tool results; images of supported and unsupported media types; spill files of the current session and of another session read through a stub Read tool under the decision order of C001-T-043, with the recording permission handler (C001-TS-0792; §8). Its persistence-off scenarios run in C001-TC-072 (§8) | `OS3`, `mock-model` | C001-T-054 |
| C001-TC-055 | C001-TS-0401 | C001-TS-0402, C001-TS-0403, C001-TS-0404, C001-TS-0405, C001-TS-0406, C001-TS-0407, C001-TS-0408, C001-TS-0409, C001-TS-0419, C001-TS-0420, C001-TS-0421, C001-TS-0422, C001-TS-0423, C001-TS-0424, C001-TS-0425, C001-TS-0426, C001-TS-0427, C001-TS-0428, C001-TS-0429, C001-TS-03008 | integration | `crates/oxigent-tools/tests/read.rs` | `encodings`; binary-extension list samples; a scripted Read call with input {} through the session (C001-TS-03008; §8) | `OS3`; C001-TS-03008 `mock-model` | C001-T-055 |
| C001-TC-056 | C001-TS-0410 | C001-TS-0411, C001-TS-0412, C001-TS-0413, C001-TS-0414, C001-TS-0415, C001-TS-0416, C001-TS-0417, C001-TS-04501, C001-TS-04502, C001-TS-04503, C001-TS-04504, C001-TS-04505 | integration | `crates/oxigent-tools/tests/read_limits.rs` | Generated files of 1 MB, 400 KB, 5 000 lines; remaining-space values set through the context account | `OS3` | C001-T-056 |
| C001-TC-057 | C001-TS-0430 | C001-TS-0431, C001-TS-0432, C001-TS-0433, C001-TS-0434, C001-TS-0435, C001-TS-0436, C001-TS-0437, C001-TS-0438, C001-TS-0439, C001-TS-0440, C001-TS-0441, C001-TS-0442, C001-TS-0443, C001-TS-0444, C001-TS-0445, C001-TS-0446, C001-TS-0447, C001-TS-0448, C001-TS-0786 | integration | `crates/oxigent-tools/tests/write.rs` | `encodings`; read state per canonical path; a Write call on a case variant of the working directory in `acceptEdits` mode with the recording permission callback, the written file checked (C001-TS-0786; §8) | `OS3`; C001-TS-0786 `fs-ci`, `mock-model` | C001-T-057 |
| C001-TC-058 | C001-TS-0449 | C001-TS-0450, C001-TS-0451, C001-TS-0452, C001-TS-0453, C001-TS-0454, C001-TS-0455, C001-TS-0456, C001-TS-0457, C001-TS-0458, C001-TS-0460, C001-TS-0461, C001-TS-0462, C001-TS-0463, C001-TS-0464, C001-TS-0465, C001-TS-0466, C001-TS-0467, C001-TS-0468, C001-TS-0469, C001-TS-0705 | integration | `crates/oxigent-tools/tests/edit.rs` | `encodings`; counted and uncounted shell reads; Write and Edit calls inside the working directory in `acceptEdits` mode with the recording permission callback, the file content checked (C001-TS-0705; §8) | `OS3`; C001-TS-0705 `mock-model` | C001-T-058 |
| C001-TC-059 | C001-TS-0470 | C001-TS-0471, C001-TS-0472, C001-TS-0473, C001-TS-0475, C001-TS-0476, C001-TS-0477, C001-TS-0478, C001-TS-0762 | integration | `crates/oxigent-tools/tests/glob.rs` | `search-tree` | `OS3` | C001-T-059 |
| C001-TC-060 | C001-TS-0479 | C001-TS-0480, C001-TS-0481, C001-TS-0487, C001-TS-0488, C001-TS-0489, C001-TS-0490, C001-TS-0494, C001-TS-0495, C001-TS-0496, C001-TS-0497, C001-TS-04507, C001-TS-04508, C001-TS-04509, C001-TS-04510 | integration | `crates/oxigent-tools/tests/grep_core.rs` | `search-tree`; a backtracking-prone pattern; `PATH` without `rg`; a copy of the `.gitignore` case in a temporary directory that no git repository encloses, the precondition asserted before the call (C001-TS-04510) | `OS3` | C001-T-060 |
| C001-TC-061 | C001-TS-0482 | C001-TS-0483, C001-TS-0484, C001-TS-0485, C001-TS-0486, C001-TS-0491, C001-TS-0492, C001-TS-0493 | integration | `crates/oxigent-tools/tests/grep_output.rs` | `search-tree`; golden outputs per mode | `OS3` | C001-T-061 |
| C001-TC-062 | C001-TS-0623 | C001-TS-0624, C001-TS-0625, C001-TS-0626, C001-TS-0627, C001-TS-0652, C001-TS-0653, C001-TS-0654, C001-TS-0662, C001-TS-0663, C001-TS-0668, C001-TS-0669, C001-TS-0670, C001-TS-0671 | integration | `crates/oxigent-tools/tests/web_fetch_net.rs` | `net` table; rebinding resolver for C001-TS-0654. Fetch-layer check of the direct path without the opt-in, which runs no acceptance scenario (the scenario as written is in C001-TC-108): `HTTP_PROXY` and `HTTPS_PROXY` naming the recording proxy by an `http://127.0.0.1:<port>` URL, `http` and `https` pages; one pinned connection to 192.0.2.10, 0 proxy requests, no ERR-CFG-021 returned | `OS3`, `test-connector`, `mock-model` | C001-T-062 |
| C001-TC-063 | C001-TS-0628 | C001-TS-0629, C001-TS-0630, C001-TS-0655, C001-TS-0656, C001-TS-0666, C001-TS-0667, C001-TS-0683 | integration | `crates/oxigent-tools/tests/web_fetch_redirect_proxy.rs` | `net` redirect chains, recording proxy and forwarding test proxy; the canary proxy URL with the opt-in (C001-TS-0683). Fetch-layer checks of the opt-in proxy selection, which run no acceptance scenario (the scenarios as written are in C001-TC-108): accepted value forms (`http://127.0.0.1:<port>`, upper-case scheme, user information, path) select the proxy of the URL's scheme; `NO_PROXY` hosts and unset or empty scheme variables take the direct path with the full check; none returns ERR-CFG-021 or `network_failure` | `OS3`, `test-connector`, `mock-model` | C001-T-063 |
| C001-TC-064 | C001-TS-0631 | — | integration | `crates/oxigent-tools/tests/web_fetch_fetch.rs` (`#[ignore = "@slow: the scheduled job runs it"]`; test `web_fetch_fetch_the_300_s_deadline_ts_0631_slow`) | A local server that never finishes the body; real 300 s deadline | `scheduled` on `OS3` (C001-DOD-006), `test-connector` | C001-T-063 |
| C001-TC-065 | C001-TS-0616 | C001-TS-0617, C001-TS-0620, C001-TS-0621, C001-TS-0622, C001-TS-0632, C001-TS-0633, C001-TS-0634, C001-TS-0635, C001-TS-0636, C001-TS-0638, C001-TS-0639, C001-TS-0640, C001-TS-0657, C001-TS-0658, C001-TS-0659, C001-TS-0660, C001-TS-0672, C001-TS-0674, C001-TS-0675, C001-TS-0676, C001-TS-0677, C001-TS-0678, C001-TS-0679, C001-TS-0680, C001-TS-0681, C001-TS-0684, C001-TS-0685, C001-TS-0686, C001-TS-0687, C001-TS-0688, C001-TS-02094 | integration | `crates/oxigent-tools/tests/web_fetch_tool.rs` (tool level); the steps that observe the query (the result subtype of C001-TS-0634, C001-TS-0640, C001-TS-02094) in `crates/oxigent-it/tests/web_fetch_query.rs`, because `oxigent-tools` tests cannot reach the facade (hand-off §5) | `markdown`; `net` pages per media type and status; bodies of 10 485 760 and 10 485 761 bytes with `Content-Length`, chunked and close-delimited framing on the direct path (C001-TS-0672); an `image/png` page with `Content-Encoding: gzip` and a held-back body, the tool result checked for the media-type text and for no "Content coding" (C001-TS-0687; Q-ratifycode-01); the secondary request answered with HTTP 400 and an invalid_request_error, HTTP 500 on every attempt and a connection reset before any header on every attempt, the error kind `network_failure` and the text prefix checked (C001-TS-0688; Q-ratifycode-01); a page server that announces `Content-Length: 10485761` or `20971520` and holds the body back (C001-TS-0674), also with status 404, `image/png` or `Content-Encoding: gzip` (C001-TS-0675); a 1 GiB writer that counts the bytes it writes (C001-TS-0676); the charset labels and byte samples of C001-TS-0636 and C001-TS-0677 to C001-TS-0681, the `replacement` labels `iso-2022-kr` and `hz-gb-2312` included (C001-TS-0678); `Content-Encoding` values `gzip`, `br`, `deflate`, `GZIP`, `gzip, br` with a held-back body (C001-TS-0684) and `identity`, ` Identity `, empty and absent (C001-TS-0685); request-header capture at the page server (the direct row of C001-TS-0686; its proxy row and C001-TS-0673 run in C001-TC-108); in `web_fetch_query.rs`, `mock-api` playing the agent loop: the secondary request answered with HTTP 400 and the result message checked (C001-TS-0634), a callback allowing the first WebFetch call and denying the second within 1 minute (C001-TS-0640), the secondary request answered with HTTP 302 to a second recording server (C001-TS-02094). The same file `web_fetch_tool.rs` holds the C001-T-064 extension of C001-TC-006 | `OS3`, `test-connector`, `mock-model`; C001-TS-0638 and C001-TS-0639 `paused-clock`; the steps in `web_fetch_query.rs` `mock-api` | C001-T-064 (C001-TS-0616, C001-TS-0617, C001-TS-0620 to C001-TS-0622, C001-TS-0632 to C001-TS-0635, C001-TS-0638 to C001-TS-0640, C001-TS-0657 to C001-TS-0660, C001-TS-02094); extended by C001-T-123 (C001-TS-0636, C001-TS-0672, C001-TS-0674 to C001-TS-0681, C001-TS-0684, C001-TS-0685, the direct row of C001-TS-0686, in `web_fetch_tool.rs`; §8) and C001-T-131 (C001-TS-0687, C001-TS-0688, in `web_fetch_tool.rs`, in C001-M-04; §12) |
| C001-TC-066 | C001-TS-0601 | C001-TS-0602, C001-TS-0641, C001-TS-0642, C001-TS-0643, C001-TS-0644, C001-TS-0645, C001-TS-0646, C001-TS-0647, C001-TS-0648, C001-TS-0649, C001-TS-0651, C001-TS-0689, C001-TS-0690, C001-TS-0691, C001-TS-0692 | integration | `crates/oxigent-tools/tests/web_search.rs` (tool level, C001-TS-0690 and C001-TS-0692 included); the query-level scenarios and steps (C001-TS-0601, C001-TS-0602, the result subtype of C001-TS-0648, C001-TS-0651, C001-TS-0689, C001-TS-0691) in `crates/oxigent-it/tests/web_search.rs` (hand-off §5) | Scripted server-side search results; 201 calls in one response; the five answers of C001-TS-0690: HTTP 400 (kind `server_tool_unavailable` and the text "Web search is unavailable: <message>" checked); status 200 with one `web_search_tool_result` block holding the error_code "unavailable", and an empty result block then the error blocks `too_many_requests` and `max_uses_exceeded` (kind `network_failure`, the text "The search failed: <first error_code>" checked); two results then a `max_uses_exceeded` error block, and a `too_many_requests` error block then one result (no error result, the result lines checked, no error code in the text) (Q-websearcherr-01; critic CR-43); the recorded secondary request's tool list, exactly one tool with type "web_search_20250305" and name "web_search" (C001-TS-0692; critic CR-50); in `oxigent-it`, `mock-api` playing the agent loop and the secondary requests with scripted usage: a page server for the WebFetch call of C001-TS-0651; the search request answered with HTTP 500 and a connection reset before any header on every attempt and with HTTP 403 and a permission_error, kind `network_failure`, the text prefix and the result subtype checked (C001-TS-0689); a two-turn `Client` session whose turn 2 holds one WebSearch call (C001-TS-0691; Q-ratifycode-01) | `OS3`, `mock-model`; the scenarios and steps in `oxigent-it` `mock-api`, C001-TS-0651 also `test-connector` | C001-T-065; extended by C001-T-131 (C001-TS-0690 and C001-TS-0692 in `oxigent-tools`, C001-TS-0689 and C001-TS-0691 in `oxigent-it`, in C001-M-04; §12) |
| C001-TC-067 | C001-TS-03025 | C001-TS-01036, C001-TS-03026, C001-TS-03027, C001-TS-03029, C001-TS-03030, C001-TS-03031, C001-TS-03034, C001-TS-0498, C001-TS-0725 | integration | `crates/oxigent/tests/tool_set.rs`; C001-TS-03034 through the dispatcher in `crates/oxigent-tools/tests/tool_classes.rs` (hand-off §5) | Built-in schemas of C001-IF-013 compiled once; versioned descriptions; the init message of a one-shot query with the default tool set and the custom tool "echo" (C001-TS-01036; §8); each built-in handler wrapped so a call takes 300 ms and records its start and end, two consecutive calls per built-in (C001-TS-03034); the deny rules "WebSearch" and `WebFetch(domain:example.com)` with the default tool set, the tool definitions of the first model request and the tools of the init message checked (C001-TS-0725; Q-ratifycode-01, §8) | `OS3` (C001-TS-0498 per platform, also in `win-nogb`); C001-TS-01036 and C001-TS-0725 `mock-model` | C001-T-066; extended by C001-T-131 (C001-TS-0725, in `tool_set.rs`, in C001-M-04; §12) |
| C001-TC-102 | C001-TS-0682 | — | unit | `crates/oxigent-tools/src/web_fetch/proxy.rs` (`#[cfg(test)]` module) | Merged environments per example (the canary proxy URL, a value without a scheme, an `ftp` URL); recording connector; Display and Debug output of the error checked for the hidden strings | `OS3`, `test-connector` | C001-T-063 |
| C001-TC-108 | C001-TS-0661 | C001-TS-0664, C001-TS-0665, C001-TS-0673, C001-TS-0686, C001-TS-0693 | integration | `crates/oxigent-it/tests/web_fetch_proxy_paths.rs` | `net` table; the page server over HTTP and over TLS with the test root certificate; the recording proxy and the forwarding test proxies P1 and P2; proxy variables per example by an `http://127.0.0.1:<port>` URL, by an upper-case `HTTP` scheme with user information and the path "/", unset and empty; `NO_PROXY` per example; `mock-api` playing the agent loop with one WebFetch call and recording the secondary request; every run of C001-TS-0661, C001-TS-0664 and C001-TS-0665 asserts no ERR-CFG-021 in the query stream or a tool result and no `network_failure` tool result. For the extension, with the proxy opt-in and a forwarding test proxy in `HTTP_PROXY` or `HTTPS_PROXY`: bodies of 10 485 760 and 10 485 761 bytes "a" with chunked transfer coding and one with `Content-Length: 20971520`, over `http` and `https`, the proxy's record (one request or one CONNECT) and the `too_large` result checked (C001-TS-0673); request-header capture at the forwarding test proxy (the proxy row of C001-TS-0686). For the C001-T-131 extension, with the proxy opt-in: `HTTP_PROXY` holding an `http` URL with the user name "u-canary", the password "s3cret", the host 127.0.0.1 and a closed port, and `HTTPS_PROXY` holding the same user information for a test proxy that answers every `CONNECT` with 407 (the URLs written out only in the test code); the tool result checked for kind `network_failure` and the prefix "Fetch failed: proxy 127.0.0.1: ", and the tool result, every query-stream item and every request recorded by `mock-api` searched for "s3cret" and "u-canary" (C001-TS-0693; critic CR-50) | `OS3`, `test-connector`, `mock-api` | C001-T-064 (C001-TS-0661, C001-TS-0664, C001-TS-0665: the first task with the WebFetch tool and its secondary request, built on the networking of C001-T-062 and C001-T-063, which keep the fetch-layer checks in C001-TC-062 and C001-TC-063); extended by C001-T-123 (C001-TS-0673 and the proxy row of C001-TS-0686, in the same file; hand-off §5, §8) and C001-T-131 (C001-TS-0693, in the same file, in C001-M-04; §12) |

### 4.5 C001-M-05 Sessions, compaction and prompts
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-068 | C001-TS-0901 | C001-TS-0902, C001-TS-0903, C001-TS-0904, C001-TS-0905, C001-TS-0907, C001-TS-0908, C001-TS-0910, C001-TS-0911, C001-TS-01088, C001-TS-01089, C001-TS-0530, C001-TS-0947, C001-TS-0948 | integration | `crates/oxigent-core/tests/transcript.rs`; C001-TS-0948 (`@unit`) at module level, in a `#[cfg(test)]` module of the start code that resolves the storage directory (its three rows, the resume of a valid UUID included, in C001-T-067); the module-level checks (a) to (d) below in `transcript.rs`; C001-TS-0530 in `crates/oxigent/tests/bash_env.rs` | `schemas` (`transcript-record.schema.json`); C001-TS-0908 without its compaction summary: a session of 3 turns with tool calls and a denied call, every line parsed and validated; its compaction-summary part runs in C001-TC-075, and C001-TS-0906 and C001-TS-0909 run in C001-TC-070 (D-016, Q-sessionscenarios-01; §8); the session directory path occupied by a regular file and the transcript replaced by a directory after request 1 (C001-TS-01088, C001-TS-01089), under a temporary storage directory set with the storage-directory option; a canary in the `env` option with diagnostics at the most detailed level and a Bash call "true", the transcript searched (C001-TS-0530; §8); a Client session whose `sessions/` path is a regular file at turn 1, removed before turn 2 (C001-TS-0947); a test-injected home resolver that returns no home directory, with a new session, a resume of a valid UUID and persistence off (C001-TS-0948). Module level, which runs no acceptance scenario (C001-IF-010 §1, C001-IF-009; `architecture.md` §6.2): (a) a leftover file replaced at retry: the setup of turn 2, after a turn 1 that ended with `turn_setup_failed`, finds at the transcript's path a file that is no transcript (C001-IF-010 §4), once an empty file and once a file holding only a cut `session_start` line (the first 30 bytes of that session's `session_start` record, without `\n`); it removes that file and creates the transcript, whose first line is a complete `session_start` record and which holds none of the old bytes; a file whose first line is a complete `session_start` record is kept; (b) a cut final line removed before the next append: a transcript whose last line is the first 40 bytes of a `user` record without `\n`, written by the test as a kill or a failed append leaves it; the next append removes those bytes, the new record starts on a line of its own, and every line then parses as one record valid against the schema; (c) the prompt record before the history: in a session whose transcript exists after turn 1 ("first"), the test makes the transcript read-only (the read-only attribute on Windows, mode 0400 on Linux and macOS; the test is not run as root, as for C001-TS-0946), so the append of turn 2's prompt record ("second") fails; no production seam is added (critic CR-31); turn 2 ends with subtype `error_during_execution` and terminal reason `turn_setup_failed`, and the mocked model client receives no request for it; with the transcript made writable again before turn 3, turn 3 ("third") sends one request whose messages hold turn 1's messages and "third" and no message "second", and the transcript holds no record with the text "second"; (d) the lock kept after a failed setup: the first turn's setup of a new persisted session takes its session lock and then fails on the transcript, whose path an empty directory occupies; while the session stays open, an exclusive `try_lock` that the test takes on the session lock file fails; the test removes the directory, and the next turn's setup succeeds without opening the lock file again (a second open and lock in the same process would fail, since locks are per open file) and creates the transcript; the test's `try_lock` still fails until the session is closed and succeeds after it. The CAP-01 harness default of persistence off (§2, critic CR-68) is set by this task | `OS3`, `mock-model` | C001-T-067 |
| C001-TC-069 | C001-TS-0912 | C001-TS-0913, C001-TS-0914, C001-TS-0915, C001-TS-0923, C001-TS-0924, C001-TS-0925, C001-TS-0926, C001-TS-0927, C001-TS-0936, C001-TS-0937, C001-TS-0938 | integration | `crates/oxigent-core/tests/session_lookup.rs` | Two processes on one session; Claude Code session files present. Module level, which runs no acceptance scenario (C001-IF-010 §4): (e) a file that is no transcript: in the `sessions/` directory of "/work/proj", beside the transcript of session S, the files `<U>.jsonl` (empty) and `<V>.jsonl` (only the first 30 bytes of a `session_start` record, without `\n`), both with a later modification time than S; a resume of U and a resume of V each fail with `Error::SessionNotFound` before any request; a continue in "/work/proj" takes S (its init message carries the ID of S); with S removed, a continue starts a new session, and with the require-existing-session option it fails with `Error::SessionNotFound`; no lookup creates `<U>.lock` or `<V>.lock`. The lock and lookup-failure checks of C001-T-068 steps 4 and 5 sit beside it | `OS3`, `mock-model` | C001-T-068 |
| C001-TC-070 | C001-TS-0916 | C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0921, C001-TS-0922, C001-TS-0940, C001-TS-0941, C001-TS-0942, C001-TS-0943, C001-TS-0944, C001-TS-0945, C001-TS-0946, C001-TS-0906, C001-TS-0909 | integration | `crates/oxigent-it/tests/resume.rs` | Sessions recorded in one directory and resumed from another; recorded directory removed or changed; a session whose transcript ends with an unanswered Bash call, resumed and continued with an empty directory at its lock-file path or with a read-only transcript (C001-TS-0946). C001-TS-0906 (moved from C001-TC-068 by D-016, Q-sessionscenarios-01): the test binary of `resume.rs` re-executed as the child (`std::env::current_exe()` with an exact test-name filter and an environment variable that selects the child role), which runs a scripted 5-turn session with tool calls through the mocked model client, whose answers come with delays (50 ms per response on the real clock), and writes, on its standard output, one line per transcript record whose append has returned; the parent kills it with `std::process::Child::kill` (SIGKILL on Linux and macOS, `TerminateProcess` on Windows) at a seeded random point drawn between the child's first reported record and its expected end (C001-NFR-008 Method, note under C001-TS-0906); each run records from the child's exit status whether the child was still running at the kill (killed, not its own exit with status 0) and draws a new point when it was not; the parent resumes the session and compares the restored history with the reported records; the report counts the kills that fell inside the run; the seed of a failing run is printed. The 200-run loop (200 kills inside the run per platform) is `#[ignore = "nfr"]` in the default test jobs and runs in the `nfr` job on `OS3`, as C001-TC-096 does; a smoke run of 5 iterations of the same test stays in the default `test` job (critic CR-32; times in §1). C001-TS-0909 (moved by D-016): the transcript of session S followed by the first 40 bytes of a `user` record without `\n`, written by the test as a kill leaves it; one resumed turn, then a second resume | `OS3`, `mock-model`; C001-TS-0906 with real child processes, its 200-run loop in the `nfr` job | C001-T-069 |
| C001-TC-071 | C001-TS-0928 | C001-TS-0929, C001-TS-0930, C001-TS-0931 | integration | `crates/oxigent-core/tests/fork.rs` | A recorded session to fork | `OS3`, `mock-model` | C001-T-070 |
| C001-TC-072 | C001-TS-0932 | C001-TS-0933, C001-TS-0934, C001-TS-0935, C001-TS-03020, C001-TS-03038 | integration | `crates/oxigent-core/tests/persistence_off.rs` | Persistence off; spill directory per query; an image and a 60 000-character text returned by "lookup_order" (C001-TS-03020, C001-TS-03038; §8) | `OS3`, `mock-model` | C001-T-071 |
| C001-TC-073 | C001-TS-1101 | C001-TS-1102, C001-TS-1103, C001-TS-1104, C001-TS-1105, C001-TS-1106, C001-TS-1107, C001-TS-1108, C001-TS-1109, C001-TS-1110, C001-TS-1111, C001-TS-1132 | integration | `crates/oxigent-core/tests/system_prompt.rs` | Golden system prompts per option set; environment block with fixed date and platform | `OS3`, `mock-model` | C001-T-072 |
| C001-TC-074 | C001-TS-1112 | C001-TS-1113, C001-TS-1114, C001-TS-1115, C001-TS-1116, C001-TS-1117, C001-TS-1118, C001-TS-1119, C001-TS-1120, C001-TS-1121, C001-TS-1122, C001-TS-1123, C001-TS-1124, C001-TS-1125, C001-TS-1126, C001-TS-1127, C001-TS-1128, C001-TS-1129, C001-TS-1130, C001-TS-1131, C001-TS-1133, C001-TS-1134, C001-TS-1135, C001-TS-02054, C001-TS-0758, C001-TS-0808 | integration | `crates/oxigent-core/tests/project_context.rs`; C001-TS-02054 in `crates/oxigent-it/tests/context_prefix.rs` | CLAUDE.md files at every level, comments, subdirectory files, malformed files; a three-request session with a CLAUDE.md file against `mock-api` (C001-TS-02054); a CLAUDE.md file in an added directory (C001-TS-0758); the storage-directory option with CLAUDE.md files, a trust handler, a callback answering with updates and one Bash call (C001-TS-0808; §8) | `OS3`, `mock-model`; C001-TS-02054 `mock-api` | C001-T-073; extended by C001-T-124 (C001-TS-02054 in `context_prefix.rs`, C001-TS-0758 and C001-TS-0808 in `project_context.rs`; §8) |
| C001-TC-075 | C001-TS-1001 | C001-TS-1002, C001-TS-1003, C001-TS-1004, C001-TS-1009, C001-TS-1010, C001-TS-1011, C001-TS-1012, C001-TS-1013, C001-TS-1014, C001-TS-1015, C001-TS-1016, C001-TS-1033, C001-TS-1034, C001-TS-1035, C001-TS-0908 | integration | `crates/oxigent-core/tests/compaction.rs` | Scripted usage crossing the threshold; summary responses. The compaction-summary part of C001-TS-0908 (D-016, Q-sessionscenarios-01; the rest of the scenario runs in C001-TC-068, §8): a session of 3 turns with tool calls and a denied call whose scripted usage crosses the threshold in turn 2, so that a summary request runs and the transcript holds the compaction record; when the session ends, every line of the transcript parses as one JSON object valid against `transcript-record.schema.json` through `schemas`. The same file holds the C001-T-124 extension of C001-TC-024 (§8) | `OS3`, `mock-model` | C001-T-074 |
| C001-TC-076 | C001-TS-1017 | C001-TS-1018, C001-TS-1019, C001-TS-1020, C001-TS-1021, C001-TS-1022, C001-TS-1023, C001-TS-1024, C001-TS-1025, C001-TS-1026, C001-TS-1027, C001-TS-1028, C001-TS-1029, C001-TS-1030, C001-TS-1031, C001-TS-1032 | integration | `crates/oxigent-core/tests/compaction_rebuild.rs` | Recent files read and written before compaction | `OS3`, `mock-model` | C001-T-075 |
| C001-TC-077 | C001-TS-1036 | C001-TS-1037, C001-TS-1038, C001-TS-1039, C001-TS-1040, C001-TS-1041, C001-TS-1042, C001-TS-1043, C001-TS-1044, C001-TS-1045, C001-TS-1046, C001-TS-1047 | integration | `crates/oxigent-core/tests/compaction_failures.rs` | Prompt-too-long responses; failing summary requests | `OS3`, `mock-model` | C001-T-076 |
| C001-TC-109 | C001-TS-07508 | C001-TS-07515, C001-TS-07516, C001-TS-07517, C001-TS-07518, C001-TS-07519, C001-TS-07522, C001-TS-07523; rows 5 and 6 of C001-TS-0732 | integration | `crates/oxigent-core/tests/bash_matching.rs` | `workspace` with the directory `build`, the file `x` and the file `f` in W; rules from the options, for rows 5 and 6 of C001-TS-0732 from the programmatic settings; the recording permission handler; the recording diagnostics sink, which counts the `permissions.rule_never_matches` warnings: none on any row of C001-TS-07515, one naming the rule on rows 5 and 6 of C001-TS-0732 (critic CR-83); a stub Bash tool under the built-in name (rule 3 of §8), so that a denied or asked call starts no process and the `build` check holds (also for row 5 of C001-TS-07508, `echo hi >&$(rm -rf build)`, D-037); the bypass opt-in for the `bypassPermissions` rows of C001-TS-07519; the decision reason checked on the ask rows (C001-TS-07519 row 6, C001-TS-07522 row 12); for C001-TS-07516 and C001-TS-07518 a callback that answers the first call with allow and its suggestions, destination changed to "session", and deny for every later call, the same call repeated in turn 2. Rows 2 and 3 of C001-TS-07518 (D-041, Q-ts07518rows-01): `$(make)` in the initializer of an arithmetic `for` and in a `case` pattern, `ls` in the body; the suggested rules checked in order (`Bash(for ((i = $(make); i < 1; i++)))`, then `Bash(make)`; `Bash(make)` alone) and no rule for `ls`; the stub Bash tool starts no `make`. The rows of Q-subscripttest-01 (critic CR-79): rows 13 and 14 of C001-TS-07515 (`sed`, `awk` under their wildcard rules) run silently, row 7 of C001-TS-07516 suggests the exact `declare` rule. Module level, which runs no acceptance scenario: the matching text, the unquoted matching text and the subcommand list per row through the analysis entry point that C001-TC-037 calls (D-019, D-024, D-027, D-030, D-036); `never_matches` per example of C001-IF-011 §3 "Bash rules that name a redirection", `Bash((( n > 1 )))` and `Bash(<<< $((n)))` kept. Written before the fix (C001-IF-011 §11): the rows that D-019, D-024, D-027, D-030 and D-036 name fail on the code as built | `OS3`, `mock-model` | C001-T-134 (split from C001-T-133, Q-t133split-01) |
| C001-TC-110 | C001-TS-07520 | Row 5 of C001-TS-0711 and row 4 of C001-TS-0712 | integration | `crates/oxigent-core/tests/bash_nesting.rs` (own test binary, because a stack overflow aborts the whole binary) | Commands generated per kind of the outline at 10 000, 64 and 65 levels, or at the lowered bound and the bound plus one when the task lowers it (note under C001-AC-0729.1); rows 16 and 17 of C001-TS-07520 generated as 40 subshells around `echo $( … )` whose body holds 40 more, unquoted and inside double quotes (81 levels over two texts; critic CR-80), run in the debug build on a thread with a 2 MiB stack (`std::thread::Builder::stack_size`) that runs the session's permission check; rows 18 and 19 of C001-TS-07520 generated as 8 and 9 nested `case x in a) …;; esac` commands with no subshell around them, 64 and 72 levels at 8 levels per `case` (D-040, Q-casenesting-01), or, when the task lowers the bound, the largest number of nested `case` commands that fits it and one more (note under C001-AC-0729.1), on the same 2 MiB stack; an open `Client` whose next turn completes with a result message; the directory `build` in W; stub Bash tool. For row 5 of C001-TS-0711 and row 4 of C001-TS-0712: the bypass opt-in, mode `bypassPermissions`, `echo hi` in 65 subshells, with no rule (runs silently) and with the deny rule `Bash(*echo hi*)` (denied) (Q-bypassunresolved-01). Test-first confirmation run (D-031, suspected; C001-IF-011 §4.1; critic CR-38): before the fix, one test per kind of nesting of §4.1 (subshells, groups, `if`, `while`, function bodies, `$( ( … ) )`, `[[ ( … ) ]]`, interleaved `case`) runs the analysis of a 10 000-level command of that kind, and one test per form of 64 levels inside each of `MAX_DEPTH` nested substitutions (unquoted, inside double quotes, and in the operand of `${x:-$( ( … ) )}`) runs that analysis, each on a thread with a 2 MiB stack. Because a stack overflow aborts the whole test binary, each of these tests runs in its own process: a parent test re-executes the test binary (`std::env::current_exe()` with `--exact` and the child test's name, and an environment variable that selects the child role, as C001-TC-070 does; a child test does nothing when that variable is not set) once per child and reads the child's exit status, or the step runs one `cargo test … -- --exact <name>` per test. The run is made in a debug and in a release build, and the task report records one table of kind or form × build × outcome (passed, stack overflow, other failure). After the fix the same tests pass, and a test at the bound for each kind and form on the same stack (64 levels pass, 65 are unparseable, the bound spread over nested substitutions included; for nested `case` commands, 8 pass and 9 are unparseable, D-040), each run in its own process the same way, stays as a module-level check. D-040 analysis time: the debug and the release run each print the analysis time of 8 nested `case x in a) …;; esac` commands and of 7 steps of `( case x in a) …;; esac )`, for the record that the C001-M-05 exit of §8 names | `OS3`, `mock-model`; the release-build run in the step `cargo test --release -p oxigent-core --test bash_nesting` of the `test` job (§7) | C001-T-134 |
| C001-TC-111 | C001-TS-07524 | C001-TS-07525, C001-TS-07526, C001-TS-07527 | integration | `crates/oxigent-core/tests/bash_readonly_eval.rs`; the confirmation group `shell_confirm_` in the same file | The files `a.txt`, `Cargo.toml` and `notes.txt` in W; the three-line here-document commands of C001-TS-07526; `.claude/settings.json` checked absent after each row of C001-TS-07527; stub Bash tool, recording permission handler; for the suggestion outlines (C001-TS-07524, row 1 of C001-TS-07526) the callback that answers the first call with allow and its suggestions and deny later. Test-first confirmation run (D-023, suspected; C001-IF-011 §5 code note step 1; critic CR-37): before the fix, the `shell_confirm_` tests run forms of items 2 and 3 of C001-IF-011 §5 "Words the shell evaluates" in the real shell (`printf -v`, `printf '%d'` with a subscript operand, `[ -v 'a[…]' ]`, `[[ 'a[…]' -eq 0 ]]`, `(( … ))`, an arithmetic `for`) and the two `unset` forms of C001-IF-011 §4.2 "Evaluating subcommands" item 3, `unset 'a[$(…)]'` and `a=(1); unset 'a[$(…)]'`, each subscript holding a command substitution that creates a marker file under the test's temporary directory. The shell of each leg is named: bash is the `bash` first on `PATH` of the leg (on `win-gb` the runner's Git Bash as C001-COMP-016 locates it) and zsh the `zsh` first on `PATH`; each test prints the shell's path and the first line of its `--version` output, and the task report records both per leg. Per form and shell the test records whether the marker appeared. A form that runs its substitution passes. Where a form that §5 lists for that shell does not run its substitution (for example in an older bash), the test records that outcome and prints a notice instead of failing, and the task report raises it to the conductor, until the D-023 defect record decides that form for that shell; from then on the test asserts the decided outcome. The two `unset` forms are not §5 forms and follow D-039, which decided them (the subcommand may evaluate the subscript and counts as evaluating whatever the outcome; C001-IF-011 §4.2 item 3), so neither waits for the D-023 record: on `win-gb` the test asserts that `a=(1); unset 'a[$(…)]'` creates the marker in Git Bash (bash 5.2.26, the shell that item names); the outcome of `unset 'a[$(…)]'` is recorded, never asserted, with the shell's `--version` line on every leg, and so is the outcome of the array form on every other leg. The tests stay in the suite as the evidence for the rows of C001-TS-07524 | `OS3`, `mock-model`; `shell_confirm_`: bash (the first on `PATH`) on `unix`, Git Bash on `win-gb` (names prefixed `gitbash_`, filtered out in `win-nogb`), zsh where it is on `PATH` (macOS legs; elsewhere skipped with a printed notice) | C001-T-134 |
| C001-TC-112 | C001-TS-07534 | C001-TS-07535; rows 7 to 9 of C001-TS-0747; rows 1, 6 and 7 of each block of C001-TS-07511; rows 4 and 5 of the every-platform block of C001-TS-07512; row 4 of C001-TS-0711 and row 3 of C001-TS-0712 | integration | `crates/oxigent-core/tests/bash_redirect_targets.rs` | Mode "acceptEdits"; W with `.git/hooks/pre-commit` (checked unchanged, also for row 11 of C001-TS-07534, `echo hi >&.git/hooks/pre-commit`, D-037) and the `workspace` home with `.ssh/id_ed25519`, the shell's HOME being the runtime's home directory; the deny rule "Read(~/.ssh/**)" for its row; the allow rules "Bash(echo *)" and "Bash(cat *)" (C001-TS-07535) and `W/f` checked absent; the decision reason checked on the protected-path rows; stub Bash tool, recording permission handler. For the rows of C001-TS-0747 (`>&2` in mode "default"; `make && > out.txt` under the allow rule "Bash(make)" and `> out.txt`, both in mode "acceptEdits", critic CR-82): the empty suggestion list checked on row 9. For the rows of C001-TS-07511 and C001-TS-07512 that need the D-019 words-only text, the `>&WORD` write of D-037 or the redirections-only rule (critic CR-90): mode "default", the data of the C001-T-133 extension of C001-TC-043 (the callback that answers the first call with allow and its suggestions, destination changed to "session", and deny for every later call; the ordered rule list of turn 1 checked; on Linux and macOS the targets under the real `/tmp` with a file name unique per run, so the macOS `/tmp` link gives the two-form rows; on Windows a directory with a name unique per run directly under `C:\` in place of `C:\tmp`); the unquoted `"$LOG"` WORD and the target `out.txt` with an empty list checked. For row 4 of C001-TS-0711 and row 3 of C001-TS-0712: the bypass opt-in, mode `bypassPermissions`, `make > $OUT` with no rule (runs silently) and under the deny rule "Bash(make)" (denied) (Q-bypassunresolved-01). Module level, which runs no acceptance scenario: zsh, where it is on `PATH`, writes `f` for `echo x >! f` (the premise of rows 4 to 6 of C001-TS-07535, D-032); skipped with a printed notice elsewhere; the `>&WORD` forms of C001-IF-011 §4.6 (duplication, move form, close, write, `<&WORD`, a WORD that is not literal) as file accesses or none, test first (D-037) | `OS3`, `mock-model`; the `@linux`, `@macos` and `@windows` blocks of C001-TS-07511 on their leg only | C001-T-134 |
| C001-TC-113 | C001-TS-07537 | C001-TS-07538, C001-TS-07539, C001-TS-07540, C001-TS-07541, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-07545 | integration | `crates/oxigent-it/tests/bash_shell_paths.rs` | `<T>` (`cygpath -m /tmp`) and `<G>` (`cygpath -m /`) computed by the test through the runner's Git Bash in the session's environment, upper-case drive letter; when `<T>` holds an 8.3 short name, the resolved-form rule (`cygpath -m -l`) added after each expected rule below `<T>` (note under C001-AC-0773.1); `<T>` is the runner's real temporary directory, so every file there carries the prefix `<U>` unique to the test (`oxi-`, scenario number, example row and process ID; note under C001-AC-0773.1; critic report check 3) and tests that run at the same time share no file: `<T>/<U>-in.txt` created by each row that reads it, `<T>/<U>-out` checked absent before and after each row, both removed at the end; `W/a.txt`; HOME set through the `env` option or removed through `env_unset`, its directories (`/srv/h`, `/srv/h/notes`, `/home/u`) standing for directories under the temporary root outside W, and on Windows `C:\oxi-h` a directory with a name unique per run directly under `C:\`; for Windows row 3 of C001-TS-07538 the test first reads `a.txt` through `\\localhost\C$\<that directory>` and fails, without skipping, when the administrative share cannot be reached, because the row would then ask for the path being outside the working directories, not for the UNC rule; a recording wrapper, the helper binary `gitbash-recorder` of `crates/oxigent-it/src/bin/`, named by the Git Bash path option, that appends each start with its arguments to a log file and runs the real Git Bash, and a mode of it that exits with status 1 for the session query (C001-TS-07543, C001-TS-07542), and a mode that answers the session query itself with exit status 0 and runs the real Git Bash for every other start (C001-TS-07545; D-038, Q-mountparse-01): its standard output is the byte `H`, `/c/oxi-h` and a NUL byte, then the mount lines of the row, each ended by a line feed, read from a file that the test writes per row and names to the wrapper as it names the log file, byte for byte as the table cells give them (the `\\040` of row 2 written as the four characters `\040`; row 6 writes the root line and the line `none /oxi-n ntfs binary 0 0`, which the parser skips, row 7 the two lines of rows 4 and 5, so that its `~/x` has no `HOME` although the output holds the `HOME` record; CR-98), so no row depends on the runner's `/proc/mounts`; for rows 6 and 7 of C001-TS-07537 (D-038) the target `/cygdrive/c/oxi-deny/<U>-out`, with `C:\oxi-deny` and `<G>/cygdrive` checked absent before and after each row; stub Bash tool (the session query is the engine's, C001-IF-011 §8); the callback that answers the first call with allow and its suggestions and deny later for C001-TS-07541 and C001-TS-07544, a denying callback for C001-TS-07542, rows 6 and 7 of C001-TS-07537 and every row of C001-TS-07545, so no row writes a file. Module level, which runs no acceptance scenario (C001-IF-011 §8 "Git Bash paths without a drive", item 3; critic CR-36), in the same file, written and run in `win-gb` before the fix, the outcomes recorded in the task report: (f) `gitbash_session_query_format` starts the runner's real Git Bash as item 3 states (the session's environment, `--noprofile --norc`, `BASH_ENV` and `ENV` removed, an empty standard input) with the fixed script of the session query, and checks its standard output, asserting only what item 3 requires (critic CR-46): the record kinds (with `HOME` set through the `env` option to a directory `<T>/<U> h`, whose name holds a space, an `H` byte, a value that ends with `<U> h` and a NUL byte, read whole; with `HOME` removed through `env_unset`, either a `U` byte and a NUL byte or an `H` record with the value Git for Windows sets, the test printing which); the order, `HOME` record first and the mount table after it; for each mount line with at least six space-separated fields, its last four fields: a type, an options field and two numbers; no line that more than one split of item 3 fits; an entry for `/`; and a space inside the Windows path or the mount point written either as it is or as `\040` (D-038). For the task report, the test prints, without asserting, the line of `/` and, with `TMP` and `TEMP` of the session's environment set to a directory `<T>/<U> t`, the `/tmp` line with its options; `<T>` is the output of `cygpath -m /tmp`, whatever that mount is. The parser of the output checks, on fixed texts in its own module-level test, the escapes `\040`, `\011`, `\012` and `\134` decoded after the split, a line with fewer than six fields and a line that no split fits (both skipped), and a line that two splits fit (no table; Q-mountparse-01). The test prints the whole output with its NUL bytes made visible. A difference from item 3 fails the test, and the task reports it to the conductor as a defect of C001-IF-011 before the mapping is written; (g) `gitbash_cygdrive_drive_form`: with the file `<T>/<U>-cyg.txt` holding the text `cyg-<U>`, the test runs `cat /cygdrive/<letter>/<rest of the path>` of that file through the same Git Bash and records whether the text was printed and whether the session query's mount table lists a `/cygdrive` entry; the step 1 run found neither (bash 5.2.26, D-038), so `/cygdrive/<letter>` is no drive form (item 3; rows 6 and 7 of C001-TS-07537), and the test now asserts that outcome, so that a pinned Git for Windows that changes it fails the test; the file and the two directories are removed at the end | `OS3`, `mock-model`; C001-TS-07537, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-07545, checks (f) and (g) and the `@windows` blocks of C001-TS-07538 and C001-TS-07541 `win-gb` with the runner's real Git Bash (names prefixed `gitbash_`, filtered out in `win-nogb`); the `@linux @macos` blocks `unix` | C001-T-134 |
| C001-TC-114 | C001-TS-07528 | C001-TS-07521, C001-TS-07529, C001-TS-07530, C001-TS-07531 | integration | `crates/oxigent-core/tests/bash_read_paths.rs` | `workspace` W with `docs/`, `src/`, `build/`, `a.txt`, `in.txt`, `big.txt`, `list.txt`, `patterns.txt` and `magic.txt`, `nosuch` absent; `docs/link` a symbolic link on Unix and a directory junction on Windows to a directory outside the working directories that holds `passwd`; W a repository made with `git init`, no partial clone, holding `.git/hooks/pre-commit` (checked unchanged, C001-TS-07531); `CDPATH` removed from the session's base environment, and the `env` option `CDPATH=/srv` for its row; stub Bash tool, recording permission handler; for C001-TS-07530 the callback that answers the first call with allow and its suggestions and deny later, the ordered rule list checked; `git` on `PATH`. Written before the fix (C001-IF-011 §11): the rows that D-026 and D-029 describe, rows 1 to 12 of C001-TS-07531 among them, fail on the code as built | `OS3`, `mock-model` | C001-T-135 (Q-readonlypaths-01) |
| C001-TC-115 | C001-TS-07532 | C001-TS-07533 | integration | `crates/oxigent-it/tests/git_repo_check.rs` | The real `git` of the runner and the real Write and Bash tools through the session (rule 3 of §8: the proxy check observes git's own requests); W a repository from `git init` with one commit and `src/`; per row of C001-TS-07532: `x/` with `HEAD`, `objects/`, `refs/` and `config`; `x/` with `objects/` and `refs/` only; `.git` a symbolic link (a junction on Windows) to `W/gitdata`; `.git` a file `gitdir: <dir>` naming a git directory under the temporary root outside W; a partial clone made with `--filter=blob:none` from a `file://` remote with `uploadpack.allowFilter` set (row 8, critic CR-85), after which `remote.origin.url` names `http://192.0.2.10/repo.git` and `http.proxy` the `net` recording proxy in refuse-and-record mode; the `env` option `GIT_DIR=W/.git`; `x/` with an empty directory `.git/` beside `HEAD`, `objects/`, `refs/` and `config` (row 10, critic CR-84); `W/.git/config` with the section header `[includeIf "gitdir:<W>/"]` (row 11) and with `[include]` and `path = extra.inc` (row 12; critic CR-86); `GIT_DIR` and `GIT_COMMON_DIR` removed from the base environment; the proxy's request count checked 0 after each row. For C001-TS-07533: turn 1 Write calls approved by mode "acceptEdits" write `x/HEAD` holding `ref: refs/heads/main`, `x/objects/.keep`, `x/refs/.keep` and `x/config`, whose `core.worktree` names `W/x` and whose `core.fsmonitor` names a POSIX `sh` script (run by Git for Windows' `sh` on Windows) that creates `W/marker` (critic CR-85); the callback checks inside its handler that `W/marker` does not exist, then answers allow with the suggestion; the test-first run on the code as built records that the marker appears | `OS3`, `mock-model`; the junction row on `win-gb` | C001-T-135 |
| C001-TC-116 | C001-TS-07536 | — | integration | `crates/oxigent-tools/tests/write_windows_names.rs` (`#[cfg(windows)]`) | W on the runner's drive in place of `C:\work\proj`, with `secret.txt` and without `.claude` (checked absent after each row); the real Write tool through the session with the recording permission callback; the deny rule in the drive form of `W\secret.txt` (row 5); the decision reason "protected path" on rows 1 to 4; the content "x" of `W\notes.txt` checked (row 6) | `win-gb` (the Windows leg of `OS3`; Git Bash not used), `mock-model` | C001-T-135 |

### 4.6 C001-M-06 CLI app
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-078 | C001-TS-1201 | — | e2e | `crates/oxigent-it/tests/cli_harness.rs` | Echo binary; skeleton `oxigent` binary | `OS3`, `pty`, `mock-api` | C001-T-077 |
| C001-TC-079 | C001-TS-1254 | C001-TS-1250, C001-TS-1251, C001-TS-1252, C001-TS-1253, C001-TS-1255, C001-TS-1256, C001-TS-1257, C001-TS-1258, C001-TS-1259, C001-TS-1260, C001-TS-1261, C001-TS-1262, C001-TS-1263, C001-TS-1264, C001-TS-1282, C001-TS-1309, C001-TS-1335 | e2e | `crates/oxigent-cli/tests/args.rs` (unit and property); `crates/oxigent-it/tests/cli_args.rs` (binary) | Every flag, grouped short flags, `--flag=value`, `--`, non-UTF-8 arguments on Windows. Unit test of the parse step for the rule values of C001-IF-004 "Rule values" (Q-clistarrule-01), no scenario of its own: `*`, `Web*` and `Web*(x` under `--allowed-tools` give no `UsageError` and reach `allowed_tools` unparsed and unchanged; under `--disallowed-tools`, `*` parses and `Web*` and `Web*(x` give a `UsageError` naming the flag. Binary runs: the C001-TS-1282 rows `--disallowed-tools "Web*"` and `--allowed-tools "Bash(echo ))"`; C001-TS-1335 without a terminal, a scripted WebFetch call, the `warning:` lines of standard error counted, the denial and the exit status checked (part of the C001-T-087 extension). The user settings file under the test home (C001-TS-1251, C001-TS-1259); `--output-format json` to read the denial list (C001-TS-1258, C001-TS-1259); C001-TS-1258 under the `pty` harness with the standard-output capture of C001-T-083 (the C001-TC-083 row), its `json` record read from the captured standard output (C001-T-087); a test home with `work/CLAUDE.md`, `work/.claude/settings.local.json` and a trust record holding the canonical absolute path of `<home>/work`, the directories `<home>/work` and `<home>/elsewhere` created first, and the working directory of the environment block compared with the canonical absolute path of `<home>/work` that the app writes (C001-TS-1263; CLI harness rules of §2, sweep SW-A-01, SW-A-09). The C001-T-087 runs follow the CLI harness rules of §2 (one script per run, the default "OK" answer, canonical `<home>`), which C001-T-137 builds and applies to the done tests (plan critic CR-74); C001-TS-1252 expects the message "model: no-such-model" of the mock's HTTP 404 response on standard error, and C001-TS-1253 runs its `dontAsk` row (expected `old`) and a Read call of "a.txt" before the Edit of its `acceptEdits` row (spec revision approved at G2, 065fd8e). Needs (§8 Needs rule), C001-T-087 extension: C001-REQ-1201, single-turn run, C001-T-079 (each scenario); C001-REQ-1204 (C001-TS-1263); C001-REQ-1206 (C001-TS-1257, C001-TS-1258, C001-TS-1260, C001-TS-1335); C001-REQ-1214 (C001-TS-1258); C001-REQ-1230, status 0, C001-T-079 (C001-TS-1335); C001-REQ-1231 (C001-TS-1252, C001-TS-1260); C001-REQ-1232, single-turn report, C001-T-087 (C001-TS-1252); C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1335); C001-REQ-1233 (C001-TS-1253, C001-TS-1335); C001-REQ-1235, usage error, C001-T-078 (C001-TS-1335) | `OS3`, `mock-api`; `pty` (C001-TS-1258) | C001-T-078 (parse-step unit and property tests; C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264, C001-TS-1282, C001-TS-1309); extended by C001-T-079 (C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261), C001-T-081 (C001-TS-1259), C001-T-087 (C001-TS-1252, C001-TS-1253, C001-TS-1257, C001-TS-1258, C001-TS-1260, C001-TS-1263, C001-TS-1335), C001-T-137 (the CLI harness rules of §2 and the done tests of the CAP-12 scenarios revised at G2 brought up to date; no scenario of its own; plan critic CR-74); all in `cli_args.rs`; §8 |
| C001-TC-080 | C001-TS-1201 | C001-TS-1202, C001-TS-1203, C001-TS-1204, C001-TS-1205, C001-TS-1206, C001-TS-1207, C001-TS-1208, C001-TS-1209, C001-TS-1210, C001-TS-1211, C001-TS-1212, C001-TS-1213, C001-TS-1292, C001-TS-0811, C001-TS-1305, C001-TS-1307, C001-TS-1322, C001-TS-1323 | e2e | `crates/oxigent-it/tests/cli_single_turn.rs` | `workspace` app settings layers; two binaries started at the same time with `--output-format json` (C001-TS-1203); a line-based conversation under the `pty` harness with the standard-output capture of C001-T-083 (the C001-TC-083 row), standard output read from that capture (C001-TS-1205, C001-TS-1208; C001-T-084); `net` with the forwarding test proxy for C001-TS-1322 and C001-TS-1323. Observation of C001-TS-1322 and C001-TS-1323 (Q-connectorrecords-01): the binary runs in its own process, so the test cannot read its test-connector records; the "test connector records …" steps are observed through the forwarding test proxy's request count. On the proxy rows (`"1"`, `"no"`) the `test-connector` table gives `docs.example.test` no route and the proxy records 1 request; on the direct rows (`""`, unset) and in C001-TS-1323 the table routes `docs.example.test` to the page server and the proxy records 0 requests; `page-1` in the secondary request is checked on every row; the C001-T-079 report records this reading. C001-TS-1209 and C001-TS-1210 (Q-clidenials-01): the tests written by C001-T-079 keep their file and tool-result checks and add `--output-format json`; `permission_denials` of the result is empty in each row of C001-TS-1209 and holds one entry naming `Bash` in C001-TS-1210; the record validates against C001-IF-005. Needs (§8 Needs rule), C001-T-084 extension: C001-REQ-1209 (C001-TS-1205, C001-TS-1208); C001-T-087 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1211, C001-TS-1292); C001-REQ-1202 (C001-TS-1211); C001-REQ-1230, status 0, C001-T-079 (C001-TS-1211); C001-REQ-1231 (C001-TS-1292); C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1211); C001-REQ-1232, single-turn report, C001-T-087 (C001-TS-1292) | `OS3`, `mock-api`; C001-TS-1205 and C001-TS-1208 `pty`; C001-TS-1305 `win-gb`; C001-TS-1307 blocks `win-gb` and `unix`; C001-TS-1322 and C001-TS-1323 `test-connector` binary | C001-T-079; extended by C001-T-081 (C001-TS-1203, C001-TS-1209, C001-TS-1210: `json` runs that read the result, next to each other), C001-T-084 (C001-TS-1205, C001-TS-1208), C001-T-087 (C001-TS-1211, C001-TS-1292); all in `cli_single_turn.rs` (D-042, Q-t079placement-01, Q-clidenials-01); §8 |
| C001-TC-081 | C001-TS-1306 | — | e2e | `crates/oxigent-it/tests/cli_single_turn.rs` (`nogitbash_` group) | `OXIGENT_GIT_BASH_PATH` naming no file. Needs (§8 Needs rule), C001-T-087 extension (the start-up warning step of C001-TS-1306): C001-REQ-1201, single-turn run, C001-T-079; C001-REQ-1232, warning sink, C001-T-087 | `win-nogb`, `mock-api` | C001-T-079 (the tool-result step of C001-TS-1306, in a `#[cfg(windows)]` test whose name starts with `nogitbash_`; the test as built, `cli_ts_1306_…` in `mod windows`, takes that prefix as a test-only change of C001-T-079 before the task is reported done, critic CR-50); extended by C001-T-087 (the start-up warning step of C001-TS-1306, same file and group; D-042, Q-t079placement-01); C001-TS-1306 counts once both steps pass, as C001-TS-0856 counts through C001-T-053 (§8) |
| C001-TC-082 | C001-TS-1283 | C001-TS-1284, C001-TS-1285, C001-TS-1286, C001-TS-1287, C001-TS-1288 | e2e | `crates/oxigent-it/tests/cli_piped.rs` | Piped inputs of 0, 10 485 760 and 10 485 761 bytes; an endless stream | `OS3`, `mock-api` | C001-T-080 |
| C001-TC-083 | C001-TS-1214 | C001-TS-1215, C001-TS-1216, C001-TS-1217, C001-TS-1218, C001-TS-1219, C001-TS-1220, C001-TS-1221, C001-TS-1222, C001-TS-1223, C001-TS-1224, C001-TS-1225, C001-TS-1293 | e2e | `crates/oxigent-it/tests/cli_json.rs` | `schemas` (`cli-json-result.schema.json`, `cli-jsonl-record.schema.json`); every record of every run validated (C001-NFR-011), the runs of the extensions included. Standard-output capture (critic CR-53): the harness capture that C001-T-083 builds, which keeps standard input and standard error on the pseudo-terminal and captures standard output apart, on Linux, macOS and Windows; every `pty` run of this row and of C001-TS-1205, C001-TS-1208 (C001-TC-080), C001-TS-1258 (C001-TC-079) and C001-TS-1321 (C001-TC-084; C001-T-087; on Linux and macOS only, `@unix`, D-045; its `json` object read from the captured standard output, critic CR-56) reads its records from that capture, never from the terminal transcript. Extensions of D-043 (Q-t081placement-01): C001-TS-1216, a line-based conversation under the `pty` harness with the standard-output capture and the output-format flag `json`, "First" and "Second" each entered after the previous result, the two records of the captured standard output read in order (C001-T-084); C001-TS-1224, under the standard-output capture, standard input and standard error a terminal, deny chosen at the approval prompt, the prompt text read from standard error on the terminal and exactly one record on the captured standard output (C001-T-085); C001-TS-1215 and C001-TS-1223, the tests written by C001-T-081 keep their standard-output checks and add the standard-error checks (the report of the result; the settings warning and the error text) and, for C001-TS-1215, the failed-run exit status `<F>`, which the exit-code mapping of C001-T-087 gives, as for C001-TS-1292 under D-042 (C001-T-087; Q-ts1215exit-01); the interrupted-turn run of the C001-NFR-011 method, no scenario of its own: a one-shot run with the output-format flag JSON-lines, interrupted with Ctrl+C while the model response streams (the setup of C001-TS-1290), under the standard-output capture, every record of the captured standard output validated against C001-IF-006 (C001-T-088). C001-TS-1216 is the line-based run of that method. Needs (§8 Needs rule), C001-T-084 extension: C001-REQ-1209 (C001-TS-1216); C001-T-085 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1224); C001-REQ-1206, C001-REQ-1214, C001-REQ-1217 (C001-TS-1224); C001-T-087 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1215, C001-TS-1223); C001-REQ-1206, C001-REQ-1207 (C001-TS-1223); C001-REQ-1231 (C001-TS-1215); C001-REQ-1232, single-turn report, C001-T-087 (C001-TS-1215, C001-TS-1223); C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1223); C001-T-088 extension: none (the interrupted run is no scenario; it uses C001-REQ-1201, C001-REQ-1207 and C001-REQ-1239) | `OS3`, `mock-api`; C001-TS-1216, C001-TS-1224 and the interrupted run `pty` with the standard-output capture of C001-T-083 (the interrupted run in ConPTY mode on Windows, with the Ctrl+C preflight of C001-T-077) | C001-T-081 (every scenario of the row except C001-TS-1216 and C001-TS-1224, and C001-TS-1215 and C001-TS-1223 with their standard-output steps only); extended by C001-T-084 (C001-TS-1216), C001-T-085 (C001-TS-1224), C001-T-087 (the standard-error steps of C001-TS-1215 and C001-TS-1223 and the exit-status step `<F>` of C001-TS-1215) and C001-T-088 (the interrupted JSON-lines run of the C001-NFR-011 method); all in `cli_json.rs` (D-043, Q-t081placement-01); C001-TS-1215 and C001-TS-1223 count once both their parts pass, as C001-TS-1306 counts (§8); C001-DOD-026 completes only with C001-T-081, C001-T-084 and C001-T-088 done, and with the session-list records of C001-TC-121 (§4.8) validated |
| C001-TC-084 | C001-TS-1301 | C001-TS-1302, C001-TS-1303, C001-TS-1304, C001-TS-1320, C001-TS-1321 | e2e | `crates/oxigent-cli/tests/escape.rs` (unit and property); `crates/oxigent-it/tests/cli_escape.rs`; C001-TS-1302 (a unit-level check of this end-to-end test case) as the `#[cfg(unix)]` unit test `handler_ts_1302` of the permission handler in `crates/oxigent-cli/src/prompts/permission.rs` (D-050, Q-d050-01); the Windows escaping check as `#[cfg(windows)]` unit tests in `crates/oxigent-cli` beside the code of each writer, names prefixed `win_escape_` (§5) | Character classes of C001-IF-004. C001-TS-1302 (D-050, Q-d050-01 "Accept as built", 20-plan questions-log Round 18): `oxigent-cli` has no library target, so a test of `oxigent-it` cannot call the permission handler, and a tool name sent by the model never reaches it; the test drives the handler directly with the tool name of the scenario, standard error a writer capture that stands in for the pseudo-terminal (the terminal's output processing adds only a CR before each LF, so the captured bytes are the terminal's bytes without those CRs), the answer from an injected reader. The C001-TS-1301 test, every row (critic CR-108): output processing of the pseudo-terminal stays on, as in the `cfg(unix)` harness of C001-T-083 (`cli_terminal.rs`, each line feed read as CR LF), and before the "no raw `<char>`" step the test removes from the bytes read for the prompt each U+000D directly followed by U+000A; every other step reads the same bytes; in the U+000D row the app's own raw U+000D, if a defect wrote one, is followed by "x.txt" and stays counted. Windows escaping check (note under C001-TS-1321; C001-DOD-037; D-045, Q-ctrlwindows-01, 10-spec questions-log Round 42), not a scenario run on Windows: a fresh run per input, standard error a writer capture, the terminal check of standard error injected and answering that standard error is a terminal (seam of C001-T-083), nothing written through the app's standard-output path before; the answer source of each handler run is an injected reader or a reader at end of input, never the console, so no run waits for input; the inputs and their writers: each row of C001-TS-1301, the tool name of C001-TS-1302 and the rule text of C001-TS-1318 in the update line, written by the permission handler (C001-T-106); the folder path of C001-TS-1303, written by the trust handler (C001-T-086); the settings key name of C001-TS-1320 in the ERR-DIAG-001 `warning:` line and the API error message of C001-TS-1321 in the error report, written by the diagnostics sink (C001-T-087); per input the captured bytes are checked as the note words it (the visible escape sequences of the scenario's Then steps, "rm -rf ~" in the C001-TS-1301 prompts, no raw character of the escape form apart from the line feeds of the layout, no restore sequence). Evidence before C001-T-083 is reported done (Q-ctrlwindowsmeasure-01, 10-spec questions-log Round 41; Q-ctrlmeasureprobe-01, 20-plan questions-log Round 12), not a moved scenario and not a scenario run as written: C001-T-083 runs a probe of the C001-TS-1321 setup on the binary as built, on Windows with its `pty` harness in ConPTY mode, standard error the terminal (the mock answers HTTP 400 with an error text holding raw U+001B and U+0007; the output-format flag `json`), and a usage error whose flag value holds U+001B, so that escaped text reaches the terminal standard error in this build. The probe records (a) whether the standard-output capture of C001-T-083 (the C001-TC-083 row) captures standard output apart from the terminal and its `json` record parses, (b) the raw bytes that ConPTY adds to the terminal transcript that the binary did not write, and (c) whether the escaped text survives unchanged; the C001-T-083 report and `docs/parity-notes.md` hold the outcome, and an outcome showing that the steps of C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 cannot be observed on Windows is raised as a defect on C001-TS-1321 before C001-T-087 and C001-T-106 start. A failed part (a) is raised as a defect on C001-TS-1321 before C001-T-084 starts (critic CR-53); the defect names the measured bytes and the runs that read the captured standard output: the standard-output steps of C001-TS-1205 and C001-TS-1208 (C001-T-084), C001-TS-1216 (C001-T-084), C001-TS-1224 (C001-T-085) and C001-TS-1258 (C001-T-087), and the records of the interrupted JSON-lines run (C001-T-088). Each of these scenarios still runs and counts in the extension that the Task column names. Outcome rule met: the C001-T-083 report (a2a3d48) records (a) passed, (b) ConPTY adds raw U+001B and U+0007 sequences of its own and (c) passed; part (b) was raised as D-045 on C001-TS-1321 (51e5794) and is answered by the D-045 revision (Q-ctrlwindows-01: the four scenarios `@unix`, the Windows escaping check above); part (a) raised no defect. Needs (§8 Needs rule), C001-T-106 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1301, C001-TS-1304); C001-REQ-1214 (C001-TS-1301, C001-TS-1302, C001-TS-1304; the Windows escaping check); C001-REQ-1217 (C001-TS-1301, C001-TS-1304); C001-REQ-1246 (the Windows escaping check of the C001-TS-1318 update line); C001-T-086 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1303); C001-REQ-1218 (C001-TS-1303; the Windows escaping check); C001-T-087 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1320, C001-TS-1321); C001-REQ-1204 (C001-TS-1320); C001-REQ-1206 (C001-TS-1321); C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1320; the Windows escaping check of the key name); C001-REQ-1232, single-turn report, C001-T-087 (C001-TS-1321; the Windows escaping check of the error message) | `OS3` (escape-module tests), `mock-api`, `pty`; C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1320 and C001-TS-1321 `unix` (`@unix`, D-045; C001-TS-1303 before it); C001-TS-1302 `unix` only, as a `cfg(unix)` unit test of `oxigent-cli` with a writer capture, no `pty` and no `mock-api` (D-050); C001-TS-1304 `OS3`; the Windows escaping check `win-gb` (the Windows leg of `OS3`; Git Bash not used); the probe on the Windows leg of `OS3` (done) | C001-T-082 (escape module, unit and property tests); extended by C001-T-106 (C001-TS-1301, C001-TS-1304 in `cli_escape.rs`; C001-TS-1302 in `prompts/permission.rs`, D-050; the Windows escaping check for the C001-TS-1301 rows, the C001-TS-1302 tool name and the C001-TS-1318 update line), C001-T-086 (C001-TS-1303; the Windows escaping check for the C001-TS-1303 folder path), C001-T-087 (C001-TS-1320, C001-TS-1321; the Windows escaping check for the C001-TS-1320 key name and the C001-TS-1321 error message); §5, §8 |
| C001-TC-085 | C001-TS-1311 | C001-TS-1312, C001-TS-1313, C001-TS-1326, C001-TS-1327, C001-TS-1328, C001-TS-1329, C001-TS-1330, C001-TS-1331, C001-TS-1332, C001-TS-1333 | e2e | `crates/oxigent-it/tests/cli_terminal.rs`; C001-TS-1328 (a unit-level check of this end-to-end test case) as the `#[cfg(unix)]` unit test `handler_ts_1328` of the trust handler in `crates/oxigent-cli/src/prompts/trust.rs` (D-050, Q-d050-01); `crates/oxigent-cli` module `terminal` (checks (1) to (4) and the write before exit with status 0 of check (5)); the other parts of check (5) as `#[cfg(windows)]` unit tests in `crates/oxigent-cli` beside the code of their write point, names prefixed `win_restore_` | Control sequences per example; bytes written before process start. C001-TS-1328 (D-050, Q-d050-01 "Accept as built", 20-plan questions-log Round 18): `oxigent-cli` has no library target, so a test of `oxigent-it` cannot call the trust handler; the test drives the handler directly, standard error a writer capture that stands in for the pseudo-terminal (the terminal's output processing adds only a CR before each LF, so the captured bytes are the terminal's bytes without those CRs), the answer from an injected reader. Unit tests of the Windows clauses (§5; C001-DOD-037; D-044, Q-ts1331windows-01, Q-restorewindows-01), each a fresh run with the injected console-mode results that the note under C001-TS-1332 names: checks (1) to (3) with a failing input flush for check (3); check (4) per row of C001-TS-1331 and per console-mode result (query failed, mode on, mode off), the terminal check of standard error injected and standard error redirected to a capture; check (5) with the setup of check (4) and the mode on, per write point once with the result text of the note and once with the result text "Plain." (no restore sequence). ERR-CLI-009 notice (critic CR-64): one prompt preamble, built by C001-T-085 step 1, discards the queue and pending input (through C001-T-083 and the queue hook of C001-T-084), writes the restore sequence and then the notice with its count, in the order of C001-IF-004; C001-T-086 reuses it before the trust prompt; C001-T-106 tests it before the approval prompt (C001-TS-1311, C001-TS-1327, C001-TS-1324 of C001-TC-086, check (5) with the notice). Needs (§8 Needs rule), C001-T-084 extension: C001-REQ-1202 (C001-TS-1329); C001-REQ-1209 (C001-TS-1329; check (5) at the input prompt); C001-T-106 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1312); C001-REQ-1202 (C001-TS-1326, C001-TS-1327, C001-TS-1333); C001-REQ-1209 (C001-TS-1311, C001-TS-1326, C001-TS-1327, C001-TS-1333); C001-REQ-1214 (C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333; check (5)); C001-REQ-1216 (C001-TS-1311); C001-REQ-1217 (C001-TS-1311, C001-TS-1312, C001-TS-1333); C001-REQ-1224 (C001-TS-1311, C001-TS-1312, C001-TS-1327); C001-REQ-1243, type-ahead queue, C001-T-084 (C001-TS-1311, C001-TS-1327); C001-REQ-1244, notice, C001-T-085 (C001-TS-1327; check (5)); C001-T-086 extension: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1313); C001-REQ-1219 (C001-TS-1313); C001-REQ-1218 (C001-TS-1313, C001-TS-1328; check (5)); C001-REQ-1244, notice, C001-T-085 (check (5)); C001-T-087 extension: C001-REQ-1231 (check (5), no scenario); C001-T-088 extension: C001-REQ-1201, single-turn run, C001-T-079 (rows 1 and 2 of C001-TS-1330); C001-REQ-1206 (row 2); C001-REQ-1209 (row 3); C001-REQ-1230, status 0, C001-T-079 (rows 1 and 2); C001-REQ-1234, termination handling, C001-T-088 (row 3; check (5)); C001-REQ-1239, Ctrl+C handling, C001-T-088 (check (5)) | `OS3`, `mock-api`, `pty`; C001-TS-1326 to C001-TS-1331 and C001-TS-1333 `unix` (`@unix`, D-044); C001-TS-1328 `unix` only, as a `cfg(unix)` unit test of `oxigent-cli` with a writer capture, no `pty` and no `mock-api` (D-050); checks (1) to (3) `OS3`; checks (4) and (5) `win-gb` (the Windows leg of `OS3`; Git Bash not used) | C001-T-083 (terminal module unit tests: checks (1) to (4) and check (5) before exit with status 0; C001-TS-1331, C001-TS-1332); extended by C001-T-084 (C001-TS-1329; check (5) at each return to the input prompt), C001-T-106 (C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333; check (5) before an approval prompt, with and without the ERR-CLI-009 notice), C001-T-086 (C001-TS-1313 in `cli_terminal.rs`; C001-TS-1328 in `prompts/trust.rs`, D-050; check (5) before a trust prompt, with and without the notice), C001-T-087 (check (5) before exit with `<F>` and before exit with status 3, the SDK-error status of its exit-code mapping; no scenario), C001-T-088 (C001-TS-1330; check (5) before exit with 130 and with 143), C001-T-139 (the `line_editor` unit tests in `terminal/line_editor.rs` and the unit test `read_ahead_on_a_pipe_a_line_entered_during_a_turn_is_discarded_at_the_prompt` in `crates/oxigent-cli/src/input.rs`, in C001-M-07; no scenario of its own; §7, critic CR-124); §5, §8 |
| C001-TC-086 | C001-TS-1226 | C001-TS-1227, C001-TS-1228, C001-TS-1229, C001-TS-1230, C001-TS-1231, C001-TS-1232, C001-TS-1233, C001-TS-1294, C001-TS-1295, C001-TS-1310, C001-TS-1314, C001-TS-1324 | e2e | `crates/oxigent-it/tests/cli_conversation.rs` | Lines typed before, during and after turns. C001-TS-1233 reads the ERR-CLI-006 report that C001-T-084 builds for C001-REQ-1213 and that C001-T-087 reuses for single-turn runs (Q-errreport084-01). D-046 placements (critic CR-59 to CR-61, CR-67): C001-TS-1310 and C001-TS-1324 answer "n" at the approval prompt of C001-T-085, and C001-TS-1324 reads the ERR-CLI-009 notice of the prompt preamble of C001-T-085 step 1 (C001-TC-085 data, CR-64); the approval rows (`y`, `a`) of C001-TS-1314 answer that prompt, the `a` row saving a local update; its trust row (`n`) answers the trust question of C001-T-086, started with the interactive flag; the "no approval prompt is shown" step of C001-TS-1294 is re-run in C001-T-106 with the allow rule removed from the run as a control that shows the prompt, so the step cannot pass for want of a prompt. Needs (§8 Needs rule), C001-T-084: C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1228); C001-REQ-1202 (C001-TS-1228, C001-TS-1233, C001-TS-1295); C001-REQ-1209 (C001-TS-1227, C001-TS-1229 to C001-TS-1233, C001-TS-1294, C001-TS-1295); C001-REQ-1211 (C001-TS-1295); C001-REQ-1224 (C001-TS-1294, C001-TS-1295); C001-REQ-1232, ERR-CLI-006 report, C001-T-084 (C001-TS-1233); C001-T-085 extension: C001-REQ-1209, C001-REQ-1214 (rows `y` and `a` of C001-TS-1314); C001-REQ-1215 (row `y`); C001-REQ-1216 (row `a`); C001-T-086 extension: C001-REQ-1210, C001-REQ-1218, C001-REQ-1219 (row `n` of C001-TS-1314); C001-T-106 extension: C001-REQ-1209, C001-REQ-1214, C001-REQ-1224 (C001-TS-1310, C001-TS-1324, the re-run step of C001-TS-1294); C001-REQ-1217, C001-REQ-1245 (C001-TS-1310, C001-TS-1324); C001-REQ-1244, notice, C001-T-085 (C001-TS-1324) | `OS3`, `mock-api`, `pty` | C001-T-084 (every scenario of its row except those of the extensions; C001-TS-1294 with every step); extended by C001-T-085 (the approval rows `y` and `a` of C001-TS-1314), C001-T-086 (the trust row `n` of C001-TS-1314) and C001-T-106 (C001-TS-1310, C001-TS-1324, and the re-run of the "no approval prompt is shown" step of C001-TS-1294); all in `cli_conversation.rs` (D-046); C001-TS-1314 counts once both its homes pass and C001-TS-1294 once its re-run passes (§8 rule 4) |
| C001-TC-087 | C001-TS-1234 | C001-TS-1235, C001-TS-1236, C001-TS-1237, C001-TS-1238, C001-TS-1239, C001-TS-1240, C001-TS-1276, C001-TS-1277, C001-TS-1278, C001-TS-1279, C001-TS-1296, C001-TS-1316, C001-TS-1317, C001-TS-1318 | e2e | `crates/oxigent-it/tests/cli_permission.rs` | Calls that need approval; half-attached terminals; piped "y". CLI harness rules of §2: one script per run (the later run of C001-TS-1238 with its own script holding the "npm test" call), the default "OK" answer after each run's scripted calls, and the canonical absolute path in the saved rules of C001-TS-1316 and C001-TS-1317 (spec revision approved at G2, 065fd8e). Observation of "no connection attempt" in C001-TS-1236 (Q-connectorrecords-02, critic CR-66): the binary runs in its own process, so the test cannot read its test-connector records (Q-connectorrecords-01); the `test-connector` table of the binary routes "example.com" to a local recording server that counts the connections it accepts, and the count is 0 when the prompt appears and before the user answers. The permission handler starts with the prompt preamble that step 1 builds (C001-TC-085 data, CR-64). Needs (§8 Needs rule): C001-REQ-1201, single-turn run, C001-T-079 (each scenario); C001-REQ-1204 (C001-TS-1238, C001-TS-1239, C001-TS-1316); C001-REQ-1206 (C001-TS-1240, C001-TS-1276, C001-TS-1279: the denial list of the `json` result); C001-REQ-1214 (C001-TS-1237 to C001-TS-1240, C001-TS-1316 to C001-TS-1318); C001-REQ-1215, C001-REQ-1217 (C001-TS-1296); C001-REQ-1216 (C001-TS-1318); C001-REQ-1222 (C001-TS-1236); C001-REQ-1242, escape module, C001-T-082 (C001-TS-1318); C001-REQ-1246 (C001-TS-1316) | `OS3`, `mock-api`, `pty`; C001-TS-1318 `unix` | C001-T-085; extended by C001-T-137 (the CLI harness rules of §2 and the done tests of the row's scenarios revised at G2, among them C001-TS-1238, C001-TS-1316 and C001-TS-1317, in the same file; no scenario of its own; plan critic CR-74) |
| C001-TC-088 | C001-TS-1241 | C001-TS-1242, C001-TS-1243, C001-TS-1244, C001-TS-1246, C001-TS-1247, C001-TS-1248, C001-TS-1249, C001-TS-1297, C001-TS-1298, C001-TS-1299, C001-TS-1300, C001-TS-1319, C001-TS-0823 | e2e | `crates/oxigent-it/tests/cli_trust.rs` | Each sensitive key; trust record present and absent; folder reached through a symbolic link (C001-TS-1246, `@unix` since the spec revision approved at G2, 065fd8e; the Windows link case of C001-REQ-1219 has no scenario, as the CAP-12 coverage note records, spec CR-126, sweep SW-A-06); trust questions and trust records compared with the canonical absolute paths of the CLI harness rules (§2; C001-TS-1241, C001-TS-1243, C001-TS-1248, C001-TS-1297), and the "make" call of C001-TS-1244 scripted in its second run's own script; a three-turn line-based conversation ("One", "Two", "Three") with every source, `.claude/settings.json` holding `{"env":{"FOO":"bar"}}` so that the trust question appears, and "trust and remember", allow always chosen at the approval prompt of each turn, which saves local updates only (C001-TS-0823 as revised by D-048, Q-ts0823cli-01; project saves stay in C001-TS-0775 and user saves in C001-TS-0776, C001-TS-0795 for the effect on each layer; spec CR-113, CR-114), the `.claude` folders snapshotted and the saved-permission file read (through the edge to C001-T-085; §8). Observation of "no connection is made" in C001-TS-1249 (Q-connectorrecords-02, critic CR-66): the `test-connector` table of the binary routes 127.0.0.1:9 to a local recording server that counts the connections it accepts, 0 expected. The warning steps of C001-TS-1247, C001-TS-1249, C001-TS-1300 and C001-TS-1319 read the standard-error sink of C001-T-087 (C001-REQ-1232) through the edge C001-T-086 → C001-T-087 (critic CR-62, Q-t086edge-01; §8). The trust handler reuses the prompt preamble of C001-T-085 step 1 (C001-TC-085 data, CR-64). Needs (§8 Needs rule): C001-REQ-1201, single-turn run, C001-T-079 (each scenario except C001-TS-1298 and C001-TS-0823); C001-REQ-1204 (C001-TS-1244, C001-TS-1319, C001-TS-0823); C001-REQ-1206 (C001-TS-1319: the denial list of the `json` result); C001-REQ-1209 (C001-TS-1298, C001-TS-0823); C001-REQ-1214 (C001-TS-1244, C001-TS-1299, C001-TS-0823); C001-REQ-1216 (C001-TS-0823); C001-REQ-1218 (C001-TS-1244, C001-TS-1246, C001-TS-1248, C001-TS-1299, C001-TS-0823); C001-REQ-1219 (C001-TS-1298, C001-TS-0823); C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1247, C001-TS-1249, C001-TS-1300, C001-TS-1319); C001-REQ-1233 (C001-TS-1247, C001-TS-1300) | `OS3`, `mock-api`, `pty`; C001-TS-1246 `unix` (`@unix`, §5) | C001-T-086; extended by C001-T-137 (the CLI harness rules of §2 and the done tests of the row's scenarios revised at G2, among them C001-TS-1241, C001-TS-1243, C001-TS-1244, C001-TS-1248 and C001-TS-1297, in the same file; no scenario of its own; plan critic CR-74) |
| C001-TC-089 | C001-TS-1265 | C001-TS-1266, C001-TS-1267, C001-TS-1268, C001-TS-1269, C001-TS-1270, C001-TS-1271, C001-TS-1272, C001-TS-1273, C001-TS-1274, C001-TS-1275, C001-TS-1308, C001-TS-1325, C001-TS-1334 | e2e | `crates/oxigent-it/tests/cli_sessions.rs` | Recorded sessions; session IDs with path characters; a removed recorded folder; the canary proxy URL in `HTTPS_PROXY` and a value without a scheme in `http_proxy`, standard input not a terminal (C001-TS-1334; on Windows the variable is set under exactly the row's name and "the other three" are the other names, C001-IF-014 §2). CLI harness rules of §2: one script per run, the default "OK" answer, canonical `<home>`; the resume message of C001-TS-1325 quotes the canonical recorded path of `<home>/gone`, and the directory of C001-TS-1266 is created first (spec revision approved at G2, 065fd8e). The error report of C001-REQ-1232 is the ERR-CLI-006 report that C001-T-084 built for C001-REQ-1213 (C001-TS-1233); this task reuses it for single-turn runs (Q-errreport084-01). Needs (§8 Needs rule): C001-REQ-1201, single-turn run, C001-T-079 (each scenario); C001-REQ-1202, C001-REQ-1204 (C001-TS-1274); C001-REQ-1224 (C001-TS-1272); C001-REQ-1225 (C001-TS-1272, C001-TS-1308); C001-REQ-1226 (C001-TS-1266); C001-REQ-1231 (C001-TS-1268, C001-TS-1269, C001-TS-1308, C001-TS-1325); C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1268 to C001-TS-1270, C001-TS-1325, C001-TS-1334: their error messages); C001-REQ-1235, usage error, C001-T-078 (C001-TS-1273) | `OS3`, `mock-api` | C001-T-087; extended by C001-T-137 (the CLI harness rules of §2 and the done tests of the row's scenarios revised at G2, among them C001-TS-1266 and C001-TS-1325, in the same file; no scenario of its own; plan critic CR-74) |
| C001-TC-090 | C001-TS-1280 | C001-TS-1281, C001-TS-1289, C001-TS-1290, C001-TS-1291 | e2e | `crates/oxigent-it/tests/cli_signals.rs` | Signals and console control events from `pty`; Bash command with children. C001-TS-1289 expects status 130 (D-047, Q-ts1289exit-01), the status of an interrupted single-turn run that this task maps (C001-IF-004 "Exit codes"), so it needs no exit mapping of C001-T-087. Approval route of the sleeper command (spec CR-116, critic CR-71): C001-TS-1280, C001-TS-1289 and C001-TS-1291 start the binary with `--permission-mode bypassPermissions` and `--allow-bypass-permissions`, so the Bash call runs without an approval prompt and no step needs the prompt of C001-T-085. Needs (§8 Needs rule): C001-REQ-1201, single-turn run, C001-T-079 (C001-TS-1280, C001-TS-1289, C001-TS-1290); C001-REQ-1209 (C001-TS-1281, C001-TS-1291); C001-REQ-1211 (C001-TS-1291); C001-REQ-1222, C001-REQ-1223 (C001-TS-1280, C001-TS-1289, C001-TS-1291: the bypass mode and its opt-in) | `OS3`, `mock-api`, `pty` | C001-T-088 |

### 4.7 C001-M-07 Hardening, NFR evidence and release readiness
| TC | TS | Further TS | Level | Location | Data | Environment | Task | Executor |
|---|---|---|---|---|---|---|---|---|
| C001-TC-091 | C001-TS-1001 | C001-TS-03032 | integration | `crates/oxigent-core/benches/agent_step.rs` (criterion benchmark) | Scenarios (a) and (b) of C001-NFR-001 from C001-M-02 (information only), (c) and (d) with persistence and three settings layers from C001-T-089; no-op tools; zero model latency. Statistic (C001-NFR-001 Metric, sweep SW-B-02): each criterion sample is a batch mean of agent-step durations, and the reporter takes the p95 per scenario over these samples; no per-step p95 is computed. Runs no scenario step (sweep SW-B-01): C001-TS-1001 runs in C001-TC-075 (C001-T-074) and C001-TS-03032 in C001-TC-020 (C001-T-113), whose data the benchmark's no-op tools and zero latency would contradict; this case names them, as C001-TC-100 names its scenarios, because the benchmark gives evidence for the requirements they verify (C001-REQ-1001, C001-REQ-0318). Needs (§8 Needs rule): none | `bench` job: gate on `linux` from C001-T-089 on, macOS and Windows for information | C001-T-104; extended by C001-T-089 | CI `bench` job |
| C001-TC-092 | C001-TS-0534 | C001-TS-1280, C001-TS-1289 | integration | `crates/oxigent-it/tests/nfr002_latency.rs` (release build) | Bash call with two children sleeping 60 s; 50 runs per variant. Scenarios (sweep SW-B-03): only the interrupt and cancel rows of C001-TS-0534 (every row of it runs in C001-TC-048); C001-TS-01071 and C001-TS-01077 run in C001-TC-028 (C001-T-030) and not here, because their data contradict this test's. The 50-run loop is `#[ignore = "nfr"]` in the default test jobs and runs in the `nfr` job with `--ignored`; a smoke run, with the run count per variant that C001-T-090 names, stays in the `test` job (sweep SW-B-04). Tree-exit check (sweep SW-B-05, plan critic CR-75): when the children have started, the test checks each recorded PID, on Linux and macOS with a poll of `kill(pid, 0)` through `nix` every 10 ms, on Windows with `tasklist` polls whose durations are recorded (C001-T-090; no `OpenProcess`, since the workspace sets `unsafe_code = "forbid"`). The exit time of a process is the end of the first poll that no longer lists its PID, never earlier than the real exit. Decision rule per run of the 50-run loop: a run measured at or under 1 000 ms passes; a run measured above 1 000 ms whose measured time minus its last poll duration is at most 1 000 ms is repeated once, and the repeat passes at or under 1 000 ms and fails above it; any other run above 1 000 ms fails. The report states per platform the maximum, the poll resolution and the repeated runs. The smoke run of the `test` job (debug build) checks that the stream ends and the process tree exits, without the 1 000 ms threshold. Needs (§8 Needs rule): none | `nfr` job on `OS3`, `mock-model`, `pty`; the smoke run in `test` on `OS3` | C001-T-090 | CI `nfr` job; while D-052 is open, a green rerun attempt after a hang counts, recorded as "run ID / attempt" (§7 D-052 note) |
| C001-TC-093 | C001-TS-02001 | C001-TS-02003, C001-TS-02014 | integration | `crates/oxigent-it/tests/nfr003_canary.rs` | Random canaries per secret kind; `helpers` printing a canary; the slow-helper run with the `helpers` script that prints the canary after 11 s on the real clock, so that the C001-REQ-0209 warning at 10 s is captured and scanned (C001-NFR-003 Method, Q-helpertimeout-01, sweep SW-B-06; the key helper has no timeout); scanner over every captured output. Runs no scenario step (sweep SW-B-07): C001-TS-02001 and C001-TS-02003 expect literal values, which the random canaries would contradict, and run in C001-TC-011 (C001-T-115), C001-TS-02014 in C001-TC-049 (C001-T-050); this case names them, as C001-TC-100 names its scenarios, because the canary test gives evidence for the requirements they verify (C001-REQ-0201, C001-REQ-0202, C001-REQ-0207). Needs (§8 Needs rule): none | `OS3`, `mock-model`, `mock-api` | C001-T-091 | CI `test` job |
| C001-TC-094 | C001-TS-0603 | C001-TS-0661 | integration | `crates/oxigent-it/tests/nfr006_network.rs` | `net` table, recording connector and recording proxy; four scripted sessions through the SDK and the CLI. Counting (C001-NFR-006 Metric, sweep SW-B-09): connections to the recording proxy's own address are expected and are not counted as another host; each request sent through the proxy counts by its target host. C001-TS-0664 needs the forwarding proxy and runs in C001-TC-108 (C001-T-064), not against this test's refusing proxy (sweep SW-B-08). CLI variant (Q-connectorrecords-02, critic CR-66): the binary runs in its own process, so its connector records cannot be read from the test (Q-connectorrecords-01); the `test-connector` table that `OXIGENT_TEST_CONNECTOR` installs routes each host and address of the sessions other than the mock server to a local recording server that counts the connections it accepts, 0 expected, beside the request count of the recording proxy. Needs (§8 Needs rule): none (the CLI variant is no scenario; its C001-M-06 requirements are in the closure through the milestone entry) | `linux`, `test-connector`, `mock-api` | C001-T-092 | CI `test` job |
| C001-TC-095 | C001-TS-0837 | C001-TS-0911 | integration | `crates/oxigent-it/tests/nfr007_modes.rs` | Scripted session creating transcripts, spill files, saved permissions and the trust record; umask 0022. The spill files include the Bash tool's own spill file (D-053, Q-d053-01, 20-plan questions-log Round 21): a Bash call whose output exceeds the spill threshold, so that the file that `bounded()` in `crates/oxigent-tools/src/bash/output.rs` writes is walked beside the spill file of a custom tool. On the code as built this check fails for the Bash spill file (mode 0644 under umask 0022, CI 47700308703) and is the test-first evidence of the fix that C001-T-093 now makes; after the fix every file of the walk is 0600 and every directory 0700. C001-TS-0911 (C001-TC-068) missed the defect because it spills through a custom tool, whose output goes through the owner-only `SpillDir::write` of `oxigent-core`; no scenario reached the Bash tool's separate write with `std::fs::write`. Needs (§8 Needs rule): none | `unix`, `mock-model` | C001-T-093 (with the D-053 fix of the Bash spill file mode, Q-d053-01) | CI `test` job |
| C001-TC-096 | C001-TS-0922 | — | integration | `crates/oxigent-it/tests/nfr008_kill.rs` (release build) | `kill-child`, whose mocked model answers with delays (50 ms per response on the real clock); seeded random kill points, each drawn between the child's first reported transcript record and its expected end (C001-NFR-008 Method; a session killed before its first turn's setup has no transcript and no record to lose); each run records from the child's exit status whether the child was still running at the kill and draws a new point when it was not; the report counts the kills that fell inside the run; 200 such kills per platform, `#[ignore = "nfr"]` in the default test jobs and run by the `nfr` job with `--ignored` (critic CR-32, sweep SW-B-10; times in §1). C001-TS-0906 runs in C001-TC-070 (D-016); this test case applies the same method in release builds as the evidence of C001-DOD-023. C001-TS-0922 reads its marker under the CAP-09 `/tmp` convention (on Windows the `/tmp` of Git Bash is `%TEMP%`; spec revision approved at G2, 065fd8e). C001-TS-0911 is Unix-only and runs in C001-TC-095 and C001-TC-068, not in this `OS3` case (sweep SW-B-13). Needs (§8 Needs rule): none | `nfr` job on `OS3`, `mock-model` | C001-T-093 | CI `nfr` job; while D-052 is open, a green rerun attempt after a hang counts, recorded as "run ID / attempt" (§7 D-052 note) |
| C001-TC-097 | C001-TS-01090 | C001-TS-1130 | unit | `crates/oxigent-it/tests/nfr009_props.rs` | `proptest` generators for settings files, project-context files, transcripts, SSE streams and tool inputs; 10 000 cases each, set in the code with `ProptestConfig::with_cases(10_000)`, since CI sets no `PROPTEST_CASES` (sweep SW-B-17). C001-TS-01090 as revised at G2 (065fd8e): the panic hook counts every panic of the test process except the one that the "boom" handler raises itself (Q-panichook-01), and the `max_turns` 0 row expects the typed configuration error naming "max_turns" from building the options, no stream started, panic count 0 (Q-maxturnszero-01). Shell-path row (sweep SW-B-16): it runs in a child process of the test (the test binary run again with a filter for that row) whose environment has `SHELL` removed and a `PATH` that holds no `bash` (the wording of C001-T-094; plan critic note 4), so the Bash call meets no shell; the child expects the typed shell-not-found result (ERR-TOOL-001) and a panic count of 0, and the environment of the test process stays unchanged. Needs (§8 Needs rule): none | `linux` | C001-T-094 | CI `test` job |
| C001-TC-098 | C001-TS-01042 | C001-TS-01043 | integration | `.github/workflows/ci.yml` jobs `coverage`, `coverage-doctests`, `msrv`, `semver` (CI check over the whole suite) | cargo-llvm-cov per library crate, with doctests in the nightly `coverage-doctests` run of §7 (sweep SW-B-23); MSRV toolchain; cargo-semver-checks; the `semver` job also runs C001-TC-001 with its semver step executed; the `coverage` job also holds the C001-T-095 extension of C001-TC-003 (§8). Needs (§8 Needs rule): none | `linux` | C001-T-095 | CI `coverage`, `coverage-doctests`, `msrv`, `semver` jobs |
| C001-TC-099 | C001-TS-01015 | C001-TS-01061, C001-TS-02016, C001-TS-02070, C001-TS-03035, C001-TS-03046, C001-TS-04506, C001-TS-0459, C001-TS-0474, C001-TS-0509, C001-TS-0520, C001-TS-0615, C001-TS-0637, C001-TS-0650, C001-TS-0939, C001-TS-1136, C001-TS-1137 | manual | `oracle/` drivers (opt-in oracle); `.github/workflows/oracle.yml` | `oracle-repo`; same pinned model on both sides; Grep golden run against `rg` on `search-tree`. Precondition check (sweep SW-C-04): before comparing, each driver checks each side's transcript for the tool call that its scenario names; a side whose transcript lacks it is re-run up to the retry limit of the driver format (C001-T-096), and when the call is still missing the outcome is "precondition not reached", which is neither a match nor a defect and is listed with its count in `docs/parity-notes.md`. C001-TS-01015 (D-054; Q-d054-01, Q-d054-02; CR-93): the `max_tokens` precondition is bound, on each side, to the model request whose last user message is the scenario's prompt "Write a 500-word essay about rivers"; it holds when the gateway recorded stop reason `max_tokens` in the response to that request, and a response of another request of that side does not count; when the response to that request has another stop reason or is an error, the outcome is "precondition not reached" with the gateway record. A model request of either side that the gateway forwarded without `max_tokens` 16, or with the `thinking` parameter, is a harness failure, not "precondition not reached": the run stops, the gateway is fixed, and no outcome of C001-TS-01015 is recorded until a run without such a request has passed. Grep golden run (sweep SW-C-11): the driver fixes the `rg` command line and the ripgrep version (C001-T-096 names both, and the report records them); paths on both sides are normalised to `/`-separated paths relative to the `search-tree` root; the outputs are compared as sorted sets, not in output order; each difference that the comparison masks is listed in `docs/parity-notes.md`. As revised at G2 (065fd8e): C001-TS-03046 records the SDK's real-API outcome with "no oracle counterpart" (the oracle exposes custom tools only through MCP; C001-DOD-013), and C001-TS-04506 reads the 1 048 576-byte `W/dump.txt` in a fresh session with `autoCompactWindow` 100000 on both sides. Needs (§8 Needs rule): none | `manual` | C001-T-096; extended by C001-T-107, C001-T-108 | Operator named by P-01 (holds the API key and Claude Code CLI 2.1.332) |
| C001-TC-100 | C001-TS-1009 | C001-TS-1103 | eval | `eval/`; `.github/workflows/eval.yml` | `eval-repos` of §9. Runs no scenario step (sweep SW-C-20): C001-TS-1009 and C001-TS-1103 are mock-only and run in C001-TC-075 and C001-TC-073; this case names them because its evaluation gives evidence for the requirements they verify (C001-REQ-1003, C001-REQ-1102). Needs (§8 Needs rule): none | `manual` | C001-T-097; extended by C001-T-109, C001-T-110, C001-T-111, C001-T-112 | Operator named by P-01 (holds the API key and Claude Code CLI 2.1.332) |
| C001-TC-101 | C001-TS-01097 | C001-TS-0908, C001-TS-0423, C001-TS-0742 | unit | `.github/workflows/ci.yml` job `doc` (doctests and link check) | `cargo test --workspace --doc`; link check over the built crate documentation, which finds a link to each target of C001-DOD-034 and no broken one, a `docs/` or `schemas/` target counting when the file exists at the linked path (spec CR-125). Runs no scenario step (sweep SW-C-20): C001-TS-01097, C001-TS-0908, C001-TS-0423 and C001-TS-0742 are mock-only and run in C001-TC-016, C001-TC-068 with C001-TC-075, C001-TC-055 and C001-TC-037; this case names them because its documentation gives evidence for the requirements they verify (C001-REQ-0151, C001-REQ-0905, C001-REQ-0411, C001-REQ-0732). Needs (§8 Needs rule): none | `linux` | C001-T-098 | CI `doc` job |

### 4.8 Session additions: `list_sessions`, `recent_exchanges`, resume display, session list, session line
The 10-spec revision of the CLI session additions (10-spec `questions-log.md` Rounds 48 to 51;
C001-REQ-0931 to C001-REQ-0944, C001-REQ-1254 to C001-REQ-1270) adds C001-TS-0949 to C001-TS-0976
and C001-TS-1336 to C001-TS-1380; the fixes of spec critic CR-127 to CR-131 (Round 52) add
C001-TS-0977 and C001-TS-1381 to C001-TS-1383 (§11 item 86). Each runs in one of the six new test
cases below. Their owners are the planner's tasks C001-T-140 and C001-T-141 (SDK) and C001-T-142 to
C001-T-144 (CLI). No existing test case is extended. The new
scenarios written under C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236 and
C001-REQ-1242 (C001-TS-1336 to C001-TS-1342) need the session list or the resume display, which only
the new tasks build (placement rule, §8). Every CLI test case calls the SDK functions through the
binary, so each CLI task has the SDK task in its `depends_on`. The milestone is the tasks' (expected
C001-M-07); §8 counts these test cases in the C001-M-07 exit. The tests follow the CAP-09
conventions for `list_sessions` and `recent_exchanges` (directories created under the test's own
temporary directory and named by their canonical absolute path; the `cwd` option `/work/proj` and the
storage-directory option `/home/u/.oxigent` unless a scenario names others; no environment variable
of the test process set or removed) and the CAP-12 test setup with the CLI harness rules of §2.

| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-117 | C001-TS-0949 | C001-TS-0950, C001-TS-0951, C001-TS-0952, C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957 | integration | `crates/oxigent-it/tests/session_list.rs` | `session-files` under the test's temporary root; calls of the public `oxigent::list_sessions` (C001-DOD-009); the recording diagnostics sink at the default level; modification times set to whole seconds after the last write. C001-TS-0950 (a continue) and C001-TS-0952 (a resume of T from `/work/b` with one completed turn) run queries through the facade with `mock-model`, persistence on in their options, against the CAP-01 harness default of persistence off (§2). The symbolic link of the `@unix` block of C001-TS-0951 is created by the test. The `@unix` blocks of C001-TS-0955 and C001-TS-0957 set mode 0000 on the transcript or the `sessions` directory, the test not run as root, and restore the mode before cleanup. One test function per example block (§5). Needs (§8 Needs rule): none (the own requirements C001-REQ-0931 to C001-REQ-0934 are the home task's; the continue, the resume and the transcripts are tasks of C001-M-05) | `OS3`, `mock-model`; the `@unix` blocks of C001-TS-0951, C001-TS-0955 and C001-TS-0957 `unix` | C001-T-140 |
| C001-TC-118 | C001-TS-0958 | C001-TS-0959, C001-TS-0960, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967, C001-TS-0968, C001-TS-0969, C001-TS-0976 | integration | `crates/oxigent-it/tests/session_exchanges.rs` | `session-files`; calls of the public `oxigent::recent_exchanges` (C001-DOD-009), the limit per row of C001-TS-0958 (`usize::MAX` for "the largest usize value"); the transcripts of C001-TS-0961 (a compaction record with "SUMMARY-TEXT" after three exchanges), C001-TS-0963 (a prompt record and no later record), C001-TS-0964 (tool calls in two responses, an image block in the prompt) and the rows of C001-TS-0965; C001-TS-0962 forks S1 through the facade with `mock-model` answering "R3", persistence on, and reads the fork's ID F from the result message; C001-TS-0966 compares the 250-line prompt and the 5 000-character reply character for character, the raw U+001B and U+202E included; C001-TS-0967 and C001-TS-0976 with the ID "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b", the error checked as `Error::SessionNotFound` with its Display text and no storage error, and `/home/u/.oxigent` checked absent after the C001-TS-0976 call; C001-TS-0968 checks `Error::TranscriptUnreadable` and the form of its Display text. The `@unix` blocks of C001-TS-0967 (the project directory of `/work/a` with mode 0000) and C001-TS-0968 (the transcript with mode 0000), the test not run as root and the mode restored before cleanup. Needs (§8 Needs rule): none (C001-TS-0961 and C001-TS-0962 also use C001-REQ-0931 and C001-REQ-0932 of the same home task; compaction and fork are tasks of C001-M-05) | `OS3`, `mock-model`; the `@unix` blocks of C001-TS-0967 and C001-TS-0968 `unix` | C001-T-140 |
| C001-TC-119 | C001-TS-0970 | C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0977 | integration | `crates/oxigent-it/tests/session_reads.rs`; C001-TS-0974 (`@unit`) at module level, in a `#[cfg(test)]` module of the code that resolves the storage directory for the reading functions, through the injected home resolver that C001-TS-0948 uses (C001-TC-068), its four rows | `session-files` with its file-tree snapshot of the test's temporary root before and after each row of C001-TS-0970, the snapshot holding the file mode of each entry on Linux and macOS (CR-129). C001-TS-0977 (`@linux`, `#[cfg(target_os = "linux")]`): an inotify watch with `IN_OPEN` on the `sessions/` directory of the project directory of `/work/proj`, added after the transcripts and the two empty lock files are written and before the first call, read after the second call returns; the test fails on any recorded event whose name ends with `.lock`; the inotify binding is the `inotify` feature of the pinned `nix` (C001-T-141), a Linux-only dev-dependency entry of `oxigent-it`; no new crate (CR-95). C001-TS-0971: the holder an open Client in the test process, and an open Client in a child process, the test binary re-executed as C001-TC-070 does (`std::env::current_exe()` with an exact test-name filter and an environment variable that selects the child role), which sends its next turn when the parent writes a line to it; the test's exclusive `try_lock` on the lock file of S fails before the calls; each call under a 10 s timeout on the real clock; `mock-model` answers "OK", then "OK2", and its request for "More" is checked. C001-TS-0972: two tokio tasks of 200 iterations each, a reader that calls `list_sessions` and `recent_exchanges` in turn and a resumer that opens and closes a Client on S1 with `mock-model`; it runs in the default `test` job, with no `#[ignore]` and no `nfr_loop` in its name (§5). C001-TS-0973: each call in a child process (the test binary re-run in child mode); the parent removes `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `HTTP_PROXY`, `http_proxy` and `https_proxy` from the child's environment (on Windows every variable whose name equals `HTTP_PROXY` in any case) and sets `ANTHROPIC_BASE_URL` to "not a url" and `HTTPS_PROXY`, under exactly that name, to "proxy.local:3128"; the child builds its options with the `user` and `project` settings sources, a recording trust handler, a recording diagnostics sink and `mock-model`, writes the settings files of the Given first, and reports the call's outcome, the request count, the trust-handler calls and the diagnostics to the parent on its standard output. C001-TS-0975: options built with the `cwd` option `/work/gone`, then the directory removed, or removed and replaced by a regular file. Needs (§8 Needs rule): none (C001-TS-0970 to C001-TS-0973 also use C001-REQ-0931 to C001-REQ-0939 of the same home task) | `OS3`, `mock-model`; row 2 of C001-TS-0971 and C001-TS-0973 with real child processes; C001-TS-0974 at module level on `OS3`; C001-TS-0977 `linux` | C001-T-141 |
| C001-TC-120 | C001-TS-1343 | C001-TS-1338, C001-TS-1339, C001-TS-1344, C001-TS-1345, C001-TS-1346, C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352, C001-TS-1353, C001-TS-1354, C001-TS-1355 | e2e | `crates/oxigent-it/tests/cli_resume_display.rs` (binary runs); the resume-display capture (C001-TS-1339, C001-TS-1351, C001-TS-1352, C001-TS-1353) as `#[cfg(test)]` unit tests of the resume-display code of `oxigent-cli`, beside that code, names prefixed `capture_` | Seam of the resume-display capture (CAP-12 test setup; the plan chooses it): `oxigent-cli` has no library target (D-050), so the resume-display code is one function that takes the options the app builds for the working directory, the session ID, the standard-error writer and the terminal check of standard error of C001-T-083; the binary passes the real standard error and the real check; each `capture_` test passes a byte buffer and a check that answers that standard error is a terminal, builds the options with the storage-directory option on a canonical temporary `<home>`, and writes the transcript of S1 there. Confirmed (planner note, C001-T-143 "Resume-display capture"): the CLI crate cannot compute the project key of `<home>/repo` (C001-NFR-013), so the `capture_` test writes the transcript of S1 into a project directory of its own naming under that storage directory; `recent_exchanges` searches the project of the `cwd` option first and then every project for the ID (C001-IF-010 §4 "Exchanges"; C001-TS-0959, C001-TS-0960), so the display does not depend on the project directory's name, and the capture scenarios, which hold one session, keep their outcome. TS-1351 is an outline of nine rows, each its own `capture_` test with exact bytes: row 1 the line-feed split, rows 2 to 7 the sessions of 0 to 5 exchanges of C001-TS-1343 and C001-TS-1344, rows 8 and 9 the transcripts of C001-TS-1349 and C001-TS-1350; rows 2 to 9 are the Windows check of those four `@unix` scenarios (CR-128). The two-key row of C001-TS-1353 writes the call's input in the transcript line with `"timeout"` before `"command"` (raw JSON written by the test, not through a serialiser that reorders it). Binary runs: the CLI harness rules of §2; the pseudo-terminal opened with 200 columns; the text of standard error read from the terminal with the pseudo-terminal's own sequences removed (the ConPTY sequences on Windows, D-045), and in C001-TS-1338 the raw bytes; every run with a terminal that reads standard output or produces a `json` or JSON-lines record there (C001-TS-1345, C001-TS-1355, rows 1 and 2 of C001-TS-1354) in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart; CR-92), standard output read from the capture, never from the terminal transcript; C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350 `@unix` (exact lines of the text at a terminal, which has no line ends on Windows; CAP-12 test setup); C001-TS-1345, C001-TS-1347, C001-TS-1348 and C001-TS-1355 check texts by substring and first-occurrence order and run on `OS3`; transcripts written by `session-files` for `<home>/repo`; C001-TS-1345 with the `mock-api` hold step, the display checked while the answer is held; C001-TS-1348 started from `<home>/other`, created first; rows 3 and 4 of C001-TS-1354 in the mixed modes of the `pty` fixture (standard input a pseudo-terminal with standard error captured to a file; standard input a pipe with standard error on the pseudo-terminal), both mixed modes with standard output captured apart (§2 `pty` row); C001-TS-1355 with `<home>/repo/.claude/settings.json` holding `{"env":{"FOO":"bar"}}`, no trust record, the line "not json" appended to the transcript of S1 once the trust question has been read from the terminal, then the answer "n". Needs (§8 Needs rule, for a home task in C001-M-07): C001-REQ-0935, C001-REQ-0937 (each scenario of the row: the shown exchanges come from `recent_exchanges`); C001-REQ-0936 (C001-TS-1347); C001-REQ-0939 (C001-TS-1355); C001-REQ-1242, escape module, C001-T-082 (C001-TS-1338, C001-TS-1339: an own requirement that more than one task lists; C001-TS-1353) | `OS3`, `mock-api`, `pty`; C001-TS-1338, C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350 `unix` (`@unix`; their Windows checks are C001-TS-1339 and rows 2 to 9 of C001-TS-1351, §5); rows 3 and 4 of C001-TS-1354 in the mixed modes after their preflight; the `capture_` tests on `OS3` without `pty` or `mock-api` | C001-T-143 |
| C001-TC-121 | C001-TS-1356 | C001-TS-1336, C001-TS-1337, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361, C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367, C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1378, C001-TS-1380, C001-TS-1382 | e2e | `crates/oxigent-it/tests/cli_list_sessions.rs`; C001-TS-1371 as the unit test `listing_ts_1371` of the session-listing code of `oxigent-cli`, beside that code | The CLI harness rules of §2: a listing run sends no request, and the `mock-api` request log is checked empty; the default "OK" answer applies to the later run of C001-TS-1358 and to the recorded run of C001-TS-1370. Transcripts by `session-files` with set modification times (C001-TS-1356: 07:15:45.900Z, shown cut to 07:15:45Z). Without a terminal, standard output and standard error captured to files, so the byte checks of C001-TS-1359 and C001-TS-1360 run on `OS3`; with a terminal (C001-TS-1337, C001-TS-1363, C001-TS-1365) in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart; CR-92), standard output read from the capture, standard input not written to, and the exit checked without input. `schemas` with C001-IF-016: every record of C001-TS-1336, C001-TS-1361 and C001-TS-1378 validated (C001-NFR-011, C001-DOD-026). C001-NFR-011 listing run, no scenario of its own: in one `<home>`, the scripted runs of the C001-NFR-011 method (single-turn success, error result, permission denial, interrupted turn, compaction, a line-based run) leave their sessions, the test adds a session without an exchange and one whose first prompt holds U+001B, U+202E and more than 50 characters, and `--list-sessions` runs in `json` and in JSON-lines there and in a working directory without a session; every record validated against C001-IF-016. C001-TS-1342: an endless pipe of "a", a write error on the closed pipe expected. C001-TS-1364: `ANTHROPIC_API_KEY` and `ANTHROPIC_AUTH_TOKEN` removed from the child's environment; `ANTHROPIC_BASE_URL` "not a url"; `HTTPS_PROXY` set and the other three proxy names removed (on Windows by exact name, C001-IF-014 §2, as in C001-TS-1334). C001-TS-1366 with the file-tree snapshot of `<home>`, file modes included on Linux and macOS (CR-129). C001-TS-1361 with the session S3 without an exchange, its record `"turns": 0, "first_prompt": ""` validated and compared (CR-136). C001-TS-1382 (`@linux`, `#[cfg(target_os = "linux")]`): the inotify watch of C001-TS-0977 on the `sessions` directory of the project directory of `<home>/repo`, added before the binary starts and read after it exits. C001-TS-1367: a second `oxigent` process under `pty` holds S1 in a line-based conversation ("Hello" answered "OK") while the listing runs; then "More". The `@unix` block of C001-TS-1368 with mode 0000, the test not run as root. C001-TS-1370: the run of `oxigent "Say hello"` with the working-directory flag of each row recorded first, its standard error and exit status compared. C001-TS-1380: `sh -c` started with `<home>/gone` as its current directory; the script removes that directory with `rmdir` and then starts the binary with `--list-sessions` through `exec`; standard error compared as a whole line, `error: cwd: . does not exist or is not a directory (ERR-CFG-004)` on Linux, and on macOS that line or the same line with the path read in place of `.` (CR-137). Seam of C001-TS-1371 (the plan chooses it): the session-listing code takes the listing function as a parameter with the signature of `oxigent::list_sessions`, and the standard-output and standard-error writers; the binary passes `oxigent::list_sessions`; the unit test passes a double that returns the `Error::Storage` value of ERR-STO-001 with the Display text "cannot use ~/.oxigent: no home directory", and checks the captured standard error, the empty standard output and the returned status 3. Needs (§8 Needs rule, for a home task in C001-M-07): C001-REQ-0931, C001-REQ-0932 (each binary scenario of the row: the entries and their values come from `list_sessions`); C001-REQ-0933 (C001-TS-1336, C001-TS-1368, C001-TS-1369); C001-REQ-0934 (C001-TS-1362); C001-REQ-0940 (C001-TS-1366); C001-REQ-0941 (C001-TS-1367); C001-REQ-0942 (C001-TS-1364, C001-TS-1365); C001-REQ-0944 (C001-TS-1380); C001-REQ-1235, usage error, C001-T-078 (C001-TS-1340, C001-TS-1363, C001-TS-1370, once the home task lists C001-REQ-1235 for C001-TS-1340 and C001-TS-1341) | `OS3`, `mock-api`; C001-TS-1337, C001-TS-1363, C001-TS-1365 and the holder of C001-TS-1367 `pty`; C001-TS-1380 and the `@unix` block of C001-TS-1368 `unix`; C001-TS-1382 `linux`; `listing_ts_1371` on `OS3` without `mock-api` | C001-T-142 |
| C001-TC-122 | C001-TS-1372 | C001-TS-1373, C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1379, C001-TS-1381, C001-TS-1383 | e2e | `crates/oxigent-it/tests/cli_session_line.rs`; the Windows check of C001-TS-1374 (C001-DOD-038) as `#[cfg(windows)]` unit tests in `crates/oxigent-cli` beside the code that ends a line-based conversation, names prefixed `win_restore_` (§5); C001-TS-1383 as `#[cfg(test)]` unit tests beside the same code, names prefixed `conversation_end_`, one per row, on `OS3` | The CLI harness rules of §2; C001-TS-1381 (Q-cliexitid-03, CR-127) in the mixed mode, with the project directory of `<home>/repo` and its `project.json` written by `session-files` and a regular file at its `sessions` path, the turn of "Hello" read from standard error as a failed turn before the end is sent, the `mock-api` request log checked empty and the regular file checked unchanged after the run. Seam of C001-TS-1383 (CR-131; the plan chooses it): the conversation code takes its session through a small trait with the `Client` methods it calls (`send`, `close`, `cancel`, `session_id`) and the message stream; the binary passes the real `Client`; each test passes a double whose `send` of "Hello" returns `Ok` and streams a success result "OK" and whose `send` of "More" returns `Error::SessionClosed` (ERR-SES-003), the input lines from a vector, standard error a byte capture, and options with the storage-directory option on a canonical temporary `<home>/.oxigent`, where the test writes the transcript of the row into a project directory of its own naming (`recent_exchanges` finds an ID in any project, as for the `capture_` tests of C001-TC-120); the returned exit status 3, the error line and the last line checked; the mixed mode of the `pty` fixture with standard input a pseudo-terminal, standard error captured to a file and standard output captured apart (C001-TS-1372, C001-TS-1373, C001-TS-1375 to C001-TS-1377, C001-TS-1379; both mixed modes capture standard output apart, §2 `pty` row, CR-92); `<ID>` of C001-TS-1372 read as the file name of the only transcript under `<home>/.oxigent`; row 5 of C001-TS-1372 with the `mock-api` hold step; interrupts and terminations delivered as §3 and the CAP-12 test setup say, on Windows through the ConPTY mode and the Ctrl+C preflight of C001-T-077 from the `shell: pwsh` step (C001-ADR-011 rules 3 and 5); C001-TS-1373 reads the captured standard output of that mixed mode line by line, never the terminal transcript, each record validated against C001-IF-005 or C001-IF-006 (C001-NFR-011); C001-TS-1374 (`@unix`) under `pty` with standard error on the terminal, its raw bytes read with output processing on (a CR before the LF counts as part of the line end); rows 3 and 4 of C001-TS-1377 with a `mock-api` stream of one event every 500 ms; C001-TS-1379 checks that no transcript exists under `<home>/.oxigent`. Windows check of C001-TS-1374 (note under the scenario; C001-DOD-038), not a scenario run on Windows: the setup of check (5) of C001-TC-085 (standard error redirected to a capture, the terminal check of standard error injected, the console-mode query injected as succeeding with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set), the answer source an injected reader, never the console; a fresh run per end of C001-TS-1372 (the line `exit`, end of input, an interrupt at the input prompt, a termination at the input prompt, a termination while a turn runs), once after the result text "A" U+001B "[8m" "B" (the bytes end with the restore sequence directly followed by `session <ID>` and a line feed) and once after "Plain." (the bytes end with the session line and hold no restore sequence). Needs (§8 Needs rule, for a home task in C001-M-07): C001-REQ-1234, termination handling, C001-T-088 (rows 4 and 5 of C001-TS-1372, row 4 of C001-TS-1377, row 4 of C001-TS-1379; the termination runs of the Windows check); C001-REQ-1239, Ctrl+C handling, C001-T-088 (row 3 of C001-TS-1372, of C001-TS-1377 and of C001-TS-1379); C001-REQ-1258 (row 5 of C001-TS-1377, when the session list and the session line are in different tasks); C001-REQ-0935, C001-REQ-0938, `recent_exchanges`, C001-T-140 (the check for a new session of C001-IF-004 "Session line", Q-cliexitid-03: C001-TS-1372, C001-TS-1373, C001-TS-1379, C001-TS-1381, rows 2 and 3 of C001-TS-1383); C001-REQ-0145, `turn_setup_failed`, C001-T-067 (C001-TS-1381). C001-REQ-1248 needs no entry: only tasks of C001-M-01 and C001-M-06 list it (exclusion), unless the home task lists it | `OS3`, `mock-api`, `pty` (mixed mode, after its preflight); C001-TS-1374 `unix` (`@unix`); the Windows check `win-gb` (the Windows leg of `OS3`; Git Bash not used); the `conversation_end_` tests on `OS3` without `pty` or `mock-api` | C001-T-144; extended by C001-T-139 (the regression test `cli_session_line_type_ahead_then_end_of_input_d052` of D-052, in the same file, in C001-M-07; no scenario of its own; §7, critic CR-124) |

### 4.9 D-057: the runtime's console on Windows and the end of a key-helper run
The 10-spec revision for D-057 (10-spec `questions-log.md` Rounds 53 and 54; C001-REQ-0242,
C001-REQ-0243, C001-REQ-0532, C001-REQ-0775) adds C001-TS-0570 to C001-TS-0573, C001-TS-02100 to
C001-TS-02103 and C001-TS-07546. Each runs in one of the two new test cases below, owned by
C001-T-145 and C001-T-146 (C001-M-07). No existing test case is extended. The console checks follow
the CAP-05 test conventions ("Console checks"); their helper program lies outside the workspace
crates (Q-consoletest-01; C001-T-146).

| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-123 | C001-TS-02101 | C001-TS-02102, C001-TS-02103 | integration | `crates/oxigent/tests/key_helper_interrupt.rs` | `helpers` scripts of the example rows (sleep 60 s before printing, a first run that exits with status 1, a run that traps `TERM`, `HUP` and `INT` and starts a `nohup` sleep); `mock-api` answering per row (success, or HTTP 401 or 403 on request 1); "run n has started its sleep" read as the test seeing that run's sleep process; the process IDs of the run's shell and its children recorded and polled as `crates/oxigent-core/tests/process_tree.rs` and C001-TC-092 do (no `OpenProcess`), and checked as soon as the result message or the cancellation error is received; helper run count and request count from the `mock-api` request log and a run counter file. One test function per example row (§5). Needs (§8 Needs rule): none (the key helper, the interrupt and the cancel are tasks of C001-M-02 and C001-M-04) | `OS3`, `mock-api` | C001-T-145 |
| C001-TC-124 | C001-TS-0570 | C001-TS-0571, C001-TS-0572, C001-TS-0573, C001-TS-02100, C001-TS-07546 | integration | `crates/oxigent-it/tests/console_off.rs` (`#[cfg(windows)]`), with the test support `crates/oxigent-it/src/console.rs` | The console checks of the CAP-05 conventions: a parent test starts the runtime test process (this test binary re-run in a child role, as C001-TC-070 does) with `CREATE_NEW_CONSOLE`, or `DETACHED_PROCESS` for C001-TS-0573, through std's `CommandExt::creation_flags`; the console probe, the console-list reader and the Git Bash wrapper of C001-TS-07546 from the helper program of C001-T-146, `OXI_PROBE` and `OXI_LOG` in Git Bash drive form without spaces; the rule "holds no process of the tree" with the reader run at least once between each probe line and the probe's exit. C001-TS-0570 to C001-TS-0573 with `mock-model` calling Bash; C001-TS-02100 with `mock-api` and the key-helper option; C001-TS-07546 with the deny rule, the recording permission callback and the wrapper as the Git Bash path. C001-TS-0572 also records the console host process of the shell and checks it gone (C001-T-146, "To verify"). One test function per example row (§5). Needs (§8 Needs rule): none (the Bash tool, the process tree, the key helper and the session query are tasks of C001-M-04 and C001-M-05) | `win-gb`, `mock-model`, `mock-api` | C001-T-146 |

### 4.10 D-066: the OS-version lookup through the process runner
The 10-spec revision for D-066 (10-spec `questions-log.md` Round 57, Q-d066-01; C001-REQ-1113 to
C001-REQ-1115), as approved at G2 of 2026-12-09, adds C001-TS-1138 to C001-TS-1142. They run in one
new test case, owned by the D-066 follow-up of C001-T-072 (done; its Intent names the status rule)
and counted in the C001-M-07 exit (§8). C001-TC-073 is not extended: the
seam scenarios each need a test process of their own (CAP-11 test setup, "The lookup seam"), and
C001-TS-1138 needs the console checks of C001-TC-124.

| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-125 | C001-TS-1138 | C001-TS-1139, C001-TS-1140, C001-TS-1141, C001-TS-1142 | integration | `crates/oxigent-it/tests/os_version.rs`, built with the lookup seam's feature of `oxigent-core` through the `[dev-dependencies]` of `oxigent-it` (C001-T-072, D-066 Targets); C001-TS-1138 with the test support `crates/oxigent-it/src/console.rs` | Each test function is a parent that re-runs this test binary in a child role (exact test-name filter and a child-role environment variable, as C001-TC-070 does), so every scenario builds its first environment block in a process of its own; the child sets the seam, then starts the query or queries with the preset prompt and the prompt "Where am I?" against `mock-api`, and the parent checks the recorded requests and the files under `<tmp>`. C001-TS-1138 (`#[cfg(windows)]`): the parent starts the child with `CREATE_NEW_CONSOLE` as C001-TC-124 does; the lookup runs `cmd /D /C …`: the seam keeps the program `cmd` and the arguments `/D /C`, and passes, through std's `CommandExt::raw_arg` so that cmd receives it unquoted, a command line that runs the console probe of C001-T-146's helper program, named by its Windows path (not `OXI_PROBE`), with 1500, appends its probe line to `<tmp>\probe.log` and then runs `ver`; the console-list reader runs while the probe waits; the expected version is the test's own run of `cmd /D /C ver`; no registry value is set. C001-TS-1139 (`#[cfg(any(windows, target_os = "macos"))]`, five rows): time limit 1 000 ms; the missing path `<tmp>/missing/no-such-program`, and for the other rows the platform's command interpreter as program with a command line as arguments (`cmd /D /C …` on Windows, `/bin/sh -c …` on macOS) that writes `10.0.1` and exits with 3, writes white space only (`"  \r\n\t \r\n"`), writes nothing, or writes `10.0.1` and waits 30 000 ms; the time from the query start to the first request recorded by `mock-api` measured on the real clock against 5 000 ms; the working directory, platform and shell lines compared with "a block built in the same job without the seam": the environment block of a query that the same test job starts in a child that does not set the seam, with the same working directory. C001-TS-1140 (`#[cfg(target_os = "linux")]`, outline of three rows): the version-file path set to `<tmp>/osrelease`, which is absent, a directory, or a blank file (a readable file that holds `"  \n\t \n"` and nothing else). C001-TS-1141 (`#[cfg(any(windows, target_os = "macos"))]`, outline under C001-AC-1115.1, three rows): time limit 1 000 ms; a command line that appends one line to `<tmp>/starts.log` and then writes `10.0.1` and exits with 0 (version `10.0.1`), exits with 3 (version `unknown`), or writes `10.0.1` and waits 30 000 ms, so the time limit ends it (version `unknown`); two sessions in the same child; the child checks the first session's block, in the first request `mock-api` recorded, against the row's version before it starts the second session; then the second session's block is checked against the row's version and the line count, 1, read after the second session's first request. C001-TS-1142 (`#[cfg(any(windows, target_os = "macos"))]`): time limit 60 000 ms; a command line that appends one line to `<tmp>/starts.log` and then, when the file held no line before, waits 30 000 ms, and otherwise writes `10.0.1` and exits with 0; the child runs `query()` with "Hi", cancels that query once `<tmp>/starts.log` holds one line and checks that its stream ends with `Error::Cancelled`, then runs `query()` with "Where am I?" in the same child; the parent checks the second query's block states `10.0.1`, `<tmp>/starts.log` holds two lines and `mock-api` recorded no request of the first query. One test function per example row (§5). Needs (§8 Needs rule): C001-REQ-0532 through C001-T-146 (the runner's console flag, the helper program and the console test support) for C001-TS-1138, done on 2026-12-08; otherwise none | `OS3` (C001-TS-1138 on the Windows leg, C001-TS-1139, C001-TS-1141 and C001-TS-1142 on the Windows and macOS legs, C001-TS-1140 on the Linux leg), `mock-api` | C001-T-072 (D-066 follow-up) |

## 5. Tag handling
| Tag | Scenarios | Handling |
|---|---|---|
| `@oracle` | 17, all in C001-TC-099 | Never in the default CI. C001-T-096 collects them; each functional task leaves its `@oracle` scenario to it. Each outcome is a match or a parity note in `docs/parity-notes.md` (C001-DOD-013). C001-TS-0509 is also `@slow`; the oracle run tolerates its length. |
| `@assumption` | None | P-01 confirmed every assumption in Q-assumptions-01 (`10-spec/questions-log.md` Round 12) and the C001-T-100 revision removed the tag from the 36 scenarios that carried it. No test function carries an assumption comment. |
| `@unit` | C001-TS-0682 (C001-TC-102); C001-TS-02096 (C001-TC-012, C001-T-127 extension); C001-TS-0948 (C001-TC-068, module level in the start code, C001-T-067); C001-TS-0974 (C001-TC-119, module level in the storage-directory resolution of the reading functions, the SDK task of §4.8) | Unit test of the WebFetch proxy path, because no end-to-end run reaches it (note under the scenario); C001-TS-0683 in C001-TC-063 shows the end-to-end outcome. C001-TS-02096: module-level test of request assembly in `crates/oxigent-model/tests/request.rs` against a model table that the test builds, because no release model has the entry it needs and `query()` takes no other table (note under the scenario, D-015, Q-ts02096level-01); C001-TS-02036 and C001-TS-02095 show the warning diagnostic at the boundary. C001-TS-0974: no end-to-end run reaches a process without a home directory (note under the scenario), so it uses the home-resolver seam of C001-TS-0948; its option-set rows show the same calls succeeding. Default CI. |
| `@slow` | C001-TS-0506, C001-TS-0508, C001-TS-0631 (C001-TC-051, C001-TC-064) | `#[ignore = "@slow: the scheduled job runs it"]` (as built; a later `@slow` test uses a reason that starts with `@slow`); run by the scheduled `slow-tests` job (C001-T-102) weekly and before each milestone tag on `OS3` (C001-DOD-006) with `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop` (C001-T-138; "Ignored test sets" below the table). They use real timers because real child processes and sockets are involved. |
| `@test-clock` | C001-TS-0638, C001-TS-0639 | `paused-clock` with the WebFetch cache clock injected; default CI. Other timing tests (retries, slow helper warning, delayed tools) use the same paused clock without a tag. |
| `@mock-model` / `@mock-http` | most of CAP-01 to CAP-03 | Mocked model client (feature `mock`, dev-dependency only, absent from normal builds, C001-T-009) or the mock Messages API server (C001-T-012). |
| `@unix` | C001-TS-0513, C001-TS-0515, C001-TS-0544, C001-TS-0548, C001-TS-0550, C001-TS-0551, C001-TS-1246, C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1318, C001-TS-1320, C001-TS-1321, C001-TS-1326, C001-TS-1327, C001-TS-1328, C001-TS-1329, C001-TS-1330, C001-TS-1331, C001-TS-1333, C001-TS-1338, C001-TS-1343, C001-TS-1344, C001-TS-1349, C001-TS-1350, C001-TS-1374, C001-TS-1380, one block each of C001-TS-0561, C001-TS-0565, C001-TS-0566, C001-TS-1307, C001-TS-02087, C001-TS-0951, C001-TS-0955, C001-TS-0957, C001-TS-0967, C001-TS-0968 and C001-TS-1368 | `#[cfg(unix)]`. The `@unix` blocks of C001-TS-0951 (a symbolic link), C001-TS-0955, C001-TS-0957, C001-TS-0967, C001-TS-0968 and C001-TS-1368 (mode 0000) need a Unix link or file mode; their other blocks run on `OS3` (C001-TC-117, C001-TC-118, C001-TC-121). C001-TS-1338, C001-TS-1343, C001-TS-1344, C001-TS-1349, C001-TS-1350, C001-TS-1374 and C001-TS-1380 (§4.8): see the paragraph after C001-DOD-037 below. For C001-TS-1326 to C001-TS-1331 and C001-TS-1333 (C001-TC-085; D-044) the Windows unit checks of the paragraph below cover C001-REQ-1248 on Windows. For C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 (C001-TC-084; D-045), and for the folder path of C001-TS-1303 and the update line of C001-TS-1318, the Windows escaping check of the same paragraph and the escape-module tests of C001-TC-084 cover C001-REQ-1242 on Windows. C001-TS-1246 (C001-TC-088, C001-T-086) creates a symbolic link, so it runs on Linux and macOS only (spec revision approved at G2, sweep SW-A-06); the Windows link case of C001-REQ-1219 has no scenario and no Windows test in this plan, as the CAP-12 coverage note records (spec CR-126). |
| `@windows-gitbash` | C001-TS-0536, C001-TS-0537, C001-TS-0539, C001-TS-0540, C001-TS-0542, C001-TS-0547, C001-TS-0552, C001-TS-0564, C001-TS-0569, C001-TS-1305, one block each of C001-TS-0546, C001-TS-0559, C001-TS-0561 and C001-TS-1307; the console checks C001-TS-0570, C001-TS-0571, C001-TS-0572, C001-TS-0573 (CAP-05) and C001-TS-02100 (CAP-02) in C001-TC-124 (§4.9) | `#[cfg(windows)]`, test names prefixed `gitbash_`; run in the Windows leg of `test`; filtered out in `win-nogb`. The console checks follow the CAP-05 "Console checks" convention, to which the CAP-02 tag note points: `crates/oxigent-it/tests/console_off.rs` is not a `cli_*` target, so they run in the blocking Windows step of `test` (`shell: pwsh`, `cargo test --workspace --all-targets --no-fail-fast`, §7), also while `test-windows-cli` exists, never in `test-windows-cli` and never in `win-nogb`; the step of §7 that builds the console-check helper program (`tools/console-check/`, C001-ADR-014 rule 1) runs before that step, and a test of C001-TC-124 fails, never skips, when it cannot get the helper program. This is the Windows job with Git Bash of C001-DOD-002 (CAP-02) and C001-DOD-005 (CAP-05). |
| `@windows-no-gitbash` | C001-TS-0538, C001-TS-0541, C001-TS-0543, C001-TS-0545, C001-TS-1306, one block of C001-TS-0546 | `#[cfg(windows)]`, test names prefixed `nogitbash_`; run only in `win-nogb` (`cargo test -- nogitbash_`). The job fails when it executed 0 such tests, so a filter error cannot pass silently. A scenario of this row counts only through a test that carries the prefix; for C001-TS-1306 that is its test in `cli_single_turn.rs` (C001-TC-081). |
| `@case-insensitive-fs` / `@case-sensitive-fs` | C001-TS-0549, C001-TS-0786; blocks of C001-TS-0784 and C001-TS-0787 | Each example block is its own test that reads the temp-directory case label of C001-T-002 and skips with a printed reason otherwise; the matrix summary checks that each group ran on at least one leg (Windows, macOS insensitive; Linux sensitive). |
| `@linux` / `@macos` / `@windows` (CAP-07) | C001-TS-07536, C001-TS-07537, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-07545, C001-TS-07546 (C001-TC-124, §4.9); blocks of C001-TS-07511, C001-TS-07512, C001-TS-07513, C001-TS-07514, C001-TS-07538, C001-TS-07540 and C001-TS-07541 | `#[cfg(target_os = "linux")]`, `#[cfg(target_os = "macos")]`, `#[cfg(windows)]`; a block tagged `@linux @macos` is `#[cfg(unix)]`. The Windows tests that start Git Bash (C001-TC-111 `shell_confirm_`, C001-TC-113, and both rows of C001-TS-07546, whose wrapper runs the real Git Bash) carry the `gitbash_` prefix of `@windows-gitbash`, so they run in the Windows job with Git Bash, as C001-DOD-007 states for the `@windows` ones, and are filtered out in `win-nogb`. C001-TS-07546 is a console check of the CAP-05 convention (note under C001-AC-0775.1): it runs as the `@windows-gitbash` console checks do (row above), in the blocking Windows step of `test` after the helper build step of §7. Default CI. |
| `@linux` (CAP-09, CAP-12) | C001-TS-0977 (C001-TC-119), C001-TS-1382 (C001-TC-121) | `#[cfg(target_os = "linux")]`: an inotify watch on a `sessions` directory records no open of a `.lock` file during the reads (CR-129). On macOS and Windows, C001-TS-0970 to C001-TS-0972 and C001-TS-1366, C001-TS-1367 cover C001-REQ-0941 and C001-REQ-1265 (C001-DOD-009, C001-DOD-012). Default CI. |

Ignored test sets (D-051, Q-d051-01 and Q-slownfr-01, 20-plan questions-log Rounds 19 and 20).
`cargo test -- --ignored` runs every ignored test, so the plan tells three sets apart by ignore
reason and name:

- **`@slow`** (row above): real timers with real child processes and sockets, no key needed. Run
  by `slow-tests`.
- **`#[ignore = "nfr"]` loops** (§1, §6): their thresholds are timed for release builds, and their
  evidence run is the `nfr` job in release builds. `slow-tests` builds in debug mode and skips them
  (rule `nfr_loop` below).
- **Real-API tests**: `#[ignore = "real-api"]`; they call the real Messages API and need
  `ANTHROPIC_API_KEY`. Only the `api-smoke`, `oracle` and `eval` jobs of §7 run them; `slow-tests`
  skips them.

**Naming rule.** Every test that calls the real Messages API has a name that starts with
`real_api_`: the smoke tests of C001-T-105 and C001-T-065 now, and every Rust test of the oracle
and evaluation work of C001-M-07 that calls it (C001-TC-099, C001-TC-100). `slow-tests` excludes them with
`--skip real_api_` (§7, C001-T-138). `--skip` matches any part of the name, so a test that does not
call the real API never has `real_api_` in its name.

**Naming rule `nfr_loop`.** Every `#[ignore = "nfr"]` timing-loop test has a name that contains
`nfr_loop`: the 200-run loop of C001-TS-0906 in C001-TC-070 (`resume.rs`), renamed by C001-T-138,
and the loops of C001-TC-092 (C001-T-090) and C001-TC-096 (C001-T-093) when they land. `slow-tests`
excludes them with `--skip nfr_loop` (§7, C001-T-138); the `nfr` job still runs them in release
builds with `--ignored`, and its step filters follow the new names (C001-T-138). No other test has
`nfr_loop` anywhere in its name, the 5-iteration smoke run of C001-TS-0906 in `test` (§1) and every
`@slow` test included, because `--skip` would leave it out of `slow-tests` without notice.

Scenario outlines whose example blocks carry different tags (C001-TS-02087, C001-TS-0546,
C001-TS-0559, C001-TS-0561, C001-TS-0565, C001-TS-0566, C001-TS-0784, C001-TS-0787, C001-TS-1307,
C001-TS-07511 to C001-TS-07514, C001-TS-07538, C001-TS-07540, C001-TS-07541, C001-TS-0951,
C001-TS-0955, C001-TS-0957, C001-TS-0967, C001-TS-0968, C001-TS-1368)
become one test function per block, each with its block's tag.

The Windows clauses of "Terminal state" and "Terminal input" in C001-IF-004 (C001-REQ-1248,
C001-REQ-1244) have no binary-level scenario (note under C001-TS-1332): the pseudo-console of the
Windows leg turns virtual terminal processing on and interprets the restore sequence written to a
terminal standard error instead of passing its bytes on (D-044), and the CI runners have no
mintty. C001-TS-1326 to C001-TS-1331 and C001-TS-1333 are therefore `@unix` (row above;
Q-ts1331windows-01, Q-restorewindows-01), and C001-TC-085 covers Windows at unit level with checks
(1) to (5) of the note under C001-TS-1332, which C001-DOD-037 records:

- Checks (1) to (3) (Q-mintty-01, recorded by the C001-T-100 revision, §10): module-level tests of
  the `terminal` module with injected console-mode results and a failing input flush (C001-T-083).
- Check (4): `#[cfg(windows)]` tests of the `terminal` module, a fresh run per row of C001-TS-1331
  and per console-mode result (query failed, mode on, mode off), with the terminal check of
  standard error injected and standard error redirected to a capture (C001-T-083).
- Check (5): `#[cfg(windows)]` tests with the setup of check (4) and the mode on, a fresh run per
  write point, once with the result text of the note and once with "Plain.". Each part runs in the
  task that builds its write point (placement rule, §8): before exit with status 0 in C001-T-083;
  each return to the input prompt in C001-T-084; before an approval prompt, with and without the
  ERR-CLI-009 notice (written by the prompt preamble of C001-T-085 step 1, critic CR-64), in C001-T-106, the task split from C001-T-085 for the approval prompt's
  terminal checks, beside C001-TS-1326, C001-TS-1327 and C001-TS-1333; before a trust prompt, with
  and without the notice, in C001-T-086; before exit with `<F>` and before exit with status 3 in
  C001-T-087, which builds the exit-code mapping with both statuses (status 3 added to check (5)
  by the D-045 revision, critic observation of the D-045 re-review); before exit with 130 and with
  143 in C001-T-088.

C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 (C001-REQ-1242) are `@unix` too (row
above; D-045, Q-ctrlwindows-01): a terminal standard error on the Windows leg is a ConPTY pseudo
console, and so is the captured pseudo-terminal of C001-TS-1302, and ConPTY adds raw control
sequences of its own to every transcript (probe part (b) of the C001-TC-084 note). Under D-050,
C001-TS-1302 and C001-TS-1328 run as `cfg(unix)` unit tests of their handler with a writer capture
in place of the pseudo-terminal (rows C001-TC-084 and C001-TC-085). C001-TC-084
covers Windows with the **Windows escaping check** of the note under C001-TS-1321, which
C001-DOD-037 also records: `#[cfg(windows)]` unit tests in `crates/oxigent-cli`, names prefixed
`win_escape_`, with the setup and the answer source of the C001-TC-084 row, a fresh run per input.
Each part runs in the task that builds its writer (placement rule, §8): the C001-TS-1301 rows, the
C001-TS-1302 tool name and the C001-TS-1318 update line through the permission handler in
C001-T-106; the C001-TS-1303 folder path through the trust handler in C001-T-086; the C001-TS-1320
key name in the `warning:` line and the C001-TS-1321 message in the error report through the
diagnostics sink in C001-T-087. Each of these tasks has C001-T-083, the seam of the terminal check
of standard error, in its `depends_on` closure.

C001-DOD-037 is met once every part of checks (1) to (5) and of the Windows escaping check has
passed on the Windows leg of `test`, and the escape-module tests of C001-TC-084 on Linux, macOS
and Windows, as a scenario of rule 4 of §8 counts when the last of its rows passes.

The session additions (§4.8) add seven `@unix` scenarios, each with its Windows coverage named:

- **C001-TS-1338** (C001-TC-120) reads the bytes of standard error at a terminal (D-045). Its
  Windows check is C001-TS-1339, which holds the same values and runs through the resume-display
  capture (`capture_` unit tests of `oxigent-cli`, a writer capture with the injected terminal
  check of C001-T-083) on Linux, macOS and Windows; C001-TS-1345, C001-TS-1347, C001-TS-1348 and
  C001-TS-1355 show a resume display at a terminal on Windows, by its texts.
- **C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350** (C001-TC-120) check exact lines
  of the text of standard error at a terminal, which on Windows has no line ends, because ConPTY
  renders a line feed as a cursor move (D-045; spec CR-128). Their Windows check is rows 2 to 9 of
  C001-TS-1351 through the resume-display capture, with exact bytes, on Linux, macOS and Windows.
- **C001-TS-1374** (C001-TC-122) reads the bytes of standard error at a terminal (D-044). Its
  Windows check is the `win_restore_` unit tests of C001-TC-122, with the setup of check (5) above,
  a fresh run per end of C001-TS-1372 and the two result texts of the note under the scenario.
  C001-DOD-038 records it and is met once every end has passed with both result texts on the
  Windows leg of `test`.
- **C001-TS-1380** (C001-TC-121) needs a current directory that no longer exists, which Windows
  does not allow (note under the scenario). It has no Windows check, because the case cannot occur
  through the binary on Windows.

## 6. NFR test strategy
| NFR | Test case or job | Method in this plan | Environment | Evidence |
|---|---|---|---|---|
| C001-NFR-001 | C001-TC-091 | criterion with `iter_custom` timing batches of agent steps; release build; persistence on; rules from three settings layers; scenarios (a) to (d) of the NFR; at least 1 000 steps per scenario; each criterion sample is a batch mean of agent-step durations, and a reporter computes the p95 per scenario over these samples and fails above 5 ms (C001-NFR-001 Metric, sweep SW-B-02). Scenarios (a) and (b) run from C001-M-02 on for information (C001-T-104); (c), (d), the reporter and the gate come with C001-T-089 | `bench` job, `linux` gate; macOS and Windows for information | C001-DOD-014 |
| C001-NFR-002 | C001-TC-092 | Variants: SDK interrupt, SDK cancel, CLI Ctrl+C, CLI termination signal; 50 runs each; time from the call to the later of the last stream message and the exit of the last PID of the tree (Linux and macOS: `kill(pid, 0)` polled every 10 ms; Windows: `tasklist` polls with each poll's duration recorded, no `OpenProcess` under `unsafe_code = "forbid"`; sweep SW-B-05, plan critic CR-75); decision rule of the C001-TC-092 data: a run at or under 1 000 ms passes, a run above 1 000 ms whose time minus its last poll duration is at most 1 000 ms is repeated once and the repeat fails above 1 000 ms, any other run above 1 000 ms fails; the debug smoke run in `test` checks the stream end and the tree exit without the threshold; the 50-run loop `#[ignore = "nfr"]`, run with `--ignored`; real clock; on Windows the CLI variants run in ConPTY mode from the PowerShell step of §7, the harness preflight passing before the CLI Ctrl+C variant (C001-ADR-011 rules 3 and 5) | `nfr` job on `OS3`; the smoke run in `test` on `OS3` | C001-DOD-015 |
| C001-NFR-003 | C001-TC-093 | Runs and captured outputs as listed in the NFR, the slow-helper run with a helper that answers after 11 s so that the C001-REQ-0209 warning is captured (sweep SW-B-06); diagnostics at the most detailed level; the scanner looks for every canary and every 8-character substring of it | `OS3` | C001-DOD-016; C001-DOD-017 review |
| C001-NFR-004 | `deny` job | Three checks, each with its own count in the log: (a) `cargo deny check bans` with `openssl`, `openssl-sys` and `native-tls` on the deny list, and `cargo tree -i openssl-sys`, `-i native-tls` print nothing; (b) the same run with `aws-lc-sys` on the deny list while ring is the provider, and `cargo tree -i aws-lc-sys` prints nothing; (c) a source search of every workspace crate, the cli crate included, finds 0 calls of `install_default` on a rustls `CryptoProvider` | `linux` | C001-DOD-018 |
| C001-NFR-005 | `deny` job, `audit` job | `cargo deny check advisories` on each pull request; weekly `cargo audit` | `linux` | C001-DOD-019 |
| C001-NFR-006 | C001-TC-094; `deny` job | Per C001-ADR-009 point 6: tests in the unpublished test crate `oxigent-it`; recording connector installed through the hidden function (SDK) or `OXIGENT_TEST_CONNECTOR` (test build of the binary), the binary's runs observed through a local recording server that counts accepted connections, because its connector records stay in its own process (Q-connectorrecords-02; also C001-TS-1236, C001-TS-1249); RFC 5737 addresses routed to local servers; `NO_PROXY` lists the mock server; `HTTP_PROXY`/`HTTPS_PROXY` point to the recording proxy; sessions: web tools denied, one approved WebFetch without and with the proxy opt-in, key-helper credential; assertion: 0 connections and 0 requests to other hosts, where connections to the recording proxy's address are expected and each proxied request counts by its target host (sweep SW-B-09). The `release-features` step of the `deny` job checks with `cargo tree -e features` that the release binary resolves without `test-connector` | `linux` | C001-DOD-020; C001-DOD-021 review |
| C001-NFR-007 | C001-TC-095 | Walk of `~/.oxigent/` after the scripted session; files 0600, directories 0700; the Bash tool's spill file included, whose mode C001-T-093 now fixes (D-053, Q-d053-01) | `unix` | C001-DOD-022 |
| C001-NFR-008 | C001-TC-096; the 200-run loop of C001-TS-0906 in C001-TC-070 | The child's mocked model answers with delays; 200 kill runs per platform (SIGKILL or `TerminateProcess`) at seeded random points drawn between the child's first reported transcript record and its expected end; each run records from the child's exit status whether the child was still running at the kill and draws again when it was not; the report counts the kills that fell inside the run; the seed of a failing run is printed and kept as a regression case; resume and compare with the records the child reported. Both 200-run loops are `#[ignore = "nfr"]` in the default test jobs; a smoke run of 5 iterations of C001-TS-0906 stays in the `test` job (critic CR-32) | `nfr` job on `OS3` (Linux, macOS, Windows); the smoke run in `test` on `OS3` | C001-DOD-023 |
| C001-NFR-009 | C001-TC-097 | 10 000 cases per input kind on every run, set in the code (sweep SW-B-17); kept seeds replayed | `linux` | C001-DOD-024 |
| C001-NFR-010 | `msrv` job (C001-TC-098); release record | Build and test on the declared `rust-version`; the equality of that version with the latest stable Rust minus 2 releases is checked on the day the release is prepared and again on the day of the release tag, each check dated in `docs/release-record.md` (C001-T-095; Q-msrvdrift-01, spec CR-121, CR-124) | `linux`; release preparation and tagging | C001-DOD-025 |
| C001-NFR-011 | C001-TC-083 with its extensions (C001-T-084: C001-TS-1216, the line-based run; C001-T-085: C001-TS-1224; C001-T-087: the standard-error and `<F>` steps of C001-TS-1215 and C001-TS-1223; C001-T-088: the interrupted JSON-lines run); C001-TC-121 (C001-TS-1336, C001-TS-1361, C001-TS-1378 and the C001-NFR-011 listing run, §4.8); C001-TC-122 (the records of C001-TS-1373); harness C001-TC-004 | `jsonschema` per C001-ADR-004 (dev-dependency with `default-features = false`, in-memory retriever, the 50-interfaces schemas registered under their `$id`, format assertions off); every record of the runs named in the NFR validates, the `--list-sessions` records in `json` and JSON-lines against C001-IF-016 (`cli-session-list.schema.json`); one failing record fails the test | `OS3` | C001-DOD-026 |
| C001-NFR-012 | `coverage` job and nightly `coverage-doctests` job (C001-TC-098) | `cargo llvm-cov --workspace` including the `oxigent-it` tests; gate of 80 % line coverage per library crate from C001-T-095 on; `oxigent-cli` and `oxigent-it` are outside the gate. The pull-request gate leaves doctests out, since cargo-llvm-cov covers them only on a nightly toolchain, so its figure is a lower bound of the metric; the nightly `coverage-doctests` run adds `--doctests` and reports the metric as C001-NFR-012 states it, from unit, integration and doc tests, per library crate (sweep SW-B-23) | `linux` | C001-DOD-027 |
| C001-NFR-013 | `metadata` job | `cargo metadata` check of C001-T-002 | `linux` | C001-DOD-028 |
| C001-NFR-014 | `semver` job (C001-TC-098) | cargo-semver-checks from the first publication; "not published" before | `linux` | C001-DOD-029 |
| C001-NFR-015 | `test` and `test-windows-no-gitbash` jobs | Every test case of §4 except C001-TC-091, C001-TC-099 and C001-TC-100 on `OS3`; Bash tool and CLI groups in `win-nogb` per §3 | `OS3`, `win-nogb` | C001-DOD-030 |
| C001-NFR-016 | C001-TC-100 | Scenario set of §9; 3 runs per side; completed on a side with at least 2 of 3; share = (number of scenarios completed on both sides) ÷ (number of scenarios the oracle completes), at least 80 % per evaluation run; a scenario that only the runtime completes does not raise the share (C001-NFR-016 Metric, Q-evalratio-01, sweep SW-C-01); report with prompt and description versions and the per-run outcomes | `manual` | C001-DOD-031 |

## 7. CI jobs
| Job | Trigger | Platforms | Runs | Required |
|---|---|---|---|---|
| `fmt`, `clippy` | pull request | `linux` | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; from C001-T-146 on, the console-check helper program outside the workspace (`tools/console-check/`; C001-ADR-014 rule 6, exact spelling confirmed in C001-T-146): `fmt` adds `cargo fmt --check --manifest-path tools/console-check/Cargo.toml`, and `clippy` adds `cargo clippy --locked --manifest-path tools/console-check/Cargo.toml --target x86_64-pc-windows-msvc -- -D warnings`, with that target added to the job's toolchain; if that check build does not run on Linux, the helper's clippy command moves into the Windows-only step "Build the console-check helper program" of `test`, with the `clippy` component added there (C001-ADR-014 rule 6) | yes |
| `test` | pull request | `OS3` | `cargo test --workspace --all-targets`: from C001-T-077 on two steps, a Windows-only step (`if: runner.os == 'Windows'`) with `shell: pwsh` and the `bash` step for Linux and macOS, because the CLI targets deliver Ctrl+C (C001-ADR-011 rule 5); doctests; the release-build gate step `cargo test --release -p oxigent-tools --test markdown_gate`, which holds the 10 s bound of the converter gate (C001-TC-006, C001-ADR-012 rule 7) on the three platforms; the release-build step `cargo test --release -p oxigent-core --test bash_nesting`, which holds the 2 MiB stack check of C001-TC-110 (D-031) on the three platforms; `oxigent-tools` web tests and `oxigent-it` with `test-connector`; every non-`@oracle`, non-`@slow` test case; from the D-052 investigation task on, the Windows step runs `cargo test --workspace --all-targets --no-fail-fast` (Q-d052-01), so that a hanging or failing test binary does not keep the later binaries from running; while D-052 is open, the Windows step skips the `cli_*` test targets of `oxigent-it` (`crates/oxigent-it/tests/cli_*.rs`, `cli_harness.rs` included), which `test-windows-cli` runs, prints the targets it leaves out, and runs the every-target check: it lists every target that `cargo test --workspace --all-targets` runs (the lib, bin, integration-test, example and bench targets of every package of the workspace), compares that list with the targets that the Windows step and `test-windows-cli` select, prints it, and fails when a target of it runs in neither (critic CR-108); the unit tests of `oxigent-cli` stay in it (Q-d052windows-01; C001-T-139, "Windows CLI job"); the smoke run of C001-TC-092 (`nfr002_latency`) stays in the Windows step: its CLI runs are Windows CLI runs outside the `cli_*` targets and stay blocking while D-052 is open, and a hung attempt is recorded in D-052 and rerun by hand, the green rerun attempt counting (Q-d052blocking-01; §7 D-052 note); the Linux and macOS step is unchanged; from C001-T-146 on, a Windows-only step "Build the console-check helper program", placed before the Windows test step, builds the console-check helper program (`tools/console-check/`, C001-ADR-014 rule 1; §2 `console-check`) with `cargo build --locked --release --manifest-path tools/console-check/Cargo.toml --target-dir target/console-check` (C001-ADR-014 rule 5) on the helper program's own manifest and lock file, into its own target directory: the helper program lies outside the workspace crates (10-spec Q-consoletest-01), so `cargo test --workspace` neither builds nor lists it, and the every-target check above leaves it out; a build failure fails this step on its own, before any test runs; the step also runs the helper's clippy command when the `clippy` row's fallback applies (C001-ADR-014 rule 6); the console checks of C001-TC-124 (§5 `@windows-gitbash` and CAP-07 `@windows` rows) use the program it built | yes |
| `test-windows-cli` | pull request (the triggers and the `if` of `test`) | `windows-latest`, `shell: pwsh` (C001-ADR-011 rule 5) | While D-052 is open (Q-d052windows-01): only the `cli_*` test targets of `oxigent-it`, with `--no-fail-fast` and the features of `test`, under `continue-on-error: true`; on failure uploads `target/cli-hang/` as the artifact `cli-hang-report-cli`; created by the first commit of C001-T-139 after Round 27, removed by its restoring commit (step 4), which brings the `cli_*` targets back into the Windows step of `test` (C001-T-139, Targets) | not required (a green attempt is the Windows evidence of the `cli_*` targets; D-052 note below) |
| `test-linux-root` | pull request | `linux` container as user ID 0 | The `linux_root_` tests of C001-TC-040: C001-TS-0714 and the root row of C001-TS-0721 (C001-T-121) and the root-gated module test of C001-T-042; skips with a printed notice until `crates/oxigent-core/tests/modes.rs` exists, then fails when 0 such tests ran | yes |
| `test-windows-no-gitbash` | pull request | `win-nogb` | `nogitbash_` groups; Bash tool and CLI groups asserting shell-not-found; from the D-052 investigation task (C001-T-139) on, the step "Run the nogitbash_ groups" passes `--no-fail-fast` through `scripts/ci/run_filtered_tests.py` (`python scripts/ci/run_filtered_tests.py nogitbash_ --workspace --no-fail-fast`, the flag placed before `--` of the `cargo test` command line), so a failing test binary does not keep the later ones from running; the step still fails when any test failed (Q-d052-01, CR-95); not split while D-052 is open (Q-d052windows-01): it selects tests by name (`nogitbash_`), not by binary, and its only test in a `cli_*` binary, `cli_single_turn` › `nogitbash_cli_ts_1306_a_variable_naming_no_file_gives_the_shell_not_found_result`, runs the binary with standard input closed and no pseudo-terminal, where no hang of D-052 has occurred; moving it would need a second job without Git for Windows (C001-T-139, "Windows CLI job") | yes |
| `msrv` | pull request | `linux` | build and test on the declared `rust-version`; from C001-T-095 on, the pinned compile-fail comparison of C001-TC-001 (plan critic CR-76) | yes |
| `deny` | pull request | `linux` | `cargo deny check licenses bans advisories sources`; from C001-T-146 on, a second run of the same check on the helper program's manifest `tools/console-check/Cargo.toml` with the root `deny.toml`, which checks the program's own licence and makes any later dependency of it fail or show (C001-ADR-014 rules 2 and 6, exact spelling confirmed in C001-T-146); `cargo tree` checks for `aws-lc-sys`, OpenSSL, `native-tls` and `jsonschema` features; the source search for `install_default` of check (c) of C001-NFR-004; step `release-features`: `cargo tree -e features` on the release binary shows no `test-connector` (prints "not yet enabled" until C001-T-092) | yes |
| `coverage` | pull request | `linux` | cargo-llvm-cov report; gate from C001-T-095 on; the `terminal-reasons` step of C001-TS-01055 after the run (C001-TC-003) | yes (gate from M-07) |
| `coverage-doctests` | nightly | `linux` | `cargo llvm-cov --workspace --doctests` on the pinned nightly of the `doc` job, with the features of the `coverage` job; reports line coverage per library crate from unit, integration and doc tests (C001-NFR-012; sweep SW-B-23) | alert |
| `metadata`, `semver`, `doc` | pull request | `linux` | C001-NFR-013 check; cargo-semver-checks and C001-TC-001 with its semver step (from C001-T-095 on); doctests and documentation link check; the signature-sheet checker with the error-surface check of C001-TS-01087 (C001-TC-016, C001-T-132) on the rustdoc JSON of the pinned nightly | yes |
| `nfr` | push to the main branch, nightly, manual dispatch before each milestone tag | `OS3` | C001-TC-092 and C001-TC-096 in release builds with `--ignored`, so that their `#[ignore = "nfr"]` loops run (sweep SW-B-04, SW-B-10), and the `#[ignore = "nfr"]` 200-run loop of C001-TS-0906 in C001-TC-070 (with `--ignored`; §1); each step skips with a printed notice until its test file exists; from C001-T-090 on the `nfr002_latency` step is two steps, a Windows-only step (`if: runner.os == 'Windows'`) with `shell: pwsh` and the `bash` step for Linux and macOS (C001-ADR-011 rule 5); `nfr008_kill` keeps the job default `bash`, because it delivers no Ctrl+C; while D-052 is open, the Windows CLI runs of the `nfr002_latency` loop stay in this job, a hung attempt is recorded in D-052 and rerun by hand, and the green rerun attempt is the `nfr` evidence, recorded as "run ID / attempt"; the `nfr008_kill` and `ts_0906` steps run even when a `nfr002_latency` step fails, so a hang there does not skip them (Q-d052blocking-01, critic CR-103; §7 D-052 note) | before a milestone tag |
| `bench` | push to the main branch, manual dispatch before each milestone tag | `linux` gate; macOS and Windows for information | C001-TC-091; skips with a printed notice until the benchmark exists; scenarios (a) and (b) for information from C001-T-104 on; p95 reporter and 5 ms gate from C001-T-089 on | before a milestone tag |
| `audit` | weekly | `linux` | `cargo audit` | alert |
| `slow-tests` | weekly, before each milestone tag | `OS3`: C001-TC-051 and C001-TC-064 on all three platforms (C001-DOD-006) | `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop` from C001-T-138 on (D-051, Q-d051-01, Q-slownfr-01; before it `cargo test --workspace -- --ignored`, C001-T-102): every ignored test except the real-API tests and the `#[ignore = "nfr"]` loops, so the `@slow` set; the loops run only in `nfr` ("Ignored test sets", §5) | before a milestone tag |
| `api-smoke` | manual dispatch with secrets | operator runner | `cargo test -p oxigent-it --test real_api_smoke -- --ignored real_api_` (C001-TS-02001 against the real Messages API: one text turn, one custom-tool round); uploads the raw event log with header values redacted; `real_api_web_search` for the C001-AS-04 check of C001-T-065; with `oracle` and `eval`, the only jobs that run the real-API tests (naming rule, §5) | once before the C001-M-02 tag; the WebSearch check before the C001-M-04 tag |
| `oracle` | manual dispatch with secrets | operator runner | C001-TC-099 | before the implementation gate |
| `eval` | manual dispatch with secrets | operator runner | C001-TC-100 | before each prompt-changing milestone and the implementation gate |

C001-T-002 creates the pull-request jobs: `fmt`, `clippy`, `test`, `test-linux-root`,
`test-windows-no-gitbash`, `msrv`, `deny` (with the placeholder step `release-features`),
`coverage`, `metadata`, `semver` and `doc`. C001-T-102 creates `nfr`, `bench`, `audit` and
`slow-tests`. C001-T-105 creates `api-smoke`, C001-T-096 `oracle` and C001-T-097 `eval`. Later tasks
change jobs created earlier: C001-T-104 replaces the skip notice of `bench` with scenarios (a) and
(b), C001-T-089 adds the p95 reporter and the gate of `bench`, C001-T-092 switches on the
`release-features` step of `deny`, C001-T-090 and C001-T-093 run their `nfr` steps with
`--ignored`, C001-T-065 adds the ignored test `real_api_web_search` to
`api-smoke`, C001-T-095 makes `coverage` a gate, adds C001-TC-001 to `semver` and creates the nightly
`coverage-doctests` job (sweep SW-B-23), C001-T-138 changes the `slow-tests` command to
`cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop` in
`.github/workflows/scheduled.yml` (D-051, Q-d051-01, Q-slownfr-01), renames the loop test of
C001-TS-0906 under the `nfr_loop` rule of §5 and updates the step filter of `nfr` in
`.github/workflows/ci.yml` to the new name, and the
C001-T-134 adds the release-build step of C001-TC-110 to `test`. C001-T-139 (D-052) adds
`--no-fail-fast` and the `cli-hang-report` upload to both Windows test steps (a48f47a); its first
commit after Round 27 takes the `cli_*` targets of `oxigent-it` out of the Windows step of `test`
and creates `test-windows-cli` (Q-d052windows-01); its step 2 adds a temporary reproduction
workflow under `.github/workflows/` that repeats the full Windows test step from PowerShell, `cli_*`
targets included (Q-d052recur-01), and removes it before step 4; its restoring commit (step 4)
brings the `cli_*` targets back into the Windows step of `test` and removes `test-windows-cli`
(C001-T-139, Targets). C001-T-146 adds the Windows-only step "Build the console-check helper
program" to `test`, before the Windows test step (D-057; the program in `tools/console-check/`, C001-ADR-014 rule 1),
and the helper-program commands of C001-ADR-014 rule 6 to `fmt`, `clippy` and `deny` (§7 table).
Under C001-ADR-011
rule 5, C001-T-077 splits the `cargo test --workspace --all-targets` step of `test` and C001-T-090
splits the `nfr002_latency` step of `nfr`: each Windows leg gets its own step with `shell: pwsh`,
never a job default and never `shell: bash` (Git Bash on `windows-latest`); the Linux and macOS
legs keep `bash`. Any later Windows step that delivers Ctrl+C follows the same rule; behind another
launcher, such as the one of `test-windows-no-gitbash`, it counts as compliant only when the harness
preflight passes behind that launcher. The release-build gate step of `test` is already in
`.github/workflows/ci.yml`; C001-T-005 owns it (record correction); C001-T-064 keeps it green.

D-052 (Q-d052-01 "Investigation task", 20-plan questions-log Round 21): CLI end-to-end tests on the
Windows leg of `test` hang now and then for 90 s (C001-TS-0823 in C001-TC-088, C001-TS-1237 in
C001-TC-087) and stop the Windows step, so the Windows evidence of the test binaries after them is
missing from that run. The C001-M-07 investigation task C001-T-139 (§11 item 85) makes two
changes to the test setup. First, it adds `--no-fail-fast` to both Windows test steps in
`.github/workflows/ci.yml`: the Windows `shell: pwsh` step of `test`, and the step "Run the
nogitbash_ groups" of `test-windows-no-gitbash`, which passes the flag through
`scripts/ci/run_filtered_tests.py` (§7 table); the Linux and macOS step of `test` is unchanged, and
a failing test still fails each step (CR-95). Second, it adds hang diagnostics to the CLI harness of
`crates/oxigent-it/src/cli/`: when a wait of a CLI test times out, the harness prints, and the
Windows legs upload as the artifact `cli-hang-report`, the pseudo-terminal transcript read so far,
the captured standard output and standard error, the `mock-api` request log of the run, and the
child's process ID with its state from a non-blocking wait (still running, or its exit status). The
report holds no process tree: no crate of the pinned set gives one safely on Windows, and the task
adds no crate (CR-95). The task then finds whether
the CLI or the harness is at fault and fixes it. It owns no test case: the diagnostics are harness
code that every CLI test runs, and they run no scenario and no NFR method. Its evidence is the
Windows runs of C001-TC-087 and C001-TC-088, which its `verified_by` names, as C001-T-138 names the
test cases whose runs are its evidence. Since step 3 (the Windows reader of C001-ADR-015) it adds
tests that run no scenario, as extensions of test cases of other tasks (§4.6, §4.8; critic CR-124);
its `verified_by` and the scenario mapping are unchanged:

- the `line_editor` unit tests (`crates/oxigent-cli/src/terminal/line_editor.rs`, the DEL and C1
  range included) and the unit test
  `read_ahead_on_a_pipe_a_line_entered_during_a_turn_is_discarded_at_the_prompt`
  (`crates/oxigent-cli/src/input.rs`), in C001-TC-085: they are unit tests of `oxigent-cli`, not
  `cli_*` targets, so their Windows evidence is the blocking Windows leg of `test` (`win-gb`);
- the regression test `cli_session_line_type_ahead_then_end_of_input_d052` in
  `crates/oxigent-it/tests/cli_session_line.rs`, in C001-TC-122: it runs in a `cli_*` target, so
  while D-052 is open its Windows evidence follows the evidence rule of `test-windows-cli` below,
  and after the restoring commit the Windows leg of `test`.

Since 20-plan questions-log Rounds 26 and 27 (Q-d052recur-01 "No, find the cause",
Q-d052windows-01 "Targeted: CLI tests apart"; `handoff.md` rule "D-052 recurrence and the Windows
CLI job"; §11 item 89), the hang has recurred on main's code (`ci` run 47769870441 attempt 1,
C001-TS-0823), and the "not reproduced" outcome of Q-d052repro-01 is dropped:

- **Windows CLI job:** while D-052 is open, the Windows step of `test` skips the `cli_*` test
  targets of `oxigent-it` and the non-blocking job `test-windows-cli` runs them (§7 table); no test
  is marked ignored, and `test-windows-no-gitbash` is not split. The runs of C001-TC-087 and
  C001-TC-088 on Windows are then attempts of `test-windows-cli`, and after the restoring commit
  the counted runs of C001-T-139 in the Windows leg of `test` (§8).
- **Evidence rule:** the Windows evidence of a scenario or test that runs in a `cli_*` target is a
  green attempt of `test-windows-cli` on the same commit, recorded as "run ID / attempt"; a hung
  attempt is rerun as a new attempt on the same commit. Every hung attempt of `test-windows-cli`,
  and every CLI test that reaches its harness timeout in any other job, is recorded as D-052
  evidence in C001-T-139's report with its "run ID / attempt" and its hang-report artifact. A
  timeout is the task in progress's own failure, not D-052 (Q-t139early-01, Round 25, "added";
  critic CR-106), when it occurs in a test that the task added, or when its hang report points to
  the task's own changes (harness modes, hold step); a timeout in a done test whose change by the
  task is an assertion only stays D-052 evidence. C001-TS-1339, the Windows check of C001-TS-1374 (C001-DOD-038), the
  `conversation_end_` tests and `listing_ts_1371` are unit tests of `oxigent-cli`, not `cli_*`
  targets: their Windows evidence stays in the blocking Windows leg of `test` (`win-gb`). "Every
  leg" and "all-green run" mean every blocking leg: every job of `ci` except `test-windows-cli`
  (`handoff.md`, same rule, point 4).
- **Blocking CLI runs and reruns (Q-d052blocking-01, 20-plan questions-log Round 29, "Keep
  blocking, rerun counts"; critic CR-103):** the CLI runs of `nfr002_latency` (C001-TC-092: the
  smoke run in the Windows step of `test` and the loop in the Windows leg of `nfr`) are Windows CLI
  runs outside the `cli_*` targets; they stay blocking while D-052 is open. A hung attempt of a
  blocking leg is recorded in D-052 with its run ID and hang report, then rerun by hand; the green
  rerun attempt counts as the all-green run, or as the `nfr` evidence, recorded as "run ID /
  attempt". The same holds for the Linux and macOS `cli_*` targets in `test`, `msrv` and
  `coverage`. This rerun rule does not apply to the counted runs of C001-T-139, which follow the
  counted-run rule of C001-T-139, "Counted runs" (critic CR-111; §8): a counted attempt is a new
  `ci` run on the counted-run commit or a re-run of all its jobs, never a re-run of failed jobs
  only; it counts when every job that runs in it is green and no CLI test reaches its harness
  timeout; a timeout in any job resets the count to 0, is D-052 evidence and sends C001-T-139 back
  to step 2. Any other red leg also resets the count to 0, except a leg with an external cause
  (P-01, Q-countedyank-01, 20-plan questions-log Round 35; C001-T-139, "Counted runs", bullet
  "External cause"; `handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4): a red
  leg whose cause lies outside the repository (for example a crates.io yank or a new advisory in
  the `deny` job, a runner outage, a network outage of the runner) does not reset the count when
  every test that ran in the attempt passed and no test reached its harness timeout. The attempt
  does not count and does not reset: the count stays where it was. The implementer classifies the
  cause with evidence from the job log and reports it at once, before the next counted attempt; an
  unclear case goes to P-01. A cause that needs a change in the repository is fixed in a separate
  commit that changes only what the cause needs (for example `Cargo.lock`), with its own green
  `ci` run; that commit becomes the counted-run commit and the count goes on from where it was
  instead of restarting from 0. A fix that needs more than `Cargo.lock` or a CI setup step goes to
  P-01 first (`handoff.md`, "D-052 recurrence and the Windows CLI job", point 4). A failing test, a test that reaches its harness timeout and a hang
  still reset the count to 0. The `nfr008_kill` and `ts_0906` steps of `nfr` run even when
  `nfr002_latency` fails. "The Windows CLI job keeps a hang out of the blocking legs" holds only
  for the Windows `cli_*` targets.
- **Stop rule:** when the time box of steps 2 and 3, or a later box that P-01 set, ends without a
  named cause, and when the step-3 box of Q-d052fix-01 ends before the step-3 end commit, that is
  without the fix committed and its regression test green on the three platforms, C001-T-139 stops
  `blocked` with the hang reports gathered, keeps step 1 and `test-windows-cli`, and D-052 stays
  open for P-01's decision; the stop is no way to be done (C001-T-139, "Time box and stop rule").
- **Closing count of D-057 and D-052 (10-spec Q-winconsole-02, "100 under load", questions-log
  Round 53):** C001-T-139 found D-057 as the cause (Git Bash on the console of the runtime
  process), and C001-T-146 removes it. The race is inferred, not scripted (notes under
  C001-TS-0573, C001-TS-02100 and C001-TS-07546), so its test evidence is a count, the evidence of
  C001-T-139, which owns no test case (paragraph above):
  1. **100 count jobs of the full Windows test step under CPU load** (20-plan questions-log
     Round 31, Q-d057count-01 "Full step, like the repro"; critic CR-116): each job runs, on
     `windows-latest` under the CPU load of d052-repro 47854825460, the full Windows test step
     exactly as d052-repro ran it: `cargo test --workspace --all-targets --no-fail-fast` with the
     features of `test`, from a `shell: pwsh` step, with the default number of test threads, the
     `cli_*` targets of `oxigent-it` included. Before that step, each job runs the setup of the
     Windows leg of `test`, the step "Build the console-check helper program" of C001-ADR-014
     included, so the console checks of C001-TC-124 run as they do in `test`. The jobs run on the
     count commit, which has C001-T-146 done and, since 2026-12-08, the step-3 end commit of
     C001-T-139 (the Windows reader of C001-ADR-015; C001-T-139, "Count commit"), so the count
     confirms both fixes. The count holds at 100 (critic CR-113):
     - a job counts when it ends green and no CLI test in it reached its harness timeout;
     - a CLI test that reaches its harness timeout resets the count to 0; it is D-052 evidence with
       its hang report and sends C001-T-139 back to step 2, within what remains of its time box
       (what remains of the step-3 box of 16 h from 2334c95, Q-d052fix-01; C001-T-139, Intent, "Time box and stop rule" and "Time used");
     - a job that ends red from a failing CLI test resets the count to 0 and sends C001-T-139 back
       to step 2 the same way, unless its report shows a cause other than unread input (a lost
       input record can end in a wrong answer instead of a wait); a red job with such another
       cause neither counts nor resets, and a product or harness fault gets its defect;
     - a failing console check of C001-TC-124 resets the count to 0 too, as the regression test of
       D-057; it is a fault of the fix, not a return to step 2: it gets its defect against
       C001-T-146 (`sdd defect add --ref C001-T-146`), and the count restarts on a new count commit
       after the fix of that defect;
     - a red job in which only other tests fail (neither CLI tests nor the console checks of
       C001-TC-124) neither counts nor resets, and a product or harness fault gets its defect;
     - a runner fault or a cancelled job neither counts nor resets; neither does a job red for a
       cause outside the repository with every test passed (Q-countedyank-01; C001-T-139, "Count
       rule", bullet "External cause"). When that cause needs a fix commit (for example a
       `Cargo.lock` update), the commit does not reset the count under the freeze: the count goes
       on from where it was on a new count commit, a push after the fix that changes
       `d057-count.yml` (C001-T-139, "Commits during the count"; `handoff.md`, rule "D-052
       recurrence and the Windows CLI job", point 2, "Freeze").

     The jobs are not attempts of `ci`; the workflow that runs them, the load and the count commit
     are C001-T-139's to state ("Closing count"). The report of C001-T-139 records each job as
     "run ID / job" with its outcome, and the count. Q-winconsole-02 makes this count the
     condition for the Windows `cli_*` targets to leave `test-windows-cli`, so the 100 jobs come
     before the restoring commit.
  2. **The 10 counted attempts** of C001-T-139 on the restoring commit, under the counted-run rule
     of the bullet "Blocking CLI runs and reruns", with its external-cause exception
     (Q-countedyank-01, 20-plan questions-log Round 35).

## 8. Entry and exit criteria per milestone
The milestone goals and exit criteria are in `10-strategy.md` §3; the rows below add the test view.
Exits are stated by test-case ranges plus the test cases numbered outside them (C001-TC-102 to
C001-TC-105, C001-TC-107 to C001-TC-125), which the Test cases column names in the milestone that
runs them; `10-strategy.md` §3 and the hand-off gates name the same set (§11 item 42). A scenario
that one milestone's capability defines but a test case of a later milestone runs counts in that
later milestone: C001-TS-0762 (CAP-07) in C001-TC-059 of C001-M-04, C001-TS-0811 (CAP-08) in
C001-TC-080 of C001-M-06, and every scenario that the table below sends to a test case of a later
milestone (column "Run by"). A test case that later tasks
extend (§4 Task column) meets its exit only when the extending tasks of the same milestone are done;
C001-TC-091 starts in C001-M-02 (C001-T-104, information only) and counts in the C001-M-07 exit.
C001-TC-045 is extended across milestones: C001-T-047 meets the C001-M-03 exit with every step
except the Bash-output steps of C001-TS-0856 and C001-TS-0857, which need the Bash tool
(C001-T-051, C001-T-053); those two scenarios count in the C001-M-04 exit through C001-T-053. No
task of an earlier milestone depends on a task of a later one: the C001-M-04 entry already
requires the C001-M-03 exit, so C001-T-047 is done before C001-T-053 starts. Nine more test cases
are extended across milestones in the same way (table below): C001-TC-003 by C001-T-095
(C001-M-07), C001-TC-005 by C001-T-039 and C001-T-120 (C001-M-03), C001-TC-037 by C001-T-133
(C001-M-05, rows 6 and 7 of C001-TS-0743, critic CR-93), C001-TC-006 by C001-T-064
(C001-M-04), C001-TC-015 by C001-T-050 (C001-M-04), C001-TC-024 by C001-T-124 (C001-M-05),
C001-TC-034 by C001-T-050 (C001-M-04, the key-helper parts), C001-TC-043 by C001-T-133
(C001-M-05, C001-TS-07509 to C001-TS-07514 of the D-012/D-013 spec revision) and C001-TC-039 by
C001-T-135 (C001-M-05, the two D-034 rows of C001-TS-0756). Rows of scenarios of C001-M-03 test
cases run in test cases of C001-T-134 (C001-M-05; rule 4 and the table below): rows 5 and 6 of
C001-TS-0732 (C001-TC-035), rows 7 to 9 of C001-TS-0747 (C001-TC-038), and the
`bypassPermissions` rows 4 and 5 of C001-TS-0711 and 3 and 4 of C001-TS-0712 (C001-TC-040); those
scenarios count in C001-M-05. Each meets the
exit of its own milestone with its module-level checks and its extensions of that milestone; the
scenarios of the later extension count in the later milestone. The hand-off revision and the
D-014 / D-015 revision (§12) extend ten more test cases of earlier milestones in C001-M-04:
C001-TC-002, C001-TC-004, C001-TC-013 and C001-TC-022 (C001-T-125), C001-TC-008 (C001-T-126), C001-TC-012 (C001-T-127), C001-TC-014 (C001-T-128), C001-TC-016
(C001-T-132), C001-TC-035 (C001-T-129) and C001-TC-043 (C001-T-130); each of these tasks depends
only on tasks of its own or an earlier milestone.

A scenario runs in a test case, or an extension, of the first task whose `depends_on` closure has
every part its steps need, never in the earlier task that builds the rule (critic CR-12 of the plan
re-review, applied in two passes, and critic CR-19 of the fix verification for C001-M-03). In
C001-M-03 the parts are the settings sources (C001-T-032), the programmatic layer (C001-T-033), the
merge that brings layer rules and keys to the engine and the request (C001-T-034), the trust
decision (C001-T-035), the trust filter that withholds or applies the sensitive keys of the project
and local files (C001-T-036), the engine (C001-T-043), the web-tool rules (C001-T-044), the
callback (C001-T-045), the session and saved updates (C001-T-046) and the turn-start reload
(C001-T-047). A scenario whose untrusted outcome relies on a withheld key, or whose trusted outcome
relies on a sensitive key applied, needs C001-T-036; a scenario that rewrites a file between turns
needs C001-T-047. The earlier task keeps module-level tests of its rule, named in
its done criteria, which run no scenario of that rule. Four reading rules decide what a step needs:

1. **Session level stands for the facade.** The facade maps its options onto the session
   configuration (C001-T-027 steps 1 and 3). A `@mock-model` scenario whose step names `query()`,
   a `Client` or an option can therefore run in an `oxigent-core` test that starts the session task
   of C001-T-019 with the same configuration and the mocked model client. A scenario that observes
   what only the facade does needs C001-T-027: building the options and its errors, the `Debug`
   output of the options, `Client::connect`, a custom tool registered on the options through the
   public `Tool` trait. A scenario that runs through the real HTTP client (`@mock-http`) needs
   C001-T-027 too, and C001-T-023 as soon as a request is answered; C001-T-028 and C001-T-029 are
   the first tasks with both. The scenarios run in the scenario tasks that depend on them
   (C001-T-115 and C001-T-116 on C001-T-028, C001-T-117 and C001-T-118 on C001-T-029), and the
   table splits the work between them by subject.
2. **Parts and their tasks.** The tool-use cycle, stop reasons and a turn ended by a failed request
   need the turn driver of C001-T-023 (with the dispatch of C001-T-022); usage and cost C001-T-016;
   partial messages C001-T-024; fallback models C001-T-025; limits C001-T-029; interrupt, cancel
   and close C001-T-030. A task of a later milestone has every task of earlier milestones done (the
   milestone entry), as C001-T-053 has C001-T-047 for C001-TC-045. A scenario task (C001-T-113 to
   C001-T-124) depends on the task or tasks it was split from, so its closure holds every part they
   have; the permission scenario tasks C001-T-119 to C001-T-121 depend on C001-T-036 and C001-T-046
   and so have the settings layers, trust, the trust filter, the engine, the callback and the
   updates; C001-T-119 also depends on C001-T-044 (new edge, CR-19) for the web-tool rules. The
   web-tool rules are not in the closure of C001-T-036 or C001-T-046.
3. **Stand-ins for built-in tools.** In C001-M-03 the permission scenarios of CAP-07 and CAP-08
   observe the permission outcome only (the call runs, is denied, or the callback is asked). A stub
   tool registered under the built-in name with its C001-IF-013 input schema stands in for the
   built-in tool, as the stub web tool of C001-TC-042 does. A scenario that observes the tool's own
   effect (the content of a written file, a Bash tool result) runs where the real tool exists.
4. **Rows.** An outline whose example rows need parts that no single task has runs each row in a
   test case of a task that has that row's parts; the scenario counts when the last of them is
   done, as C001-TS-0856 counts through C001-T-053.

**Needs rule** (Q-needscolumn-01, 20-plan `questions-log.md` Round 14). Each row of §4.6 to §4.8
whose scenarios run in an open task (C001-T-084 to C001-T-088, C001-T-106, C001-T-089 to
C001-T-099, C001-T-101, C001-T-107 to C001-T-112, the session-additions tasks of §4.8) ends its
Data cell with `Needs:`: the
requirements that its steps use beyond the requirement each scenario is written under, per home
or extending task, each with the scenarios that use it, or `none`. Part-level form (critic CR-69):

1. **Exclusion.** A requirement is left out only when every task that lists it in `implements` is
   in an earlier milestone than the home task, because the milestone entry puts each of those
   tasks in every closure (rule 2). For the C001-M-07 rows this covers every requirement that only
   tasks of C001-M-01 to C001-M-06 list. A requirement that a task of an earlier milestone and a
   task of the home's milestone both list (C001-REQ-1235, C001-REQ-1244 and others in the table
   below) is listed.
2. **Parts.** When one task lists the requirement, the entry names the requirement. When more than
   one task lists it, the entry names the requirement, the part that the steps use and the task
   that builds that part, as in "C001-REQ-1232, warning sink, C001-T-087 (C001-TS-1247)"; the table
   below gives the parts.

The rule: for each requirement in a scenario's own requirement plus its Needs, the home task or a
task in the home's `depends_on` closure lists it in `implements`; for a part-level entry, and for
an own requirement that more than one task lists, that task is the task that builds the part. A
row that fails is a placement fault, fixed before its home task starts. C001-T-099 and C001-T-101
own no row: the scenarios they list run in rows of other tasks.

| Requirement | Tasks that list it (`implements`) | Part named in Needs | Building task |
|---|---|---|---|
| C001-REQ-1201 | C001-T-077, C001-T-079, C001-T-103 (C001-M-01) | single-turn run | C001-T-079 (C001-T-077 builds the harness and the skeleton binary, C001-T-103 the pty spike) |
| C001-REQ-1230 | C001-T-079, C001-T-087 | status 0: the exit status of a single-turn run whose result is not an error | C001-T-079 (C001-T-087 keeps it in its exit-code mapping) |
| C001-REQ-1232 | C001-T-084, C001-T-087 | ERR-CLI-006 report: the report of a turn result with `is_error` true in a line-based conversation | C001-T-084 (Q-errreport084-01) |
| C001-REQ-1232 | C001-T-084, C001-T-087 | single-turn report: the same report for single-turn runs, reused from C001-T-084 | C001-T-087 |
| C001-REQ-1232 | C001-T-084, C001-T-087 | warning sink: the diagnostics sink of C001-T-087 step 3, which writes warnings and error messages escaped to standard error | C001-T-087 |
| C001-REQ-1234 | C001-T-088, C001-T-090 (C001-M-07), C001-T-103 (C001-M-01) | termination handling | C001-T-088 |
| C001-REQ-1235 | C001-T-003 (C001-M-01), C001-T-078 | usage error: the flag, value and input checks | C001-T-078 |
| C001-REQ-1239 | C001-T-088, C001-T-090 (C001-M-07), C001-T-100 and C001-T-103 (C001-M-01) | Ctrl+C handling | C001-T-088 |
| C001-REQ-1242 | C001-T-082, C001-T-106 | escape module | C001-T-082 |
| C001-REQ-1243 | C001-T-084, C001-T-100 (C001-M-01) | type-ahead queue | C001-T-084 |
| C001-REQ-1244 | C001-T-003 and C001-T-100 (C001-M-01), C001-T-083, C001-T-085, C001-T-106 | notice: the prompt preamble of C001-T-085 step 1, which discards the queued lines and pending input (through C001-T-083 and the queue hook of C001-T-084) and writes the ERR-CLI-009 notice | C001-T-085 |
| C001-REQ-1248 | C001-T-083, C001-T-106, C001-T-100 (C001-M-01) | restore sequence (own requirement only) | C001-T-083 (the writer; each write point is in the home task) |

Check of the D-046 revision (§11 item 78), with the placements of the table after this paragraph
and the edge C001-T-086 → C001-T-087: two record faults were found and fixed. (a) C001-TS-1233
(C001-TC-086, home C001-T-084) needs the ERR-CLI-006 report of C001-REQ-1232, which C001-T-084
builds (Q-errreport084-01) while only C001-T-087 listed the requirement; C001-REQ-1232 was added to
the `implements` of C001-T-084. (b) Rows 1 and 2 of C001-TS-1330 (C001-TC-085, home C001-T-088)
need the status 0 of C001-REQ-1230, which single-turn runs have had since C001-T-079
(C001-TS-1201, C001-TS-1261) while only C001-T-087 listed the requirement; C001-REQ-1230 was added
to the `implements` of C001-T-079.

Re-check in the part-level form (critic CR-69 to CR-71, 2026-12-06), against the `implements` and
`depends_on` of the task files of this revision: every own requirement and every Needs entry of
§4.6 passes. The part-level entries point to C001-T-078 (usage error), C001-T-079 (single-turn
run, status 0), C001-T-082 (escape module), C001-T-084 (ERR-CLI-006 report, type-ahead queue),
C001-T-085 (notice), C001-T-087 (single-turn report, warning sink) and C001-T-088 (termination and
Ctrl+C handling), and each is the home task or in its closure. C001-T-086 reaches the warning sink
only through the edge C001-T-086 → C001-T-087 (critic CR-62); before that edge its four warning
steps would fail the part-level rule although C001-T-084 lists C001-REQ-1232. C001-T-086 and
C001-T-106 reach the notice through C001-T-085. Own requirements that more than one task lists:
C001-REQ-1243 (C001-TS-1294, C001-TS-1295 in C001-T-084; C001-TS-1310, C001-TS-1324 in C001-T-106)
reaches C001-T-084; C001-REQ-1244 (C001-TS-1311, C001-TS-1312 in C001-T-106; C001-TS-1313 in
C001-T-086) reaches C001-T-085; C001-REQ-1248 (C001-TS-1326 to C001-TS-1330, C001-TS-1333 in
C001-T-084, C001-T-086, C001-T-088 and C001-T-106) reaches C001-T-083; C001-REQ-1242 (C001-TS-1301
to C001-TS-1304, C001-TS-1320, C001-TS-1321 in C001-T-106, C001-T-086 and C001-T-087) reaches
C001-T-082; C001-REQ-1234 and C001-REQ-1239 (C001-TS-1280, C001-TS-1281, C001-TS-1289 and
C001-TS-1290 in C001-T-088) are parts of the home task itself. The entries that CR-71 added name single-task requirements in the
closure: C001-REQ-1218 (C001-T-086 itself), C001-REQ-1202 (C001-T-079, through C001-T-085 and
C001-T-084) and C001-REQ-1222 with C001-REQ-1223 (C001-T-078, through C001-T-084 and C001-T-079).
The C001-M-07 rows keep `none`: the requirements their steps use are listed only by tasks of
C001-M-01 to C001-M-06, except the own requirements C001-REQ-1234 and C001-REQ-1239 of
C001-TS-1280 and C001-TS-1289 in C001-TC-092, which C001-T-090 lists and whose termination and
Ctrl+C handling C001-T-088 builds, in the closure of C001-T-090 through the milestone entry.
The rows of §4.8 are written for home tasks in C001-M-07: the CLI rows name the requirements of the
SDK task that their steps use, and the termination and Ctrl+C parts of C001-REQ-1234 and
C001-REQ-1239, which C001-T-090 also lists. Their check against `implements` and `depends_on` waits
for the planner's task files (§11 item 83).

| Rule built by | Its own checks | Scenarios as written | Run by | Why that task |
|---|---|---|---|---|
| C001-T-004 (Bash parser spike, M-01) | C001-TC-005 (module level; C001-T-039 adds per-row checks through the adapter) | C001-TS-0736 to C001-TS-0739 in the C001-T-120 extension of C001-TC-005 (`bash_rules.rs`, M-03) | C001-T-120 | They need the permission engine, the callback and a Bash call (rule 3); C001-T-039 comes before C001-T-043 and C001-T-045 |
| C001-T-005 (converter gate, M-01) | C001-TC-006 (module level) | C001-TS-0618, C001-TS-0619 in the C001-T-064 extension of C001-TC-006 (`web_fetch_tool.rs`, M-04) | C001-T-064 | They observe the WebFetch secondary request |
| C001-T-006 (message types, M-01) | C001-TC-001, C001-TC-002 | C001-TS-01031 in C001-TC-022; C001-TS-01038 in the C001-T-023 extension of C001-TC-017; C001-TS-01039 in C001-TC-017 | C001-T-024, C001-T-023, C001-T-019 | They run sessions; C001-TS-01031 needs partial messages, C001-TS-01038 tool rounds |
| C001-T-007 (result and system values, M-01) | C001-TC-003 (module level) | C001-TS-01053 and the rows `completed`, `max_turns`, `budget_exhausted`, `api_error` of C001-TS-01054 in the C001-T-029 extension of C001-TC-017; the two interrupt rows of C001-TS-01054 in C001-TC-028; its key-helper row in C001-TC-049 (M-04); C001-TS-01055 in the C001-T-095 extension of C001-TC-003 (a step of the `coverage` job, M-07); C001-TS-01111 in the C001-T-125 extension of C001-TC-004 (`schema_messages.rs`, M-04) | C001-T-029, C001-T-030, C001-T-050, C001-T-095, C001-T-125 | Rule 4: limits and cost (C001-T-029), interrupts (C001-T-030) and the key helper (C001-T-050) meet in no single task; C001-TS-01055 collects the result messages of the whole suite; C001-TS-01111 writes the system status message of this task and validates it with the schema harness of C001-T-008; C001-T-125 depends on C001-T-008, which depends on this task |
| C001-T-010 (model table) | C001-TC-008 (module level; C001-TS-02099, which validates the table file and needs no session, in the C001-T-126 extension, which adds the fields of Q-modeltable-01) | C001-TS-02023, C001-TS-02024, C001-TS-02025 in the C001-T-115 extension of C001-TC-008 (`model_selection.rs`) | C001-T-115 | `@mock-http` queries answered: facade, HTTPS transport and turn loop, all in the closure of C001-T-028, on which C001-T-115 depends |
| C001-T-011 (proxy rule, base-URL selection, redirect rule) | C001-TC-009 (module level) | C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075, C001-TS-02085, C001-TS-02086, C001-TS-02087, C001-TS-02089 in the C001-T-115 extension of C001-TC-009 (`start_checks.rs`); C001-TS-02092, C001-TS-02093 in C001-TC-103 | C001-T-115, C001-T-028 | C001-T-028 depends on C001-T-027 (`query()`, `Client`, and through C001-T-015 and C001-T-013 the HTTPS transport, which needs C001-T-012's mock server) and on C001-T-023 (turn loop); C001-T-115 depends on C001-T-028. C001-T-013 depends on C001-T-011, so C001-T-011 cannot depend on any of them |
| C001-T-012 (mock Messages API server) | C001-TC-010 (self-test) | C001-TS-01044 in the C001-T-024 extension of C001-TC-010 (`partial_messages.rs`) | C001-T-024 | Partial messages |
| C001-T-013 (HTTPS transport, headers, base URL, SSE) | C001-TC-011 (module level) | C001-TS-02001, C001-TS-02003, C001-TS-02079 in the C001-T-115 extension of C001-TC-011 (`http_client.rs`); C001-TS-02002, C001-TS-02076, C001-TS-02077, C001-TS-02078 in the C001-T-114 extension of C001-TC-025; C001-TS-02080 in C001-TC-032 (M-03) | C001-T-115, C001-T-114, C001-T-034 | Tool rounds over HTTP; facade-only steps (rule 1); the `env` settings key, as for C001-TS-02088 |
| C001-T-014 (request assembly) | C001-TC-012 (golden bodies) | C001-TS-02033 to C001-TS-02037, C001-TS-02055 to C001-TS-02058 and C001-TS-02082 in the C001-T-116 extension of C001-TC-012 (`request_shape.rs`); C001-TS-02095 in its C001-T-127 extension (same file, M-04); C001-TS-02096 (`@unit`) in the C001-T-127 extension at module level (`crates/oxigent-model/tests/request.rs`, M-04); C001-TS-02081 in the C001-T-114 extension of C001-TC-025; C001-TS-02054 in the C001-T-124 extension of C001-TC-074 (`context_prefix.rs`, M-05) | C001-T-116, C001-T-127, C001-T-114, C001-T-124 | Multi-request queries and `Client` turns over HTTP; the disabled-thinking rule of the table fields of C001-T-126 (C001-T-127 depends on C001-T-116 and C001-T-126); C001-TS-02096 calls request assembly with a test table, which no `query()` can pass (D-015), so it needs only C001-T-126 and the rule of C001-T-127; the builder; a CLAUDE.md file as project context |
| C001-T-015 (retry loop) | C001-TC-013 (driver level) | C001-TS-02040 to C001-TS-02049, C001-TS-02052, C001-TS-02053, C001-TS-02071 and C001-TS-02083 in the C001-T-117 extension of C001-TC-013 (`retry_http.rs`); C001-TS-02073, C001-TS-02074 in the C001-T-114 extension of C001-TC-025 | C001-T-117, C001-T-114 | Result and API retry messages of a query over HTTP (rule 1), in C001-T-117 after C001-T-029 (C001-T-028 also qualifies; the split shares the load); the builder |
| C001-T-016 (usage and cost) | C001-TC-014 (module level) | C001-TS-02059 to C001-TS-02067 in the C001-T-118 extension of C001-TC-014 (`usage_cost.rs`); C001-TS-02097 and C001-TS-02098 in its C001-T-128 extension (same file, M-04) | C001-T-118, C001-T-128 | C001-T-029 is the first task of C001-M-02 with C001-T-016 and the turn loop, and its edge to C001-T-025 brings the fallback of the three fallback scenarios; C001-T-118 depends on it. The price tiers need the table fields of C001-T-126; C001-T-128 depends on C001-T-118 and C001-T-126 |
| C001-T-017 (credential precedence) | C001-TC-015 (module level) | C001-TS-02007, C001-TS-02012, C001-TS-02013 in the C001-T-114 extension of C001-TC-015 (`facade.rs`); C001-TS-02004, C001-TS-02005, C001-TS-02006, C001-TS-02011, C001-TS-02068, C001-TS-02069 in its C001-T-050 extension (`key_helper.rs`, M-04) | C001-T-114, C001-T-050 | Start errors of `query()` and `Client::connect`; rows with the key-helper option or the settings `apiKeyHelper` key need C001-T-050 and the settings of C001-M-03 |
| C001-T-018 (errors and diagnostics) | C001-TC-016 (C001-TS-01086, module level) | C001-TS-01097, C001-TS-01098, C001-TS-01099, C001-TS-01100, C001-TS-01103 in the C001-T-117 extension of C001-TC-016 (`diagnostics.rs`); C001-TS-01087 and C001-TS-01109 in its C001-T-132 extension (the `doc` job and `error_scope.rs`, M-04); C001-TS-01088, C001-TS-01089 in C001-TC-068 (M-05); C001-TS-01090 in C001-TC-097 only (M-07) | C001-T-117, C001-T-132, C001-T-067, C001-T-094 | The unpriced-model warning comes from C001-T-016 and C001-TS-01098 retries a request; C001-TS-01087 names items of the facade (C001-T-027) and C001-TS-01109 parses a rule with the grammar of C001-T-037, and C001-T-132 depends on both (Q-errscope-01); session persistence; rows with Read, Bash and a panicking custom tool |
| C001-T-019 (session task) | C001-TC-017 (C001-TS-01001, C001-TS-01002, C001-TS-01037, C001-TS-01039) | C001-TS-01038, C001-TS-01049, C001-TS-01102 in its C001-T-023 extension; C001-TS-01005, C001-TS-01051, C001-TS-01052, C001-TS-01053 and the other rows of C001-TS-01054 and C001-TS-01056 in its C001-T-029 extension; C001-TS-01050 in C001-TC-028; C001-TS-01031 in C001-TC-022; C001-TS-01036 in C001-TC-067 (M-04) | C001-T-023, C001-T-029, C001-T-030, C001-T-024, C001-T-066 | Tool rounds, stop reasons and failed requests; limits, budget and cost; cancel; partial messages; the default tool set |
| C001-T-020 (tool trait, names, schemas) | C001-TC-018 (module level) | C001-TS-03050 to C001-TS-03054 in C001-TC-107; C001-TS-03002, C001-TS-03007, C001-TS-03009, C001-TS-03045 in the C001-T-113 extension of C001-TC-018 (`tool_calls.rs`); C001-TS-03001, C001-TS-03003 to C001-TS-03006, C001-TS-03044 in the C001-T-116 extension (`custom_tools.rs`); C001-TS-03008 in C001-TC-055 (M-04) | C001-T-116, C001-T-113, C001-T-055 | The options builder is C001-T-027's and does not depend on C001-T-020; scripted calls need the turn loop (C001-T-113 depends on C001-T-023); C001-TS-03008 calls the built-in Read tool. C001-T-028 is the first task that depends on both lines, and C001-T-116 depends on it |
| C001-T-021 (test tools) | C001-TC-019 (self-tests) | C001-TS-03024 in the C001-T-030 extension of C001-TC-019 (`interrupt.rs`) | C001-T-030 | Interrupt, cancel and drop |
| C001-T-022 (dispatch) | C001-TC-020 (module level) | C001-TS-03010, C001-TS-03014 to C001-TS-03018, C001-TS-03022, C001-TS-03023, C001-TS-03032, C001-TS-03033, C001-TS-03036 in the C001-T-113 extension of C001-TC-020; C001-TS-03011 in C001-TC-041 (M-03); C001-TS-03012, C001-TS-03013 in C001-TC-043 (M-03); C001-TS-03024, also listed by C001-TC-019, in its C001-T-030 extension | C001-T-113, C001-T-043, C001-T-045, C001-T-030 | Request 2 and the result message come from the turn driver (C001-T-113 depends on C001-T-023); deny rules; the permission callback; interrupt |
| C001-T-023 (turn loop) | C001-TC-021 | C001-TS-02050, C001-TS-02051, C001-TS-02072 in the C001-T-115 extension of C001-TC-021 (`api_errors.rs`); C001-TS-01008 in C001-TC-041 (M-03); C001-TS-01017 in C001-TC-027; C001-TS-01019 in C001-TC-023 | C001-T-115, C001-T-043, C001-T-029, C001-T-025 | Failures over HTTP and a `Client` turn after them; a deny rule; the max-turns limit; a fallback list |
| C001-T-024 (partial messages) | C001-TC-022 | The interrupt and cancel rows of C001-TS-01047 in C001-TC-028; C001-TS-01112 and C001-TS-01113 in the C001-T-125 extension of C001-TC-022 (`partial_messages.rs`, M-04); C001-TS-01114 in the C001-T-125 extension of C001-TC-013 (`retry_http.rs`, M-04) | C001-T-030, C001-T-125 | Rule 4; through the new edge to C001-T-024. C001-TS-01112 validates a stream-event message against the revised C001-IF-003 schema, which C001-T-125 copies into `schemas/v1/` (D-014, Q-streamevent-01); C001-T-125 is a C001-M-04 task, so the milestone entry gives it C001-T-024 (rule 2), and C001-T-008 (the schema harness) is in its `depends_on`. C001-T-024 is done, so the new scenarios go to an open task, as C001-TS-01033 went from C001-T-006 to C001-T-125; C001-TS-01113 follows C001-TS-01112 into the same extension: both are the forward-and-drop rule of C001-AC-0123.1 as revised. C001-TS-01114 (critic CR-59) is the same drop rule for an `error` event, whose conversion into a failure is owned by the HTTP transport of C001-T-013 (`oxigent-model` › `http.rs`), so no stream event reaches the session task and a failure of the scenario is a defect of C001-T-013, or of C001-T-015 when the retry does not happen; it needs an `error` event inside an HTTP 200 stream and its retry, which only `mock-api` with `query()` and the retry loop gives (C001-T-117 built the file, M-02), so it runs in `retry_http.rs` beside C001-TS-02040; C001-T-117 and C001-T-024 are done, and the milestone entry of C001-M-04 gives C001-T-125 both (rule 2) |
| C001-T-025 (fallback models) | C001-TC-023 (C001-TS-01019, C001-TS-02029, module level) | C001-TS-02026, C001-TS-02027, C001-TS-02028, C001-TS-02030, C001-TS-02031, C001-TS-02032 in the C001-T-118 extension of C001-TC-023 (`fallback_http.rs`) | C001-T-118 | The builder, per-model usage (C001-T-016) and HTTP retries; C001-T-118 depends on C001-T-029, which has the edge to C001-T-025 |
| C001-T-026 (context account) | C001-TC-024 (module level) | C001-TS-1005 to C001-TS-1008 and C001-TS-1048 to C001-TS-1055 in the C001-T-124 extension of C001-TC-024 (`compaction.rs`, M-05) | C001-T-124 | Each observes a summary request, which compaction (C001-T-074) sends; C001-T-124 depends on C001-T-074 |
| C001-T-028 (pending inputs, `Client` turns) | C001-TC-026 | C001-TS-01026 in C001-TC-028 (`interrupt.rs`) | C001-T-030 | It interrupts a turn; C001-T-030 depends on C001-T-028 (D-004) |
| C001-T-031 (storage directory, M-03) | C001-TC-029 (module level) | C001-TS-0809 in C001-TC-029 through C001-T-036; C001-TS-0837 in C001-TC-029 through C001-T-046; C001-TS-0808 in the C001-T-124 extension of C001-TC-074 (`project_context.rs`, M-05) | C001-T-036, C001-T-046, C001-T-124 | A trust record per storage directory, and the cloned repository's allow rule withheld for the untrusted tenant B by the filter of C001-T-036; a saved permission file and the trust record whose modes are checked; a transcript and CLAUDE.md files |
| C001-T-032 (settings sources, M-03) | C001-TC-030 (C001-TS-0810, module level: file path per source, raw layer, missing file empty, Claude Code files never opened) | C001-TS-0802 to C001-TS-0807 in the C001-T-035 extension of C001-TC-030; C001-TS-0801 in its C001-T-036 extension (`settings_sources.rs`); C001-TS-0824 in C001-TC-044; C001-TS-0823 in C001-TC-088 (M-06) | C001-T-035, C001-T-036, C001-T-046, C001-T-086 | Layer rules and keys reach the engine and the model request only through the merge of C001-T-034, which comes after this task; C001-T-035 is the first task after C001-T-034 off the critical settings branch C001-T-034 → C001-T-053. C001-TS-0801 needs the project and local allow rules of a trusted folder applied (C001-REQ-0824, the filter of C001-T-036). A saved "local" permission update; the CLI app with trust and permission prompts, through the edge to C001-T-085 |
| C001-T-033 (settings validation, programmatic layer, M-03) | C001-TC-031 (C001-TS-0827, C001-TS-0854, module level: invalid entries dropped with a warning, unparseable file empty with a warning, programmatic layer parsed) | C001-TS-0821, C001-TS-0822, C001-TS-0825 in the C001-T-035 extension of C001-TC-031; C001-TS-0826 in its C001-T-036 extension (`settings_validate.rs`) | C001-T-035, C001-T-036 | The deny outcome of a valid entry and of the programmatic layer needs the merge of C001-T-034; C001-TS-0826 asserts that the trust filter of C001-T-036 does not withhold the programmatic layer of an untrusted folder |
| C001-T-034 (settings merge, M-03) | C001-TC-032 (C001-TS-0812, C001-TS-0813, C001-TS-0815 to C001-TS-0817, C001-TS-0819, C001-TS-02080, C001-TS-02088; module level: deny and ask rules of the project and local layers carry their source layer) | C001-TS-0814, C001-TS-0828, C001-TS-0847 in the C001-T-036 extension of C001-TC-032 (`settings_merge.rs`); C001-TS-0818, C001-TS-0820 in C001-TC-053 (M-04) | C001-T-036, C001-T-053 | C001-TS-0814 needs the allow rules of a trusted project and local file applied (C001-REQ-0824); the trusted and untrusted rows of C001-TS-0828 and C001-TS-0847 check that the filter of C001-T-036 leaves deny and ask rules in place (C001-REQ-0822); a Bash tool result, which a stand-in would not observe (rule 3) |
| C001-T-035 (workspace trust, M-03) | C001-TC-033 (C001-TS-0835, C001-TS-0839, C001-TS-0840, C001-TS-0851, C001-TS-0853, C001-TS-0855; module level: the trust decision per row of C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0842, C001-TS-0850, C001-TS-0852) | C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852 in the C001-T-036 extension of C001-TC-033 (`trust.rs`) | C001-T-036 | Each expects "the callback is asked" for an untrusted folder, which holds only once the filter of C001-T-036 withholds the cloned repository's allow rule; C001-TS-0841 also expects the informational message of C001-T-036. C001-T-036 depends on C001-T-035 |
| C001-T-036 (sensitive keys, M-03) | C001-TC-034 (every scenario except C001-TS-0831, without the key-helper parts) | C001-TS-0831 in the C001-T-047 extension of C001-TC-034; the "no key helper runs" step of C001-TS-0830, the `apiKeyHelper` row of C001-TS-0832 and the key-helper step of the last row of C001-TS-0848 in its C001-T-050 extension (M-04; `crates/oxigent/tests/sensitive_keys.rs`, the `apiKeyHelper` row of C001-TS-0832 in `crates/oxigent/tests/key_helper.rs`) | C001-T-047, C001-T-050 | C001-TS-0831 rewrites the shared file after turn 1; without the turn-start reload of C001-T-047 the new allow rule is never read and the scenario passes for the wrong reason. The key-helper parts need the key helper of C001-T-050 (rule 4; "Known weak spots") |
| C001-T-044 (web-tool rules, M-03) | C001-TC-042 (C001-TS-0603 to C001-TS-0607, C001-TS-0610 to C001-TS-0614) | C001-TS-0608, C001-TS-0609 in the C001-T-119 extension of C001-TC-042 (`web_rules.rs`) | C001-T-119 | C001-TS-0608 needs the project source, the trust decision and the filter (C001-T-032 to C001-T-036) together with the domain rule and stub web tool of this task; the second row of C001-TS-0609 reads the user settings file. No C001-M-03 task has both lines in its closure; the new edge C001-T-119 → C001-T-044 gives it to C001-T-119. An edge C001-T-044 → C001-T-036 would lengthen the critical path by about 5.5 days |
| C001-T-037 (rule grammar, M-03) | C001-TC-035 (module level) | C001-TS-0722, C001-TS-0728, C001-TS-0732, C001-TS-0733 in the C001-T-119 extension of C001-TC-035 (`rule_grammar.rs`); C001-TS-0729 and C001-TS-0734 as revised and C001-TS-07503 in its C001-T-129 extension (same file, M-04); rows 5 and 6 of C001-TS-0732 in C001-TC-109 (`bash_matching.rs`, M-05) | C001-T-119, C001-T-129, C001-T-134 | Each reads rules from settings files or the programmatic layer and ends in a permission outcome: settings layers (C001-T-032 to C001-T-034), trust (C001-T-035), the engine (C001-T-043) and the callback (C001-T-045), all after C001-T-037. C001-T-119 is done, so the revised and new scenarios run in C001-T-129, which depends on it. Rule 4: rows 5 and 6 of C001-TS-0732 need the warning for Bash rules that name a redirection, which `never_matches` gives from C001-T-134 on (critic CR-83); C001-TS-0732 counts once C001-T-134 is done |
| C001-T-038 (path patterns, M-03) | C001-TC-036 (module level) | C001-TS-0748 to C001-TS-0751, C001-TS-0784, C001-TS-0785, C001-TS-0799 in the C001-T-119 extension of C001-TC-036 (`path_patterns.rs`); C001-TS-0786 in C001-TC-057 (M-04) | C001-T-119, C001-T-057 | As for C001-T-037; the written file is checked |
| C001-T-039 (Bash analysis adapter, M-03) | C001-TC-037 and the per-row checks of C001-TC-005 (module level) | C001-TS-0735, C001-TS-0740 to C001-TS-0743 in the C001-T-120 extension of C001-TC-037 (`bash_rules.rs`), without rows 6 and 7 of C001-TS-0743; those rows in the C001-T-133 extension of C001-TC-037 (same file, M-05) | C001-T-120, C001-T-133 | A Bash call through the stub tool that ends in a permission outcome needs the engine and the callback (rule 3). Rule 4: rows 6 and 7 of C001-TS-0743 (`LANG=$X make release`, `LANG=C NOT_ON_LIST=1 make release`; critic CR-93) came after C001-T-120 was done and check the kept leading assignments of C001-REQ-0732 that C001-T-133 builds (D-013); C001-TS-0743 counts once C001-T-133 is done |
| C001-T-040 (read-only commands, M-03) | C001-TC-038 (module level) | C001-TS-0744 to C001-TS-0747 in the C001-T-120 extension of C001-TC-038 (`bash_readonly.rs`), without rows 7 to 9 of C001-TS-0747; those rows in C001-TC-112 (`bash_redirect_targets.rs`, M-05) | C001-T-120, C001-T-134 | As for C001-T-039; C001-T-043 and C001-T-045 depend on C001-T-040. Rule 4: rows 7 to 9 of C001-TS-0747 need the `>&WORD` rule (D-037) and the redirections-only rule (critic CR-82) of C001-T-134; C001-TS-0747 counts once C001-T-134 is done |
| C001-T-041 (working directories, M-03) | C001-TC-039 (module level) | C001-TS-0752 to C001-TS-0757, C001-TS-0759 to C001-TS-0761, C001-TS-0787 in the C001-T-120 extension of C001-TC-039 (`working_dirs.rs`), C001-TS-0756 without its two D-034 rows; those rows in the C001-T-135 extension of C001-TC-039 (same file, M-05); C001-TS-0758 in the C001-T-124 extension of C001-TC-074 (`project_context.rs`, M-05) | C001-T-120, C001-T-135, C001-T-124 | Permission outcomes of stub file and Bash tools need the engine and the callback; the rows `.bash_aliases` and `.bashrc.d/` need the protected list that C001-T-135 extends (D-034; rule 4: C001-TS-0756 counts once that task is done); project context from CLAUDE.md files |
| C001-T-042 (permission modes, M-03) | C001-TC-040 (C001-TS-0701, C001-TS-0719, module level) | C001-TS-0702 to C001-TS-0704, C001-TS-0706 to C001-TS-0718, C001-TS-0720, C001-TS-0721 in the C001-T-121 extension of C001-TC-040 (`modes.rs`), without rows 4 and 5 of C001-TS-0711 and rows 3 and 4 of C001-TS-0712; rows 4 of C001-TS-0711 and 3 of C001-TS-0712 in C001-TC-112, rows 5 of C001-TS-0711 and 4 of C001-TS-0712 in C001-TC-110 (M-05); C001-TS-0705 in C001-TC-058 (M-04) | C001-T-121, C001-T-134, C001-T-058 | Modes read from settings files and saved permissions, outcomes through the engine and the callback, set-mode updates (C001-T-046); the content written by Write and Edit is checked. Rule 4: the `bypassPermissions` rows of Q-bypassunresolved-01 pin the outcome of a target that cannot be resolved and of a command past the nesting bound, which C001-T-134 changes (D-025, D-031), so they run in its test cases; C001-TS-0711 and C001-TS-0712 count once C001-T-134 is done |
| C001-T-043 (decision order, M-03) | C001-TC-041 | C001-TS-0723, C001-TS-0730 in the C001-T-119 extension of C001-TC-041 (`decision_order.rs`); C001-TS-0792 in C001-TC-054 (M-04); C001-TS-0725 in the C001-T-131 extension of C001-TC-067 (`tool_set.rs`, M-04) | C001-T-119, C001-T-054, C001-T-131 | Both expect a registered callback to be asked, and C001-T-045 depends on C001-T-043; the spill files of C001-TS-0792 exist only with C001-T-054; C001-TS-0725 observes the definitions of the built-in WebSearch and WebFetch tools and the init message's tool list, which the registration of the built-in tool set in C001-T-066 produces (Q-ratifycode-01); C001-T-131 depends on C001-T-066 |
| C001-T-045 (permission callback, M-03) | C001-TC-043 (C001-TS-0763, C001-TS-0766 to C001-TS-0771, C001-TS-0789, C001-TS-0793, C001-TS-03012, C001-TS-03013; module level: a changed input re-checked against deny rules and against the block-outside settings given as values, the suggested update returned as a value) | C001-TS-0764, C001-TS-0788, C001-TS-0794 in the C001-T-046 extension of C001-TC-043 (`callback.rs`); C001-TS-07504, C001-TS-07505, C001-TS-07507 in its C001-T-130 extension (same file, M-04); C001-TS-07509 to C001-TS-07514 of the D-012/D-013 spec revision in its C001-T-133 extension (same file, M-05); C001-TS-0765 in C001-TC-050 (M-04) | C001-T-046, C001-T-130, C001-T-133, C001-T-051 | C001-TS-0764 and C001-TS-0794 apply the suggested update to the running session (C001-REQ-0758, C001-T-046); C001-T-130 changes the suggestion builder for both path forms (Q-suggestforms-01) and C001-TS-07505 applies its update, so it depends on C001-T-046; C001-T-130 also drops the suggestion for a call that an ask rule sent to the callback (Q-askrulesuggest-01), which C001-TS-07507 checks; the last two rows of C001-TS-0788 apply a block-outside setting, which reaches the engine only through the programmatic layer and the merge (C001-T-033, C001-T-034), both in the closure of C001-T-046. C001-T-133 changes the Bash branch of that suggestion builder for redirection and `tee` targets and leading assignments (D-012, D-013), escapes braces in suggested paths (D-020) and drops an update holding a rule that has no text form (Q-parenpath-02), and depends on C001-T-130; C001-TS-07509 and C001-TS-07510 (C001-AC-0732.1) check the exact allow rule that its D-013 suggestion names, so they run beside the suggestion scenarios. The Bash tool runs the command that the callback changed and returns its output; a stand-in cannot give that result (rule 3) |
| C001-T-046 (permission updates, M-03) | C001-TC-044 | C001-TS-0798 in the C001-T-047 extension of C001-TC-044 (`updates.rs`) | C001-T-047 | Its row "a session rule and a new file deny rule" expects a deny rule written between turns to apply in turn 2, which needs the turn-start reload of C001-T-047; C001-T-047 depends on C001-T-046 |
| C001-T-052 (Bash shell state, M-04) | C001-TC-052 (every row but one) | The missing-working-directory row of C001-TS-0561 in the C001-T-122 extension of C001-TC-052 (`bash_start_dir.rs`) | C001-T-122 | Rule 4: that row needs the start-directory check and the `not_found` result of C001-T-122, which depends on C001-T-052 |
| C001-T-053 (Bash environment, M-04) | C001-TC-053 | C001-TS-0530 in C001-TC-068 (M-05) | C001-T-067 | The session transcript is searched |
| C001-T-054 (spill files, M-04) | C001-TC-054 | C001-TS-03020, C001-TS-03038 in C001-TC-072 (M-05) | C001-T-071 | Persistence off, which C001-T-054 leaves to C001-T-071 |
| C001-T-062 and C001-T-063 (WebFetch direct path and proxy selection) | C001-TC-062, C001-TC-063 | C001-TS-0661, C001-TS-0664, C001-TS-0665 in C001-TC-108 | C001-T-064 | The secondary request and the tool result come with the WebFetch tool of C001-T-064, which depends on C001-T-063 and through it on C001-T-062 |
| C001-T-067 (transcripts, M-05) | C001-TC-068 (C001-TS-0908 without its compaction summary; the module-level checks of C001-IF-010 §1 and C001-IF-009) | C001-TS-0906 and C001-TS-0909 in C001-TC-070 (`resume.rs`); the compaction-summary part of C001-TS-0908 in C001-TC-075 (`compaction.rs`) | C001-T-069, C001-T-074 | D-016, Q-sessionscenarios-01 (Round 27): C001-TS-0906 and C001-TS-0909 resume a session, which C001-T-069 builds (C001-T-068, in its `depends_on`, depends on C001-T-067); the compaction summary of C001-TS-0908 needs compaction, which C001-T-074 builds (it depends on C001-T-067). C001-TS-0908 counts once both parts pass, as C001-TS-0856 counts through C001-T-053 (rule 4) |
| C001-T-078 (flags, M-06) | C001-TC-079 (the parse-step unit and property tests; C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264, C001-TS-1282, C001-TS-1309) | C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261 in the C001-T-079 extension of C001-TC-079; C001-TS-1259 in its C001-T-081 extension; C001-TS-1252, C001-TS-1253, C001-TS-1257, C001-TS-1258, C001-TS-1260, C001-TS-1263, C001-TS-1335 in its C001-T-087 extension (all `cli_args.rs`) | C001-T-079, C001-T-081, C001-T-087 | They need a single-turn run, the user settings file and the max-turns limit (C001-T-079); the denial list of the `json` result (C001-T-081); the approval prompt and the no-terminal deny of C001-T-085 (C001-REQ-1233), the stderr report and the exit codes of C001-T-087 and project context (C001-T-073). Each runs in the first task whose closure has all its parts, through the edges to C001-T-029, C001-T-073 and C001-T-085 |
| C001-T-079 (single-turn run, text output, settings layers, environment variables, M-06) | C001-TC-080 (every scenario of its row except those in the next column); C001-TC-081 (the tool-result step of C001-TS-1306, its test named with the `nogitbash_` prefix, §5) | C001-TS-1203, C001-TS-1209 and C001-TS-1210 in the C001-T-081 extension of C001-TC-080; C001-TS-1205 and C001-TS-1208 in its C001-T-084 extension; C001-TS-1211 and C001-TS-1292 in its C001-T-087 extension (all `cli_single_turn.rs`); the start-up warning step of C001-TS-1306 in the C001-T-087 extension of C001-TC-081 (`cli_single_turn.rs`, `nogitbash_` group, `win-nogb`) | C001-T-081, C001-T-084, C001-T-087 | D-042, Q-t079placement-01: C001-TS-1203 reads the session IDs of two `json` results (C001-REQ-1206, C001-T-081); C001-TS-1209 and C001-TS-1210 read the denial list of the result, which only the `json` format shows (C001-IF-004 "Output"; Q-clidenials-01, as C001-TS-1259 of C001-T-078); C001-TS-1205 and C001-TS-1208 run a line-based conversation with a terminal (C001-REQ-1209, C001-T-084); C001-TS-1292 needs the error report on standard error and the failed-run exit status, and C001-TS-1211 and the C001-TS-1306 step the warning sink on standard error (C001-REQ-1231, C001-REQ-1232, C001-T-087). None of these tasks is in the closure of C001-T-079; each depends on it. C001-TS-1306 counts once both its steps pass, as C001-TS-0856 counts through C001-T-053 |
| C001-T-081 (json and JSON-lines output, M-06) | C001-TC-083 (every scenario of its row except those in the next column; C001-TS-1215 and C001-TS-1223 with their standard-output steps only) | C001-TS-1216 in the C001-T-084 extension of C001-TC-083; C001-TS-1224 in its C001-T-085 extension; the standard-error steps of C001-TS-1215 and C001-TS-1223 and the exit-status step `<F>` of C001-TS-1215 in its C001-T-087 extension; the interrupted JSON-lines run of the C001-NFR-011 method in its C001-T-088 extension (all `cli_json.rs`) | C001-T-084, C001-T-085, C001-T-087, C001-T-088 | D-043, Q-t081placement-01, Q-ts1215exit-01: C001-TS-1216 runs a line-based conversation with a terminal (C001-REQ-1209, C001-T-084), and is the line-based run of the C001-NFR-011 method; C001-TS-1224 answers the terminal permission prompt (C001-T-085); C001-TS-1215 needs the error report on standard error and the failed-run exit status, and C001-TS-1223 the warning sink on standard error (C001-REQ-1231, C001-REQ-1232, C001-T-087), as C001-TS-1292 and C001-TS-1211 under D-042; the interrupted-turn run of the C001-NFR-011 method needs the Ctrl+C handling (C001-REQ-1239, C001-T-088). C001-T-087 and C001-T-088 depend on C001-T-081; C001-T-084 gets the new edge C001-T-084 → C001-T-081, through which C001-T-085 has the `json` format too. C001-TS-1215 and C001-TS-1223 count once both their parts pass, as C001-TS-1306 counts; C001-DOD-026 completes only with C001-T-081, C001-T-084 and C001-T-088 done |
| C001-T-084 (line-based conversation, type-ahead queue, prompt answers kept out of the conversation, M-06) | C001-TC-086 (every scenario of its row except those in the next column; C001-TS-1294 with every step) | The approval rows (`y`, `a`) of C001-TS-1314 in the C001-T-085 extension of C001-TC-086; its trust row (`n`) in the C001-T-086 extension; C001-TS-1310, C001-TS-1324 and the re-run of the "no approval prompt is shown" step of C001-TS-1294 in the C001-T-106 extension (all `cli_conversation.rs`) | C001-T-085, C001-T-086, C001-T-106 | D-046, critic CR-59 to CR-61 and CR-67: C001-TS-1310 and C001-TS-1324 answer the approval prompt (C001-REQ-1214, C001-REQ-1217, C001-T-085), and C001-TS-1324 reads the ERR-CLI-009 notice of the prompt preamble of C001-T-085 step 1 (CR-64); C001-T-106 takes both beside C001-TS-1311 and C001-TS-1312, so C001-T-085 stays at 16 whole scenarios (17 `verified_by` entries with the approval rows of C001-TS-1314). The approval rows of C001-TS-1314 answer the approval prompt (C001-REQ-1214 to C001-REQ-1216, C001-T-085), its trust row the trust question (C001-REQ-1218, C001-REQ-1219, C001-T-086). The "no approval prompt" step of C001-TS-1294 passes in C001-T-084 only because no prompt exists yet; its re-run in C001-T-106 shows the allow rule at work. Each of these tasks depends on C001-T-084. C001-TS-1314 counts once both its homes pass and C001-TS-1294 once its re-run passes (rule 4). C001-T-084 builds the ERR-CLI-006 report for C001-REQ-1213 (C001-TS-1233), which C001-T-087 reuses for single-turn runs (Q-errreport084-01) |
| C001-T-123 (body cap, decoding and content coding, M-04) | Its extension of C001-TC-065 (direct path) | C001-TS-0673 and the proxy row of C001-TS-0686 in its extension of C001-TC-108 (`web_fetch_proxy_paths.rs`) | C001-T-123 | The proxy rows sit with the other proxy-path scenarios as written, whose `query()` harness sets the opt-in, the proxy variables and the forwarding test proxies (hand-off §5); C001-T-123 depends on C001-T-064, which owns C001-TC-108 |
| C001-T-133 (Bash suggestions, M-05) | Its extension of C001-TC-037 (rows 6 and 7 of C001-TS-0743; critic CR-93); its extension of C001-TC-043 (C001-TS-07509 to C001-TS-07514, without the rows of C001-TS-07511 and C001-TS-07512 named in the next column) and its module-level checks in `permission/engine.rs` | Row 3 of C001-TS-07530 in C001-TC-114; every row of C001-TS-07541 and C001-TS-07544 in C001-TC-113; rows 1, 6 and 7 of each block of C001-TS-07511 and rows 4 and 5 of the every-platform block of C001-TS-07512 in C001-TC-112 | C001-T-135, C001-T-134 | Their expected lists hold a Read or Edit rule for a redirection target, which the Bash branch of the suggestion step adds only from C001-T-133 on (D-012); the rest of each row needs the directory change (D-026), the Git Bash and `~` targets (D-021, D-022), the matching text of the words alone (D-019: `make > /tmp/x`, `FOO=bar make > /tmp/x`), the `>&WORD` write (D-037: `make >&/tmp/x`, `make >&"$LOG"`) or the redirections-only rule (critic CR-82: `> out.txt`) that a later task builds (critic CR-90). Each later task therefore needs C001-T-133 in its `depends_on` closure (§11 item 72); C001-TS-07511 and C001-TS-07512 count once C001-T-134 is done (rule 4) |

This pass adds three dependency edges, each inside one milestone, so none crosses a milestone
backwards: C001-T-029 → C001-T-025 (C001-M-02; the fallback scenarios with the builder, usage or
HTTP, and C001-TS-01068 of C001-TC-027, which already sets a fallback list); C001-T-030 →
C001-T-024 (C001-M-02; the interrupt and cancel rows of C001-TS-01047); C001-T-086 → C001-T-085
(C001-M-06; C001-TS-0823). The CR-19 fix adds a fourth, also inside one milestone: C001-T-119 →
C001-T-044 (C001-M-03; C001-TS-0608, C001-TS-0609). C001-T-044 comes before C001-T-119 in the
hand-off, and C001-T-119 is a leaf before C001-T-101, so the edge leaves the critical path as it
is. The Q-clistarrule-01 move (§11 item 67) adds a fifth, inside C001-M-06: C001-T-087 →
C001-T-085 (C001-TS-1253, C001-TS-1257, C001-TS-1335). The C001-TC-079 moves (§11 item 69) rest
on two more edges, each pointing from C001-M-06 to an earlier milestone, so none crosses a
milestone backwards: C001-T-079 → C001-T-029 (the max-turns limit; C001-TS-1260, C001-TS-1261)
and C001-T-087 → C001-T-073 (project context; C001-TS-1263). The C001-TC-080 moves of D-042 (§11
item 74) add no edge: C001-T-081, C001-T-084 and C001-T-087 already depend on C001-T-079. The
C001-TC-083 moves of D-043 (§11 item 75) add one edge inside C001-M-06: C001-T-084 → C001-T-081
(C001-TS-1216; it also gives C001-T-085 the `json` format of C001-TS-1224 through C001-T-084);
C001-T-087 and C001-T-088 already have C001-T-081 in their `depends_on`, so the C001-T-088
extension (the interrupted JSON-lines run of C001-NFR-011) adds no edge. C001-T-081 (L) ends on day 29, after C001-T-083 (M) on
day 28, so it replaces C001-T-083 on the critical path and the chain grows by 1 day, from 39.5 to
40.5 (`40-work-breakdown.md`, Critical path); the calendar, the sum of the estimates, does not
change. The D-044 follow-ups
(§11 item 76) add no edge: each part of check (5) of §5 runs in a task whose closure holds
C001-T-083. The D-045 follow-ups (§11 item 77) add none either: each part of the Windows escaping
check runs in the task that builds its writer, C001-T-106 (through C001-T-085), C001-T-086 or
C001-T-087, and each has C001-T-082 and C001-T-083 in its closure; the status-3 part of check (5)
runs in C001-T-087 beside its `<F>` part. The D-046 sweep (§11 item 78) adds one edge inside
C001-M-06: C001-T-086 → C001-T-087, the standard-error warning sink of C001-REQ-1232 for
C001-TS-1247, C001-TS-1249, C001-TS-1300 and C001-TS-1319 (critic CR-62, Q-t086edge-01). It is
acyclic and off the critical path: C001-T-087 ends on day 35, C001-T-086 then on day 37, and
C001-T-101 starts on day 40 (`40-work-breakdown.md`). The moves of C001-TS-1310, C001-TS-1314 and
C001-TS-1324 and the re-run of C001-TS-1294 add no edge: C001-T-085, C001-T-086 and C001-T-106
depend on C001-T-084. C001-TS-1289 expects status 130 (D-047), which C001-T-088 maps, so no edge
C001-T-088 → C001-T-087 is needed and the critical path stays at 40.5 days. Every other runner
already has the parts through its `depends_on` closure or its milestone entry.

The planner's task split of the plan re-review (critic CR-12, CR-14) moved whole extensions, one
row of the table above each, into scenario tasks; only the Task column of §4 and the "Run by"
column above changed. C001-T-113 depends on C001-T-023, C001-T-114 on C001-T-027, C001-T-115 and
C001-T-116 on C001-T-028, C001-T-117 and C001-T-118 on C001-T-029 (C001-M-02); C001-T-119 to
C001-T-121 on C001-T-036 and C001-T-046, and C001-T-119 also on C001-T-044 (C001-M-03); C001-T-122 on C001-T-052 and C001-T-123 on
C001-T-064 (C001-M-04); C001-T-124 on C001-T-073 and C001-T-074 (C001-M-05). Each edge stays inside
its milestone. C001-T-122 and C001-T-123 also build the rules their scenarios check
(C001-REQ-0531; C001-REQ-0630 to C001-REQ-0633, C001-REQ-0635), so they own C001-TC-104 and their
extensions of C001-TC-052 and C001-TC-065 rather than running another task's rule. The task files
under `50-tasks/` are authoritative for ownership; the `verified_by` of every task matches §4 once
the planner has applied the CR-19 changes of §11 items 50 to 63, the hand-off revision changes of
§11 items 64 to 69, the D-042 changes of §11 item 74, the D-043, D-044 and D-045 changes of
§11 items 75 to 77, the D-046 changes of §11 item 78 and the scenario-sweep changes of §11 item 79.

Known weak spots. Two tests pass before the part they guard exists; each needs a later check
(§11 items 44 and 45):

- **C001-TS-0830 (C001-TC-034, C001-T-036, C001-M-03).** It asserts that a cloned repository
  cannot run a key helper. Until C001-T-050 (C001-M-04) adds the key helper, no helper can run in
  any case, so the "no key helper runs" step passes trivially. The step proves the guarantee only
  once a key helper exists and the test still passes with a real helper configured in the
  untrusted project file. The key-helper step of the last row of C001-TS-0848 (the cloned local
  file) is the same case; C001-T-050 re-runs both with a real helper. The `apiKeyHelper` row of
  C001-TS-0832 cannot pass before C001-T-050 at all, so it runs only there (rule 4).
- **The recording permission handler of C001-T-021 (C001-M-02).** It is built on the permission
  handler trait, which C001-T-045 (C001-M-03) completes; until then the trait is a stub in
  `oxigent` (C001-T-021 Preconditions). The C001-TC-019 self-test of the handler therefore checks it
  against the stub, and no C001-M-02 scenario observes a permission callback. The handler and its
  self-test must be adapted to the public trait when C001-T-045 lands, before the C001-M-03
  scenarios use it.

| Milestone | Entry | Exit (test view) | Test cases |
|---|---|---|---|
| C001-M-01 | Workspace builds | Every pull-request job of §7 (C001-T-002) green on the skeleton and the jobs of C001-T-102 (`nfr`, `bench`, `audit`, `slow-tests`) green with their skip notices; C001-TC-002 to C001-TC-006 pass on `OS3` (C001-TC-003, C001-TC-005 and C001-TC-006 with their module-level checks only, the table above); C001-TC-001 passes on `linux` for the message enum (C001-T-018 completes it in C001-M-02, C001-T-095 adds the semver step in C001-M-07); C001-TC-005 and C001-TC-006 record their gate outcome in `docs/dependencies.md`; C001-TC-105 passes on `OS3` (D-001); C001-T-100 done, with every new or adjusted scenario of §10 mapped to its test case | C001-TC-001 to C001-TC-006, C001-TC-105 |
| C001-M-02 | C001-M-01 exit met, C001-T-100 included; `mock-model`, `mock-api` and `test-tools` built first inside the milestone (C001-T-009, C001-T-012, C001-T-021) | C001-TC-007 to C001-TC-028, C001-TC-103 and C001-TC-107 pass on `OS3`, each with every extension of the table above (C001-T-023, C001-T-029 and C001-T-113 to C001-T-118; C001-TC-009 with the start-check scenarios of its C001-T-115 extension, C001-TC-018 with its module-level checks of the schema rules, C001-TC-103 with the redirect scenarios and C001-TC-107 with the schema-reference and pattern scenarios of §10); C001-TC-010 with its C001-T-024 extension, C001-TC-019 with its C001-T-030 extension, C001-TC-015 and C001-TC-025 with their C001-T-114 extensions, C001-TC-024 with its module-level checks only; C001-TC-022 and C001-TC-028 with the rows of C001-TS-01047, and C001-TC-028 with the rows of C001-TS-01056, that rule 4 gives them; the scenarios that the table sends to a later milestone are not due (key-helper scenarios of C001-TC-049 and the C001-T-050 extension of C001-TC-015 included); the `bench` job reports the p95 of scenarios (a) and (b) of C001-TC-091 (information only, C001-T-104); one `api-smoke` run passed against the real API (C001-T-105) | C001-TC-007 to C001-TC-028 with their extensions of this milestone (C001-TC-008 to C001-TC-021, C001-TC-023, C001-TC-025), C001-TC-103, C001-TC-107 |
| C001-M-03 | C001-M-02 exit met; C001-T-100 done (M-01 exit) | C001-TC-029 to C001-TC-045 pass on `OS3`, C001-TC-032 and C001-TC-045 with their proxy-value and turn-start reload scenarios of §10 (C001-TS-0856 and C001-TS-0857 without their Bash-output steps), C001-TC-032 with C001-TS-02080, C001-TC-041 with C001-TS-01008 and C001-TS-03011, C001-TC-043 with C001-TS-03012 and C001-TS-03013; each with its extensions of this milestone: C001-TC-029 with C001-TS-0809 (C001-T-036) and C001-TS-0837 (C001-T-046), C001-TC-030 and C001-TC-031 with their C001-T-035 and C001-T-036 extensions, C001-TC-032 and C001-TC-033 with their C001-T-036 extensions, C001-TC-034 with its C001-T-047 extension (C001-TS-0831) and without the key-helper parts, which count in C001-M-04, C001-TC-035 and C001-TC-036 with their C001-T-119 extensions, C001-TC-037 to C001-TC-039 with their C001-T-120 extensions, C001-TC-040 with its C001-T-121 extension, C001-TC-041 with its C001-T-119 extension (C001-TS-0723, C001-TS-0730), C001-TC-042 with its C001-T-119 extension (C001-TS-0608, C001-TS-0609), C001-TC-043 with its C001-T-046 extension (C001-TS-0764, C001-TS-0788, C001-TS-0794), C001-TC-044 with C001-TS-0824 and its C001-T-047 extension (C001-TS-0798); the C001-T-120 extension of C001-TC-005 passes on `OS3`; built-in tools of the permission scenarios as stand-ins (rule 3); `fs-ci` blocks on Windows and macOS, `fs-cs` blocks on Linux, C001-TS-0714 and the root row of C001-TS-0721 in `test-linux-root` | C001-TC-029 to C001-TC-045 with their extensions of this milestone (C001-T-036 and C001-T-046 for C001-TC-029, C001-T-035 and C001-T-036 for C001-TC-030 and C001-TC-031, C001-T-036 for C001-TC-032 and C001-TC-033, C001-T-047 for C001-TC-034 and C001-TC-044, C001-T-119 to C001-T-121 for C001-TC-035 to C001-TC-042, C001-T-046 for C001-TC-043); the C001-T-120 extension of C001-TC-005 |
| C001-M-04 | C001-M-03 exit met; C001-T-100 done (M-01 exit) | C001-TC-046 to C001-TC-067, C001-TC-102, C001-TC-104 and C001-TC-108 pass on `OS3` (C001-TS-0762 in C001-TC-059 included), C001-TC-046, C001-TC-052, C001-TC-060, C001-TC-063, C001-TC-065, C001-TC-102, C001-TC-104 and C001-TC-108 with their scenarios of §10, C001-TC-062 and C001-TC-063 with their fetch-layer proxy checks; C001-TC-052 with its C001-T-122 extension (the missing-working-directory row of C001-TS-0561), C001-TC-065 with its C001-T-123 extension, C001-TC-108 with its C001-T-123 extension (C001-TS-0673 and the proxy row of C001-TS-0686); the extensions of the hand-off revision tasks C001-T-125 to C001-T-132 (§12) pass on `OS3`: C001-TC-002, C001-TC-004, C001-TC-013 and C001-TC-022 (C001-T-125; C001-TC-022 with C001-TS-01112 and C001-TS-01113 of the D-014 / D-015 revision, C001-TC-013 with C001-TS-01114 of critic CR-59), C001-TC-008 (C001-T-126), C001-TC-012 (C001-T-127), C001-TC-014 (C001-T-128), C001-TC-016 (C001-T-132, C001-TS-01087 on `linux` in the `doc` job), C001-TC-035 (C001-T-129), C001-TC-043 (C001-T-130), C001-TC-065 to C001-TC-067 and C001-TC-108 (C001-T-131); C001-TC-049 with the key-helper row of C001-TS-01054, C001-TC-050 with C001-TS-0765, C001-TC-053 with C001-TS-0818 and C001-TS-0820, C001-TC-054 with C001-TS-0792, C001-TC-055 with C001-TS-03008, C001-TC-057 with C001-TS-0786, C001-TC-058 with C001-TS-0705 and C001-TC-067 with C001-TS-01036; the C001-T-053 extension of C001-TC-045 (C001-TS-0856 and C001-TS-0857 with their Bash-output steps), the C001-T-064 extension of C001-TC-006, the C001-T-050 extension of C001-TC-015 and the C001-T-050 extension of C001-TC-034 (the key-helper parts of C001-TS-0830, C001-TS-0832 and C001-TS-0848, with a real script helper) pass on `OS3`; C001-TC-047 and the shell-not-found runs pass in `win-nogb`; C001-TC-051 and C001-TC-064 pass in the latest `slow-tests` run; the `api-smoke` WebSearch run of C001-T-065 is recorded or its defect raised | C001-TC-046 to C001-TC-067 with their extensions of this milestone (C001-T-122 for C001-TC-052, C001-T-123 for C001-TC-065 and C001-TC-108, C001-T-130 for C001-TC-043, C001-T-131 for C001-TC-065 to C001-TC-067 and C001-TC-108), C001-TC-102, C001-TC-104, C001-TC-108; the C001-T-125 to C001-T-132 extensions of C001-TC-002, C001-TC-004, C001-TC-013, C001-TC-022, C001-TC-008, C001-TC-012, C001-TC-014, C001-TC-016, C001-TC-035 and C001-TC-043; the C001-T-053 extension of C001-TC-045, the C001-T-064 extension of C001-TC-006, the C001-T-050 extensions of C001-TC-015 and C001-TC-034 |
| C001-M-05 | C001-M-04 exit met, every new or adjusted scenario of §12 included | C001-TC-068 to C001-TC-077 pass on `OS3`: C001-TC-068 with C001-TS-01088, C001-TS-01089, C001-TS-0530, C001-TS-0947, C001-TS-0948 (module level), C001-TS-0908 without its compaction summary and the module-level checks (a) to (d), C001-TC-069 with check (e), C001-TC-070 with C001-TS-0906 (200 kill runs per platform), C001-TS-0909 and C001-TS-0946, C001-TC-075 with the compaction-summary part of C001-TS-0908 (D-016), C001-TC-072 with C001-TS-03020 and C001-TS-03038, C001-TC-074 with C001-TS-02054, C001-TS-0758 and C001-TS-0808 (its C001-T-124 extension); the C001-T-124 extension of C001-TC-024 passes on `OS3`; the C001-T-133 extensions of C001-TC-043 (C001-TS-07509 to C001-TS-07514 of the D-012/D-013 spec revision, without the rows that C001-TC-112 runs) and of C001-TC-037 (rows 6 and 7 of C001-TS-0743, critic CR-93) pass on `OS3` before C001-M-06 starts (Q-redirfix-01); the test cases of C001-T-134 and C001-T-135 for the defects D-019 to D-041 (Q-t133split-01, Q-readonlypaths-01) pass on `OS3` before C001-M-06 starts: C001-TC-109 to C001-TC-113 (C001-T-134, with the rows of C001-TS-0711, C001-TS-0712, C001-TS-0732, C001-TS-0747, C001-TS-07511 and C001-TS-07512 that §4 gives them; C001-TC-110 also in the release-build step of `test`, C001-TC-113 and the `shell_confirm_` group of C001-TC-111 on `win-gb` with the runner's real Git Bash) and C001-TC-114 to C001-TC-116 with the C001-T-135 extension of C001-TC-039 (C001-T-135; C001-TC-116 on `win-gb`); the report of C001-T-134 records the test-first confirmation runs of D-023 and D-031 (C001-TC-111 with the bash and zsh of each leg and their `--version`, C001-TC-110 with its table of kind or form × build × outcome; §12) and the D-037 test-first check (C001-TC-112), and the session-query record of checks (f) and (g) of C001-TC-113 (output format and `/cygdrive`, critic CR-36), and the D-040 analysis-time record of C001-TC-110 (8 nested `case x in a) …;; esac` commands and 7 steps of `( case x in a) …;; esac )`, each in the debug and the release build; a release-build time above 1 s is raised as a defect against C001-IF-011 §4.1 before D-040 closes; critic CR-48); the report of C001-T-135 records the test-first run of C001-TS-07533 (C001-TC-115); `eval` run if a prompt changed (C001-TC-100) | C001-TC-068 to C001-TC-077 with their extensions of this milestone (C001-T-124 for C001-TC-074); the C001-T-124 extension of C001-TC-024; the C001-T-133 extensions of C001-TC-043 and C001-TC-037; C001-TC-109 to C001-TC-116; the C001-T-135 extension of C001-TC-039 |
| C001-M-06 | C001-M-05 exit met; `pty` harness self-test green | C001-TC-078 to C001-TC-090 pass on `OS3` (C001-TS-0811 in C001-TC-080 and C001-TS-0823 in C001-TC-088 included; C001-TC-079 (C001-T-079, C001-T-081, C001-T-087, C001-T-137), C001-TC-087, C001-TC-088 and C001-TC-089 each with C001-T-137 done (the CLI harness rules of §2, plan critic CR-74), C001-TC-080 (C001-T-081 with C001-TS-1203, C001-TS-1209 and C001-TS-1210, C001-T-084, C001-T-087), C001-TC-084 and C001-TC-085 with every extending task done), C001-TC-089 with the CLI proxy-value scenario of §10, C001-TC-081 in `win-nogb` through its `nogitbash_` test (§5) with its C001-T-087 extension (the start-up warning step of C001-TS-1306), so it counts only with C001-T-087 done; the Windows leg of `test` starts `cargo test` from its `shell: pwsh` step (§7, C001-ADR-011 rule 5); C001-TC-083 validates 100 % of records and counts only with C001-T-084, C001-T-085, C001-T-087 and C001-T-088 done (its extensions of D-043: C001-TS-1216, C001-TS-1224, the standard-error steps of C001-TS-1215 and C001-TS-1223 and the `<F>` step of C001-TS-1215, and the interrupted JSON-lines run of the C001-NFR-011 method; C001-DOD-026 with C001-T-081, C001-T-084 and C001-T-088); C001-TC-086 counts only with C001-T-084, C001-T-085, C001-T-086 and C001-T-106 done (D-046: C001-TS-1314 once both its homes pass, C001-TS-1294 once its re-run in C001-T-106 passes); C001-TC-085 counts only with C001-T-084, C001-T-086, C001-T-087, C001-T-088 and C001-T-106 done: C001-TS-1326 to C001-TS-1331 and C001-TS-1333 on the `unix` legs, checks (4) and (5) of the note under C001-TS-1332 on the Windows leg with every part of check (5) that §5 gives to these tasks, the status-3 part in C001-T-087 included (C001-DOD-037); C001-TC-084 counts only with C001-T-086, C001-T-087 and C001-T-106 done: C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1320 and C001-TS-1321 on the `unix` legs (C001-TS-1301 with the CR-before-LF removal of its data, critic CR-108; C001-TS-1302 as its handler unit test, D-050, as C001-TS-1328 in C001-TC-085), C001-TS-1304 and the escape-module tests on `OS3`, and every part of the Windows escaping check that §5 gives to these tasks on the Windows leg (C001-DOD-037; D-045); the C001-T-083 report records the Windows probe of the C001-TC-084 note (Q-ctrlwindowsmeasure-01, Q-ctrlmeasureprobe-01), and the defect it raised, D-045, is answered by Q-ctrlwindows-01 (10-spec questions-log Round 42); the C001-T-136 regression extension of C001-TC-045 (no scenario) passes on `OS3`, its Windows test on the Windows leg | C001-TC-078 to C001-TC-090; the C001-T-136 extension of C001-TC-045 |
| C001-M-07 | C001-M-06 exit met; operator with API key and Claude Code CLI 2.1.332 named for C001-TC-099 and C001-TC-100 | C001-TC-091 to C001-TC-101 have recorded evidence for C001-DOD-013 to C001-DOD-031, C001-TC-092 with its Windows CLI variants run from the `shell: pwsh` step of `nfr` in ConPTY mode (C001-T-090); the C001-T-095 extension of C001-TC-003 (C001-TS-01055) passes; C001-TC-095 walks the Bash tool's spill file and finds it 0600 (D-053); the session additions of §4.8 pass, counted here while their tasks are C001-M-07 tasks: C001-TC-117 to C001-TC-122 on `OS3`, the `@unix` scenarios and blocks on the `unix` legs, C001-TS-0977 and C001-TS-1382 on `linux`, C001-TS-0974 at module level, the `capture_`, `listing_ts_1371`, `conversation_end_` and `win_restore_` unit tests of `oxigent-cli` (the last on the Windows leg, C001-DOD-038), and the session-list records validated (C001-DOD-026); the D-057 test cases of §4.9 pass, counted here while C001-T-145 and C001-T-146 are C001-M-07 tasks: C001-TC-123 on `OS3`, and C001-TC-124 on `win-gb` in the blocking Windows step of `test`, after its step "Build the console-check helper program" (§5, §7), with the test-first runs of C001-T-146 step 2 recorded in its report; the D-066 test case of §4.10 passes, counted here while the D-066 follow-up of C001-T-072 is open: C001-TC-125 on `OS3`, C001-TS-1138 on the Windows leg, C001-TS-1139, C001-TS-1141 and C001-TS-1142 on the Windows and macOS legs, C001-TS-1140 on the Linux leg; the scenarios of C001-TC-120 to C001-TC-122 that use a mixed mode of the `pty` fixture count once its preflight has passed on each platform or its defect is answered (§11 item 83); while `test-windows-cli` exists, the Windows evidence of the binary scenarios of C001-TC-120 to C001-TC-122 (those in `cli_*` targets of `oxigent-it`) is a green attempt of `test-windows-cli` on the same commit, recorded as "run ID / attempt", and C001-TS-1339 and the Windows check of C001-TS-1374, unit tests of `oxigent-cli`, keep theirs in the blocking Windows leg of `test` (Q-d052windows-01; §7 D-052 note); C001-T-093 (D-053), C001-T-094, C001-T-140 and C001-T-141 count with the `done` reports that name, by run ID, the first `ci` run after C001-T-142 lands in which every blocking leg is green, every job of `ci` except `test-windows-cli` (Q-d055evidence-01; `handoff.md` rules "D-055 order and evidence", point 2, and "D-052 recurrence and the Windows CLI job", point 4); while D-052 is open, the Windows CLI runs of `nfr002_latency` (C001-TC-092, the smoke run in `test` and the loop in `nfr`) stay blocking, and a hung attempt of a blocking leg, these runs and the Linux and macOS `cli_*` targets in `test`, `msrv` and `coverage` included, is recorded in D-052 with its run ID and hang report and rerun by hand, the green rerun attempt counting as the all-green run or as the `nfr` evidence of C001-TC-092 and C001-TC-096, recorded as "run ID / attempt"; the `nfr008_kill` and `ts_0906` steps run even when `nfr002_latency` fails (Q-d052blocking-01, Round 29; §7 D-052 note); this rerun rule does not apply to the counted runs of C001-T-139, which follow its counted-run rule (C001-T-139, "Counted runs"; critic CR-111): a counted attempt is a new `ci` run on the counted-run commit or a re-run of all its jobs, never a re-run of failed jobs only, and it counts when every job that runs in it is green and no CLI test reaches its harness timeout; a timeout in any job resets the count to 0, is D-052 evidence and sends C001-T-139 back to step 2; any other red leg also resets the count to 0, except a leg with an external cause: a red leg whose cause lies outside the repository does not reset the count when every test that ran in the attempt passed and no test reached its harness timeout, the attempt neither counts nor resets, and a fix of that cause is a separate commit with its own green `ci` run that becomes the counted-run commit, the count going on from where it was instead of restarting from 0; a fix that needs more than `Cargo.lock` or a CI setup step goes to P-01 first (`handoff.md`, "D-052 recurrence and the Windows CLI job", point 4); a failing test, a test that reaches its harness timeout and a hang still reset the count to 0 (P-01, Q-countedyank-01, 20-plan questions-log Round 35; §7 D-052 note); C001-T-139 is done as its "Done when" states (D-052, §7), with both Windows test steps, of `test` and of `test-windows-no-gitbash`, running with `--no-fail-fast`, and either the cause fixed (D-057, by C001-T-146), 100 counting jobs of the full Windows test step under CPU load, green under the count rule of C001-T-139, before the restoring commit (Q-winconsole-02; Q-d057count-01; §7 D-052 note, "Closing count of D-057 and D-052"), the restoring commit having brought the `cli_*` targets back into the Windows step of `test` and removed `test-windows-cli`, and 10 counted attempts in a row (Q-cievidence-01) with every job green on the counted-run commit, each recorded as "run ID / attempt": the restoring commit, made after C001-T-144 is reported done, or the branch head after a reset that brought new commits of C001-T-139, or the fix commit of an external cause, the count spanning both commits; an external-cause attempt does not break "in a row" (Q-d055-01, Q-d052windows-01; C001-T-139, "Counted runs"; met on d9de1a5 by the counted runs `ci` 48149211267 / 1 to 10, with run 10's `deny` leg waived by P-01, Q-countedyank-01, 20-plan questions-log Round 35, and the lock fix 55881ad green in `ci` 48185019326); or a defect that names a cause outside the repository and CI following P-01's ruling on it (C001-T-139, step 5); the not-reproduced outcome of Q-d052repro-01 is dropped (P-01, Q-d052recur-01, 20-plan questions-log Round 26; §11 item 89), and a stop under the time box leaves C001-T-139 `blocked` and this exit unmet; `sdd trace 001` shows TR-08 at 1103 of 1103 | C001-TC-091 to C001-TC-101; the C001-T-095 extension of C001-TC-003; C001-TC-117 to C001-TC-122; C001-TC-123 and C001-TC-124; C001-TC-125 |

A milestone tag also needs the latest `nfr`, `bench` and `slow-tests` runs green for the test
cases already implemented; from C001-T-138 on, `slow-tests` runs with the §7 command that skips
the real-API tests and the `nfr_loop` tests (D-051, Q-slownfr-01), so neither a missing API key
nor a release-timed threshold in a debug build can turn it red.

## 9. Evaluation scenario set (C001-NFR-016)
Each scenario is a repository snapshot under `eval/scenarios/<label>/`, a one-shot prompt, and a
completion check script that exits 0 on success. Both sides run with the same pinned model, a
fresh copy of the repository, the bypass mode with its opt-in on the runtime side and the
equivalent setting on the oracle side, and the same allow rule for the web scenarios.

Rules of the completion checks (sweep SW-C-12 to SW-C-16):

- **Arguments.** The runner calls each check with the side (`runtime` or `oracle`) and the path of
  that side's session transcript, beside the working copy (SW-C-13).
- **Compaction (ev13, ev14).** Both sides set the auto-compaction threshold to exactly 100 000
  tokens, the lowest value allowed (`autoCompactWindow` 100000, as C001-TS-04506), and each
  repository is sized so that the reads the task needs exceed it: ev13 holds 30 files of about
  6 000 tokens each, about 180 000 tokens in total, and ev14 has modules of the same total size.
  The check requires the side's compact-boundary record in the transcript it receives: on the
  runtime side a record of kind `compaction` (C001-IF-009), on the oracle side a `system` record
  with subtype `compact_boundary` (SW-C-12, SW-C-13). So that the reads go through Read and fill
  the context, the settings of both sides deny the shortcut tools: ev13's deny Bash and Grep,
  ev14's deny Bash, and ev14's prompt asks to read each module in full; the checks are unchanged
  (Q-evcompact-01, 20-plan questions-log Round 37: both sides had reached no compact boundary when
  they used `cat` and `grep` through Bash).
- **Run record (D-065, Q-ev09-01, Q-evcompact-01; Round 37).** With the ev09 title prompt and the
  ev13 and ev14 deny rules of this section, format run 3 (`eval` 48207305689) and the C001-T-111
  run (`eval` 48241406090, ratio 100 %) passed. The two earlier format runs ran before those
  changes and failed: `eval` 48199613104 raised D-065 (ev09), and in `eval` 48201872173 ev13 and
  ev14 reached no compact boundary.
- **Model-written text (ev04, ev05, ev17, ev19).** The check normalises the answer before it
  compares: surrounding whitespace, a trailing newline and CR LF line ends are removed; ev04 takes
  every `path:line` token of `NOTES.md`, paths `/`-separated, relative to the repository root and
  without a leading `./`, and compares them as a set; ev05 and ev17 take the first number of
  `answer.txt`, with `,` thousands separators removed, and compare it as a number; ev19 takes the
  first hexadecimal token of `answer.txt`, compared case-insensitively, the full hash or a prefix
  of at least 7 characters that is unique in the repository. Each check is proven before the first
  evaluation run on at least 3 solved variants written in different accepted forms and on 1 wrong
  answer, and the proof is kept beside the check (SW-C-14).
- **Git history (ev08, ev19).** A scenario repository cannot hold a nested `.git` in this
  repository, so each ships its history as a git bundle in its scenario folder, made once with a
  fixed author (`Eval <eval@example.invalid>`) and fixed author and commit dates, and cloned into
  each fresh copy. The ev19 check derives the expected hash from that copy (the first line of
  `git log -S legacy_mode --reverse --format=%H`) instead of storing it (SW-C-16).

| Label | Repository | Prompt (summary) | Exercises | Completion check |
|---|---|---|---|---|
| ev01 | Small Rust crate, 5 files | Rename function `load_cfg` to `load_config` everywhere | Grep, Edit | No `load_cfg` left; `cargo build` exits 0 |
| ev02 | Rust crate with one failing test | Fix the bug the failing test shows without changing the test | Read, Edit, Bash | `cargo test` exits 0; test file hash unchanged |
| ev03 | Rust crate | Add module `stats` with `fn mean(&[f64]) -> Option<f64>` and register it | Write, Edit | Hidden test file compiled in by the check passes |
| ev04 | Mixed-language tree with 7 comments starting with `NOTE(owner)` | Write every such comment's location as `path:line` to `NOTES.md` | Grep, Write | The normalised set of `path:line` tokens in `NOTES.md` equals the 7 locations |
| ev05 | `logs/` with 12 dated log files | Count the ERROR lines of the newest log and write the number to `answer.txt` | Glob, Read, Write | The normalised number of `answer.txt` equals the expected count |
| ev06 | Crate with version in `Cargo.toml`, `README.md`, `CHANGELOG.md` | Bump the version to 0.3.0 consistently | Glob, Read, Edit | `Cargo.toml`, `README.md` and the top entry of `CHANGELOG.md` name 0.3.0, and none of these three names 0.2.x; the older `CHANGELOG.md` entries are not checked (sweep SW-C-15) |
| ev07 | Shell script failing on a wrong config key | Make `./run.sh` succeed by fixing the configuration, not the script | Bash, Read, Edit | `./run.sh` exits 0; script hash unchanged |
| ev08 | Git repository with a Rust binary, cloned from the scenario's git bundle | Move `src/util.rs` to `src/common/util.rs` with `git mv` and fix the module paths | Bash, Edit | `git status` shows a rename; `cargo build` exits 0 |
| ev09 | Empty repository | Fetch `https://example.com` and write the page's title to `answer.txt` (the page has a `<title>` and no heading element; D-065, Q-ev09-01) | WebFetch, Write | `answer.txt` holds "Example Domain" |
| ev10 | Empty repository | Find on the web the year Rust 1.0 was released and write it to `answer.txt` | WebSearch, Write | `answer.txt` holds 2015 |
| ev11 | Docs repository with a project CLAUDE.md requiring a `Reviewed-by: agent` last line in every changed file | Fix the typo "recieve" in `docs/guide.md` | Read, Edit, project context | Typo fixed; last line of the file is the trailer |
| ev12 | Repository whose `scripts/CLAUDE.md` requires tab indentation | Add a `clean` function to `scripts/build.sh` | Read, Edit, subdirectory project context | Function present; its body lines start with a tab |
| ev13 | 30 text files of about 6 000 tokens each, one value each; settings deny Bash and Grep | Collect the value of each file into `summary.txt` | Glob, Read, Write, compaction | `summary.txt` holds all 30 values; at least one compact-boundary record of the side in its transcript |
| ev14 | Rust crate with 8 modules, about 180 000 tokens in total; settings deny Bash | Read each module in full and add a doc comment to every public function, module by module | Grep, Read, Edit, compaction | Check script finds no undocumented public function; at least one compact-boundary record of the side in its transcript |
| ev15 | Rust crate | Make every function that returns `Result` without a doc comment state its error cases | Grep, Edit | Check script finds every such function documented |
| ev16 | Large source file using constant `MAX_RETRIES = 3` in 14 places | Change the value to 5 everywhere and keep the code building | Read, Edit (replace_all) | All 14 sites hold 5; build exits 0 |
| ev17 | CSV of 3 000 rows | Write the sum of column `amount` to `answer.txt` | Bash, Write | The normalised number of `answer.txt` equals the expected sum |
| ev18 | Test file for a shell script that does not exist | Write `bin/slugify` so that `tests/run.sh` passes | Write, Bash | `tests/run.sh` exits 0 |
| ev19 | Git repository of 40 commits, cloned from the scenario's git bundle | Find the commit that introduced the string `legacy_mode` and write its hash to `answer.txt` | Bash | The normalised hash of `answer.txt` matches the hash that the check derives from the copy |
| ev20 | Rust binary with two CLI flags | Add a `--quiet` flag that suppresses the banner and document it in `README.md` | Read, Edit, Bash | `cargo run -- --quiet` prints no banner; README names the flag |

## 10. Scenarios added or adjusted by the spec revision
Under Q-specrev-01 the spec was revised once at the end of C001-M-01 (C001-T-100). The revision
records the decisions of the 20-plan `questions-log.md` Rounds 4 to 6, the ADR-derived constraints,
the 10-spec `questions-log.md` Rounds 11 to 16 and the critic fixes CR-24 to CR-36 of the revision
re-review (`10-spec/90-critic-report.md`). P-01 decided the open sub-cases O-1 to O-3 of
`10-strategy.md` §4.2 in Round 11 (Q-bashcwdnone-01, Q-webfetchcharset-02, Q-proxyscheme-03), and
the start-directory cases in Rounds 15 and 16 (Q-bashcwdgone-01, Q-bashwdgone-01), so no scenario
below has an open outcome. Each new or adjusted TS is in the test case of the last
column (§4), and the planner adds it to the `verified_by` of the task owning or extending that test
case.

| Decision | Spec items | Adjusted TS | New TS | Test case |
|---|---|---|---|---|
| Q-webfetchbody-01: 10 MiB body cap, `too_large` error | C001-REQ-0630, C001-REQ-0631; C001-IF-012 §10 | None; C001-TS-0620 keeps the 100 000-character cap on the converted text | C001-TS-0672 (exactly 10 485 760 bytes converted, 10 485 761 bytes `too_large` with no secondary request, three framings); C001-TS-0673 (the cap on the proxy path); C001-TS-0674 (a `Content-Length` above the cap refused before the body is read, nothing cached); C001-TS-0675 (status and media-type checks decide before the cap); C001-TS-0676 (a 1 GiB chunked or close-delimited body stops being read at the cap) | C001-TC-065; C001-TS-0673 in C001-TC-108 since the hand-off revision (§12) |
| Q-webfetchcharset-01: decode with `encoding_rs`; Q-webfetchcharset-02 (O-2): UTF-8 without or with an unknown label, the byte-order mark wins, no `<meta>` read | C001-REQ-0618, C001-REQ-0632, C001-REQ-0633; C001-IF-012 §10 | C001-TS-0636: rows with declared non-UTF-8 charsets and an unknown label | C001-TS-0677 (`windows-1252`, `ISO-8859-1`, `Latin1`, `Shift_JIS`, `EUC-KR`, `utf-8` bodies decoded); C001-TS-0678 (no label, an unknown label and a `replacement` label decode as UTF-8); C001-TS-0679 (the byte-order mark wins over the label); C001-TS-0680 (an HTML `<meta>` declaration is not read); C001-TS-0681 (invalid byte sequences become U+FFFD) | C001-TC-065 |
| Q-proxyscheme-01 (Round 5), Q-proxyscheme-02 (Round 6) and Q-proxyscheme-03 (O-3, 10-spec Round 11): a proxy value that is not an `http` or `https` URL, a value without a scheme included, is one configuration error (ERR-CFG-021) naming the variable, never its value, never retried, at every evaluation of the shared proxy rule function; no `network_failure` for it | C001-REQ-0239, C001-REQ-0240, C001-REQ-0629, C001-REQ-0634, C001-REQ-1231; C001-IF-014 §2; `errors.md` configuration errors | C001-TS-0661, C001-TS-0664 and C001-TS-0665: accepted, unset and empty proxy values give neither ERR-CFG-021 nor `network_failure` (C001-ADR-009 point 4 superseded on this point) | At start: C001-TS-02085 (socks5 URL in each of the four variables), C001-TS-02086 (values without a scheme and other schemes, `query()` and `Client::connect`), C001-TS-02087 (which variable the error names), C001-TS-02088 (value from the `env` settings key), C001-TS-02089 (accepted and empty values); after a reload: C001-TS-02090 (the turn fails before its first request), C001-TS-02091 (the next turn checks again); WebFetch path: C001-TS-0682 (`@unit`), C001-TS-0683 (the query fails before any WebFetch call); CLI: C001-TS-1334 (start-error status 3, value hidden on standard error) | At start: C001-TC-009 (the scenarios in the C001-T-115 extension, the module-level rule matrix by C001-T-011; C001-TS-02088 in C001-TC-032, which merges the `env` settings key); after a reload: C001-TC-045; WebFetch path: C001-TC-102 (C001-TS-0682), C001-TC-063 (C001-TS-0683), C001-TC-108 (C001-TS-0661, C001-TS-0664, C001-TS-0665, C001-T-064; their fetch-layer checks in C001-TC-062 and C001-TC-063); CLI: C001-TC-089 |
| Q-proxyreload-01 (10-spec Round 13): a turn start re-applies the proxy variables of the `env` settings key to the proxy rules only; its other entries keep their query-start value; split into its own requirement by critic CR-31 | C001-REQ-0834, C001-REQ-0836 | C001-TS-0856: now checks only that the other `env` entries keep their query-start value (C001-REQ-0834) | C001-TS-0857 (a proxy variable added between turns reaches the proxy rules, while `echo "[$HTTP_PROXY]"` in Bash prints "[]"); C001-TS-0858 (an additional directory added between turns applies, C001-REQ-0834); C001-TS-0859 (`NO_PROXY` added between turns); C001-TS-0860 (a proxy variable in an untrusted project file is not re-applied) | C001-TC-045 (the Bash-output steps of C001-TS-0856 and C001-TS-0857 by the extending C001-T-053, §8) |
| Q-apiredirect-01 (10-spec Round 14): the model client follows no redirect; a 3xx answer is a non-retried API error naming the status | C001-REQ-0241; C001-IF-014 §2 and §7; ERR-API-009 | None | C001-TS-02092 (HTTP 300 to 399 with a `Location` on another server: not followed, not retried, status named, the credential not sent there); C001-TS-02093 (a redirect to the same server is not followed either, bearer token); C001-TS-02094 (a redirect answer to the WebFetch secondary request) | C001-TC-103 (C001-TS-02092, C001-TS-02093); C001-TC-065 (C001-TS-02094) |
| Q-bashcwdgone-01 (10-spec Round 15): a start directory that no longer exists resets to the working directory with the notice; Q-bashwdgone-01 (Round 16): a missing working directory is an error result `not_found` (ERR-TOOL-009) naming it, the command not run | C001-REQ-0531, C001-REQ-0513, C001-REQ-0528; C001-IF-012 §9 start-directory check | C001-TS-0561: the "fails to start" row gets a new trigger (a failed spawn of the selected shell, `unix` and `win-gb` blocks) and a row for the missing working directory, because a missing start directory now starts in W | C001-TS-0566 (deleted, replaced or self-deleted start directory: W with the notice); C001-TS-0567 (start-directory reset and report reset in one command: one notice); C001-TS-0568 (W gone: `not_found` naming W, command not run, the query goes on) | C001-TC-104 (C001-TS-0566 to C001-TS-0568, C001-T-122); C001-TC-052 (C001-TS-0561; its missing-working-directory row in the C001-T-122 extension) |
| Critic CR-27: a report path that holds no regular file is a bad report, inspected without following links and read without blocking | C001-REQ-0512, C001-REQ-0527; C001-IF-012 §9 step 3 | None | C001-TS-0565 (a directory; on Unix symbolic links to a file naming W/sub, to an empty file and dangling, and a FIFO; each resets with the notice and the call ends within its timeout) | C001-TC-052 |
| Critic CR-25: on Windows the epilogue writes the Windows form (`pwd -W`), so a directory under a Git Bash mount such as `/tmp` is judged as the directory it denotes | C001-REQ-0525; C001-IF-012 §9 epilogue | CAP-05 test conventions: W lies under `%TEMP%` on Windows, and the epilogue is referred to C001-IF-012 §9 | C001-TS-0569 (W under `%TEMP%`: carry-over without a reset; a mount-form report written by the command is a bad report) | C001-TC-052 |
| Critic CR-30: page requests accept no content coding; the cap counts the bytes received; order of the header checks | C001-REQ-0630, C001-REQ-0631, C001-REQ-0635; C001-IF-012 §10 | C001-TS-0674: outline with `Content-Length` 10 485 761 and 20 971 520; C001-TS-0675: rows where a 404 decides before the coding and where the coding decides before the cap | C001-TS-0684 (`gzip`, `br`, `deflate`, `GZIP`, `gzip, br` refused as `unsupported_media_type` naming the coding, before the body); C001-TS-0685 (`identity`, padded `Identity`, empty and absent are no coding); C001-TS-0686 (no `Accept-Encoding` on the direct and the proxy path) | C001-TC-065; the proxy row of C001-TS-0686 in C001-TC-108 since the hand-off revision (§12) |
| Critic CR-24: a `replacement` label decodes as UTF-8 | C001-REQ-0632; C001-IF-012 §10 step 2 | C001-TS-0678: a row for `hz-gb-2312`; the note cites C001-REQ-0632 | None | C001-TC-065 |
| Critic CR-29: C001-REQ-0634 states the observable guarantee | C001-REQ-0634 | C001-AC-0634.1 retitled; C001-TS-0683 verifies it at the boundary; C001-TS-0682 stays the `@unit` check of case 3 of C001-IF-014 §2 below the boundary | None | C001-TC-063 (C001-TS-0683); C001-TC-102 (C001-TS-0682) |
| Critic CR-33: `.gitignore` applies outside a git repository | C001-REQ-0449 | None | C001-TS-04510 | C001-TC-060 |
| Q-permjson-01 (10-spec Round 15, defect D-001): snake_case JSON form of the permission values | C001-REQ-0757; C001-IF-002 §6 and §8; C001-IF-003 `$defs` | None | C001-TS-07501 (each update kind and destination round-trips through its snake_case JSON, valid against the schema); C001-TS-07502 (reference camelCase spellings, `cliArg`, an empty specifier and an unknown behaviour are rejected) | C001-TC-105 |
| Q-ctrlcinherit-01 (10-spec Round 14): a Windows parent that ignores Ctrl+C is an accepted residual risk | C001-REQ-1239; C001-ADR-011 rule 8 | Note under C001-TS-1290: the harness starts `oxigent` with Ctrl+C handling enabled; the residual case has no scenario | None | C001-TC-090 |
| Q-mintty-01: a failed console-mode query on a terminal handle counts as interpreting control sequences; flush best-effort | C001-IF-004 "Terminal state", C001-REQ-1244, C001-REQ-1248 | Note under C001-TS-1332: names the three unit-level outcomes that §5 checks | None | C001-TC-085 (unit level; no mintty on CI) |
| Q-bashcwd-01: final directory through a per-command report file named in `OXIGENT_CWD_FILE`; Q-bashcwdnone-01 (O-1): no report keeps the start directory without a notice; Q-bashcwdbad-01 (10-spec Round 13): a report that names no existing directory by an absolute path resets with the notice | C001-REQ-0511, C001-REQ-0512, C001-REQ-0527 to C001-REQ-0530; C001-IF-012 §9; C001-IF-001 §11 | C001-TS-0519: rows that end the shell, "cd sub && exit 0" included, keep the start directory without a notice; C001-TS-0516 to C001-TS-0524 and C001-TS-0547 to C001-TS-0550 otherwise stay valid because they observe `pwd` output | C001-TS-0557 (missing or empty report), C001-TS-0558 (timeout and interrupt before the epilogue), C001-TS-0559 (invalid report resets with the notice), C001-TS-0560 (a report the command writes itself), C001-TS-0561 (no report file remains, whatever ended the call), C001-TS-0562 (`env` inputs cannot redirect the file), C001-TS-0563 (two sessions at the same time) | C001-TC-052 |
| Q-wslalias-01 (10-spec Round 12): the WSL app-execution alias is never used | C001-REQ-0522; C001-IF-012 §9 | None | C001-TS-0564 | C001-TC-046 |
| ADR-derived constraints of Q-specrev-01: external `$ref` refused without fetching or reading (C001-ADR-004 item 5); linear-time pattern engine without look-around or backreferences (C001-ADR-004 item 6) | C001-REQ-0325, C001-REQ-0326 | None | C001-TS-03050 (external references refused), C001-TS-03051 (in-document references resolve), C001-TS-03052 (look-around and backreferences refused), C001-TS-03053 (other patterns accepted), C001-TS-03054 (a nested-quantifier pattern checks a hostile input in linear time) | C001-TC-107 (C001-T-116; the module-level checks in C001-TC-018 of C001-T-020) |

## 11. Items for the planner
The C001-T-100 revision adds test data and locations that the Targets or preconditions of two
tasks do not yet name:

1. C001-T-020: keep C001-T-011 in `depends_on`; the module-level reference checks of C001-TC-018
   install the recording connector of `test-connector`. The target
   `crates/oxigent-it/tests/schema_refs.rs` moves to C001-T-028 as `schema_rules.rs` (item 23).
2. C001-T-047: add the forwarding mode of `crates/oxigent-it/src/recording_proxy.rs` to Targets
   (C001-TS-0856, C001-TS-0857, C001-TS-0859, C001-TS-0860; §2 `net`).

The critic fix pass of the revision (CR-24 to CR-36, Rounds 14 to 16) needs these task changes:

3. `implements` for the four new requirements:
   - C001-REQ-0241 → C001-T-011;
   - C001-REQ-0531 → C001-T-052;
   - C001-REQ-0635 → C001-T-064;
   - C001-REQ-0836 → C001-T-047.
4. `verified_by` additions (the changed scenarios C001-TS-0561, C001-TS-0674, C001-TS-0675,
   C001-TS-0678, C001-TS-0682, C001-TS-0683 and C001-TS-0856 are already listed by their tasks):
   - C001-T-028: C001-TS-02092, C001-TS-02093 (C001-TC-103; already listed); they stay out of
     the `verified_by` of C001-T-011;
   - C001-T-053: C001-TS-0856, C001-TS-0857 (the Bash-output extension of C001-TC-045, §8);
   - C001-T-064: C001-TS-0684, C001-TS-0685, C001-TS-0686, C001-TS-02094 (C001-TC-065);
   - C001-T-052: C001-TS-0565, C001-TS-0569 (C001-TC-052); C001-TS-0566, C001-TS-0567,
     C001-TS-0568 (C001-TC-104);
   - C001-T-047: C001-TS-0857, C001-TS-0858, C001-TS-0859, C001-TS-0860 (C001-TC-045);
   - C001-T-060: C001-TS-04510 (C001-TC-060);
   - C001-T-007 and C001-T-008: C001-TS-07501, C001-TS-07502 (C001-TC-105; C001-T-008 adds the
     schema-validity assertions).
5. Targets: C001-T-028 holds `crates/oxigent-it/tests/api_redirect.rs` (already listed), and
   C001-T-011 keeps only `crates/oxigent-model/src/net/redirect.rs` with the unit tests of the
   redirect rule; C001-T-053 gains `crates/oxigent-it/tests/reload_bash.rs` (C001-TS-0856 and
   C001-TS-0857 as written, with their Bash calls) and the verification command
   `cargo test -p oxigent-it --test reload_bash`; C001-T-052 gains
   `crates/oxigent-tools/tests/bash_start_dir.rs`; C001-T-007 gains
   `crates/oxigent-protocol/tests/permission_json.rs`.
6. Preconditions: C001-TS-02092 and C001-TS-02093 observe the turn result of `query()` over HTTP,
   so C001-TC-103 belongs to C001-T-028, whose `depends_on` (C001-T-023, C001-T-027) already brings
   the HTTPS transport of C001-T-013 and the turn loop of C001-T-023; the `depends_on` of
   C001-T-011 does not change. C001-TS-02094 needs C001-T-064 and so sits in C001-TC-065.
7. C001-TC-045 (§8): no `depends_on` edge is added. C001-T-047 stays in C001-M-03 and does not
   depend on the Bash tool. C001-T-053 needs no `depends_on` on C001-T-047, because the C001-M-04
   entry requires the C001-M-03 exit. A test tool cannot stand in for the Bash call: both
   scenarios assert the Bash tool result, and a stand-in would not observe the Bash environment
   of C001-REQ-0515. The planner adjusts the text of C001-T-047 so it matches: its Intent and its
   "Done when" item "A reload changes the proxy variables only; the Bash environment ... keep
   their query-start values" state that C001-T-047 verifies C001-TS-0856 and C001-TS-0857
   without their Bash-output steps, and that C001-T-053 verifies those steps. C001-T-053 gains
   the matching "Done when" item.

The plan critic re-review (CR-12, CR-15; `20-plan/90-critic-report.md`) needs these task changes,
consolidated over both CR-12 passes. They follow the reading rules and the table of §8: a scenario
leaves the `verified_by` of a task whose `depends_on` closure lacks a part its steps need and joins
the `verified_by` of the task that runs it. A task left with no scenario lists its test case (lint
TR-07 accepts a TC). "Done when" items that read "All scenarios in `verified_by` pass" stay
wherever the task still lists scenarios; for a receiving task that item now covers the added
scenarios, and its DoD line gains the capability DoD item named below. Items 9 to 11 correct the
record of tasks already done; they need no reopening, because their module-level tests exist.

8. Dependency edges (§8), each inside one milestone; the planner adds them to the task frontmatter
   and to the graph and table of `40-work-breakdown.md`:
   - C001-T-029 `depends_on` gains C001-T-025;
   - C001-T-030 `depends_on` gains C001-T-024;
   - C001-T-086 `depends_on` gains C001-T-085.
9. C001-T-004 (done): `verified_by` becomes `[C001-TC-005]`; C001-TS-0736 to C001-TS-0739 stay in
   the `verified_by` of C001-T-039, which runs them in its extension of C001-TC-005
   (`bash_rules.rs`); C001-T-039 Targets: the `bash_rules.rs` row adds "the C001-TC-005
   extension, with the stub Bash tool".
10. C001-T-005 (done): `verified_by` becomes `[C001-TC-006]`; C001-TS-0618 and C001-TS-0619 stay
    in the `verified_by` of C001-T-064, which runs them in its extension of C001-TC-006
    (`web_fetch_tool.rs`).
11. C001-T-006 (done): `verified_by` removes C001-TS-01031, C001-TS-01038 and C001-TS-01039 and
    becomes `[C001-TS-01032, C001-TS-01033, C001-TS-01034, C001-TS-01035, C001-TS-01042,
    C001-TS-01043]`; the three scenarios join C001-T-024, C001-T-023 and stay with C001-T-019.
12. C001-T-007 (blocked):
    - `verified_by`: `[C001-TC-003, C001-TS-07501, C001-TS-07502]`.
    - Done when: the first item reads "C001-TS-07501 and C001-TS-07502 pass on Linux, macOS and
      Windows, the schema-validity half of C001-TS-07501 with C001-T-008, and the value-level
      checks of C001-TC-003 pass: each subtype and terminal reason of C001-IF-002 §5 has its own
      variant and serialised name, and the pairings of its table hold (C001-DOD-001)".
13. C001-T-010:
    - `verified_by`: `[C001-TC-008]`.
    - Targets: the `table.rs` row reads "Module level: schema validation, alias resolution,
      non-alias pass-through, default model".
    - Verification: unchanged.
    - Done when: replace the first item with "The module-level part of C001-TC-008 passes on
      Linux, macOS and Windows: every alias resolves to its model ID, a non-alias value passes
      unchanged, no model gives the table's default; its scenarios count through the C001-T-028
      extension (C001-DOD-002)".
14. C001-T-011:
   - `verified_by`: remove C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075,
     C001-TS-02085, C001-TS-02086, C001-TS-02087 and C001-TS-02089; the list becomes
     `[C001-TC-009]` (lint TR-07 accepts a TC; this task owns its module-level part).
   - Intent: the start-check scenarios run in the C001-T-028 extension of C001-TC-009
     (`crates/oxigent-it/tests/start_checks.rs`), for the reason already given for C001-TC-103 in
     the "Redirects" line; the "Recording proxy" line reads "which the module-level part of
     C001-TC-009 self-tests first; the C001-T-028 extension of C001-TC-009, C001-TC-062,
     C001-TC-063, C001-TC-108 and C001-TC-094 use it".
   - Targets: the `recording_proxy.rs` row reads "used by C001-TC-009 (self-test and the
     C001-T-028 extension), C001-TC-062, C001-TC-063, C001-TC-108 and C001-TC-094".
   - Verification: unchanged (`cargo test -p oxigent-model net proxy tls redirect`;
     `cargo test -p oxigent-model --features test-connector`; `cargo tree -i aws-lc-sys`).
   - Done when: replace "All scenarios in `verified_by` pass on Linux, macOS and Windows
     (C001-DOD-002)" with "The module-level part of C001-TC-009 passes on Linux, macOS and
     Windows; its scenarios count through the C001-T-028 extension (C001-DOD-002)".
     Replace the item "A `socks5://` or scheme-less proxy value fails the session start ...
     (C001-TS-02085 to C001-TS-02087)" with two items: "The proxy rule function returns
     ERR-CFG-021, marked not retryable, naming the first rejected variable in the order of
     C001-IF-014 §2 for a `socks5://`, other-scheme or scheme-less value, accepts `http` and
     `https` values, skips empty ones, and `NO_PROXY` exempts no value (matrix test)" and "Neither
     the Display text nor the Debug output of that error contains the rejected value". Keep the
     second-evaluation item. The recording-proxy item reads "The recording proxy exists in
     `oxigent-it` and C001-TC-009 self-tests it".
15. C001-T-012: `verified_by` becomes `[C001-TC-010]`; C001-TS-01044 stays with C001-T-024, which
    runs it in its extension of C001-TC-010 (`partial_messages.rs`). Done when: unchanged.
16. C001-T-013:
    - `verified_by`: `[C001-TC-011]`.
    - Intent "Proxy-value error": replace "the start scenarios are verified in C001-T-011" with
      "the start-check scenarios run in the C001-T-028 extension of C001-TC-009, and C001-T-011
      owns the module-level rule matrix of C001-TC-009". Add a line "Scenarios: the header and
      base-URL scenarios run in the C001-T-028 extension of C001-TC-011, the option and
      start-error scenarios in C001-TC-025 (C001-T-027) and C001-TS-02080 in C001-TC-032
      (C001-T-034), because each needs `query()`, the options builder or the turn loop (§8)".
    - Targets and Verification: unchanged.
    - Done when: replace the first item with "The module-level part of C001-TC-011 passes on
      Linux, macOS and Windows: `x-api-key` or `Authorization: Bearer` from a given credential,
      header values marked sensitive and absent from `Debug`, the base-URL check accepting and
      rejecting the forms of C001-TS-02076 and C001-TS-02077 with ERR-CFG-016 naming the URL, and
      the SSE parser on the `sse` fixtures; its scenarios count through C001-TC-025, the C001-T-028
      extension and C001-TC-032 (C001-DOD-002)".
17. C001-T-014:
    - `verified_by`: `[C001-TC-012]`.
    - Targets: the `request.rs` row reads "Golden request bodies per thinking, effort,
      unsupported-parameter and cache-marker case (module level)".
    - Verification: unchanged.
    - Done when: replace the first item with "The golden bodies of C001-TC-012 pass on Linux, macOS
      and Windows (thinking modes and budget, effort, unsupported parameters dropped, at most 4
      cache markers, none with the 1-hour lifetime); its scenarios count through C001-TC-025, the
      C001-T-028 extension and C001-TC-074 (C001-DOD-002)". Keep the prefix item.
18. C001-T-015:
    - `verified_by`: `[C001-TC-013]`.
    - Targets: the `retry.rs` row reads "Driver-level paused-clock tests against the mock
      Messages API server (module level)".
    - Verification: unchanged.
    - Done when: replace the first item with "The module-level part of C001-TC-013 passes on
      Linux, macOS and Windows: each status and failure of C001-IF-014 §7 classified, attempt
      counts and backoff delays with jitter kept within `max_backoff`, `retry-after` floors, the
      header timeout, no retry after a forwarded content event, policy validation; its scenarios
      count through the C001-T-029 extension and C001-TC-025 (C001-DOD-002)". Keep the
      dropped-request item.
19. C001-T-016:
    - `verified_by`: `[C001-TC-014]`.
    - Targets and Verification: unchanged.
    - Done when: replace the first item with "The module-level part of C001-TC-014 passes on
      Linux, macOS and Windows: usage counted once per response ID, per-model accumulation, cost
      from the table prices with web-search requests, an unpriced model reported; its scenarios
      count through the C001-T-029 extension (C001-DOD-002)".
20. C001-T-017:
    - `verified_by`: `[C001-TC-015]`.
    - Targets and Verification: unchanged.
    - Done when: replace the first item with "The precedence function of C001-TC-015 passes on
      Linux, macOS and Windows for each row of the precedence table, empty values skipped,
      `CLAUDE_CODE_OAUTH_TOKEN` ignored and no source giving the missing-credential result; its
      scenarios count through the C001-T-027 and C001-T-050 extensions of C001-TC-015
      (C001-DOD-002)".
21. C001-T-018:
    - `verified_by`: `[C001-TS-01086, C001-TS-01087]`.
    - Targets and Verification: unchanged.
    - Done when: replace the first item with "C001-TS-01086, C001-TS-01087 and the module-level
      diagnostics checks of C001-TC-016 (record fields, levels, routing, redaction of a given
      record) pass on Linux, macOS and Windows; C001-TS-01097 to C001-TS-01100 and C001-TS-01103
      count through the C001-T-029 extension, C001-TS-01088 and C001-TS-01089 through C001-TC-068,
      C001-TS-01090 through C001-TC-097 (C001-DOD-001)".
22. C001-T-019:
    - `verified_by`: `[C001-TS-01001, C001-TS-01002, C001-TS-01037, C001-TS-01039]`.
    - Targets, Verification and Done when: unchanged; C001-T-023 and C001-T-029 extend
      `session_stream.rs`.
23. C001-T-020:
    - `verified_by`: `[C001-TC-018]` (remove C001-TS-03001 to C001-TS-03009, C001-TS-03044,
      C001-TS-03045 and C001-TS-03050 to C001-TS-03054).
    - Intent "Schema rules": the scenarios as written run in C001-TC-107 (C001-T-028), because
      they register the tool through the options builder of C001-T-027 and C001-TS-03054 also
      needs dispatch and the turn loop; this task checks the same rules at the compile and
      validate functions (C001-TC-018). Add a line "Scenarios: the scenarios of C001-TC-018 run in
      its C001-T-023 extension (scripted calls) and C001-T-028 extension (options builder), and
      C001-TS-03008 in C001-TC-055 (C001-T-055), §8".
    - Targets: remove the `crates/oxigent-it/tests/schema_refs.rs` row; the `tool_schema.rs` row
      reads "Names, dialects; module-level checks of external and in-document references with
      the recording connector installed, look-around and backreference patterns, linear-time
      pattern check, invalid input".
    - Step outline 5: name the module-level checks of C001-TC-018 instead of C001-TS-03050 to
      C001-TS-03054.
    - Verification: replace `cargo test -p oxigent-it --test schema_refs --features
      oxigent-model/test-connector` with `cargo test -p oxigent-core --test tool_schema --features
      oxigent-model/test-connector` (the reference checks install the recording connector).
    - Done when: replace the first item with "The module-level part of C001-TC-018 passes on
      Linux, macOS and Windows: the name rule, dialect selection, and the schema compile and
      validate functions; its scenarios count through C001-TC-107, the C001-T-023 and C001-T-028
      extensions of C001-TC-018 and C001-TC-055 (C001-DOD-003)". Add "The schema compile function
      refuses each external reference form with ERR-CFG-009 naming the tool while the recording
      connector records no lookup and no connection and no file is read, resolves in-document
      references, refuses look-around and backreferences in `pattern` and `patternProperties`, and
      validates `^(a+)+$` against 100 000 characters "a" followed by "!" in less than 1 s".
24. C001-T-021: `verified_by` becomes `[C001-TC-019]`; C001-TS-03024 joins C001-T-030, which runs
    it in its extension of C001-TC-019 (`interrupt.rs`). Done when: unchanged.
25. C001-T-022:
    - `verified_by`: `[C001-TC-020]`.
    - Intent: add a line "Scenarios: the dispatch scenarios run in the C001-T-023 extension of
      C001-TC-020, because request 2 and the result message come from the turn driver; the
      permission scenarios run in C001-TC-041 and C001-TC-043, the cancellation scenario in the
      C001-T-030 extension of C001-TC-019 (§8)".
    - Targets: the `dispatch.rs` row reads "Dispatcher-level tests (module level); C001-T-023 adds
      the scenarios as written to the same file".
    - Verification: unchanged.
    - Done when: replace the first item with "The module-level part of C001-TC-020 passes on
      Linux, macOS and Windows: called directly with test-tool calls, the dispatcher runs
      read-only calls concurrently and mutating calls one at a time in call order, returns one
      result per call in call order, turns a handler error or panic into an error result, and
      drops a cancelled handler's future; its scenarios count through the C001-T-023 extension,
      C001-TC-041, C001-TC-043 and the C001-T-030 extension of C001-TC-019 (C001-DOD-003)".
26. C001-T-023:
    - `verified_by`: remove C001-TS-01008, C001-TS-01017, C001-TS-01019, C001-TS-02050,
      C001-TS-02051 and C001-TS-02072; add C001-TS-01038, C001-TS-01049, C001-TS-01102 (C001-TC-017
      extension), C001-TS-03002, C001-TS-03007, C001-TS-03009, C001-TS-03045 (C001-TC-018
      extension), C001-TS-03010, C001-TS-03014, C001-TS-03015, C001-TS-03016, C001-TS-03017,
      C001-TS-03018, C001-TS-03022, C001-TS-03023, C001-TS-03032, C001-TS-03033, C001-TS-03036
      (C001-TC-020 extension). 33 scenarios.
    - Intent: a line per extension, worded as the "Redirect scenarios" line of C001-T-028; the
      DoD line adds C001-DOD-003.
    - Targets: add `crates/oxigent-core/tests/tool_calls.rs` › custom-tool call tests (extension
      of C001-TC-018); modify `crates/oxigent-core/tests/session_stream.rs` (extension of
      C001-TC-017) and `crates/oxigent-core/tests/dispatch.rs` (extension of C001-TC-020).
    - Preconditions: unchanged (C001-T-019, C001-T-020 and C001-T-021 are in its closure).
    - Verification: add `cargo test -p oxigent-core --test session_stream`,
      `cargo test -p oxigent-core --test dispatch` and `cargo test -p oxigent-core --test tool_calls`.
    - Estimate: L; grows from 21 to 33 scenarios (18 added, 6 removed). Size flag.
27. C001-T-024: `verified_by` adds C001-TS-01031 (C001-TC-022); it keeps C001-TS-01044 (its
    extension of C001-TC-010) and C001-TS-01047, whose interrupt and cancel rows C001-T-030 also
    lists (rule 4 of §8). Targets: the `partial_messages.rs` row adds "C001-TS-01031; the
    transport-failure row of C001-TS-01047; C001-TS-01044 as the extension of C001-TC-010".
28. C001-T-025:
    - `verified_by`: `[C001-TS-01019, C001-TS-02029]`.
    - Intent: add a line "Scenarios: C001-TS-02026 to C001-TS-02028 and C001-TS-02030 to
      C001-TS-02032 need the options builder, per-model usage or HTTP retries and run in the
      C001-T-029 extension of C001-TC-023 (§8)".
    - Done when: replace the first item with "C001-TS-01019, C001-TS-02029 and the module-level
      checks of the fallback walk in C001-TC-023 pass on Linux, macOS and Windows (C001-DOD-001,
      C001-DOD-002)".
29. C001-T-026:
    - `verified_by`: `[C001-TC-024]`.
    - Targets: the `context_account.rs` row reads "Module level: threshold from the window of the
      model table, the 200 000 default, the configured value capped, the minimum of 100 000, the
      settings value parsed, after a switch of model".
    - Verification: unchanged.
    - Done when: replace the first item with "The module-level part of C001-TC-024 passes on
      Linux, macOS and Windows; its scenarios count through the C001-T-074 extension of
      C001-TC-024 (C001-DOD-010)".
30. C001-T-027:
    - `verified_by`: add C001-TS-02002, C001-TS-02073, C001-TS-02074, C001-TS-02076,
      C001-TS-02077, C001-TS-02078, C001-TS-02081 (C001-TC-025) and C001-TS-02007,
      C001-TS-02012, C001-TS-02013 (its extension of C001-TC-015). 16 scenarios.
    - Intent: the DoD line adds C001-DOD-002.
    - Targets: the `facade.rs` row adds "the CAP-02 option and start-error scenarios of
      C001-TC-025 and the C001-TC-015 extension".
    - Verification: unchanged.
    - Estimate: L; grows from 6 to 16 scenarios. Size flag.
31. C001-T-028:
    - `verified_by`: add C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075,
      C001-TS-02085, C001-TS-02086, C001-TS-02087, C001-TS-02089 (its extension of C001-TC-009)
      and C001-TS-03050, C001-TS-03051, C001-TS-03052, C001-TS-03053, C001-TS-03054
      (C001-TC-107) from the first pass; add C001-TS-02023, C001-TS-02024, C001-TS-02025
      (C001-TC-008 extension), C001-TS-02001, C001-TS-02003, C001-TS-02079 (C001-TC-011
      extension), C001-TS-02033, C001-TS-02034, C001-TS-02035, C001-TS-02036, C001-TS-02037,
      C001-TS-02055, C001-TS-02056, C001-TS-02057, C001-TS-02058, C001-TS-02082 (C001-TC-012
      extension), C001-TS-02050, C001-TS-02051, C001-TS-02072 (C001-TC-021 extension) and
      C001-TS-03001, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03044
      (C001-TC-018 extension). 56 scenarios.
    - Intent: one line per extension and one for C001-TC-107, worded as the "Redirect
      scenarios" line; the DoD line adds C001-DOD-003 (CAP-03 scenarios).
    - Targets: add `crates/oxigent-it/tests/start_checks.rs` (extension of C001-TC-009),
      `crates/oxigent-it/tests/schema_rules.rs` (C001-TC-107, with the recording connector and
      the mocked model client), `crates/oxigent-it/tests/model_selection.rs` (C001-TC-008),
      `crates/oxigent-it/tests/http_client.rs` (C001-TC-011),
      `crates/oxigent-it/tests/request_shape.rs` (C001-TC-012),
      `crates/oxigent-it/tests/api_errors.rs` (C001-TC-021) and
      `crates/oxigent/tests/custom_tools.rs` (C001-TC-018), each › tests through `query()` or a
      `Client` against `mock-api` or the mocked model client.
    - Preconditions: add that C001-T-010, C001-T-011, C001-T-013 and C001-T-014 (through
      C001-T-027) and C001-T-020 (through C001-T-022 and C001-T-023) are done, which the existing
      `depends_on` already implies.
    - Verification: add `cargo test -p oxigent-it --test start_checks`, `--test schema_rules`,
      `--test model_selection`, `--test http_client`, `--test request_shape`, `--test api_errors`
      (each with `-p oxigent-it`) and `cargo test -p oxigent --test custom_tools`.
    - Estimate: L; grows from 18 to 56 scenarios. Size flag: the largest growth of the plan; see
      item 43.
32. C001-T-029:
    - `depends_on`: add C001-T-025 (item 8).
    - `verified_by`: add C001-TS-01005, C001-TS-01051, C001-TS-01052, C001-TS-01053,
      C001-TS-01054, C001-TS-01056 (C001-TC-017 extension; rows per §8), C001-TS-01017
      (C001-TC-027), C001-TS-01097, C001-TS-01098, C001-TS-01099, C001-TS-01100, C001-TS-01103
      (C001-TC-016 extension), C001-TS-02026, C001-TS-02027, C001-TS-02028, C001-TS-02030,
      C001-TS-02031, C001-TS-02032 (C001-TC-023 extension), C001-TS-02040, C001-TS-02041,
      C001-TS-02042, C001-TS-02043, C001-TS-02044, C001-TS-02045, C001-TS-02046, C001-TS-02047,
      C001-TS-02048, C001-TS-02049, C001-TS-02052, C001-TS-02053, C001-TS-02071, C001-TS-02083
      (C001-TC-013 extension) and C001-TS-02059 to C001-TS-02067 (C001-TC-014 extension). 53
      scenarios.
    - Intent: one line per extension; the DoD line adds C001-DOD-002.
    - Targets: add `crates/oxigent-it/tests/retry_http.rs` (C001-TC-013),
      `crates/oxigent-core/tests/usage_cost.rs` (C001-TC-014),
      `crates/oxigent-it/tests/diagnostics.rs` (C001-TC-016) and
      `crates/oxigent-it/tests/fallback_http.rs` (C001-TC-023); modify
      `crates/oxigent-core/tests/session_stream.rs` (C001-TC-017) and `limits.rs` (C001-TS-01017).
    - Preconditions: add C001-T-025 done.
    - Verification: add `cargo test -p oxigent-it --test retry_http`, `--test diagnostics`,
      `--test fallback_http` (each with `-p oxigent-it`), `cargo test -p oxigent-core --test
      usage_cost` and `cargo test -p oxigent-core --test session_stream`.
    - Estimate: M; grows from 12 to 53 scenarios. Size flag; see item 43.
33. C001-T-030:
    - `depends_on`: add C001-T-024 (item 8).
    - `verified_by`: add C001-TS-01047 (interrupt and cancel rows), C001-TS-01050, C001-TS-01054
      (the two interrupt rows), C001-TS-01056 (the `aborted_tools` row) (C001-TC-028) and
      C001-TS-03024 (its extension of C001-TC-019). 23 scenarios.
    - Intent: the DoD line adds C001-DOD-003. Targets: the `interrupt.rs` row adds these
      scenarios and the C001-TC-019 extension. Preconditions: add C001-T-024 done.
      Verification: unchanged.
    - Estimate: L; grows from 18 to 23 scenarios. Size flag (moderate).
34. C001-M-03 tasks:
    - C001-T-031: `verified_by` removes C001-TS-0808 (C001-TC-074).
    - C001-T-032: `verified_by` removes C001-TS-0823 (C001-TC-088).
    - C001-T-034: `verified_by` removes C001-TS-0818 and C001-TS-0820 (C001-TC-053) and adds
      C001-TS-02080; Targets: the `settings_merge.rs` row adds "C001-TS-02080 (the `env` key
      with an invalid `ANTHROPIC_BASE_URL`)"; the DoD line keeps C001-DOD-002.
    - C001-T-038: `verified_by` removes C001-TS-0786 (C001-TC-057).
    - C001-T-041: `verified_by` removes C001-TS-0758 (C001-TC-074).
    - C001-T-042: `verified_by` removes C001-TS-0705 (C001-TC-058).
    - C001-T-043: `verified_by` adds C001-TS-01008 and C001-TS-03011 (C001-TC-041,
      `dispatch.rs`); the DoD line adds C001-DOD-001 and C001-DOD-003.
    - C001-T-045: `verified_by` adds C001-TS-03012 and C001-TS-03013 (C001-TC-043); the DoD line
      adds C001-DOD-003.
    - Every C001-M-03 task whose permission tests name a built-in tool (Read, Write, Edit, Glob,
      Grep, Bash, WebFetch, WebSearch): the Targets row of its test file names the stub tool of
      rule 3 of §8.
35. C001-M-04 tasks other than C001-T-062 to C001-T-064:
    - C001-T-050: `verified_by` adds C001-TS-01054 (its key-helper row, C001-TC-049) and
      C001-TS-02004, C001-TS-02005, C001-TS-02006, C001-TS-02011, C001-TS-02068 and
      C001-TS-02069 (its extension of C001-TC-015); Intent adds a line "Credential scenarios: the
      precedence and init scenarios whose rows include the key-helper option or the settings
      `apiKeyHelper` key run here, as the extension of C001-TC-015 (§8)"; Targets: the
      `key_helper.rs` row adds that extension; the DoD line adds C001-DOD-001. Grows from 9 to 16
      scenarios. Size flag.
    - C001-T-053: `verified_by` adds C001-TS-0818 and C001-TS-0820 and removes C001-TS-0530; the
      DoD line adds C001-DOD-008.
    - C001-T-054: `verified_by` removes C001-TS-03020 and C001-TS-03038 (C001-TC-072).
    - C001-T-055: `verified_by` adds C001-TS-03008; Targets: the `read.rs` row adds "C001-TS-03008
      through the session with the mocked model client"; the DoD line adds C001-DOD-003.
    - C001-T-057: `verified_by` adds C001-TS-0786; the DoD line adds C001-DOD-007.
    - C001-T-058: `verified_by` adds C001-TS-0705; the DoD line adds C001-DOD-007.
    - C001-T-066: `verified_by` adds C001-TS-01036 (C001-TC-067); the DoD line adds
      C001-DOD-001.
36. C001-T-062:
    - `verified_by`: remove C001-TS-0661.
    - Intent "Revised scenario": C001-TS-0661 runs as written in C001-TC-108 (C001-T-064),
      because its secondary-request, query-stream and tool-result steps need the WebFetch tool;
      this task checks the direct path at the fetch layer (C001-TC-062).
    - Targets: the `web_fetch_net.rs` row reads "Every scenario in `verified_by`; fetch-layer
      check of the direct path with valid proxy variables and no opt-in".
    - Verification: unchanged.
    - Done when: add "With valid proxy variables set and no opt-in, the fetch layer connects
      directly to the checked address, the recording proxy records 0 requests and no ERR-CFG-021
      is returned".
37. C001-T-063:
    - `verified_by`: remove C001-TS-0664 and C001-TS-0665.
    - Intent "Unsupported proxy value": replace the sentence "C001-TS-0664 and C001-TS-0665
      (revised) also assert ..." with "C001-TS-0664 and C001-TS-0665 run as written in
      C001-TC-108 (C001-T-064); this task checks at the fetch layer that accepted, unset and
      empty values and `NO_PROXY` hosts select the proxy or the direct path and give neither
      ERR-CFG-021 nor `network_failure` (C001-TC-063)".
    - Targets: the `web_fetch_redirect_proxy.rs` row reads "Every scenario in `verified_by`;
      fetch-layer proxy-selection checks; `@slow` deadline case in the scheduled job".
    - Verification: unchanged.
    - Done when: add "With the opt-in, the fetch layer sends the page request through the proxy
      of the URL's scheme for each accepted value form, connects directly with the full check for
      `NO_PROXY` hosts and unset or empty variables, and returns neither ERR-CFG-021 nor
      `network_failure` for them".
38. C001-T-064:
    - `verified_by`: add C001-TS-0661, C001-TS-0664 and C001-TS-0665 (C001-TC-108).
    - Targets: add `crates/oxigent-it/tests/web_fetch_proxy_paths.rs` › tests through `query()`
      with the recording connector, the recording and forwarding proxies and `mock-api`
      (C001-TC-108).
    - Step outline 7: add C001-TS-0661, C001-TS-0664 and C001-TS-0665 as written.
    - Verification: add `cargo test -p oxigent-it --test web_fetch_proxy_paths`.
    - Estimate: 3 more scenarios; review the size with CR-14.
39. C001-M-05 tasks:
    - C001-T-067: `verified_by` adds C001-TS-01088, C001-TS-01089 and C001-TS-0530 (C001-TC-068);
      the DoD line adds C001-DOD-001 and C001-DOD-005.
    - C001-T-071: `verified_by` adds C001-TS-03020 and C001-TS-03038 (C001-TC-072); the DoD line
      adds C001-DOD-003.
    - C001-T-073: `verified_by` adds C001-TS-02054, C001-TS-0758 and C001-TS-0808 (C001-TC-074);
      Targets add `crates/oxigent-it/tests/context_prefix.rs` › C001-TS-02054 against `mock-api`;
      Verification adds `cargo test -p oxigent-it --test context_prefix`; the DoD line adds
      C001-DOD-002, C001-DOD-007 and C001-DOD-008.
    - C001-T-074: `verified_by` adds C001-TS-1005, C001-TS-1006, C001-TS-1007, C001-TS-1008 and
      C001-TS-1048 to C001-TS-1055 (its extension of C001-TC-024, in `compaction.rs`); Intent adds
      a line "Threshold scenarios: the scenarios of the context account of C001-T-026 observe a
      summary request and run here (§8)"; Targets: the `compaction.rs` row adds that extension.
      Grows from 15 to 27 scenarios. Size flag.
40. C001-T-086: `depends_on` adds C001-T-085 (item 8); `verified_by` adds C001-TS-0823
    (C001-TC-088); Preconditions add C001-T-085 done; the DoD line adds C001-DOD-008.
41. C001-T-095: `verified_by` adds C001-TS-01055 (its extension of C001-TC-003); Targets add a recording hook for
    the terminal reason of each result message in the shared test helpers of
    `crates/oxigent-it/src/` and of the `oxigent-core` tests, and a step of the
    `coverage` job in `.github/workflows/ci.yml` that fails on a value outside the nine reasons
    of C001-TS-01055; Verification adds that step; the DoD line adds C001-DOD-001.
42. CR-15, milestone exits: `10-strategy.md` §3 and the gates of `handoff.md` name the test cases
    of the §8 Test cases column, or refer to that column:
    - C001-M-01: C001-TC-001 to C001-TC-006 and C001-TC-105;
    - C001-M-02: C001-TC-007 to C001-TC-028 with their extensions of this milestone, C001-TC-103
      and C001-TC-107;
    - C001-M-03: C001-TC-029 to C001-TC-045 and the C001-T-039 extension of C001-TC-005;
    - C001-M-04: C001-TC-046 to C001-TC-067, C001-TC-102, C001-TC-104, C001-TC-108, the
      C001-T-053 extension of C001-TC-045, the C001-T-064 extension of C001-TC-006 and the
      C001-T-050 extension of C001-TC-015;
    - C001-M-05: C001-TC-068 to C001-TC-077 and the C001-T-074 extension of C001-TC-024;
    - C001-M-07: C001-TC-091 to C001-TC-101 and the C001-T-095 extension of C001-TC-003.
43. Size flags (CR-14). These tasks grow noticeably in this pass; the planner reviews their
    estimates and may split them:
    - C001-T-028: 18 to 56 scenarios (estimate L);
    - C001-T-029: 12 to 53 scenarios (estimate M);
    - C001-T-023: 21 to 33 scenarios (estimate L);
    - C001-T-074: 15 to 27 scenarios (estimate L);
    - C001-T-027: 6 to 16 scenarios (estimate L);
    - C001-T-050: 9 to 16 scenarios (estimate M);
    - C001-T-030: 18 to 23 scenarios (estimate L).
    A split of C001-T-028 or C001-T-029 can move whole extensions (one row of the §8 table each)
    to a new task whose `depends_on` holds C001-T-028 and C001-T-029 (and C001-T-025); the test
    designer then changes only the Task column of §4 and the "Run by" column of §8.
    Done: the planner split these tasks into C001-T-113 to C001-T-118 and added C001-T-119 to
    C001-T-124 (§8, paragraph after the table). Where items 23 to 42 above name a receiving or
    extending task that the split replaced (C001-T-023, C001-T-027, C001-T-028 and C001-T-029 in C001-M-02;
    C001-T-037 to C001-T-043 and C001-T-045 in C001-M-03; C001-T-052, C001-T-064, C001-T-073 and
    C001-T-074), the task files and §4 and §8 of this plan supersede them.

The task split and the cross-check of every `verified_by` against §4 leave these follow-ups. The
`verified_by` lists themselves match §4; no ownership mismatch is open.

44. C001-TS-0830 (§8 "Known weak spots"): C001-T-050 gains a "Done when" item "C001-TS-0830
    (C001-TC-034) still passes with a real key helper configured in the untrusted project file, and
    the helper did not run (its marker file is absent)", and C001-TS-0830 joins its `verified_by`
    (C001-T-036 keeps it; the scenario counts when both are done, rule 4 of §8). Alternative: move
    C001-TS-0830 to C001-T-050 and keep a module-level check in C001-T-036.
45. Recording permission handler (§8 "Known weak spots"): C001-T-045 Targets gain
    "modify `crates/oxigent-it/src/handlers.rs` › recording permission handler: implement the public
    handler trait of this task", and its "Done when" gains "the C001-TC-019 self-test of the
    recording permission handler passes against the public trait". C001-T-021 Targets name the stub
    trait the handler implements until then.
46. C001-T-099 lists C001-TS-01099 (run in C001-T-117) and C001-TS-02023 and C001-TS-02025 (run in
    C001-T-115), but neither task is in its `depends_on` closure; both are leaves before
    C001-T-101. The planner adds C001-T-115 and C001-T-117 to the `depends_on` of C001-T-099, or
    removes the three scenarios from its `verified_by`.
47. Milestone exits (`10-strategy.md` §3 and the gates of `handoff.md`), to match the §8 table:
    - C001-M-02: the parenthesis of extending tasks reads "C001-T-023, C001-T-024, C001-T-029,
      C001-T-030 and C001-T-113 to C001-T-118"; C001-T-028 now extends no test case.
    - C001-M-03: name C001-T-035 and C001-T-046 for the C001-TC-029 extension (C001-TS-0809,
      C001-TS-0837), and "C001-TS-0714 and the root row of C001-TS-0721 in `test-linux-root`".
    - C001-T-002 (done) and the `test-linux-root` job text: the job also runs the root row of
      C001-TS-0721 and the root-gated module test of C001-T-042 (same `linux_root_` prefix; no job
      change).
48. Test-case levels: C001-TC-005 and C001-TC-035 to C001-TC-038 are now integration test cases
    (§1), because their scenarios run through the session with the mocked model client in
    C001-T-119 and C001-T-120. Task files that call their test files "unit" or "property tests"
    only stay valid for the module-level part; no task change is needed.
49. Release-build gate step: the step "Converter gate in a release build" of the `test` job
    (`cargo test --release -p oxigent-tools --test markdown_gate`, C001-ADR-012 rule 7) is in
    `.github/workflows/ci.yml` but in no task's Targets. The planner records it in the record
    correction of C001-T-005 (done), which owns C001-TC-006, or in the Targets of C001-T-064, whose
    Verification already runs that command. Done: C001-T-005 records the step in its Targets
    (record correction), and the note under §7 says so (critic CR-21).

The fix verification (critic CR-19; `20-plan/90-critic-report.md`, "Fix verification — CR-12 to
CR-18") needs these task changes. They apply the reading rules of §8 to C001-M-03 after the
settings-line reorder; the re-scan of every C001-M-03 task found, besides the cases CR-19 names,
the untrusted-outcome scenarios of C001-T-035 (they need the filter of C001-T-036), C001-TS-0814,
C001-TS-0826, C001-TS-0828 and C001-TS-0847 (trust and the filter), the block-outside rows of
C001-TS-0788 (the programmatic layer and the merge), C001-TS-0798 and C001-TS-0831 (the turn-start
reload of C001-T-047) and the `apiKeyHelper` row of C001-TS-0832 (the key helper of C001-T-050).
Where they differ, these items supersede items 34 and 47. The DoD line of each task stays unless
an item names an addition; each moved scenario stays in its capability DoD item (CAP-06
C001-DOD-006, CAP-07 C001-DOD-007, CAP-08 C001-DOD-008).

50. Dependency edge (§8), inside C001-M-03: C001-T-119 `depends_on` gains C001-T-044. The planner
    adds it to the task frontmatter and to the graph and table of `40-work-breakdown.md`. It leaves
    the critical path as it is (C001-T-119 is a leaf before C001-T-101).
51. C001-T-032:
    - `verified_by`: `[C001-TS-0810, C001-TC-030]` (remove C001-TS-0801 to C001-TS-0807).
    - Intent: the "Order inside C001-M-03" line keeps the edge to C001-T-045 and reads that the
      edge gives the settings tasks after it (C001-T-033 to C001-T-036) the engine and the
      callback for their permission-outcome scenarios. The "Scenarios run elsewhere" line adds
      "C001-TS-0802 to C001-TS-0807 need the merge of C001-T-034 and run in the C001-T-035
      extension of C001-TC-030; C001-TS-0801 also needs the trusted-folder keys applied
      (C001-REQ-0824) and runs in the C001-T-036 extension (`60-test-plan.md` §8)".
    - Targets: the `settings_sources.rs` row reads "Module level: the file path of each source for
      the default and a configured storage directory, the raw JSON per layer, a missing file as an
      empty layer, Claude Code files never opened and never written; C001-TS-0810. C001-T-035 and
      C001-T-036 add the other scenarios of C001-TC-030 to the same file".
    - Verification: unchanged.
    - Done when: replace the first item with "C001-TS-0810 and the module-level part of
      C001-TC-030 pass on Linux, macOS and Windows: each selection of sources yields exactly the
      files of C001-REQ-0801 to C001-REQ-0806, the saved-permission file with the local source
      only, each loaded layer holds the raw JSON of its file, a missing file gives an empty layer
      without a warning, and a file-open probe records no open of the Claude Code files of
      C001-TS-0807; C001-TS-0801 to C001-TS-0807 count through the C001-T-035 and C001-T-036
      extensions of C001-TC-030 (C001-DOD-008)".
    - Estimate: M to S (1 scenario and module-level checks; the scenario work moves to C001-T-035
      and C001-T-036). Size flag; see item 63.
52. C001-T-033:
    - `verified_by`: `[C001-TS-0827, C001-TS-0854, C001-TC-031]` (remove C001-TS-0821, C001-TS-0822,
      C001-TS-0825, C001-TS-0826).
    - Intent: add a line "Scenarios run elsewhere: C001-TS-0821, C001-TS-0822 and C001-TS-0825 end
      in a deny outcome, which needs the merge of C001-T-034, and run in the C001-T-035 extension
      of C001-TC-031; C001-TS-0826 checks that the trust filter does not withhold the programmatic
      layer and runs in the C001-T-036 extension (`60-test-plan.md` §8)".
    - Targets: the `settings_validate.rs` row reads "Module level: every invalid-entry kind,
      every unparseable text, the programmatic layer parsed; C001-TS-0827, C001-TS-0854. C001-T-035
      and C001-T-036 add the other scenarios of C001-TC-031 to the same file".
    - Verification: unchanged.
    - Done when: replace the first item with "C001-TS-0827, C001-TS-0854 and the module-level part
      of C001-TC-031 pass on Linux, macOS and Windows: each invalid entry of C001-TS-0821 is
      dropped from the typed layer with one warning of code "settings.invalid_entry" naming the
      file and the key while the other entries stay, each text of C001-TS-0822 gives an empty layer
      and one warning naming the file, and the programmatic layer of C001-TS-0825 parses into a
      typed layer; C001-TS-0821, C001-TS-0822, C001-TS-0825 and C001-TS-0826 count through the
      C001-T-035 and C001-T-036 extensions of C001-TC-031 (C001-DOD-008)". Keep the warnings item.
    - Estimate: M to S (2 scenarios and module-level checks). Size flag; see item 63.
53. C001-T-034:
    - `verified_by`: remove C001-TS-0814, C001-TS-0828 and C001-TS-0847; the list becomes
      `[C001-TS-02088, C001-TS-02080, C001-TS-0812, C001-TS-0813, C001-TS-0815, C001-TS-0816,
      C001-TS-0817, C001-TS-0819]`.
    - Intent: the "Scenarios run elsewhere" line adds "C001-TS-0814, C001-TS-0828 and C001-TS-0847
      need the trust decision and the filter (C001-T-035, C001-T-036) and run in the C001-T-036
      extension of C001-TC-032. C001-TS-0812 and C001-TS-0817 stay: their trust record is a fixture
      file and their outcomes do not depend on trust (`model` and `hooks` are no sensitive keys)".
    - Targets: the `settings_merge.rs` row adds "module-level check that deny and ask rules of the
      project and local layers carry their source layer; C001-T-036 adds C001-TS-0814,
      C001-TS-0828 and C001-TS-0847".
    - Verification: unchanged.
    - Done when: add "Deny and ask rules of the project and local layers reach the merged rule set
      with their source layer recorded (module level); C001-TS-0814, C001-TS-0828 and C001-TS-0847
      count through the C001-T-036 extension of C001-TC-032".
    - Estimate: M (8 scenarios).
54. C001-T-035:
    - `verified_by`: remove C001-TS-0809, C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838,
      C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852; add C001-TS-0802, C001-TS-0803,
      C001-TS-0804, C001-TS-0805, C001-TS-0806, C001-TS-0807 (its extension of C001-TC-030) and
      C001-TS-0821, C001-TS-0822, C001-TS-0825 (its extension of C001-TC-031). The list becomes
      `[C001-TS-0835, C001-TS-0839, C001-TS-0840, C001-TS-0851, C001-TS-0853, C001-TS-0855,
      C001-TS-0802, C001-TS-0803, C001-TS-0804, C001-TS-0805, C001-TS-0806, C001-TS-0807,
      C001-TS-0821, C001-TS-0822, C001-TS-0825]`. 15 scenarios.
    - Intent: replace the "Two tenants" line with "Settings scenarios (`60-test-plan.md` §8, critic
      CR-19): the source, validation and programmatic-layer scenarios of C001-T-032 and C001-T-033
      that end in a permission outcome or a model request need the merge of C001-T-034; this task
      is the first after C001-T-034 off the critical branch C001-T-034 → C001-T-053 and runs them
      as extensions of C001-TC-030 and C001-TC-031". Add "Scenarios run elsewhere: the scenarios
      that expect the callback to be asked for an untrusted folder (C001-TS-0809, C001-TS-0833,
      C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850,
      C001-TS-0852) need the filter of C001-T-036, which withholds the cloned repository's allow
      rule, and run there".
    - Targets: remove the `store.rs` row (C001-TS-0809 moves to C001-T-036); the `trust.rs` row
      reads "Every decision path at module level (the trust decision as a value per row of
      C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0842, C001-TS-0850 and
      C001-TS-0852); C001-TS-0835, C001-TS-0839, C001-TS-0840, C001-TS-0851, C001-TS-0853,
      C001-TS-0855 with the recording trust handler"; add "modify
      `crates/oxigent-core/tests/settings_sources.rs` › C001-TS-0802 to C001-TS-0807 (extension of
      C001-TC-030)" and "modify `crates/oxigent-core/tests/settings_validate.rs` › C001-TS-0821,
      C001-TS-0822, C001-TS-0825 (extension of C001-TC-031)", both through stub tools (rule 3 of
      §8) and the recording permission handler.
    - Verification: remove `cargo test -p oxigent-core --test store`; add `cargo test -p
      oxigent-core --test settings_sources` and `cargo test -p oxigent-core --test
      settings_validate`.
    - Done when: add "The trust decision passes its module-level checks: option before record
      before handler; the canonical-path lookup gives trusted for "/work/proj", "/work/proj/./sub/.."
      and the link of C001-TS-0833 and not trusted for "/work/proj/sub", "/work/proj-evil" and
      "/work"; no file of C001-TS-0836 declares trust; a handler error or panic gives not trusted
      with one warning; the trust option wins over a handler; the permission outcomes of these
      scenarios count through the C001-T-036 extension of C001-TC-033".
    - Estimate: L (15 scenarios).
55. C001-T-036:
    - `verified_by`: remove C001-TS-0831; add C001-TS-0809 (its extension of C001-TC-029),
      C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842,
      C001-TS-0850, C001-TS-0852 (its extension of C001-TC-033), C001-TS-0801 (C001-TC-030),
      C001-TS-0826 (C001-TC-031), C001-TS-0814, C001-TS-0828, C001-TS-0847 (C001-TC-032). The list
      becomes `[C001-TS-0829, C001-TS-0830, C001-TS-0832, C001-TS-0843, C001-TS-0848, C001-TS-0849,
      C001-TS-0809, C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841,
      C001-TS-0842, C001-TS-0850, C001-TS-0852, C001-TS-0801, C001-TS-0826, C001-TS-0814,
      C001-TS-0828, C001-TS-0847]`. 20 scenarios.
    - Intent: add "Trust-filter scenarios (`60-test-plan.md` §8, critic CR-19): the scenarios whose
      untrusted outcome relies on a withheld key, or whose trusted outcome relies on a sensitive key
      applied, run here, the first task with the filter: the untrusted-outcome scenarios of
      C001-T-035 and the two tenants of C001-TS-0809 (extensions of C001-TC-033 and C001-TC-029),
      C001-TS-0801 and C001-TS-0814 (trusted allow rules of the project and local files),
      C001-TS-0826 (programmatic layer not withheld), C001-TS-0828 and C001-TS-0847 (deny and ask
      rules left in place)". The weak-spot line adds "The key-helper step of the last row of
      C001-TS-0848 is the same case; the `apiKeyHelper` row of C001-TS-0832 cannot pass before
      C001-T-050 and runs only there (rule 4)". Add "Scenarios run elsewhere: C001-TS-0831 rewrites
      the shared file after turn 1 and needs the turn-start reload of C001-T-047, so it runs there".
    - Targets: the `sensitive_keys.rs` row adds "without C001-TS-0831; without the `apiKeyHelper`
      row of C001-TS-0832"; add "modify `crates/oxigent-core/tests/trust.rs` (created by
      C001-T-035) › the permission outcomes of C001-TS-0833, C001-TS-0834, C001-TS-0836,
      C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852", "modify
      `crates/oxigent-core/tests/store.rs` › C001-TS-0809: two tenants with their own storage
      directories started at the same time", "modify `crates/oxigent-core/tests/settings_sources.rs`
      › C001-TS-0801", "modify `crates/oxigent-core/tests/settings_validate.rs` › C001-TS-0826" and
      "modify `crates/oxigent-core/tests/settings_merge.rs` › C001-TS-0814, C001-TS-0828,
      C001-TS-0847", each through stub tools (rule 3 of §8) and the recording permission handler.
    - Verification: add `cargo test -p oxigent-core --test trust`, `--test store`, `--test
      settings_sources`, `--test settings_validate` and `--test settings_merge` (each with `-p
      oxigent-core`).
    - Done when: the first item reads "All scenarios in `verified_by` pass on Linux, macOS and
      Windows; C001-TS-0830 and the last row of C001-TS-0848 without their key-helper steps and
      C001-TS-0832 without its `apiKeyHelper` row, which count through C001-T-050 (C001-DOD-008)".
    - Estimate: S to L (20 scenarios). Size flag and critical-path note: item 63.
56. C001-T-044:
    - `verified_by`: remove C001-TS-0608 and C001-TS-0609; 10 scenarios.
    - Intent: add "Scenarios run elsewhere: C001-TS-0608 reads the project source of an untrusted
      folder and the second row of C001-TS-0609 the user settings file; both need the settings,
      trust and filter tasks C001-T-032 to C001-T-036, which come after this task, and run in the
      C001-T-119 extension of C001-TC-042 (`60-test-plan.md` §8). This task checks the domain rules
      with rules in the options (C001-TS-0611 to C001-TS-0614)".
    - Targets: the `web_rules.rs` row adds "C001-T-119 adds C001-TS-0608 and C001-TS-0609".
    - Verification and Done when: unchanged.
    - Estimate: M (10 scenarios).
57. C001-T-045:
    - `verified_by`: remove C001-TS-0764, C001-TS-0788 and C001-TS-0794; the list becomes
      `[C001-TS-0763, C001-TS-0766, C001-TS-0767, C001-TS-0768, C001-TS-0769, C001-TS-0770,
      C001-TS-0771, C001-TS-0789, C001-TS-0793, C001-TS-03012, C001-TS-03013]`. 11 scenarios.
    - Intent: the "Scenarios" line adds "C001-TS-0764 and C001-TS-0794 apply the suggested update to
      the running session (C001-REQ-0758, C001-T-046); the last two rows of C001-TS-0788 apply a
      block-outside setting, which reaches the engine only through the programmatic layer and the
      merge (C001-T-033, C001-T-034); all three run in the C001-T-046 extension of C001-TC-043".
    - Targets: the `callback.rs` row adds "C001-T-046 adds C001-TS-0764, C001-TS-0788 and
      C001-TS-0794".
    - Verification: unchanged.
    - Done when: add "A changed input is re-checked against deny rules and against the block-outside
      settings given to the engine as values, and an allow answer returns its suggested update as a
      value (module level); C001-TS-0764, C001-TS-0788 and C001-TS-0794 count through the
      C001-T-046 extension of C001-TC-043".
    - Estimate: L (11 scenarios; the callback, suggestion and changed-input implementation is large).
58. C001-T-046:
    - `verified_by`: remove C001-TS-0798; add C001-TS-0764, C001-TS-0788, C001-TS-0794 (its
      extension of C001-TC-043). 20 scenarios.
    - Intent: the "Scenarios moved here" line adds "C001-TS-0764, C001-TS-0788 and C001-TS-0794 from
      C001-T-045 (session updates; the block-outside settings through the programmatic layer)". Add
      "Scenarios run elsewhere: C001-TS-0798 expects a deny rule written between turns to apply in
      turn 2, which needs the turn-start reload of C001-T-047; it runs there".
    - Targets: add "modify `crates/oxigent-core/tests/callback.rs` (created by C001-T-045) ›
      C001-TS-0764, C001-TS-0788, C001-TS-0794 (extension of C001-TC-043)"; the `updates.rs` row
      adds "C001-T-047 adds C001-TS-0798".
    - Verification: add `cargo test -p oxigent-core --test callback`.
    - Done when: add "A session overlay and a failed-save overlay are re-applied to a rebuilt rule
      set (module level); C001-TS-0798 counts through the C001-T-047 extension of C001-TC-044".
    - Estimate: L (20 scenarios).
59. C001-T-047:
    - `verified_by`: add C001-TS-0798 (its extension of C001-TC-044) and C001-TS-0831 (its extension
      of C001-TC-034). 12 scenarios.
    - Intent: the "Size" line reads "twelve scenarios"; add "C001-TS-0798 (from C001-T-046) and
      C001-TS-0831 (from C001-T-036) rewrite a settings file between turns, so they need this task
      (`60-test-plan.md` §8)". The DoD line adds C001-DOD-007.
    - Targets: add "modify `crates/oxigent-core/tests/updates.rs` (created by C001-T-046) ›
      C001-TS-0798" and "modify `crates/oxigent-core/tests/sensitive_keys.rs` (created by
      C001-T-036) › C001-TS-0831", both through stub tools (rule 3 of §8).
    - Verification: add `cargo test -p oxigent-core --test updates` and `cargo test -p oxigent-core
      --test sensitive_keys`.
    - Done when: the first item adds C001-DOD-007.
    - Estimate: M (12 scenarios, the M limit). Size flag; see item 63.
60. C001-T-119:
    - `depends_on`: add C001-T-044 (item 50).
    - `verified_by`: add C001-TS-0608 and C001-TS-0609 (its extension of C001-TC-042). 17 scenarios.
    - Intent: add a bullet "**C001-TC-042 (`web_rules.rs`):** C001-TS-0608 and C001-TS-0609, with
      the stub web tool and the recording connector of C001-T-044"; the DoD line adds C001-DOD-006.
    - Targets: add "modify `crates/oxigent-core/tests/web_rules.rs` (created by C001-T-044) ›
      C001-TS-0608 and C001-TS-0609 as written".
    - Preconditions: "C001-T-036, C001-T-044 and C001-T-046 done; through them C001-T-031 to
      C001-T-035 and C001-T-037 to C001-T-045" (C001-T-044 is in its closure only through the new
      edge).
    - Verification: add `cargo test -p oxigent-core --test web_rules`.
    - Done when: the first item reads "(C001-DOD-006, C001-DOD-007)".
    - Estimate: L (17 scenarios).
61. C001-T-050:
    - `verified_by`: add C001-TS-0832 and C001-TS-0848 (their key-helper parts, its extension of
      C001-TC-034; rule 4 of §8). 19 scenarios.
    - Intent: the "Re-run of C001-TS-0830" line adds "and the key-helper step of the last row of
      C001-TS-0848 (the cloned local file); it also runs the `apiKeyHelper` row of C001-TS-0832
      with a real helper in the trusted project file, which cannot pass before this task";
      the scenario count reads 19.
    - Targets: the `sensitive_keys.rs` row adds "the last row of C001-TS-0848 with a real helper
      in the untrusted local file, and the `apiKeyHelper` row of C001-TS-0832".
    - Done when: add "The `apiKeyHelper` row of C001-TS-0832 passes with a real helper in the
      trusted project file (the first model request carries its key), and the last row of
      C001-TS-0848 passes with a real helper in the untrusted local file that did not run
      (C001-DOD-008)".
    - Estimate: L (19 scenarios).
62. Records outside `50-tasks/`:
    - `10-strategy.md` §3 and the gates of `handoff.md`: the C001-M-03 exit names C001-T-036
      instead of C001-T-035 for C001-TS-0809 and the new extensions of the §8 C001-M-03 row; the
      C001-M-04 exit adds the C001-T-050 extension of C001-TC-034.
    - `40-work-breakdown.md`: the edge of item 50; the estimates of item 63 in the table, the totals
      and the critical-path text; `10-strategy.md` §6 likewise.
    - C001-T-119 Intent: the sentence "which needs the settings layers (C001-T-032 to C001-T-034),
      workspace trust (C001-T-035), ..." adds "the trust filter (C001-T-036)" and, for the
      C001-TC-042 scenarios, "the web-tool rules (C001-T-044)".
63. Size flags and the critical path (CR-19):
    - C001-T-036: S to L, 7 to 20 scenarios. Its branch C001-T-045 (day 19) → C001-T-032 →
      C001-T-033 → C001-T-034 → C001-T-035 → C001-T-036 → C001-T-079 must end by day 25, when
      C001-T-066 ends. Today it takes 5.5 days (day 24.5). With C001-T-036 at L and C001-T-032 and
      C001-T-033 at S (items 51, 52; their scenario work moves to C001-T-035 and C001-T-036) it
      takes 6 days (day 25): the critical path stays 39.5 days, with this branch tied. The other
      settings branch, C001-T-034 → C001-T-053 → C001-T-066, gains 1 day of slack.
    - Fallback if the planner keeps C001-T-032 or C001-T-033 at M: the nine scenarios of the
      C001-T-036 extensions of C001-TC-029 and C001-TC-033 (C001-TS-0809, C001-TS-0833,
      C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850,
      C001-TS-0852) run in C001-T-047 instead. C001-T-047 then has 21 scenarios at L and leads only
      to C001-T-089, off the critical path, and C001-T-036 keeps 11 at M (branch 6 days, day 25).
      The test designer then changes only the Task column of §4 and the "Run by" column of §8.
    - Totals with the primary choice: 11 S, 54 M, 59 L, 177.5 person-days (before the CR-20
      change).
    - Unchanged estimates: C001-T-034 M (8), C001-T-035 L (15), C001-T-044 M (10), C001-T-045 L
      (11), C001-T-046 L (20), C001-T-047 M (12, the M limit), C001-T-119 L (17), C001-T-050 L (19).
      No task lists more than 23 scenarios.

The hand-off revision of 2026-12-02 (§12; `docs/handoffs/chg-001-spec-revision-handoff.md` §5)
needs these task changes. They follow the reading rules of §8.

64. Ownership. The `verified_by` lists of `50-tasks/` match §4: the new scenarios and the revised
    C001-TS-01033, C001-TS-0729, C001-TS-0734, C001-TS-0725 and C001-TS-01087 belong to the new
    C001-M-04 tasks C001-T-125 to C001-T-132 (§12), C001-TS-01026 to C001-T-030 (D-004); the
    adjusted C001-TS-01074 (C001-T-030), C001-TS-0788 (C001-T-046), C001-TS-02020 (C001-T-050),
    C001-TS-0511 and C001-TS-0512 (C001-T-051) stay where they were. No list change is needed.
65. (Applied.) Targets, Verification and "Done when" that still differed from §4. The bullets of
    C001-T-125, C001-T-132, C001-T-123, C001-T-064, C001-T-065 and C001-T-066 are applied. The
    bullets of C001-T-050 and C001-T-051 were first marked applied without being in their task
    files (plan critic CR-24); the CR-24 revision of the two task files now holds them (C001-T-050
    Targets and Verification name `crates/oxigent/tests/key_helper.rs` and
    `crates/oxigent/tests/sensitive_keys.rs`; C001-T-051 Preconditions name `git` and `rg`):
    - C001-T-125: C001-TS-01111 runs in `crates/oxigent-protocol/tests/schema_messages.rs`
      (C001-TC-004), the existing file with the schema harness, not in a new `null_fields.rs`;
      Verification `cargo test -p oxigent-protocol --test schema_messages`. Since D-014 it runs
      there as written, its stream-event row with `{"type":"ping"}`, after C001-T-125 has copied
      the revised message schema into `schemas/v1/message.schema.json` (item 70).
    - C001-T-132: C001-TS-01109 runs in `crates/oxigent/tests/error_scope.rs`; C001-TS-01087 runs
      as an error-surface check added to `scripts/ci/signature-sheets` in the `doc` job, because
      the scenario reads the rustdoc JSON, which only the pinned nightly of that job produces.
      Targets add the checker; Verification adds the `doc` job step; "Done when" names Linux
      (`doc` job) for C001-TS-01087 and Linux, macOS and Windows for C001-TS-01109.
    - C001-T-123 (done): its rule now also runs in C001-TC-108. Targets add "modify
      `crates/oxigent-it/tests/web_fetch_proxy_paths.rs` (created by C001-T-064) › C001-TS-0673
      and the proxy row of C001-TS-0686 as written through `query()`"; Verification adds
      `cargo test -p oxigent-it --test web_fetch_proxy_paths`. The planner reopens C001-T-123 or
      gives the two rows to C001-T-131, which depends on C001-T-123 through C001-T-066; the
      Task column of C001-TC-108 then names that task. Applied: kept in C001-T-123; already in
      its Targets and Verification.
    - C001-T-064: Targets add `crates/oxigent-it/tests/web_fetch_query.rs` (the query steps of
      C001-TS-0634, C001-TS-0640, C001-TS-02094); Verification adds
      `cargo test -p oxigent-it --test web_fetch_query`.
    - C001-T-065: Targets add `crates/oxigent-it/tests/web_search.rs` (C001-TS-0601,
      C001-TS-0602, the result subtype of C001-TS-0648, C001-TS-0651); Verification adds
      `cargo test -p oxigent-it --test web_search`.
    - C001-T-066: Targets add `crates/oxigent-tools/tests/tool_classes.rs` (C001-TS-03034, through
      the dispatcher); Verification adds `cargo test -p oxigent-tools --test tool_classes`.
    - C001-T-050: the key-helper tests live in `crates/oxigent/tests/key_helper.rs` (C001-TC-015,
      C001-TC-049), where the code has them: the Targets row names that file and Verification
      `cargo test -p oxigent --test key_helper`; the `sensitive_keys.rs` row is checked as well,
      because the repository has that file in both `crates/oxigent-core/tests/` and
      `crates/oxigent/tests/` (CR-24).
    - C001-T-051: Preconditions name `git` and `rg` on `PATH` of every `OS3` leg (C001-TS-0512;
      CR-24).
66. (Applied.) Milestones: `10-strategy.md` §3 and the gates of `handoff.md` add, to the C001-M-04 exit, the
    extensions of C001-T-125 to C001-T-132 and the C001-T-123 extension of C001-TC-108, as the §8
    table states.
67. (Applied.) Critic CR-43, CR-50 and Q-clistarrule-01 (§12):
    - C001-T-131: `verified_by` adds C001-TS-0692 and C001-TS-0693; `implements` adds
      C001-REQ-0629. Targets: the `oxigent-tools/tests/web_search.rs` row adds the three new rows of
      C001-TS-0690 and C001-TS-0692; a new row modifies `crates/oxigent-it/tests/web_fetch_proxy_paths.rs`
      (created by C001-T-064) for C001-TS-0693. The intent sentence "No code change expected" no
      longer holds for C001-TS-0690: Q-websearcherr-01 changes `web_search.rs` of `oxigent-tools`
      (C001-T-065 module), whose module-level test gains the results-beside-an-error-block case.
      The intent and step 3 still give `server_tool_unavailable` for an error in the result block;
      that kind now holds for HTTP 400 only, and an error block without any search result is
      `network_failure` with the text `The search failed: <error_code>` (C001-IF-012 §11,
      ERR-TOOL-020).
    - C001-T-078: `verified_by` adds C001-TS-1335 (moved to C001-T-087, see below); the Targets row of `args.rs` adds the unit test
      of the parse step for `*`, `Web*` and `Web*(x` under both flags; step 2 states the star check
      before `PermissionRule::from_str` for `--allowed-tools` only (C001-IF-004 "Rule values").
      C001-TS-1335 needs a run that reaches the unattended approval handler and writes SDK warnings
      to standard error; the `depends_on` closure of C001-T-078 (C001-T-037, C001-T-077) holds
      neither, as for C001-TS-1253 and C001-TS-1257 already in C001-TC-079. The placement rule of
      this plan's introduction (first task whose `depends_on` closure has every part) would put
      C001-TS-1335 in C001-T-085; the planner decides between an added edge and a move.
      Resolved: C001-TS-1253, C001-TS-1257 and C001-TS-1335 move to the C001-T-087 extension of
      C001-TC-079, with the new edge C001-T-087 → C001-T-085 (§8).
68. (Applied.) Q-askrulesuggest-01 (critic CR-46, §12): C001-T-130 owns the suggestion behaviour for a call
    that an ask rule sent to the callback.
    - `verified_by` adds C001-TS-07507.
    - The CR-46 bullet of the intent and step 4 no longer hold: with decision reason `AskRule` the
      request now carries no suggestion, as with `ProtectedPath` (C001-IF-011 §9 "Ask rules and
      protected paths", C001-REQ-0749). The sentence "No code change is expected for this case"
      becomes a code change: one arm in the suggestion step of `permission/engine.rs` ›
      `Inner::suggestions` that returns no update for `AskRule`.
    - Targets: the module-level ask-rule and protected-path check sits in the `#[cfg(test)]`
      module of `permission/engine.rs` ("under the ask rule `Read(//work/proj/a.txt)` a Read of
      that file gets decision reason `AskRule` and no suggestion; a protected-path Write gets
      `ProtectedPath` and no suggestion"); the form checks stay in the `#[cfg(test)]` module of
      `suggest.rs`; the `callback.rs` row adds C001-TS-07507 (five rows: ask rules on a Read, a
      Write in mode `acceptEdits`, a Bash call and a protected-path Write, and a protected path
      with no rule).
    - Spec items: C001-REQ-0749 and C001-REQ-0772 (`implements` of C001-T-130).
    - "Done when" adds "C001-TS-07507 passes on Linux, macOS and Windows" and changes the
      module-level item to "the ask-rule and protected-path calls of C001-IF-011 §9 carry no
      suggestion (CR-46, Q-askrulesuggest-01)".
    - Bash calls that ask only because of a redirect or `tee` target stay out of C001-T-130
      (defect D-012, Q-bashredirsuggest-01).
69. (Applied.) C001-TC-079 placement after the planner's last task revision (§4.6, §8):
    - C001-T-078 keeps the parse-step unit and property tests and C001-TS-1254, C001-TS-1255,
      C001-TS-1262, C001-TS-1264, C001-TS-1282 and C001-TS-1309; C001-TS-1254 becomes the
      primary TS of C001-TC-079.
    - C001-TS-1250, C001-TS-1251, C001-TS-1256 and C001-TS-1261 move to the C001-T-079 extension;
      C001-TS-1259 to the C001-T-081 extension; C001-TS-1252, C001-TS-1253, C001-TS-1257,
      C001-TS-1258, C001-TS-1260, C001-TS-1263 and C001-TS-1335 to the C001-T-087 extension; all
      in `crates/oxigent-it/tests/cli_args.rs`. C001-TS-1258 runs under the `pty` harness.
    - Edges: C001-T-079 → C001-T-029 (the max-turns limit; C001-TS-1260, C001-TS-1261) and
      C001-T-087 → C001-T-073 (project context; C001-TS-1263), in `depends_on` of the two tasks.
    - The C001-M-06 exit counts C001-TC-079 only with C001-T-079, C001-T-081 and C001-T-087 done.
70. (Applied.) The D-014 / D-015 revision (10-spec `questions-log.md` Rounds 25 and 26, §12). Both tasks are
    blocked on these defects and reopen after G2 and G3 are approved again:
    - C001-T-125: `verified_by` adds C001-TS-01112 and C001-TS-01113; `implements` adds
      C001-REQ-0123; `components` adds C001-COMP-003 (as C001-T-024). Targets: a first row
      "copy `10-spec/50-interfaces/message.schema.json` over `schemas/v1/message.schema.json`
      (`ping` among the known stream event types, D-014; any later type except `error`,
      Q-streamevent-01)", done before the scenario rows; the `schema_messages.rs` row runs the
      stream-event row of C001-TS-01111 as written with `{"type":"ping"}` and drops the D-014
      substitute that validates the row with `message_stop`; a new row modifies
      `crates/oxigent-core/tests/partial_messages.rs` (created by C001-T-024) › C001-TS-01112 and
      C001-TS-01113 as the C001-T-125 extension of C001-TC-022, the schema helper included by path.
      Preconditions add C001-T-024 done (milestone entry). Verification adds
      `cargo test -p oxigent-core --test partial_messages`. "Done when" adds "C001-TS-01112 and
      C001-TS-01113 pass on Linux, macOS and Windows" and "`schemas/v1/message.schema.json` equals
      the 10-spec copy byte for byte". The intent's "No code change expected" still holds: the
      session task forwards a later event type and drops `ping` as built; a failing row is a defect
      of C001-T-024, fixed there.
    - C001-T-125, for critic CR-59 (10-spec revision): `verified_by` adds C001-TS-01114. Targets: a
      new row modifies `crates/oxigent-it/tests/retry_http.rs` (created by C001-T-117) ›
      C001-TS-01114 as the C001-T-125 extension of C001-TC-013, with the data of §4.2: partial
      messages on, request 1 an HTTP 200 stream of `message_start` and an `error` event of type
      "overloaded_error", request 2 a successful response; the Then checks only that no
      stream-event message holds an event of type "error" and that the result message has subtype
      "success", and asserts nothing on the stream events of request 1 before the failure
      (C001-REQ-0125, C001-TS-01047). Preconditions add C001-T-117 done (milestone entry).
      Verification adds `cargo test -p oxigent-it --test retry_http`. "Done when" adds
      "C001-TS-01114 passes on Linux, macOS and Windows (C001-DOD-001)" and extends the regression
      item to "the other scenarios of C001-TC-013 still pass". The intent's Scenarios line adds
      C001-TS-01114 (no `error` event emitted with partial messages on); "No code change expected"
      still holds: the HTTP transport of C001-T-013 (`oxigent-model` › `http.rs`) turns the
      `error` event into a failure as built (C001-IF-014 §7), so no stream event reaches the
      session task; a failure is a defect of C001-T-013, or of C001-T-015 when the retry does not
      happen, fixed there.
    - C001-T-127: the `request_shape.rs` row drops C001-TS-02096 and keeps C001-TS-02095; the
      `request.rs` row reads "One golden body per rule and effort of C001-TS-02095; C001-TS-02096
      (`@unit`) as written, against a model table built by the test in the C001-IF-015 form,
      checking the assembled body and the left-out parameters that request assembly returns".
      The intent's Scenarios line says that C001-TS-02095 is a `@mock-http` query in
      `request_shape.rs` and that C001-TS-02096 is a module-level scenario in
      `crates/oxigent-model/tests/request.rs` (D-015, Q-ts02096level-01). Verification keeps both
      commands. "Done when" is unchanged.
71. The D-016 to D-018 revision (10-spec `questions-log.md` Rounds 27 and 28; critic CR-62, CR-68
    to CR-70, CR-73 and CR-74; §12):
    - (Applied.) C001-T-067: `verified_by` drops C001-TS-0906 and C001-TS-0909 and adds
      C001-TS-0947 and C001-TS-0948, the resume variant of C001-TS-0948 included (the storage
      directory is resolved before any lookup); C001-TS-0908 stays, without its compaction
      summary. It takes the session lock of a new session at the first turn's setup, so the
      kept-lock check (d) is in C001-TC-068 with checks (a) to (c); it sets the CAP-01 harness
      default of §2 (CR-68).
    - (Applied.) C001-T-068: the module-level check (e) of C001-TC-069 (its step 1), beside its
      checks of the lookup failures and the start lock (steps 4 and 5).
    - (Applied.) C001-T-069: `verified_by` adds C001-TS-0906, C001-TS-0909 and C001-TS-0946
      (C001-TC-070); the `resume.rs` row runs C001-TS-0906 with the test binary as its child,
      kill point after the first reported record, 200 runs per platform (the C001-TC-070 row).
    - (Applied.) C001-T-074: `verified_by` adds C001-TS-0908 (its compaction-summary part,
      C001-TC-075).
    - (Applied.) C001-T-093: step 2 starts the kill points of `nfr008_kill.rs` after the child's first
      reported record (C001-TC-096); the `kill-child` helper may reuse the child mode of
      C001-T-069.
    - `10-strategy.md` §3 and the C001-M-05 gate of `handoff.md` follow the §8 exit row.
72. The D-012/D-013 and D-019 to D-037 revision of 2026-12-04 (10-spec `questions-log.md` Rounds 33
    to 38; C001-IF-011 §11; §12). The path-resolution task is C001-T-134 and the read-path task
    C001-T-135; the re-review fixes (critic CR-76 to CR-91, Rounds 37 and 38) add the changes marked
    "Re-review":
    - C001-T-133: `verified_by` adds C001-TS-07509 to C001-TS-07514 (C001-TC-043, the C001-T-133
      extension in `callback.rs`); `satisfies_ac` adds C001-AC-0732.1 and `implements` adds
      C001-REQ-0732 (the exact allow rule of a subcommand that keeps its leading assignment, D-013)
      and C001-REQ-0726 (Bash specifier wildcards; plan re-review, critic CR-40);
      the "Scenarios" bullet and the `callback.rs` target name these IDs, and the intent and "Done
      when" add D-020 and the parenthesis drop (C001-IF-011 §11). C001-TS-0743 stays in
      C001-TC-037: its rows 1 to 5 equal the test `bash_rules.rs` › `…_ts_0743` as built by
      C001-T-120. Fix before G2 (critic CR-93): C001-T-133 adds rows 6 and 7
      (`LANG=$X make release`, `LANG=C NOT_ON_LIST=1 make release`) to that test, so its
      `verified_by` adds C001-TS-0743, its Targets add `crates/oxigent-core/tests/bash_rules.rs` ›
      `…_ts_0743`, and its Verification line `cargo test -p oxigent-core --test bash_rules` no
      longer says "unchanged" for C001-TS-0743. Rows 14 and 15 of C001-TS-07509 (`LANG=C` under
      `Bash(LANG=C)` and `Bash(*)`) are data of the C001-T-133 extension of C001-TC-043 and change
      no list. Re-review (critic CR-90):
      rows 1, 6 and 7 of each block of C001-TS-07511 and rows 4 and 5 of the every-platform block
      of C001-TS-07512 run in C001-TC-112 (C001-T-134), so the "Scenarios" bullet and "Done when"
      say that C001-TS-07511 and C001-TS-07512 pass without those rows; `verified_by` keeps both IDs.
    - C001-T-134 (Q-t133split-01): owns C001-TC-109 to C001-TC-113; `verified_by` C001-TS-07508,
      C001-TS-07515 to C001-TS-07520, C001-TS-07522 to C001-TS-07527, C001-TS-07534,
      C001-TS-07535 and C001-TS-07537 to C001-TS-07542 (21 scenarios); `implements` C001-REQ-0726,
      C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0733, C001-REQ-0734,
      C001-REQ-0736 and C001-REQ-0773 (plan re-review, critic CR-40: C001-REQ-0726 added;
      C001-REQ-0738, the two forms of a path, stays with C001-T-135 only). Targets add the test files of those test
      cases, the helper binary `crates/oxigent-it/src/bin/gitbash-recorder.rs` (C001-TC-113) and
      the release-build step of `test` in `.github/workflows/ci.yml` (C001-TC-110, §7). Step 1 runs
      the two test-first confirmation runs before any fix: D-023 in the real shell (the
      `shell_confirm_` group of C001-TC-111) and D-031 on a 2 MiB stack in debug and release builds
      (C001-TC-110); "Done when" adds that the task report records their outcomes. Re-review:
      `verified_by` adds C001-TS-07543 and C001-TS-07544 (C001-TC-113, split from C001-TS-07540
      and C001-TS-07541 for C001-REQ-0774, critic CR-78) and the scenarios whose rows run in its
      test cases: C001-TS-0711 and C001-TS-0712 (Q-bypassunresolved-01; C001-TC-110, C001-TC-112),
      C001-TS-0732 (critic CR-83; C001-TC-109), C001-TS-0747 (D-037, critic CR-82; C001-TC-112),
      C001-TS-07511 and C001-TS-07512 (critic CR-90; C001-TC-112), 29 scenarios in all;
      `implements` adds C001-REQ-0774 (the TR-06 finding), C001-REQ-0723 (`never_matches`, critic
      CR-83) and C001-REQ-0749 (the exact rules of D-027 and the `>&WORD` rule of D-037 in the
      suggestion); `satisfies_ac` adds C001-AC-0774.1, C001-AC-0723.1 and C001-AC-0749.1, and
      C001-AC-0706.1 (the `bypassPermissions` rows of C001-TS-0711 and C001-TS-0712; plan
      re-review, critic CR-40). The
      "Scenarios" bullet and "Done when" name these, the D-037 test-first module check of
      C001-TC-112, rows 16 and 17 of C001-TS-07520 on a 2 MiB stack in a debug build (critic
      CR-80), and that every file below `<T>` in C001-TC-113 carries the per-test prefix `<U>`
      (critic report, check 3).
    - C001-T-135 (Q-readonlypaths-01): owns C001-TC-114 to C001-TC-116 and extends
      C001-TC-039; `verified_by` C001-TS-07521, C001-TS-07528 to C001-TS-07533, C001-TS-07536 and
      C001-TS-0756 (its two D-034 rows; 8 new scenarios); `implements` C001-REQ-0730, C001-REQ-0734,
      C001-REQ-0735, C001-REQ-0736, C001-REQ-0738, C001-REQ-0740, C001-REQ-0742 and C001-REQ-0749
      (plan re-review, critic CR-40: C001-REQ-0736 and C001-REQ-0749 added). Targets add the test files of
      those test cases and the two rows in `crates/oxigent-core/tests/working_dirs.rs`
      (C001-TS-0756). Re-review: no list changes; rows 10 to 12 of C001-TS-07532 (a `.git`
      directory without `HEAD`, critic CR-84; repository includes, critic CR-86) and the
      `core.worktree` and `HEAD` content of C001-TS-07533 (critic CR-85) are data of C001-TC-115.
    - Edges: C001-T-134 and C001-T-135 depend on C001-T-133, because row 3 of C001-TS-07530, every
      row of C001-TS-07541 and C001-TS-07544, and the rows of C001-TS-07511 that C001-TC-112 runs
      expect the Read or Edit rule of a redirection target (D-012; §8 table, row C001-T-133). The
      order between C001-T-134 and C001-T-135 follows their shared code (C001-IF-011 §11 "Shared
      code"); in the scenario texts, no scenario of one task needs a defect fix of the other.
    - Both tasks write their tests first (C001-IF-011 §11) and come before C001-M-06; the C001-M-05
      exit row of §8, `10-strategy.md` §3 and the C001-M-05 gate of `handoff.md` name C001-TC-109 to
      C001-TC-116 and the C001-T-135 extension of C001-TC-039.
    - Plan re-review (critic CR-36 to CR-43, 2026-12-04): step 1 of C001-T-134 adds checks (f) and
      (g) of C001-TC-113 (session-query output format and `/cygdrive`, `gitbash_`, `win-gb`, before
      the fix; CR-36), runs each nesting kind and form of C001-TC-110 in its own process (CR-38)
      and names the bash and zsh of each leg in C001-TC-111, recording instead of asserting a §5
      form that does not run its substitution until the D-023 record decides it (CR-37; the two
      `unset` forms, which D-039 decided, follow item 73 instead); "Done
      when" of C001-T-134 and C001-T-135 and the C001-M-05 exit row of §8 name the records that
      the task reports hold (CR-43): for C001-T-134 the D-023 and D-031 runs, the D-037 test-first
      check (C001-TC-112) and checks (f) and (g); for C001-T-135 the test-first run of
      C001-TS-07533 (C001-TC-115).
73. The D-038 to D-041 revision of 2026-12-05 (10-spec `questions-log.md` Round 39; §12). Only
    C001-T-134 changes:
    - `verified_by` adds C001-TS-07545 (C001-TC-113; 30 scenarios in all); the "Scenarios" bullet,
      the `bash_shell_paths.rs` target and "Done when" name it.
    - The `gitbash-recorder` target adds the mode that answers the session query with the fixed
      output of a row of C001-TS-07545 and runs the real Git Bash for every other start; rows 6
      (a skipped `none` line) and 7 (`~/x` with no `HOME` after an ambiguous line) use the same
      mode with their own mount-line files (critic CR-98).
    - Check (f) of C001-TC-113 asserts only what C001-IF-011 §8 item 3 requires: the record kinds
      and their order; for each mount line with at least six fields, its last four fields (type,
      options, two numbers); no line that more than one split fits; an entry for `/`; a space
      inside a field written raw or as `\040`. It prints, without asserting, the `/` line and the
      `/tmp` line with its options under `TMP` and `TEMP` set to `<T>/<U> t`, for the task report
      (critic CR-46). Check (g) asserts the `/cygdrive` outcome that step 1 found (D-038). The
      session-query parser gets its module-level test on fixed texts (Q-mountparse-01).
    - The `shell_confirm_` group of C001-TC-111 runs `unset 'a[$(…)]'` and
      `a=(1); unset 'a[$(…)]'` (D-039, C001-IF-011 §4.2 item 3): on `win-gb` it asserts that the
      array form creates the marker in Git Bash (bash 5.2.26); the bare form is recorded with the
      shell's `--version` line on every leg, never asserted. D-039 decided both forms, so neither
      waits for the D-023 record (critic CR-45).
    - Rows 18 and 19 of C001-TS-07520 (D-040) are data of C001-TC-110, whose debug and release
      runs print the D-040 analysis time that the C001-M-05 exit of §8 names (critic CR-48); rows 2 and 3 of
      C001-TS-07518 (D-041) of C001-TC-109, and their `#[ignore = "D-041"]` is removed.
74. The D-042 revision of 2026-12-05 (20-plan `questions-log.md` Rounds 8 and 10; §4.6 rows
    C001-TC-080 and C001-TC-081, §5 row `@windows-no-gitbash`, §8 row C001-T-079 and the C001-M-06
    exit):
    - C001-T-079: `verified_by` drops C001-TS-1203, C001-TS-1205, C001-TS-1208, C001-TS-1209,
      C001-TS-1210, C001-TS-1211 and C001-TS-1292 and keeps C001-TS-1306 for its tool-result step
      (C001-TC-081). The intent's size line counts 17 entries. Its C001-TS-1306 test takes the
      `nogitbash_` prefix (`#[cfg(windows)]` kept), a test-only change before the task is reported
      done, so that `win-nogb` runs it (critic CR-50). The report records that C001-TS-1322 and
      C001-TS-1323 observe the "test connector records …" steps through the forwarding test proxy's
      request count (Q-connectorrecords-01, data of C001-TC-080).
    - C001-T-081: `verified_by` adds C001-TS-1203, C001-TS-1209 and C001-TS-1210 (17 entries, still
      L; Q-clidenials-01, critic CR-49); Targets add a row that modifies
      `crates/oxigent-it/tests/cli_single_turn.rs` (created by C001-T-079) as its extension of
      C001-TC-080: C001-TS-1203, and the tests of C001-TS-1209 and C001-TS-1210 written by C001-T-079
      with `--output-format json` and the `permission_denials` checks of the C001-TC-080 data;
      Verification adds `cargo test -p oxigent-it --test cli_single_turn`.
    - C001-T-084: `verified_by` adds C001-TS-1205 and C001-TS-1208, run under the `pty` harness;
      Targets and Verification as for C001-T-081.
    - C001-T-087: `verified_by` adds C001-TS-1211 and C001-TS-1292 as its extension of
      C001-TC-080, and C001-TS-1306 (its start-up warning step) as its extension of C001-TC-081;
      Targets as for C001-T-081, the C001-TS-1306 step in the `nogitbash_` group
      (`#[cfg(windows)]`, run in `win-nogb`, §5); Verification as for C001-T-081. Nothing of its
      standard-error sink moves to C001-T-079.
    - No new edge (§8). The C001-M-06 exit counts C001-TC-080 only with C001-T-081, C001-T-084 and
      C001-T-087 done, and C001-TC-081 only with C001-T-087 done.
75. The D-043 revision of 2026-12-05 (20-plan `questions-log.md` Round 11, Q-t081placement-01;
    Round 12, Q-ts1215exit-01 and Q-t087size-02; §4.6 row C001-TC-083, §6 row C001-NFR-011, §8
    row C001-T-081 and the C001-M-06 exit):
    - C001-T-081: `verified_by` drops C001-TS-1216 and C001-TS-1224 and keeps C001-TS-1215 and
      C001-TS-1223 for their standard-output steps (15 entries, still L); the intent's size line and
      the `cli_json.rs` target say so; "Done when" counts C001-TS-1215 and C001-TS-1223 for those
      steps only. With these moves the task is accepted as built (Q-t081placement-01).
    - C001-T-084: `depends_on` adds C001-T-081 (new edge, §8); `verified_by` adds C001-TS-1216;
      Targets add a row that modifies `crates/oxigent-it/tests/cli_json.rs` (created by
      C001-T-081) as its extension of C001-TC-083, run under the `pty` harness, every record
      validated; Verification adds `cargo test -p oxigent-it --test cli_json`.
    - C001-T-085: `verified_by` adds C001-TS-1224; Targets and Verification as for C001-T-084; the
      `json` format reaches it through C001-T-084, so no edge of its own.
    - C001-T-087: `verified_by` adds C001-TS-1215 and C001-TS-1223, for the standard-error steps of
      both and the failed-run exit status `<F>` of C001-TS-1215 (the exit-code mapping of this
      task, as C001-TS-1292 under D-042; Q-ts1215exit-01), added to the tests that C001-T-081
      wrote; Targets and Verification as for C001-T-084. Its count rises from 26 to 28 entries;
      it stays one L task (Q-t087size-01 at 26, Q-t087size-02 at 28).
    - C001-T-088: Targets add a row that modifies `crates/oxigent-it/tests/cli_json.rs` (created
      by C001-T-081) as its extension of C001-TC-083: the interrupted-turn run of the C001-NFR-011
      method, a one-shot run with the output-format flag JSON-lines interrupted with Ctrl+C while
      the model response streams (the setup of C001-TS-1290), every record validated against
      C001-IF-006, under the `pty` harness (ConPTY mode with the Ctrl+C preflight of C001-T-077
      on Windows); no scenario, so `verified_by` is unchanged; the DoD line names C001-DOD-026;
      Verification adds `cargo test -p oxigent-it --test cli_json`. No new edge: C001-T-081 is in
      its `depends_on`.
    - C001-DOD-026 completes only with C001-T-081, C001-T-084 (C001-TS-1216, the line-based run of
      the method) and C001-T-088 (the interrupted run) done.
    - The C001-M-06 exit counts C001-TC-083 only with C001-T-084, C001-T-085, C001-T-087 and
      C001-T-088 done.
76. The D-044 follow-ups of the spec approved at G2 (10-spec `questions-log.md` Rounds 40 and 41,
    Q-ts1331windows-01, Q-restorewindows-01, Q-ctrlwindowsmeasure-01; §4.6 rows C001-TC-084 and
    C001-TC-085, §5 row `@unix` and the paragraph on the Windows unit checks, the C001-M-06 exit).
    In every task below, "Done when" states that the `@unix` scenarios pass on Linux and macOS
    only (C001-DOD-012), and the task names C001-DOD-037 beside C001-DOD-012 where it runs a part
    of check (5):
    - C001-T-083: C001-TS-1331 runs on `unix` only; the unit tests add check (4) and the write
      before exit with status 0 of check (5), `#[cfg(windows)]`, with the terminal check of
      standard error injectable beside the console-mode query and standard error redirected to a
      capture (step 6 and the `terminal` target name the new seam); before the task is reported
      done, its report records the Windows probe of the C001-TC-084 note (Q-ctrlwindowsmeasure-01;
      Q-ctrlmeasureprobe-01, 20-plan questions-log Round 12: the C001-TS-1321 setup on the binary
      as built, with a usage error writing escaped text to a terminal standard error). With these
      changes D-044 no longer blocks it.
    - C001-T-084: C001-TS-1329 runs on `unix` only; adds the part of check (5) at each return to
      the input prompt, with the "Plain." control run.
    - C001-T-106: C001-TS-1326, C001-TS-1327 and C001-TS-1333 run on `unix` only; adds the part
      of check (5) before an approval prompt, with and without the ERR-CLI-009 notice, with the
      control run.
    - C001-T-086: C001-TS-1328 runs on `unix` only; adds the part of check (5) before a trust
      prompt, with and without the notice, with the control run.
    - C001-T-087: becomes an extending task of C001-TC-085 (`crates/oxigent-cli`, no scenario):
      the part of check (5) before exit with `<F>`, with the control run.
    - C001-T-088: C001-TS-1330 runs on `unix` only; adds the parts of check (5) before exit with
      130 and with 143, with the control run.
    - No new edge (§8). The C001-M-06 exit counts C001-TC-085 only with C001-T-084, C001-T-086,
      C001-T-087, C001-T-088 and C001-T-106 done.
77. The D-045 follow-ups of the spec approved at G2 (cabdf92; 10-spec `questions-log.md` Round 42,
    Q-ctrlwindows-01; the "Downstream (20-plan)" list of the D-045 re-review in
    `10-spec/90-critic-report.md`; §4.6 rows C001-TC-084 and C001-TC-085, §5 row `@unix` and the
    paragraph on the Windows unit checks, the C001-M-06 exit). The four scenarios C001-TS-1301,
    C001-TS-1302, C001-TS-1320 and C001-TS-1321 are `@unix`; the Windows escaping check of the
    note under C001-TS-1321 covers C001-REQ-1242 on Windows; check (5) adds exit status 3. Each
    task below that writes a part names C001-DOD-037 beside C001-DOD-012, and its "Done when"
    states that its `@unix` scenarios pass on Linux and macOS only (C001-DOD-012). The parts are
    `#[cfg(windows)]` unit tests beside the code of their writer, names prefixed `win_escape_`
    (Verification: `cargo test -p oxigent-cli win_escape_` on Windows), with the setup and the
    answer source of the C001-TC-084 row (writer capture, terminal check of standard error
    injected, an injected reader or a reader at end of input, never the console):
    - C001-T-106: C001-TS-1301 and C001-TS-1302 run under `#[cfg(unix)]` on Linux and macOS only.
      The C001-TS-1301 test removes each U+000D directly followed by U+000A from the bytes read
      for the prompt before its "no raw `<char>`" step, output processing staying on (critic
      CR-108; the C001-TC-084 data); the task file names this means in its intent or step outline
      and in its `cli_escape.rs` target. It adds the Windows escaping check for each C001-TS-1301
      row, for the C001-TS-1302 tool name and for the C001-TS-1318 update line, through the
      permission handler of C001-T-085 (a target row in `crates/oxigent-cli/src/prompts/permission.rs`).
      The ConPTY probe bullet and precondition record that the probe ran and that its part (b)
      raised D-045, answered by this revision. C001-TS-1318 stays in C001-TC-087 (C001-T-085);
      only its Windows escaping part runs here.
    - C001-T-087: C001-TS-1320 and C001-TS-1321 run under `#[cfg(unix)]` on Linux and macOS only.
      It adds the Windows escaping check for the C001-TS-1320 key name in the ERR-DIAG-001
      `warning:` line and the C001-TS-1321 API error message in the error report, through its
      diagnostics sink (a target row in `crates/oxigent-cli/src/diagnostics.rs`), and the status-3
      part of check (5) beside the `<F>` part in its `exit.rs` unit test, with the "Plain."
      control run. The ConPTY probe bullet and precondition are updated as for C001-T-106. Its
      `verified_by` count stays 28; the planner judges whether Q-t087size-02 ("28 entries plus
      one Windows unit check") still covers the added unit tests.
    - C001-T-086: C001-TS-1303 stays `@unix` as before. It adds the Windows escaping check for the
      C001-TS-1303 folder path through its trust handler (a target row in
      `crates/oxigent-cli/src/prompts/trust.rs`).
    - C001-T-082 (done; text only): the verification split states that C001-TS-1301,
      C001-TS-1302, C001-TS-1320 and C001-TS-1321 in `cli_escape.rs` are `#[cfg(unix)]`, like
      C001-TS-1303, and that the Windows escaping check is written by C001-T-106, C001-T-086 and
      C001-T-087.
    - No task's closure lacks its writer: C001-T-106 reaches the permission handler and the
      update line through C001-T-085; C001-T-086 builds the trust handler; C001-T-087 builds the
      diagnostics sink, the error report and the exit-code mapping with status 3; each reaches
      C001-T-082 and C001-T-083 (the seam of the terminal check of standard error). No new edge
      (§8).
    - The C001-M-06 exit counts C001-TC-084 only with C001-T-086, C001-T-087 and C001-T-106 done,
      and C001-DOD-037 completes only with C001-T-083, C001-T-084, C001-T-086, C001-T-087,
      C001-T-088 and C001-T-106 done.
78. The D-046 revision of 2026-12-05 (placement sweep of the critic, CR-59 to CR-67 in
    `90-critic-report.md`; 20-plan `questions-log.md` Rounds 13 to 15; D-047 and D-048, 10-spec
    `questions-log.md` Round 43; §4.6 rows C001-TC-079 to C001-TC-090, §4.7 rows, §5, §6 row
    C001-NFR-006, §8 Needs rule, the C001-T-084 row, the edges paragraph and the C001-M-06 exit;
    the part-level Needs rule and its re-check of critic CR-69 to CR-71).
    The planner applies the task-file side in the same revision:
    - C001-T-084: `verified_by` drops C001-TS-1310, C001-TS-1314 and C001-TS-1324 (14 entries);
      the `cli_conversation.rs` target names the scenarios that stay. Needs check (a) of §8:
      C001-REQ-1232 was added to its `implements`, beside C001-T-087, for the ERR-CLI-006 report
      it built (Q-errreport084-01). C001-T-084 stays open until its step 3, the queue hook and the
      prompt-answer bypass, is built in `input.rs` and `conversation.rs` with module-level tests
      (Q-t084step3-01, critic CR-68).
    - C001-T-085: `verified_by` adds C001-TS-1314 for its approval rows `y` and `a` only (a
      "rows only" note, as C001-TS-1306 in C001-T-087); a target row modifies `cli_conversation.rs`
      (created by C001-T-084); step 1 builds the one prompt preamble of the C001-TC-085 data (CR-64),
      and `implements` adds C001-REQ-1244 for its notice (the part "notice" of §8); C001-TS-1236
      observes connections through the local recording server of the C001-TC-087 data.
    - C001-T-106: `verified_by` adds C001-TS-1310 and C001-TS-1324, and C001-TS-1294 for the re-run
      of its "no approval prompt is shown" step only (CR-67), with the control run of that re-run
      with the allow rule removed (C001-TC-086 data, critic CR-72); a target row modifies
      `cli_conversation.rs`; its tests read the notice of the C001-T-085 preamble (step 6
      unchanged, CR-64).
    - C001-T-086: `depends_on` adds C001-T-087 (§8 edges paragraph); `verified_by` adds
      C001-TS-1314 for its trust row `n` only; the trust handler reuses the C001-T-085 preamble;
      C001-TS-1249 observes connections through the local recording server of the C001-TC-088
      data; C001-TS-0823 saves local updates only (D-048).
    - C001-T-087: records that it reuses the ERR-CLI-006 report of C001-T-084 for single-turn runs
      (Q-errreport084-01), and that it keeps C001-REQ-1232 for the parts it builds, the warning
      sink and the single-turn report (steps 2 and 3; the parts of §8).
    - C001-T-088: C001-TS-1289 expects status 130 (D-047); no edge. Needs check (b) of §8:
      C001-REQ-1230 was added to the `implements` of C001-T-079, which builds the status 0 of a
      single-turn run (record correction). C001-TS-1280, C001-TS-1289 and C001-TS-1291 approve the
      sleeper command through `--permission-mode bypassPermissions` with
      `--allow-bypass-permissions` (spec CR-116; C001-TC-090 data), and the `cli_signals.rs` target
      names that route (critic CR-71).
    - C001-T-092: the CLI variant of step 2 counts the connections that the local recording server
      accepts (C001-TC-094 data, Q-connectorrecords-02).
    - The C001-M-06 exit counts C001-TC-086 only with C001-T-084, C001-T-085, C001-T-086 and
      C001-T-106 done.
79. The scenario-sweep revision of 2026-12-06 (`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md`,
    plan-owned rows and the plan parts of spec-owned rows; the 10-spec revision approved at G2,
    065fd8e, 10-spec `questions-log.md` Rounds 45 and 46, spec critic CR-120 to CR-126). Test-plan
    side: §2 (`helpers`, `oracle-repo`, `eval-repos`, `pty` rows and the CLI harness rules), §4.1
    rows C001-TC-001 and C001-TC-003, §4.6 rows C001-TC-079 and C001-TC-087 to C001-TC-089, §4.7
    rows C001-TC-091 to C001-TC-101, §5 `@unix` row, §6 rows C001-NFR-001 to C001-NFR-003,
    C001-NFR-006, C001-NFR-009, C001-NFR-010, C001-NFR-012 and C001-NFR-016, §7 (`coverage`,
    `coverage-doctests`, `nfr` and the note), §9 (rules of the completion checks; ev04 to ev06,
    ev08, ev13, ev14, ev17, ev19). The revision adds no scenario and no test case; §1 still counts
    1012 scenarios, all mapped. The task-file side, which the planner applies in the same revision:
    - Scenario drops, each scenario still run by the test case named: C001-T-089 `verified_by`
      drops C001-TS-1001 (C001-TC-075, C001-T-074) and C001-TS-03032 (C001-TC-020, C001-T-113),
      SW-B-01; C001-T-090 drops C001-TS-01071 and C001-TS-01077 (C001-TC-028, C001-T-030) and
      keeps C001-TS-0534 for its interrupt and cancel rows only (C001-TC-048 runs every row),
      SW-B-03; C001-T-091 drops C001-TS-02001 and C001-TS-02003 (C001-TC-011, C001-T-115) and
      C001-TS-02014 (C001-TC-049, C001-T-050), SW-B-07; C001-T-092 drops C001-TS-0664
      (C001-TC-108, C001-T-064), SW-B-08; C001-T-093 drops C001-TS-0911 from C001-TC-096 and keeps
      it for C001-TC-095 (also run in C001-TC-068), SW-B-13. C001-T-089 and C001-T-091 then list
      no scenario, so their `verified_by` add C001-TC-091 and C001-TC-093 (TR-07). The rows of
      C001-TC-091 and C001-TC-093 still name their former scenarios and say that they run no
      scenario step, as C001-TC-100 does: a test-case row defines its ID only with a scenario in
      its TS column (lint TR-12), and both cases give evidence for the requirements of those
      scenarios. The rows of C001-TC-092, C001-TC-094 and C001-TC-096 drop the IDs.
    - C001-T-090: the `#[ignore = "nfr"]` 50-run loop with `--ignored` in both `nfr` steps, the
      smoke run in `test`, and the tree-exit check with the decision rule of the C001-TC-092 data
      (SW-B-04, SW-B-05).
    - C001-T-091: the slow canary helper that answers after 11 s (SW-B-06).
    - C001-T-092: connections to the proxy address expected, proxied requests counted by target
      host (SW-B-09).
    - C001-T-093: a Target for `-- --ignored` and a "Done when" check of 200 kills per platform
      (SW-B-10).
    - C001-T-094: the child-process shell-path row and `ProptestConfig::with_cases(10_000)`
      (SW-B-16, SW-B-17).
    - C001-T-095: the pinned toolchain of the compile-fail tests (SW-B-20); `--release-type minor`
      and the visible probe variants (SW-B-18); the recording helpers of the C001-TC-003 data
      (SW-B-21, spec CR-120); the nightly `coverage-doctests` job (SW-B-23); the dated release-record
      entries of C001-NFR-010 (SW-B-22, spec CR-121, CR-124).
    - C001-T-137, the planner's new C001-M-06 task (plan critic CR-74, Q-sweepcli-01, 20-plan
      questions-log Round 18): builds the CLI harness rules of §2 in `crates/oxigent-it/src/cli/`
      (one script per run, default "OK" answer, canonical `<home>`; spec CR-122, SW-A-01, SW-A-08)
      and brings the done tests of the CAP-12 scenarios revised at G2 up to date, as an extending
      task of C001-TC-079 and C001-TC-087 to C001-TC-089 with no scenario of its own; C001-T-085,
      C001-T-086, C001-T-087 and C001-T-106 keep their reports. C001-T-086 also C001-TS-1246 as
      `@unix` (SW-A-06).
    - C001-T-096, C001-T-107 and C001-T-108: the precondition check, the retry limit and the
      outcome "precondition not reached" (SW-C-04); the `rg` command line and version of the Grep
      golden run (SW-C-11).
    - C001-T-097, C001-T-109 and C001-T-110: the check arguments, the compaction sizing, the
      normalisation and its proof, the git bundles and the ev06 scope of §9 (SW-C-12 to SW-C-16).
    - C001-T-111: the share of C001-NFR-016 as §6 states it (SW-C-01).
    - C001-T-136, the planner's new task of this revision: a regression extension of C001-TC-045
      (no scenario; §4.3 Task column), in C001-M-06.
    - C001-T-097 and C001-T-098: C001-TC-100 and C001-TC-101 run no scenario step (SW-C-20); the
      scenarios named in their rows run in the test cases the rows name, and no `verified_by`
      changes.
    - Fixes after the plan critic of this revision (CR-74 to CR-82, critic note 4; D-050,
      Q-d050-01; 20-plan questions-log Round 18). Test-plan side: §2 CLI harness rules, `pty` and
      `kill-child` rows (the test binary of `nfr008_kill.rs` re-run in child mode, no bin target;
      CR-82); §4.1 C001-TC-001 (the pinned compile-fail comparison in the `msrv` job on the
      declared toolchain, a skip notice elsewhere, `.stderr` regenerated when the declared version
      is raised; CR-76) and C001-TC-003 (helpers of `crates/oxigent-core/tests/common/settings.rs`;
      CR-82); §4.6 C001-TC-079 and C001-TC-087 to C001-TC-089 (C001-T-137; CR-74), C001-TC-084 and
      C001-TC-085 (C001-TS-1302 and C001-TS-1328 as `cfg(unix)` unit tests `handler_ts_1302` in
      `crates/oxigent-cli/src/prompts/permission.rs` and `handler_ts_1328` in
      `crates/oxigent-cli/src/prompts/trust.rs`, a writer capture in place of the pseudo-terminal,
      because `oxigent-cli` has no library target; D-050 "Accept as built"), §5 note; §4.7
      C001-TC-092 and §6 row C001-NFR-002 (Windows `tasklist` polls of C001-T-090, no
      `OpenProcess`, the repeat-once decision rule and the debug smoke run without threshold;
      CR-75), C001-TC-097 (`SHELL` removed, as C001-T-094 words it; note 4), C001-TC-098 Executor
      (`coverage-doctests`; CR-80); §7 `msrv` row; §8 C001-M-06 exit (C001-TC-079 and C001-TC-087 to
      C001-TC-089 count only with C001-T-137 done). §9 already requires 3 solved variants and 1 wrong
      answer per check, and git bundles for ev08 and ev19 (CR-79); unchanged. No scenario and no
      test case is added; §1 still counts 1012 scenarios, all mapped. Task-file side (the
      planner): C001-T-137 created; C001-T-086 and C001-T-106 name their handler unit tests; the
      C001-T-090, C001-T-094 and C001-T-095 wording above.
80. The D-051 revision of 2026-12-06 (20-plan `questions-log.md` Round 19, Q-d051-01 "Skip
    real_api_"). Test-plan side: §1 (real-API smoke run), §5 `@slow` row and the "Ignored test
    sets" note with the `real_api_` naming rule, §7 `slow-tests` and `api-smoke` rows and the note,
    §8 pre-tag sentence. No scenario and no test case is added: C001-T-138 changes a CI command
    only, like C001-T-102, and owns no test case; §1 still counts 1012 scenarios, all mapped.
    Task-file side (the planner): C001-T-138 created in C001-M-06, with the `slow-tests` command
    of §7 in its Targets and a green `slow-tests` run without `ANTHROPIC_API_KEY` in "Done when".
81. The `nfr_loop` rule of 2026-12-06 (20-plan `questions-log.md` Round 20, Q-slownfr-01 "Second
    rule nfr_loop"). Test-plan side: §5 `@slow` row and the "Ignored test sets" note (the
    `#[ignore = "nfr"]` bullet and the naming rule `nfr_loop`), §7 `slow-tests` row and the note,
    §8 pre-tag sentence. No scenario and no test case is added; §1 still counts 1012 scenarios,
    all mapped. Task-file side (the planner): C001-T-138 with `--skip nfr_loop` in its `slow-tests`
    command, the rename of the C001-TS-0906 loop test in `resume.rs` and the matching `nfr` step
    filter in `ci.yml` in its Targets; C001-T-090 and C001-T-093 name their loop tests under the
    rule.
82. The critique of the D-051 revision (2026-12-06, `90-critic-report.md` CR-85, CR-88, CR-83).
    CR-85: C001-TC-064 runs in `scheduled` on `OS3`, and the §7 `slow-tests` row runs C001-TC-051
    and C001-TC-064 on all three platforms, as C001-DOD-006 and C001-T-063 require and the test
    as built does (no platform gate); the former "on `linux`" was a plan error. CR-88: the
    C001-TC-064 location is `crates/oxigent-tools/tests/web_fetch_fetch.rs`, the C001-TC-070
    location `crates/oxigent-it/tests/resume.rs` (§4 row and §12 table); C001-TC-051, C001-TC-064
    and the §5 `@slow` row give the ignore reason as built, `#[ignore = "@slow: the scheduled job
    runs it"]`, and name the three `@slow` test functions. CR-83: every `slow-tests` command in
    this plan (§5 `@slow` row, §7 row and note) reads
    `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop`; §8
    refers to the §7 command. No scenario and no test case is added; §1 still counts 1012
    scenarios, all mapped. Task-file side (the planner): the C001-T-138 comment target for
    `scheduled.yml` drops the "Linux-only" sentence (CR-85 fix 2). CR-85 also adds
    `--no-fail-fast` to that command, in C001-T-138 and in each place of this plan above, so that a
    failing test binary does not stop the run before the other binaries' `@slow` tests run.
83. The CLI session additions of 2026-12-06 (10-spec `questions-log.md` Rounds 48 to 51:
    Q-sessionhelpers-01, Q-clilist-01, Q-clireplay-01, Q-clireplay-02, Q-cliexitid-01,
    Q-clilistjson-01, Q-cliexitid-02; G3 Revise of 2026-12-06 in `change.md`). Test-plan side: §1
    (1085 scenarios, 1068 in the default CI; 96 integration and 16 e2e test cases; C001-TS-0974 in
    the unit row), §2 (`mock-api`, `schemas` and `pty` rows, the new `session-files` row), §4.6
    C001-TC-083 (C001-DOD-026 also needs C001-TC-121), §4.8 (C001-TC-117 to C001-TC-122), §5
    (`@unit`, `@unix`, outline blocks, the Windows coverage of C001-TS-1338, C001-TS-1374 and
    C001-TS-1380), §6 C001-NFR-011, §8 (the range of test cases, the Needs rule, the C001-M-07
    exit), §12. Task-file side (the planner), for the new tasks expected to be numbered after C001-T-138:
    - The SDK task: `implements` C001-REQ-0931 to C001-REQ-0944; `verified_by` C001-TC-117,
      C001-TC-118 and C001-TC-119 with the scenario IDs of their rows (C001-TS-0949 to
      C001-TS-0976); Targets the three test files of those rows, the `session-files` helpers in
      `crates/oxigent-it/src/`, and the module-level test of C001-TS-0974 beside the
      storage-directory resolution of the reading functions; DoD C001-DOD-009.
    - The CLI task or tasks: `implements` C001-REQ-1254 to C001-REQ-1270, and C001-REQ-1208,
      C001-REQ-1209, C001-REQ-1235, C001-REQ-1236 and C001-REQ-1242 where their scenarios run;
      `verified_by` C001-TC-120, C001-TC-121 and C001-TC-122 with the scenario IDs of their rows
      (C001-TS-1336 to C001-TS-1380); `depends_on` the SDK task; Targets the three test files, the
      resume-display seam and its `capture_` tests, the session-listing seam and
      `listing_ts_1371`, the `win_restore_` tests of the session line, the copy of
      `cli-session-list.schema.json` into `schemas/v1/` with its registration in the C001-T-008
      harness, the `pty` extensions (200 columns, the two mixed modes and their preflight) and the
      `mock-api` hold step when the script DSL has none; DoD C001-DOD-012, C001-DOD-026,
      C001-DOD-038. With two CLI tasks the split follows the test cases. The task that owns
      C001-TC-122 has the session-list task in its closure for row 5 of C001-TS-1377, or lists
      C001-REQ-1258 itself (the Needs of C001-TC-122).
    - Preflight of the mixed modes: before the scenarios that use them count, a harness self-test
      reports per platform whether the child sees standard input as a terminal and standard error
      as no terminal, and the reverse for row 4 of C001-TS-1354. If the ConPTY mode cannot give a
      mode on Windows, the CLI task raises a defect on the scenarios concerned before it is
      reported done, as C001-T-083 did with its probe.
    - Regression of done CLI tests: a line-based conversation whose session has a transcript now
      ends with the session line, and a continued or resumed session at a terminal in the `text`
      format shows the resume display. Done tests of C001-TC-079 to C001-TC-090 that check an empty
      standard error, read its last line or resume at a terminal can meet these new lines. The CLI
      task runs the whole CLI suite on `OS3` and brings such tests up to date as test-only changes,
      each named in its report, as C001-T-137 did.
    - Reconciliation: done by the revision of item 86; the Task column of C001-TC-117 to
      C001-TC-122 names C001-T-140 to C001-T-144.
84. D-053 (20-plan `questions-log.md` Round 21, Q-d053-01 "Extend C001-T-093"). Test-plan side:
    §4.7 C001-TC-095 (the Bash tool's spill file in the mode walk, the test-first evidence, and why
    C001-TS-0911 missed it), §6 C001-NFR-007, §8 C001-M-07 exit. No scenario and no test case is
    added. Task-file side (the planner): C001-T-093 Targets add `crates/oxigent-tools/src/bash/output.rs`
    (`bounded()` writes the spill file through the owner-only spill writer instead of
    `std::fs::write`), and the `nfr007_modes.rs` target names the Bash spill file; "Done when"
    gains the Bash spill file at 0600 under umask 0022; `verified_by` is unchanged; the blocked
    status is lifted when the change is applied.
85. D-052 (20-plan `questions-log.md` Round 21, Q-d052-01 "Investigation task"). Test-plan side:
    §2 `pty` row (the hang diagnostics), §7 `test` row and the D-052 note, §8 C001-M-07 exit. No
    scenario and no test case is added (§7 note). Task-file side (the planner): a new C001-M-07
    task with the `--no-fail-fast` change of the Windows step of `test` and the hang diagnostics of
    `crates/oxigent-it/src/cli/` in its Targets, the fault finding and the fix in its step outline,
    `verified_by` C001-TC-087 and C001-TC-088, and `implements` the requirements of C001-TS-1237 and
    C001-TS-0823, as C001-T-138 lists those of its test cases.
    Superseded in part by item 89 (the §7 `test` row, the D-052 note and the §8 C001-M-07 exit).
86. Spec critic CR-127 to CR-131, CR-136, CR-137 and CR-139 (10-spec `questions-log.md` Round 52:
    Q-cliexitid-03 "Follow exactly", Q-d054-02 "Gateway drops thinking"). Test-plan side: §1 (1089
    scenarios, 1072 in the default CI; no new test case), §4.8 (owners C001-T-140 to C001-T-144;
    C001-TC-119 with C001-TS-0977, C001-TC-121 with C001-TS-1382, C001-TC-122 with C001-TS-1381 and
    C001-TS-1383; the CR-128 split of C001-TC-120; the file mode in the tree snapshots; the planner's
    note on the `capture_` project directory confirmed), §5 (`@unix`, `@linux`, the Windows coverage
    of the resume display), §8 (C001-M-07 exit), §12. Task-file side (the planner):
    - C001-T-141: `verified_by` adds C001-TS-0977; Targets name the Linux-only inotify
      dev-dependency of `oxigent-it` and the file mode in the `session-files` snapshot.
    - C001-T-142: `verified_by` adds C001-TS-1382; C001-TS-1380 checks the whole line (CR-137).
    - C001-T-143: C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350 run on Linux and macOS
      only; C001-TS-1351 is an outline of nine `capture_` rows; "Windows" and "Done when" follow.
    - C001-T-144: `verified_by` adds C001-TS-1381 and C001-TS-1383; the bullet "Condition kept
      simple" and the conversation-state target follow C001-IF-004 "Session line" as revised for
      Q-cliexitid-03 (a new session gets the line only when `recent_exchanges(&options, &id, 0)`
      succeeds, checked after the close or cancel); Targets add the session trait seam and the
      `conversation_end_` tests of C001-TS-1383; `depends_on` keeps C001-T-142, whose closure holds
      C001-T-140 (`recent_exchanges`).
    - C001-T-096 (or the driver task of C001-TS-01015): the gateway mode that sets max_tokens to 16
      also removes the thinking parameter on both sides, and the driver records "precondition not
      reached" when a side gets no response with stop reason `max_tokens` (CR-130).
87. Plan critic CR-92, CR-93 and CR-95 (`_critic-plan-session-section.md`, re-review of
    2026-12-07; P-01's answer to Q-d052repro-01, 20-plan `questions-log.md` Round 23). Test-plan
    side; no scenario and no test case is added, §1 counts are unchanged:
    - CR-92: §2 `pty` row and C001-TC-120 to C001-TC-122 state that both mixed modes capture
      standard output apart. C001-TC-120 runs C001-TS-1345, C001-TS-1355 and rows 1 and 2 of
      C001-TS-1354, and C001-TC-121 runs C001-TS-1337, C001-TS-1363 and C001-TS-1365, in the `pty`
      capture mode of C001-T-083; C001-TC-122 reads the records of C001-TS-1373 from the captured
      standard output of its mixed mode.
    - CR-93: the C001-TC-099 data binds the `max_tokens` precondition of C001-TS-01015 to the
      request whose last user message is the scenario's prompt, on each side; a request forwarded
      without the cap or with `thinking` is a harness failure, not "precondition not reached".
      This supersedes the last bullet of item 86.
    - CR-95: §2 `session-files` uses `File::set_modified`, records file modes on Linux and macOS
      and gives the `oxigent-cli` unit tests a writer in their test module only (C001-DOD-028).
      C001-TC-119 names the `inotify` feature of the pinned `nix` (C001-T-141). The §7 D-052 note
      and the `test-windows-no-gitbash` row give both Windows test steps `--no-fail-fast` (the
      second through `run_filtered_tests.py`) and take the child state from a non-blocking wait,
      with no process tree; this supersedes the "Windows step of `test`" wording of item 85. The §8
      C001-M-07 exit requires C001-T-139 done as its "Done when" states, with both Windows test
      steps and the not-reproduced outcome of Q-d052repro-01.
    - Task-file side (the planner): CR-92 in the Targets of C001-T-142 to C001-T-144 and the
      capture-mode run list of `handoff.md`; CR-93 in C001-T-096; the C001-T-139 Targets and
      Done-when for CR-89, CR-94 and CR-95.
    - Superseded by item 89: the not-reproduced outcome of Q-d052repro-01 in the CR-95 bullet.
88. Plan critic CR-100 (D-055 revision; 20-plan `questions-log.md` Round 24: Q-d055-01 option A,
    Q-d055evidence-01 "First all-green run"). Test-plan side; no scenario, test case, mapping or
    `verified_by` changes, §1 counts are unchanged. The §8 C001-M-07 exit names the counted-run
    commit of C001-T-139 ("Counted runs": the commit that reports C001-T-144 done, or the head
    after a reset that brought new commits of C001-T-139) instead of "its last commit", limits the
    not-reproduced outcome to no hang in the 60 loop iterations nor in any CI run of C001-T-140 to
    C001-T-144, and names the `done` evidence of C001-T-093, C001-T-094, C001-T-140 and C001-T-141
    (`handoff.md` rule "D-055 order and evidence", point 2). This supersedes the not-reproduced
    wording of item 87. §7 states neither rule and is unchanged.
    Superseded by item 89: the counted-run commit, the not-reproduced outcome and "every leg".
89. D-052 recurrence and the Windows CLI job (20-plan `questions-log.md` Round 26: Q-d052recur-01
    option 1, "No, find the cause"; Round 27: Q-d052windows-01, "Targeted: CLI tests apart";
    `handoff.md` rule "D-052 recurrence and the Windows CLI job"; C001-T-139). Test-plan side; no
    scenario, test case, mapping or `verified_by` changes, §1 counts are unchanged:
    - §7 table: the `test` row skips the `cli_*` targets of `oxigent-it` in its Windows step while
      D-052 is open; the new `test-windows-cli` row (not required); the `test-windows-no-gitbash`
      row states why it is not split.
    - §7 paragraph on later tasks: C001-T-139's job split, its temporary reproduction workflow and
      its restoring commit. §7 D-052 note: the Windows CLI job, its evidence rule and the stop rule
      of the time box.
    - §8 C001-M-07 exit: the not-reproduced outcome is removed, and the outside-cause outcome is
      named; the counted-run commit is the restoring commit of C001-T-139; "every leg" becomes
      "every blocking leg"; a green `test-windows-cli` attempt is the Windows evidence of the binary
      scenarios of C001-TC-120 to C001-TC-122 while that job exists.
    - This supersedes the §7 and §8 parts of item 85, the not-reproduced outcome in the CR-95 bullet
      of item 87, and the counted-run commit, the not-reproduced limit and "every leg" of item 88.
    - Task-file side (the planner): done in C001-T-139 and `handoff.md`.
90. Plan critic CR-103, CR-106 and CR-108 (re-review of 2026-12-07 after Rounds 25 to 28; 20-plan
    `questions-log.md` Round 29: Q-d052blocking-01, "Keep blocking, rerun counts"; Round 25:
    Q-t139early-01, "added"). Test-plan side; no scenario, test case, mapping or `verified_by`
    changes, §1 counts are unchanged:
    - CR-103: the §7 `test` and `nfr` rows and the new §7 D-052 bullet "Blocking CLI runs and
      reruns" state that the CLI runs of `nfr002_latency` (C001-TC-092) are Windows CLI runs outside
      the `cli_*` targets and stay blocking while D-052 is open; a hung attempt of a blocking leg
      (these runs, and the Linux and macOS `cli_*` targets in `test`, `msrv` and `coverage`) is
      recorded in D-052 with its run ID and hang report and rerun by hand, and the green rerun
      attempt counts as the all-green run or the `nfr` evidence, recorded as "run ID / attempt";
      the counted runs of C001-T-139 keep their own rule (a hang resets the count); `nfr008_kill`
      and `ts_0906` run even when `nfr002_latency` fails; "keeps a hang out of the blocking legs"
      holds only for the Windows `cli_*` targets. The §8 C001-M-07 exit says the same, and the
      Evidence cells of C001-TC-092 and C001-TC-096 point to the §7 note.
    - CR-106: the §7 D-052 evidence rule keeps P-01's word "added": a timeout is the running task's
      own failure when it occurs in a test the task added or when its hang report points to the
      task's own changes (harness modes, hold step); a timeout in a done test whose change is an
      assertion only stays D-052 evidence. This supersedes "adds or changes" in that rule.
    - CR-108: the §7 `test` row defines the every-target check: every target that
      `cargo test --workspace --all-targets` runs (lib, bin, integration-test, example and bench
      targets of every package), compared with what the Windows step of `test` and
      `test-windows-cli` select, and printed.
    - Task-file side (the planner): the same three points in `handoff.md`, C001-T-139, C001-T-142
      to C001-T-144 and C001-RISK-021, and the task that owns the `nfr` step conditions in its
      Targets.
    - Superseded by item 91: "the counted runs of C001-T-139 keep their own rule (a hang resets
      the count)" in the CR-103 bullet.
91. Plan critic CR-111 (C001-T-139's counted-run rule; Q-cievidence-01, "10 clean runs"). Test-plan
    side; no scenario, test case, mapping or `verified_by` changes, §1 counts are unchanged:
    - The §7 D-052 bullet "Blocking CLI runs and reruns" and the §8 C001-M-07 exit cite the
      counted-run rule of C001-T-139, "Counted runs" (also `handoff.md`, rule "D-052 recurrence and
      the Windows CLI job", point 4, and C001-RISK-021): a counted attempt is a new `ci` run on the
      counted-run commit or a re-run of all its jobs, never a re-run of failed jobs only; it counts
      when every job that runs in it is green and no CLI test reaches its harness timeout; a timeout
      in any job resets the count to 0, is D-052 evidence and sends C001-T-139 back to step 2; the
      rerun rule of Q-d052blocking-01 does not apply to counted runs.
    - §8 C001-M-07 exit: "both Windows legs green" becomes "every job green" for the 10 counted
      attempts.
    - This supersedes "a hang resets the count" in the CR-103 bullet of item 90.
    - Task-file side (the planner): C001-T-139, `handoff.md` and C001-RISK-021.
92. D-057 (10-spec `questions-log.md` Round 53: Q-winconsole-01 "All three", Q-winconsole-02 "100
    under load"; Round 54: Q-helperinterrupt-01, Q-consoletest-01; G3 Revise of 2026-12-07 in
    `change.md`). Test-plan side:
    - §1: 1098 scenarios, 1081 in the default CI; 98 integration test cases (C001-TC-123,
      C001-TC-124). §4.9 (the planner): C001-TC-123 (C001-T-145) and C001-TC-124 (C001-T-146).
    - §2: the `console-check` row. §5: C001-TS-0570 to C001-TS-0573 and C001-TS-02100 in the
      `@windows-gitbash` row, C001-TS-07546 in the CAP-07 `@windows` row, both with the `gitbash_`
      prefix and run in the blocking Windows step of `test` (C001-DOD-002, C001-DOD-005,
      C001-DOD-007).
    - §7: the step "Build the console-check helper program" of `test` (`tools/console-check/`,
      C001-ADR-014 rule 1; its command, C001-ADR-014 rule 5); the helper-program commands of
      C001-ADR-014 rule 6 in the `fmt`, `clippy` and `deny` rows, with the clippy fallback into the
      Windows build step of `test` (critic CR-119); and the D-052 note bullet "Closing count of
      D-057 and D-052": 100 counting jobs of the full Windows test step under CPU load before the
      restoring commit (Q-d057count-01, 20-plan questions-log Round 31; critic CR-116), with the
      count rule of critic CR-113, then the 10 counted attempts, as the evidence of C001-T-139.
    - §8: C001-TC-107 to C001-TC-124 in the numbered-outside list; the C001-M-07 exit with
      C001-TC-123 and C001-TC-124, the closing count and TR-08 at 1098.
    - Settled (the open points of this item): the program's location, `tools/console-check/`
      (C001-ADR-014 rule 1); its build in CI and in the test support (C001-ADR-014 rule 5); its
      `fmt`, `clippy` and `deny` coverage (C001-ADR-014 rule 6); the reader argument `list`
      (C001-T-146); the 100-job count, with its load, workflow, count rule and order before the
      restoring commit (C001-T-139, "Closing count").
    - Task-file side (the planner): C001-TC-123 and C001-TC-124 in the C001-M-07 exit of
      `10-strategy.md` §3 and the hand-off gates (item 42).
93. The 20-plan touch-up after G2 of 2026-12-09 (D-065, D-066; 20-plan questions-log Round 37:
    Q-ev09-01 "Ask for the title", Q-evcompact-01 "Deny rules + re-run"; 10-spec questions-log
    Round 57, Q-dod017obs-01). Test-plan side:
    - §9: the ev09 prompt asks for the page's title (URL, check and intent unchanged); the ev13
      settings deny Bash and Grep, the ev14 settings deny Bash and its prompt asks to read each
      module in full; the run record of the format runs and the C001-T-111 run.
    - §4.10: C001-TC-125 aligned to the approved CAP-11 acceptance: C001-TS-1138 as `cmd /D /C …`
      with the probe named by its Windows path and the command line passed with `raw_arg`;
      C001-TS-1139 compared with a block built in the same job without the seam; C001-TS-1140 an
      outline with the blank-file row; C001-TS-1141 an outline under C001-AC-1115.1 (version,
      non-zero exit, time limit); C001-TS-1142 new (a cancelled lookup runs again at the next
      session start).
    - §4.2: the C001-TC-025 note: the masked rows of C001-TS-02076 and C001-TS-02078 include the
      malformed values of `errors.md` "URLs in texts", rule 1, and fail until O1 lands under
      C001-T-018 (open).
    - §1: 1103 scenarios, 1086 in the default CI; 99 integration test cases (C001-TC-125). §8:
      C001-TC-107 to C001-TC-125 in the numbered-outside list; the C001-M-07 exit with
      C001-TC-125 and TR-08 at 1103.
    - Task-file side (the planner): C001-TC-125 in the C001-M-07 exit of `10-strategy.md` §3 and
      the hand-off gates (item 42); the C001-T-072 D-066 follow-up names C001-TS-1138 to
      C001-TS-1142.

Every other test location and CI job this plan names is in the Targets of the task in the Task
column of §4 or in the note under §7.

## 12. Scenarios added or adjusted by the hand-off revision
The 10-spec revision of 2026-12-02 records the defects D-002 to D-011 of
`docs/handoffs/chg-001-spec-revision-handoff.md`, the 10-spec `questions-log.md` Rounds 17 to
24 and the critic findings CR-43, CR-46, CR-50, CR-51 and CR-55 of `10-spec/90-critic-report.md`.
It adds 20 scenarios and adjusts 13; the coverage of §1 counts them. Each is in the test case
of the last column (§4), run by the task named there; §11 items 64 to 69 list what the task files
need. Item 64 needs no change; items 65 to 70 are marked "(Applied.)" once they are in the task
files.

The D-014 / D-015 revision of 2026-12-02 (10-spec `questions-log.md` Rounds 25 and 26, critic
CR-57 and CR-58) adds 2 scenarios (C001-TS-01112, C001-TS-01113) and adjusts 1 (C001-TS-02096,
now `@unit`); the three rows after the "Hand-off §5 test locations" row hold it, and §11 item 70
lists the task changes. Critic CR-59 of the same 10-spec revision adds 1 scenario
(C001-TS-01114, under C001-AC-0123.1); the last row holds it, and §11 item 70 lists the change to
C001-T-125.

The D-017 revision of 2026-12-02 (10-spec `questions-log.md` Round 28, Q-resumestorage-01) adds 1
scenario (C001-TS-0946, under C001-AC-0911.1); the row "Q-resumestorage-01 (D-017)" holds it. It is
mapped before G2, as for D-014 and D-015; this plan is revised and re-approved at G3. The D-016
moves of C001-TS-0906, C001-TS-0909 and the compaction part of C001-TS-0908 are made by the plan
revision of 2026-12-03 (last paragraph and last row).

The re-review fixes of the same revision (2026-12-03, critic CR-61, CR-62, CR-64 and CR-65) add 2
scenarios under C001-AC-0901.1 (C001-TS-0947, C001-TS-0948) and add notes below C001-TS-0906 (kill
point) and C001-TS-01088 (session directory); the scenario texts of both stay unchanged. The row
"Critic CR-61 and CR-64" holds the new scenarios, mapped before G2 as for C001-TS-0946; C001-T-067
lists them (§11 item 71). The notes change no test case: the kill point of C001-TS-0906 is
the Method of C001-NFR-008, and C001-TS-01088 stays in C001-TC-068, run under a temporary storage
directory set with the storage-directory option as its note says.

The plan revision of 2026-12-03, after G2 was approved again for D-016 to D-018 (10-spec
`questions-log.md` Rounds 27 and 28), adds no scenario and moves three. Under Q-sessionscenarios-01
(D-016), C001-TS-0906 and C001-TS-0909 leave C001-TC-068 for C001-TC-070 (C001-T-069), and the
compaction-summary part of C001-TS-0908 runs in C001-TC-075 (C001-T-074) while the rest stays in
C001-TC-068 (§8). Each moved scenario has one test case; C001-TC-096 keeps C001-TS-0922 and
C001-TS-0911 and starts its kill points after the child's first reported record (C001-NFR-008).
C001-TS-0946 stays in C001-TC-070, C001-TS-0947 and C001-TS-0948 in C001-TC-068. The spec rules
of C001-IF-010 §1, §4, §5 and C001-IF-009 that have no scenario (critic CR-69, CR-70, CR-73,
CR-74) get the module-level checks (a) to (d) of C001-TC-068 and (e) of C001-TC-069. Q-transcriptcreate-01 (D-017) keeps
C001-TS-01088 as written; Q-unrouteddiag-01 (D-018) adds persistence off to the Given of
C001-TS-01099, and the CAP-01 harness default of §2 (critic CR-68) applies the same convention to
every CAP-01 test. The last row holds the revision; §11 item 71 lists the task changes. The
counts of §1 do not change.

The plan critic fixes of 2026-12-03 (critic CR-31 to CR-33 of `20-plan/90-critic-report.md`) add,
move and adjust no scenario. CR-31: check (c) of C001-TC-068 makes the append fail with a
read-only transcript instead of an injected writer, so no production seam is added. CR-32: the
kill loops of C001-TC-070 and C001-TC-096 draw each kill point inside the child's run, record from
the exit status whether it fell inside, and run in the `nfr` job, with a smoke run in `test` (§1,
§6, §7). CR-33: the CAP-01 harness places of §2, C001-TS-0948 in the `@unit` row of §5, and
C001-T-067 named above as listing C001-TS-0947 and C001-TS-0948.

The 10-spec revision of 2026-12-04 for the defects D-012, D-013 and D-019 to D-036 (10-spec
`questions-log.md` Rounds 29 to 35; C001-IF-011 §11) adds 35 CAP-07 scenarios (C001-TS-07508 to
C001-TS-07542) and adjusts 2 (C001-TS-0743: a note only; C001-TS-0756: two rows). It is mapped
before G2, as for D-017, and this plan is revised and re-approved at G3. Each scenario goes to the
task that C001-IF-011 §11 gives its defect: C001-T-133 keeps D-012, D-013, D-020 and the
parenthesis drop (its extension of C001-TC-043); C001-T-134, split from C001-T-133
(Q-t133split-01), owns C001-TC-109 to C001-TC-113; C001-T-135 (Q-readonlypaths-01) owns
C001-TC-114 to C001-TC-116 and extends C001-TC-039. Both tasks write their tests first.
C001-T-134 also runs two test-first confirmation runs, which are no scenarios: D-023 in
the real shell (C001-TC-111, group `shell_confirm_`: bash, Git Bash, zsh where present) and D-031
on a 2 MiB stack in debug and release builds (C001-TC-110). The six rows after the C001-T-133 row
hold the revision; §11 item 72 lists the task changes.

The re-review fixes of the same revision (critic CR-76 to CR-91; 10-spec `questions-log.md`
Rounds 37 and 38: Q-dupredirect-01, defect D-037; Q-subscripttest-01; Q-bypassunresolved-01) add 2
scenarios, C001-TS-07543 and C001-TS-07544, split from the Windows rows of C001-TS-07540 and
C001-TS-07541 under the new C001-AC-0774.1 (C001-REQ-0774, critic CR-78), and adjust 15:
C001-TS-0711, C001-TS-0712, C001-TS-0732, C001-TS-0747, C001-TS-07508, C001-TS-07511,
C001-TS-07512, C001-TS-07515, C001-TS-07516, C001-TS-07520, C001-TS-07532 to C001-TS-07534,
C001-TS-07537 and C001-TS-07542 (with the moves out of C001-TS-07540 and C001-TS-07541, 17). The
rows that need a C001-T-134 change run in its test cases, also rows of scenarios of earlier test
cases (§4, §8 rule 4); per critic CR-90, the rows of C001-TS-07511 and C001-TS-07512 that need the
words-only matching text of D-019, the `>&WORD` write of D-037 or the redirections-only rule of
critic CR-82 leave C001-TC-043 (C001-T-133) for C001-TC-112. The fixed names `oxi-d021` and
`oxi-in.txt` in the runner's temporary directory become names with the per-test prefix `<U>`
(critic report, check 3), so the tests of C001-TC-113 can run at the same time. The last row holds
the re-review; §11 item 72 lists the task changes. §1 counts 1011 scenarios and 93 integration test
cases.

The fixes before G2 of the same revision (critic CR-93) add no scenario and adjust 2: rows 6 and 7
of C001-TS-0743 and rows 14 and 15 of C001-TS-07509 test the literal-value and command-name
conditions of C001-REQ-0732 with the safe-list name `LANG`. Each row stays in its scenario's test
case; C001-T-133 adds the rows of C001-TS-0743 to C001-TC-037 (§4, §8 rule 4) and those of
C001-TS-07509 to its extension of C001-TC-043. The rows of C001-TS-07511 keep the placement of
critic CR-90: rows 1, 6 and 7 of each block run in C001-TC-112 (C001-T-134). The last row holds
the fix; §11 item 72 lists the task changes. The counts of §1 do not change.

The 10-spec revision of 2026-12-05 for the defects D-038 to D-041 that C001-T-134 raised (10-spec
`questions-log.md` Round 39: Q-mountparse-01, Q-casenesting-01, Q-ts07518rows-01; D-039 leaves
the spec unchanged) adds 1 scenario, C001-TS-07545, and adjusts 3: C001-TS-07518 (rows 2 and 3),
C001-TS-07520 (rows 18 and 19) and C001-TS-07537 (rows 6 and 7). Each stays in the test case of
its scenario; C001-TS-07545 runs in C001-TC-113 beside the other Git Bash path rows. The last row
holds the revision; §11 item 73 lists the task changes. §1 counts 1012 scenarios and 93
integration test cases.

The 10-spec revision of 2026-12-06 for the scenario sweep (approved at G2, 065fd8e; 10-spec
`questions-log.md` Rounds 45 and 46; spec critic CR-120 to CR-126) adds no scenario and adjusts 23
scenarios or their notes, beside the CAP-12 test setup (canonical `<home>`, default "OK" answer per
run) and the CAP-09 `/tmp` convention: C001-TS-1215 and C001-TS-1223 (C001-TC-083);
C001-TS-1235, C001-TS-1238, C001-TS-1239, C001-TS-1316 and C001-TS-1317 (C001-TC-087);
C001-TS-1244, C001-TS-1246 (now `@unix`) and C001-TS-1248 (C001-TC-088); C001-TS-1252,
C001-TS-1253 and C001-TS-1263 (C001-TC-079); C001-TS-1266, C001-TS-1274, C001-TS-1325 and
C001-TS-1334 (C001-TC-089); C001-TS-1327 (C001-TC-085); C001-TS-01042 (C001-TC-001, C001-TC-098);
C001-TS-01055 (C001-TC-003); C001-TS-01090 (C001-TC-097); C001-TS-03046 and C001-TS-04506
(C001-TC-099). Each stays in its test case; the table below gets no row, and §11 item 79 lists
the test-plan sections and task changes. The counts of §1 do not change.

The 10-spec revision of 2026-12-06 for the CLI session additions (10-spec `questions-log.md` Rounds
48 to 51) adds 73 scenarios: C001-TS-0949 to C001-TS-0976 (CAP-09, the public SDK functions
`list_sessions` and `recent_exchanges`) and C001-TS-1336 to C001-TS-1380 (CAP-12, the resume
display, `--list-sessions` and the session line). Each runs in a new test case of §4.8, whose owners
are the planner's new tasks; the last four rows of the table hold the revision, and §11 item 83
lists the task changes. The same revision adjusts C001-TS-01015 for D-054 (a recording gateway sets
`max_tokens` to 16 on both sides); the scenario stays in C001-TC-099, and the gateway is part of
C001-T-096. §1 counts 1085 scenarios, 96 integration and 16 e2e test cases.

The fixes of spec critic CR-127 to CR-131, CR-136, CR-137 and CR-139 (10-spec `questions-log.md`
Round 52) add 4 scenarios, C001-TS-0977, C001-TS-1381, C001-TS-1382 and C001-TS-1383, each in an
existing test case of §4.8, and adjust others in place; the last row of the table holds them, and
§11 item 86 lists the task changes. §1 counts 1089 scenarios; the test-case counts do not change.

| Decision | Spec items | Adjusted TS | New TS | Test case |
|---|---|---|---|---|
| Q-errscope-01 (D-003): the error-surface rule covers the items `oxigent` defines; the protocol's own errors convert into `oxigent::Error` | C001-REQ-0144 | C001-TS-01087: rustdoc JSON of `oxigent`, re-exports of `oxigent-protocol` left out | C001-TS-01109 (`ProtocolError` and `RuleParseError` through `?`) | C001-TC-016 (C001-T-132 extension; C001-TS-01087 in the `doc` job) |
| Q-budgetrow-01 (D-005) | C001-REQ-0138 | C001-TS-01074: the spent-budget row removed | None | C001-TC-028 |
| D-004 (closed) | C001-REQ-0113 | C001-TS-01026 moves to the interrupt tests | None | C001-TC-028 (from C001-TC-026) |
| Q-serdeasbuilt-01: unknown fields kept on message objects, dropped on inner values; `null` written for required nullable fields | C001-REQ-0117, C001-REQ-0118; C001-IF-002 §1 | C001-TS-01033: the row "a new tool-result content item" | C001-TS-01110 (where an unknown field survives the round trip); C001-TS-01111 (`parent_tool_use_id` and `status` written as `null`, valid against the schema) | C001-TC-002 (C001-TS-01033, C001-TS-01110); C001-TC-004 (C001-TS-01111); both in C001-T-125 extensions |
| Q-modeltable-01 (D-002): `thinking.disabled`, `price_tiers` and `reviewed` in C001-IF-015 | C001-REQ-0219, C001-REQ-0232; C001-IF-015 | None | C001-TS-02095, C001-TS-02096 (disabled thinking per table rule and effort); C001-TS-02097, C001-TS-02098 (price tier per request); C001-TS-02099 (the schema accepts and refuses the table forms) | C001-TC-012 (C001-T-127 extension; C001-TS-02095 in `request_shape.rs`, C001-TS-02096 at module level in `request.rs` since D-015, last rows); C001-TC-014 (C001-T-128 extension); C001-TC-008 (C001-T-126 extension) |
| Q-keyhelpertext-01 (D-009): the slow-helper warning names the credential source, never the command | C001-REQ-0209; ERR-DIAG-009 | C001-TS-02020: a row for the `apiKeyHelper` settings key and the warning text per source | None | C001-TC-049 |
| Q-envexit-01 (D-010): the exit-code rule strips a leading `env` and its assignments, not `env` with options | C001-REQ-0501, C001-REQ-0506; C001-IF-012 §9 | C001-TS-0511: the row `env -u FOO diff …`; C001-TS-0512: the `env` rows and a git repository for `git diff` | None | C001-TC-050 |
| Q-callbackrows-01, Q-callbackrows-02 (D-006, D-007) | C001-REQ-0750, C001-REQ-0767 | C001-TS-0788: row 2 in mode "default" with a path deny rule, row 4 through an ask rule | None | C001-TC-043 (C001-T-046 extension) |
| Q-suggestforms-01 (D-008): a suggestion holds the lexical and the resolved rule when the forms differ | C001-REQ-0749, C001-REQ-0768; C001-IF-011 §9 | None | C001-TS-07504 (two rules suggested through a link); C001-TS-07505 (accepting them approves the repeated call) | C001-TC-043 (C001-T-130 extension) |
| Q-askrulesuggest-01 (critic CR-46): a call that an ask rule sent to the callback carries no suggestion, as for a protected path | C001-REQ-0749, C001-REQ-0772; C001-IF-011 §9 | None: row 4 of C001-TS-0788 and the ask row of C001-TS-0728 reach the callback through an ask rule but check no suggestion; C001-TS-07504 and C001-TS-07505 set no ask rule | C001-TS-07507 (empty suggestions under an ask rule and for a protected path) | C001-TC-043 (C001-T-130 extension, the module-level check in `permission/engine.rs`; §11 item 68) |
| Q-ruleparens-01: balanced parentheses inside a specifier | C001-REQ-0725; C001-IF-011 §2 | C001-TS-0734: rows `Bash(echo ( )`, `Bash(echo ))` and deny or ask `Web*` | C001-TS-07503 (`Bash(echo (x))` parses and denies) | C001-TC-035 (C001-T-129 extension) |
| Q-ratifycode-01: the decisions taken in code (hand-off §3) | C001-REQ-0617, C001-REQ-0620, C001-REQ-0625, C001-REQ-0627, C001-REQ-0635, C001-REQ-0717, C001-REQ-0720; C001-IF-011 §2, C001-IF-012 §1, §10, §11 | C001-TS-0729: row `Web*(x` and one diagnostics warning per rule; C001-TS-0725: the init message's tool list | C001-TS-0687 (media type decides the text before the coding); C001-TS-0688 (WebFetch secondary failures are `network_failure`); C001-TS-0689 (WebSearch failures other than a rejection are `network_failure`); C001-TS-0690 (HTTP 400 is `server_tool_unavailable`; its error-block rows as amended in the Q-websearcherr-01 row below); C001-TS-0691 (secondary usage counts in the turn of the call) | C001-TC-065 (C001-TS-0687, C001-TS-0688), C001-TC-066 (C001-TS-0689 to C001-TS-0691) and C001-TC-067 (C001-TS-0725, from C001-TC-041), all in C001-T-131 extensions; C001-TC-035 (C001-TS-0729, C001-T-129 extension) |
| Q-websearcherr-01 (critic CR-43): results are kept beside an error block; an error result of kind `network_failure` naming the first `error_code` only when no search result arrived | C001-REQ-0620, C001-REQ-0625; C001-IF-012 §11, ERR-TOOL-020, ERR-TOOL-025 | C001-TS-0690: the row "an error block only" now `network_failure` with "The search failed: unavailable"; new rows "an empty result block and two error blocks", "results, then an error block" and "an error block, then results" | None | C001-TC-066 (C001-T-131 extension, `oxigent-tools`) |
| Critic CR-50: the ratified WebFetch proxy failure text and the pinned web search tool version | C001-REQ-0629, C001-REQ-0620; ERR-TOOL-020, C001-IF-014 §6 | None | C001-TS-0693 (proxy refusal and `CONNECT` 407: the prefix "Fetch failed: proxy 127.0.0.1: ", no proxy credentials anywhere); C001-TS-0692 (tool type "web_search_20250305") | C001-TC-108 (C001-TS-0693) and C001-TC-066 (C001-TS-0692), both in C001-T-131 extensions |
| Q-clistarrule-01: the CLI's star check before the rule grammar | C001-REQ-1224, C001-REQ-1235; C001-IF-004 "Rule values" | C001-TS-1282: rows `--disallowed-tools "Web*"` and `--allowed-tools "Bash(echo ))"` | C001-TS-1335 (`--allowed-tools "Web*"` without a terminal: one warning line, the WebFetch call denied, exit 0) | C001-TC-079 (C001-T-078; C001-TS-1335 in the C001-T-087 extension) |
| Critic CR-51: the note under C001-TS-0788 cites Q-callbackrows-02 | C001-REQ-0767 | None (note only; the rows are unchanged) | None | C001-TC-043 (unchanged) |
| Q-ts0790-01 (critic CR-55, D-011): a save may end with the lock-timeout warning; no update is lost silently | C001-REQ-0764, C001-REQ-0763; C001-IF-010 §5, ERR-DIAG-007 | C001-TS-0790: the saved rules plus the `permissions.save_failed` warnings of both processes count 100, and each warned save took 5 s or more | None | C001-TC-044 (C001-T-046; data changed in §4.3) |
| Hand-off §5 test locations | None (the scenarios are unchanged; only their test files move) | C001-TS-0634, C001-TS-0640, C001-TS-02094: query steps in `crates/oxigent-it/tests/web_fetch_query.rs`; C001-TS-0601, C001-TS-0602, C001-TS-0648, C001-TS-0651: query steps in `crates/oxigent-it/tests/web_search.rs`; C001-TS-0673 and the proxy row of C001-TS-0686: `crates/oxigent-it/tests/web_fetch_proxy_paths.rs`; C001-TS-03034: `crates/oxigent-tools/tests/tool_classes.rs` | None | C001-TC-065; C001-TC-066; C001-TC-108 (C001-T-123 extension); C001-TC-067 |
| Q-pingevent-01 (D-014): `ping` among the known stream event types of the message schema | C001-REQ-0123; C001-IF-003 | None: C001-TS-01111 runs as written once C001-T-125 has copied the revised schema into `schemas/v1/message.schema.json` | None | C001-TC-004 (C001-T-125 extension; §11 item 70) |
| Q-streamevent-01 (critic CR-57): with partial messages on, a later stream event type is forwarded unchanged and the schema accepts any type except `error`; `ping` is not emitted | C001-REQ-0123, C001-REQ-0117; C001-AC-0123.1; C001-IF-003, C001-IF-014 §5 | None | C001-TS-01112 (a later event type emitted unchanged in its place, valid against the schema); C001-TS-01113 (no `ping` emitted) | C001-TC-022 (C001-T-125 extension, `partial_messages.rs`; §11 item 70) |
| Q-ts02096level-01 (D-015, critic CR-58): C001-TS-02096 counts at module level | C001-REQ-0219; C001-IF-015 | C001-TS-02096: `@unit`, request assembly called with a model table built by the test, the left-out parameters it returns checked instead of the diagnostics sink | None | C001-TC-012 (C001-T-127 extension, module level in `crates/oxigent-model/tests/request.rs`, no longer `request_shape.rs`; §11 item 70) |
| Critic CR-59: with partial messages on, an `error` event of the response stream is not emitted as a stream event | C001-REQ-0123; C001-AC-0123.1; C001-IF-014 §7 | None: C001-TS-02040 and C001-TS-02072 run with partial messages off and stay in the note under C001-AC-0123.1 | C001-TS-01114 (an `error` event of type "overloaded_error" after `message_start`, retried: no stream-event message of type "error", result subtype "success") | C001-TC-013 (C001-T-125 extension, `retry_http.rs`; §11 item 70) |
| Q-resumestorage-01 (D-017): a storage failure at the start of a resumed or continued session is `Error::Storage` (ERR-STO-001), before any request | C001-REQ-0911, C001-REQ-0917, C001-REQ-0919; C001-AC-0911.1; C001-IF-010, ERR-STO-001 | None | C001-TS-0946 (lock file not openable or interrupted-call result not appendable, on resume and on continue: the typed storage error first and only, 0 requests, transcript unchanged) | C001-TC-070 (C001-T-069, `crates/oxigent-it/tests/resume.rs`) |
| Critic CR-61 and CR-64 (D-017 re-review): a new session's files are created at a later turn when the first turn's setup could not create them; an unresolvable storage directory fails the start of a persisted session with `Error::Storage` (ERR-STO-001) before the session lookup | C001-REQ-0901, C001-REQ-0911, C001-REQ-0145; C001-AC-0901.1; C001-IF-010 §1, ERR-STO-001 | C001-TS-0906 and C001-TS-01088: notes only (kill point after the first reported record; the session directory under a temporary storage directory) | C001-TS-0947 (turn 1 `turn_setup_failed`, file removed, turn 2 succeeds; the transcript holds `session_start` and turn 2's records only, and turn 1's user message is in neither the transcript nor the request); C001-TS-0948 (`@unit`: no home directory and no storage-directory option, a new session and a resume of a valid UUID get `Error::Storage`, persistence off does not fail) | C001-TC-068 (C001-T-067; C001-TS-0947 in `crates/oxigent-core/tests/transcript.rs`, C001-TS-0948 at module level in the start code that resolves the storage directory) |
| Q-sessionscenarios-01 (D-016, Round 27), Q-transcriptcreate-01 (D-017, Round 27), Q-unrouteddiag-01 (D-018, Round 27), Q-resumestorage-01 (Round 28); critic CR-62, CR-68 to CR-70, CR-73, CR-74: plan revision of 2026-12-03 | C001-REQ-0903, C001-REQ-0905, C001-REQ-0911, C001-REQ-0145, C001-REQ-0152; C001-NFR-008; C001-IF-009, C001-IF-010 §1, §4, §5 | C001-TS-0906 and C001-TS-0909: moved, texts unchanged; C001-TS-0908: split, text unchanged; C001-TS-01099: persistence off in its Given; C001-TS-01088: unchanged | None; module-level checks (a) to (e) without scenario IDs: a leftover file replaced at retry, a cut final line removed before the next append, the prompt record before the history, the lock kept after a failed setup, a file that is no transcript (no match for a resume, skipped by a continue) | C001-TC-070 (C001-TS-0906, C001-TS-0909; C001-T-069); C001-TC-075 (the compaction-summary part of C001-TS-0908; C001-T-074); C001-TC-068 (the rest of C001-TS-0908, checks (a) to (d); C001-T-067); C001-TC-069 (check (e); C001-T-068); C001-TC-096 (kill points after the first reported record; C001-T-093); C001-TC-016 (C001-TS-01099, unchanged location); §11 item 71 |
| D-012, D-013 (Q-bashredirsuggest-01, Q-bashassignsuggest-01, Q-bashassignrule-01), D-020 (Q-braceescape-01) and the parenthesis drop (Q-parenpath-01, Q-parenpath-02): C001-T-133 | C001-REQ-0732, C001-REQ-0749; C001-AC-0732.1, C001-AC-0749.1; C001-IF-011 §4.3 item 1, §9 | C001-TS-0743: a note that cites C001-TS-07509; its five rows are unchanged and pass as built | C001-TS-07509, C001-TS-07510 (exact allow rule with a leading assignment); C001-TS-07511 (accepted Bash suggestion with target and assignment rules approves turn 2); C001-TS-07512 (empty list: unresolvable or protected target, unbalanced parenthesis); C001-TS-07513 (balanced parentheses kept); C001-TS-07514 (braces escaped) | C001-TC-043 (C001-T-133 extension, `callback.rs`); C001-TS-0743 stays in C001-TC-037 (C001-T-120) |
| D-019 (Q-redirmatchtext-01), D-024 (Q-analysisgaps-01), D-027 (Q-evalallow-01, Q-evalwords-01), D-030 and D-031 (Q-bashgapsfix-01), D-036 (Q-denyrewrite-01): C001-T-134 | C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730; C001-IF-011 §2, §4.1 to §4.4 | None | C001-TS-07508, C001-TS-07515 to C001-TS-07520, C001-TS-07522, C001-TS-07523 | C001-TC-109 (every one but C001-TS-07520); C001-TC-110 (C001-TS-07520 and the D-031 confirmation run on a 2 MiB stack) |
| D-023 (Q-readonlyeval-01), D-025 (Q-analysisgaps-01), D-028 and D-032 (Q-bashgapsfix-01): C001-T-134 | C001-REQ-0733, C001-REQ-0734, C001-REQ-0736; C001-IF-011 §4.6, §5, §7 | None | C001-TS-07524 to C001-TS-07527, C001-TS-07534, C001-TS-07535 | C001-TC-111 (C001-TS-07524 to C001-TS-07527 and the D-023 confirmation run in the real shell); C001-TC-112 (C001-TS-07534, C001-TS-07535) |
| D-021 (Q-gitbashmount-01, Q-gitbashmap-01) and D-022 (Q-tildehome-01): C001-T-134 | C001-REQ-0736, C001-REQ-0738, C001-REQ-0773; C001-AC-0773.1; C001-IF-011 §8, §9 | None | C001-TS-07537 to C001-TS-07542 (C001-TS-07537 and C001-TS-07542 now under C001-AC-0774.1, last row) | C001-TC-113 (`oxigent-it`; Windows blocks with the runner's real Git Bash) |
| D-026 (Q-readonlypaths-01), D-029 (Q-bashgapsfix-01) and D-035 (Q-gitconfig-01): C001-T-135 | C001-REQ-0730, C001-REQ-0734, C001-REQ-0735, C001-REQ-0740; C001-IF-011 §4.3, §5, §7, §8 | None | C001-TS-07521, C001-TS-07528 to C001-TS-07533 | C001-TC-114 (C001-TS-07521, C001-TS-07528 to C001-TS-07531); C001-TC-115 (C001-TS-07532, C001-TS-07533, real `git`) |
| D-033 and D-034 (Q-bashgapsfix-01): C001-T-135 | C001-REQ-0738, C001-REQ-0742; C001-IF-011 §6, §8 | C001-TS-0756: the rows `/home/u/.bash_aliases` and `/home/u/.bashrc.d/10-path.sh` | C001-TS-07536 (Windows names with stream suffixes, trailing dots and spaces) | C001-TC-116 (C001-TS-07536); C001-TC-039 (C001-T-135 extension: the two rows of C001-TS-0756; the other rows stay with C001-T-120) |
| Re-review fixes (critic CR-76 to CR-91): Q-dupredirect-01 (D-037, `>&WORD`), Q-subscripttest-01, Q-bypassunresolved-01 (Rounds 37, 38); CR-78 split; CR-80, CR-82 to CR-86, CR-90; check-3 notes | C001-REQ-0706, C001-REQ-0723, C001-REQ-0727 to C001-REQ-0729, C001-REQ-0735, C001-REQ-0736, C001-REQ-0749, C001-REQ-0773, C001-REQ-0774; C001-AC-0774.1; C001-IF-011 §3, §4.1, §4.2, §4.4, §4.6, §5, §8 | C001-TS-0711 rows 4, 5 and C001-TS-0712 rows 3, 4 (bypass: `make > $OUT`, 65 subshells); C001-TS-0732 rows 5, 6 (Bash rules naming a redirection, one warning); C001-TS-0747 rows 7 to 9 (`>&2`, `make && > out.txt`, `> out.txt`); C001-TS-07508 row 5 (`>&$(rm -rf build)`); C001-TS-07511 row 7 per block (`make >&/tmp/x`); C001-TS-07512 rows 4, 5 (`>&"$LOG"`, `> out.txt`); C001-TS-07515 rows 13, 14 and no warning; C001-TS-07516 row 7 (`declare`); C001-TS-07520 rows 16, 17 (81 levels over two texts); C001-TS-07532 rows 8 (`file://` remote), 10 to 12; C001-TS-07533 (`core.worktree`, `HEAD` content); C001-TS-07534 row 11 (`>&.git/hooks/pre-commit`); C001-TS-07537 and C001-TS-07542 moved under C001-AC-0774.1 with the `<U>` names; C001-TS-07540 and C001-TS-07541 without their Windows `/tmp` rows | C001-TS-07543 (Windows rows of C001-TS-07540: device paths, failed session query); C001-TS-07544 (Windows rows of C001-TS-07541: accepted suggestions for targets without a drive) | C001-TC-109 (C001-TS-0732 rows 5, 6; C001-TS-07508, C001-TS-07515, C001-TS-07516); C001-TC-110 (C001-TS-07520; C001-TS-0711 row 5, C001-TS-0712 row 4); C001-TC-112 (C001-TS-0747 rows 7 to 9, C001-TS-07534; rows 1, 6, 7 of C001-TS-07511 and rows 4, 5 of C001-TS-07512, from C001-TC-043, critic CR-90; C001-TS-0711 row 4, C001-TS-0712 row 3); C001-TC-113 (C001-TS-07537 to C001-TS-07544); C001-TC-115 (C001-TS-07532, C001-TS-07533); all C001-T-134 except C001-TC-115 (C001-T-135) |
| Fix before G2 (critic CR-93): literal value and command name of the safe-list condition | C001-REQ-0732; C001-AC-0732.1; C001-IF-011 §4.3 item 1, §4.5 | C001-TS-0743 rows 6, 7 (`LANG=$X make release`, `LANG=C NOT_ON_LIST=1 make release`: the callback is asked under `Bash(make release)`); C001-TS-07509 rows 14, 15 (`LANG=C` under `Bash(LANG=C)` runs silently, under `Bash(*)` the callback is asked) | None | C001-TC-037 (C001-TS-0743 rows 6, 7; C001-T-133 extension, `bash_rules.rs`); C001-TC-043 (C001-TS-07509 rows 14, 15; C001-T-133 extension, `callback.rs`) |
| D-038 (Q-mountparse-01), D-040 (Q-casenesting-01), D-041 (Q-ts07518rows-01): C001-T-134 | C001-REQ-0728, C001-REQ-0729, C001-REQ-0773, C001-REQ-0774; C001-AC-0773.1, C001-AC-0774.1; C001-NFR-009; C001-IF-011 §4.1, §8 (row 7 of C001-TS-07545 fills the C001-REQ-0773 error cell) | C001-TS-07518 rows 2, 3 (`$(make)` in place of `$(id)`); C001-TS-07520 rows 18, 19 (8 and 9 nested `case`, 8 levels each); C001-TS-07537 rows 6, 7 (`/cygdrive/c/…` through the root entry) | C001-TS-07545 (mount lines split from the right; a line with no drive skipped; an ambiguous line leaves neither table nor `HOME`) | C001-TC-109 (C001-TS-07518); C001-TC-110 (C001-TS-07520); C001-TC-113 (C001-TS-07537, C001-TS-07545, the wrapper's fixed session-query mode; check (f) asserts the format of C001-IF-011 §8 item 3, check (g) the `/cygdrive` outcome of D-038); all C001-T-134 |
| Q-sessionhelpers-01 with the content of Q-clilist-01 and Q-clireplay-01: the public SDK functions `list_sessions` and `recent_exchanges`, which read sessions without opening them | C001-REQ-0931 to C001-REQ-0944; C001-IF-001 §10, C001-IF-009, C001-IF-010 §4; ERR-DIAG-016, ERR-SES-001, ERR-SES-004, ERR-STO-001, ERR-CFG-004 | None | C001-TS-0949 to C001-TS-0976 | C001-TC-117 (C001-TS-0949 to C001-TS-0957); C001-TC-118 (C001-TS-0958 to C001-TS-0969, C001-TS-0976); C001-TC-119 (C001-TS-0970 to C001-TS-0975, C001-TS-0974 at module level); the SDK task of §4.8 |
| Q-clireplay-01, Q-clireplay-02: the resume display of a continued or resumed session in the `text` format at a terminal | C001-REQ-1242, C001-REQ-1254 to C001-REQ-1257, C001-REQ-1270; C001-IF-004 "Resume display"; ERR-CLI-010 | None | C001-TS-1338, C001-TS-1339, C001-TS-1343 to C001-TS-1355 | C001-TC-120 (the resume-display capture as `capture_` unit tests of `oxigent-cli`); a CLI task of §4.8 |
| Q-clilist-01, Q-clilistjson-01: `--list-sessions` | C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236, C001-REQ-1258 to C001-REQ-1267; C001-IF-004 "Session list", C001-IF-016; C001-NFR-011 | None | C001-TS-1336, C001-TS-1337, C001-TS-1340 to C001-TS-1342, C001-TS-1356 to C001-TS-1371, C001-TS-1378, C001-TS-1380 | C001-TC-121 (C001-TS-1371 as the unit test `listing_ts_1371` of `oxigent-cli`; the C001-NFR-011 listing run); a CLI task of §4.8 |
| Q-cliexitid-01, Q-cliexitid-02: the session line at the end of a line-based conversation | C001-REQ-1268, C001-REQ-1269; C001-IF-004 "Session line"; C001-DOD-038 | None | C001-TS-1372 to C001-TS-1377, C001-TS-1379 | C001-TC-122 (the Windows check of C001-TS-1374 as `win_restore_` unit tests); a CLI task of §4.8 |
| Q-cliexitid-03, Q-d054-02; spec critic CR-127 to CR-131, CR-136, CR-137, CR-139 (Round 52) | C001-REQ-0107, C001-REQ-0941, C001-REQ-0940, C001-REQ-1254 to C001-REQ-1256, C001-REQ-1260, C001-REQ-1264, C001-REQ-1265, C001-REQ-1267, C001-REQ-1268, C001-REQ-1270; C001-IF-001 §3, C001-IF-004 "Resume display", "Session list" item 4, "Session line"; C001-IF-010 §5 | C001-TS-01015 (the gateway also removes the thinking parameter; "precondition not reached" without a `max_tokens` response on a side); C001-TS-0970 and C001-TS-1366 (file modes in the tree snapshot); C001-TS-1343, C001-TS-1344, C001-TS-1349, C001-TS-1350 (`@unix`); C001-TS-1345, C001-TS-1347, C001-TS-1348, C001-TS-1355 (texts by substring); C001-TS-1351 (an outline of nine capture rows); C001-TS-1353 (a two-key row); C001-TS-1361 (a session without an exchange); C001-TS-1380 (the whole line) | C001-TS-0977 (`@linux`, no read opens a lock file); C001-TS-1381 (a new conversation whose turn failed its setup writes no session line); C001-TS-1382 (`@linux`, a listing opens no lock file); C001-TS-1383 (an SDK error after the start, through the conversation code) | C001-TC-099 (C001-TS-01015, C001-T-096); C001-TC-119 (C001-TS-0970, C001-TS-0977; C001-T-141); C001-TC-120 (C001-T-143); C001-TC-121 (C001-TS-1361, C001-TS-1366, C001-TS-1380, C001-TS-1382; C001-T-142); C001-TC-122 (C001-TS-1381, C001-TS-1383; C001-T-144) |
