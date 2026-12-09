---
capability: context-compaction
inventory_only: false
updated: 2026-12-09
---
# CAP-context-compaction — Living specification

## Requirements

### C001-REQ-1001 — Compact when the context size reaches the threshold
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the context size of the latest model response reaches the compaction threshold, THE runtime SHALL compact the conversation before it sends the next model request of the session.
- **Rationale:** F-33 automatic compaction kept in part (C001-DEC-005); trigger per RC-08. The next request can be the continuation of the turn or the first request of the next turn.
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1001.1

#### C001-AC-1001.1 — Compaction runs before the next model request once the threshold is reached

```gherkin
Scenario: C001-TS-1001 — Threshold reached mid-turn compacts before the continuation request
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the mock answers the next request with a tool_use response for the Read tool with context size 170 000
  When the runtime processes that response
  Then the next request the mock receives after the tool call is a summary request
  And the request after the summary request holds "SUMMARY-ALPHA" and none of the texts "H1" to "H6"
```

```gherkin
Scenario: C001-TS-1002 — Threshold reached at the end of a turn compacts before the next turn
  Given a session on model "test-model-200k" whose first turn ended with an end_turn response with context size 170 000
  And the mock received no summary request during that turn
  When the developer sends the user message "Next step"
  Then the first request the mock receives for the second turn is a summary request
  And the request after it holds "SUMMARY-ALPHA" and "Next step"
```

```gherkin
Scenario Outline: C001-TS-1003 — Compaction starts at the threshold, not below it
  Given a session on model "test-model-200k" with no configured compaction threshold
  And the mock answers the next request with a tool_use response with context size <size>
  When the runtime processes that response
  Then the mock receives <count> summary request before the continuation request

  Examples:
    | size    | count |
    | 166 999 | no    |
    | 167 000 | one   |
```

```gherkin
Scenario: C001-TS-1004 — Parallel tool results lead to a single compaction
  Given a session on model "test-model-200k"
  And the mock answers the next request with a tool_use response holding 4 Read calls with context size 170 000
  When the runtime runs the 4 Read calls concurrently and continues the turn
  Then the mock receives exactly one summary request before the continuation request
  And the continuation request holds the 4 tool results
```

### C001-REQ-1002 — Default compaction threshold
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL set the default compaction threshold to the context window of the current model, as listed in the model capability table, minus 33 000 tokens, using a context window of 200 000 tokens for a model that the table does not list.
- **Rationale:** RC-08: models with a 1 000 000-token window compact at about 967 000 tokens, a reserve of 33 000 tokens. The capability table keyed by model ID is the RK-10 mitigation (C001-US-0203). For a gateway or unknown model ID, 200 000 tokens is the smallest window of the current model families (RC-06), so compaction starts early instead of failing at the limit.
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1002.1

#### C001-AC-1002.1 — The default threshold is the model's context window minus 33 000 tokens

```gherkin
Scenario: C001-TS-1005 — A listed 1 000 000-token model compacts at 967 000 tokens
  Given a session on model "test-model-1m" with no configured compaction threshold
  And the mock answers the next request with a tool_use response with context size 967 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request
```

```gherkin
Scenario Outline: C001-TS-1006 — An unlisted model uses a 200 000-token window
  Given a session on model "gateway/unlisted-model" with no configured compaction threshold
  And the mock answers the next request with a tool_use response with context size <size>
  When the runtime processes that response
  Then the mock receives <count> summary request before the continuation request

  Examples:
    | size    | count |
    | 166 999 | no    |
    | 167 000 | one   |
```

```gherkin
Scenario: C001-TS-1007 — One token below the default threshold of a 1 000 000-token model does not compact
  Given a session on model "test-model-1m" with no configured compaction threshold
  And the mock answers the next request with a tool_use response with context size 966 999
  When the runtime processes that response
  Then the next request the mock receives is the continuation request and not a summary request
```

