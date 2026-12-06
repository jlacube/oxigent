---
id: "C001-CAP-09"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Sessions"
---
# C001-CAP-09 — Acceptance criteria and scenarios

Fixture used by every scenario unless the scenario states otherwise: the primary working
directory is `/work/proj`, the home directory is `/home/u`, session storage is the default one
under `/home/u/.oxigent`, transcript persistence is on, and the query runs with the **mocked
model client** (ideation §8), which counts requests and records their content. "Session S" is an
existing persisted session of `/work/proj` with 2 completed turns. A **kill** is SIGKILL on Linux
and macOS and `TerminateProcess` on Windows, sent by a parent test process to a child process
that runs the session; the child reports to the parent each transcript record whose append has
returned (C001-NFR-008 method). "Session T" is an existing persisted session created with the
primary working directory `/work/a`, whose transcript records `/work/a`; `/work/a` and `/work/b`
are distinct existing directories. A `/tmp/<name>` path in a Bash command and in the steps that
check it (C001-TS-0922) means the file `<name>` in the test's own temporary directory, written with
forward slashes in the command: under Git Bash on Windows `/tmp` is `%TEMP%`, not a directory the
test controls, so the test does not use the literal `/tmp`.

Tags: `@oracle` = needs the opt-in Claude Code oracle (C001-DEC-003), is not part of the default CI
run, and the parity notes (DOD-G-07) record any difference from Claude Code 2.1.332. `@unit` =
the scenario runs as a unit test of the internal function it names, because no end-to-end run
reaches the behaviour (the note below the scenario says why), as in C001-CAP-02 and C001-CAP-06.
Answers
applied: Q-resumecwd-01 (C001-TS-0940 to C001-TS-0945; confirmed by P-01 in Q-assumptions-01) and
Q-resumestorage-01 (C001-TS-0946; answered by P-01 in Round 28), so no scenario rests on an
assumption.

## C001-REQ-0901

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

## C001-REQ-0902

#### C001-AC-0902.1 — Init and every result message carry the session ID
```gherkin
Scenario: C001-TS-0903 — Session ID on init and results across turns
  Given an open Client that has started a new session
  When the application sends 3 turns
  Then the init message and the 3 result messages carry the same session ID
  And that ID names the transcript in session storage
```

## C001-REQ-0903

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

## C001-REQ-0904

#### C001-AC-0904.1 — Resume metadata is recorded at the end of each turn
```gherkin
Scenario: C001-TS-0907 — Metadata after two turns
  Given a session in "/work/proj" with model "m-1" and permission mode "acceptEdits"
  And turn 1 used 100 input and 20 output tokens and turn 2 used 50 input and 10 output tokens
  When turn 2 ends
  Then the transcript records the working directory "/work/proj", the model "m-1" and the mode "acceptEdits"
  And it records cumulative totals of 150 input and 30 output tokens with the matching cost
```

## C001-REQ-0905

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

## C001-REQ-0906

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

## C001-REQ-0907

#### C001-AC-0907.1 — Transcripts and spilled outputs are owner-only on Linux and macOS
```gherkin
Scenario: C001-TS-0911 — Modes under a permissive umask
  Given the process runs on Linux or macOS with umask 0022 and session storage does not exist
  When a session runs a turn whose Bash tool output is large enough to be spilled to a file
  Then the transcript file and the spilled tool-output file have mode 0600
  And every directory the runtime created for them has mode 0700
```

## C001-REQ-0908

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

## C001-REQ-0909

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

## C001-REQ-0910

#### C001-AC-0910.1 — Continue and resume together fail before any request
```gherkin
Scenario: C001-TS-0915 — Continue and resume both set
  Given session S exists
  When a query starts with the continue option and the resume option naming S
  Then the query fails with the typed conflicting-session-options error
  And the mocked model client receives no model request
  And the transcript of S is unchanged
```

## C001-REQ-0928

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

## C001-REQ-0911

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

## C001-REQ-0912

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

## C001-REQ-0913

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

## C001-REQ-0914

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

## C001-REQ-0915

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

## C001-REQ-0916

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

## C001-REQ-0917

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

## C001-REQ-0918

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

## C001-REQ-0919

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

## C001-REQ-0920

#### C001-AC-0920.1 — Resume finds a session of any working directory
```gherkin
Scenario: C001-TS-0927 — Session created in another directory
  Given session T was created with the primary working directory "/work/a"
  When a query starts in "/work/b" with the resume option naming T
  Then the init message carries the session ID of T
  And the new turn is appended to the transcript of T
```
The working directory of that session and the warning are C001-AC-0929.1 and C001-AC-0930.1.

## C001-REQ-0929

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

## C001-REQ-0930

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

## C001-REQ-0921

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

## C001-REQ-0922

#### C001-AC-0922.1 — Forking leaves the original transcript unchanged
```gherkin
Scenario: C001-TS-0929 — Original bytes after a fork and later turns
  Given the SHA-256 hash of the transcript of S is recorded
  When a query forks S and completes 2 turns in the fork
  Then the SHA-256 hash of the transcript of S is unchanged
```

## C001-REQ-0923

#### C001-AC-0923.1 — Fork without a session to fork fails
```gherkin
Scenario: C001-TS-0930 — Fork option alone
  When a query starts with the fork option and neither the resume nor the continue option
  Then the query fails with the typed fork-without-session error
  And the mocked model client receives no model request
  And session storage holds no new transcript
```

## C001-REQ-0924

