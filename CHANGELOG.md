# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) for the `oxigent` and
`oxigent-protocol` crates.

## [Unreleased]

## [0.1.0-alpha.4.1] - 2026-12-02

C001-M-04 revision pre-release: the spec revision of 2026-12-02 (10-spec questions-log Rounds 17
to 26), on top of 0.1.0-alpha.4. No crate is published (`publish = false`).

### Added

- `oxigent::Error::Protocol` (ERR-INP-002) and `From` conversions of the `ProtocolError` and
  `RuleParseError` re-exported from `oxigent-protocol`, so `?` works on them in application code;
  the `doc` job checks that every fallible public item of `oxigent` reports `oxigent::Error`
  (C001-T-018, C001-T-132; D-003).
- Model table: a review date, the disabled-thinking rule per model (`accepted`, `rejected`,
  `up_to_effort_high`) and price tiers by prompt length (Haiku 5.5 above 100 000 prompt tokens);
  the cost estimate takes the input and output prices from the tier of each request
  (C001-T-126 to C001-T-128; D-002).

### Changed

- Disabled thinking is left out of the request, with a `model.unsupported_parameter` warning,
  for a model that rejects it or accepts it only up to effort `high` while the request carries
  `xhigh` or `max`; an effort level the table does not offer is left out first and does not
  count (C001-T-127).
- `message.schema.json` (schema version 1) accepts the stream event type `ping` and any stream
  event type the Messages API adds later, but not `error` (D-014, Q-streamevent-01). The runtime
  still drops `ping`, forwards a later type unchanged and turns `error` into a failure.
- A user message always writes `is_synthetic`, also when `false` (C001-TS-01111).
- Suggested permission updates for a file path name the lexical form and, where it differs, the
  resolved form; a call is approved when each form is matched by some allow rule, not
  necessarily the same one. A call sent to the callback by an ask rule or a protected path gets
  no suggestion (C001-T-130; D-008, Q-askrulesuggest-01).
- WebSearch keeps the results of a response that also holds web search errors; only a response
  with errors and no result is a `network_failure` naming the first `error_code` (C001-T-131,
  Q-websearcherr-01).
- Bash exit code 1 counts as a result for `env NAME=value grep …` and the other listed commands
  behind an option-less `env` (C001-T-051; D-010).
- The key-helper warning names the credential source, never the command (C001-T-050; D-009).

### Known issues

- D-012 and D-013 stay open in this tag: a Bash call that asks only because of a redirection or
  `tee` target, or because of a leading assignment no allow rule can match, gets a suggestion
  that does not approve it (or none). Fixed in C001-M-05 (C001-T-133, Q-redirfix-01).
- Haiku 5.5 cache-read and cache-write prices stay at the base rate above 100 000 prompt tokens
  (C001-REQ-0232 as specified), so the cost estimate is low for those requests.
- WebFetch refuses a response that is refused for both its media type and its content coding
  with the media-type text; the spec leaves the winning text open (CR-42).

## [0.1.0-alpha.4] - 2026-12-02

C001-M-04 Built-in tools pre-release. No crate is published (`publish = false`).

### Added

- `oxigent-core` processes: shell location (Git Bash on Windows, with a warning when it is
  missing) and a process runner that ends the whole process tree on timeout, interrupt or drop
  (C001-T-048, C001-T-049); spill files for large results and saved images, readable by the
  session through step 1a of the permission order (C001-T-054); the secondary-request ledger
  that counts WebFetch and WebSearch usage in the run (C001-T-065).
- `oxigent-tools`: the Bash tool with its environment, working-directory carry-over, start-dir
  check and bounded output (C001-T-052, C001-T-053, C001-T-122); Read with token limits and
  context-window sizing (C001-T-055, C001-T-056); Write with the prior-read rule (C001-T-057);
  Edit with UTF-8 and UTF-16 files and single-file shell reads (C001-T-058); Glob and Grep with
  Read-deny filtering, ignore sources, output modes and paging (C001-T-059 to C001-T-061);
  WebFetch with URL and resolved-address checks, pinned direct connections, redirects, the
  300 s deadline, the proxy opt-in, HTML conversion, the 15-minute cache, the 10 MiB body cap,
  charset decoding and the content-coding refusal (C001-T-062 to C001-T-064, C001-T-123);
  WebSearch through the server-side search tool with domain filters and the 200-per-turn cap
  (C001-T-065); versioned description files for every built-in tool (C001-T-066).
