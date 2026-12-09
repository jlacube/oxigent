---
id: "C001-SPEC-NFR"
artifact: spec/nfr
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Non-functional requirements

Every constitution default NFR-D-01 to NFR-D-07 applies (C001-CON-10). Each one is restated below
with the metric, method and environment that fit this change; the change-specific NFRs follow in
the same category sections. Workspace crates follow Q-crates-01 and Q-names-02 (questions-log
Rounds 1–2): the **library crates** are `oxigent` (facade), `oxigent-protocol`, `oxigent-model`,
`oxigent-core` and `oxigent-tools`; the facade and protocol crates carry the semver promise; the
cli crate builds the binary `oxigent`. The **mocked model client** is the test seam of ideation §8.
Each NFR is covered by a DoD item of `70-dod.md`; the DoD field names the item and its evidence
type, using the evidence names of `70-dod.md` (`command-output` for a CI check, `review-record`
for a review).
Constitution defaults map as follows: NFR-D-01 → C001-NFR-010, NFR-D-02 → C001-NFR-001,
NFR-D-03 → C001-NFR-003, NFR-D-04 → C001-NFR-004, NFR-D-05 → C001-NFR-005, NFR-D-06 →
C001-NFR-012, NFR-D-07 → C001-NFR-015.

## 1. Performance efficiency

### C001-NFR-001 — SDK overhead per agent step
- **Category:** Performance efficiency / time behaviour
- **Statement:** WHEN the runtime processes an agent step, THE runtime SHALL add no more SDK-side processing time than the threshold.
- **Metric:** SDK-side wall-clock time per agent step, p95 over the criterion samples, each sample being a batch mean of agent-step durations. An agent step is one model request–response cycle plus the SDK-side work it triggers: message production, permission evaluation, tool dispatch, settings and session I/O, compaction bookkeeping (ideation G-6). Model and network latency are mocked to zero; tools are no-op tools, so a tool's own process run time and I/O are excluded.
- **Threshold:** ≤ 5 ms per agent step, p95 over the criterion samples.
- **Method:** criterion benchmark with the mocked model client, release build, session persistence on, rules from three settings layers loaded, in four scenarios: (a) a text-only step; (b) a step with one tool call that passes permission evaluation and dispatch; (c) a step with 4 read-only tool calls run concurrently; (d) a step in which the compaction threshold check runs without a summary request. Each scenario reports its own p95.
- **Environment:** CI Linux runner of the CI matrix; macOS and Windows runners report the same benchmark for information.
- **Rationale:** NFR-D-02 (v2 method, C001-DEC-003); ideation G-6; C001-GOAL-06; C001-SC-05. Criterion records batch means, not single steps, so the p95 is taken over its samples (scenario sweep 2026-12-06, SW-B-02).
- **DoD:** C001-DOD-014 — evidence type: benchmark-report.

### C001-NFR-002 — Cancellation and interrupt latency
- **Category:** Performance efficiency / time behaviour
- **Statement:** WHEN the developer interrupts a turn or cancels a query while a Bash command with child processes runs, THE runtime SHALL end the message stream and terminate the command's process tree within the threshold.
- **Metric:** time from the interrupt or cancel call to the later of (a) the delivery of the last message of the stream and (b) the exit of the last process of the command's process tree; maximum over all runs.
- **Threshold:** ≤ 1 s (1 000 ms), maximum over all runs of each variant and platform.
- **Method:** integration test with the mocked model client requesting a Bash call that starts a shell with two child processes sleeping 60 s; the test interrupts (and, in a second variant, cancels) after the children have started and checks process existence by process ID; 50 runs per variant and platform. The CLI app's Ctrl+C and termination-signal paths (C001-REQ-1239, C001-REQ-1234) are measured the same way through the binary.
- **Environment:** CI matrix: Linux, macOS, Windows with Git Bash (Q-winshell-01).
- **Rationale:** C001-US-0108, C001-US-0504, C001-US-1210; RC-09; threshold per Q-nfr-01 (questions-log Round 3: immediate feel with a short grace period before a forced kill on all three OSes).
- **DoD:** C001-DOD-015 — evidence type: test-report.

## 2. Security

