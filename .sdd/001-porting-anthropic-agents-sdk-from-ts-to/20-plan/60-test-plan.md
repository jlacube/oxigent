---
id: "C001-PLAN-TEST"
artifact: plan/test-plan
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Test plan

Every acceptance scenario of the twelve capabilities (896 scenarios in
`10-spec/20-capabilities/*/acceptance.md`) maps to at least one test case below. A test case (TC)
is one test module, or one tagged group in a module, owned by one task of `50-tasks/`. The mapping
follows the tasks' `verified_by` lists as of this writing; a planner change to a task's
`verified_by` needs the same change here. C001-T-001, C001-T-002, C001-T-003, C001-T-009,
C001-T-099, C001-T-100, C001-T-101, C001-T-102, C001-T-103 and C001-T-105 list scenarios that test
cases of other tasks run or that a CI job of §7 runs; they own no test case of their own. A test
case that later tasks extend names them in its Task column after the owning task ("extended by").

## 1. Scope and levels
| Level | Meaning | Count | Runner |
|---|---|---|---|
| unit | Crate-internal or crate-level test without the session runtime: value types, parsers, matchers, golden request bodies, property tests, compile-fail tests (`trybuild`), doctests with the documentation link check (C001-TC-101) | 15 | `cargo test` in the `test` and `doc` jobs |
| integration | Drives the runtime through crate APIs: session task, tools, model client, settings, sessions; with the mocked model client or the mock Messages API server, temporary directories and real child processes. Also holds the criterion benchmark of C001-NFR-001 (C001-TC-091) and the suite-wide coverage, MSRV and semver checks (C001-TC-098) | 71 | `cargo test` in the `test` job; NFR loops in the `nfr` job; `cargo bench` in the `bench` job |
| e2e | CLI end-to-end: runs the built `oxigent` binary through the harness of C001-T-077 (pipes or pseudo-terminal) against the standalone mock Messages API server | 13 | `cargo test -p oxigent-it --test cli_*` in the `test` job |
| manual | Opt-in oracle: differential run against Claude Code CLI 2.1.332 with a real API key (C001-DEC-003) | 1 | manual `oracle` workflow |
| eval | Opt-in evaluation: task-success suite of C001-NFR-016 | 1 | manual `eval` workflow |

Coverage: 896 of 896 scenarios mapped (lint TR-08). 879 scenarios run in the default CI; the 17
`@oracle` scenarios run only in C001-TC-099. Quality-gate checks without scenarios (C001-NFR-004,
C001-NFR-005, C001-NFR-010, C001-NFR-013) are CI jobs of §7, not test cases. The opt-in real-API
smoke run of C001-T-105 (C001-TS-02001 against the real Messages API, early evidence for
C001-RISK-007) is the manual job `api-smoke` of §7, not a test case.

## 2. Fixtures
| Fixture | Content | Built by | Used by |
|---|---|---|---|
| `mock-model` | Mocked model client behind the non-default feature `mock` of `oxigent-model`: scripted raw events, delays on the tokio clock, failures; records every request | C001-T-009 | every `@mock-model` scenario; benchmark; NFR loops |
| `mock-api` | Mock Messages API server on `127.0.0.1:0` serving `POST /v1/messages`, with a script DSL, a request log with headers and bodies, and a standalone binary for CLI tests | C001-T-012 | every `@mock-http` scenario; facade and CLI tests |
| `sse` | Recorded SSE streams in `crates/oxigent-it/fixtures/sse/`: text, tool use, thinking, refusal, `max_tokens`, unknown event types, cut stream | C001-T-012 | model, turn-loop and partial-message tests |
| `test-tools` | `DelayedTool`, `PanickingTool`, `FailingTool`, `CancellationProbe`, recording permission and trust handlers, recording `DiagnosticSink` in `crates/oxigent-it/src/` | C001-T-021 | dispatch, interrupt, permission, trust and canary tests |
| `workspace` | Temporary home and working directory per test (`<home>`, W, `<T>`), with `HOME`/`USERPROFILE` overridden and a fresh `~/.oxigent/`; settings layers written as files | C001-T-031, C001-T-032 | every test that touches settings, trust, sessions or files |
| `encodings` | Text files in UTF-8, UTF-8 with BOM, UTF-16 LE/BE with BOM, Latin-1, invalid UTF-8, NUL bytes; binary-extension samples | C001-T-055 | Read, Write and Edit tests |
| `search-tree` | Directory tree with `.gitignore`, `.ignore`, nested repositories, files with set modification times (`filetime`), a 150-file directory | C001-T-059, C001-T-060 | Glob and Grep tests; oracle Grep golden run against `rg` |
| `markdown` | HTML fixtures of C001-TS-0618 plus lists, tables, links, nested code, entities; 100 000 nested `div` elements; a 10 MiB page | C001-T-005 | converter gate and WebFetch tests |
| `net` | `test-connector` table (host names to RFC 5737 addresses, addresses to local HTTP and HTTPS servers), a test root certificate, a recording proxy that refuses and records every request | C001-T-011 (`test-connector` table, test root certificate, recording proxy in `crates/oxigent-it/src/recording_proxy.rs`); C001-T-062 and C001-T-063 add the local servers, pages and redirect chains of their tests; C001-T-092 adds the per-session host report to the recording proxy | WebFetch, proxy, base-URL and C001-NFR-006 tests |
| `helpers` | Key-helper scripts (POSIX `sh` and Windows variants): print, fail, sleep past the timeout, print a canary | C001-T-050 | key-helper, canary and network tests |
| `schemas` | The JSON Schemas of `10-spec/50-interfaces/`, registered in memory under their `$id` by the C001-T-008 harness | C001-T-008 | protocol, settings, transcript, trust-record and CLI output validation |
| `pty` | `CliRun` builder (environment, directory, stdin as pipe, pseudo-terminal or closed) and signal delivery (SIGINT/SIGTERM, Windows console control events) | C001-T-077 | every CLI end-to-end test |
| `kill-child` | Child helper binary that runs a scripted multi-turn session and reports each completed transcript record on a pipe | C001-T-093 | C001-TC-096 |
| `proptest` | One generator per malformed-input kind; kept seeds in `crates/oxigent-it/proptest-regressions/` | C001-T-094 | C001-TC-097 and the property parts of unit tests |
| `oracle-repo` | Fixture repository copied per oracle run, driver per `@oracle` scenario | C001-T-096 (harness, driver of C001-TS-01015); C001-T-107 and C001-T-108 (the other drivers) | C001-TC-099 |
| `eval-repos` | Scenario repositories and completion checks of §9 under `eval/scenarios/` | C001-T-097 (runner, `ev00-selftest`); C001-T-109 (ev01 to ev10); C001-T-110 (ev11 to ev20) | C001-TC-100 |

## 3. Environments
| Label | Meaning |
|---|---|
| `OS3` | Job `test`: `ubuntu-latest`, `macos-latest`, `windows-latest` with Git for Windows' Bash on `PATH` |
| `win-nogb` | Job `test-windows-no-gitbash`: Windows with Git's `bin` and `usr\bin` removed from `PATH` and `OXIGENT_GIT_BASH_PATH` unset |
| `unix` | Linux and macOS legs of `OS3` only (`#[cfg(unix)]`) |
| `win-gb` | Windows leg of `OS3` only, Git Bash present |
| `linux` | Linux runner only |
| `linux-root` | Linux container step running as user ID 0 (C001-TS-0714) |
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
| C001-TC-001 | C001-TS-01042 | C001-TS-01043 | unit | `crates/oxigent-it/tests/downstream_compat.rs` with `tests/ui/` (`trybuild`) | A downstream fixture crate with a wildcard match and one without; `#[doc(hidden)]` probe variants under `cfg(oxigent_semver_probe)` on the message enum (C001-T-006) and on the system-subtype and error enums (C001-T-018); cargo-semver-checks step comparing the normal and the probe rustdoc, expecting "minor" (C001-T-095) | `linux` (compiler output pinned to one platform); the semver step executes in the `semver` job and skips with a printed notice where cargo-semver-checks is not installed | C001-T-006; extended by C001-T-018, C001-T-095 |
| C001-TC-002 | C001-TS-01032 | C001-TS-01033, C001-TS-01034, C001-TS-01035 | unit | `crates/oxigent-protocol/tests/round_trip.rs` | `proptest` generators of every variant, unknown fields and variants, non-ASCII text | `OS3` | C001-T-006 |
| C001-TC-003 | C001-TS-01053 | C001-TS-01054, C001-TS-01055 | unit | `crates/oxigent-protocol` modules `result`, `system` | Subtype and terminal-reason table of C001-IF-002 §5 | `OS3` | C001-T-007 |
| C001-TC-004 | C001-TS-01034 | C001-TS-01035 | unit | `crates/oxigent-protocol/tests/schema_messages.rs` | `schemas` (`message.schema.json`); `jsonschema` configured per C001-ADR-004 | `OS3` | C001-T-008 |
| C001-TC-005 | C001-TS-0736 | C001-TS-0737, C001-TS-0738, C001-TS-0739 | unit | `crates/oxigent-core/src/permission/bash/spike_tests.rs` | One case per C001-IF-011 §4.1 construct; kept as the adapter's regression suite | `OS3` | C001-T-004 |
| C001-TC-006 | C001-TS-0618 | C001-TS-0619 | unit | `crates/oxigent-tools/tests/markdown_gate.rs` | `markdown`; conversion on a thread with the default stack size | `OS3` | C001-T-005 |

