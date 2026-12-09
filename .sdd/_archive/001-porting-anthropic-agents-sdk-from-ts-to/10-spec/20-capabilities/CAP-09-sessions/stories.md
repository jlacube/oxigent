---
id: "C001-CAP-09"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Sessions"
---
# C001-CAP-09 — Sessions: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-09.
Sessions live in the app's own storage and format (C001-DEC-009, C001-CON-04); they are not
shared with Claude Code (C001-DEC-009, Consequences).

### C001-US-0901 — Persist each session's transcript automatically
- **As a** P-02 Rust SDK developer
- **I want** every session saved as a transcript in the app's own storage, identified by a session ID that the init message and each result report
- **So that** I can continue or audit the conversation later
- **Value / outcome:** durable conversations
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-09
- **Context & notes:** F-20 is kept in part: persist, continue, resume and fork in the app's own storage (C001-DEC-005, C001-DEC-009). The transcript format is the app's own and documented; Claude Code's transcript format and location are never written (C001-NG-07). Own directory: `~/.oxigent` (Q-names-02). Transcript content per RC-30.
- **Out of scope:** the session helper functions that C001-DEC-005 still defers (F-20 part, later; CAP-09 parity notes, last row). Listing sessions and reading a session's last exchanges are C001-US-0906 and C001-US-0907 (Q-sessionhelpers-01).
- **Requirements:** C001-REQ-0901, C001-REQ-0902, C001-REQ-0903, C001-REQ-0904, C001-REQ-0905, C001-REQ-0906, C001-REQ-0907
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-20; RC-30; C001-DEC-005, C001-DEC-009

### C001-US-0902 — Continue the most recent session in a directory
- **As a** P-02 Rust SDK developer
- **I want** to start a query that continues the most recent session of its working directory
- **So that** a user can pick up where they left off without knowing a session ID
- **Value / outcome:** continuation without looking up a session ID
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-09
- **Context & notes:** F-20 `continue`; RC-30 (most recent session of the working directory). The CLI flag is C001-US-1207. When no session exists for the directory, a new session starts by default (C001-REQ-0909), or the query fails when the caller requires an existing session (C001-REQ-0928, option `require_existing_session` of C001-IF-001 §10).
- **Requirements:** C001-REQ-0908, C001-REQ-0909, C001-REQ-0910, C001-REQ-0928
- **Traces to:** C001-GOAL-01; F-20; RC-30

### C001-US-0903 — Resume a session by ID
- **As a** P-02 Rust SDK developer
- **I want** to reopen a session by its ID and append new turns to it, with its history, model and permission mode restored
- **So that** a conversation spans process restarts
- **Value / outcome:** long-lived agent conversations
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-09
- **Context & notes:** F-20 `resume`; RC-30 restore rules (history from the last compaction summary onward, model, permission mode; tool flags and added directories are passed again); a tool that was running when the process died is not rerun (RC-09). Usage totals are restored (F-20). Two processes writing one session can lose messages (RC-30), so a session held open by a running query cannot be resumed without forking; a killed process holds nothing (C001-REQ-0919). An unknown session ID fails with a typed error (C001-US-0109). A session found under another directory continues in its recorded working directory, with a warning (C001-REQ-0929, C001-REQ-0930).
- **Requirements:** C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930
- **Traces to:** C001-GOAL-01; F-20; RC-09, RC-30; Q-resumecwd-01

### C001-US-0904 — Fork a session
- **As a** P-02 Rust SDK developer
- **I want** to resume a session into a new session ID and leave the original unchanged
- **So that** I can explore an alternative from the same history
- **Value / outcome:** branching conversations
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-09
- **Context & notes:** F-20 `forkSession` with `resume`; RC-30.
- **Requirements:** C001-REQ-0915, C001-REQ-0921, C001-REQ-0922, C001-REQ-0923, C001-REQ-0924
- **Traces to:** C001-GOAL-01; F-20; RC-30

### C001-US-0905 — Run without saving a session
- **As a** P-02 Rust SDK developer
- **I want** to switch transcript persistence off for a query
- **So that** sensitive or throwaway runs leave no transcript on disk
- **Value / outcome:** privacy for one-off runs
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-09
- **Context & notes:** F-20 `persistSession: false`; RC-30 (persistence can be suppressed). Spilled tool outputs (C001-US-0305) follow the same switch; requirements state where they go.
- **Requirements:** C001-REQ-0925, C001-REQ-0926, C001-REQ-0927
- **Traces to:** C001-GOAL-01; F-20; RC-30

### C001-US-0906 — List the sessions of a working directory
- **As a** P-02 Rust SDK developer
- **I want** to list the sessions of a working directory, newest first, each with its session ID, last change, turn count and first prompt
- **So that** my application can let its user choose a session to resume without reading the transcript format
- **Value / outcome:** session choice through the public API; the transcript format stays the session store's (C001-IF-009)
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-09
- **Context & notes:** Brought forward from the session helpers that C001-DEC-005 defers by Q-sessionhelpers-01 (questions-log Round 50); content per Q-clilist-01 (Round 48). Function `list_sessions` of C001-IF-001 §10; listing rules in C001-IF-010 §4 "Listing". The CLI app's session listing is built on it (C001-US-1212). An unreadable transcript is left out with a warning (C001-REQ-0933).
- **Out of scope:** the session helpers still deferred (CAP-09 parity notes, last row).
- **Requirements:** C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0936
- **Traces to:** C001-GOAL-01; F-20; C001-DEC-005; Q-sessionhelpers-01, Q-clilist-01

### C001-US-0907 — Read the last exchanges of a session
- **As a** P-02 Rust SDK developer
- **I want** to read the last exchanges of a session by its ID, each with its user prompt, tool calls and final reply text
- **So that** my application can show its user where a resumed conversation stopped
- **Value / outcome:** context on resume without reading the transcript format
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-09
- **Context & notes:** Brought forward by Q-sessionhelpers-01 (Round 50); content per Q-clireplay-01 (Round 48). Function `recent_exchanges` of C001-IF-001 §10; exchange rules in C001-IF-010 §4 "Exchanges". The CLI app's resume display is built on it (C001-US-1211).
- **Out of scope:** reading every message of a session, the remaining part of the deferred session helpers (CAP-09 parity notes, last row).
- **Requirements:** C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939
- **Traces to:** C001-GOAL-01; F-20; C001-DEC-005; Q-sessionhelpers-01, Q-clireplay-01

### C001-US-0908 — Read sessions without opening them
- **As a** P-02 Rust SDK developer
- **I want** to list sessions and read their last exchanges without a credential, a model request, a session lock or a write to disk
- **So that** reading never disturbs a session that another query or process holds open, nor the user's storage
- **Value / outcome:** safe inspection at any time, also on a fresh installation
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-09
- **Context & notes:** C001-IF-001 §10 (no session-start checks); C001-IF-010 §5 "Readers that take no lock". The CLI app's listing without side effects rests on it (C001-US-1213). Errors of both functions: C001-REQ-0943, C001-REQ-0944, and for `recent_exchanges` C001-REQ-0938, C001-REQ-0939.
- **Requirements:** C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944
- **Traces to:** C001-GOAL-01; F-20; Q-sessionhelpers-01, Q-clilist-01