### C001-NFR-003 — No secrets in logs, Debug output, transcripts or app output
- **Category:** Security / confidentiality
- **Statement:** THE runtime SHALL NOT write a secret value to its diagnostics, `Debug` or `Display` output, error values, session transcripts or the messages it produces, within the threshold.
- **Metric:** number of occurrences of a canary secret value, or of any substring of 8 or more characters of it, in the captured outputs. Secret values: the API key (option and `ANTHROPIC_API_KEY`), the bearer token (option and `ANTHROPIC_AUTH_TOKEN`), the key-helper output, the values of the `env` option and of the `env` settings key (C001-US-0201, C001-US-0202, C001-US-0503), and the user info, as [errors.md](../50-interfaces/errors.md) "URLs in texts" delimits it, of the base-URL option, of `ANTHROPIC_BASE_URL` and of the proxy variables `HTTPS_PROXY`, `HTTP_PROXY`, `https_proxy` and `http_proxy`. For these five variables only the user info is a secret value, whatever source sets them: the process environment, the `env` option or the `env` settings key.
- **Threshold:** 0 occurrences.
- **Method:** automated test with random canary values for every secret kind, the canary of a URL being its user info in an otherwise fixed URL, run through the SDK and through the CLI app with the mocked model client in these runs: success, retried request, authentication failure, key-helper failure and a slow key helper that answers after 11 s, so that the warning of C001-REQ-0209 is captured; an invalid base URL with canary user info, set once through the option, once through `ANTHROPIC_BASE_URL` in the process environment and once through `ANTHROPIC_BASE_URL` in the `env` settings key (ERR-CFG-016); a connection failure with canary user info, once in a base URL whose host refuses the connection and once in a proxy variable whose proxy refuses it (ERR-API-008); diagnostics switched to the most detailed level (C001-US-0111). Captured outputs: the diagnostics sink, `{:?}` and `{}` of every public options, settings, credential and error type, session transcript files, spilled tool-output files, and the CLI app's standard output and standard error in the `text`, `json` and JSON-lines formats. Code review checks every new logging site (NFR-D-03 method).
- **Environment:** CI matrix: Linux, macOS, Windows.
- **Rationale:** NFR-D-03; C001-CON-06; C001-US-0111. The key helper has no timeout; the slow-helper run follows Q-helpertimeout-01 (questions-log Round 45). URL user info: observation O1 of the C001-DOD-017 review, Q-dod017obs-01 (questions-log Round 57, "Fix both"); error and diagnostic texts show it as `***@` (C001-REQ-0236, C001-REQ-0237; C001-IF-001 §12, §13). For the base URL and the proxy variables one rule holds whatever their source (critic CR-161): the `env` settings key feeds the runtime's environment-derived configuration (C001-REQ-0815), so a rule that made its whole value secret would count the host that these error texts show.
- **DoD:** C001-DOD-016 — evidence type: test-report; C001-DOD-017 — evidence type: review-record.

### C001-NFR-004 — TLS through rustls only, with one crypto provider that no crate installs process-wide
- **Category:** Security / integrity
- **Statement:** THE workspace SHALL hold no TLS implementation other than rustls, no second rustls crypto provider and no process-wide installation of a rustls crypto provider, within the threshold.
- **Metric:** (a) number of crates named `openssl`, `openssl-sys` or `native-tls` in the resolved dependency graph of every workspace crate, for all targets and all features; (b) while ring is the rustls crypto provider, number of crates named `aws-lc-sys` in the same graph; (c) number of calls in the sources of the workspace crates, the cli crate included, that install a process-wide rustls `CryptoProvider`.
- **Threshold:** 0 crates for (a), 0 crates for (b) and 0 calls for (c).
- **Method:** each part is a separate CI check on every pull request, and each reports its own count in the CI log.
  - (a) `cargo deny check bans` over every workspace crate, for all targets and all features, with a `bans` deny list naming `openssl`, `openssl-sys` and `native-tls`; it passes when it reports 0 banned crates.
  - (b) the same `cargo deny check bans` run, whose deny list also names `aws-lc-sys` while ring is the provider; it passes when it reports 0 banned crates, so no second provider enters the graph.
  - (c) a text search of the Rust sources of every workspace crate, the cli crate included, for calls of the `install_default` method of a rustls `CryptoProvider`; it passes with 0 matches, since every rustls configuration names its provider explicitly (C001-CON-19).
- **Environment:** CI Linux runner.
- **Rationale:** NFR-D-04; constitution, Forbidden technologies; RK-11 (crypto provider: ring, C001-ADR-001). The provider rules are the constraints that C001-ADR-001 proposed, recorded under Q-specrev-01 (20-plan questions-log Round 4) and stated as C001-CON-19: a library crate that installs a process-wide provider decides it for the embedding application, and a second provider would bring back the build cost of RK-11. The statement names both rules, so that the metric measures nothing the statement does not require (critic CR-28). If the ring fallback of `20-plan/10-strategy.md` §5 applies (aws-lc-rs provider), part (b) is dropped and the `aws-lc-sys` ban is lifted.
- **DoD:** C001-DOD-018 — evidence type: command-output.