- `oxigent` facade: the eight built-in tools offered by default under their reference names,
  an explicit tool selection, the key helper with its refresh on 401 or 403 (C001-T-050 parts),
  and the `web_fetch_via_proxy` opt-in.
- `oxigent-it`: the forwarding proxy's authority table; per-run TLS test certificates (`rcgen`,
  ring backend, dev-dependency only); the opt-in real-API WebSearch check, run on 2026-12-02:
  server-side search is available (C001-AS-04).

### Fixed

- A bare deny rule now removes a built-in tool from the model's tool definitions, as it does a
  custom tool (C001-REQ-0717).
- An update of `settings.json`, `permissions.json` or `trust.json` waiting for its lock now waits
  in the operating system's lock queue instead of polling every 50 ms, so a writer that saves
  back to back no longer starves another past the 5 s timeout (D-011, C001-TS-0790 on Windows).

### Known issues

- Spec defects D-002, D-003, D-005, D-006, D-007 and D-008 (see 0.1.0-alpha.3) are still open.
- D-009: the ERR-DIAG-009 text and the C001-TS-02020 canary disagree; C001-T-050 stays blocked
  for that row (owner: fix the spec later).
- D-010: the `env FOO=1 diff` row of C001-TS-0512 contradicts C001-IF-011 §4.3; C001-T-051 stays
  blocked for that row (owner: fix the spec later).
- WebFetch refuses a response that is refused for both its media type and its content coding
  with the media-type text; the spec leaves the winning text open (CR-42).

## [0.1.0-alpha.3] - 2026-12-01

C001-M-03 Permissions, settings and trust pre-release. No crate is published (`publish = false`).

### Added

- `oxigent-core` storage and settings: the storage directory with its project keys, update lock
  and atomic writes (C001-T-031); the settings sources and files (C001-T-032), their validation
  with diagnostics for skipped entries (C001-T-033), the merge of the layers with trust-based
  withholding (C001-T-034), workspace trust with the trust record and handler (C001-T-035), the
  sensitive keys of untrusted project files and the `settings_not_in_effect` message
  (C001-T-036), and the turn-start reload of permission rules, directories and proxy variables,
  with the model client rebuilt when the proxy variables change (C001-T-047).
- `oxigent-core` permissions: the rule grammar (C001-T-037), path patterns with lexical and
  resolved forms and the case rule (C001-T-038), the Bash analysis adapter on the command model
  (C001-T-039), the read-only command set and redirection targets (C001-T-040), working
  directories, protected paths and the outside-access blocks (C001-T-041), the four permission
  modes with the bypass opt-in and root check (C001-T-042), the permission engine with its
  decision order, which replaces the interim gate (C001-T-043), web-tool domain rules
  (C001-T-044), the permission callback with suggestions and denials (C001-T-045), and
  permission updates applied per destination layer and saved under the storage directory
  (C001-T-046).
- `oxigent` facade: the setting sources, programmatic settings, trust option and handler,
  storage directory, rule, directory and mode options wired into `query()` and `Client`.
- `oxigent-it`: a forwarding mode of the recording proxy.
- The CAP-06 to CAP-08 permission scenarios run as written (C001-T-119 to C001-T-121); the
  `test-linux-root` job runs the root rows of C001-TS-0714 and C001-TS-0721.

### Fixed

- A set-mode update in a permission callback answer is announced with a status message
  (C001-REQ-0712).

### Known issues

- Spec defects D-002, D-003 and D-005 (see 0.1.0-alpha.2) are still open.
- D-006 and D-007: two example rows of C001-TS-0788 cannot reach the permission callback (a
  built-in read approval and `bypassPermissions` approve the call first); their checks run on the
  engine. C001-T-046 is complete apart from those rows.
- D-008: a suggested Read or Edit rule names the lexical path only, so for a path whose lexical
  and resolved forms differ (a symbolic link, macOS `/var`, Windows short names) it does not
  approve the same call.