```gherkin
Scenario: C001-TS-1008 — The threshold follows the model after a switch to the fallback model
  Given a session with primary model "test-model-1m" and fallback model "test-model-200k"
  And the session has switched to "test-model-200k" after an overload of the primary model
  And the mock answers the next request with a tool_use response with context size 170 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request
```

### C001-REQ-1003 — Client-side summary through the Messages API
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL compact a conversation by sending its history with the runtime's compaction prompt as a summary request to the session's current model through the Messages API without any beta feature, and by replacing the history with the summary that the request returns.
- **Rationale:** RK-12 decision stated at the top of this file; RC-08 (Claude Code summarises client-side). The compaction prompt is written from scratch and versioned (C001-CON-07, RK-9); its quality is measured by C001-NFR-016. The summary request reuses the cached prefix while the cache is warm (RC-04, RC-08).
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1003.1

#### C001-AC-1003.1 — Compaction is a plain Messages API summary request whose result replaces the history

```gherkin
Scenario: C001-TS-1009 — The summary request carries the history and the compaction prompt without beta features
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the latest response has context size 170 000
  When the runtime compacts the conversation
  Then the summary request names the model "test-model-200k" and holds "H1" to "H6" followed by the compaction prompt
  And the summary request carries no "anthropic-beta" header and no context-management field
  And every later request of the session holds "SUMMARY-ALPHA" and none of the texts "H1" to "H6"
```

```gherkin
Scenario: C001-TS-1010 — The summary request goes to the session's current model
  Given a session with primary model "test-model-1m" that has switched to fallback model "test-model-200k"
  And the latest response has context size 170 000
  When the runtime compacts the conversation
  Then the summary request names the model "test-model-200k"
```

```gherkin
Scenario: C001-TS-1011 — A history of one exchange before the latest user message is compacted
  Given a session on model "test-model-200k" whose history holds one user message "H1" and one assistant message "H2" before the latest user message "H3"
  And the latest response has context size 170 000
  When the runtime compacts the conversation
  Then the summary request holds "H1" and "H2"
  And the next request holds "SUMMARY-ALPHA" and "H3" and neither "H1" nor "H2"
```

### C001-REQ-1004 — Report the compacting status
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE a compaction runs, THE runtime SHALL report the status `compacting`, through a status message with that status when the compaction starts and a status message without a status when it ends.
- **Rationale:** F-33 `status {status: 'compacting'}`; F-06 status message kept as a Rust type (C001-DEC-005, C001-US-0104).
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1004.1

#### C001-AC-1004.1 — A compacting status brackets each compaction

```gherkin
Scenario: C001-TS-1012 — Status compacting at the start and an empty status at the end
  Given a session on model "test-model-200k" whose latest response has context size 170 000
  When the runtime compacts the conversation
  Then the message stream holds a status message with status "compacting" before the mock receives the summary request
  And the message stream holds a status message without a status after the mock has answered the summary request
  And the status message without a status comes before the compact-boundary message
```

```gherkin
Scenario: C001-TS-1013 — The status is cleared when the summary request fails
  Given a session on model "test-model-200k" whose latest response has context size 170 000
  And the mock answers the summary request with HTTP 400 "invalid_request_error"
  When the runtime compacts the conversation
  Then the message stream holds a status message with status "compacting" followed by a status message without a status
  And the status message without a status comes before the turn's result message
```

```gherkin
Scenario: C001-TS-1014 — A compaction caused by a context-window rejection also reports the status
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the mock rejects the next request with HTTP 400 "prompt is too long: 210000 tokens > 200000 maximum"
  When the runtime handles the rejection
  Then the message stream holds a status message with status "compacting" before the mock receives the summary request
```

### C001-REQ-1005 — Emit a compact-boundary message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL emit a compact-boundary message that carries the trigger `auto` and the context size before the compaction.
- **Rationale:** F-33 `compact_boundary {compact_metadata {trigger, pre_tokens}}`; the trigger `manual` belongs to the manual compaction command (later, C001-DEC-005).
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1005.1

#### C001-AC-1005.1 — A compact-boundary message reports trigger auto and the context size before compaction

