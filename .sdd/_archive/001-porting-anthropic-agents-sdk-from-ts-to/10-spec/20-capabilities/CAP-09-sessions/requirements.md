---
id: "C001-CAP-09"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Sessions"
---
# C001-CAP-09 — Requirements

Terms used below (session, session ID, transcript, session storage, persisted session, transcript
persistence, spill directory) are defined in `40-domain/glossary-delta.md`. **Session storage** is
the part of the app's own directory `~/.oxigent` (C001-DEC-009, Q-names-02) that holds
transcripts; the storage-directory option can move it (C001-REQ-0808). Sessions are realized by
C001-COMP-007; the layout, lookup and locks are C001-IF-010 and the transcript record format is
C001-IF-009; the session options are C001-IF-001 §10. The functions that read sessions without
opening them, `list_sessions` and `recent_exchanges`, are C001-IF-001 §10 "Reading sessions without
opening them", with the listing and exchange rules of C001-IF-010 §4; P-01 brought them forward
from the session helpers that C001-DEC-005 defers (Q-sessionhelpers-01, questions-log Round 50).
Sessions are not shared with Claude Code (C001-DEC-009,
Consequences); Claude Code's session files are never written (C001-REQ-0819). The change is
greenfield, so requirements carry no Delta.

## Persisted transcripts (C001-US-0901)

### C001-REQ-0901 — Create a transcript for each new session
- **Pattern:** event-driven
- **Statement:** WHEN the setup of the first turn of a new session starts and transcript persistence is not switched off, THE runtime SHALL create, before that turn's first model request, a transcript in session storage identified by the session's new session ID in UUID format, together with every missing directory of its path.
- **Rationale:** F-20 kept in part: persist (C001-DEC-005, C001-DEC-009); F-20 (`persistSession` default true; session IDs are UUIDs); RC-30. Creation time: Q-transcriptcreate-01 (10-spec questions-log Round 27, defect D-017). A failure to create the transcript or a directory of its path is a failure before the turn's first model request, which C001-REQ-0145 reports with terminal reason `turn_setup_failed` (C001-TS-01088); `Error::Storage` (ERR-STO-001) remains for storage failures at start: a storage directory that cannot be resolved, and, for a resumed or continued session, an I/O failure on its session lock file or on the append of its interrupted-call result (C001-IF-010 §1; Q-resumestorage-01). When that creation fails, the session stays open and the setup of each later turn tries again while the transcript does not exist; a transcript created at a later turn holds what the session history holds, without the user messages of the earlier turns, which ended with `turn_setup_failed` and were added to neither (C001-IF-010 §1; architecture §6.2). The session ID exists from the start, so the init message reports it (C001-REQ-0902) before the transcript exists. Turn states: [state-machines.md](../../40-domain/state-machines.md) §1.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0901.1

### C001-REQ-0902 — Report the session ID
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL report the session ID in the init message and in every result message of the session.
- **Rationale:** F-20 (session ID on every `result` and as `session_id` on the init message); F-06, F-07 (C001-US-0104, C001-US-0106).
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0902.1

### C001-REQ-0903 — Append each completed message
- **Pattern:** event-driven
- **Statement:** WHEN the runtime completes a user message, an assistant message, a tool result or a compaction summary of a persisted session, THE runtime SHALL append it to the session transcript before it sends the next model request or ends the turn.
- **Rationale:** RC-30 (each transcript line is a message, tool use or result, or metadata); a process that dies loses at most the message in progress (RC-09). Compaction summaries come from C001-CAP-10.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0903.1

### C001-REQ-0904 — Record the session metadata needed for resume
- **Pattern:** event-driven
- **Statement:** WHEN a turn of a persisted session ends, THE runtime SHALL record in the transcript the primary working directory, the model, the permission mode and the cumulative usage and cost totals of the session.
- **Rationale:** RC-30 restore rules (model, permission mode); F-20 (usage totals restored on resume or fork); C001-REQ-0913, C001-REQ-0915. The recorded working directory is the one a resumed session continues in (C001-REQ-0929). The record is written when the session's transcript exists; a turn whose setup could not create it records nothing (C001-IF-010 §1; C001-TS-0947).
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0904.1

