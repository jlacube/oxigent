# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) for the `oxigent` and
`oxigent-protocol` crates.

## [Unreleased]

## [0.1.0-alpha.7] - 2026-12-09

C001-M-07 pre-release (hardening): the session-reading functions and the CLI's
session additions, Windows fixes for the console and the line reader, the NFR test suite, the
crate documentation, and the parity checks against Claude Code and the TypeScript SDK. No crate is
published (`publish = false`).

### Added

- SDK: `list_sessions` lists the sessions of a folder as `SessionSummary` values, and
  `recent_exchanges` reads the last exchanges of a session as `Exchange` and `RecordedToolCall`
  values; both only read the session storage and start no session (C001-T-140, C001-T-141).
- CLI: `--list-sessions` prints the sessions of the working folder in `text`, or in the `json`
  format with the published schema `schemas/v1/cli-session-list.schema.json` (C001-T-142).
- CLI: a `-c` or `-r` run at a terminal in the `text` format shows the resume display, the last
  exchanges of the session, before its first turn (C001-T-143).
- CLI: a line-based conversation whose session can be resumed ends with the session line, which
  names the session `--resume` can open (C001-T-144).
- Crate documentation: links to the diagnostics mechanism, the transcript format, the output
  schemas, the Read tool's binary extensions and the safe-variable list, checked over the built
  HTML (C001-T-098).
- Test suites of the non-functional requirements: per-call overhead, interrupt latency, the canary
  secret, network isolation, file modes, kill-and-resume and malformed-input property tests
  (C001-T-089 to C001-T-094); release checks for the MSRV, the semver steps and an 80 % coverage
  gate per library crate (C001-T-095).
- Parity checks against Claude Code 2.1.332: the oracle runs (C001-T-096, C001-T-107,
  C001-T-108) and the opt-in evaluation of 20 scenarios, whose first report gives a C001-NFR-016
  ratio of 100 % (`docs/evaluation/`; C001-T-097, C001-T-109 to C001-T-111).

### Changed

- **Standard error of the CLI:** a line-based conversation whose session can be resumed now ends
  with the session line, and a `-c` or `-r` run at a terminal in the `text` format now shows the
  resume display before its first turn. A script that reads the last line of standard error, or
  expects it to be empty, sees these new lines. Standard output of every existing run kind, and
  the `json` and JSON-lines records, are unchanged (`75-rollout.md`, "CLI session additions").
- CLI on a Windows console: each input line is built from console key events, so input that
  arrives while a read is waiting is never lost; echo, Backspace, Enter, Ctrl+Z then Enter as the
  end of input and Ctrl+C are unchanged, while the console's line editing (arrow keys, F7 history,
  Insert) is no longer offered. A piped standard input, such as Git Bash's mintty, reads ahead like
  on Linux and macOS (C001-T-139; C001-ADR-015).
- Windows: every process the runtime starts (the Bash tool, the key helper, the session query,
  the OS-version lookup) runs off the runtime's console, through the process runner
  (C001-T-146, C001-T-072; C001-ADR-013, D-066).
- `query()` always starts as a task on the caller's runtime, which first awaits the OS-version
  lookup when the preset prompt is used: its first poll returns `Pending` even when the query
  reads no settings files, where it used to start inline. A start error is still the stream's
  first item, and no public signature changes (C001-CON-15, D-066).

### Fixed

- Windows: a keystroke could be lost after a prompt, which left the CLI waiting (D-052, D-057;
  C001-T-139, C001-T-146).
- An interrupt or cancel now stops a running key helper (C001-T-145).
- The cost of a request uses the model it was sent to, not the dated model ID of the answer
  (D-061), and an `allow_large` Read is sized against the context left in the session (D-060)
  (C001-T-107).
- The Bash tool's spill file is owner-only (D-053; C001-T-093).
- URL user info no longer shows in library texts; it reads `***@` instead. This covers the
  rejected base URL of ERR-CFG-016 (masked across the whole value, also in
  `InvalidBaseUrl::url`), a connection failure that names the request URL (ERR-API-008), the
  `<cause>` of WebFetch and WebSearch failures (ERR-TOOL-020), and `base_url` in the `Debug`
  output of `Options`. Command and tool output in results is unchanged (C001-T-018, C001-NFR-003).
- The key a key helper gives goes on the session's diagnostics scrubber list as soon as the
  helper runs (C001-T-018, C001-NFR-003).

## [0.1.0-alpha.6] - 2026-12-06

C001-M-06 pre-release: the `oxigent` command-line app (C001-IF-004), built on the public crates
only, and a Windows fix of the turn-start proxy merge. No crate is published (`publish = false`).

### Added

