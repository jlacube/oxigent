---
id: "C001-CAP-10"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Context compaction"
---
# C001-CAP-10 — Acceptance criteria and scenarios

Test setup shared by every scenario of this file:

- The **mock model client** is the mocked model client of ideation §8. It returns scripted
  responses, each with a scripted stop reason and scripted usage, and records every request it
  receives in order. A **summary request** is a recorded request that carries the runtime's
  compaction prompt. Unless a scenario says otherwise, the mock answers every summary request with
  the summary text `SUMMARY-ALPHA`.
- "A response with context size N" means a response whose usage sums to N tokens over the four
  counts named at the top of `requirements.md`.
- Model IDs: `test-model-200k` is listed in the model capability table with a context window of
  200 000 tokens (default threshold 167 000), `test-model-1m` with 1 000 000 tokens (default
  threshold 967 000); `gateway/unlisted-model` is not listed.
- Session persistence is off unless a scenario turns it on; the storage directory is a fresh
  temporary directory.
- Earlier history messages hold the marker texts `H1`, `H2`, … so that a scenario can check
  whether they are still sent.

## C001-REQ-1001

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

## C001-REQ-1002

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

## C001-REQ-1003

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

## C001-REQ-1004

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

## C001-REQ-1005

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

## C001-REQ-1006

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

## C001-REQ-1007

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

## C001-REQ-1008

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

## C001-REQ-1009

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

## C001-REQ-1010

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

## C001-REQ-1011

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

## C001-REQ-1012

#### C001-AC-1012.1 — The stop reason model_context_window_exceeded triggers a compaction before the next request

```gherkin
Scenario: C001-TS-1038 — Compaction follows a model_context_window_exceeded stop
  Given a session on model "test-model-200k" whose history holds the messages "H1" to "H6"
  And the mock answers the next request with a response with stop reason "model_context_window_exceeded" and context size 150 000
  When the runtime sends the next model request of the session
  Then the mock receives a summary request before that request
  And that request holds "SUMMARY-ALPHA" and none of "H1" to "H6"
```

## C001-REQ-1013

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

## C001-REQ-1014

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

## C001-REQ-1015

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

## C001-REQ-1016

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

## C001-REQ-1017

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

## C001-REQ-1018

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

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-1001 | TS-1001 | TS-1002 | TS-1003 | TS-1045 | n/a | TS-1004 | TS-1042 |
| C001-REQ-1002 | TS-1005 | TS-1006, TS-1008 | TS-1007 | n/a: every model ID resolves to a listed or the fallback window; no failure path | n/a | n/a: the threshold is a value of the current model | n/a: an unknown model ID only lowers the threshold (TS-1006) |
| C001-REQ-1003 | TS-1009 | TS-1010 | TS-1011 | TS-1045 | n/a | TS-1004 | n/a: summary wording is model output; prompt quality is measured by C001-NFR-016 |
| C001-REQ-1004 | TS-1012 | TS-1014 | n/a: no numeric limit in the requirement | TS-1013 | n/a | n/a: one compaction runs at a time per session | n/a: status messages carry no caller input |
| C001-REQ-1005 | TS-1015 | TS-1016 | n/a: no numeric limit beyond C001-REQ-1001 (TS-1003) | TS-1045 | n/a | n/a: one compaction runs at a time per session | n/a: the boundary carries no caller input |
| C001-REQ-1006 | TS-1017 | TS-1018 | n/a: no limit in the requirement | n/a: the prompt is built from in-memory configuration; no failure path | n/a | n/a: one compaction runs at a time per session | n/a: configuration comes from the developer |
| C001-REQ-1007 | TS-1019 | TS-1020 | n/a: no size limit in the requirement | TS-1021 | TS-1022 | n/a: one compaction runs at a time per session | n/a: project-context files are the user's own files; trust of settings is C001-CAP-08 |
| C001-REQ-1008 | TS-1023 | TS-1026 | TS-1024, TS-1025 | TS-1028 | TS-1030 | TS-1027 | TS-1029 |
| C001-REQ-1009 | TS-1031 | TS-1031 | n/a: no limit in the requirement | TS-1130 | n/a | TS-1032 | TS-1124 |
| C001-REQ-1010 | TS-1033 | TS-1034 | n/a: no limit in the requirement | TS-1035 | n/a | n/a: one compaction runs at a time per session; concurrent transcript writes are C001-CAP-09 | n/a: records carry runtime output only |
| C001-REQ-1011 | TS-1036 | TS-1037 | TS-1039 | TS-1039 | n/a | TS-1039 | TS-1041 |
| C001-REQ-1012 | TS-1038 | TS-1016 | n/a: no limit in the requirement | TS-1045 | n/a | n/a: one response at a time per session | n/a: the stop reason comes from the API |
| C001-REQ-1013 | TS-1039 | TS-1040 | TS-1041 | TS-1039 | n/a | TS-1039 | TS-1041 |
| C001-REQ-1014 | TS-1042 | TS-1044 | TS-1043 | TS-1042 | n/a | TS-1044 | TS-1042 |
| C001-REQ-1015 | TS-1045 | TS-1046 | TS-1047 | TS-1045 | n/a | n/a: retry sequencing is C001-CAP-02 | n/a: failure comes from the API |
| C001-REQ-1016 | TS-1048 | TS-1049 | TS-1048 | TS-1050 | n/a | n/a: read once per request | TS-1050 |
| C001-REQ-1017 | TS-1051 | TS-1052 | TS-1051, TS-1052 | TS-1051 | n/a | n/a: validated once before the first request | TS-1051 |
| C001-REQ-1018 | TS-1053 | TS-1054 | TS-1055 | n/a: capping has no failure path | n/a | TS-1054 | n/a: an oversized value is capped (TS-1053) |

Notes on the n/a cells:

- **authorization** (n/a without text): compaction is not gated by the permission engine or by
  any role; summary requests use the session's credential. The rows with a scenario check that
  re-injection does not bypass a settings source (TS-1022) or a denied read (TS-1030).
- TS-1130 and TS-1124 are defined in
  [CAP-11 acceptance](../CAP-11-system-prompt-and-project-context/acceptance.md); they apply to
  C001-REQ-1009 because it reuses the on-demand loading of C001-REQ-1110.