```gherkin
Scenario: C001-TS-1015 — Boundary message after a threshold compaction
  Given a session on model "test-model-200k"
  And the latest response has usage input 150 000, cache-creation 5 000, cache-read 10 000 and output 2 000 tokens
  When the compaction completes
  Then the message stream holds one compact-boundary message with trigger "auto" and pre-compaction token count 167 000
```

```gherkin
Scenario: C001-TS-1016 — Boundary message after a model_context_window_exceeded stop
  Given a session on model "test-model-200k"
  And the latest response ended with stop reason "model_context_window_exceeded" and context size 199 500
  When the compaction completes
  Then the message stream holds one compact-boundary message with trigger "auto" and pre-compaction token count 199 500
```

### C001-REQ-1006 — Rebuild the system prompt after compaction
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL rebuild the system prompt from the session's system-prompt configuration for the model requests that follow.
- **Rationale:** F-10 (the prompt snapshot is reused until compaction) and F-33 (snapshot refreshed after compaction); RC-08 (system prompt re-injected). Reuse between compactions is C001-REQ-1105.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1006.1

#### C001-AC-1006.1 — The system prompt is rebuilt from the configuration after a compaction

```gherkin
Scenario: C001-TS-1017 — A recorded prompt is replaced by a freshly built one after compaction
  Given a resumed session whose configuration selects the preset prompt
  And the session transcript records the system prompt text "RECORDED-PROMPT-R1" built at the first request
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then every later request of the session carries the preset prompt of the running runtime version followed by the environment block
  And no later request carries "RECORDED-PROMPT-R1"
```

```gherkin
Scenario: C001-TS-1018 — A custom string prompt is unchanged after compaction
  Given a session whose system prompt option is the string "You are a SQL reviewer."
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request carries the system prompt "You are a SQL reviewer." byte for byte
```

### C001-REQ-1007 — Re-inject the project context after compaction
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL add to the compacted conversation the project context of C001-REQ-1107, read again from disk.
- **Rationale:** RC-08 (project CLAUDE.md re-injected from disk). Output style, unscoped rules, auto memory and skill bodies, which Claude Code also re-injects, belong to later features (RC-32, RC-38).
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1007.1

#### C001-AC-1007.1 — The project context is read again from disk and added after compaction

```gherkin
Scenario: C001-TS-1019 — An edited CLAUDE.md is re-injected with its current content
  Given a session with the project source enabled whose working directory holds "CLAUDE.md" with the text "Use tabs."
  And "CLAUDE.md" has been changed on disk to the text "Use spaces." since the session started
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds a project-context block with the text "Use spaces."
  And the next request does not hold the text "Use tabs."
```

```gherkin
Scenario: C001-TS-1020 — A CLAUDE.md deleted before compaction is not re-injected
  Given a session with the project source enabled whose working directory held "CLAUDE.md" with the text "Use tabs." at session start
  And "CLAUDE.md" has been deleted since the session started
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds no project-context block
  And the diagnostics channel holds no warning about "CLAUDE.md"
```

```gherkin
Scenario: C001-TS-1021 — A CLAUDE.md that became invalid UTF-8 is skipped with a warning at re-injection
  Given a session with the project and local sources enabled whose working directory holds "CLAUDE.md" and "CLAUDE.local.md" with the text "Local rule."
  And "CLAUDE.md" has been overwritten with the bytes FF FE 00 since the session started
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds a project-context block with "Local rule."
  And the diagnostics channel holds a warning that names the path of "CLAUDE.md"
```

```gherkin
Scenario: C001-TS-1022 — No project context is re-injected when no settings source is enabled
  Given a session with no settings source enabled whose working directory holds "CLAUDE.md" with the text "Use tabs."
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request does not hold the text "Use tabs."
```

### C001-REQ-1008 — Re-inject recently used files after compaction
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL add to the compacted conversation the current content of up to 5 files that the file tools most recently read, wrote or edited in the session, adding a file larger than 20 000 bytes as its path only.
- **Rationale:** RC-08 (up to five recently read or edited files re-read; a file over 5 000 tokens comes back as a path reference). 20 000 bytes approximates 5 000 tokens at 4 bytes per token and is measurable without a tokenizer; recorded in the parity notes. A file deleted since its last use is skipped.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1008.1