### C001-NFR-005 — No known vulnerable or unmaintained dependency
- **Category:** Security / integrity
- **Statement:** THE workspace SHALL depend on no crate version that has an open RustSec vulnerability or unmaintained advisory, within the threshold.
- **Metric:** number of RustSec advisories of kind vulnerability and of kind unmaintained that match `Cargo.lock` and are not ignored by a recorded decision.
- **Threshold:** 0 vulnerability advisories and 0 unmaintained advisories.
- **Method:** `cargo audit` (or cargo-deny `advisories`) in CI on every pull request and on a weekly schedule.
- **Environment:** CI Linux runner.
- **Rationale:** NFR-D-05; constitution, Forbidden technologies (unmaintained crates flagged by RustSec); DOD-G-04.
- **DoD:** C001-DOD-019 — evidence type: command-output.

### C001-NFR-006 — No network request the user did not initiate
- **Category:** Security / confidentiality
- **Statement:** WHILE a session runs, THE runtime SHALL send network requests only to the configured Messages API base URL and to the targets of web-tool calls that the permission engine approved, within the threshold.
- **Metric:** number of outbound connections and HTTP or HTTPS requests to any other host during a scripted session; a request sent through a proxy counts by its target host.
- **Threshold:** 0 connections and 0 requests.
- **Method:** integration test, through the SDK and through the CLI app. A connection-level test seam of the HTTP layer observes direct connections, which a proxy cannot see: a test resolver answers the scripted host names with documentation addresses (RFC 5737), and a test connector records every connection attempt with its target address and host name and routes connections to the scripted addresses to local test servers, so that WebFetch page requests pass the checks of C001-REQ-0612 and are observed (C001-REQ-0628). The base URL points to a local mock Messages API server that `NO_PROXY` lists; `HTTP_PROXY` and `HTTPS_PROXY` point to a recording proxy that refuses and records every request. Scripted sessions run with web tools denied; with one WebFetch call approved by a user rule, once without and once with the WebFetch proxy opt-in (C001-REQ-0629); and with a key-helper credential. 20-plan fixes the seam's API with the HTTP client choice (C001-CON-14). Review checks that no telemetry or update-check dependency exists.
- **Environment:** CI Linux runner.
- **Rationale:** C001-CON-05; constitution, Forbidden technologies and user-initiated network calls; C001-DEC-006. The connection-level seam answers critic CR-5: with page requests connecting directly by default (Q-proxy-01, questions-log Round 8), a recording proxy alone would see no WebFetch traffic.
- **DoD:** C001-DOD-020 — evidence type: test-report; C001-DOD-021 — evidence type: review-record.

### C001-NFR-007 — Owner-only access to the app's own files
- **Category:** Security / confidentiality
- **Statement:** WHEN the runtime creates a file or a directory under `~/.oxigent/` on Linux or macOS, THE runtime SHALL give it the access mode of the threshold.
- **Metric:** Unix permission bits of every file and directory that a scripted session creates under `~/.oxigent/`: session transcripts, spilled tool outputs, the saved-permissions file and the trust record.
- **Threshold:** files 0600 and directories 0700 (no group or other permission bits).
- **Method:** integration test after a scripted session with the mocked model client, run with a umask of 0022.
- **Environment:** CI Linux and macOS runners. On Windows the files inherit the access control list of the user profile directory, and no extra check applies.
- **Rationale:** transcripts and spilled tool outputs hold file contents and command output (C001-US-0901, C001-US-0305); the trust record and saved permissions decide what the agent may do (C001-DEC-009); Claude Code stores its credential file with mode 0600 (RC-34).
- **DoD:** C001-DOD-022 — evidence type: test-report.

## 3. Reliability