- The `oxigent` binary (crate `oxigent-cli`): `oxigent [OPTIONS] [PROMPT]` with
  `--output-format`, `--model`, `--permission-mode`, `--allow-bypass-permissions`,
  `--allowed-tools`, `--disallowed-tools`, `--max-turns`, `--cwd`, `--continue`, `--resume`,
  `--interactive`, `--help` and `--version`; an unknown or invalid flag is a usage error before
  any request (C001-T-078).
- Single-turn runs: a prompt argument runs one turn with the preset system prompt, the user,
  project, local and saved-permission settings layers and the SDK's environment variables;
  piped standard input without a prompt argument is the prompt (C001-T-079, C001-T-080).
- Output formats `text` (the result text), `json` (one result object per turn) and `jsonl` (every
  SDK message in order); standard output holds only the records in the JSON formats, and
  warnings, errors and prompts go to standard error (C001-T-081).
- A line-based conversation at a terminal, without a prompt argument or with `--interactive`:
  end of input, the word `exit` or an interrupt at the input prompt ends it, a failed turn keeps
  it open, and lines typed while a turn runs become later turns in order (C001-T-084).
- Approval prompts at the terminal: allow once, deny, or allow always when the permission engine
  suggests an update, with the update shown first (`Saved for this folder if you answer a:`);
  allow always saves the rule to the saved-permission file of the folder. Without a terminal a
  call that needs approval is denied; concurrent approval requests are shown one at a time
  (C001-T-085, C001-T-106).
- The trust question for a folder whose project settings hold sensitive keys: `y` trusts and
  remembers it; any other answer, end of input or no terminal does not trust it (C001-T-086).
- Session flags `--continue` (the most recent session of the working directory; no session is
  an error) and `--resume <SESSION_ID>`; exit statuses 0 (success), 1 (failed run), 2 (usage
  error), 3 (SDK error before a run), 130 (interrupt) and 143 (termination); a report of each
  error result and a `warning:` line for each SDK warning and withheld settings key on standard
  error (C001-T-087).
- Ctrl+C interrupts the running turn and returns to the input prompt (at the input prompt it
  ends the conversation); a termination (SIGTERM, Ctrl+Break) cancels the query (C001-T-088).
- Terminal safety: untrusted text on standard error (tool names, paths, rule text, API error
  messages, settings keys) is escaped so it shows no raw control characters; input typed ahead of
  a prompt is discarded with a notice; the restore sequence of C001-IF-004 is written before a
  prompt and at exit when model text held a control character that triggers it (C001-T-082,
  C001-T-083, C001-T-106).

### Changed

- **Compaction order (Q-compactorder-01).** In a compaction, the status message with the cleared
  status now comes before the compact-boundary message; `0.1.0-alpha.5` wrote the compact-boundary
  message first (C001-TS-1219; fixed in e48a65e).

### Fixed

- **Turn-start proxy merge on Windows (C001-T-136).** A proxy variable re-applied at a turn start
  now replaces a host variable whose name differs only in letter case (a reloaded `HTTPS_PROXY`
  over a host `https_proxy`), as at session start (C001-REQ-0836, C001-IF-014 §2);
  `0.1.0-alpha.5` kept the host value in that case. Likewise on Windows, the `env` key of a higher
  settings layer now removes the entries of lower layers whose names differ only in letter case
  (plan critic CR-78). Linux and macOS compare names letter for letter, as before.

### Notes

- **C001-REQ-1248 on Windows (D-044).** The restore-sequence scenarios run on Linux and macOS
  only; on Windows the unit-level checks (4) and (5) of the note under C001-TS-1332 stand in for
  them (C001-DOD-037).
- **C001-REQ-1242 on Windows (D-045).** The ConPTY probe of C001-T-083 (a2a3d48) showed that
  ConPTY adds raw control sequences of its own to every Windows terminal transcript, so
  C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 run on Linux and macOS only; on Windows
  the unit-level escaping check of the note under C001-TS-1321 (C001-T-086, C001-T-087,
  C001-T-106), the escape-module tests of C001-TC-084 and C001-TS-1304 stand in for them
  (Q-ctrlwindows-01).
- C001-TS-1302 and C001-TS-1328 run as unit tests of the permission and trust handlers on Linux and
  macOS (D-050, Q-d050-01).
- See `docs/parity-notes.md` (C001-CAP-12) for the documented differences.

## [0.1.0-alpha.5] - 2026-12-05

C001-M-05 pre-release: sessions, system prompt, project context and client-side compaction, and
the fix of the Bash permission defects D-012, D-013 and D-019 to D-041 (10-spec questions-log
Rounds 27 to 39). No crate is published (`publish = false`).

### Added