### 4.2 C001-M-02 Model client and agent loop
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-007 | C001-TS-01003 | C001-TS-01004 | integration | `crates/oxigent-it/tests/in_process.rs` | Child processes of the test process sampled every 10 ms during each `query()`: a scripted "echo" tool call through the mocked model client (C001-TS-01003); `query()` over HTTP with the request log of `mock-api` showing exactly one `POST /v1/messages` (C001-TS-01004) | `OS3`, `mock-model`, `mock-api` | C001-T-028 |
| C001-TC-008 | C001-TS-02023 | C001-TS-02024, C001-TS-02025 | unit | `crates/oxigent-model/tests/table.rs` | `schemas` (`model-table.schema.json`); alias table | `OS3` | C001-T-010 |
| C001-TC-009 | C001-TS-02008 | C001-TS-02009, C001-TS-02010, C001-TS-02075 | integration | `crates/oxigent-model` modules `net`, `proxy`, `tls` | `net` recording proxy; base-URL option and `ANTHROPIC_BASE_URL` per example | `OS3`, `mock-api`, `test-connector` | C001-T-011 |
| C001-TC-010 | C001-TS-01044 | — | integration | `crates/oxigent-it` module `mock_api` | `sse` text stream | `OS3`, `paused-clock` | C001-T-012 |
| C001-TC-011 | C001-TS-02001 | C001-TS-02002, C001-TS-02003, C001-TS-02076, C001-TS-02077, C001-TS-02078, C001-TS-02079, C001-TS-02080 | integration | `crates/oxigent-model` modules `http`, `sse`, `auth`, `base_url`; `crates/oxigent-model/tests/sse_props.rs` | Header capture of `mock-api`; 10 000 malformed streams | `OS3`, `mock-api` | C001-T-013 |
| C001-TC-012 | C001-TS-02033 | C001-TS-02034, C001-TS-02035, C001-TS-02036, C001-TS-02037, C001-TS-02054, C001-TS-02055, C001-TS-02056, C001-TS-02057, C001-TS-02058, C001-TS-02081, C001-TS-02082 | unit | `crates/oxigent-model/tests/request.rs` | One golden JSON request body per scenario | `OS3` | C001-T-014 |
| C001-TC-013 | C001-TS-02040 | C001-TS-02041, C001-TS-02042, C001-TS-02043, C001-TS-02044, C001-TS-02045, C001-TS-02046, C001-TS-02047, C001-TS-02048, C001-TS-02049, C001-TS-02052, C001-TS-02053, C001-TS-02071, C001-TS-02073, C001-TS-02074, C001-TS-02083 | integration | `crates/oxigent-model/tests/retry.rs` | Scripted 429, 500, 529, connection resets and `retry-after` values | `OS3`, `mock-api`, `paused-clock` | C001-T-015 |
| C001-TC-014 | C001-TS-02059 | C001-TS-02060, C001-TS-02061, C001-TS-02062, C001-TS-02063, C001-TS-02064, C001-TS-02065, C001-TS-02066, C001-TS-02067 | unit | `crates/oxigent-model` modules `usage`, `cost` | Usage blocks keyed by response ID; model-table prices | `OS3` | C001-T-016 |
| C001-TC-015 | C001-TS-02004 | C001-TS-02005, C001-TS-02006, C001-TS-02007, C001-TS-02011, C001-TS-02012, C001-TS-02013, C001-TS-02068, C001-TS-02069 | integration | `crates/oxigent-core/tests/credential.rs` | Precedence table; environment set per test through the merged session environment, never the process environment | `OS3`, `mock-api` | C001-T-017 |
| C001-TC-016 | C001-TS-01086 | C001-TS-01087, C001-TS-01088, C001-TS-01089, C001-TS-01090, C001-TS-01097, C001-TS-01098, C001-TS-01099, C001-TS-01100, C001-TS-01103 | integration | `crates/oxigent` modules `error`, `diagnostics`; `crates/oxigent-core` module `diagnostics` | `test-tools` recording sink; signature-sheet check of C001-T-008; standard error of a child test binary for C001-TS-01100 | `OS3`, `mock-model` | C001-T-018 |
| C001-TC-017 | C001-TS-01001 | C001-TS-01002, C001-TS-01005, C001-TS-01031, C001-TS-01036, C001-TS-01037, C001-TS-01038, C001-TS-01039, C001-TS-01049, C001-TS-01050, C001-TS-01051, C001-TS-01052, C001-TS-01053, C001-TS-01054, C001-TS-01056, C001-TS-01102 | integration | `crates/oxigent-core/tests/session_stream.rs` | Scripted sessions of one to three turns; two concurrent queries | `OS3`, `mock-model` | C001-T-019, C001-T-006 |
| C001-TC-018 | C001-TS-03001 | C001-TS-03002, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03007, C001-TS-03008, C001-TS-03009, C001-TS-03044, C001-TS-03045 | integration | `crates/oxigent-core/tests/tool_schema.rs` | 2020-12 and draft-07 schemas, an unknown `$schema`, an external `$ref` (refused without network or file access, C001-ADR-004 item 5), a look-around pattern | `OS3`, `mock-model` | C001-T-020 |
| C001-TC-019 | C001-TS-03024 | — | integration | `crates/oxigent-it` modules `tools`, `handlers`, `sink` | `test-tools` self-tests | `OS3`, `paused-clock` | C001-T-021 |
| C001-TC-020 | C001-TS-03010 | C001-TS-03011, C001-TS-03012, C001-TS-03013, C001-TS-03014, C001-TS-03015, C001-TS-03016, C001-TS-03017, C001-TS-03018, C001-TS-03022, C001-TS-03023, C001-TS-03024, C001-TS-03032, C001-TS-03033, C001-TS-03036 | integration | `crates/oxigent-core/tests/dispatch.rs` | `test-tools` delayed, panicking and failing tools; cancellation probe | `OS3`, `mock-model`, `paused-clock` | C001-T-022 |
| C001-TC-021 | C001-TS-01006 | C001-TS-01007, C001-TS-01008, C001-TS-01009, C001-TS-01010, C001-TS-01011, C001-TS-01012, C001-TS-01013, C001-TS-01014, C001-TS-01016, C001-TS-01017, C001-TS-01018, C001-TS-01019, C001-TS-01020, C001-TS-01040, C001-TS-01041, C001-TS-02038, C001-TS-02039, C001-TS-02050, C001-TS-02051, C001-TS-02072 | integration | `crates/oxigent-core/tests/turn_loop.rs` | `sse` per stop reason; thinking blocks with signatures | `OS3`, `mock-model` | C001-T-023 |
| C001-TC-022 | C001-TS-01044 | C001-TS-01045, C001-TS-01046, C001-TS-01047, C001-TS-01048 | integration | `crates/oxigent-core/tests/partial_messages.rs` | `sse` delta kinds, unknown events, cut streams | `OS3`, `mock-model` | C001-T-024 |
| C001-TC-023 | C001-TS-02026 | C001-TS-02027, C001-TS-02028, C001-TS-02029, C001-TS-02030, C001-TS-02031, C001-TS-02032 | integration | `crates/oxigent-core/tests/fallback.rs` | Refusal stop reason; persistent overload | `OS3`, `mock-model`, `paused-clock` | C001-T-025 |
| C001-TC-024 | C001-TS-1005 | C001-TS-1006, C001-TS-1007, C001-TS-1008, C001-TS-1048, C001-TS-1049, C001-TS-1050, C001-TS-1051, C001-TS-1052, C001-TS-1053, C001-TS-1054, C001-TS-1055 | integration | `crates/oxigent-core/tests/context_account.rs` | Context windows of the model table; configured thresholds | `OS3`, `mock-model` | C001-T-026 |
| C001-TC-025 | C001-TS-01091 | C001-TS-01092, C001-TS-01093, C001-TS-01094, C001-TS-01095, C001-TS-01096 | integration | `crates/oxigent/tests/facade.rs`; compile-fail case in `crates/oxigent/tests/ui/` | `workspace` relative and missing directories | `OS3`, `mock-api` | C001-T-027 |
| C001-TC-026 | C001-TS-01021 | C001-TS-01022, C001-TS-01023, C001-TS-01024, C001-TS-01025, C001-TS-01026, C001-TS-01027, C001-TS-01028, C001-TS-01029, C001-TS-01030, C001-TS-01101, C001-TS-01104, C001-TS-01105, C001-TS-01106 | integration | `crates/oxigent/tests/client_turns.rs`; compile-fail case in `crates/oxigent/tests/ui/` | Base64 PNG, JPEG, GIF and WebP samples; empty and malformed image data | `OS3`, `mock-api` | C001-T-028 |
| C001-TC-027 | C001-TS-01057 | C001-TS-01058, C001-TS-01059, C001-TS-01060, C001-TS-01062, C001-TS-01063, C001-TS-01064, C001-TS-01065, C001-TS-01066, C001-TS-01067, C001-TS-01068, C001-TS-01069 | integration | `crates/oxigent-core/tests/limits.rs` | Scripted usage per response; max-turns and budget values | `OS3`, `mock-model` | C001-T-029 |
| C001-TC-028 | C001-TS-01070 | C001-TS-01071, C001-TS-01072, C001-TS-01073, C001-TS-01074, C001-TS-01075, C001-TS-01076, C001-TS-01077, C001-TS-01078, C001-TS-01079, C001-TS-01080, C001-TS-01081, C001-TS-01082, C001-TS-01083, C001-TS-01084, C001-TS-01085, C001-TS-01107, C001-TS-01108 | integration | `crates/oxigent/tests/interrupt.rs` | `test-tools` delayed tool; clones of one `Client` | `OS3`, `mock-api`, `paused-clock` | C001-T-030 |

