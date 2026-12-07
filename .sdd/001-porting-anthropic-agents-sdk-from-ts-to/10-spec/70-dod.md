---
id: "C001-SPEC-DOD"
artifact: spec/dod
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Definition of Done

CHG-001 counts as done when every item of section 2 holds with its evidence and every inherited
global item of section 1 holds. Requirement ranges in the Covers column (`C001-REQ-0101...0152`)
include every requirement between the two numbers. Acceptance scenarios tagged `@oracle` run only
in the opt-in oracle job (C001-DEC-003) and are covered by C001-DOD-013, not by the per-capability
items. Thresholds of C001-NFR-002 (1 s) and C001-NFR-016 (80 % of the oracle) are the answers of
questions-log Round 3; the retry defaults checked through C001-CAP-02's scenarios are the answer of
Round 5. The fatigue-guard choices, the evaluation sample of C001-DOD-031 (20 scenarios, 3 runs,
majority) included, were confirmed by P-01 in Q-assumptions-01 (questions-log Round 12), so no
scenario and no item rests on an assumption. Scenarios tagged `@unit` (C001-CAP-02, C001-CAP-06, C001-CAP-09)
count under their capability's item as unit tests. The Covers cell of C001-DOD-013 lists every requirement that
has at least one `@oracle` scenario.

## 1. Global DoD

Inherited global items of the constitution (Global DoD), by ID:

- **DOD-G-01** — applies to the whole workspace; C001-DOD-030 states the CHG-001 form (Windows
  with Git Bash plus a Windows job without Git Bash, Q-winshell-01).
- **DOD-G-02** — applies to every crate of the workspace, the cli crate included.
- **DOD-G-03** — applies to every public item of the crates `oxigent` and `oxigent-protocol` and to
  the public items of the implementation crates.
- **DOD-G-04** — applies to the whole dependency graph; C001-DOD-018 and C001-DOD-019 carry the
  rustls and advisory parts of it as NFR evidence.
- **DOD-G-05** — applies: CHG-001 creates the CHANGELOG with its first entry for the SDK and the
  CLI app.
- **DOD-G-06** — applies to all requirements of C001-CAP-01 to C001-CAP-12; the trace comes from
  `sdd trace 001`.
- **DOD-G-07** — applies: the parity notes cite `@anthropic-ai/claude-agent-sdk` 0.3.332 and
  Claude Code CLI 2.1.332 and list every Parity note of the requirements and every `@oracle`
  outcome recorded under C001-DOD-013.

The constitution names the evidence of its global items `ci-log`, `review` and `trace-report`;
for the items below, `ci-log` evidence is recorded as `command-output` and `review` evidence as
`review-record`.

## 2. Feature DoD (CHG-001)

