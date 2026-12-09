---
capability: sessions
inventory_only: false
updated: 2026-12-09
---
# CAP-sessions — Living specification

## Requirements

### C001-REQ-0901 — Create a transcript for each new session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the setup of the first turn of a new session starts and transcript persistence is not switched off, THE runtime SHALL create, before that turn's first model request, a transcript in session storage identified by the session's new session ID in UUID format, together with every missing directory of its path.
- **Rationale:** F-20 kept in part: persist (C001-DEC-005, C001-DEC-009); F-20 (`persistSession` default true; session IDs are UUIDs); RC-30. Creation time: Q-transcriptcreate-01 (10-spec questions-log Round 27, defect D-017). A failure to create the transcript or a directory of its path is a failure before the turn's first model request, which C001-REQ-0145 reports with terminal reason `turn_setup_failed` (C001-TS-01088); `Error::Storage` (ERR-STO-001) remains for storage failures at start: a storage directory that cannot be resolved, and, for a resumed or continued session, an I/O failure on its session lock file or on the append of its interrupted-call result (C001-IF-010 §1; Q-resumestorage-01). When that creation fails, the session stays open and the setup of each later turn tries again while the transcript does not exist; a transcript created at a later turn holds what the session history holds, without the user messages of the earlier turns, which ended with `turn_setup_failed` and were added to neither (C001-IF-010 §1; architecture §6.2). The session ID exists from the start, so the init message reports it (C001-REQ-0902) before the transcript exists. Turn states: [state-machines.md](../../40-domain/state-machines.md) §1.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0901.1

#### C001-AC-0901.1 — A new session gets a transcript and a new UUID
```gherkin
Scenario: C001-TS-0901 — Transcript created for a new session
  Given session storage holds no transcript
  When the application starts a query with the prompt "hello"
  Then session storage holds exactly one transcript
  And its session ID matches the UUID format "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx" in lowercase hexadecimal
```
```gherkin
Scenario: C001-TS-0902 — Concurrent new sessions get distinct IDs and transcripts
  Given session storage holds no transcript
  When 20 queries start new sessions in "/work/proj" at the same time
  Then session storage holds 20 transcripts with 20 distinct session IDs
  And each transcript holds only the records of its own query
```
```gherkin
Scenario: C001-TS-0947 — A transcript created at turn 2 after turn 1 could not create it
  Given an open Client that has started a new session in "/work/proj"
  And a regular file occupies the `sessions/` path under the project key of "/work/proj" (C001-IF-010 §2)
  And turn 1 with the user message "first" has ended with a result message of subtype "error_during_execution" and terminal reason "turn_setup_failed"
  And the test has then removed that regular file
  And the mocked model client answers the next request with the text "two" and stop reason "end_turn"
  When the application sends turn 2 with the user message "second"
  Then turn 2 ends with a result message of subtype "success"
  And session storage holds exactly one transcript, named by the session ID of the init message
  And that transcript starts with its `session_start` record, followed only by the records of turn 2: one `system_prompt` record, the user message "second", the assistant message "two" and one `turn_end` record
  And no record of the transcript holds the text "first"
  And the mocked model client has received exactly 1 request, whose messages hold the user message "second" and no message with the text "first"
```
Rule source: C001-IF-010 §1 (the files of a new session and the transcript created at a later turn)
and [architecture.md](../../60-architecture/architecture.md) §6.2.
```gherkin
@unit
Scenario Outline: C001-TS-0948 — No home directory and no storage-directory option at start (<variant>)
  Given the options set no storage-directory option and session persistence <persistence>
  And <session>
  And the start code resolves the home directory through a resolver that the test injects, which returns no home directory
  When the test runs the start of the session, the Resolving step of the session state machine (state-machines.md §5), with these options and the mocked model client
  Then <outcome>
  And the mocked model client has received 0 requests

  Examples:
    | variant                  | persistence | session                                                                                      | outcome                                                                                                                                                                                           |
    | new session              | on          | the options set neither the resume nor the continue option                                   | the start fails with the typed storage error (Error::Storage, code ERR-STO-001) whose Display text is "cannot use ~/.oxigent: no home directory", whose path is "~/.oxigent" and whose source is an io::Error of kind NotFound |
    | resume of a valid UUID   | on          | the resume option is "3f2b9c1e-8a4d-4c6b-9e7f-0a1b2c3d4e5f", a valid UUID                   | the start fails with that same typed storage error (Error::Storage, code ERR-STO-001, the same Display text, path and source kind), not with Error::SessionNotFound                              |
    | persistence off          | off         | the options set neither the resume nor the continue option                                   | the start does not fail                                                                                                                                                                           |
```
Below the system boundary (critic CR-64): an end-to-end run cannot reach a process without a home
directory, because `std::env::home_dir` falls back to the user database on Linux and macOS when
`HOME` is unset and to the profile directory on Windows when `USERPROFILE` is unset. The rule is
the ERR-STO-001 row of [errors.md](../../50-interfaces/errors.md), C001-IF-010 §1 and the
Resolving rows of [state-machines.md](../../40-domain/state-machines.md) §5. A refactoring that
keeps the outcome may rename the start function that the test runs.

### C001-REQ-0902 — Report the session ID
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL report the session ID in the init message and in every result message of the session.
- **Rationale:** F-20 (session ID on every `result` and as `session_id` on the init message); F-06, F-07 (C001-US-0104, C001-US-0106).
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0902.1

#### C001-AC-0902.1 — Init and every result message carry the session ID
```gherkin
Scenario: C001-TS-0903 — Session ID on init and results across turns
  Given an open Client that has started a new session
  When the application sends 3 turns
  Then the init message and the 3 result messages carry the same session ID
  And that ID names the transcript in session storage
```

### C001-REQ-0903 — Append each completed message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime completes a user message, an assistant message, a tool result or a compaction summary of a persisted session, THE runtime SHALL append it to the session transcript before it sends the next model request or ends the turn.
- **Rationale:** RC-30 (each transcript line is a message, tool use or result, or metadata); a process that dies loses at most the message in progress (RC-09). Compaction summaries come from C001-CAP-10.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0903.1

#### C001-AC-0903.1 — Each completed message is appended before the next request or the end of the turn
```gherkin
Scenario: C001-TS-0904 — Records of a turn with one tool call
  Given the mocked model client answers the prompt "list files" with a Read call and then with the text "done"
  When the turn completes
  Then the transcript holds, in order, the user message, the assistant message with the tool call, the tool result and the assistant message "done"
```
```gherkin
Scenario: C001-TS-0905 — The tool result is on disk when the next request is sent
  Given the mocked model client inspects the transcript when it receives each request
  When a turn runs with one Read call
  Then at the second model request the transcript already holds the tool result record
  And at the end of the turn it holds the final assistant message
```
```gherkin
Scenario: C001-TS-0906 — Killed process keeps every completed record (C001-NFR-008)
  Given a child process runs a scripted 5-turn session with tool calls
  When the parent kills the child at a random point and then resumes the session, 200 times per platform
  Then every resume succeeds without an error
  And each restored history holds every record the child reported as completed
  And at most the one record being written at the kill is missing
```
Kill point (critic CR-62; the scenario text stays unchanged, Q-sessionscenarios-01): the random
point falls after the child has reported its first completed transcript record, as the Method of
C001-NFR-008 in [nfr.md](../../30-nfr/nfr.md) states.

### C001-REQ-0904 — Record the session metadata needed for resume
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn of a persisted session ends, THE runtime SHALL record in the transcript the primary working directory, the model, the permission mode and the cumulative usage and cost totals of the session.
- **Rationale:** RC-30 restore rules (model, permission mode); F-20 (usage totals restored on resume or fork); C001-REQ-0913, C001-REQ-0915. The recorded working directory is the one a resumed session continues in (C001-REQ-0929). The record is written when the session's transcript exists; a turn whose setup could not create it records nothing (C001-IF-010 §1; C001-TS-0947).
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0904.1

#### C001-AC-0904.1 — Resume metadata is recorded at the end of each turn
```gherkin
Scenario: C001-TS-0907 — Metadata after two turns
  Given a session in "/work/proj" with model "m-1" and permission mode "acceptEdits"
  And turn 1 used 100 input and 20 output tokens and turn 2 used 50 input and 10 output tokens
  When turn 2 ends
  Then the transcript records the working directory "/work/proj", the model "m-1" and the mode "acceptEdits"
  And it records cumulative totals of 150 input and 30 output tokens with the matching cost
```