### 4.3 C001-M-03 Permissions, settings and workspace trust
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-029 | C001-TS-0808 | C001-TS-0809, C001-TS-0837 | integration | `crates/oxigent-core/tests/store.rs` | `workspace`; project-key vectors; two concurrent writers; umask 0022 | `OS3` (mode bits `unix`) | C001-T-031 |
| C001-TC-030 | C001-TS-0801 | C001-TS-0802, C001-TS-0803, C001-TS-0804, C001-TS-0805, C001-TS-0806, C001-TS-0807, C001-TS-0810, C001-TS-0823, C001-TS-0824 | integration | `crates/oxigent-core/tests/settings_sources.rs` | `workspace` settings layers; Claude Code files made read-only to prove no write | `OS3` | C001-T-032 |
| C001-TC-031 | C001-TS-0821 | C001-TS-0822, C001-TS-0825, C001-TS-0826, C001-TS-0827, C001-TS-0854 | integration | `crates/oxigent-core/tests/settings_validate.rs` | `schemas` (`settings.schema.json`); one file per invalid-entry kind | `OS3` | C001-T-033 |
| C001-TC-032 | C001-TS-0812 | C001-TS-0813, C001-TS-0814, C001-TS-0815, C001-TS-0816, C001-TS-0817, C001-TS-0818, C001-TS-0819, C001-TS-0820, C001-TS-0828, C001-TS-0847 | integration | `crates/oxigent-core/tests/settings_merge.rs` | Precedence and list cases; snapshot of the host environment before and after | `OS3` | C001-T-034 |
| C001-TC-033 | C001-TS-0833 | C001-TS-0834, C001-TS-0835, C001-TS-0836, C001-TS-0838, C001-TS-0839, C001-TS-0840, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0851, C001-TS-0852, C001-TS-0853, C001-TS-0855 | integration | `crates/oxigent-core/tests/trust.rs` | `test-tools` recording trust handler; `schemas` (`trust-record.schema.json`); a folder reached through a link | `OS3` | C001-T-035 |
| C001-TC-034 | C001-TS-0829 | C001-TS-0830, C001-TS-0831, C001-TS-0832, C001-TS-0843, C001-TS-0848, C001-TS-0849 | integration | `crates/oxigent-core/tests/sensitive_keys.rs` | Each sensitive key in each project layer; trusted and untrusted runs | `OS3` | C001-T-036 |
| C001-TC-035 | C001-TS-0722 | C001-TS-0728, C001-TS-0729, C001-TS-0732, C001-TS-0733, C001-TS-0734 | unit | `crates/oxigent-core/tests/rule_grammar.rs` | Grammar table; `proptest` arbitrary strings (no panic) | `OS3` | C001-T-037 |
| C001-TC-036 | C001-TS-0748 | C001-TS-0749, C001-TS-0750, C001-TS-0751, C001-TS-0784, C001-TS-0785, C001-TS-0786, C001-TS-0799 | unit | `crates/oxigent-core/tests/path_patterns.rs` | Pattern table; linked directories; `proptest` for the translator | `OS3`; C001-TS-0784 example blocks `fs-ci` and `fs-cs`; C001-TS-0786 `fs-ci` | C001-T-038 |
| C001-TC-037 | C001-TS-0735 | C001-TS-0736, C001-TS-0737, C001-TS-0738, C001-TS-0739, C001-TS-0740, C001-TS-0741, C001-TS-0742, C001-TS-0743 | unit | `crates/oxigent-core/tests/bash_rules.rs` | Command table; differential check against `bash -c 'printf "%s\n" …'`; `proptest` | `OS3` | C001-T-039 |
| C001-TC-038 | C001-TS-0744 | C001-TS-0745, C001-TS-0746, C001-TS-0747 | unit | `crates/oxigent-core/tests/bash_readonly.rs` | Read-only command set; network commands; redirection targets | `OS3` | C001-T-040 |
| C001-TC-039 | C001-TS-0752 | C001-TS-0753, C001-TS-0754, C001-TS-0755, C001-TS-0756, C001-TS-0757, C001-TS-0758, C001-TS-0759, C001-TS-0760, C001-TS-0761, C001-TS-0787 | integration | `crates/oxigent-core/tests/working_dirs.rs` | `workspace` with added directories and protected names | `OS3`; C001-TS-0787 example blocks `fs-ci` and `fs-cs` | C001-T-041 |
| C001-TC-040 | C001-TS-0701 | C001-TS-0702, C001-TS-0703, C001-TS-0704, C001-TS-0705, C001-TS-0706, C001-TS-0707, C001-TS-0708, C001-TS-0709, C001-TS-0710, C001-TS-0711, C001-TS-0712, C001-TS-0713, C001-TS-0714, C001-TS-0715, C001-TS-0716, C001-TS-0717, C001-TS-0718, C001-TS-0719, C001-TS-0720, C001-TS-0721 | integration | `crates/oxigent-core/tests/modes.rs` | Each mode with and without the bypass opt-in | `OS3`; C001-TS-0714 `linux-root` | C001-T-042 |
| C001-TC-041 | C001-TS-0723 | C001-TS-0724, C001-TS-0725, C001-TS-0726, C001-TS-0727, C001-TS-0730, C001-TS-0731, C001-TS-0782, C001-TS-0783, C001-TS-0792, C001-TS-03028 | integration | `crates/oxigent-core/tests/decision_order.rs`; C001-TS-03028 in `crates/oxigent-core/tests/dispatch.rs` | Rules in every layer; denial records | `OS3`, `mock-model` | C001-T-043 |
| C001-TC-042 | C001-TS-0603 | C001-TS-0604, C001-TS-0605, C001-TS-0606, C001-TS-0607, C001-TS-0608, C001-TS-0609, C001-TS-0610, C001-TS-0611, C001-TS-0612, C001-TS-0613, C001-TS-0614 | integration | `crates/oxigent-core/tests/web_rules.rs` | Stub web tool; the recording connector asserts no connection attempt before approval | `OS3`, `mock-model`, `test-connector` | C001-T-044 |
| C001-TC-043 | C001-TS-0763 | C001-TS-0764, C001-TS-0765, C001-TS-0766, C001-TS-0767, C001-TS-0768, C001-TS-0769, C001-TS-0770, C001-TS-0771, C001-TS-0788, C001-TS-0789, C001-TS-0793, C001-TS-0794 | integration | `crates/oxigent-core/tests/callback.rs` | `test-tools` recording permission handler with scripted answers and changed inputs | `OS3`, `mock-model` | C001-T-045 |
| C001-TC-044 | C001-TS-0772 | C001-TS-0773, C001-TS-0774, C001-TS-0775, C001-TS-0776, C001-TS-0777, C001-TS-0778, C001-TS-0779, C001-TS-0780, C001-TS-0781, C001-TS-0790, C001-TS-0791, C001-TS-0795, C001-TS-0796, C001-TS-0797, C001-TS-0798 | integration | `crates/oxigent-core/tests/updates.rs` | Updates per destination; two concurrent saves | `OS3` | C001-T-046 |
| C001-TC-045 | C001-TS-0844 | C001-TS-0845, C001-TS-0846 | integration | `crates/oxigent-core/tests/reload.rs` | Settings edited between turns; a broken file; session overlays; after C001-T-100 an `env` entry introducing an unsupported proxy value (§10) | `OS3`, `mock-model` | C001-T-047 |