### C001-NFR-008 — Session transcripts survive process termination
- **Category:** Reliability / recoverability
- **Statement:** IF the process is killed while a session runs, THEN THE runtime SHALL resume that session with every transcript record whose write completed before the kill, within the threshold.
- **Metric:** share of kill-injection runs in which resuming the session succeeds without error and the restored history holds every record completed before the kill; only the record being written at the kill may be missing.
- **Threshold:** 100 % of runs.
- **Method:** integration test: a child process runs a scripted multi-turn session with the mocked model client and tool calls; the parent kills it (SIGKILL on Linux and macOS, `TerminateProcess` on Windows) at a random point after the child has reported its first completed transcript record; the test then resumes the session and compares the history with the records the child reported as completed; 200 runs per platform. A session killed before its first turn's setup has no transcript; its resume fails with session-not-found (C001-REQ-0918), and no record was written to lose.
- **Environment:** CI matrix: Linux, macOS, Windows.
- **Rationale:** C001-US-0901, C001-US-0903; RC-09 (a resumed session does not rerun a tool that was running when the process died); RC-41 (a terminated turn is left unrecorded).
- **DoD:** C001-DOD-023 — evidence type: test-report.

### C001-NFR-009 — No panic on malformed input
- **Category:** Reliability / fault tolerance
- **Statement:** IF a settings file, a project-context file, a session transcript, a Messages API event stream or a model-produced tool input is malformed, THEN THE runtime SHALL respond with a typed error, a skipped-entry warning or an error tool result instead of a panic, within the threshold.
- **Metric:** number of panics and aborts over the generated malformed inputs.
- **Threshold:** 0 panics.
- **Method:** property-based tests on stable Rust (for example proptest), one generator per input kind, 10 000 cases per input kind on every CI run; failing seeds are kept as regression cases.
- **Environment:** CI Linux runner.
- **Rationale:** constitution Principle 5; C001-US-0109; RC-29 (invalid settings entries are skipped with a warning); C001-REQ-1112.
- **DoD:** C001-DOD-024 — evidence type: test-report.

## 4. Compatibility

### C001-NFR-010 — Minimum supported Rust version
- **Category:** Compatibility
- **Statement:** THE workspace SHALL build and pass its tests on the toolchain of the threshold.
- **Metric:** build and test result on the toolchain of the `rust-version` declared in the crate manifests; at each release, the declared `rust-version` compared with the latest stable Rust release minus 2 releases on the day the release is prepared, re-checked on the day of the release tag (a stable release in between requires a new check).
- **Threshold:** build succeeds and 100 % of tests pass on the declared version; at each release, every `rust-version` equals the latest stable Rust release minus 2 releases.
- **Method:** the MSRV CI job, pinned to the declared `rust-version`, on every pull request; the equality is checked when a release is prepared and re-checked on the day of the release tag, each check recorded, dated, in the release record.
- **Environment:** CI Linux runner (MSRV job); release preparation and tagging (equality check).
- **Rationale:** NFR-D-01; constitution, Forbidden technologies (no nightly toolchain for published crates). The equality is checked at release, since it turns false at each new stable release without a code change: Q-msrvdrift-01 (questions-log Round 46).
- **DoD:** C001-DOD-025 — evidence type: command-output, review-record.