#### C001-AC-1008.1 — Up to 5 recently used files are re-injected, large files as their path

```gherkin
Scenario: C001-TS-1023 — Recently read files come back with their current content
  Given a session in which the Read tool read "src/a.rs" and then "src/b.rs", each 1 000 bytes
  And "src/b.rs" has been changed on disk to the text "fn b2() {}" since it was read
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the current content of "src/a.rs"
  And the next request holds the text "fn b2() {}" for "src/b.rs"
```

```gherkin
Scenario: C001-TS-1024 — Only the 5 most recently used files are re-injected
  Given a session in which the file tools used "f1.txt" to "f7.txt" in that order, each 100 bytes with the text "content of fN"
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the contents of "f3.txt", "f4.txt", "f5.txt", "f6.txt" and "f7.txt"
  And the next request holds neither "content of f1" nor "content of f2"
```

```gherkin
Scenario Outline: C001-TS-1025 — Files larger than 20 000 bytes come back as their path only
  Given a session in which the Read tool read "big.txt" of <bytes> bytes whose first line is "BIG-FIRST-LINE"
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the path of "big.txt"
  And the next request <holds> the text "BIG-FIRST-LINE"

  Examples:
    | bytes  | holds             |
    | 20 000 | holds             |
    | 20 001 | does not hold     |
```

```gherkin
Scenario Outline: C001-TS-1026 — Written and edited files count as used
  Given a session in which the <tool> tool <action> "out.txt" so that it holds the text "OUT-CONTENT"
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the text "OUT-CONTENT" for "out.txt"

  Examples:
    | tool  | action  |
    | Write | wrote   |
    | Edit  | edited  |
```

```gherkin
Scenario: C001-TS-1027 — A file used several times takes one of the 5 places
  Given a session in which the file tools used "f1.txt" three times and then "f2.txt" to "f5.txt" once each, then "f6.txt"
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the contents of "f2.txt" to "f6.txt" once each
  And the next request does not hold the content of "f1.txt"
```

```gherkin
Scenario: C001-TS-1028 — A file deleted since its last use is skipped
  Given a session in which the Read tool read "gone.txt" and then "kept.txt" with the text "KEPT"
  And "gone.txt" has been deleted since it was read
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the text "KEPT"
  And the next request does not mention "gone.txt"
  And the turn continues without an error result
```

```gherkin
Scenario: C001-TS-1029 — A file that grew to 50 MiB after it was read comes back as its path only
  Given a session in which the Read tool read "log.txt" of 1 000 bytes
  And "log.txt" has grown on disk to 52 428 800 bytes since it was read
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request holds the path of "log.txt" and none of its content
```

```gherkin
Scenario: C001-TS-1030 — A file whose read the permission engine denied is not re-injected
  Given a session in which a Read call for "secret.env" was denied by the deny rule "Read(./secret.env)"
  And "secret.env" holds the text "TOKEN=abc123"
  And the latest response has context size 170 000 on model "test-model-200k"
  When the compaction completes
  Then the next request does not hold the text "TOKEN=abc123"
```

### C001-REQ-1009 — Reload subdirectory project context on demand after compaction
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a file tool reads, writes or edits a file in a subdirectory of the working directory after a compaction, THE runtime SHALL load that subdirectory's project-context files again, also when they were loaded before the compaction.
- **Rationale:** RC-08 (nested CLAUDE.md files are summarised away and reload on demand); on-demand loading is C001-REQ-1110.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1009.1

#### C001-AC-1009.1 — Subdirectory project context loads again after a compaction