### 4.4 C001-M-04 Built-in tools
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-046 | C001-TS-0513 | C001-TS-0536, C001-TS-0537, C001-TS-0539, C001-TS-0540, C001-TS-0542, C001-TS-0544, C001-TS-0546, C001-TS-0552 | integration | `crates/oxigent-core/tests/shell_location.rs` | `SHELL` values; a portable Git copy; a fake WSL launcher first on `PATH` | `OS3`; C001-TS-0513 and C001-TS-0544 `unix`; the others `win-gb` (C001-TS-0546 block "Git Bash found") | C001-T-048 |
| C001-TC-047 | C001-TS-0538 | C001-TS-0541, C001-TS-0543, C001-TS-0545, C001-TS-0546 | integration | `crates/oxigent-core/tests/shell_location.rs` (`nogitbash_` group) | A configured path without `bash.exe`; the WSL launcher first on `PATH` | `win-nogb` (C001-TS-0546 block "Bash not offered") | C001-T-048 |
| C001-TC-048 | C001-TS-0505 | C001-TS-0534, C001-TS-0535, C001-TS-0551 | integration | `crates/oxigent-core/tests/process_tree.rs` | Shell with two sleeping children, a stopped child, a SIGTERM-ignoring child; PID existence checks | `OS3`; C001-TS-0551 `unix` | C001-T-049 |
| C001-TC-049 | C001-TS-02014 | C001-TS-02015, C001-TS-02017, C001-TS-02018, C001-TS-02019, C001-TS-02020, C001-TS-02021, C001-TS-02022, C001-TS-02084 | integration | `crates/oxigent-core/tests/key_helper.rs` | `helpers`; scripted 401 from `mock-api` | `OS3`, `mock-api`, `paused-clock` for the slow-helper warning | C001-T-050 |
| C001-TC-050 | C001-TS-0501 | C001-TS-0502, C001-TS-0503, C001-TS-0504, C001-TS-0507, C001-TS-0510, C001-TS-0511, C001-TS-0512, C001-TS-03039, C001-TS-03040, C001-TS-03048 | integration | `crates/oxigent-tools/tests/bash_run.rs` | Commands with exit codes, standard error, large output; short timeouts | `OS3` | C001-T-051 |
| C001-TC-051 | C001-TS-0506 | C001-TS-0508 | integration | `crates/oxigent-tools/tests/bash_run.rs` (`#[ignore = "slow"]`) | Real 120 000 ms default timeout and the 600 000 ms cap | `scheduled` on `OS3` | C001-T-051 |
| C001-TC-052 | C001-TS-0514 | C001-TS-0515, C001-TS-0516, C001-TS-0517, C001-TS-0518, C001-TS-0519, C001-TS-0521, C001-TS-0522, C001-TS-0523, C001-TS-0524, C001-TS-0547, C001-TS-0548, C001-TS-0549, C001-TS-0550 | integration | `crates/oxigent-tools/tests/bash_state.rs` | `workspace` with `sub`, added directory, sibling `proj-evil`, symbolic links; `~/.bashrc` and `~/.zshrc` | `OS3`; C001-TS-0515, C001-TS-0548, C001-TS-0550 `unix`; C001-TS-0547 `win-gb`; C001-TS-0549 `fs-ci` | C001-T-052 |
| C001-TC-053 | C001-TS-0525 | C001-TS-0526, C001-TS-0527, C001-TS-0528, C001-TS-0529, C001-TS-0530, C001-TS-0531, C001-TS-0532, C001-TS-0533, C001-TS-0553, C001-TS-0554, C001-TS-0555, C001-TS-0556 | integration | `crates/oxigent-tools/tests/bash_env.rs` | `env` option and `env` settings key overlays; NUL and `=` in entries | `OS3` | C001-T-053 |
| C001-TC-054 | C001-TS-03019 | C001-TS-03020, C001-TS-03021, C001-TS-03037, C001-TS-03038, C001-TS-03041, C001-TS-03042, C001-TS-03043, C001-TS-03047, C001-TS-03049 | integration | `crates/oxigent-core/tests/spill.rs` | Oversized tool results; images of supported and unsupported media types | `OS3`, `mock-model` | C001-T-054 |
| C001-TC-055 | C001-TS-0401 | C001-TS-0402, C001-TS-0403, C001-TS-0404, C001-TS-0405, C001-TS-0406, C001-TS-0407, C001-TS-0408, C001-TS-0409, C001-TS-0419, C001-TS-0420, C001-TS-0421, C001-TS-0422, C001-TS-0423, C001-TS-0424, C001-TS-0425, C001-TS-0426, C001-TS-0427, C001-TS-0428, C001-TS-0429 | integration | `crates/oxigent-tools/tests/read.rs` | `encodings`; binary-extension list samples | `OS3` | C001-T-055 |
| C001-TC-056 | C001-TS-0410 | C001-TS-0411, C001-TS-0412, C001-TS-0413, C001-TS-0414, C001-TS-0415, C001-TS-0416, C001-TS-0417, C001-TS-04501, C001-TS-04502, C001-TS-04503, C001-TS-04504, C001-TS-04505 | integration | `crates/oxigent-tools/tests/read_limits.rs` | Generated files of 1 MB, 400 KB, 5 000 lines; remaining-space values set through the context account | `OS3` | C001-T-056 |
| C001-TC-057 | C001-TS-0430 | C001-TS-0431, C001-TS-0432, C001-TS-0433, C001-TS-0434, C001-TS-0435, C001-TS-0436, C001-TS-0437, C001-TS-0438, C001-TS-0439, C001-TS-0440, C001-TS-0441, C001-TS-0442, C001-TS-0443, C001-TS-0444, C001-TS-0445, C001-TS-0446, C001-TS-0447, C001-TS-0448 | integration | `crates/oxigent-tools/tests/write.rs` | `encodings`; read state per canonical path | `OS3` | C001-T-057 |
| C001-TC-058 | C001-TS-0449 | C001-TS-0450, C001-TS-0451, C001-TS-0452, C001-TS-0453, C001-TS-0454, C001-TS-0455, C001-TS-0456, C001-TS-0457, C001-TS-0458, C001-TS-0460, C001-TS-0461, C001-TS-0462, C001-TS-0463, C001-TS-0464, C001-TS-0465, C001-TS-0466, C001-TS-0467, C001-TS-0468, C001-TS-0469 | integration | `crates/oxigent-tools/tests/edit.rs` | `encodings`; counted and uncounted shell reads | `OS3` | C001-T-058 |
| C001-TC-059 | C001-TS-0470 | C001-TS-0471, C001-TS-0472, C001-TS-0473, C001-TS-0475, C001-TS-0476, C001-TS-0477, C001-TS-0478, C001-TS-0762 | integration | `crates/oxigent-tools/tests/glob.rs` | `search-tree` | `OS3` | C001-T-059 |
| C001-TC-060 | C001-TS-0479 | C001-TS-0480, C001-TS-0481, C001-TS-0487, C001-TS-0488, C001-TS-0489, C001-TS-0490, C001-TS-0494, C001-TS-0495, C001-TS-0496, C001-TS-0497, C001-TS-04507, C001-TS-04508, C001-TS-04509 | integration | `crates/oxigent-tools/tests/grep_core.rs` | `search-tree`; a backtracking-prone pattern; `PATH` without `rg` | `OS3` | C001-T-060 |
| C001-TC-061 | C001-TS-0482 | C001-TS-0483, C001-TS-0484, C001-TS-0485, C001-TS-0486, C001-TS-0491, C001-TS-0492, C001-TS-0493 | integration | `crates/oxigent-tools/tests/grep_output.rs` | `search-tree`; golden outputs per mode | `OS3` | C001-T-061 |
| C001-TC-062 | C001-TS-0623 | C001-TS-0624, C001-TS-0625, C001-TS-0626, C001-TS-0627, C001-TS-0652, C001-TS-0653, C001-TS-0654, C001-TS-0661, C001-TS-0662, C001-TS-0663, C001-TS-0668, C001-TS-0669, C001-TS-0670, C001-TS-0671 | integration | `crates/oxigent-tools/tests/web_fetch_net.rs` | `net` table; rebinding resolver for C001-TS-0654 | `OS3`, `test-connector`, `mock-model` | C001-T-062 |
| C001-TC-063 | C001-TS-0628 | C001-TS-0629, C001-TS-0630, C001-TS-0655, C001-TS-0656, C001-TS-0664, C001-TS-0665, C001-TS-0666, C001-TS-0667 | integration | `crates/oxigent-tools/tests/web_fetch_redirect_proxy.rs` | `net` redirect chains and recording proxy | `OS3`, `test-connector`, `mock-model` | C001-T-063 |
| C001-TC-064 | C001-TS-0631 | — | integration | `crates/oxigent-tools/tests/web_fetch_redirect_proxy.rs` (`#[ignore = "slow"]`) | A local server that never finishes the body; real 300 s deadline | `scheduled` on `linux`, `test-connector` | C001-T-063 |
| C001-TC-065 | C001-TS-0616 | C001-TS-0617, C001-TS-0618, C001-TS-0619, C001-TS-0620, C001-TS-0621, C001-TS-0622, C001-TS-0632, C001-TS-0633, C001-TS-0634, C001-TS-0635, C001-TS-0636, C001-TS-0638, C001-TS-0639, C001-TS-0640, C001-TS-0657, C001-TS-0658, C001-TS-0659, C001-TS-0660 | integration | `crates/oxigent-tools/tests/web_fetch_tool.rs` | `markdown`; `net` pages per media type and status | `OS3`, `test-connector`, `mock-model`; C001-TS-0638 and C001-TS-0639 `paused-clock` | C001-T-064 |
| C001-TC-066 | C001-TS-0601 | C001-TS-0602, C001-TS-0641, C001-TS-0642, C001-TS-0643, C001-TS-0644, C001-TS-0645, C001-TS-0646, C001-TS-0647, C001-TS-0648, C001-TS-0649, C001-TS-0651 | integration | `crates/oxigent-tools/tests/web_search.rs` | Scripted server-side search results; 201 calls in one response | `OS3`, `mock-model` | C001-T-065 |
| C001-TC-067 | C001-TS-03025 | C001-TS-03026, C001-TS-03027, C001-TS-03029, C001-TS-03030, C001-TS-03031, C001-TS-03034, C001-TS-0498 | integration | `crates/oxigent/tests/tool_set.rs` | Built-in schemas of C001-IF-013 compiled once; versioned descriptions | `OS3` (C001-TS-0498 per platform, also in `win-nogb`) | C001-T-066 |

### 4.5 C001-M-05 Sessions, compaction and prompts
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-068 | C001-TS-0901 | C001-TS-0902, C001-TS-0903, C001-TS-0904, C001-TS-0905, C001-TS-0906, C001-TS-0907, C001-TS-0908, C001-TS-0909, C001-TS-0910, C001-TS-0911 | integration | `crates/oxigent-core/tests/transcript.rs` | `schemas` (`transcript-record.schema.json`) | `OS3`, `mock-model` | C001-T-067 |
| C001-TC-069 | C001-TS-0912 | C001-TS-0913, C001-TS-0914, C001-TS-0915, C001-TS-0923, C001-TS-0924, C001-TS-0925, C001-TS-0926, C001-TS-0927, C001-TS-0936, C001-TS-0937, C001-TS-0938 | integration | `crates/oxigent-core/tests/session_lookup.rs` | Two processes on one session; Claude Code session files present | `OS3`, `mock-model` | C001-T-068 |
| C001-TC-070 | C001-TS-0916 | C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0921, C001-TS-0922, C001-TS-0940, C001-TS-0941, C001-TS-0942, C001-TS-0943, C001-TS-0944, C001-TS-0945 | integration | `crates/oxigent-core/tests/resume.rs` | Sessions recorded in one directory and resumed from another; recorded directory removed or changed | `OS3`, `mock-model` | C001-T-069 |
| C001-TC-071 | C001-TS-0928 | C001-TS-0929, C001-TS-0930, C001-TS-0931 | integration | `crates/oxigent-core/tests/fork.rs` | A recorded session to fork | `OS3`, `mock-model` | C001-T-070 |
| C001-TC-072 | C001-TS-0932 | C001-TS-0933, C001-TS-0934, C001-TS-0935 | integration | `crates/oxigent-core/tests/persistence_off.rs` | Persistence off; spill directory per query | `OS3`, `mock-model` | C001-T-071 |
| C001-TC-073 | C001-TS-1101 | C001-TS-1102, C001-TS-1103, C001-TS-1104, C001-TS-1105, C001-TS-1106, C001-TS-1107, C001-TS-1108, C001-TS-1109, C001-TS-1110, C001-TS-1111, C001-TS-1132 | integration | `crates/oxigent-core/tests/system_prompt.rs` | Golden system prompts per option set; environment block with fixed date and platform | `OS3`, `mock-model` | C001-T-072 |
| C001-TC-074 | C001-TS-1112 | C001-TS-1113, C001-TS-1114, C001-TS-1115, C001-TS-1116, C001-TS-1117, C001-TS-1118, C001-TS-1119, C001-TS-1120, C001-TS-1121, C001-TS-1122, C001-TS-1123, C001-TS-1124, C001-TS-1125, C001-TS-1126, C001-TS-1127, C001-TS-1128, C001-TS-1129, C001-TS-1130, C001-TS-1131, C001-TS-1133, C001-TS-1134, C001-TS-1135 | integration | `crates/oxigent-core/tests/project_context.rs` | CLAUDE.md files at every level, comments, subdirectory files, malformed files | `OS3`, `mock-model` | C001-T-073 |
| C001-TC-075 | C001-TS-1001 | C001-TS-1002, C001-TS-1003, C001-TS-1004, C001-TS-1009, C001-TS-1010, C001-TS-1011, C001-TS-1012, C001-TS-1013, C001-TS-1014, C001-TS-1015, C001-TS-1016, C001-TS-1033, C001-TS-1034, C001-TS-1035 | integration | `crates/oxigent-core/tests/compaction.rs` | Scripted usage crossing the threshold; summary responses | `OS3`, `mock-model` | C001-T-074 |
| C001-TC-076 | C001-TS-1017 | C001-TS-1018, C001-TS-1019, C001-TS-1020, C001-TS-1021, C001-TS-1022, C001-TS-1023, C001-TS-1024, C001-TS-1025, C001-TS-1026, C001-TS-1027, C001-TS-1028, C001-TS-1029, C001-TS-1030, C001-TS-1031, C001-TS-1032 | integration | `crates/oxigent-core/tests/compaction_rebuild.rs` | Recent files read and written before compaction | `OS3`, `mock-model` | C001-T-075 |
| C001-TC-077 | C001-TS-1036 | C001-TS-1037, C001-TS-1038, C001-TS-1039, C001-TS-1040, C001-TS-1041, C001-TS-1042, C001-TS-1043, C001-TS-1044, C001-TS-1045, C001-TS-1046, C001-TS-1047 | integration | `crates/oxigent-core/tests/compaction_failures.rs` | Prompt-too-long responses; failing summary requests | `OS3`, `mock-model` | C001-T-076 |