- On macOS the case rule is always unknown, so case variants of allowed paths prompt
  (C001-RISK-018, accepted).

## [0.1.0-alpha.2] - 2026-11-30

C001-M-02 Model client and agent loop pre-release. No crate is published (`publish = false`).

### Added

- `oxigent-model`: the model-client seam with a mocked client (C001-T-009), the model table
  (C001-T-010), base-URL and proxy rules with a recording test connector (C001-T-011), the HTTPS
  Messages API client on reqwest and rustls/ring (C001-T-013), request assembly with thinking,
  effort and cache markers (C001-T-014), retries with backoff, jitter and `retry-after`
  (C001-T-015), and usage and cost accounting (C001-T-016).
- `oxigent-it`: the in-process mock Messages API server and its `mock-api` binary (C001-T-012),
  test doubles (C001-T-021), and the `query()`-over-HTTP scenario suites (C001-T-114 to
  C001-T-118).
- `oxigent-core`: credential selection (C001-T-017), the diagnostics dispatcher (C001-T-018),
  the session task with ordered streams (C001-T-019), the tool runtime and schema rules
  (C001-T-020, C001-T-022), the turn loop with tool rounds and stop reasons (C001-T-023), partial
  messages (C001-T-024), fallback models (C001-T-025), the context account (C001-T-026),
  pending inputs of `Client` sessions (C001-T-028), max-turns and budget limits (C001-T-029),
  and interrupt, cancel, close and drop on a cancellation token tree (C001-T-030).
- `oxigent` facade: `query()`, `Client`, `MessageStream`, `Options` and the options builder with
  its validation, custom tools through `Tool` and `tool()`, the permission callback, the
  `DiagnosticSink` with optional `tracing` forwarding, and the typed `Error` (C001-T-018,
  C001-T-027).
- The early C001-NFR-001 benchmark `agent_step`, scenarios (a) and (b), with a p95 summary in
  the bench report (C001-T-104), and the opt-in `api-smoke` workflow against the real Messages
  API (C001-T-105).

### Known issues

- Spec defects D-002, D-003 and D-005 are open: the model-table format cannot express some model
  facts, one error-text scenario conflicts with protocol errors, and one budget example row of
  C001-TS-01074 cannot hold. C001-T-018 and C001-T-030 are complete apart from those rows.

## [0.1.0-alpha.1] - 2026-11-29

C001-M-01 Foundation pre-release. No crate is published (`publish = false`).

### Added

- Cargo workspace with the crates `oxigent-protocol`, `oxigent-model`, `oxigent-core`,
  `oxigent-tools`, `oxigent` (facade), `oxigent-cli` (binary `oxigent`) and the unpublished
  test crate `oxigent-it`; MSRV 1.98; licensed MIT OR Apache-2.0.
- CI on Linux, macOS and Windows: fmt, clippy, tests, Windows without Git Bash, Linux as root,
  MSRV, `cargo deny`, coverage report, metadata and publish guard, semver check, documentation,
  plus the `nfr`, `bench` and scheduled `audit` and `slow-tests` jobs (C001-T-002, C001-T-102).
  CI also runs on `v*` tags and keeps the coverage, `cargo deny` and test reports as artifacts.
- Dependency verification of every ADR pin, with the outcomes recorded in
  `docs/dependencies.md` (C001-T-003).
- Spikes and gates: the brush-parser adapter construct suite (C001-T-004), the HTML-to-Markdown
  converter on the html5ever tokenizer with its robustness gate (C001-T-005, C001-ADR-012), and
  the pseudo-terminal and console-control-event spike behind C001-ADR-011 (C001-T-103).
- `oxigent-protocol`: messages, content blocks, identifiers and usage with a lossless JSON
  round trip and forward-compatible unknown variants (C001-T-006); result, system, permission
  and diagnostic values, with permission values in the snake_case JSON form (C001-T-007).
- Schema harness: published schema copies in `schemas/v1/`, the in-memory schema registry
  helper `oxigent_it::schema`, schema tests of the protocol messages and permission values, and
  the blocking signature-sheet checker (C001-T-008).