```gherkin
Scenario Outline: C001-TS-1031 — A subdirectory CLAUDE.md loaded before compaction is loaded again on the next file use
  Given a session with the project source enabled whose working directory holds "src/CLAUDE.md" with the text "SRC-RULES"
  And "src/CLAUDE.md" was loaded when the Read tool read "src/a.rs" before a compaction
  And the compaction has completed
  When the <tool> tool uses "src/b.rs"
  Then the next model request holds a project-context block with "SRC-RULES"

  Examples:
    | tool  |
    | Read  |
    | Write |
    | Edit  |
```

```gherkin
Scenario: C001-TS-1032 — The reloaded subdirectory context is added once per compaction
  Given a session in which "src/CLAUDE.md" with the text "SRC-RULES" was loaded again after a compaction on a Read of "src/b.rs"
  When the Read tool reads "src/c.rs"
  Then the next model request holds "SRC-RULES" exactly once
```

### C001-REQ-1010 — Record the compaction in the session transcript
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHERE session persistence is enabled, WHEN a compaction completes, THE runtime SHALL append the compact-boundary message and the summary to the session transcript.
- **Rationale:** RC-30 (a resumed session starts from the last compaction summary); the resume behaviour itself is C001-US-0903. Persistence switch per C001-US-0905.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1010.1

#### C001-AC-1010.1 — The compaction is recorded in the session transcript when persistence is on

```gherkin
Scenario: C001-TS-1033 — Boundary and summary are appended to the transcript
  Given a session with persistence enabled on model "test-model-200k" whose transcript holds 12 records
  And the latest response has context size 170 000
  When the compaction completes
  Then the transcript holds, after its first 12 records, a compact-boundary record with trigger "auto" and a record with the summary "SUMMARY-ALPHA"
```

```gherkin
Scenario: C001-TS-1034 — No transcript is written when persistence is off
  Given a session with persistence disabled on model "test-model-200k"
  And the latest response has context size 170 000
  When the compaction completes
  Then the storage directory holds no transcript file
```

```gherkin
Scenario: C001-TS-1035 — A failed compaction appends no boundary to the transcript
  Given a session with persistence enabled on model "test-model-200k" whose transcript holds 12 records
  And the latest response has context size 170 000
  And the mock answers the summary request with HTTP 400 "invalid_request_error"
  When the runtime tries to compact the conversation
  Then the transcript holds no compact-boundary record
  And the transcript holds no record with the text "SUMMARY-ALPHA"
```

### C001-REQ-1011 — Compact once when a request exceeds the context window
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the Messages API rejects a model request because the prompt exceeds the model's context window, THE runtime SHALL compact the conversation and send the request again from the compacted conversation, once for that request.
- **Rationale:** RC-08 (detection of a prompt-too-long error); RC-02. A second rejection ends the turn (C001-REQ-1013).
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1011.1

#### C001-AC-1011.1 — A context-window rejection leads to one compaction and one retry of the request

```gherkin
Scenario: C001-TS-1036 — Rejected request is compacted and sent again
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the mock rejects the next request with HTTP 400 "prompt is too long: 210000 tokens > 200000 maximum"
  And the mock answers the summary request with "SUMMARY-ALPHA" and the retried request with an end_turn response "Done."
  When the runtime handles the rejection
  Then the mock receives, after the rejected request, one summary request and then one request holding "SUMMARY-ALPHA" and none of "H1" to "H6"
  And the turn ends with a result of subtype "success" and the result text "Done."
```

```gherkin
Scenario: C001-TS-1037 — Two different requests of one turn are each compacted once
  Given a session on model "test-model-200k" in a turn with tool calls
  And the mock rejects the first request of the turn as too long, accepts its retry with a tool_use response, and rejects the continuation request as too long once
  When the runtime completes the turn
  Then the mock receives exactly 2 summary requests in that turn
  And the turn ends with a result of subtype "success"
```

### C001-REQ-1012 — Compact after the stop reason `model_context_window_exceeded`
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with the stop reason `model_context_window_exceeded`, THE runtime SHALL compact the conversation before it sends the next model request.
- **Rationale:** RC-02 (`model_context_window_exceeded` means shorten or summarise); RC-08. Incomplete tool calls of a truncated response are handled by the loop (C001-US-0102).
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1012.1