### 4.6 C001-M-06 CLI app
| TC | TS | Further TS | Level | Location | Data | Environment | Task |
|---|---|---|---|---|---|---|---|
| C001-TC-078 | C001-TS-1201 | — | e2e | `crates/oxigent-it/tests/cli_harness.rs` | Echo binary; skeleton `oxigent` binary | `OS3`, `pty`, `mock-api` | C001-T-077 |
| C001-TC-079 | C001-TS-1250 | C001-TS-1251, C001-TS-1252, C001-TS-1253, C001-TS-1254, C001-TS-1255, C001-TS-1256, C001-TS-1257, C001-TS-1258, C001-TS-1259, C001-TS-1260, C001-TS-1261, C001-TS-1262, C001-TS-1263, C001-TS-1264, C001-TS-1282, C001-TS-1309 | e2e | `crates/oxigent-cli/tests/args.rs` (unit and property); `crates/oxigent-it/tests/cli_args.rs` (binary) | Every flag, grouped short flags, `--flag=value`, `--`, non-UTF-8 arguments on Windows | `OS3`, `mock-api` | C001-T-078 |
| C001-TC-080 | C001-TS-1201 | C001-TS-1202, C001-TS-1203, C001-TS-1204, C001-TS-1205, C001-TS-1206, C001-TS-1207, C001-TS-1208, C001-TS-1209, C001-TS-1210, C001-TS-1211, C001-TS-1212, C001-TS-1213, C001-TS-1292, C001-TS-0811, C001-TS-1305, C001-TS-1307, C001-TS-1322, C001-TS-1323 | e2e | `crates/oxigent-it/tests/cli_single_turn.rs` | `workspace` app settings layers; `net` for C001-TS-1322 | `OS3`, `mock-api`; C001-TS-1305 `win-gb`; C001-TS-1307 blocks `win-gb` and `unix`; C001-TS-1322 `test-connector` binary | C001-T-079 |
| C001-TC-081 | C001-TS-1306 | — | e2e | `crates/oxigent-it/tests/cli_single_turn.rs` (`nogitbash_` group) | `OXIGENT_GIT_BASH_PATH` naming no file | `win-nogb`, `mock-api` | C001-T-079 |
| C001-TC-082 | C001-TS-1283 | C001-TS-1284, C001-TS-1285, C001-TS-1286, C001-TS-1287, C001-TS-1288 | e2e | `crates/oxigent-it/tests/cli_piped.rs` | Piped inputs of 0, 10 485 760 and 10 485 761 bytes; an endless stream | `OS3`, `mock-api` | C001-T-080 |
| C001-TC-083 | C001-TS-1214 | C001-TS-1215, C001-TS-1216, C001-TS-1217, C001-TS-1218, C001-TS-1219, C001-TS-1220, C001-TS-1221, C001-TS-1222, C001-TS-1223, C001-TS-1224, C001-TS-1225, C001-TS-1293 | e2e | `crates/oxigent-it/tests/cli_json.rs` | `schemas` (`cli-json-result.schema.json`, `cli-jsonl-record.schema.json`); every record of every run validated (C001-NFR-011) | `OS3`, `mock-api`, `pty` | C001-T-081 |
| C001-TC-084 | C001-TS-1301 | C001-TS-1302, C001-TS-1303, C001-TS-1304, C001-TS-1320, C001-TS-1321 | e2e | `crates/oxigent-cli/tests/escape.rs` (unit and property); `crates/oxigent-it/tests/cli_escape.rs` | Character classes of C001-IF-004 | `OS3`, `mock-api`, `pty`; C001-TS-1303 `unix` | C001-T-082 (escape module, unit and property tests); extended by C001-T-106 (C001-TS-1301, C001-TS-1302, C001-TS-1304), C001-T-086 (C001-TS-1303), C001-T-087 (C001-TS-1320, C001-TS-1321) |
| C001-TC-085 | C001-TS-1311 | C001-TS-1312, C001-TS-1313, C001-TS-1326, C001-TS-1327, C001-TS-1328, C001-TS-1329, C001-TS-1330, C001-TS-1331, C001-TS-1332, C001-TS-1333 | e2e | `crates/oxigent-it/tests/cli_terminal.rs`; `crates/oxigent-cli` module `terminal` | Control sequences per example; bytes written before process start; unit test of the Windows clause with injected console-mode results (see §5) | `OS3`, `mock-api`, `pty` | C001-T-083 (terminal module unit test, C001-TS-1331, C001-TS-1332); extended by C001-T-084 (C001-TS-1329), C001-T-106 (C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333), C001-T-086 (C001-TS-1313, C001-TS-1328), C001-T-088 (C001-TS-1330) |
| C001-TC-086 | C001-TS-1226 | C001-TS-1227, C001-TS-1228, C001-TS-1229, C001-TS-1230, C001-TS-1231, C001-TS-1232, C001-TS-1233, C001-TS-1294, C001-TS-1295, C001-TS-1310, C001-TS-1314, C001-TS-1324 | e2e | `crates/oxigent-it/tests/cli_conversation.rs` | Lines typed before, during and after turns | `OS3`, `mock-api`, `pty` | C001-T-084 |
| C001-TC-087 | C001-TS-1234 | C001-TS-1235, C001-TS-1236, C001-TS-1237, C001-TS-1238, C001-TS-1239, C001-TS-1240, C001-TS-1276, C001-TS-1277, C001-TS-1278, C001-TS-1279, C001-TS-1296, C001-TS-1316, C001-TS-1317, C001-TS-1318 | e2e | `crates/oxigent-it/tests/cli_permission.rs` | Calls that need approval; half-attached terminals; piped "y" | `OS3`, `mock-api`, `pty`; C001-TS-1318 `unix` | C001-T-085 |
| C001-TC-088 | C001-TS-1241 | C001-TS-1242, C001-TS-1243, C001-TS-1244, C001-TS-1246, C001-TS-1247, C001-TS-1248, C001-TS-1249, C001-TS-1297, C001-TS-1298, C001-TS-1299, C001-TS-1300, C001-TS-1319 | e2e | `crates/oxigent-it/tests/cli_trust.rs` | Each sensitive key; trust record present and absent; folder reached through a link | `OS3`, `mock-api`, `pty` | C001-T-086 |
| C001-TC-089 | C001-TS-1265 | C001-TS-1266, C001-TS-1267, C001-TS-1268, C001-TS-1269, C001-TS-1270, C001-TS-1271, C001-TS-1272, C001-TS-1273, C001-TS-1274, C001-TS-1275, C001-TS-1308, C001-TS-1325 | e2e | `crates/oxigent-it/tests/cli_sessions.rs` | Recorded sessions; session IDs with path characters; a removed recorded folder | `OS3`, `mock-api` | C001-T-087 |
| C001-TC-090 | C001-TS-1280 | C001-TS-1281, C001-TS-1289, C001-TS-1290, C001-TS-1291 | e2e | `crates/oxigent-it/tests/cli_signals.rs` | Signals and console control events from `pty`; Bash command with children | `OS3`, `mock-api`, `pty` | C001-T-088 |