### C001-REQ-0905 — Own transcript format
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL write each transcript as JSON Lines, one record per line, in the record format of C001-IF-009.
- **Rationale:** C001-DEC-009 (own documented format); C001-NG-07 (Claude Code's transcript format is never written). One record per line lets an append survive a crash without rewriting the file.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0905.1

### C001-REQ-0906 — Transcripts keyed by working directory
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL keep each transcript in session storage under a key derived from the canonical absolute path of the primary working directory.
- **Rationale:** RC-30 (transcripts grouped per project directory); needed by continue (C001-REQ-0908).
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0906.1

### C001-REQ-0907 — Owner-only access to transcripts
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL create transcript files, spilled tool-output files and their directories with access for the owning user only, file mode 0600 and directory mode 0700, on Linux and macOS.
- **Rationale:** Transcripts hold the conversation and tool output, which can include secrets (NFR-D-03). Spilled outputs per C001-US-0305.
- **Stories:** C001-US-0901
- **Priority:** Must
- **Acceptance:** C001-AC-0907.1

## Continue (C001-US-0902)

### C001-REQ-0908 — Continue the most recent session of the directory
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the continue option, THE runtime SHALL resume the session of the primary working directory whose transcript was updated last.
- **Rationale:** F-20 `continue`; RC-30 (most recent session of the directory). Resume rules C001-REQ-0911 to C001-REQ-0917 apply. The CLI flag is C001-US-1207.
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0908.1

### C001-REQ-0909 — Continue with no earlier session starts a new one
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the continue option and without the require-existing-session option, and session storage holds no session of the primary working directory, THE runtime SHALL start a new session.
- **Rationale:** C001-US-0902 leaves the outcome to requirements. A new session lets a caller always pass continue on the first run in a directory; the init message reports the new session ID (C001-REQ-0902). A caller that needs an existing session sets the require-existing-session option (C001-REQ-0928), as the CLI app does (C001-REQ-1229).
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0909.1

### C001-REQ-0910 — Continue and resume exclude each other
- **Pattern:** unwanted-behaviour
- **Statement:** IF a query sets both the continue option and the resume option, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** Constitution Principle 5; invalid options are rejected before the first request (C001-US-0110).
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0910.1

### C001-REQ-0928 — Continue only an existing session on request
- **Pattern:** complex
- **Statement:** WHERE the require-existing-session option is set, WHEN a query starts with the continue option and session storage holds no session of the primary working directory, THE SDK SHALL fail the query with a typed session-not-found error before the first model request.
- **Rationale:** Reconciles C001-REQ-0909 (the SDK default starts a new session) with C001-REQ-1229 (the CLI app's continue flag fails when there is nothing to continue): the option `require_existing_session` of C001-IF-001 §10 selects the failure; error `Error::SessionNotFound`, code ERR-SES-001 (errors.md §1). Without the continue option the option has no effect: resume already fails for an unknown session ID (C001-REQ-0918). Constitution Principle 5.
- **Stories:** C001-US-0902
- **Priority:** Must
- **Acceptance:** C001-AC-0928.1

## Resume (C001-US-0903)

### C001-REQ-0911 — Resume appends to the same session
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the resume option, THE runtime SHALL append the query's turns to the existing transcript of the named session, under the same session ID and the same project key.
- **Rationale:** F-20 `resume`; RC-30 (reopens a session under the same ID and appends). The transcript stays where it was created, under the key of its recorded working directory (C001-REQ-0906, C001-REQ-0929), also when it was found under another directory (C001-REQ-0920), so continue from that directory finds it (C001-REQ-0908).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0911.1

### C001-REQ-0912 — Restore history from the last compaction
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes a session, THE runtime SHALL send the model the session history from the last compaction summary onward, or the whole history when the session was never compacted.
- **Rationale:** RC-30 (history from the last compaction summary onward); compaction is C001-CAP-10.
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0912.1

### C001-REQ-0913 — Restore model and permission mode
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes a session, THE runtime SHALL restore the model and the permission mode recorded in the transcript, except a value that the query options set.
- **Rationale:** RC-30 (model and permission mode restored); dedicated options win (C001-REQ-0812).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0913.1

### C001-REQ-0914 — No restored bypassPermissions without the opt-in
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission mode recorded in a resumed transcript is `bypassPermissions` and the resuming query lacks the bypass opt-in, THEN THE runtime SHALL resume the session in the `default` mode and emit a diagnostics warning.
- **Rationale:** RC-30 (permission mode restored "with listed exceptions"); RC-24 (bypass must be enabled at launch); C001-REQ-0707.
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0914.1

### C001-REQ-0915 — Restore usage totals
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes or forks a session, THE runtime SHALL start the session's cumulative usage and cost totals from the totals recorded in the transcript.
- **Rationale:** F-20 (usage totals are restored on resume or fork, CLI 2.1.277+); usage and cost per C001-US-0207.
- **Stories:** C001-US-0903, C001-US-0904
- **Priority:** Must
- **Acceptance:** C001-AC-0915.1

### C001-REQ-0916 — Tools, directories and rules come from the resuming query
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes a session, THE runtime SHALL take the tool selection, the additional directories and the permission rules from the resuming query's options and settings, not from the transcript.
- **Rationale:** RC-30 (tool flags and `--add-dir` are not restored; pass them again).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0916.1

### C001-REQ-0917 — Do not rerun an interrupted tool call
- **Pattern:** unwanted-behaviour
- **Statement:** IF the transcript of a resumed session ends with a tool call that has no recorded result, THEN THE runtime SHALL record an error tool result stating that the call was interrupted, without running the tool.
- **Rationale:** RC-09 and RC-30 (a tool that was running when the process died is not rerun); every tool call needs one tool result (RC-02). A failure to append this result to the transcript fails the start with `Error::Storage` (ERR-STO-001), before any model request (C001-IF-010 §1; Q-resumestorage-01).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0917.1

### C001-REQ-0918 — Unknown session ID
- **Pattern:** unwanted-behaviour
- **Statement:** IF the session ID of the resume option is not a UUID or matches no transcript in session storage, THEN THE SDK SHALL fail the query with a typed session-not-found error before the first model request.
- **Rationale:** C001-US-0903 (typed error for an unknown ID, C001-US-0109). Accepting only UUIDs keeps the ID from naming a path outside session storage.
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0918.1

### C001-REQ-0919 — A session open elsewhere cannot be resumed
- **Pattern:** unwanted-behaviour
- **Statement:** IF a query resumes, without forking, a session that another query holds open in a process that is still running, THEN THE SDK SHALL fail the query with a typed session-in-use error before the first model request.
- **Rationale:** RC-30 (two writers of one transcript can lose messages; the reference advises forking). C001-US-0903 leaves the slice's behaviour to requirements; failing early prevents silent loss, and forking stays possible (C001-REQ-0924). A process that has ended, by a kill or a crash included, holds no session: the session lock is an OS file lock that the OS releases when the process dies (C001-IF-010 §5, C001-COMP-007), so a later resume succeeds without manual clean-up (C001-NFR-008). Two queries of one process exclude each other the same way. A session that has not yet run the setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown (C001-REQ-0918; C001-IF-010 §5). Error `Error::SessionInUse`, code ERR-SES-002 (errors.md §1).
- **Stories:** C001-US-0903
- **Priority:** Must
- **Acceptance:** C001-AC-0919.1

### C001-REQ-0920 — Find a session in any working directory
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resolves the session ID of the resume option, THE runtime SHALL search the session storage of every working directory.
- **Rationale:** F-20 (lookup spans project directories since CLI 2.1.223); RC-30. A session found under another directory continues in its recorded working directory (C001-REQ-0929).
- **Stories:** C001-US-0903
- **Priority:** Should
- **Acceptance:** C001-AC-0920.1

### C001-REQ-0929 — Resume in the recorded working directory
- **Pattern:** event-driven
- **Statement:** WHEN the runtime resumes or forks a session, THE runtime SHALL use the primary working directory recorded in that session's transcript as the primary working directory of the resumed or forked session, in place of the resuming query's working directory.
- **Rationale:** Critic CR-8. The history's relative paths, the reused system prompt with its environment block (C001-REQ-1105, C001-REQ-1106) and the project context in the history all refer to the recorded directory; continuing them in another directory would point the model's paths at another project. The primary working directory then also decides the working-directory boundary (C001-REQ-0739), the settings files and trust (C001-REQ-0804, C001-REQ-0805, C001-REQ-0825), the Bash start directory and the project key of the appended records (C001-REQ-0911). Tool selection, additional directories and rules still come from the resuming query (C001-REQ-0916), its settings read in the recorded directory. Matters only with C001-REQ-0920, so it has the same priority. Recommended option of Q-resumecwd-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0903
- **Priority:** Should
- **Acceptance:** C001-AC-0929.1

### C001-REQ-0930 — Warn when a resume names another working directory
- **Pattern:** event-driven
- **Statement:** WHEN the working directory of a query that resumes or forks a session differs from the primary working directory recorded in that session's transcript, THE runtime SHALL emit a diagnostics warning that names both directories.
- **Rationale:** The query's `cwd` option, or the CLI app's working-directory flag (C001-REQ-1226), is not applied in this case (C001-REQ-0929); the warning keeps that from being silent (constitution Principle 5). Diagnostics channel per C001-US-0111; warning code ERR-DIAG-015 ([errors.md](../../50-interfaces/errors.md) §5). Q-resumecwd-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0903
- **Priority:** Should
- **Acceptance:** C001-AC-0930.1

## Fork (C001-US-0904)

### C001-REQ-0921 — Fork into a new session
- **Pattern:** event-driven
- **Statement:** WHEN a query starts with the fork option together with the resume or the continue option, THE runtime SHALL start a new session with a new session ID whose transcript begins with a copy of the original session's history.
- **Rationale:** F-20 `forkSession` with `resume`; RC-30 (`--fork-session` copies history to a new ID; it also combines with `--continue`).
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0921.1

### C001-REQ-0922 — The original stays unchanged
- **Pattern:** event-driven
- **Statement:** WHEN the runtime forks a session, THE runtime SHALL leave the original session's transcript unchanged.
- **Rationale:** F-20 (original unchanged).
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0922.1

### C001-REQ-0923 — Fork needs a session to fork
- **Pattern:** unwanted-behaviour
- **Statement:** IF a query sets the fork option without the resume or the continue option, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-20 (`forkSession` acts with `resume`); constitution Principle 5.
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0923.1

### C001-REQ-0924 — Fork a session that is open elsewhere
- **Pattern:** event-driven
- **Statement:** WHEN a query forks a session that another query or process holds open, THE runtime SHALL fork it from the transcript records written up to that moment.
- **Rationale:** RC-30 (forking is the safe way to branch a session in use); complements C001-REQ-0919. A session that has not yet run the setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown (C001-REQ-0918; C001-IF-010 §5).
- **Stories:** C001-US-0904
- **Priority:** Should
- **Acceptance:** C001-AC-0924.1

## Runs without a transcript (C001-US-0905)

### C001-REQ-0925 — No transcript when persistence is off
- **Pattern:** optional-feature
- **Statement:** WHERE transcript persistence is switched off for a query, THE runtime SHALL NOT create or append to any transcript file.
- **Rationale:** F-20 `persistSession: false`; RC-30 (persistence can be suppressed).
- **Stories:** C001-US-0905
- **Priority:** Should
- **Acceptance:** C001-AC-0925.1

### C001-REQ-0926 — Spilled outputs go to a per-query temporary directory
- **Pattern:** optional-feature
- **Statement:** WHERE transcript persistence is switched off for a query, THE runtime SHALL write spilled tool outputs to a temporary spill directory created for that query outside `~/.oxigent`.
- **Rationale:** C001-US-0905 (spilled outputs follow the switch; requirements state where they go); spilling per C001-US-0305. The model can still read the full output during the query.
- **Stories:** C001-US-0905
- **Priority:** Should
- **Acceptance:** C001-AC-0926.1

### C001-REQ-0927 — Delete the spill directory at the end
- **Pattern:** event-driven
- **Statement:** WHEN a query with transcript persistence switched off ends, THE runtime SHALL delete the query's temporary spill directory.
- **Rationale:** "leave no transcript on disk" (C001-US-0905). A query ends by completion, cancellation or close (C001-US-0108).
- **Stories:** C001-US-0905
- **Priority:** Should
- **Acceptance:** C001-AC-0927.1

## Session list (C001-US-0906)

### C001-REQ-0931 — List the sessions of the working directory, newest first
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `list_sessions`, THE SDK SHALL return one entry for each transcript of the primary working directory in session storage, ordered from the latest modification time of the transcript file to the earliest, with the larger file name first for equal times.
- **Rationale:** Q-sessionhelpers-01 (questions-log Round 50) brings the function forward from the session helpers that C001-DEC-005 defers (F-20 row); its content follows Q-clilist-01 (Round 48). The entries are the transcripts that a continue considers, in the continue order (C001-REQ-0908; C001-IF-010 §4 "Listing", items 2 to 4), so the first entry is the session that a continue from the same directory resumes, unless that transcript is unreadable (C001-REQ-0933). A file that is no transcript by the first-line rule of C001-IF-010 §4 is no session and is left out without a diagnostic, as a continue skips it. A session resumed from another directory stays under its recorded directory (C001-REQ-0911), a session held open elsewhere is listed like any other (C001-REQ-0941), and a query with persistence off leaves no transcript to list (C001-REQ-0925). The primary working directory is the `cwd` option, else the process's current directory captured at `build()`; the options that the function reads and the result type `SessionSummary` are in C001-IF-001 §10. The CLI app's session listing rests on it (C001-REQ-1258).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0931.1

### C001-REQ-0932 — Values of a session entry
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give each entry that `list_sessions` returns the session ID, the modification time of the transcript file, the turn count, which is the number of exchanges in the transcript, and the whole user prompt of the first exchange, or an empty prompt when the transcript holds no exchange.
- **Rationale:** Q-clilist-01 (Round 48: ID, last-modified time, turn count, start of the first prompt). The SDK returns the whole first prompt; the CLI app cuts it for display (C001-REQ-1259, C001-REQ-1260). Exchanges per C001-REQ-0936; the prompt text is formed as in C001-REQ-0937. Values per C001-IF-010 §4 "Listing", item 6; field names and types in `SessionSummary` (C001-IF-001 §10).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0932.1

### C001-REQ-0933 — Leave an unreadable transcript out of the list, with a warning
- **Pattern:** unwanted-behaviour
- **Statement:** IF a transcript of the primary working directory cannot be read, or holds an invalid line other than a cut final line or a record of an unknown kind, when an application calls `list_sessions`, THEN THE SDK SHALL leave that transcript out of the returned list and emit a warning diagnostic that names the transcript file.
- **Rationale:** C001-IF-010 §4 "Listing", item 5, with the reading rules of C001-IF-009. The other transcripts are listed and the call succeeds, so one damaged file hides no other session; the warning keeps the omission visible (constitution Principle 5). Diagnostic `session.transcript_unreadable`, variant `SessionTranscriptUnreadable` (C001-IF-002), code ERR-DIAG-016 ([errors.md](../../50-interfaces/errors.md) §5), through the diagnostics channel of C001-US-0111. A resume or continue of such a transcript fails with ERR-SES-004 (C001-IF-010 §4), and so does `recent_exchanges` (C001-REQ-0939). The CLI app writes the warning (C001-REQ-1266).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0933.1

### C001-REQ-0934 — Empty list when the working directory has no session
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `list_sessions` and session storage holds no transcript of the primary working directory, THE SDK SHALL return an empty list without an error and without a diagnostic.
- **Rationale:** Q-clilist-01 (Round 48): an empty list is a result, not an error. The case includes a storage directory, project directory or `sessions/` directory that does not exist, which the call does not create (C001-REQ-0940), and a directory that cannot be listed or a file whose metadata cannot be read, which counts as no match as for continue (C001-IF-010 §4, "Listing" item 3 and "I/O failures of the lookup"). An empty list without a warning therefore means that a continue from that directory finds no session. A storage directory that cannot be resolved is an error (C001-REQ-0943). The CLI app's empty list rests on it (C001-REQ-1261).
- **Stories:** C001-US-0906
- **Priority:** Must
- **Acceptance:** C001-AC-0934.1

## Last exchanges of a session (C001-US-0907)

### C001-REQ-0935 — Return the last exchanges, oldest first
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `recent_exchanges` with a session ID and a limit, THE SDK SHALL return the last n exchanges of that session's transcript in session storage, where n is the smaller of the limit and the number of exchanges in the transcript, ordered from the oldest to the newest.
- **Rationale:** Q-sessionhelpers-01 (questions-log Round 50); content per Q-clireplay-01 (Round 48). A limit of 0 returns no exchange, and a transcript with fewer exchanges than the limit returns all of them (C001-IF-001 §10; C001-IF-010 §4 "Exchanges"). The transcript is found as a resume finds it: in the session storage of every working directory, the project of the `cwd` option first (C001-REQ-0920; C001-IF-010 §4). Oldest first lets a caller print the exchanges with the newest last. The CLI app's resume display calls it with a limit of 3 (C001-REQ-1254, C001-REQ-1255).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0935.1

### C001-REQ-0936 — Exchanges count over the whole transcript
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL form the exchanges that `list_sessions` counts and `recent_exchanges` returns from every record of the transcript, the records before the last compaction summary and the records copied into a forked session included.
- **Rationale:** Exchange boundaries: [glossary-delta.md](../../40-domain/glossary-delta.md), "Exchange", and C001-IF-010 §4 "Exchanges" (each prompt record starts an exchange; records before the first prompt record belong to none). A compaction changes what a resumed session sends the model (C001-REQ-0912), not the conversation the user had, so the turn count of the list and the exchanges of the resume display count the same exchanges (Q-clireplay-01, Round 48). A turn that a kill or a termination signal ended counts once its prompt record is written (C001-REQ-0903, C001-REQ-1234).
- **Stories:** C001-US-0906, C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0936.1

### C001-REQ-0937 — Content of a returned exchange
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give each exchange that `recent_exchanges` returns the whole text of its user prompt, each tool call of its model responses with the tool name and the tool input in call order, and its whole final reply text, or no reply text when the exchange holds no model response or its last model response holds no text.
- **Rationale:** Q-clireplay-01 (Round 48: user prompts, final reply texts, tool calls). Text rules in C001-IF-010 §4 "Exchanges": the prompt's text blocks are joined by a line feed and its images left out; the final reply text is the text of the last model response, formed as the result text of a `success` result (C001-REQ-0128). Tool results, context messages and the synthetic results of interrupted calls (C001-REQ-0917) belong to no field. The SDK cuts no text; the CLI app shows prompts and replies whole and cuts tool inputs (C001-REQ-1255, C001-REQ-1256; Q-clireplay-02, Round 50). Field names and types in `Exchange` and `RecordedToolCall` (C001-IF-001 §10).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0937.1

### C001-REQ-0938 — Unknown session for the last exchanges
- **Pattern:** unwanted-behaviour
- **Statement:** IF the session ID given to `recent_exchanges` matches no transcript in the session storage of any working directory, THEN THE SDK SHALL fail the call with a typed session-not-found error.
- **Rationale:** The lookup of a resume (C001-REQ-0918, C001-REQ-0920; C001-IF-010 §4): a file that is no transcript, a storage directory that does not exist and an I/O failure of the search all count as no match. A `SessionId` value is always a UUID (C001-IF-002 §2), so the ID cannot name a path outside session storage. Error `Error::SessionNotFound`, code ERR-SES-001 ([errors.md](../../50-interfaces/errors.md) §1). The CLI app turns it into a warning (C001-REQ-1270).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0938.1

### C001-REQ-0939 — Unreadable transcript for the last exchanges
- **Pattern:** unwanted-behaviour
- **Statement:** IF the transcript of the session given to `recent_exchanges` cannot be read, or holds an invalid line other than a cut final line or a record of an unknown kind, THEN THE SDK SHALL fail the call with a typed transcript-unreadable error.
- **Rationale:** The rule of the listing (C001-REQ-0933) and of a resume (C001-IF-010 §4; C001-IF-009); a partial result would present a history with a gap as complete. Error `Error::TranscriptUnreadable`, code ERR-SES-004 ([errors.md](../../50-interfaces/errors.md) §1). The CLI app turns it into a warning (C001-REQ-1270).
- **Stories:** C001-US-0907
- **Priority:** Must
- **Acceptance:** C001-AC-0939.1

## Reading sessions without opening them (C001-US-0908)

### C001-REQ-0940 — Leave every file unchanged while reading sessions
- **Pattern:** state-driven
- **Statement:** WHILE a call of `list_sessions` or `recent_exchanges` is in progress, THE SDK SHALL NOT create, modify or delete a file or directory.
- **Rationale:** Q-clilist-01 (Round 48: no side effects); C001-IF-001 §10. The storage directory is created on the first write, never on a read (C001-IF-010 §1), so a call on a fresh installation leaves no storage directory behind. The CLI app's C001-REQ-1264 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0940.1

### C001-REQ-0941 — Read sessions without a session lock
- **Pattern:** state-driven
- **Statement:** WHILE a call of `list_sessions` or `recent_exchanges` is in progress, THE SDK SHALL NOT take, test or wait for a session lock.
- **Rationale:** A probe takes the lock for a moment, and a resume or continue that starts at that moment fails with session-in-use (C001-REQ-0919; C001-IF-010 §5, "Readers that take no lock"). A session only appends to its transcript and never rewrites it (C001-INV-10), so a reader needs no lock: a session held open by another query or process is listed and read like any other, and a record that it is still appending is skipped as a cut final line (C001-IF-009). The CLI app's C001-REQ-1265 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0941.1

### C001-REQ-0942 — Read sessions without a model request or a credential
- **Pattern:** event-driven
- **Statement:** WHEN an application calls `list_sessions` or `recent_exchanges`, THE SDK SHALL produce the result without sending a model request and without calling the trust handler, also when no credential source is set.
- **Rationale:** C001-IF-001 §10: neither function runs the session-start checks beyond the errors of C001-REQ-0938, C001-REQ-0939, C001-REQ-0943 and C001-REQ-0944; it checks no credential, base URL or proxy value, loads no settings, takes no trust decision and makes no root check for `bypassPermissions`. An application can therefore list sessions before a credential exists. The CLI app's C001-REQ-1263 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0942.1

### C001-REQ-0943 — Fail when the storage directory cannot be resolved
- **Pattern:** unwanted-behaviour
- **Statement:** IF the storage-directory option is not set and the process has no home directory when an application calls `list_sessions` or `recent_exchanges`, THEN THE SDK SHALL fail the call with a typed storage error.
- **Rationale:** The rule of a persisted session's start (C001-IF-010 §1; C001-IF-001 §10): error `Error::Storage`, code ERR-STO-001, whose path is the unexpanded default `~/.oxigent` ([errors.md](../../50-interfaces/errors.md) §1). A storage directory that can be resolved but does not exist is no error: the list is empty (C001-REQ-0934), and a session ID matches no transcript (C001-REQ-0938). The CLI app's C001-REQ-1267 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0943.1

### C001-REQ-0944 — Fail when the working directory is gone
- **Pattern:** unwanted-behaviour
- **Statement:** IF the primary working directory no longer exists or is not a directory when an application calls `list_sessions` or `recent_exchanges`, THEN THE SDK SHALL fail the call with a typed configuration error that names the working-directory option.
- **Rationale:** C001-IF-001 §10: `Error::Config` with option `cwd` and `DirectoryNotFound`, code ERR-CFG-004 ([errors.md](../../50-interfaces/errors.md) §1), the error of a session start in that case. A mistyped directory is thus not reported as a directory without sessions (C001-REQ-0934). The CLI app's C001-REQ-1267 rests on it.
- **Stories:** C001-US-0908
- **Priority:** Must
- **Acceptance:** C001-AC-0944.1

## Parity notes (input to DOD-G-07)

Reference: `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007).

| Requirement | Reference behaviour | Rust behaviour | Parity |
|---|---|---|---|
| C001-REQ-0901, C001-REQ-0905, C001-REQ-0906 | JSONL under `~/.claude/projects/<encoded-cwd>/<session-id>.jsonl`, internal format that changes between versions (F-20, RC-30) | Own documented JSON Lines format in session storage under `~/.oxigent` | Difference by C001-DEC-009: sessions not shared with Claude Code |
| C001-REQ-0901 | Retention of 30 days (`cleanupPeriodDays`); `sessionId` option for a caller-chosen ID; `resumeSessionAt`, `title` (F-20, RC-30) | No automatic deletion; IDs always generated | Difference: later with the session helpers (C001-DEC-005 F-20 row) |
| C001-REQ-0908 | SDK and `-p` sessions hidden from `--continue` unless `-p --continue` (RC-30) | Every session in session storage counts | Difference: one storage for SDK and CLI app |
| C001-REQ-0909, C001-REQ-0928 | Outcome of continue with no session not documented in C001-R-001 or C001-R-003 | New session; typed session-not-found error when the require-existing-session option is set | The option is Rust-specific; the default is compared with the reference's `-p --continue` in a directory without sessions by a differential test against the oracle (C001-AS-01) |
| C001-REQ-0911, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930 | Lookup spans project directories (F-20); the working directory and the storage place of a session resumed from another directory are not documented | The session continues in its recorded working directory, appended where it was created, with a warning when the query names another directory | Possible difference (Q-resumecwd-01); not checked against the oracle in CHG-001 |
| C001-REQ-0914 | Mode restored "with listed exceptions" (RC-30) | `bypassPermissions` restored only with the opt-in | Holds in spirit; exception list not documented |
| C001-REQ-0919 | Two writers can lose messages (RC-30) | Typed session-in-use error | Difference: safer, by choice in this step |
| C001-REQ-0926, C001-REQ-0927 | Spill location with persistence off not documented | Per-query temporary directory, deleted at the end | Rust-specific |
| C001-REQ-0931 to C001-REQ-0944 | Session helpers `listSessions` and `getSessionMessages` (C001-R-001, F-20) | `list_sessions` and `recent_exchanges` (C001-IF-001 §10) over the app's own session storage | Brought forward by Q-sessionhelpers-01 (questions-log Round 50) from the session helpers that C001-DEC-005 defers (F-20 row); Rust-specific signatures and results, not compared with the oracle |
| — | The rest of the session helpers: the other options and results of `listSessions` and `getSessionMessages`, `getSessionInfo`, rename, tag, delete, archive; `SessionStore` (F-20, F-21) | Not in CHG-001 | Later (C001-DEC-005, narrowed by Q-sessionhelpers-01) |