#### C001-AC-1012.1 — The stop reason model_context_window_exceeded triggers a compaction before the next request

```gherkin
Scenario: C001-TS-1038 — Compaction follows a model_context_window_exceeded stop
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the mock answers the next request with a response with stop reason "model_context_window_exceeded" and context size 150 000
  When the runtime sends the next model request of the session
  Then the mock receives a summary request before that request
  And that request holds "SUMMARY-ALPHA" and none of "H1" to "H6"
```

### C001-REQ-1013 — End the turn when the prompt stays too long
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the Messages API rejects a request for exceeding the model's context window and the runtime cannot compact for it, because the request is a summary request, a compaction already ran for that request, or the conversation holds no history before the latest user message, THEN THE runtime SHALL end the turn with a result message of subtype `error_during_execution` and terminal reason `prompt_too_long`.
- **Rationale:** F-07 terminal reason `prompt_too_long`; RC-08 foundation minimum (typed outcome at the limit). Subtype: `error_during_execution` is the error subtype of C001-REQ-0129 that fits, so `is_error` is true by C001-REQ-0131 and the result carries an errors list (C001-REQ-0128) that states the cause. For a prompt-too-long rejection this outcome takes the place of the `success`-shaped `api_error` result of C001-REQ-0225.
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1013.1

#### C001-AC-1013.1 — A prompt that stays too long ends the turn with terminal reason prompt_too_long

```gherkin
Scenario: C001-TS-1039 — Second rejection after a compaction ends the turn
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the mock rejects the next request and its retry after compaction with HTTP 400 "prompt is too long"
  When the runtime handles the second rejection
  Then the turn ends with a result of subtype "error_during_execution" whose error flag is true and whose terminal reason is "prompt_too_long"
  And the result's errors list states that the prompt is too long for the context window
  And the mock received exactly one summary request in that turn
```

```gherkin
Scenario: C001-TS-1040 — A summary request that is itself too long ends the turn
  Given a session on model "test-model-200k" whose latest response has context size 170 000
  And the mock rejects the summary request with HTTP 400 "prompt is too long"
  When the runtime handles the rejection
  Then the turn ends with a result of subtype "error_during_execution" whose error flag is true and whose terminal reason is "prompt_too_long"
  And the mock received exactly one summary request
  And the message stream holds no compact-boundary message
```

```gherkin
Scenario: C001-TS-1041 — A single oversized first prompt is not compacted
  Given a new session on model "test-model-200k" with no history
  And the developer's first prompt is a text of 900 000 characters
  And the mock rejects the request with HTTP 400 "prompt is too long"
  When the runtime handles the rejection
  Then the mock receives no summary request
  And the turn ends with a result of subtype "error_during_execution" whose error flag is true and whose terminal reason is "prompt_too_long"
  And the result is not the success-shaped "api_error" result of C001-REQ-0225
```

### C001-REQ-1014 — Stop repeated compactions that refill the window
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the context size reaches the compaction threshold in the first model response after each of 3 consecutive compactions within one turn, THEN THE runtime SHALL end the turn with a result message of subtype `error_during_execution` and terminal reason `rapid_refill_breaker` instead of compacting a fourth time.
- **Rationale:** RC-08 (auto-compaction stops after a few attempts when one tool output refills the window); F-07 terminal reason `rapid_refill_breaker`. Claude Code's exact count is not public; 3 bounds the cost at 3 summary requests per turn without progress (parity notes). Subtype as in C001-REQ-1013: `is_error` is true by C001-REQ-0131 and the errors list (C001-REQ-0128) states the cause.
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1014.1

#### C001-AC-1014.1 — Three consecutive refilling compactions end the turn with rapid_refill_breaker

```gherkin
Scenario: C001-TS-1042 — A tool output that refills the window stops after 3 compactions
  Given a session on model "test-model-200k"
  And the mock answers each continuation request with a tool_use response with context size 180 000, in which a Read result of 2 000 000 bytes refills the window
  When the runtime reaches the threshold in the first response after the third compaction of the turn
  Then the turn ends with a result of subtype "error_during_execution" whose error flag is true and whose terminal reason is "rapid_refill_breaker"
  And the result's errors list states that compaction stopped because the window refilled
  And the mock received exactly 3 summary requests in that turn
```