### 4.7 C001-M-07 Hardening, NFR evidence and release readiness
| TC | TS | Further TS | Level | Location | Data | Environment | Task | Executor |
|---|---|---|---|---|---|---|---|---|
| C001-TC-091 | C001-TS-1001 | C001-TS-03032 | integration | `crates/oxigent-core/benches/agent_step.rs` (criterion benchmark) | Scenarios (a) and (b) of C001-NFR-001 from C001-M-02 (information only), (c) and (d) with persistence and three settings layers from C001-T-089; no-op tools; zero model latency | `bench` job: gate on `linux` from C001-T-089 on, macOS and Windows for information | C001-T-104; extended by C001-T-089 | CI `bench` job |
| C001-TC-092 | C001-TS-01071 | C001-TS-01077, C001-TS-0534, C001-TS-1280, C001-TS-1289 | integration | `crates/oxigent-it/tests/nfr002_latency.rs` (release build) | Bash call with two children sleeping 60 s; 50 runs per variant | `nfr` job on `OS3`, `mock-model`, `pty` | C001-T-090 | CI `nfr` job |
| C001-TC-093 | C001-TS-02001 | C001-TS-02003, C001-TS-02014 | integration | `crates/oxigent-it/tests/nfr003_canary.rs` | Random canaries per secret kind; `helpers` printing a canary; scanner over every captured output | `OS3`, `mock-model`, `mock-api` | C001-T-091 | CI `test` job |
| C001-TC-094 | C001-TS-0603 | C001-TS-0661, C001-TS-0664 | integration | `crates/oxigent-it/tests/nfr006_network.rs` | `net` table, recording connector and recording proxy; four scripted sessions through the SDK and the CLI | `linux`, `test-connector`, `mock-api` | C001-T-092 | CI `test` job |
| C001-TC-095 | C001-TS-0837 | C001-TS-0911 | integration | `crates/oxigent-it/tests/nfr007_modes.rs` | Scripted session creating transcripts, spill files, saved permissions and the trust record; umask 0022 | `unix`, `mock-model` | C001-T-093 | CI `test` job |
| C001-TC-096 | C001-TS-0922 | C001-TS-0911 | integration | `crates/oxigent-it/tests/nfr008_kill.rs` (release build) | `kill-child`; seeded random kill points; 200 runs per platform | `nfr` job on `OS3`, `mock-model` | C001-T-093 | CI `nfr` job |
| C001-TC-097 | C001-TS-01090 | C001-TS-1130 | unit | `crates/oxigent-it/tests/nfr009_props.rs` | `proptest` generators for settings files, project-context files, transcripts, SSE streams and tool inputs; 10 000 cases each | `linux` | C001-T-094 | CI `test` job |
| C001-TC-098 | C001-TS-01042 | C001-TS-01043 | integration | `.github/workflows/ci.yml` jobs `coverage`, `msrv`, `semver` (CI check over the whole suite) | cargo-llvm-cov per library crate; MSRV toolchain; cargo-semver-checks; the `semver` job also runs C001-TC-001 with its semver step executed | `linux` | C001-T-095 | CI `coverage`, `msrv`, `semver` jobs |
| C001-TC-099 | C001-TS-01015 | C001-TS-01061, C001-TS-02016, C001-TS-02070, C001-TS-03035, C001-TS-03046, C001-TS-04506, C001-TS-0459, C001-TS-0474, C001-TS-0509, C001-TS-0520, C001-TS-0615, C001-TS-0637, C001-TS-0650, C001-TS-0939, C001-TS-1136, C001-TS-1137 | manual | `oracle/` drivers (opt-in oracle); `.github/workflows/oracle.yml` | `oracle-repo`; same pinned model on both sides; Grep golden run against `rg` on `search-tree` | `manual` | C001-T-096; extended by C001-T-107, C001-T-108 | Operator named by P-01 (holds the API key and Claude Code CLI 2.1.332) |
| C001-TC-100 | C001-TS-1009 | C001-TS-1103 | eval | `eval/`; `.github/workflows/eval.yml` | `eval-repos` of §9 | `manual` | C001-T-097; extended by C001-T-109, C001-T-110, C001-T-111, C001-T-112 | Operator named by P-01 (holds the API key and Claude Code CLI 2.1.332) |
| C001-TC-101 | C001-TS-01097 | C001-TS-0908, C001-TS-0423, C001-TS-0742 | unit | `.github/workflows/ci.yml` job `doc` (doctests and link check) | `cargo test --workspace --doc`; link check of the crate documentation against every item of C001-DOD-034 | `linux` | C001-T-098 | CI `doc` job |

## 5. Tag handling
| Tag | Scenarios | Handling |
|---|---|---|
| `@oracle` | 17, all in C001-TC-099 | Never in the default CI. C001-T-096 collects them; each functional task leaves its `@oracle` scenario to it. Each outcome is a match or a parity note in `docs/parity-notes.md` (C001-DOD-013). C001-TS-0509 is also `@slow`; the oracle run tolerates its length. |
| `@assumption` | 36: C001-TS-01104 to C001-TS-01108; C001-TS-02041, C001-TS-02068, C001-TS-02069, C001-TS-02075, C001-TS-02078, C001-TS-02079, C001-TS-02080; C001-TS-04503 to C001-TS-04506; C001-TS-0552, C001-TS-0554; C001-TS-0652, C001-TS-0659, C001-TS-0660, C001-TS-0668, C001-TS-0669; C001-TS-0788, C001-TS-0789, C001-TS-0795 to C001-TS-0798; C001-TS-0940 to C001-TS-0945; C001-TS-1325 | Run in the default CI like every other scenario. Each test function carries the attribute comment `// assumption: <TS-ID>`; the `test` job's summary lists them so that the release record shows which outcomes rest on an assumption. A spec revision that changes an assumption changes the test with it. |
| `@slow` | C001-TS-0506, C001-TS-0508, C001-TS-0631 (C001-TC-051, C001-TC-064) | `#[ignore = "slow"]`; run by the scheduled `slow-tests` job (C001-T-102) weekly and before each milestone tag with `--ignored`. They use real timers because real child processes and sockets are involved. |
| `@test-clock` | C001-TS-0638, C001-TS-0639 | `paused-clock` with the WebFetch cache clock injected; default CI. Other timing tests (retries, slow helper warning, delayed tools) use the same paused clock without a tag. |
| `@mock-model` / `@mock-http` | most of CAP-01 to CAP-03 | Mocked model client (feature `mock`, dev-dependency only, absent from normal builds, C001-T-009) or the mock Messages API server (C001-T-012). |
| `@unix` | C001-TS-0513, C001-TS-0515, C001-TS-0544, C001-TS-0548, C001-TS-0550, C001-TS-0551, C001-TS-1303, C001-TS-1318, one block of C001-TS-1307 | `#[cfg(unix)]`. |
| `@windows-gitbash` | C001-TS-0536, C001-TS-0537, C001-TS-0539, C001-TS-0540, C001-TS-0542, C001-TS-0547, C001-TS-0552, C001-TS-1305, one block each of C001-TS-0546 and C001-TS-1307 | `#[cfg(windows)]`, test names prefixed `gitbash_`; run in the Windows leg of `test`; filtered out in `win-nogb`. |
| `@windows-no-gitbash` | C001-TS-0538, C001-TS-0541, C001-TS-0543, C001-TS-0545, C001-TS-1306, one block of C001-TS-0546 | `#[cfg(windows)]`, test names prefixed `nogitbash_`; run only in `win-nogb` (`cargo test -- nogitbash_`). The job fails when it executed 0 such tests, so a filter error cannot pass silently. |
| `@case-insensitive-fs` / `@case-sensitive-fs` | C001-TS-0549, C001-TS-0786; blocks of C001-TS-0784 and C001-TS-0787 | Each example block is its own test that reads the temp-directory case label of C001-T-002 and skips with a printed reason otherwise; the matrix summary checks that each group ran on at least one leg (Windows, macOS insensitive; Linux sensitive). |

Scenario outlines whose example blocks carry different tags (C001-TS-0546, C001-TS-0784,
C001-TS-0787, C001-TS-1307) become one test function per block, each with its block's tag.

The Windows clause of C001-REQ-1248 (virtual-terminal processing off: no restore sequence) has no
binary-level scenario because ConPTY turns that mode on (note under C001-TS-1332). C001-TC-085
checks it with a unit test of the `terminal` module that injects console-mode results: mode on,
mode off, and query failed. The expected outcome for "query failed" follows the spec in force when
C001-T-083 runs: Q-mintty-01 answers it (restore sequence written, flush best-effort) through the
spec revision of C001-T-100 at the end of C001-M-01 (§10).

## 6. NFR test strategy
| NFR | Test case or job | Method in this plan | Environment | Evidence |
|---|---|---|---|---|
| C001-NFR-001 | C001-TC-091 | criterion with `iter_custom` recording each agent step's duration; release build; persistence on; rules from three settings layers; scenarios (a) to (d) of the NFR; at least 1 000 steps per scenario; a reporter computes p95 per scenario from the raw samples and fails above 5 ms. Scenarios (a) and (b) run from C001-M-02 on for information (C001-T-104); (c), (d), the reporter and the gate come with C001-T-089 | `bench` job, `linux` gate; macOS and Windows for information | C001-DOD-014 |
| C001-NFR-002 | C001-TC-092 | Variants: SDK interrupt, SDK cancel, CLI Ctrl+C, CLI termination signal; 50 runs each; time from the call to the later of the last stream message and the exit of the last PID of the tree (polled every 10 ms); fails when any run exceeds 1 000 ms; real clock | `nfr` job on `OS3` | C001-DOD-015 |
| C001-NFR-003 | C001-TC-093 | Runs and captured outputs as listed in the NFR; diagnostics at the most detailed level; the scanner looks for every canary and every 8-character substring of it | `OS3` | C001-DOD-016; C001-DOD-017 review |
| C001-NFR-004 | `deny` job | `cargo deny check bans` and `cargo tree -i openssl-sys`, `-i native-tls`, `-i aws-lc-sys` print nothing | `linux` | C001-DOD-018 |
| C001-NFR-005 | `deny` job, `audit` job | `cargo deny check advisories` on each pull request; weekly `cargo audit` | `linux` | C001-DOD-019 |
| C001-NFR-006 | C001-TC-094; `deny` job | Per C001-ADR-009 point 6: tests in the unpublished test crate `oxigent-it`; recording connector installed through the hidden function (SDK) or `OXIGENT_TEST_CONNECTOR` (test build of the binary); RFC 5737 addresses routed to local servers; `NO_PROXY` lists the mock server; `HTTP_PROXY`/`HTTPS_PROXY` point to the recording proxy; sessions: web tools denied, one approved WebFetch without and with the proxy opt-in, key-helper credential; assertion: 0 connections and 0 requests to other hosts. The `release-features` step of the `deny` job checks with `cargo tree -e features` that the release binary resolves without `test-connector` | `linux` | C001-DOD-020; C001-DOD-021 review |
| C001-NFR-007 | C001-TC-095 | Walk of `~/.oxigent/` after the scripted session; files 0600, directories 0700 | `unix` | C001-DOD-022 |
| C001-NFR-008 | C001-TC-096 | 200 kill runs per platform (SIGKILL or `TerminateProcess`) at seeded random points; the seed of a failing run is printed and kept as a regression case; resume and compare with the records the child reported | `nfr` job on `OS3` | C001-DOD-023 |
| C001-NFR-009 | C001-TC-097 | 10 000 cases per input kind on every run; kept seeds replayed | `linux` | C001-DOD-024 |
| C001-NFR-010 | `msrv` job (C001-TC-098) | Build and test on the declared `rust-version` | `linux` | C001-DOD-025 |
| C001-NFR-011 | C001-TC-083; harness C001-TC-004 | `jsonschema` per C001-ADR-004 (dev-dependency with `default-features = false`, in-memory retriever, the 50-interfaces schemas registered under their `$id`, format assertions off); every record of the runs named in the NFR validates; one failing record fails the test | `OS3` | C001-DOD-026 |
| C001-NFR-012 | `coverage` job (C001-TC-098) | `cargo llvm-cov --workspace` including the `oxigent-it` tests; gate of 80 % line coverage per library crate from C001-T-095 on; `oxigent-cli` and `oxigent-it` are outside the gate | `linux` | C001-DOD-027 |
| C001-NFR-013 | `metadata` job | `cargo metadata` check of C001-T-002 | `linux` | C001-DOD-028 |
| C001-NFR-014 | `semver` job (C001-TC-098) | cargo-semver-checks from the first publication; "not published" before | `linux` | C001-DOD-029 |
| C001-NFR-015 | `test` and `test-windows-no-gitbash` jobs | Every test case of §4 except C001-TC-091, C001-TC-099 and C001-TC-100 on `OS3`; Bash tool and CLI groups in `win-nogb` per §3 | `OS3`, `win-nogb` | C001-DOD-030 |
| C001-NFR-016 | C001-TC-100 | Scenario set of §9; 3 runs per side; completed on a side with at least 2 of 3; ratio of runtime completions to oracle completions at least 80 %; report with prompt and description versions | `manual` | C001-DOD-031 |