### C001-REQ-0905 — Own transcript format
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL write each transcript as JSON Lines, one record per line, in the record format of C001-IF-009.
- **Rationale:** C001-DEC-009 (own documented format); C001-NG-07 (Claude Code's transcript format is never written). One record per line lets an append survive a crash without rewriting the file.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0905.1

#### C001-AC-0905.1 — Transcripts are JSON Lines in the documented record format
```gherkin
Scenario: C001-TS-0908 — Every line is one documented record
  Given a session of 3 turns with tool calls, a denied call and a compaction summary
  When the session ends
  Then every line of the transcript parses as exactly one JSON object
  And every object validates against the documented transcript record schema
```
```gherkin
Scenario: C001-TS-0909 — A truncated last line after a kill does not corrupt later appends
  Given session S whose transcript ends with a partial line left by a kill
  When a query resumes session S and completes one turn
  Then the resume succeeds without an error
  And a second resume restores the history of S including the new turn
  And every line written by the resumed query parses as one documented record
```

### C001-REQ-0906 — Transcripts keyed by working directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL keep each transcript in session storage under a key derived from the canonical absolute path of the primary working directory.
- **Rationale:** RC-30 (transcripts grouped per project directory); needed by continue (C001-REQ-0908).
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0906.1

#### C001-AC-0906.1 — Transcripts are keyed by the canonical working directory
```gherkin
Scenario Outline: C001-TS-0910 — Same key for every spelling of one directory
  Given "/home/u/link-to-proj" is a symbolic link to "/work/proj"
  And a first session ran with the primary working directory "/work/proj"
  When a second session runs with the primary working directory "<cwd>"
  Then its transcript is stored under the <key> key as the first session's transcript

  Examples:
    | cwd                    | key       |
    | /work/proj/            | same      |
    | /work/./proj           | same      |
    | /home/u/link-to-proj   | same      |
    | /work/proj2            | a different |
    | /work/proj/sub         | a different |
```

### C001-REQ-0907 — Owner-only access to transcripts
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL create transcript files, spilled tool-output files and their directories with access for the owning user only, file mode 0600 and directory mode 0700, on Linux and macOS.
- **Rationale:** Transcripts hold the conversation and tool output, which can include secrets (NFR-D-03). Spilled outputs per C001-US-0305.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0907.1

#### C001-AC-0907.1 — Transcripts and spilled outputs are owner-only on Linux and macOS
```gherkin
Scenario: C001-TS-0911 — Modes under a permissive umask
  Given the process runs on Linux or macOS with umask 0022 and session storage does not exist
  When a session runs a turn whose Bash tool output is large enough to be spilled to a file
  Then the transcript file and the spilled tool-output file have mode 0600
  And every directory the runtime created for them has mode 0700
```

### C001-REQ-0908 — Continue the most recent session of the directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the continue option, THE runtime SHALL resume the session of the primary working directory whose transcript was updated last.
- **Rationale:** F-20 `continue`; RC-30 (most recent session of the directory). Resume rules C001-REQ-0911 to C001-REQ-0917 apply. The CLI flag is C001-US-1207.
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0908.1

#### C001-AC-0908.1 — Continue resumes the last-updated session of the directory
```gherkin
Scenario: C001-TS-0912 — Most recent session of this directory wins
  Given session A of "/work/proj" was last updated at 10:00 and session B of "/work/proj" at 11:00
  And session C of "/work/other" was last updated at 12:00
  When a query starts in "/work/proj" with the continue option
  Then the init message carries the session ID of B
  And the turn is appended to the transcript of B
```
```gherkin
Scenario: C001-TS-0913 — Resuming an older session makes it the most recent
  Given sessions A (10:00) and B (11:00) of "/work/proj"
  And a query resumed A and completed a turn at 12:00
  When a query starts in "/work/proj" with the continue option
  Then the init message carries the session ID of A
```

### C001-REQ-0909 — Continue with no earlier session starts a new one
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the continue option and without the require-existing-session option, and session storage holds no session of the primary working directory, THE runtime SHALL start a new session.
- **Rationale:** C001-US-0902 leaves the outcome to requirements. A new session lets a caller always pass continue on the first run in a directory; the init message reports the new session ID (C001-REQ-0902). A caller that needs an existing session sets the require-existing-session option (C001-REQ-0928), as the CLI app does (C001-REQ-1229).
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0909.1

#### C001-AC-0909.1 — Continue without the require-existing-session option and with no earlier session starts a new one
```gherkin
Scenario: C001-TS-0914 — First continue in a directory
  Given session storage holds sessions of "/work/other" only
  When a query starts in "/work/proj" with the continue option and without the require-existing-session option
  Then the init message carries a new session ID
  And session storage holds a new transcript for "/work/proj"
  And the transcripts of "/work/other" are unchanged
```
```gherkin
@oracle
Scenario: C001-TS-0939 — Compare continue with no earlier session with Claude Code
  Given an empty directory D for which neither the runtime nor Claude Code 2.1.332 has a session
  When the runtime starts a query in D with the continue option and the prompt "hello", and Claude Code runs "-p --continue" with the prompt "hello" in D
  Then the parity notes record, for each, whether a new session was started or the run failed, and the error text if it failed
```

### C001-REQ-0910 — Continue and resume exclude each other
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a query sets both the continue option and the resume option, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** Constitution Principle 5; invalid options are rejected before the first request (C001-US-0110).
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0910.1

#### C001-AC-0910.1 — Continue and resume together fail before any request
```gherkin
Scenario: C001-TS-0915 — Continue and resume both set
  Given session S exists
  When a query starts with the continue option and the resume option naming S
  Then the query fails with the typed conflicting-session-options error
  And the mocked model client receives no model request
  And the transcript of S is unchanged
```

### C001-REQ-0928 — Continue only an existing session on request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHERE the require-existing-session option is set, WHEN a query starts with the continue option and session storage holds no session of the primary working directory, THE SDK SHALL fail the query with a typed session-not-found error before the first model request.
- **Rationale:** Reconciles C001-REQ-0909 (the SDK default starts a new session) with C001-REQ-1229 (the CLI app's continue flag fails when there is nothing to continue): the option `require_existing_session` of C001-IF-001 §10 selects the failure; error `Error::SessionNotFound`, code ERR-SES-001 (errors.md §1). Without the continue option the option has no effect: resume already fails for an unknown session ID (C001-REQ-0918). Constitution Principle 5.
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0928.1

#### C001-AC-0928.1 — With require-existing-session, continue with no session of the directory fails with session-not-found before any request
```gherkin
Scenario: C001-TS-0936 — Nothing to continue
  Given session storage holds sessions of "/work/other" only
  When a query starts in "/work/proj" with the continue option and the require-existing-session option
  Then the query fails with the typed session-not-found error (Error::SessionNotFound, code ERR-SES-001)
  And the mocked model client receives no model request
  And session storage holds no transcript for "/work/proj" and the transcripts of "/work/other" are unchanged
```
```gherkin
Scenario: C001-TS-0937 — An existing session is continued as usual
  Given session S is the last-updated session of "/work/proj"
  When a query starts in "/work/proj" with the continue option and the require-existing-session option
  Then the init message carries the session ID of S
  And the turn's records are appended to the transcript of S
```
```gherkin
Scenario Outline: C001-TS-0938 — The option alone has no effect
  Given session storage holds no session of "/work/proj"
  When a query starts in "/work/proj" with the require-existing-session option and <other>
  Then <outcome>

  Examples:
    | other                                         | outcome                                                                 |
    | no continue or resume option                  | the init message carries a new session ID and a new transcript exists   |
    | the resume option naming an unknown UUID      | the query fails with the typed session-not-found error, as without the option |
```

### C001-REQ-0911 — Resume appends to the same session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the resume option, THE runtime SHALL append the query's turns to the existing transcript of the named session, under the same session ID and the same project key.
- **Rationale:** F-20 `resume`; RC-30 (reopens a session under the same ID and appends). The transcript stays where it was created, under the key of its recorded working directory (C001-REQ-0906, C001-REQ-0929), also when it was found under another directory (C001-REQ-0920), so continue from that directory finds it (C001-REQ-0908).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0911.1

#### C001-AC-0911.1 — Resume appends under the same session ID
```gherkin
Scenario: C001-TS-0916 — Resumed turns join the existing transcript
  Given session S with N transcript lines
  When a query resumes S and completes one turn
  Then the init and result messages carry the session ID of S
  And the first N lines of the transcript of S are unchanged and new records follow them
  And session storage holds no additional transcript
```
```gherkin
Scenario: C001-TS-0940 — A session resumed from another directory stays under its project key
  Given session T with N transcript lines and no session of "/work/b"
  When a query in "/work/b" resumes T and completes one turn
  Then the transcript of T, under the project key of "/work/a", holds its first N lines unchanged followed by the new records
  And session storage holds no transcript under the project key of "/work/b"
  And a later query in "/work/a" with the continue option carries the session ID of T in its init message
```
```gherkin
Scenario Outline: C001-TS-0946 — Storage failure at the start of a resumed or continued session (<failure>, <mode>)
  Given session S is the last-updated session of "/work/proj" and its transcript ends with a Bash tool call that has no result
  And <setup>
  And the transcript of S is copied byte for byte before the query starts
  When a query in "/work/proj" with the prompt "next" <mode>
  Then the stream's first and only item is the typed storage error (Error::Storage, code ERR-STO-001), whose message names <path>
  And the mocked model client receives 0 requests
  And the transcript of S is byte-identical to its copy
  And session storage holds no new transcript
  And <after>

  Examples:
    | failure                           | mode                            | setup                                                                                                                       | path                                 | after                                                                                                                    |
    | lock file not openable            | resumes S                       | an empty directory occupies the path of the session lock file of S (C001-IF-010 §2)                                         | the path of the session lock file of S | that directory still exists and is empty                                                                                 |
    | lock file not openable            | starts with the continue option | an empty directory occupies the path of the session lock file of S (C001-IF-010 §2)                                         | the path of the session lock file of S | that directory still exists and is empty                                                                                 |
    | interrupted result not appendable | resumes S                       | the transcript file of S is made read-only: the read-only attribute on Windows, mode 0400 on Linux and macOS (test not run as root) | the path of the transcript of S      | while the failed query's stream is still alive, an exclusive try_lock that the test takes on the session lock file of S succeeds |
    | interrupted result not appendable | starts with the continue option | the transcript file of S is made read-only: the read-only attribute on Windows, mode 0400 on Linux and macOS (test not run as root) | the path of the transcript of S      | while the failed query's stream is still alive, an exclusive try_lock that the test takes on the session lock file of S succeeds |
```

### C001-REQ-0912 — Restore history from the last compaction
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes a session, THE runtime SHALL send the model the session history from the last compaction summary onward, or the whole history when the session was never compacted.
- **Rationale:** RC-30 (history from the last compaction summary onward); compaction is C001-CAP-10.
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0912.1

#### C001-AC-0912.1 — The model receives history from the last compaction summary onward
```gherkin
Scenario Outline: C001-TS-0917 — Restored history
  Given session S <history>
  When a query resumes S with the prompt "next"
  Then the first model request holds <sent> followed by the prompt "next"

  Examples:
    | history                                                              | sent                                                            |
    | holds turns 1 to 3 and was never compacted                           | the messages of turns 1 to 3                                    |
    | holds turns 1 to 3, a compaction summary, then turn 4                | the compaction summary and turn 4, and no message of turns 1 to 3 |
    | holds two compaction summaries, the second after turn 5, then turn 6 | the second summary and turn 6 only                              |
```

### C001-REQ-0913 — Restore model and permission mode
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes a session, THE runtime SHALL restore the model and the permission mode recorded in the transcript, except a value that the query options set.
- **Rationale:** RC-30 (model and permission mode restored); dedicated options win (C001-REQ-0812).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0913.1

#### C001-AC-0913.1 — Model and permission mode are restored unless the options set them
```gherkin
Scenario Outline: C001-TS-0918 — Restored model and mode
  Given session S recorded the model "m-1" and the permission mode "acceptEdits"
  And a recording permission callback is registered
  When a query resumes S with <options>
  Then the first model request names the model "<model>"
  And a Write call on "/work/proj/a.rs" <outcome>

  Examples:
    | options                                   | model | outcome                         |
    | no model and no permission-mode option    | m-1   | runs without a callback call    |
    | the model option "m-2"                    | m-2   | runs without a callback call    |
    | the permission-mode option "default"      | m-1   | makes the callback be called    |
```

### C001-REQ-0914 — No restored bypassPermissions without the opt-in
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission mode recorded in a resumed transcript is `bypassPermissions` and the resuming query lacks the bypass opt-in, THEN THE runtime SHALL resume the session in the `default` mode and emit a diagnostics warning.
- **Rationale:** RC-30 (permission mode restored "with listed exceptions"); RC-24 (bypass must be enabled at launch); C001-REQ-0707.
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0914.1

#### C001-AC-0914.1 — A recorded bypassPermissions mode needs the opt-in of the resuming query
```gherkin
Scenario Outline: C001-TS-0919 — Resuming a bypass session
  Given session S recorded the permission mode "bypassPermissions"
  And the resuming query <opt-in> the bypass opt-in
  And a recording permission callback is registered
  When a query resumes S and the model requests a Bash call "make release"
  Then <outcome>
  And the diagnostics channel holds <warnings> warning about the restored mode

  Examples:
    | opt-in       | outcome                                         | warnings |
    | does not give| the callback is called for "make release"       | 1        |
    | gives        | "make release" runs without a callback call     | 0        |
```

### C001-REQ-0915 — Restore usage totals
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes or forks a session, THE runtime SHALL start the session's cumulative usage and cost totals from the totals recorded in the transcript.
- **Rationale:** F-20 (usage totals are restored on resume or fork, CLI 2.1.277+); usage and cost per C001-US-0207.
- **Stories:** C001-US-0903, C001-US-0904
- **Priority:** Must
- **Acceptance:** C001-AC-0915.1

#### C001-AC-0915.1 — Usage totals continue from the recorded totals
```gherkin
Scenario Outline: C001-TS-0920 — Totals after resume or fork
  Given session S recorded cumulative totals of 1000 input tokens, 200 output tokens and a cost of 0.0500 USD
  When a query <mode> S and completes one turn of 100 input and 10 output tokens
  Then the result message reports cumulative totals of 1100 input and 210 output tokens
  And a cumulative cost equal to 0.0500 USD plus the cost of the new turn

  Examples:
    | mode                       |
    | resumes                    |
    | resumes with the fork of   |
```

### C001-REQ-0916 — Tools, directories and rules come from the resuming query
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes a session, THE runtime SHALL take the tool selection, the additional directories and the permission rules from the resuming query's options and settings, not from the transcript.
- **Rationale:** RC-30 (tool flags and `--add-dir` are not restored; pass them again).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0916.1

#### C001-AC-0916.1 — Tools, directories and rules come from the resuming query
```gherkin
Scenario: C001-TS-0921 — Grants of the original query are not restored
  Given session S ran with the additional directory "/work/lib", the allow rule "Bash(make *)" and the deny rule "WebSearch"
  And a recording permission callback is registered
  When a query resumes S with none of these options
  Then a Read call on "/work/lib/a.rs" makes the callback be called
  And a Bash call "make release" makes the callback be called
  And the tool definitions of the first model request contain WebSearch
```

### C001-REQ-0917 — Do not rerun an interrupted tool call
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the transcript of a resumed session ends with a tool call that has no recorded result, THEN THE runtime SHALL record an error tool result stating that the call was interrupted, without running the tool.
- **Rationale:** RC-09 and RC-30 (a tool that was running when the process died is not rerun); every tool call needs one tool result (RC-02). A failure to append this result to the transcript fails the start with `Error::Storage` (ERR-STO-001), before any model request (C001-IF-010 §1; Q-resumestorage-01).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0917.1

#### C001-AC-0917.1 — An interrupted tool call is closed with an error result, not rerun
```gherkin
Scenario: C001-TS-0922 — Process killed while a tool ran
  Given a child process ran session S and was killed while a Bash call "touch /tmp/marker-917 && sleep 60" was running
  And the transcript of S ends with that tool call and no result for it
  And "/tmp/marker-917" was removed after the kill
  When a query resumes S
  Then the transcript of S holds an error tool result for that tool-use ID stating that the call was interrupted
  And the first model request carries that error tool result
  And "/tmp/marker-917" does not exist
```

### C001-REQ-0918 — Unknown session ID
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the session ID of the resume option is not a UUID or matches no transcript in session storage, THEN THE SDK SHALL fail the query with a typed session-not-found error before the first model request.
- **Rationale:** C001-US-0903 (typed error for an unknown ID, C001-US-0109). Accepting only UUIDs keeps the ID from naming a path outside session storage.
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0918.1

#### C001-AC-0918.1 — An invalid or unknown session ID fails with session-not-found
```gherkin
Scenario Outline: C001-TS-0923 — Resume with a bad session ID
  Given session storage holds session S only
  When a query starts with the resume option "<id>"
  Then the query fails with the typed session-not-found error
  And the mocked model client receives no model request
  And no file is created or modified inside or outside session storage

  Examples:
    | id                                      |
    | not-a-uuid                              |
    | ../../../etc/passwd                     |
    | ..\..\Windows\win.ini                   |
    | 00000000-0000-0000-0000-000000000000/.. |
    | 3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b    |
```

### C001-REQ-0919 — A session open elsewhere cannot be resumed
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a query resumes, without forking, a session that another query holds open in a process that is still running, THEN THE SDK SHALL fail the query with a typed session-in-use error before the first model request.
- **Rationale:** RC-30 (two writers of one transcript can lose messages; the reference advises forking). C001-US-0903 leaves the slice's behaviour to requirements; failing early prevents silent loss, and forking stays possible (C001-REQ-0924). A process that has ended, by a kill or a crash included, holds no session: the session lock is an OS file lock that the OS releases when the process dies (C001-IF-010 §5, C001-COMP-007), so a later resume succeeds without manual clean-up (C001-NFR-008). Two queries of one process exclude each other the same way. A session that has not yet run the setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown (C001-REQ-0918; C001-IF-010 §5). Error `Error::SessionInUse`, code ERR-SES-002 (errors.md §1).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0919.1

#### C001-AC-0919.1 — A session held open elsewhere cannot be resumed without forking
```gherkin
Scenario Outline: C001-TS-0924 — Session in use
  Given session S is held open by <holder>
  When another query resumes S without forking
  Then that query fails with the typed session-in-use error (Error::SessionInUse, code ERR-SES-002)
  And the mocked model client receives no model request for it
  And the transcript of S holds only the records of the holder

  Examples:
    | holder                                          |
    | an open Client in another process               |
    | an open Client in the same process              |
```
```gherkin
Scenario: C001-TS-0925 — Two simultaneous resumes, one winner
  Given session S is not open anywhere
  When two processes resume S at the same moment
  Then exactly one query starts and the other fails with the typed session-in-use error
  And the transcript of S holds the records of one query only
```
```gherkin
Scenario Outline: C001-TS-0926 — A holder that ended releases the session
  Given session S was held open by a Client in a child process
  And the holder ended by <end>
  When a query resumes S without forking
  Then the query starts and appends to the transcript of S

  Examples:
    | end                                  |
    | a normal close of the Client         |
    | a kill of the child process          |
```

### C001-REQ-0920 — Find a session in any working directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resolves the session ID of the resume option, THE runtime SHALL search the session storage of every working directory.
- **Rationale:** F-20 (lookup spans project directories since CLI 2.1.223); RC-30. A session found under another directory continues in its recorded working directory (C001-REQ-0929).
- **Stories:** C001-US-0903
- **Priority:** Should
- **Acceptance:** C001-AC-0920.1

#### C001-AC-0920.1 — Resume finds a session of any working directory
```gherkin
Scenario: C001-TS-0927 — Session created in another directory
  Given session T was created with the primary working directory "/work/a"
  When a query starts in "/work/b" with the resume option naming T
  Then the init message carries the session ID of T
  And the new turn is appended to the transcript of T
```
The working directory of that session and the warning are C001-AC-0929.1 and C001-AC-0930.1.

### C001-REQ-0929 — Resume in the recorded working directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes or forks a session, THE runtime SHALL use the primary working directory recorded in that session's transcript as the primary working directory of the resumed or forked session, in place of the resuming query's working directory.
- **Rationale:** Critic CR-8. The history's relative paths, the reused system prompt with its environment block (C001-REQ-1105, C001-REQ-1106) and the project context in the history all refer to the recorded directory; continuing them in another directory would point the model's paths at another project. The primary working directory then also decides the working-directory boundary (C001-REQ-0739), the settings files and trust (C001-REQ-0804, C001-REQ-0805, C001-REQ-0825), the Bash start directory and the project key of the appended records (C001-REQ-0911). Tool selection, additional directories and rules still come from the resuming query (C001-REQ-0916), its settings read in the recorded directory. Matters only with C001-REQ-0920, so it has the same priority. Recommended option of Q-resumecwd-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0903
- **Priority:** Should
- **Acceptance:** C001-AC-0929.1

#### C001-AC-0929.1 — A resumed or forked session runs in the working directory recorded in its transcript
```gherkin
Scenario Outline: C001-TS-0941 — Resume T from "/work/b" (<mode>)
  Given session T, whose recorded system prompt states the working directory "/work/a"
  And "/work/a/notes.txt" holds "A-NOTES" and "/work/b/notes.txt" holds "B-NOTES"
  When a query whose cwd option is "/work/b" <mode> T and the model requests a Bash call "pwd" and a Read call on "notes.txt"
  Then the Bash tool result holds the standard output "/work/a"
  And the Read tool result holds "A-NOTES" and not "B-NOTES"
  And the system prompt of the first model request is the recorded system prompt of T
  And <storage>

  Examples:
    | mode                    | storage                                                                         |
    | resumes                 | the new records are appended to the transcript of T under the project key of "/work/a" |
    | resumes with the fork of | the fork's transcript lies under the project key of "/work/a" and records the working directory "/work/a" |
```
```gherkin
Scenario: C001-TS-0942 — Settings, trust and the working-directory boundary come from the recorded directory
  Given the "project" settings source is selected and the trust record holds "/work/a" and "/work/b"
  And "/work/a/.claude/settings.json" allows "Bash(make a)" and "/work/b/.claude/settings.json" allows "Bash(make b)"
  And a recording permission callback is registered
  When a query in "/work/b" resumes T and the model requests a Bash call "make a", a Bash call "make b" and a Read call on "/work/b/notes.txt"
  Then "make a" runs without a callback call
  And the callback is called for "make b" and for the Read on "/work/b/notes.txt"
```
```gherkin
Scenario: C001-TS-0943 — Tool selection and rules still come from the resuming query
  Given session T ran with the allow rule "Bash(make t)"
  And a recording permission callback is registered
  When a query in "/work/b" with the allow rule "Bash(make q)" and the disallowed tool "WebSearch" resumes T and the model requests Bash calls "make q" and "make t"
  Then "make q" runs without a callback call and the callback is called for "make t"
  And the tool definitions of the first model request do not contain WebSearch
```
```gherkin
Scenario Outline: C001-TS-0945 — Resume T after its recorded directory <change> (<mode>)
  Given session T, and "/work/a" <state>
  And the transcript of T is copied byte for byte before the query starts
  When a query whose cwd option is "/work/b" <mode> T
  Then starting the query fails with the configuration error ERR-CFG-004, whose option is "resume" and whose message names "/work/a"
  And the mocked model client receives 0 requests
  And the transcript of T is byte-identical to its copy
  And no new transcript exists under the project keys of "/work/a" and "/work/b"

  Examples:
    | change                  | state                                       | mode                     |
    | was removed             | was removed after T was created             | resumes                  |
    | was removed             | was removed after T was created             | resumes with the fork of |
    | became a file           | was replaced by a regular file of the same name | resumes              |
```

### C001-REQ-0930 — Warn when a resume names another working directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the working directory of a query that resumes or forks a session differs from the primary working directory recorded in that session's transcript, THE runtime SHALL emit a diagnostics warning that names both directories.
- **Rationale:** The query's `cwd` option, or the CLI app's working-directory flag (C001-REQ-1226), is not applied in this case (C001-REQ-0929); the warning keeps that from being silent (constitution Principle 5). Diagnostics channel per C001-US-0111; warning code ERR-DIAG-015 ([errors.md](../../50-interfaces/errors.md) §5). Q-resumecwd-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0903
- **Priority:** Should
- **Acceptance:** C001-AC-0930.1

#### C001-AC-0930.1 — A resume or fork from another working directory emits a warning that names both directories
```gherkin
Scenario Outline: C001-TS-0944 — Warning for a query in <where>
  Given session T
  When a query <how> T with <cwd>
  Then the diagnostics channel holds <warnings>

  Examples:
    | where                           | how                      | cwd                                                              | warnings                                                 |
    | another directory               | resumes                  | the cwd option "/work/b"                                         | exactly 1 warning, which names "/work/a" and "/work/b"   |
    | another directory, forking      | resumes with the fork of | the cwd option "/work/b"                                         | exactly 1 warning, which names "/work/a" and "/work/b"   |
    | the process's current directory | resumes                  | no cwd option while the process's current directory is "/work/b" | exactly 1 warning, which names "/work/a" and "/work/b"   |
    | the recorded directory          | resumes                  | the cwd option "/work/a"                                         | no warning that names a working directory                |
```

### C001-REQ-0921 — Fork into a new session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the fork option together with the resume or the continue option, THE runtime SHALL start a new session with a new session ID whose transcript begins with a copy of the original session's history.
- **Rationale:** F-20 `forkSession` with `resume`; RC-30 (`--fork-session` copies history to a new ID; it also combines with `--continue`).
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0921.1

#### C001-AC-0921.1 — Fork starts a new session holding a copy of the history
```gherkin
Scenario Outline: C001-TS-0928 — Fork with resume or continue
  Given session S is the most recent session of "/work/proj"
  When a query starts with the fork option and <with>
  Then the init message carries a new session ID different from that of S
  And the new transcript begins with the records of S, in order
  And the first model request holds the history of S

  Examples:
    | with                         |
    | the resume option naming S   |
    | the continue option          |
```

### C001-REQ-0922 — The original stays unchanged
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime forks a session, THE runtime SHALL leave the original session's transcript unchanged.
- **Rationale:** F-20 (original unchanged).
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0922.1

#### C001-AC-0922.1 — Forking leaves the original transcript unchanged
```gherkin
Scenario: C001-TS-0929 — Original bytes after a fork and later turns
  Given the SHA-256 hash of the transcript of S is recorded
  When a query forks S and completes 2 turns in the fork
  Then the SHA-256 hash of the transcript of S is unchanged
```

### C001-REQ-0923 — Fork needs a session to fork
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a query sets the fork option without the resume or the continue option, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-20 (`forkSession` acts with `resume`); constitution Principle 5.
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0923.1

#### C001-AC-0923.1 — Fork without a session to fork fails
```gherkin
Scenario: C001-TS-0930 — Fork option alone
  When a query starts with the fork option and neither the resume nor the continue option
  Then the query fails with the typed fork-without-session error
  And the mocked model client receives no model request
  And session storage holds no new transcript
```

### C001-REQ-0924 — Fork a session that is open elsewhere
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query forks a session that another query or process holds open, THE runtime SHALL fork it from the transcript records written up to that moment.
- **Rationale:** RC-30 (forking is the safe way to branch a session in use); complements C001-REQ-0919. A session that has not yet run the setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown (C001-REQ-0918; C001-IF-010 §5).
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0924.1

#### C001-AC-0924.1 — A session in use can be forked from the records written so far
```gherkin
Scenario: C001-TS-0931 — Fork while another process writes
  Given session S is held open by a Client in another process that has written K records
  When a query forks S
  Then the query starts with a new session ID
  And the new transcript begins with exactly the K records of S
  And records the holder writes to S afterwards do not appear in the fork's transcript
```

### C001-REQ-0925 — No transcript when persistence is off
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE transcript persistence is switched off for a query, THE runtime SHALL NOT create or append to any transcript file.
- **Rationale:** F-20 `persistSession: false`; RC-30 (persistence can be suppressed).
- **Stories:** C001-US-0905
- **Priority:** Should
- **Acceptance:** C001-AC-0925.1

#### C001-AC-0925.1 — Persistence off writes no transcript
```gherkin
Scenario: C001-TS-0932 — Run without a transcript
  Given a snapshot of session storage is taken
  When a query with transcript persistence switched off runs 2 turns with tool calls
  Then session storage is identical to the snapshot
```

### C001-REQ-0926 — Spilled outputs go to a per-query temporary directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE transcript persistence is switched off for a query, THE runtime SHALL write spilled tool outputs to a temporary spill directory created for that query outside `~/.oxigent`.
- **Rationale:** C001-US-0905 (spilled outputs follow the switch; requirements state where they go); spilling per C001-US-0305. The model can still read the full output during the query.
- **Stories:** C001-US-0905
- **Priority:** Should
- **Acceptance:** C001-AC-0926.1

#### C001-AC-0926.1 — Spilled outputs go to a per-query temporary directory outside `~/.oxigent`
```gherkin
Scenario: C001-TS-0933 — Spill location with persistence off
  Given transcript persistence is switched off
  When a turn runs a Bash call whose output is large enough to be spilled and the model then reads the spilled file with Read
  Then the spilled file lies in a directory created for this query under the system temporary directory
  And no spilled file exists under "/home/u/.oxigent"
  And the Read call returns the full spilled output
```
```gherkin
Scenario: C001-TS-0934 — Concurrent queries do not share a spill directory
  Given transcript persistence is switched off for queries A and B
  When A and B each spill one tool output at the same time
  Then A's and B's spilled files lie in two different directories
```

### C001-REQ-0927 — Delete the spill directory at the end
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query with transcript persistence switched off ends, THE runtime SHALL delete the query's temporary spill directory.
- **Rationale:** "leave no transcript on disk" (C001-US-0905). A query ends by completion, cancellation or close (C001-US-0108).
- **Stories:** C001-US-0905
- **Priority:** Should
- **Acceptance:** C001-AC-0927.1

#### C001-AC-0927.1 — The spill directory is deleted when the query ends
```gherkin
Scenario Outline: C001-TS-0935 — Spill directory removed at every end
  Given a query with transcript persistence switched off has spilled one tool output
  When the query ends by <end>
  Then the query's spill directory no longer exists

  Examples:
    | end                                    |
    | completion of its last turn            |
    | cancellation by the application        |
    | the application closing the Client     |
```

### C001-REQ-0931 — List the sessions of the working directory, newest first
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `list_sessions`, THE SDK SHALL return one entry for each transcript of the primary working directory in session storage, ordered from the latest modification time of the transcript file to the earliest, with the larger file name first for equal times.
- **Rationale:** Q-sessionhelpers-01 (questions-log Round 50) brings the function forward from the session helpers that C001-DEC-005 defers (F-20 row); its content follows Q-clilist-01 (Round 48). The entries are the transcripts that a continue considers, in the continue order (C001-REQ-0908; C001-IF-010 §4 "Listing", items 2 to 4), so the first entry is the session that a continue from the same directory resumes, unless that transcript is unreadable (C001-REQ-0933). A file that is no transcript by the first-line rule of C001-IF-010 §4 is no session and is left out without a diagnostic, as a continue skips it. A session resumed from another directory stays under its recorded directory (C001-REQ-0911), a session held open elsewhere is listed like any other (C001-REQ-0941), and a query with persistence off leaves no transcript to list (C001-REQ-0925). The primary working directory is the `cwd` option, else the process's current directory captured at `build()`; the options that the function reads and the result type `SessionSummary` are in C001-IF-001 §10. The CLI app's session listing rests on it (C001-REQ-1258).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0931.1

#### C001-AC-0931.1 — `list_sessions` returns one entry per transcript of the primary working directory, latest modification time first, the larger file name first for equal times
```gherkin
Scenario: C001-TS-0949 — Sessions of the directory, newest first
  Given the test writes, for "/work/proj", the transcript of SA "11111111-1111-4111-8111-111111111111" and the transcript of SB "22222222-2222-4222-8222-222222222222", both with 1 exchange and the modification time 2026-12-03T09:30:00Z
  And it writes the transcript of SC with 1 exchange and the modification time 2026-12-02T09:30:00Z for "/work/proj"
  And it writes the transcript of SO with 1 exchange and the modification time 2026-12-04T09:30:00Z for "/work/other"
  And a recording diagnostics sink is set
  When the application calls list_sessions
  Then the call returns exactly 3 entries, whose session IDs are those of SB, SA and SC, in this order
  And no entry holds the ID of SO
  And the recording diagnostics sink holds no diagnostic
```
```gherkin
Scenario: C001-TS-0950 — The first entry is the session that a continue resumes
  Given the test writes, for "/work/proj", the transcript of SA with 1 exchange and the modification time 2026-12-02T10:00:00Z and the transcript of SB with 1 exchange and the modification time 2026-12-02T11:00:00Z
  And list_sessions has returned 2 entries, the first with the ID of SB
  And the mocked model client answers the next request with the text "OK" and stop reason "end_turn"
  When a query starts in "/work/proj" with the continue option and the prompt "next"
  Then the init message carries the ID of SB
```
```gherkin
Scenario Outline: C001-TS-0951 — Every spelling of the working directory lists the same sessions (<spelling>)
  Given the test writes the transcripts of S1 and S2, each with 1 exchange, for "/work/proj"
  And the directory "/work/proj/sub" exists
  When the application calls list_sessions with the cwd option "<cwd>"
  Then the call returns exactly 2 entries, with the IDs of S1 and S2

  Examples:
    | spelling              | cwd                   |
    | a trailing separator  | /work/proj/           |
    | a "." component       | /work/./proj          |
    | a ".." component      | /work/proj/sub/..     |

  @unix
  Examples:
    | spelling              | cwd                   |
    | a symbolic link       | /home/u/link-to-proj  |
```
In the `@unix` example "/home/u/link-to-proj" is a symbolic link to "/work/proj" that the test
creates, as in C001-TS-0910.
```gherkin
Scenario: C001-TS-0952 — A session resumed from another directory is listed under its recorded directory
  Given session T and no transcript of "/work/b"
  And a query in "/work/b" has resumed T and completed one turn
  When the application calls list_sessions once with the cwd option "/work/a" and once with the cwd option "/work/b"
  Then the call for "/work/a" returns one entry, with the ID of T
  And the call for "/work/b" returns no entry
```
```gherkin
Scenario: C001-TS-0953 — A file that is no transcript is no session and gets no warning
  Given the test writes the transcript of S1 with 1 exchange for "/work/proj"
  And the "sessions" directory of "/work/proj" also holds these files: an empty file "33333333-3333-4333-8333-333333333333.jsonl"; a file "44444444-4444-4444-8444-444444444444.jsonl" whose first line is a complete message record of origin prompt; a file "55555555-5555-4555-8555-555555555555.jsonl" that holds only a session_start record cut before its line feed; the empty lock file "<ID of S1>.lock"; and a file "notes.txt" holding "hello"
  And a recording diagnostics sink is set
  When the application calls list_sessions
  Then the call returns exactly 1 entry, with the ID of S1
  And the recording diagnostics sink holds no diagnostic
```

### C001-REQ-0932 — Values of a session entry
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give each entry that `list_sessions` returns the session ID, the modification time of the transcript file, the turn count, which is the number of exchanges in the transcript, and the whole user prompt of the first exchange, or an empty prompt when the transcript holds no exchange.
- **Rationale:** Q-clilist-01 (Round 48: ID, last-modified time, turn count, start of the first prompt). The SDK returns the whole first prompt; the CLI app cuts it for display (C001-REQ-1259, C001-REQ-1260). Exchanges per C001-REQ-0936; the prompt text is formed as in C001-REQ-0937. Values per C001-IF-010 §4 "Listing", item 6; field names and types in `SessionSummary` (C001-IF-001 §10).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0932.1

#### C001-AC-0932.1 — Each entry holds the session ID, the file's modification time, the number of exchanges and the whole first prompt
```gherkin
Scenario Outline: C001-TS-0954 — Values of the entry of a transcript that holds <case>
  Given the test writes the transcript of S1 for "/work/proj" with the modification time 2026-12-03T09:30:00Z, whose records after the session_start record are <records>
  When the application calls list_sessions
  Then the call returns exactly 1 entry
  And its session ID is the ID of S1, the file name of the transcript without ".jsonl"
  And its modification time is 2026-12-03T09:30:00Z
  And its turn count is <turns>
  And its first prompt is <first prompt>

  Examples:
    | case                                     | records                                                                                                                         | turns | first prompt                                                         |
    | no exchange                              | one system_prompt record and one turn_end record                                                                                | 0     | the empty text                                                       |
    | records before the first prompt          | a message record of origin context with the text "CTX", then the exchanges P1/R1 and P2/R2                                      | 2     | "P1"                                                                 |
    | a prompt of two text blocks and an image | one exchange whose prompt record holds the text block "A", an image block and the text block "B", and the response "R1"         | 1     | "A", a line feed and "B"                                             |
    | a prompt that holds only an image        | one exchange whose prompt record holds one image block, and the response "R1"                                                   | 1     | the empty text                                                       |
    | a long prompt with white space runs      | one exchange whose prompt is "fix   the" U+0009 "build" U+000A followed by 4 990 times "x", and the response "R1"               | 1     | that whole prompt of 5 006 characters, unchanged                     |
    | a prompt with control characters         | one exchange whose prompt is "say" U+001B "[2Jhi" U+202E "x", and the response "R1"                                              | 1     | "say", the raw U+001B, "[2Jhi", the raw U+202E and "x"               |
```
The SDK returns the whole first prompt with no white-space step, cut or escape; the CLI app forms
its prompt start from it (C001-REQ-1259, C001-REQ-1260).

### C001-REQ-0933 — Leave an unreadable transcript out of the list, with a warning
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a transcript of the primary working directory cannot be read, or holds an invalid line other than a cut final line or a record of an unknown kind, when an application calls `list_sessions`, THEN THE SDK SHALL leave that transcript out of the returned list and emit a warning diagnostic that names the transcript file.
- **Rationale:** C001-IF-010 §4 "Listing", item 5, with the reading rules of C001-IF-009. The other transcripts are listed and the call succeeds, so one damaged file hides no other session; the warning keeps the omission visible (constitution Principle 5). Diagnostic `session.transcript_unreadable`, variant `SessionTranscriptUnreadable` (C001-IF-002), code ERR-DIAG-016 ([errors.md](../../50-interfaces/errors.md) §5), through the diagnostics channel of C001-US-0111. A resume or continue of such a transcript fails with ERR-SES-004 (C001-IF-010 §4), and so does `recent_exchanges` (C001-REQ-0939). The CLI app writes the warning (C001-REQ-1266).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0933.1

#### C001-AC-0933.1 — An unreadable transcript is left out with a warning diagnostic that names its file, and the other transcripts are listed
```gherkin
Scenario Outline: C001-TS-0955 — A transcript that <case> is left out with ERR-DIAG-016
  Given the test writes the transcripts of S1 and S2, each with 1 exchange, for "/work/proj"
  And it writes the transcript of S3 for "/work/proj", which <case>
  And a recording diagnostics sink is set
  When the application calls list_sessions
  Then the call succeeds and returns exactly 2 entries, with the IDs of S1 and S2
  And the recording diagnostics sink holds exactly 1 diagnostic, of level warning and code "session.transcript_unreadable" (ERR-DIAG-016)
  And its message has the form "transcript <path> is unreadable, left out of the list: <reason>", where <path> ends with "<ID of S3>.jsonl" and <reason> is not empty

  Examples:
    | case                                                                                              |
    | holds the complete line "not json" after its session_start record, followed by 1 exchange         |
    | holds 1 exchange and then a complete message record of origin prompt whose content is the number 5 |

  @unix
  Examples:
    | case                                                                                              |
    | holds 1 exchange and has mode 0000                                                                |
```
```gherkin
Scenario Outline: C001-TS-0956 — A transcript with <case> is listed without a warning
  Given the test writes the transcript of S1 for "/work/proj" with the exchanges P1/R1 and P2/R2, <case>
  And a recording diagnostics sink is set
  When the application calls list_sessions
  Then the call returns exactly 1 entry, with the ID of S1, the turn count 2 and the first prompt "P1"
  And the recording diagnostics sink holds no diagnostic

  Examples:
    | case                                                                                                                |
    | followed by a message record of origin prompt with the text "P3" that is cut before its line feed                   |
    | with a complete record {"v": 1, "kind": "future_kind"} between the two exchanges                                    |
```
A cut final line is the record that a session still appends (C001-REQ-0941) or that a kill left;
the reading rules of C001-IF-009 skip it and records of an unknown kind.

### C001-REQ-0934 — Empty list when the working directory has no session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `list_sessions` and session storage holds no transcript of the primary working directory, THE SDK SHALL return an empty list without an error and without a diagnostic.
- **Rationale:** Q-clilist-01 (Round 48): an empty list is a result, not an error. The case includes a storage directory, project directory or `sessions/` directory that does not exist, which the call does not create (C001-REQ-0940), and a directory that cannot be listed or a file whose metadata cannot be read, which counts as no match as for continue (C001-IF-010 §4, "Listing" item 3 and "I/O failures of the lookup"). An empty list without a warning therefore means that a continue from that directory finds no session. A storage directory that cannot be resolved is an error (C001-REQ-0943). The CLI app's empty list rests on it (C001-REQ-1261).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0934.1

#### C001-AC-0934.1 — With no transcript of the primary working directory, the call returns an empty list without an error or a diagnostic
```gherkin
Scenario Outline: C001-TS-0957 — Empty list when <case>
  Given <storage>
  And a recording diagnostics sink is set
  When the application calls list_sessions
  Then the call succeeds and returns no entry
  And the recording diagnostics sink holds no diagnostic

  Examples:
    | case                                         | storage                                                                                                                       |
    | the storage directory does not exist         | "/home/u/.oxigent" does not exist                                                                                             |
    | only another directory has sessions          | the test writes the transcript of S4 with 1 exchange for "/work/other" and none for "/work/proj"                              |
    | the project has no sessions directory        | the project directory of "/work/proj" exists with its project.json and without a "sessions" directory                         |
    | the sessions directory is empty              | the project directory of "/work/proj" exists with an empty "sessions" directory                                               |
    | the sessions directory holds no transcript   | the "sessions" directory of "/work/proj" holds only an empty file "33333333-3333-4333-8333-333333333333.jsonl" and an empty file "33333333-3333-4333-8333-333333333333.lock" |

  @unix
  Examples:
    | case                                         | storage                                                                                                                       |
    | the sessions directory cannot be listed      | the test writes the transcript of S1 with 1 exchange for "/work/proj", and the "sessions" directory of "/work/proj" has mode 0000 |
```
In the first example "/home/u/.oxigent" still does not exist after the call (C001-TS-0970). The
last example is an I/O failure of the search, which counts as no match, as for a continue
(C001-IF-010 §4).

### C001-REQ-0935 — Return the last exchanges, oldest first
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `recent_exchanges` with a session ID and a limit, THE SDK SHALL return the last n exchanges of that session's transcript in session storage, where n is the smaller of the limit and the number of exchanges in the transcript, ordered from the oldest to the newest.
- **Rationale:** Q-sessionhelpers-01 (questions-log Round 50); content per Q-clireplay-01 (Round 48). A limit of 0 returns no exchange, and a transcript with fewer exchanges than the limit returns all of them (C001-IF-001 §10; C001-IF-010 §4 "Exchanges"). The transcript is found as a resume finds it: in the session storage of every working directory, the project of the `cwd` option first (C001-REQ-0920; C001-IF-010 §4). Oldest first lets a caller print the exchanges with the newest last. The CLI app's resume display calls it with a limit of 3 (C001-REQ-1254, C001-REQ-1255).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0935.1

#### C001-AC-0935.1 — `recent_exchanges` returns the last n exchanges, n the smaller of the limit and the exchange count, oldest first
```gherkin
Scenario Outline: C001-TS-0958 — <n> exchanges with the limit <limit>
  Given the test writes the transcript of S1 for "/work/proj" with <n> exchanges
  When the application calls recent_exchanges with the ID of S1 and the limit <limit>
  Then the call returns <returned>, each exchange k with the prompt "P<k>", no tool call and the reply "R<k>"

  Examples:
    | n | limit                      | returned                                   |
    | 5 | 3                          | the exchanges 3, 4 and 5, in this order    |
    | 5 | 1                          | the exchange 5                             |
    | 5 | 5                          | the exchanges 1 to 5, in this order        |
    | 5 | 6                          | the exchanges 1 to 5, in this order        |
    | 5 | 0                          | no exchange                                |
    | 0 | 3                          | no exchange                                |
    | 2 | the largest usize value    | the exchanges 1 and 2, in this order       |
```
```gherkin
Scenario: C001-TS-0959 — The transcript of a session of another working directory is found
  Given the test writes the transcript of T for "/work/a" with the exchanges P1/R1 and P2/R2, and no transcript of "/work/b"
  When the application calls recent_exchanges with the cwd option "/work/b", the ID of T and the limit 3
  Then the call returns the exchanges 1 and 2, in this order
```
```gherkin
Scenario Outline: C001-TS-0960 — The project of the cwd option is searched first (<cwd>)
  Given the test writes a transcript named by the ID of S1 for "/work/a" with 1 exchange whose prompt is "A-PROMPT"
  And it writes a transcript named by the same ID for "/work/b" with 1 exchange whose prompt is "B-PROMPT"
  When the application calls recent_exchanges with the cwd option "<cwd>", the ID of S1 and the limit 3
  Then the call returns exactly 1 exchange, whose prompt is "<prompt>"

  Examples:
    | cwd      | prompt   |
    | /work/a  | A-PROMPT |
    | /work/b  | B-PROMPT |
```
The order between other projects is not specified (C001-IF-010 §4), so no scenario depends on it.

### C001-REQ-0936 — Exchanges count over the whole transcript
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL form the exchanges that `list_sessions` counts and `recent_exchanges` returns from every record of the transcript, the records before the last compaction summary and the records copied into a forked session included.
- **Rationale:** Exchange boundaries: [glossary-delta.md](../../40-domain/glossary-delta.md), "Exchange", and C001-IF-010 §4 "Exchanges" (each prompt record starts an exchange; records before the first prompt record belong to none). A compaction changes what a resumed session sends the model (C001-REQ-0912), not the conversation the user had, so the turn count of the list and the exchanges of the resume display count the same exchanges (Q-clireplay-01, Round 48). A turn that a kill or a termination signal ended counts once its prompt record is written (C001-REQ-0903, C001-REQ-1234).
- **Stories:** C001-US-0906, C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0936.1

#### C001-AC-0936.1 — Exchanges count over every record of the transcript, before the last compaction and in a fork's copy included
```gherkin
Scenario: C001-TS-0961 — Exchanges before a compaction count
  Given the test writes the transcript of S1 for "/work/proj" whose records after the session_start record are the exchanges P1/R1, P2/R2 and P3/R3, a compaction record with the summary "SUMMARY-TEXT", and the exchange P4/R4
  When the application calls list_sessions and then recent_exchanges with the ID of S1 and the limit 3
  Then the entry of S1 holds the turn count 4 and the first prompt "P1"
  And recent_exchanges returns the exchanges 2, 3 and 4, in this order
  And no returned prompt, tool call or reply holds "SUMMARY-TEXT"
```
```gherkin
Scenario: C001-TS-0962 — The records copied into a fork count as the fork's own
  Given the test writes the transcript of S1 for "/work/proj" with the exchanges P1/R1 and P2/R2
  And the mocked model client answers the next request with the text "R3" and stop reason "end_turn"
  And a query has forked S1 with the prompt "P3", and its turn has ended with a result message of subtype "success" that carries the session ID F
  When the application calls list_sessions and then recent_exchanges with the ID F and the limit 3
  Then the entry of F holds the turn count 3 and the first prompt "P1"
  And the entry of S1 holds the turn count 2 and the first prompt "P1"
  And recent_exchanges returns the exchanges P1/R1, P2/R2 and P3/R3, in this order
```
```gherkin
Scenario: C001-TS-0963 — A turn ended before its first response counts once its prompt is recorded
  Given the test writes the transcript of S1 for "/work/proj" with the exchange P1/R1 followed by a complete message record of origin prompt with the text "P2" and no later record, as a turn killed before its first response leaves it
  When the application calls list_sessions and then recent_exchanges with the ID of S1 and the limit 3
  Then the entry of S1 holds the turn count 2
  And recent_exchanges returns 2 exchanges: the prompt "P1" with the reply "R1", then the prompt "P2" with no tool call and no reply
```

### C001-REQ-0937 — Content of a returned exchange
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give each exchange that `recent_exchanges` returns the whole text of its user prompt, each tool call of its model responses with the tool name and the tool input in call order, and its whole final reply text, or no reply text when the exchange holds no model response or its last model response holds no text.
- **Rationale:** Q-clireplay-01 (Round 48: user prompts, final reply texts, tool calls). Text rules in C001-IF-010 §4 "Exchanges": the prompt's text blocks are joined by a line feed and its images left out; the final reply text is the text of the last model response, formed as the result text of a `success` result (C001-REQ-0128). Tool results, context messages and the synthetic results of interrupted calls (C001-REQ-0917) belong to no field. The SDK cuts no text; the CLI app shows prompts and replies whole and cuts tool inputs (C001-REQ-1255, C001-REQ-1256; Q-clireplay-02, Round 50). Field names and types in `Exchange` and `RecordedToolCall` (C001-IF-001 §10).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0937.1

#### C001-AC-0937.1 — A returned exchange holds the whole prompt, each tool call with name and input in call order, and the whole final reply text or no reply
```gherkin
Scenario: C001-TS-0964 — An exchange with tool calls in two responses
  Given the test writes the transcript of S1 for "/work/proj" with one exchange: a prompt record with the text block "Read", an image block and the text block "notes"; a response with the text "Let me look." and a Read call {"file_path": "notes.txt"}; a tool_results record with the result "buy milk"; a response with a Bash call {"command": "wc -l notes.txt"} and then a Grep call {"pattern": "milk"}; a tool_results record with the results "1 notes.txt" and "notes.txt"; and a response with the text blocks "Done" and "."
  When the application calls recent_exchanges with the ID of S1 and the limit 3
  Then the call returns exactly 1 exchange
  And its prompt is "Read", a line feed and "notes"
  And its tool calls are, in this order: the name "Read" with the input {"file_path": "notes.txt"}, the name "Bash" with the input {"command": "wc -l notes.txt"}, the name "Grep" with the input {"pattern": "milk"}
  And its reply is "Done."
  And no field of the exchange holds "buy milk", "1 notes.txt" or "Let me look."
```
```gherkin
Scenario Outline: C001-TS-0965 — An exchange whose records are <case>
  Given the test writes the transcript of S1 for "/work/proj" with one exchange: <records>
  When the application calls recent_exchanges with the ID of S1 and the limit 3
  Then the call returns exactly 1 exchange, with the prompt "<prompt>", <calls> and <reply>
  And no field of the exchange holds <absent>

  Examples:
    | case                                         | records                                                                                                                                                                                                                       | prompt | calls                                                  | reply               | absent                                                         |
    | a prompt alone                               | a message record of origin context with the text "CTX-BEFORE" before the prompt, then the prompt "Hello" and no later record                                                                                                  | Hello  | no tool call                                           | no reply            | "CTX-BEFORE"                                                   |
    | an interrupted call after the last response  | the prompt "Run it"; a response with the text "Let me check." and a Read call {"file_path": "a.txt"}; its tool_results record; a response that holds only a Bash call {"command": "sleep 60"}; and a record of origin interrupted with the result "The tool call was interrupted and did not complete." | Run it | the tool calls Read {"file_path": "a.txt"} and Bash {"command": "sleep 60"}, in this order | no reply            | "Let me check." or "The tool call was interrupted"             |
    | a context message                            | the prompt "Next"; a message record of origin context with the text "CONTEXT-TEXT"; and a response with the text "Fine."                                                                                                      | Next   | no tool call                                           | the reply "Fine."   | "CONTEXT-TEXT"                                                 |
```
```gherkin
Scenario: C001-TS-0966 — Long texts and control characters are returned whole and unchanged
  Given the test writes the transcript of S1 for "/work/proj" with one exchange whose prompt is 250 lines of 40 characters each, "line 001" to "line 250" padded with "x", joined by line feeds, followed by U+001B and "[2J", and whose response holds the text of 5 000 times "y" followed by U+202E and "txt"
  When the application calls recent_exchanges with the ID of S1 and the limit 3
  Then the returned prompt equals that prompt character for character, the raw U+001B included
  And the returned reply equals that reply text character for character, the raw U+202E included
```
The SDK cuts and escapes no text; the CLI app escapes what it shows and cuts only tool inputs
(C001-REQ-1255, C001-REQ-1256).

### C001-REQ-0938 — Unknown session for the last exchanges
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the session ID given to `recent_exchanges` matches no transcript in the session storage of any working directory, THEN THE SDK SHALL fail the call with a typed session-not-found error.
- **Rationale:** The lookup of a resume (C001-REQ-0918, C001-REQ-0920; C001-IF-010 §4): a file that is no transcript, a storage directory that does not exist and an I/O failure of the search all count as no match. A `SessionId` value is always a UUID (C001-IF-002 §2), so the ID cannot name a path outside session storage. Error `Error::SessionNotFound`, code ERR-SES-001 ([errors.md](../../50-interfaces/errors.md) §1). The CLI app turns it into a warning (C001-REQ-1270).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0938.1

#### C001-AC-0938.1 — `recent_exchanges` for an ID without a transcript in any working directory fails with session-not-found
```gherkin
Scenario Outline: C001-TS-0967 — No transcript for the ID (<case>)
  Given the test writes the transcript of S1 with 1 exchange for "/work/proj"
  And <state>
  When the application calls recent_exchanges with the ID "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b" and the limit 3
  Then the call fails with the typed session-not-found error (Error::SessionNotFound, code ERR-SES-001), whose Display text is "session 3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b not found"
  And it fails with no storage error

  Examples:
    | case                                   | state                                                                                                                                       |
    | no file of that name                   | no file named "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b.jsonl" exists under "/home/u/.oxigent"                                                 |
    | an empty file                          | the "sessions" directory of "/work/proj" holds an empty file "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b.jsonl"                                    |
    | a first line that is no session_start  | the "sessions" directory of "/work/a" holds a file "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b.jsonl" whose first line is a complete message record of origin prompt |
    | a cut session_start line               | the "sessions" directory of "/work/proj" holds a file "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b.jsonl" that holds only a session_start record cut before its line feed |

  @unix
  Examples:
    | case                                   | state                                                                                                                                       |
    | a project directory that cannot be read | the test writes a transcript named "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b.jsonl" with 1 exchange for "/work/a", and the project directory of "/work/a" has mode 0000 |
```
```gherkin
Scenario: C001-TS-0976 — No storage directory yet
  Given "/home/u/.oxigent" does not exist
  When the application calls recent_exchanges with the ID "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b" and the limit 3
  Then the call fails with the typed session-not-found error (Error::SessionNotFound, code ERR-SES-001)
  And "/home/u/.oxigent" still does not exist
```
A file that is no transcript, a storage directory that does not exist and an I/O failure of the
search count as no match, as for a resume (C001-IF-010 §4).

### C001-REQ-0939 — Unreadable transcript for the last exchanges
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the transcript of the session given to `recent_exchanges` cannot be read, or holds an invalid line other than a cut final line or a record of an unknown kind, THEN THE SDK SHALL fail the call with a typed transcript-unreadable error.
- **Rationale:** The rule of the listing (C001-REQ-0933) and of a resume (C001-IF-010 §4; C001-IF-009); a partial result would present a history with a gap as complete. Error `Error::TranscriptUnreadable`, code ERR-SES-004 ([errors.md](../../50-interfaces/errors.md) §1). The CLI app turns it into a warning (C001-REQ-1270).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0939.1

#### C001-AC-0939.1 — `recent_exchanges` for an unreadable transcript fails with transcript-unreadable
```gherkin
Scenario Outline: C001-TS-0968 — The transcript of the ID <case>
  Given the test writes the transcript of S1 for "/work/proj", which <case>
  When the application calls recent_exchanges with the ID of S1 and the limit 3
  Then the call fails with the typed transcript-unreadable error (Error::TranscriptUnreadable, code ERR-SES-004)
  And its Display text has the form "transcript <path> is unreadable: <reason>", where <path> ends with "<ID of S1>.jsonl" and <reason> is not empty

  Examples:
    | case                                                                                              |
    | holds the complete line "not json" after its session_start record, followed by 2 exchanges        |
    | holds 2 exchanges and then a complete message record of origin prompt whose content is the number 5 |

  @unix
  Examples:
    | case                                                                                              |
    | holds 2 exchanges and has mode 0000                                                               |
```
```gherkin
Scenario Outline: C001-TS-0969 — A transcript with <case> is read without an error
  Given the test writes the transcript of S1 for "/work/proj" with the exchanges P1/R1 and P2/R2, <case>
  When the application calls recent_exchanges with the ID of S1 and the limit 3
  Then the call returns exactly the exchanges P1/R1 and P2/R2, in this order

  Examples:
    | case                                                                                                                |
    | followed by a message record of origin prompt with the text "P3" that is cut before its line feed                   |
    | with a complete record {"v": 1, "kind": "future_kind"} between the two exchanges                                    |
```

### C001-REQ-0940 — Leave every file unchanged while reading sessions
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE a call of `list_sessions` or `recent_exchanges` is in progress, THE SDK SHALL NOT create, modify or delete a file or directory.
- **Rationale:** Q-clilist-01 (Round 48: no side effects); C001-IF-001 §10. The storage directory is created on the first write, never on a read (C001-IF-010 §1), so a call on a fresh installation leaves no storage directory behind. The CLI app's C001-REQ-1264 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0940.1

#### C001-AC-0940.1 — Reading sessions creates, modifies and deletes no file or directory
```gherkin
Scenario Outline: C001-TS-0970 — The file tree is unchanged after <call> on <storage>
  Given <setup>
  And the test has recorded the path, kind, size, content, modification time and, on Linux and macOS, file mode of every file and directory under its temporary directory
  When the application calls <call>
  Then the call <outcome>
  And the file tree under the test's temporary directory has the same paths, kinds, sizes, contents, modification times and, on Linux and macOS, file modes as recorded

  Examples:
    | storage                     | setup                                                                                                                                                         | call                                                                       | outcome                                        |
    | a fresh home                | "/home/u/.oxigent" does not exist                                                                                                                             | list_sessions                                                              | returns no entry                               |
    | a fresh home                | "/home/u/.oxigent" does not exist                                                                                                                             | recent_exchanges with the ID "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b" and the limit 3 | fails with ERR-SES-001                         |
    | a used storage directory    | the test writes the transcripts of S1 and S2 with 1 exchange each for "/work/proj", and the empty lock file of S1 that an earlier, closed session left           | list_sessions                                                              | returns 2 entries                              |
    | a used storage directory    | the test writes the transcripts of S1 and S2 with 1 exchange each for "/work/proj", and the empty lock file of S1 that an earlier, closed session left           | recent_exchanges with the ID of S2 and the limit 3                          | returns 1 exchange                             |
    | a cut final line            | the test writes the transcript of S1 for "/work/proj" with 1 exchange followed by a record cut before its line feed                                            | list_sessions                                                              | returns 1 entry                                |
    | a cut final line            | the test writes the transcript of S1 for "/work/proj" with 1 exchange followed by a record cut before its line feed                                            | recent_exchanges with the ID of S1 and the limit 3                          | returns 1 exchange                             |
    | an unreadable transcript    | the test writes the transcript of S3 for "/work/proj", which holds the complete line "not json" after its session_start record                                 | list_sessions                                                              | returns no entry and emits ERR-DIAG-016        |
    | an unreadable transcript    | the test writes the transcript of S3 for "/work/proj", which holds the complete line "not json" after its session_start record                                 | recent_exchanges with the ID of S3 and the limit 3                          | fails with ERR-SES-004                         |
```
Access times are not compared. The used storage directory has no lock file of S2, so the tree
check also shows that no lock file is created. The cut final line stays in place: a reader does
not repair a transcript, which only its session or a fork does (C001-IF-009).

### C001-REQ-0941 — Read sessions without a session lock
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE a call of `list_sessions` or `recent_exchanges` is in progress, THE SDK SHALL NOT take, test or wait for a session lock.
- **Rationale:** A probe takes the lock for a moment, and a resume or continue that starts at that moment fails with session-in-use (C001-REQ-0919; C001-IF-010 §5, "Readers that take no lock"). A session only appends to its transcript and never rewrites it (C001-INV-10), so a reader needs no lock: a session held open by another query or process is listed and read like any other, and a record that it is still appending is skipped as a cut final line (C001-IF-009). The CLI app's C001-REQ-1265 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0941.1

#### C001-AC-0941.1 — Reading sessions neither takes, tests nor waits for a session lock
```gherkin
Scenario Outline: C001-TS-0971 — A session held open by <holder> is listed and read, and its holder goes on
  Given <holder> has started session S in "/work/proj", its first turn "Hello" has ended with the text "OK", and it holds S open, waiting for its next turn
  And an exclusive try_lock that the test takes on the session lock file of S fails because the lock is held
  When the application calls list_sessions and then recent_exchanges with the ID of S and the limit 3, each with a deadline of 10 s
  Then both calls return before their deadline
  And list_sessions returns an entry with the ID of S, the turn count 1 and the first prompt "Hello"
  And recent_exchanges returns exactly 1 exchange, with the prompt "Hello" and the reply "OK"
  And when the holder then sends the turn "More", which the mocked model client answers with the text "OK2" and stop reason "end_turn", that turn ends with a result message of subtype "success" and the mocked model client's request for it holds "Hello", "OK" and "More"

  Examples:
    | holder                                                                             |
    | an open Client in the test process                                                 |
    | an open Client in a child process, which sends the next turn when the test tells it |
```
The holder keeps the session lock for the whole of both calls (C001-IF-010 §5), so a call that
waited for the lock would miss its deadline: the calls read a few small files. TS-0971 detects
waiting only. A call that tried to take or test the held lock would fail to get it without a
visible effect, and the test's try_lock runs before the calls, so neither the holder's later turn
nor that try_lock shows such an attempt; TS-0977 detects it on Linux.
```gherkin
Scenario: C001-TS-0972 — Reads that run while the session is resumed never make a resume fail
  Given the test writes the transcript of S1 with 2 exchanges for "/work/proj", and S1 is not open anywhere
  When one task of the test calls list_sessions and recent_exchanges with the ID of S1 and the limit 3 in turn, 200 times each, while another task, 200 times, opens a Client that resumes S1 and then closes it
  Then each of the 200 resumes opens S1 without the session-in-use error
  And each list_sessions call returns an entry with the ID of S1, and each recent_exchanges call returns 2 exchanges
```
A correct implementation passes TS-0972 in every interleaving of the two tasks. A reader that
probes the lock fails it only when a probe overlaps the start of a resume, so TS-0972 detects a
probe with a probability, not with certainty; TS-0970 shows that no read creates or changes a lock
file, TS-0971 that no read waits for a held lock, and TS-0977, on Linux, that no read opens a lock
file.
```gherkin
@linux
Scenario: C001-TS-0977 — No read opens a lock file of the sessions directory
  Given the test writes the transcripts of S1 and S2 with 1 exchange each for "/work/proj", and the empty lock files of S1 and S2 that an earlier, closed session left, which no process holds
  And the test has added an inotify watch for IN_OPEN events on the "sessions/" directory of the project directory of "/work/proj"
  When the application calls list_sessions and then recent_exchanges with the ID of S1 and the limit 3
  Then list_sessions returns 2 entries and recent_exchanges returns 1 exchange
  And the watch has recorded no IN_OPEN event whose file name ends with ".lock" between the start of the first call and the return of the second
```
TS-0977 is the check with a certain outcome of C001-IF-010 §5 "Readers that take no lock": the
listing and the exchange reading open no lock file. Opening the lock file is the first step of any
take, test or wait, so a reader that probed the free lock of S1 or S2, the case in which a resume
started at that moment would fail with ERR-SES-002, records an IN_OPEN of "<ID of S1>.lock" or
"<ID of S2>.lock" in every run. The opens of the transcripts are recorded too and are allowed. It
is `@linux` because inotify exists on Linux only; on macOS and Windows, TS-0970 to TS-0972 cover
C001-REQ-0941.

### C001-REQ-0942 — Read sessions without a model request or a credential
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `list_sessions` or `recent_exchanges`, THE SDK SHALL produce the result without sending a model request and without calling the trust handler, also when no credential source is set.
- **Rationale:** C001-IF-001 §10: neither function runs the session-start checks beyond the errors of C001-REQ-0938, C001-REQ-0939, C001-REQ-0943 and C001-REQ-0944; it checks no credential, base URL or proxy value, loads no settings, takes no trust decision and makes no root check for `bypassPermissions`. An application can therefore list sessions before a credential exists. The CLI app's C001-REQ-1263 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0942.1

#### C001-AC-0942.1 — Reading sessions sends no model request, calls no trust handler and needs no credential
```gherkin
Scenario Outline: C001-TS-0973 — <call> in an environment where a session start would fail
  Given the test writes the transcript of S1 with 1 exchange for "/work/proj"
  And "/work/proj/.claude/settings.json" holds "env": {"FOO": "bar"} and the trust record does not hold "/work/proj"
  And the user settings file "/home/u/.oxigent/settings.json" holds the text "{ not json"
  And the options set no API key, bearer token or key helper, select the "user" and "project" settings sources, register a recording trust handler and set a recording diagnostics sink
  And the test runs the call in a child process whose environment holds neither ANTHROPIC_API_KEY nor ANTHROPIC_AUTH_TOKEN, holds ANTHROPIC_BASE_URL "not a url" and HTTPS_PROXY "proxy.local:3128", and holds no other proxy variable
  When the child process calls <call>
  Then the call <outcome>
  And the mocked model client has received 0 requests
  And the recording trust handler has received 0 calls
  And the recording diagnostics sink holds no diagnostic

  Examples:
    | call                                               | outcome                                                    |
    | list_sessions                                      | returns exactly 1 entry, with the ID of S1                 |
    | recent_exchanges with the ID of S1 and the limit 3 | returns exactly 1 exchange, with the prompt "P1"           |
```
A session start with these options would fail with ERR-AUTH-001 or a configuration error, would
emit ERR-DIAG-002 for the user settings file and would call the trust handler for the "env" key;
the empty diagnostics sink and the 0 trust calls show that no settings file was loaded and no trust
decision taken (C001-IF-001 §10). "No other proxy variable" means no `HTTP_PROXY` and no
`http_proxy` (C001-IF-014 §2); on Windows, where variable names are compared without regard to
case, the child's environment holds `HTTPS_PROXY` under exactly that name and no variable named
`HTTP_PROXY` in any case.

### C001-REQ-0943 — Fail when the storage directory cannot be resolved
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the storage-directory option is not set and the process has no home directory when an application calls `list_sessions` or `recent_exchanges`, THEN THE SDK SHALL fail the call with a typed storage error.
- **Rationale:** The rule of a persisted session's start (C001-IF-010 §1; C001-IF-001 §10): error `Error::Storage`, code ERR-STO-001, whose path is the unexpanded default `~/.oxigent` ([errors.md](../../50-interfaces/errors.md) §1). A storage directory that can be resolved but does not exist is no error: the list is empty (C001-REQ-0934), and a session ID matches no transcript (C001-REQ-0938). The CLI app's C001-REQ-1267 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0943.1

#### C001-AC-0943.1 — With no storage-directory option and no home directory, reading sessions fails with a storage error
```gherkin
@unit
Scenario Outline: C001-TS-0974 — Storage directory for <call> (<variant>)
  Given <storage option>
  And the reading code resolves the home directory through a resolver that the test injects, which returns no home directory
  And the test writes the transcript of S1 with 1 exchange for "/work/proj" in "/home/u/.oxigent"
  When the test runs <call> with these options
  Then <outcome>

  Examples:
    | call                                                                     | variant                 | storage option                                                    | outcome                                                                                                                                                                                                                   |
    | list_sessions                                                            | no option, no home      | the options set no storage-directory option                       | the call fails with the typed storage error (Error::Storage, code ERR-STO-001) whose Display text is "cannot use ~/.oxigent: no home directory", whose path is "~/.oxigent" and whose source is an io::Error of kind NotFound |
    | recent_exchanges with the ID of S1 and the limit 3                       | no option, no home      | the options set no storage-directory option                       | the call fails with that same typed storage error (the same code, Display text, path and source kind), not with Error::SessionNotFound                                                                                  |
    | list_sessions                                                            | option set, no home     | the storage-directory option names "/home/u/.oxigent"              | the call returns exactly 1 entry, with the ID of S1                                                                                                                                                                       |
    | recent_exchanges with the ID of S1 and the limit 3                       | option set, no home     | the storage-directory option names "/home/u/.oxigent"              | the call returns exactly 1 exchange, with the prompt "P1"                                                                                                                                                                 |
```
Below the system boundary, as C001-TS-0948 (critic CR-64): an end-to-end run cannot reach a
process without a home directory. The rule is C001-IF-001 §10, C001-IF-010 §4 "Listing" item 1 and
the ERR-STO-001 row of [errors.md](../../50-interfaces/errors.md). A refactoring that keeps the
outcome may rename the resolver seam.

### C001-REQ-0944 — Fail when the working directory is gone
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the primary working directory no longer exists or is not a directory when an application calls `list_sessions` or `recent_exchanges`, THEN THE SDK SHALL fail the call with a typed configuration error that names the working-directory option.
- **Rationale:** C001-IF-001 §10: `Error::Config` with option `cwd` and `DirectoryNotFound`, code ERR-CFG-004 ([errors.md](../../50-interfaces/errors.md) §1), the error of a session start in that case. A mistyped directory is thus not reported as a directory without sessions (C001-REQ-0934). The CLI app's C001-REQ-1267 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0944.1

#### C001-AC-0944.1 — A working directory that no longer exists or is not a directory fails reading sessions with ERR-CFG-004 for the `cwd` option
```gherkin
Scenario Outline: C001-TS-0975 — <call> after the working directory <change>
  Given the options were built with the cwd option "/work/gone", which existed at that moment
  And the test writes the transcript of S1 with 1 exchange for "/work/proj"
  And the test has then <changed>
  And a recording diagnostics sink is set
  When the application calls <call> with these options
  Then the call fails with the typed configuration error (Error::Config, code ERR-CFG-004) whose option is "cwd" and whose kind is DirectoryNotFound
  And its Display text has the form "cwd: <path> does not exist or is not a directory", where <path> ends with "gone"
  And the recording diagnostics sink holds no diagnostic
  And <after>

  Examples:
    | call                                               | change            | changed                                                                 | after                                          |
    | list_sessions                                      | was removed       | removed the directory "/work/gone"                                      | "/work/gone" does not exist                    |
    | recent_exchanges with the ID of S1 and the limit 3 | was removed       | removed the directory "/work/gone"                                      | "/work/gone" does not exist                    |
    | list_sessions                                      | became a file     | removed the directory "/work/gone" and written a regular file of that name | "/work/gone" is still that regular file        |
    | recent_exchanges with the ID of S1 and the limit 3 | became a file     | removed the directory "/work/gone" and written a regular file of that name | "/work/gone" is still that regular file        |
```
For `recent_exchanges` the transcript of S1 exists in another project, so the error comes from the
working-directory check, not from the lookup (C001-IF-001 §10).

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