```gherkin
Scenario: C001-TS-1043 — Two refilling compactions followed by a response below the threshold continue the turn
  Given a session on model "test-model-200k"
  And the first responses after the first and second compactions of the turn have context size 180 000
  And the first response after the third compaction has context size 40 000 and stop reason "end_turn"
  When the runtime processes that response
  Then the turn ends with a result of subtype "success"
```

```gherkin
Scenario: C001-TS-1044 — The refill count starts again in each turn
  Given a session on model "test-model-200k" whose previous turn ended with subtype "success" after 2 refilling compactions
  And in the current turn the first response after its first compaction has context size 180 000
  When the runtime processes that response
  Then the mock receives a summary request
  And the turn does not end with terminal reason "rapid_refill_breaker"
```

### C001-REQ-1015 — End the turn when the summary request fails
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a summary request fails with a non-retryable API error or after its retries are exhausted, THEN THE runtime SHALL end the turn with the result message of C001-REQ-0225 (subtype `success`, `is_error` true, terminal reason `api_error`, a result text that describes the failure and the failure's HTTP status), without emitting a compact-boundary message.
- **Rationale:** RK-12 fallback (bounded failure, history left uncompacted); retry rules of C001-US-0205 (C001-REQ-0221, C001-REQ-0223); F-07 terminal reason `api_error`; result shape of a Messages API failure per C001-REQ-0225 and C001-REQ-0131.
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1015.1

#### C001-AC-1015.1 — A failed summary request ends the turn with api_error and no boundary

```gherkin
Scenario: C001-TS-1045 — Non-retryable failure of the summary request
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6" and whose latest response has context size 170 000
  And the mock answers the summary request with HTTP 400 "invalid_request_error"
  When the runtime handles the failure
  Then the turn ends with a result whose error flag is true and whose terminal reason is "api_error"
  And the message stream holds no compact-boundary message
  And the first request of the next turn holds "H1" to "H6"
```

```gherkin
Scenario: C001-TS-1046 — Retries of the summary request exhausted
  Given a session on model "test-model-200k" with a retry policy of 2 retries and whose latest response has context size 170 000
  And the mock answers every summary request with HTTP 529 "overloaded_error"
  When the runtime has sent the summary request 3 times
  Then the turn ends with a result whose error flag is true and whose terminal reason is "api_error"
  And the message stream holds no compact-boundary message
```

```gherkin
Scenario: C001-TS-1047 — A summary request that succeeds on its last retry completes the compaction
  Given a session on model "test-model-200k" with a retry policy of 2 retries and whose latest response has context size 170 000
  And the mock answers the first 2 summary requests with HTTP 529 "overloaded_error" and the third with "SUMMARY-ALPHA"
  When the runtime handles the third answer
  Then the message stream holds one compact-boundary message with trigger "auto"
  And the turn does not end with terminal reason "api_error"
```

### C001-REQ-1016 — Use a configured compaction threshold
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE a compaction threshold is configured in the query options or in settings, THE runtime SHALL use the configured value as the compaction threshold.
- **Rationale:** RC-08 (user-settable compaction window); the option is `compaction_threshold` (C001-IF-001 §3) and the settings key is `autoCompactWindow`, an honoured key of C001-REQ-0814, with layers and precedence per C001-CAP-08. An invalid value in a settings file is skipped with a warning like any invalid entry (C001-REQ-0817).
- **Stories:** C001-US-1004
- **Priority:** Could
- **Acceptance:** C001-AC-1016.1

#### C001-AC-1016.1 — A configured threshold replaces the default

```gherkin
Scenario Outline: C001-TS-1048 — Threshold set in the query options
  Given a session on model "test-model-200k" with the compaction threshold 150 000 in the query options
  And the mock answers the next request with a tool_use response with context size <size>
  When the runtime processes that response
  Then the mock receives <count> summary request before the continuation request

  Examples:
    | size    | count |
    | 149 999 | no    |
    | 150 000 | one   |
```

```gherkin
Scenario: C001-TS-1049 — Threshold set in the user settings file
  Given a session on model "test-model-200k" with the user source enabled and no threshold in the query options
  And the user settings file sets the compaction threshold to 120 000
  And the mock answers the next request with a tool_use response with context size 120 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request
```

```gherkin
Scenario: C001-TS-1050 — An invalid threshold in a settings file is skipped with a warning
  Given a session on model "test-model-200k" with the user source enabled and no threshold in the query options
  And the user settings file sets the compaction threshold to the string "a lot"
  And the mock answers the next request with a tool_use response with context size 160 000
  When the runtime processes that response
  Then the diagnostics channel holds a warning that names the compaction threshold key
  And the mock receives no summary request before the continuation request
```

### C001-REQ-1017 — Reject a compaction threshold below 100 000 tokens
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the compaction threshold set in the query options is below 100 000 tokens, THEN THE runtime SHALL reject the options with a typed error before the first model request.
- **Rationale:** RC-08 (minimum 100 000 tokens); constitution Principle 5; invalid options are rejected before the first request (C001-US-0110). The compaction-threshold option fails with ERR-CFG-015 (C001-IF-001 §3); an `autoCompactWindow` below the minimum in the programmatic settings fails with the typed error of C001-REQ-0821, and in a settings file it is skipped with a warning (C001-REQ-0817), because the settings format sets the minimum (C001-IF-007).
- **Stories:** C001-US-1004
- **Priority:** Could
- **Acceptance:** C001-AC-1017.1

#### C001-AC-1017.1 — A query-options threshold below 100 000 tokens is rejected before any request

```gherkin
Scenario Outline: C001-TS-1051 — Threshold below the minimum is rejected
  Given the query options set the compaction threshold to <value>
  When the developer starts the query with the prompt "Hello"
  Then the query returns a typed invalid-options error that names the compaction threshold
  And the mock receives no request

  Examples:
    | value  |
    | 99 999 |
    | 0      |
```

```gherkin
Scenario: C001-TS-1052 — Threshold of exactly 100 000 tokens is accepted
  Given a session on model "test-model-200k" with the compaction threshold 100 000 in the query options
  And the mock answers the next request with a tool_use response with context size 100 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request
```

### C001-REQ-1018 — Cap the configured threshold at the model's default
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the configured compaction threshold exceeds the default compaction threshold of the current model, THE runtime SHALL use the default compaction threshold of the current model.
- **Rationale:** "within the model's limits" (C001-US-1004); the current model can change during a session (fallback, C001-US-0203), so the cap is applied per request rather than rejected at start.
- **Stories:** C001-US-1004
- **Priority:** Could
- **Acceptance:** C001-AC-1018.1

#### C001-AC-1018.1 — A configured threshold above the model default is capped at the default

```gherkin
Scenario: C001-TS-1053 — Configured 500 000 on a 200 000-token model compacts at 167 000
  Given a session on model "test-model-200k" with the compaction threshold 500 000 in the query options
  And the mock answers the next request with a tool_use response with context size 167 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request
```

```gherkin
Scenario: C001-TS-1054 — The cap follows a switch to a smaller fallback model
  Given a session with primary model "test-model-1m", fallback model "test-model-200k" and the compaction threshold 300 000 in the query options
  And the session has switched to "test-model-200k"
  And the mock answers the next request with a tool_use response with context size 170 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request
```

```gherkin
Scenario Outline: C001-TS-1055 — Configured value at and just above the model default
  Given a session on model "test-model-200k" with the compaction threshold <configured> in the query options
  And the mock answers the next request with a tool_use response with context size 167 000
  When the runtime processes that response
  Then the next request the mock receives is a summary request

  Examples:
    | configured |
    | 167 000    |
    | 167 001    |
```

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