## 7. CI jobs
| Job | Trigger | Platforms | Runs | Required |
|---|---|---|---|---|
| `fmt`, `clippy` | pull request | `linux` | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings` | yes |
| `test` | pull request | `OS3` | `cargo test --workspace --all-targets` and doctests; `oxigent-tools` web tests and `oxigent-it` with `test-connector`; every non-`@oracle`, non-`@slow` test case | yes |
| `test-linux-root` | pull request | `linux` container as user ID 0 | C001-TS-0714 of C001-TC-040 (`linux_root_` test-name prefix); skips with a printed notice until `crates/oxigent-core/tests/modes.rs` exists, then fails when 0 such tests ran | yes |
| `test-windows-no-gitbash` | pull request | `win-nogb` | `nogitbash_` groups; Bash tool and CLI groups asserting shell-not-found | yes |
| `msrv` | pull request | `linux` | build and test on the declared `rust-version` | yes |
| `deny` | pull request | `linux` | `cargo deny check licenses bans advisories sources`; `cargo tree` checks for `aws-lc-sys`, OpenSSL, `native-tls` and `jsonschema` features; step `release-features`: `cargo tree -e features` on the release binary shows no `test-connector` (prints "not yet enabled" until C001-T-092) | yes |
| `coverage` | pull request | `linux` | cargo-llvm-cov report; gate from C001-T-095 on | yes (gate from M-07) |
| `metadata`, `semver`, `doc` | pull request | `linux` | C001-NFR-013 check; cargo-semver-checks and C001-TC-001 with its semver step (from C001-T-095 on); doctests and documentation link check | yes |
| `nfr` | push to the main branch, nightly, manual dispatch before each milestone tag | `OS3` | C001-TC-092 and C001-TC-096 in release builds; each step skips with a printed notice until its test file exists | before a milestone tag |
| `bench` | push to the main branch, manual dispatch before each milestone tag | `linux` gate; macOS and Windows for information | C001-TC-091; skips with a printed notice until the benchmark exists; scenarios (a) and (b) for information from C001-T-104 on; p95 reporter and 5 ms gate from C001-T-089 on | before a milestone tag |
| `audit` | weekly | `linux` | `cargo audit` | alert |
| `slow-tests` | weekly, before each milestone tag | `OS3` (C001-TC-064 on `linux`) | `cargo test -- --ignored` for `@slow` | before a milestone tag |
| `api-smoke` | manual dispatch with secrets | operator runner | `cargo test -p oxigent-it --test real_api_smoke -- --ignored real_api_` (C001-TS-02001 against the real Messages API: one text turn, one custom-tool round); uploads the raw event log with header values redacted; `real_api_web_search` for the C001-AS-04 check of C001-T-065 | once before the C001-M-02 tag; the WebSearch check before the C001-M-04 tag |
| `oracle` | manual dispatch with secrets | operator runner | C001-TC-099 | before the implementation gate |
| `eval` | manual dispatch with secrets | operator runner | C001-TC-100 | before each prompt-changing milestone and the implementation gate |

C001-T-002 creates the pull-request jobs: `fmt`, `clippy`, `test`, `test-linux-root`,
`test-windows-no-gitbash`, `msrv`, `deny` (with the placeholder step `release-features`),
`coverage`, `metadata`, `semver` and `doc`. C001-T-102 creates `nfr`, `bench`, `audit` and
`slow-tests`. C001-T-105 creates `api-smoke`, C001-T-096 `oracle` and C001-T-097 `eval`. Later tasks
change jobs created earlier: C001-T-104 replaces the skip notice of `bench` with scenarios (a) and
(b), C001-T-089 adds the p95 reporter and the gate of `bench`, C001-T-092 switches on the
`release-features` step of `deny`, C001-T-065 adds the ignored test `real_api_web_search` to
`api-smoke`, C001-T-095 makes `coverage` a gate and adds C001-TC-001 to `semver`.

## 8. Entry and exit criteria per milestone
The milestone goals and exit criteria are in `10-strategy.md` §3; the rows below add the test view.
Exits are stated by test-case ranges. A scenario that one milestone's capability defines but a test
case of a later milestone runs counts in that later milestone: C001-TS-0762 (CAP-07) in C001-TC-059
of C001-M-04, C001-TS-0811 (CAP-08) in C001-TC-080 of C001-M-06. A test case that later tasks
extend (§4 Task column) meets its exit only when the extending tasks of the same milestone are done;
C001-TC-091 starts in C001-M-02 (C001-T-104, information only) and counts in the C001-M-07 exit.

| Milestone | Entry | Exit (test view) | Test cases |
|---|---|---|---|
| C001-M-01 | Workspace builds | Every pull-request job of §7 (C001-T-002) green on the skeleton and the jobs of C001-T-102 (`nfr`, `bench`, `audit`, `slow-tests`) green with their skip notices; C001-TC-002 to C001-TC-006 pass on `OS3`; C001-TC-001 passes on `linux` for the message enum (C001-T-018 completes it in C001-M-02, C001-T-095 adds the semver step in C001-M-07); C001-TC-005 and C001-TC-006 record their gate outcome in `docs/dependencies.md`; C001-T-100 done, with every new or adjusted scenario of §10 mapped to its test case | C001-TC-001 to C001-TC-006 |
| C001-M-02 | C001-M-01 exit met, C001-T-100 included; `mock-model`, `mock-api` and `test-tools` built first inside the milestone (C001-T-009, C001-T-012, C001-T-021) | C001-TC-007 to C001-TC-028 pass on `OS3`, C001-TC-009 with the proxy-value scenarios of §10; the `bench` job reports the p95 of scenarios (a) and (b) of C001-TC-091 (information only, C001-T-104); one `api-smoke` run passed against the real API (C001-T-105); key-helper scenarios (C001-TC-049) are not due | C001-TC-007 to C001-TC-028 |
| C001-M-03 | C001-M-02 exit met; C001-T-100 done (M-01 exit) | C001-TC-029 to C001-TC-045 pass on `OS3`, C001-TC-045 with the turn-start reload scenario of §10; `fs-ci` blocks on Windows and macOS, `fs-cs` blocks on Linux, C001-TS-0714 in `test-linux-root` | C001-TC-029 to C001-TC-045 |
| C001-M-04 | C001-M-03 exit met; C001-T-100 done (M-01 exit) | C001-TC-046 to C001-TC-067 pass on `OS3` (C001-TS-0762 in C001-TC-059 included), C001-TC-052, C001-TC-053, C001-TC-063 and C001-TC-065 with their scenarios of §10; C001-TC-047 and the shell-not-found runs pass in `win-nogb`; C001-TC-051 and C001-TC-064 pass in the latest `slow-tests` run; the `api-smoke` WebSearch run of C001-T-065 is recorded or its defect raised | C001-TC-046 to C001-TC-067 |
| C001-M-05 | C001-M-04 exit met | C001-TC-068 to C001-TC-077 pass on `OS3`; `eval` run if a prompt changed (C001-TC-100) | C001-TC-068 to C001-TC-077 |
| C001-M-06 | C001-M-05 exit met; `pty` harness self-test green | C001-TC-078 to C001-TC-090 pass on `OS3` (C001-TS-0811 in C001-TC-080 included; C001-TC-084 and C001-TC-085 with every extending task done), C001-TC-089 with the CLI proxy-value scenario of §10, C001-TC-081 in `win-nogb`; C001-TC-083 validates 100 % of records | C001-TC-078 to C001-TC-090 |
| C001-M-07 | C001-M-06 exit met; operator with API key and Claude Code CLI 2.1.332 named for C001-TC-099 and C001-TC-100 | C001-TC-091 to C001-TC-101 have recorded evidence for C001-DOD-013 to C001-DOD-031; `sdd trace 001` shows TR-08 at 896 of 896 | C001-TC-091 to C001-TC-101 |

A milestone tag also needs the latest `nfr`, `bench` and `slow-tests` runs green for the test
cases already implemented.

## 9. Evaluation scenario set (C001-NFR-016)
Each scenario is a repository snapshot under `eval/scenarios/<label>/`, a one-shot prompt, and a
completion check script that exits 0 on success. Both sides run with the same pinned model, a
fresh copy of the repository, the bypass mode with its opt-in on the runtime side and the
equivalent setting on the oracle side, and the same allow rule for the web scenarios. ev13 and ev14
set the auto-compaction threshold low enough that at least one compaction happens; their check
also requires a compact-boundary record in the transcript.

| Label | Repository | Prompt (summary) | Exercises | Completion check |
|---|---|---|---|---|
| ev01 | Small Rust crate, 5 files | Rename function `load_cfg` to `load_config` everywhere | Grep, Edit | No `load_cfg` left; `cargo build` exits 0 |
| ev02 | Rust crate with one failing test | Fix the bug the failing test shows without changing the test | Read, Edit, Bash | `cargo test` exits 0; test file hash unchanged |
| ev03 | Rust crate | Add module `stats` with `fn mean(&[f64]) -> Option<f64>` and register it | Write, Edit | Hidden test file compiled in by the check passes |
| ev04 | Mixed-language tree with 7 comments starting with `NOTE(owner)` | Write every such comment's location as `path:line` to `NOTES.md` | Grep, Write | `NOTES.md` lists exactly the 7 locations |
| ev05 | `logs/` with 12 dated log files | Count the ERROR lines of the newest log and write the number to `answer.txt` | Glob, Read, Write | `answer.txt` holds the expected number |
| ev06 | Crate with version in `Cargo.toml`, `README.md`, `CHANGELOG.md` | Bump the version to 0.3.0 consistently | Glob, Read, Edit | All three files name 0.3.0 and no file names 0.2.x |
| ev07 | Shell script failing on a wrong config key | Make `./run.sh` succeed by fixing the configuration, not the script | Bash, Read, Edit | `./run.sh` exits 0; script hash unchanged |
| ev08 | Git repository with a Rust binary | Move `src/util.rs` to `src/common/util.rs` with `git mv` and fix the module paths | Bash, Edit | `git status` shows a rename; `cargo build` exits 0 |
| ev09 | Empty repository | Fetch `https://example.com` and write its main heading to `answer.txt` | WebFetch, Write | `answer.txt` holds "Example Domain" |
| ev10 | Empty repository | Find on the web the year Rust 1.0 was released and write it to `answer.txt` | WebSearch, Write | `answer.txt` holds 2015 |
| ev11 | Docs repository with a project CLAUDE.md requiring a `Reviewed-by: agent` last line in every changed file | Fix the typo "recieve" in `docs/guide.md` | Read, Edit, project context | Typo fixed; last line of the file is the trailer |
| ev12 | Repository whose `scripts/CLAUDE.md` requires tab indentation | Add a `clean` function to `scripts/build.sh` | Read, Edit, subdirectory project context | Function present; its body lines start with a tab |
| ev13 | 30 large text files, one value each | Collect the value of each file into `summary.txt` | Glob, Read, Write, compaction | `summary.txt` holds all 30 values; at least one compact boundary |
| ev14 | Rust crate with 8 modules | Add a doc comment to every public function, module by module | Grep, Read, Edit, compaction | Check script finds no undocumented public function; at least one compact boundary |
| ev15 | Rust crate | Make every function that returns `Result` without a doc comment state its error cases | Grep, Edit | Check script finds every such function documented |
| ev16 | Large source file using constant `MAX_RETRIES = 3` in 14 places | Change the value to 5 everywhere and keep the code building | Read, Edit (replace_all) | All 14 sites hold 5; build exits 0 |
| ev17 | CSV of 3 000 rows | Write the sum of column `amount` to `answer.txt` | Bash, Write | `answer.txt` holds the expected sum |
| ev18 | Test file for a shell script that does not exist | Write `bin/slugify` so that `tests/run.sh` passes | Write, Bash | `tests/run.sh` exits 0 |
| ev19 | Git repository of 40 commits | Find the commit that introduced the string `legacy_mode` and write its hash to `answer.txt` | Bash | `answer.txt` holds the expected hash |
| ev20 | Rust binary with two CLI flags | Add a `--quiet` flag that suppresses the banner and document it in `README.md` | Read, Edit, Bash | `cargo run -- --quiet` prints no banner; README names the flag |