| ID | Item | Evidence | Covers |
|---|---|---|---|
| C001-DOD-001 | Every acceptance scenario of C001-CAP-01 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, except C001-TS-01055, which passes in the Linux coverage job only | test-report | C001-REQ-0101...0154 |
| C001-DOD-002 | Every acceptance scenario of C001-CAP-02 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, the `@unix` examples on Linux and macOS | test-report | C001-REQ-0201...0241 |
| C001-DOD-003 | Every acceptance scenario of C001-CAP-03 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows | test-report | C001-REQ-0301...0326 |
| C001-DOD-004 | Every acceptance scenario of C001-CAP-04 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows | test-report | C001-REQ-0401...0454 |
| C001-DOD-005 | Every acceptance scenario of C001-CAP-05 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows with Git Bash, and the scenarios tagged `@windows-no-gitbash` pass in the Windows job without Git Bash | test-report | C001-REQ-0501...0531 |
| C001-DOD-006 | Every acceptance scenario of C001-CAP-06 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, the scenarios tagged `@unit` as unit tests of the function they name | test-report | C001-REQ-0601...0635 |
| C001-DOD-007 | Every acceptance scenario of C001-CAP-07 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, the `@case-insensitive-fs` examples on Windows and macOS, the `@case-sensitive-fs` examples on Linux, and the scenarios and examples tagged `@linux`, `@macos` or `@windows` on that system only, the `@windows` ones in the Windows job with Git Bash | test-report | C001-REQ-0701...0774 |
| C001-DOD-008 | Every acceptance scenario of C001-CAP-08 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows | test-report | C001-REQ-0801...0836 |
| C001-DOD-009 | Every acceptance scenario of C001-CAP-09 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, the `@unix` examples on Linux and macOS only, the scenario tagged `@linux` (C001-TS-0977, an inotify watch) on Linux only, and the scenarios tagged `@unit` (C001-TS-0948, C001-TS-0974) as unit tests of the code they name; the scenarios of `list_sessions` and `recent_exchanges` (C001-TS-0949 to C001-TS-0977) call these public functions of the `oxigent` crate | test-report | C001-REQ-0901...0944 |
| C001-DOD-010 | Every acceptance scenario of C001-CAP-10 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows | test-report | C001-REQ-1001...1018 |
| C001-DOD-011 | Every acceptance scenario of C001-CAP-11 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows | test-report | C001-REQ-1101...1112 |
| C001-DOD-012 | Every acceptance scenario of C001-CAP-12 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, the scenarios and examples tagged `@unix` on Linux and macOS only, the scenario tagged `@linux` (C001-TS-1382, an inotify watch) on Linux only, those tagged `@windows-gitbash` in the Windows job with Git Bash, and those tagged `@windows-no-gitbash` in the Windows job without Git Bash; each test drives the `oxigent` binary, except those of C001-TS-1302 and C001-TS-1328, which drive the CLI app's terminal handlers, those of C001-TS-1339, C001-TS-1351, C001-TS-1352 and C001-TS-1353, which drive its resume-display code and run on Linux, macOS and Windows (rows 2 to 9 of C001-TS-1351 are the Windows check of the `@unix` scenarios C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350, which check exact lines at a terminal), that of C001-TS-1371, which drives its session-listing code, and that of C001-TS-1383, which drives its line-based conversation code | test-report | C001-REQ-1201...1270 |
| C001-DOD-013 | Every acceptance scenario tagged `@oracle` in CHG-001 other than C001-TS-03046 has run against Claude Code CLI 2.1.332 with the same model as the SDK, and each outcome is recorded in the parity notes as a match or as a parity note; C001-TS-03046, which has no oracle side, has run against the real Messages API and its outcome is recorded with "no oracle counterpart" | test-report, review-record | C001-REQ-0107, C001-REQ-0132, C001-REQ-0207, C001-REQ-0220, C001-REQ-0302, C001-REQ-0303, C001-REQ-0319, C001-REQ-0425, C001-REQ-0433, C001-REQ-0453, C001-REQ-0504, C001-REQ-0511, C001-REQ-0605, C001-REQ-0618, C001-REQ-0626, C001-REQ-0909, C001-REQ-1107, C001-REQ-1109 |
| C001-DOD-014 | The criterion benchmark of C001-NFR-001 reports a p95 SDK overhead of at most 5 ms per agent step in each of its four scenarios on the CI Linux runner | benchmark-report | C001-NFR-001 |
| C001-DOD-015 | The interrupt and cancel latency test of C001-NFR-002 reports a maximum of at most 1 s over 50 runs per variant on Linux, macOS and Windows, for the SDK calls and for the CLI app's Ctrl+C and termination-signal paths | test-report | C001-NFR-002 |
| C001-DOD-016 | The canary test of C001-NFR-003 finds 0 occurrences of any canary secret, or of any 8-character substring of it, in every captured output of every listed run on Linux, macOS and Windows | test-report | C001-NFR-003, C001-REQ-0201, C001-REQ-0202, C001-REQ-0207 |
| C001-DOD-017 | A review record lists every logging and diagnostic site of the library crates and the cli crate and confirms for each that it emits no secret value | review-record | C001-NFR-003 |
| C001-DOD-018 | The three CI checks of C001-NFR-004 each report 0 in the CI log of the release pull request: (a) `cargo deny check bans` finds 0 crates named `openssl`, `openssl-sys` or `native-tls` in the resolved graph of every workspace crate for all targets and features; (b) the same run finds 0 crates named `aws-lc-sys` while ring is the rustls crypto provider; (c) the source search finds 0 calls of `install_default` on a rustls `CryptoProvider` in the Rust sources of every workspace crate, the cli crate included | command-output | C001-NFR-004 |
| C001-DOD-019 | `cargo audit` (or cargo-deny `advisories`) reports 0 vulnerability and 0 unmaintained advisories against `Cargo.lock` that are not ignored by a recorded decision | command-output | C001-NFR-005 |
| C001-DOD-020 | The network test of C001-NFR-006 records, through its connection-level seam and its recording proxy, 0 outbound connections and 0 requests to hosts other than the mock Messages API and the approved WebFetch target, through the SDK and through the CLI app, in each scripted session of its method: web tools denied, one approved WebFetch call without and with the WebFetch proxy opt-in, and a key-helper credential | test-report | C001-NFR-006, C001-REQ-0628, C001-REQ-0629 |
| C001-DOD-021 | A review record confirms that no workspace dependency performs telemetry or update checks and that diagnostics leave the process only through a route the developer sets | review-record | C001-NFR-006, C001-REQ-0152 |
| C001-DOD-022 | The file-mode test of C001-NFR-007 finds mode 0600 on every file and 0700 on every directory created under `~/.oxigent/` with a umask of 0022, on Linux and macOS | test-report | C001-NFR-007 |
| C001-DOD-023 | The kill-injection test of C001-NFR-008 resumes the session with every completed record in 200 of 200 runs per platform on Linux, macOS and Windows | test-report | C001-NFR-008 |
| C001-DOD-024 | The property-based tests of C001-NFR-009 run 10 000 cases per input kind with 0 panics and 0 aborts, and the kept regression seeds pass | test-report | C001-NFR-009, C001-REQ-0146 |
| C001-DOD-025 | The MSRV CI job builds the workspace and passes 100 % of its tests on the `rust-version` every crate manifest declares, and the release record states, dated, that this version equals the latest stable Rust minus 2 releases on the day the release is prepared and again on the day of the release tag (C001-NFR-010, Q-msrvdrift-01) | command-output, review-record | C001-NFR-010 |
| C001-DOD-026 | The schema validation test of C001-NFR-011 validates 100 % of the `json` and JSON-lines records of the listed CLI runs against the published versioned schemas, and 100 % of the session-list records of C001-TS-1336, C001-TS-1361 (whose session without an exchange gives `"turns": 0` and an empty `first_prompt`) and C001-TS-1378 against C001-IF-016 | test-report | C001-NFR-011, C001-REQ-1206, C001-REQ-1207, C001-REQ-1260 |
| C001-DOD-027 | cargo-llvm-cov reports line coverage of at least 80 % for each of `oxigent`, `oxigent-protocol`, `oxigent-model`, `oxigent-core` and `oxigent-tools` | coverage-report | C001-NFR-012 |
| C001-DOD-028 | The `cargo metadata` check reports 0 dependencies of the cli crate on workspace crates other than `oxigent` and `oxigent-protocol` | command-output | C001-NFR-013 |
| C001-DOD-029 | cargo-semver-checks reports 0 unrecorded breaking changes for `oxigent` and `oxigent-protocol` against their last published versions, or the release record states that neither crate has been published | command-output | C001-NFR-014, C001-REQ-0122 |
| C001-DOD-030 | The CI matrix passes 100 % of tests on Linux, macOS and Windows with Git Bash, and the Windows job without Git Bash passes the Bash tool tests by asserting the typed shell-not-found error | test-report | C001-NFR-015 |
| C001-DOD-031 | The opt-in evaluation run of at least 20 scenarios, each run 3 times on each side and counted as completed on a side when at least 2 of its 3 runs complete, completes at least 80 % of the scenarios that Claude Code CLI 2.1.332 completes with the same model and repositories, and the report names the prompt versions used and the per-run outcomes | test-report | C001-NFR-016, C001-REQ-1003, C001-REQ-1102 |
| C001-DOD-032 | A review record confirms that the library crates start subprocesses only for the Bash tool and the key helper, and that no crate depends on the Claude Code CLI | review-record | C001-REQ-0102 |
| C001-DOD-033 | A review of the public API of `oxigent` and `oxigent-protocol` confirms that the message, message-subtype and error enums are declared extensible, and that the error enum implements `std::error::Error` and is `Send`, `Sync` and `'static` | review-record | C001-REQ-0116, C001-REQ-0122, C001-REQ-0144 |
| C001-DOD-034 | The built crate documentation (the HTML output of `cargo doc`) links to the diagnostics mechanism, the transcript record format, the `json` and JSON-lines output schemas, the Read tool's binary-extension list and the permission engine's safe-variable list, and a check over that built HTML finds a link to each of the five targets and reports none of them broken; a target outside the built HTML (a file under `docs/` or `schemas/`) counts when the linked file exists in the repository at the linked path | command-output | C001-REQ-0151, C001-REQ-0905, C001-REQ-0411, C001-REQ-0732, C001-NFR-011 |
| C001-DOD-035 | A review record confirms that the release's model table lists, for every model ID it names, its aliases (the alias `haiku` included), the default model, thinking and effort support and prices, checked against Anthropic's published model and pricing pages on the date of the review, at most 7 days before the `v0.1.0-alpha.7` tag; at tagging the date is re-checked, and a review older than 7 days is repeated before the tag | review-record | C001-REQ-0211, C001-REQ-0212, C001-REQ-0217, C001-REQ-0219, C001-REQ-0232, C001-REQ-0607 |
| C001-DOD-036 | A review record confirms that the preset system prompt, the tool descriptions and the compaction prompt are written from scratch with no text copied from Claude Code (C001-CON-07), and that each carries a version identifier | review-record | C001-REQ-1102, C001-REQ-1003, C001-NFR-016 |
| C001-DOD-037 | The unit-level tests of the CLI app's Windows terminal rules, named in the notes under C001-TS-1332 and C001-TS-1321, pass in CI: a console-mode query that fails on a terminal standard-error handle leads to the restore sequence before the next prompt, a query that succeeds with virtual terminal processing off leads to no restore sequence, a failed input flush neither fails nor skips the prompt; and on the Windows CI job, with standard error redirected to a capture and both the console-mode query result and the terminal check of standard error injected, a fresh run per case: the bytes that the part of the CLI app writing the restore sequence (C001-IF-004 "Terminal state") writes before exit hold the restore sequence exactly once per result text holding a control character that triggers it and none for the other rows when the query fails on a terminal handle and when it succeeds with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set, and none for any row when it succeeds with virtual terminal processing off (check 4); with the mode set, the restore sequence is captured at each write point, before an approval or trust prompt, at each return to the input prompt and once before exit with status 0, with the failed-run exit status, with 3, with 130 and with 143, and not at all when standard output received no such character (check 5) (D-044, Q-restorewindows-01); on the Windows CI job, the Windows escaping check under C001-TS-1321 passes as worded there. The escape-module tests of C001-TC-084 pass on Linux, macOS and Windows (D-045, Q-ctrlwindows-01) | test-report | C001-REQ-1248, C001-REQ-1244, C001-REQ-1242 |
| C001-DOD-038 | On the Windows CI job, the Windows check of C001-TS-1374, named in the note under that scenario, passes: with standard error redirected to a capture, the terminal check of standard error injected and the console-mode query succeeding with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set, in a fresh run per end of a line-based conversation of C001-TS-1372 (the line `exit`, end of input, an interrupt at the input prompt, a termination at the input prompt and a termination while a turn runs), the captured bytes end with the restore sequence directly followed by `session <session ID>` and a line feed after the result text "A" followed by U+001B, "[8m" and "B", and end with the session line and hold no restore sequence after the result text "Plain." (D-044) | test-report | C001-REQ-1268, C001-REQ-1248 |