- Session transcripts in a documented JSON Lines format under the storage directory
  (`~/.oxigent` by default): `project.json`, `sessions/`, a session lock and one transcript per
  session, created at the first turn's setup. A failure there ends that turn with
  `turn_setup_failed`, and the next turn tries again; a session closed or killed before then
  leaves no transcript and cannot be resumed or forked (C001-T-067; D-016 to D-018).
- Continue, resume and fork. Resume restores the history, system prompt, recorded working
  directory, model, mode and usage totals; a dangling tool call gets an interrupted result; a
  session used by another writer is a typed session-in-use error; continue with the
  require-existing-session option and no session is a typed session-not-found error. A fork reads
  the original read-only and writes its own transcript with `forked_from` (C001-T-068 to
  C001-T-070).
- `Error::Storage` at start covers a storage directory that cannot be resolved and the storage
  failures at start of a resumed or continued session (ERR-STO-001; Q-resumestorage-01).
- Persistence off: no transcript, and spilled tool output goes to a per-query temporary directory
  `oxigent-spill-<16 hex>`, owner-only, removed at the end of the session (C001-T-071).
- System prompt: custom text, the preset with an appended text, or the base prompt, each followed
  by the environment block (working directory, platform, OS version and the Bash shell); prompts
  written from scratch with version headers (`base/1`, `preset/1`); resume reuses the recorded
  prompt only when its configuration digest matches (C001-T-072).
- Project context: the user memory file, then `CLAUDE.md`, `.claude/CLAUDE.md` and
  `CLAUDE.local.md` from the root to the working directory for each enabled settings source,
  with block comments stripped; subdirectory context added after successful Read, Write and Edit
  calls (C001-T-073).
- Client-side compaction at the context threshold (window minus 33 000 tokens, or the
  `autoCompactWindow` setting): status `compacting`, an `auto` boundary with `pre_tokens`, the
  summary with the recent tail, a compaction record, then the rebuilt system prompt, re-read
  project context and up to 5 recently used files. A prompt-too-long rejection compacts once and
  resends; endings `prompt_too_long`, `rapid_refill_breaker` (after 3 refilling compactions in a
  turn) and `api_error` on a failed summary (C001-T-074 to C001-T-076, C001-T-124).

### Changed

- `transcript-record.schema.json`: revised description (C001-T-067).
- The kill-injection method of C001-NFR-008 starts after the first reported record.
- Bash permission analysis follows the spec revision for D-012, D-013 and D-019 to D-041
  (C001-T-133 to C001-T-135). Suggestions now approve Bash calls with redirection or `tee`
  targets and with leading assignments. Users of `0.1.0-alpha.4.1` see these changes:
  - Some Bash commands that ran without a prompt now ask: evaluating constructs and subcommands
    need an allow rule equal to their text; read-only approval is narrower (option spellings,
    `xargs` inputs, path-valued options, directory changes inside a command and the directories a
    relative path can name are checked); `git` is read-only only in a normal repository, checked
    without starting git, and never in a partial clone; `>&WORD` with a file name is a checked
    write.
  - Deny and ask rules match more commands (the unquoted text, without `exec` and `env`; a bare
    `Bash` or `*` rule matches every Bash call). A Bash rule that names a redirection, such as
    `Bash(curl * > *)`, no longer matches by it and is reported with a warning; write such rules
    as Edit and Read rules.
  - On Windows, Git Bash paths without a drive and `~` words follow the session's Git Bash mount
    table and `HOME` (one extra Git Bash start in a session that meets such a word; on Unix `~`
    follows the tool environment's `HOME`). When a mount-table line fits more than one split, the
    session has neither table nor `HOME`, and such words cannot be resolved (D-038).
  - A command with more than 8 nested `case` commands is unparseable and asks in every mode but
    `bypassPermissions` (a `case` counts 8 nesting levels; D-040).
  - On Windows, path components are compared as Windows opens them (trailing dots and spaces,
    stream suffixes; D-033); `.bash_aliases` and `.bashrc.d` are protected (D-034).
- Confirmation runs recorded by C001-T-134: Git Bash 5.2.26 runs every form the spec lists as
  evaluating, except `printf %d` and `test -eq` (zsh only), and `unset 'a[$(…)]'` evaluates only
  when `a` is an array (D-023, D-039); a parser stack overflow occurs at 10 000 nesting levels on
  a 2 MiB stack, far above the bound (D-031).

### Known issues

- brush-parser 0.5.0 parses no `case` command inside a subshell, so such commands are
  unparseable and ask for permission (spec-compliant; D-040 closure).
- Recently used files are not restored after a resume: the compaction record has no field for
  them (C001-T-075).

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