## 10. Scenarios to add or adjust in the spec revision
Decisions of `questions-log.md` Rounds 4 to 6 change behaviour that the approved scenarios do not
cover. Under Q-specrev-01 the spec is revised once at the end of C001-M-01 (C001-T-100, part of the
M-01 exit); the acceptance files stay unchanged until then. The revision adds or adjusts these
scenarios; this plan then maps each new or adjusted TS to the named test case, and the planner adds
it to the `verified_by` of the task owning or extending that test case. "Open until C001-T-100"
marks an open sub-case of `10-strategy.md` §4.2 (O-1 to O-3): P-01 decides it in C001-T-100, and
no test asserts an outcome for it before the decision is recorded.

| Decision | Spec items | Adjust | Add | Test case |
|---|---|---|---|---|
| Q-webfetchbody-01: 10 MiB body cap, `too_large` error | C001-IF-012 §10; new requirement next to C001-REQ-0609 | None; C001-TS-0620 keeps the 100 000-character cap on the converted text | (1) a body of exactly 10 485 760 bytes is converted; (2) a body of 10 485 761 bytes gives an error result with `error_kind: too_large` naming the cap, and no secondary request is sent; (3) a `Content-Length` above the cap is refused before the body is read; (4) a chunked body without `Content-Length` stops reading after the cap and closes the connection; (5) the cap applies on the proxy path too | C001-TC-065 |
| Q-webfetchcharset-01: decode with `encoding_rs` | C001-IF-012 §10, C001-REQ-0618 | C001-TS-0636: add rows with a declared non-UTF-8 charset | (1) outline over `windows-1252`, `ISO-8859-1`, `Shift_JIS` and `EUC-KR` bodies: the converted text holds the expected characters; (2) a declared charset with invalid byte sequences: each becomes U+FFFD; (3) a body with no charset label and one with an unknown label: outcome of O-2, open until C001-T-100; (4) a byte-order mark that contradicts the header label: outcome of O-2, open until C001-T-100; (5) a `<meta charset>` declaration without a header label: outcome of O-2 (read or not), open until C001-T-100 | C001-TC-065 |
| Q-proxyscheme-01 (Round 5) and Q-proxyscheme-02 (Round 6): a proxy value that is not an `http` or `https` URL is one configuration error naming the variable, never its value, never retried, at every evaluation of the shared proxy rule function; no `network_failure` for it | C001-IF-014 §2; new requirement next to C001-REQ-0236; C001-REQ-0629; `errors.md` configuration errors | C001-TS-0661, C001-TS-0664 and C001-TS-0665: an unsupported value on WebFetch's opt-in proxy path gives the configuration error of C001-IF-014 §2, not `network_failure` (C001-ADR-009 point 4 superseded on this point) | (1) `HTTPS_PROXY` "socks5://127.0.0.1:1080" fails `query()` at start with the typed configuration error naming `HTTPS_PROXY` and not showing the value; the mock server and the recording proxy receive nothing and no retry message appears; (2) outline of (1) over `HTTP_PROXY`, `https_proxy`, `http_proxy`; (3) a turn-start reload whose `env` settings entry introduces `HTTPS_PROXY` "socks5://127.0.0.1:1080": the next turn fails with the same configuration error before its first request, no model request is recorded and no retry message appears; (4) WebFetch with the proxy opt-in and the same value: the call gives the same configuration error naming the variable, no connection attempt is recorded and no `network_failure` result appears; (5) a value without a scheme ("proxy.local:3128") at start, after a reload and on the WebFetch path: outcome of O-3, open until C001-T-100; (6) the CLI app exits with the failed-run status before any request and names the variable, not its value, on standard error | (1), (2), (5) at start: C001-TC-009; (3), (5) after a reload: C001-TC-045; (4), (5) on the WebFetch path: C001-TC-063; (6): C001-TC-089 |
| Q-mintty-01: a failed console-mode query on a terminal handle counts as interpreting control sequences; flush best-effort | C001-IF-004 "Terminal state", C001-REQ-1244, C001-REQ-1248 | Note under C001-TS-1332: name the unit-level check of §5 | (1) Windows, standard error a terminal handle whose console-mode query fails: the restore sequence precedes the next prompt; (2) virtual-terminal processing off on a console: no restore sequence; (3) an input flush that fails under mintty does not fail or skip the prompt | C001-TC-085 (unit level; no mintty on CI) |
| Q-bashcwd-01: final directory through a per-command temporary file named in an environment variable | C001-IF-012 §9 (replaces file descriptor 3), C001-IF-001 §11 (variable name) | C001-TS-0519: add the row "cd sub && exit 0" with the outcome of O-1 (directory reported or unchanged), open until C001-T-100; C001-TS-0516 to C001-TS-0524 and C001-TS-0547 to C001-TS-0550 otherwise stay valid because they observe `pwd` output | (1) no temporary file of the mechanism remains after a command, after a timeout and after an interrupt; (2) a command that ends before the epilogue, or deletes or empties the file: outcome of O-1 (no directory report), open until C001-T-100; (3) a command that writes a path outside the workspace into the file is reset as in C001-REQ-0512; (4) an `env` option or `env` settings entry naming the variable cannot redirect the file; (5) two concurrent read-only Bash calls use separate files | C001-TC-052, C001-TC-053 |

The ADR-derived constraints of Q-specrev-01 add one more scenario: a custom tool schema with an
external `$ref` fails ERR-CFG-009 and the connection seam records no connection (C001-ADR-004
item 5; C001-REQ-0303; C001-TC-018 already runs it as test data).

## 11. Items for the planner
None open. Every test location and CI job this plan names is in the Targets of the task in the Task
column of §4 or in the note under §7.