#### C001-AC-0924.1 — A session in use can be forked from the records written so far
```gherkin
Scenario: C001-TS-0931 — Fork while another process writes
  Given session S is held open by a Client in another process that has written K records
  When a query forks S
  Then the query starts with a new session ID
  And the new transcript begins with exactly the K records of S
  And records the holder writes to S afterwards do not appear in the fork's transcript
```

## C001-REQ-0925

#### C001-AC-0925.1 — Persistence off writes no transcript
```gherkin
Scenario: C001-TS-0932 — Run without a transcript
  Given a snapshot of session storage is taken
  When a query with transcript persistence switched off runs 2 turns with tool calls
  Then session storage is identical to the snapshot
```

## C001-REQ-0926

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

## C001-REQ-0927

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

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-0901 | TS-0901 | TS-0947 | n/a | TS-01088 (C001-REQ-0145), TS-0947, TS-0948 | n/a | TS-0902 | n/a |
| C001-REQ-0902 | TS-0903 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0903 | TS-0904 | n/a | TS-0905 | TS-0906 | n/a | n/a | TS-0906 |
| C001-REQ-0904 | TS-0907 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0905 | TS-0908 | n/a | n/a | TS-0909 | n/a | n/a | TS-0909 |
| C001-REQ-0906 | TS-0910 | TS-0910 | TS-0910 | n/a | n/a | n/a | n/a |
| C001-REQ-0907 | TS-0911 | n/a | n/a | n/a | TS-0911 | n/a | n/a |
| C001-REQ-0908 | TS-0912 | TS-0913 | TS-0912 | TS-0946 | n/a | n/a | n/a |
| C001-REQ-0909 | TS-0914 | TS-0939 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0910 | TS-0915 | n/a | n/a | TS-0915 | n/a | n/a | n/a |
| C001-REQ-0928 | TS-0936 | TS-0937, TS-0938 | TS-0938 | TS-0936 | n/a | n/a | n/a |
| C001-REQ-0911 | TS-0916 | TS-0940 | n/a | TS-0946, TS-0948 | n/a | n/a | n/a |
| C001-REQ-0912 | TS-0917 | TS-0917 | TS-0917 | n/a | n/a | n/a | n/a |
| C001-REQ-0913 | TS-0918 | TS-0918 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0914 | TS-0919 | TS-0919 | n/a | n/a | TS-0919 | n/a | TS-0919 |
| C001-REQ-0915 | TS-0920 | TS-0920 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0916 | TS-0921 | n/a | n/a | n/a | TS-0921 | n/a | n/a |
| C001-REQ-0917 | TS-0922 | n/a | n/a | TS-0922, TS-0946 | n/a | n/a | n/a |
| C001-REQ-0918 | TS-0923 | n/a | n/a | TS-0923 | n/a | n/a | TS-0923 |
| C001-REQ-0919 | TS-0924 | TS-0926 | n/a | TS-0924, TS-0946 | n/a | TS-0925, TS-0926 | n/a |
| C001-REQ-0920 | TS-0927 | TS-0940 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0929 | TS-0941 | TS-0941 | TS-0945 | TS-0945 | TS-0942, TS-0943 | n/a | TS-0942 |
| C001-REQ-0930 | TS-0944 | TS-0944 | TS-0944 | n/a | n/a | n/a | n/a |
| C001-REQ-0921 | TS-0928 | TS-0928 | n/a | TS-0930 | n/a | n/a | n/a |
| C001-REQ-0922 | TS-0929 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0923 | TS-0930 | n/a | n/a | TS-0930 | n/a | n/a | n/a |
| C001-REQ-0924 | TS-0931 | n/a | n/a | n/a | n/a | TS-0931 | n/a |
| C001-REQ-0925 | TS-0932 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0926 | TS-0933 | n/a | n/a | n/a | n/a | TS-0934 | n/a |
| C001-REQ-0927 | TS-0935 | TS-0935 | n/a | n/a | n/a | n/a | n/a |

Reasons for a bare `n/a` in a column:

- **alternate:** the requirement has one path; its variants are rows of the happy-path outline.
- **boundary:** the requirement has no numeric, ordering or path-depth limit.
- **error:** the requirement defines no failure of its own; process kills are covered under
  C001-REQ-0903, C001-REQ-0905, C001-REQ-0917 and C001-REQ-0919, invalid options under
  C001-REQ-0910, C001-REQ-0918 and C001-REQ-0923, malformed transcripts by C001-NFR-009. The
  failure to create a new session's files, which C001-REQ-0901 names, is reported by
  C001-REQ-0145 (TS-01088, in C001-CAP-01) and is in the C001-REQ-0901 row with the retry at the
  next turn (TS-0947) and the unresolvable storage directory (TS-0948).
- **authorization:** sessions have no roles in CHG-001; any query of the process may resume any
  session in its storage. Grants that a session could carry over are covered under
  C001-REQ-0914 and C001-REQ-0916, the settings and trust a resumed session runs with under
  C001-REQ-0929, file access under C001-REQ-0907.
- **concurrency/idempotency:** the requirement acts within one query's own session; shared
  transcripts are covered under C001-REQ-0901, C001-REQ-0919 and C001-REQ-0924.
- **abuse:** the requirement takes no attacker-controlled input; the resume ID, the only path
  component a caller supplies, is covered under C001-REQ-0918.

TS-0948 (`@unit`) appears in the C001-REQ-0901 and C001-REQ-0911 rows as a check below the system
boundary; the boundary outcomes of the other start failures of ERR-STO-001 are TS-0946.