### C001-NFR-011 — Machine-readable output matches its documented schema
- **Category:** Compatibility / interoperability
- **Statement:** WHERE the output format is `json` or JSON-lines, THE CLI app SHALL write records that validate against the JSON Schema documented for that format, within the threshold.
- **Metric:** share of records that validate against the published, versioned schema of their format: C001-IF-005 for `json`, C001-IF-006 for JSON-lines, and C001-IF-016 for the session list in either format.
- **Threshold:** 100 % of records.
- **Method:** schema validation test over the records of scripted CLI runs with the mocked Messages API (C001-SC-07): single-turn and line-based runs, success, error result, permission denial, interrupted turn and compaction; and `--list-sessions` runs in the `json` and JSON-lines formats, in a working directory without a session and in one that holds the sessions of those runs together with a session without an exchange and a session whose first prompt holds control characters and more than 50 characters.
- **Environment:** CI matrix: Linux, macOS, Windows.
- **Rationale:** C001-DEC-010 and C001-CON-09 (the app's own documented format); C001-SC-07; C001-REQ-1206, C001-REQ-1207; the session list records of C001-REQ-1260 (Q-clilist-01, questions-log Round 48).
- **DoD:** C001-DOD-026 — evidence type: test-report.

## 5. Maintainability

### C001-NFR-012 — Line coverage of the library crates
- **Category:** Maintainability / testability
- **Statement:** THE workspace SHALL reach, for each library crate, the line coverage of the threshold.
- **Metric:** line coverage per library crate from unit, integration and doc tests.
- **Threshold:** ≥ 80 % per library crate.
- **Method:** cargo-llvm-cov in CI on every pull request.
- **Environment:** CI Linux runner.
- **Rationale:** NFR-D-06; "core crates" read as the five library crates of Q-crates-01.
- **DoD:** C001-DOD-027 — evidence type: coverage-report.

### C001-NFR-013 — CLI app built on the public API only
- **Category:** Maintainability / modularity
- **Statement:** THE CLI app SHALL depend, among the workspace crates, only on the crates that carry the semver promise, within the threshold.
- **Metric:** number of dependencies of the cli crate on workspace crates other than `oxigent` and `oxigent-protocol`.
- **Threshold:** 0 dependencies.
- **Method:** `cargo metadata` check in CI on every pull request.
- **Environment:** CI Linux runner.
- **Rationale:** C001-DEC-004 (the app uses only the SDK's public API and exercises it end to end); Q-crates-01.
- **DoD:** C001-DOD-028 — evidence type: command-output.

### C001-NFR-014 — No unrecorded semver break in the public crates
- **Category:** Maintainability / modifiability
- **Statement:** WHEN a release of `oxigent` or `oxigent-protocol` is prepared, THE workspace SHALL contain no breaking public API change beyond the threshold.
- **Metric:** number of breaking changes reported against the last published version of the crate that have neither a matching version bump nor a recorded decision.
- **Threshold:** 0 breaking changes.
- **Method:** cargo-semver-checks in CI on pull requests that touch either crate, from the first published release of that crate onward; before the first release the check does not apply.
- **Environment:** CI Linux runner.
- **Rationale:** constitution Principle 3; Q-crates-01 (semver promise on the facade and protocol crates); publishing waits for the RK-1 review (C001-CON-11).
- **DoD:** C001-DOD-029 — evidence type: command-output.

## 6. Portability

### C001-NFR-015 — Builds and tests on Linux, macOS and Windows
- **Category:** Portability / adaptability
- **Statement:** THE workspace SHALL build and pass its test suite on each platform of the threshold.
- **Metric:** result of each CI matrix job.
- **Threshold:** 100 % of tests pass on the Linux, macOS and Windows runners, with Git for Windows' Bash on the Windows runner (Q-winshell-01); on a second Windows job without Git Bash, the Bash tool tests pass by asserting the typed shell-not-found error.
- **Method:** CI matrix on every pull request.
- **Environment:** CI matrix runners.
- **Rationale:** NFR-D-07; C001-SC-06; Q-winshell-01; RK-5.
- **DoD:** C001-DOD-030 — evidence type: test-report (CHG-001 form of DOD-G-01).

## 7. Functional suitability

### C001-NFR-016 — Task success of the prompts written from scratch
- **Category:** Functional suitability / functional correctness
- **Statement:** WHEN the evaluation scenarios run with the preset prompt, the runtime's tool descriptions and its compaction prompt, THE runtime SHALL complete the share of scenarios of the threshold.
- **Metric:** share of the scenarios that the opt-in oracle (Claude Code CLI 2.1.332) completes that the runtime, run through the CLI app, also completes, with the same model and the same scenario repositories. The scenarios exercise the slice's tools, a run with at least one compaction, and an instruction from a project CLAUDE.md file. Results are recorded with the prompt versions.
- **Threshold:** ≥ 80 % of the scenarios that the oracle completes, per evaluation run.
- **Method:** opt-in evaluation suite (not in the default CI run; it needs an API key and the oracle) run before each milestone that changes a prompt and before gate approval of the implementation. Sample: at least 20 scenarios, each run 3 times on each side; a scenario counts as completed on a side when at least 2 of its 3 runs complete. The scenario set is defined in the test plan (20-plan).
- **Environment:** developer machine or opt-in CI job with secrets; model pinned per run.
- **Rationale:** RK-9 mitigation (evaluation scenarios against the opt-in oracle; prompts versioned and reviewed); C001-CON-07; C001-DEC-003 (oracle opt-in only); C001-REQ-1102, C001-REQ-1003; threshold per Q-nfr-02 (questions-log Round 3: catches clear regressions while tolerating drift, RK-3). Under the majority rule a single flaky run changes no scenario's outcome, and the minimum of 20 scenarios limits the weight of one scenario in the ratio (critic CR-17); recommended option of Q-evalsample-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12). Metric as a share of the oracle's completed scenarios, matching the threshold and C001-DOD-031: Q-evalratio-01 (questions-log Round 45).
- **DoD:** C001-DOD-031 — evidence type: test-report (evaluation report).
