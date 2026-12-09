---
capability: query-api-and-agent-loop
inventory_only: false
updated: 2026-12-09
---
# CAP-query-api-and-agent-loop — Living specification

## Requirements

### C001-REQ-0101 — Deliver a session's messages on one ordered stream
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer starts a query with `query()` or opens a `Client` session, THE SDK SHALL deliver every message of that session on one asynchronous message stream (a Rust `Stream`) in the order in which it produces the messages.
- **Rationale:** F-04 kept as a Rust `Stream`; F-01 replaced by an in-process event stream (C001-DEC-005); `Client` per C001-DEC-002; RC-03.
- **Stories:** C001-US-0101, C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0101.1

#### C001-AC-0101.1 — Every message of a session arrives on one stream in production order
```gherkin
@mock-model
Scenario: C001-TS-01001 — One-shot query yields init, assistant and result in order
  Given the mock model client scripts response 1: text "Hello" with stop reason "end_turn"
  When the developer runs query() with the prompt "Say hello" and collects the stream
  Then the stream yields exactly 3 messages
  And message 1 is the system init message, message 2 is the assistant message "Hello" and message 3 is the result message
```
```gherkin
@mock-model
Scenario: C001-TS-01002 — A Client session delivers two turns on the same stream
  Given a Client session whose first turn "Question 1" has ended with its result message
  And the mock model client scripts response 2: text "Answer 2" with stop reason "end_turn"
  When the developer sends the user message "Question 2"
  Then the same message stream yields the assistant message "Answer 2" after the first result message
  And the stream then yields the second result message
```

### C001-REQ-0102 — Run the agent loop without an agent subprocess
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT start a subprocess to run the agent loop or to send a model request.
- **Rationale:** C001-CON-01, C001-DEC-003, C001-NG-01; F-01 replaced (C001-DEC-005); C001-SC-02. Tool subprocesses (C001-CAP-05) and the key helper (C001-REQ-0207) are not agent subprocesses.
- **Stories:** C001-US-0101
- **Priority:** Must
- **Acceptance:** C001-AC-0102.1

#### C001-AC-0102.1 — No subprocess is started for the loop or for model requests
```gherkin
@mock-model
Scenario: C001-TS-01003 — A tool-using query starts no child process
  Given the process's OS-version lookup has completed (C001-REQ-1115)
  And the mock model client scripts response 1: an "echo" call with text "ping" and stop reason "tool_use"
  And response 2: text "pong" with stop reason "end_turn"
  When the developer runs query() with the prompt "Ping" while the test samples the child processes of the test process every 10 ms
  Then no sample contains a child process
  And the result message has subtype "success"
```
```gherkin
Scenario: C001-TS-01004 — The real model client talks HTTP in-process
  Given the process's OS-version lookup has completed (C001-REQ-1115)
  And the base URL points to a local mock Messages API server that answers with text "Hi" and stop reason "end_turn"
  When the developer runs query() with the prompt "Hi" while the test samples the child processes of the test process every 10 ms
  Then no sample contains a child process
  And the mock server received exactly 1 request on the path "/v1/messages"
```

> **Erratum E-001 (2026-12-09, after the archive of CHG-001):**
> - **Change:** in C001-TS-01003 and C001-TS-01004, the Given "the process's OS-version lookup has completed" is
>   added.
> - **Why:** since D-066, the first preset session start of a process runs the OS-version lookup, a child start
>   allowed by C001-REQ-1113 (`cmd /D /C ver`, `sw_vers -productVersion`). The scenarios therefore failed whenever
>   they were the first in their test process (PR #16, ci 48362859119, Windows leg).
> - **Unchanged:** the intent, that the loop and the model client start no process.
> - **Decision:** P-01, "Erratum + test fix on PR #16 (Recommended)", 2026-12-09. Mailbox impl-0092 and cnd-0088.
>   The archived acceptance file of CHG-001 is left unchanged.

### C001-REQ-0103 — End a one-shot query's stream after its result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the turn of a query started with `query()` produces its result message, THE SDK SHALL end the message stream after that result message without an error item, whether the result reports success or an error.
- **Rationale:** Story C001-US-0101 asks for a Rust mapping of the F-04 failed-run contract under constitution Principle 5: the result message is the one in-band report of the outcome (C001-REQ-0131); typed errors cover failures outside it (C001-REQ-0144).
- **Parity note:** The reference yields the error result and then throws an error carrying the failure text (F-04); here the stream ends normally and the consumer reads the subtype and `is_error`.
- **Stories:** C001-US-0101
- **Priority:** Must
- **Acceptance:** C001-AC-0103.1

#### C001-AC-0103.1 — The query stream ends without an error item right after the result message
```gherkin
@mock-model
Scenario Outline: C001-TS-01005 — The stream ends without an error item after a <subtype> result
  Given the mock model client is scripted for the case "<case>"
  When the developer runs query() with the prompt "Go" and polls the stream to its end
  Then the last item before the end of the stream is a result message with subtype "<subtype>" and is_error <is_error>
  And the stream yields no error item

  Examples:
    | case                                             | subtype                | is_error |
    | response 1 text "Done" with stop "end_turn"      | success                | false    |
    | max-turns limit 1, response 1 an "echo" call     | error_max_turns        | true     |
    | response 1 with stop reason "future_reason"      | error_during_execution | true     |
```

### C001-REQ-0104 — Run requested tool calls and continue the turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `tool_use`, THE SDK SHALL run the tool calls of that response and send their results to the model in the turn's next model request.
- **Rationale:** RC-02 loop contract; F-04 per-turn model. Each call first passes input validation and the permission engine (C001-REQ-0305). One model request with the SDK-side work it triggers is the agent step of NFR-D-02 (ideation G-6).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0104.1

#### C001-AC-0104.1 — Tool calls of a tool_use response run and their results go into the next request
```gherkin
@mock-model
Scenario: C001-TS-01006 — An echo call runs and its result reaches request 2
  Given the mock model client scripts response 1: an "echo" call "toolu_01" with text "ping" and stop reason "tool_use"
  And response 2: text "Got pong" with stop reason "end_turn"
  When the developer runs query() with the prompt "Ping the tool"
  Then the "echo" handler ran exactly once with the text "ping"
  And request 2 ends with a user message holding a tool result for "toolu_01" with the text "ping"
  And the result message has subtype "success" and reports 2 model requests
```
```gherkin
@mock-model
Scenario: C001-TS-01007 — Three tool rounds run before the model ends the turn
  Given the mock model client scripts responses 1 to 3 as one "echo" call each with stop reason "tool_use"
  And response 4: text "All done" with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo three times"
  Then the "echo" handler ran exactly 3 times
  And the result message reports 4 model requests and the result text "All done"
```
```gherkin
@mock-model
Scenario: C001-TS-01008 — A call refused by the permission engine is not run
  Given a deny rule "echo" replaces the allow rule "echo"
  And the mock model client scripts response 1: an "echo" call "toolu_02" with stop reason "tool_use", and response 2: text "Denied" with stop reason "end_turn"
  When the developer runs query() with the prompt "Ping the tool"
  Then the "echo" handler did not run
  And request 2 holds an error tool result for "toolu_02"
  And the result message lists one permission denial for "echo"
```

### C001-REQ-0105 — Answer every tool call once, in one user message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL answer the tool calls of a model response with exactly one tool result per call, each referencing its call's ID, all in one user message and in the order of the calls in the response.
- **Rationale:** RC-02 (one `tool_result` per `tool_use` block, in one user message). The order holds when calls run concurrently (C001-REQ-0318).
- **Stories:** C001-US-0102, C001-US-0304
- **Priority:** Must
- **Acceptance:** C001-AC-0105.1

#### C001-AC-0105.1 — One tool result per call, in call order, in one user message
```gherkin
@mock-model
Scenario: C001-TS-01009 — Three calls get three results in one user message
  Given the mock model client scripts response 1: "echo" calls "toolu_A", "toolu_B" and "toolu_C" with stop reason "tool_use"
  And response 2: text "Done" with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo A, B and C"
  Then the last message of request 2 is one user message with exactly 3 tool results
  And the tool results reference "toolu_A", "toolu_B" and "toolu_C" in that order
```
```gherkin
@mock-model
Scenario: C001-TS-01010 — Result order holds when concurrent calls finish out of order
  Given the mock model client scripts response 1: "slow_echo" calls "toolu_A" waiting 300 ms, "toolu_B" waiting 10 ms and "toolu_C" waiting 100 ms
  And response 2: text "Done" with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo slowly"
  Then the tool results in request 2 reference "toolu_A", "toolu_B" and "toolu_C" in that order
```
```gherkin
@mock-model
Scenario: C001-TS-01011 — A call with invalid input still gets its own result
  Given the mock model client scripts response 1: "echo" calls "toolu_A" with text "a", "toolu_B" with input {"text": 7} and "toolu_C" with text "c"
  And response 2: text "Done" with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo three"
  Then request 2 holds exactly 3 tool results in the order "toolu_A", "toolu_B", "toolu_C"
  And only the result for "toolu_B" has the error flag set
```

### C001-REQ-0106 — End the turn when the model ends it
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `end_turn` or `stop_sequence`, THE SDK SHALL end the turn with a result message of subtype `success` and terminal reason `completed`.
- **Rationale:** RC-02. An empty `end_turn` after tool results also ends the turn; the SDK does not resend the same request (RC-02).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0106.1

#### C001-AC-0106.1 — end_turn and stop_sequence end the turn with success and completed
```gherkin
@mock-model
Scenario Outline: C001-TS-01012 — Stop reason <stop> ends the turn
  Given the mock model client scripts response 1: text "Finished" with stop reason "<stop>"
  When the developer runs query() with the prompt "Finish"
  Then the result message has subtype "success", terminal reason "completed" and stop reason "<stop>"
  And the mock model client received exactly 1 request

  Examples:
    | stop          |
    | end_turn      |
    | stop_sequence |
```
```gherkin
@mock-model
Scenario: C001-TS-01013 — An empty end_turn after tool results ends the turn without a resend
  Given the mock model client scripts response 1: an "echo" call with stop reason "tool_use"
  And response 2: no content blocks with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo"
  Then the result message has subtype "success" and terminal reason "completed"
  And the mock model client received exactly 2 requests
```

### C001-REQ-0107 — Stop on a truncated response without running its tool calls
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `max_tokens`, THE SDK SHALL end the turn with a result message of subtype `success`, terminal reason `completed` and stop reason `max_tokens`, without running any tool call of that response.
- **Rationale:** RC-02 (`max_tokens` means truncated; an incomplete `tool_use` is not run). Calls left without a result get one per C001-REQ-0138.
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0107.1
- **Open items:** The reference may also report the assistant-message error `max_output_tokens` (F-07); to be checked against the opt-in differential oracle (C001-DEC-003).

#### C001-AC-0107.1 — max_tokens ends the turn and runs no tool call of that response
```gherkin
@mock-model
Scenario: C001-TS-01014 — A truncated response with a tool call ends the turn
  Given the mock model client scripts response 1: text "Let me" and an "echo" call "toolu_01" with stop reason "max_tokens"
  When the developer runs query() with the prompt "Echo"
  Then the "echo" handler did not run
  And the result message has subtype "success", terminal reason "completed" and stop reason "max_tokens"
  And the mock model client received exactly 1 request
```
```gherkin
@oracle
Scenario: C001-TS-01015 — max_tokens outcome matches the reference
  Given the SDK and the oracle use the same model and the same recording gateway as base URL
  And the gateway sets max_tokens to 16 in every model request of both sides before it forwards the request
  And in this mode the gateway also removes the thinking parameter from every model request of both sides before it forwards the request
  When both run the prompt "Write a 500-word essay about rivers"
  Then the SDK's result subtype, terminal reason and stop reason equal the oracle's
  And any assistant-message error that the oracle reports is recorded as a match or as a parity note
```
TS-01015 applies P-01's answers to Q-d054-01 (questions-log Round 49: the gateway rewrites
max_tokens on both sides) and Q-d054-02 (Round 52, "Gateway drops thinking"): a thinking budget is
at least 1024 tokens, so a request that kept it with max_tokens 16 would be rejected by the API.
Precondition: the gateway records, for each side, a response with the stop reason `max_tokens`.
When it records none for a side, the outcome is "precondition not reached" with the gateway record,
not a match and not a parity note (the driver rule of SW-C-04).

### C001-REQ-0108 — Continue a paused turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `pause_turn`, THE SDK SHALL send a further model request whose conversation ends with the paused response's content unchanged.
- **Rationale:** RC-02 (a server-side tool loop hit its iteration limit; server-side WebSearch, C001-CAP-06). Each continuation is a model request, so the max-turns limit and the budget bound it (C001-REQ-0132, C001-REQ-0133).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0108.1
- **Open items:** RC-02 recommends a retry cap for `pause_turn`; the reference's cap is not documented in C001-R-003, so this slice bounds continuations through C001-REQ-0132 and C001-REQ-0133 only.

#### C001-AC-0108.1 — pause_turn sends a continuation with the paused content unchanged
```gherkin
@mock-model
Scenario: C001-TS-01016 — A paused server-tool response is continued
  Given the mock model client scripts response 1: a "server_tool_use" block "srvtoolu_01" and text "Searching" with stop reason "pause_turn"
  And response 2: text "Found it" with stop reason "end_turn"
  When the developer runs query() with the prompt "Search the web"
  Then request 2 ends with an assistant message whose content is byte-identical to the content of response 1
  And the result message has subtype "success" and result text "Found it"
```
```gherkin
@mock-model
Scenario: C001-TS-01017 — Continuations are bounded by the max-turns limit
  Given a max-turns limit of 2
  And the mock model client scripts responses 1 and 2 with stop reason "pause_turn"
  When the developer runs query() with the prompt "Search the web"
  Then the result message has subtype "error_max_turns"
  And the mock model client received exactly 2 requests
```

### C001-REQ-0109 — End the turn on a refusal with no fallback left
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `refusal` and no untried fallback model remains (C001-REQ-0214), THE SDK SHALL end the turn with a result message of subtype `success`, terminal reason `completed` and stop reason `refusal`.
- **Rationale:** RC-02 (`refusal` carries stop details and can be retried on a fallback model); RC-06.
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0109.1

#### C001-AC-0109.1 — A refusal without an untried fallback ends the turn with stop reason refusal
```gherkin
@mock-model
Scenario: C001-TS-01018 — Refusal with no fallback model configured
  Given no fallback model is set
  And the mock model client scripts response 1: no content blocks with stop reason "refusal"
  When the developer runs query() with the prompt "Do something refused"
  Then the result message has subtype "success", terminal reason "completed" and stop reason "refusal"
  And the mock model client received exactly 1 request
```
```gherkin
@mock-model
Scenario: C001-TS-01019 — Refusal after the only fallback was tried
  Given the model "model-a" with the fallback list ["model-b"]
  And the mock model client scripts a refusal for request 1 and for request 2
  When the developer runs query() with the prompt "Do something refused"
  Then request 1 names "model-a" and request 2 names "model-b"
  And the result message has stop reason "refusal" and terminal reason "completed"
```

### C001-REQ-0110 — Reject an unknown stop reason
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a model response ends with a stop reason that the SDK does not know, THEN THE SDK SHALL end the turn with a result message of subtype `error_during_execution` whose errors list names that stop reason.
- **Rationale:** The forward-compatibility rules of F-06 apply to messages the SDK emits, not to loop control: with an unknown stop reason the SDK cannot tell whether to continue. `model_context_window_exceeded` is a known stop reason, handled by C001-CAP-10 (RC-08). The result carries no terminal reason (C001-REQ-0145).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0110.1

#### C001-AC-0110.1 — An unknown stop reason ends the turn with error_during_execution naming it
```gherkin
@mock-model
Scenario Outline: C001-TS-01020 — Stop reason "<stop>" is unknown
  Given the mock model client scripts response 1: an "echo" call with stop reason "<stop>"
  When the developer runs query() with the prompt "Go"
  Then the result message has subtype "error_during_execution" and is_error true
  And its errors list contains the text "<stop>"
  And it carries no terminal reason
  And the "echo" handler did not run and the mock model client received exactly 1 request

  Examples:
    | stop          |
    | future_reason |
    | TOOL_USE      |
```

### C001-REQ-0111 — Start a turn for a message sent while idle
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE a `Client` session is open and no turn runs, WHEN the developer sends a user message, THE SDK SHALL start a new turn with that message.
- **Rationale:** F-05 streaming input as an idiomatic `Client` (C001-DEC-002); RC-03.
- **Stories:** C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0111.1

#### C001-AC-0111.1 — A message sent to an idle Client starts a new turn
```gherkin
@mock-model
Scenario: C001-TS-01021 — A follow-up message starts turn 2
  Given a Client session whose first turn has ended with its result message
  And the mock model client scripts response 2: text "Second answer" with stop reason "end_turn"
  When the developer sends the user message "Second question"
  Then request 2 ends with the user message "Second question"
  And the stream yields a second result message with result text "Second answer"
```
```gherkin
@mock-model
Scenario: C001-TS-01022 — The first message after opening starts the first turn
  Given a Client session that was just opened and has emitted only its init message
  When the developer sends the user message "First question"
  Then request 1 ends with the user message "First question"
  And the stream yields a result message for that turn
```

### C001-REQ-0112 — Deliver a message sent during a turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE a turn of a `Client` session runs, WHEN the developer sends a user message, THE SDK SHALL include that message in the turn's next model request, after the tool calls of the current model response have finished.
- **Rationale:** F-05 and RC-09 (a message sent while tools run reaches the model after those tool calls finish, within the same turn).
- **Stories:** C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0112.1

#### C001-AC-0112.1 — A message sent while tools run reaches the next request of the same turn
```gherkin
@mock-model
Scenario: C001-TS-01023 — A message sent during a tool call joins request 2
  Given a Client turn in which response 1 is a "slow_echo" call waiting 500 ms with stop reason "tool_use"
  And response 2 is text "Checked both" with stop reason "end_turn"
  When the developer sends the user message "Also check B" while the "slow_echo" handler runs
  Then request 2 was sent after the "slow_echo" handler returned
  And request 2 holds the "slow_echo" tool result followed by the user text "Also check B"
  And the turn ends with exactly one result message
```
```gherkin
@mock-model
Scenario: C001-TS-01024 — Two messages sent during a tool call keep their order
  Given a Client turn in which response 1 is a "slow_echo" call waiting 500 ms with stop reason "tool_use"
  When the developer sends the user messages "M1" and then "M2" from two tasks while the handler runs, "M1" first
  Then request 2 holds the user text "M1" before the user text "M2"
```

### C001-REQ-0113 — Start a new turn for undelivered messages
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn ends while user messages sent during it have not reached the model, THE SDK SHALL start a new turn with those messages.
- **Rationale:** F-05 (if the turn ends first, a new turn starts); F-15 and RC-09 (messages queued before an interrupt are sent afterwards). Closing the session overrides this (C001-REQ-0142).
- **Stories:** C001-US-0103, C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0113.1

#### C001-AC-0113.1 — Messages that missed the ending turn start a new turn
```gherkin
@mock-model
Scenario: C001-TS-01025 — A message sent during a final streamed response starts turn 2
  Given a Client turn in which response 1 streams text "Answer" over 300 ms with stop reason "end_turn"
  And response 2 is text "Follow-up answer" with stop reason "end_turn"
  When the developer sends the user message "Follow-up" while response 1 streams
  Then the first result message is followed by a second turn whose request 2 ends with the user message "Follow-up"
  And the second result message lists the message ID of "Follow-up"
```
```gherkin
@mock-model
Scenario: C001-TS-01026 — A message queued before an interrupt is sent afterwards
  Given a Client turn in which a "slow_echo" call waiting 60 000 ms runs
  And the developer has sent the user message "After interrupt" during that call
  When the developer interrupts the turn
  Then the interrupted turn ends with a result message with terminal reason "aborted_tools"
  And a new turn starts whose request ends with the user message "After interrupt"
```

### C001-REQ-0114 — Match results to the messages they answer
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL list in each result message the message IDs of the user messages that the turn answered.
- **Rationale:** F-05 (`uuid` on the sent message, `user_message_uuids` on the result).
- **Stories:** C001-US-0103, C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0114.1

#### C001-AC-0114.1 — Each result lists the message IDs of the user messages its turn answered
```gherkin
@mock-model
Scenario: C001-TS-01027 — A one-message turn lists that message
  Given a Client session
  When the developer sends the user message "Hi" with message ID "11111111-1111-4111-8111-111111111111"
  Then the result message of that turn lists exactly the message ID "11111111-1111-4111-8111-111111111111"
```
```gherkin
@mock-model
Scenario: C001-TS-01028 — A turn that took a mid-turn message lists both messages
  Given a Client turn started by the user message "U1" in which a "slow_echo" call waiting 500 ms runs
  When the developer sends the user message "U2" while the handler runs
  Then the result message of that turn lists the message IDs of "U1" and "U2"
```
```gherkin
@mock-model
Scenario: C001-TS-01029 — A one-shot query lists its prompt message
  Given the mock model client scripts response 1: text "Ok" with stop reason "end_turn"
  When the developer runs query() with the prompt "Hello"
  Then the result message lists exactly one message ID, the ID of the prompt's user message
```

### C001-REQ-0115 — Send image content of user messages
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a user message sent to a `Client` contains an image given as base64 data with media type `image/png`, `image/jpeg`, `image/gif` or `image/webp`, THE SDK SHALL send that image to the model as an image content block of that user message.
- **Rationale:** F-05 (image input through Messages API content blocks with a base64 source). The media type is a value of the closed `ImageMediaType` enum of the user-input type (C001-IF-001 §2), so an image of another media type cannot be given to the SDK; a later release can add a variant (C001-REQ-0122). Invalid image data: C001-REQ-0153.
- **Stories:** C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0115.1

#### C001-AC-0115.1 — Base64 images of the four supported types reach the model as image blocks
```gherkin
@mock-model
Scenario Outline: C001-TS-01030 — A <media_type> image is sent as an image block
  Given a Client session
  When the developer sends a user message with the text "Describe this" and a base64 image of media type "<media_type>" and data "<data>"
  Then the last user message of the next request holds the text block "Describe this" followed by an image block
  And the image block has source type "base64", media type "<media_type>" and data "<data>" unchanged

  Examples:
    | media_type | data             |
    | image/png  | iVBORw0KGgoAAAAN |
    | image/jpeg | /9j/4AAQSkZJRgAB |
    | image/gif  | R0lGODlhAQABAIAA |
    | image/webp | UklGRiQAAABXRUJQ |
```
```gherkin
Scenario: C001-TS-01101 — A media type outside the closed enum cannot be given
  Given a compile-fail test in a crate outside the workspace that builds a user-input image with the media type "image/bmp" as an ImageMediaType value
  When the compile-fail test suite runs
  Then the compiler rejects the code because ImageMediaType has no such variant
```

### C001-REQ-0116 — Represent messages as one typed enum
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL represent every message it produces as a variant of one public message enum with variants for assistant messages, user messages including tool results, system messages, stream events and result messages, where system messages have the subtypes init, status, compact boundary and the subtypes that C001-REQ-0222 (API retry) and C001-US-0708 (permission denied) require.
- **Rationale:** F-06 kept as Rust types (C001-DEC-005, C001-DEC-008); the types live in the protocol layer, crate `oxigent-protocol`, without I/O (ideation §8, Q-names-02). Status and compact-boundary content: C001-CAP-07, C001-CAP-10.
- **Parity note:** The reference union has 40 members (F-06); the long tail (F-23, rate-limit events of F-29, F-40) is later.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0116.1

#### C001-AC-0116.1 — Every produced message is a variant of the one public message enum
```gherkin
@mock-model
Scenario: C001-TS-01031 — A tool-using session matches exhaustively on the message enum
  Given partial messages are enabled and response 1 is an "echo" call, response 2 text "Done"
  When the developer runs query() and matches each message on the public message enum with one arm per variant and the unknown-message arm
  Then the arms hit are system init, stream event, assistant, user with tool result and result
  And the unknown-message arm is never hit
```
```gherkin
Scenario Outline: C001-TS-01032 — The system subtype <subtype> has its own variant
  Given a JSON fixture of a system message with subtype "<subtype>" taken from the documented message format
  When the test deserialises the fixture into the public message enum
  Then the value is the system variant with the <subtype> subtype, not the unknown-message variant

  Examples:
    | subtype           |
    | init              |
    | status            |
    | compact_boundary  |
    | api_retry         |
    | permission_denied |
```

### C001-REQ-0117 — Tolerate unknown message kinds and fields
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the SDK deserialises a message from JSON that has an unknown type, subtype or field, THE SDK SHALL return a message value instead of an error, using the unknown-message variant that holds the raw JSON for an unknown message type or subtype, and the unknown user content block that holds the raw JSON of the tool-result block for a tool-result content item of unknown type.
- **Rationale:** F-06 forward-compatibility rules (unknown values and fields are tolerated); explicit unknown-variant fallback (ideation §8, C001-R-002). A tool-result content item has no unknown variant of its own, so the whole tool-result block is kept as the unknown user content block: recorded as built in Q-serdeasbuilt-01 (10-spec questions-log Round 19, hand-off §4 item 3; C001-IF-002 §1). Which unknown fields a message keeps: C001-REQ-0118.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0117.1

#### C001-AC-0117.1 — Unknown types, subtypes and fields deserialise to a message value
```gherkin
Scenario Outline: C001-TS-01033 — JSON with <unknown> deserialises without an error
  Given the JSON fixture <fixture>
  When the test deserialises it into the public message enum
  Then deserialisation returns a message value and no error
  And the value is <expected>

  Examples:
    | unknown         | fixture                                                                 | expected                                                       |
    | a new type      | {"type":"future_type","uuid":"u1","session_id":"s1","x":1}               | the unknown-message variant holding JSON equal to the fixture  |
    | a new subtype   | {"type":"system","subtype":"future_subtype","uuid":"u1","session_id":"s1"} | the unknown-message variant holding JSON equal to the fixture  |
    | a new field     | a valid assistant message JSON with the added field "future_field": true | the assistant variant whose known fields equal the fixture's   |
    | a new tool-result content item | a valid user message JSON whose content holds the block {"type":"tool_result","tool_use_id":"toolu_1","content":[{"type":"future_item","x":1}]} | the user variant whose content holds UserContentBlock::Unknown holding JSON equal to that whole tool_result block |
```

### C001-REQ-0118 — Round-trip messages through JSON
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL serialise every message to JSON such that deserialising that JSON returns an equal message, where a message deserialised from JSON keeps the unknown fields of its message-level objects (C001-IF-002 §1) and drops the unknown fields of its nested content blocks and `Usage`, `ModelUsage`, `ImageSource`, `ToolResultBlock`, `CompactMetadata` and `PermissionDenial` values.
- **Rationale:** The CLI app's JSON-lines stream carries the protocol types (C001-DEC-010); it is no wire-format promise towards Claude Code (C001-CON-09, C001-NG-02). Scope recorded as built in Q-serdeasbuilt-01 (10-spec questions-log Round 19, hand-off §4 item 1): a lossless trip of nested values would need catch-all fields on every nested type (the rejected option). Values held as raw JSON (the unknown-message variant, unknown content blocks, a tool-result block with an unknown content item, C001-REQ-0117) round-trip unchanged.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0118.1

#### C001-AC-0118.1 — Serialising and deserialising any message returns an equal message
```gherkin
Scenario: C001-TS-01034 — Generated messages of every variant round-trip
  Given a property-based generator that produces messages of every variant and subtype of the public message enum
  When the test serialises 10 000 generated messages to JSON and deserialises each result
  Then every deserialised message equals its original
```
```gherkin
Scenario: C001-TS-01035 — Unknown variants and non-ASCII text round-trip
  Given an unknown-message value holding {"type":"future_type","n":1} and an assistant message with the text "Grüße 👋" and an empty text block
  When the test serialises each value to JSON and deserialises it again
  Then each deserialised value equals its original
```
```gherkin
Scenario Outline: C001-TS-01110 — An unknown field on <place> is <outcome> on the JSON round trip
  Given a valid assistant message JSON with the added field "future_field": true on <place>
  When the test deserialises it into the public message enum and serialises the value to JSON again
  Then the written JSON <written>
  And every known field of the written JSON equals the fixture's

  Examples:
    | place                                         | outcome | written                                                      |
    | the message object                            | kept    | holds "future_field": true on the message object             |
    | the inner API message object "message"        | kept    | holds "future_field": true on the "message" object           |
    | its text content block                        | dropped | has no "future_field" in the text content block              |
    | its "usage" object                            | dropped | has no "future_field" in the "usage" object                  |
```
```gherkin
Scenario Outline: C001-TS-01111 — The <type> message writes <field> as null when it is None
  Given a <type> message whose <field> is None, built with <other_none>
  When the test serialises it with Message::to_json
  Then the top-level JSON object holds the field "<field>" with the value null
  And the JSON <other_json>
  And the JSON is valid against the message schema of C001-IF-003
  And deserialising the JSON returns a message equal to the original

  Examples:
    | type          | field              | other_none                    | other_json                          |
    | assistant     | parent_tool_use_id | error None                    | has no field "error"                |
    | user          | parent_tool_use_id | is_synthetic false            | holds "is_synthetic": false         |
    | stream-event  | parent_tool_use_id | the event {"type":"ping"}     | holds "event": {"type":"ping"}      |
    | system status | status             | permission_mode None          | has no field "permission_mode"      |
```

### C001-REQ-0119 — Start every session with an init message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query or `Client` session starts, THE SDK SHALL emit as the session's first message a system init message carrying the session ID, the working directory, the model ID in use, the permission mode, the names of the available tools, the credential source (C001-REQ-0205) and the SDK version.
- **Rationale:** F-06 init fields; F-03 credential source. Session ID semantics: C001-CAP-09.
- **Parity note:** The reference init also lists MCP servers, slash commands, skills, plugins, agents, output style, betas and a capabilities array (later features) and reports `claude_code_version`; here the SDK version takes its place.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0119.1

#### C001-AC-0119.1 — The first message is a system init with the listed fields
```gherkin
@mock-model
Scenario: C001-TS-01036 — Init of a one-shot query carries the session facts
  Given the working directory "<tmp>/proj", no model set, permission mode "default", the default tool set and the custom tool "echo"
  When the developer runs query() with the prompt "Hi"
  Then the first message is a system init message
  And it carries the session ID, the working directory "<tmp>/proj", the default model ID of the model table and the permission mode "default"
  And its tool names are Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch and echo
  And its credential source names the API-key option and its SDK version equals the version of the crate "oxigent"
```
```gherkin
@mock-model
Scenario: C001-TS-01037 — A Client session emits init before its first turn
  Given no user message has been sent
  When the developer opens a Client session
  Then the stream yields the system init message as its first item before any user message is sent
```

### C001-REQ-0120 — Identify every message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give every message it produces the session ID and a message ID (a UUID) that is unique within the session.
- **Rationale:** F-06 (`uuid` and `session_id` on every message).
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0120.1

#### C001-AC-0120.1 — Every message carries the session ID and a UUID unique in the session
```gherkin
@mock-model
Scenario: C001-TS-01038 — Messages of a three-round session are identified
  Given the mock model client scripts three "echo" rounds and a final text response
  When the developer runs query() and collects every message
  Then every message carries the session ID of the init message
  And every message ID parses as a UUID and no two messages share a message ID
```
```gherkin
@mock-model
Scenario: C001-TS-01039 — Two concurrent queries keep their identities apart
  Given two mock model clients, each scripting one text response
  When the developer runs two query() calls at the same time on one tokio runtime
  Then the two init messages carry different session IDs
  And every message of each stream carries the session ID of that stream's init message
```

### C001-REQ-0121 — Emit one assistant message per content block
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL emit one assistant message per content block of a model response, each carrying the response's API message ID.
- **Rationale:** F-06 (one content block per assistant message; the messages of one response share `message.id`). The shared ID drives usage de-duplication (C001-REQ-0233).
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0121.1

#### C001-AC-0121.1 — One assistant message per content block, all with the response's API message ID
```gherkin
@mock-model
Scenario: C001-TS-01040 — A three-block response gives three assistant messages
  Given the mock model client scripts response 1 with API message ID "msg_01" and the blocks thinking, text "Plan" and an "echo" call
  When the developer runs query() with the prompt "Plan and echo"
  Then the stream yields 3 assistant messages for response 1, holding the thinking, the text and the call in that order
  And each of the 3 carries the API message ID "msg_01"
```
```gherkin
@mock-model
Scenario: C001-TS-01041 — A response without content blocks gives no assistant message
  Given the mock model client scripts response 1: no content blocks with stop reason "end_turn"
  When the developer runs query() with the prompt "Say nothing"
  Then the stream yields no assistant message
  And the stream yields the result message
```

### C001-REQ-0122 — Let public enums gain variants without a breaking change
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL declare its public message, message-subtype and error enums so that a minor release can add a variant without breaking code that compiled against the previous release.
- **Rationale:** Story C001-US-0104 (code keeps compiling when kinds are added); constitution Principle 3. The facade `oxigent` and `oxigent-protocol` carry the semver promise (Q-crates-01). Public enums and read-only structs are `#[non_exhaustive]` (C001-IF-001 §1, C001-IF-002).
- **Stories:** C001-US-0104, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0122.1

#### C001-AC-0122.1 — Adding a variant to a public enum compiles downstream code unchanged
```gherkin
Scenario: C001-TS-01042 — A downstream crate survives an added variant
  Given a fixture crate outside the workspace that matches on the public message, system-subtype and error enums with a wildcard arm
  When a probe build adds one variant to each of the three enums, visible in the public API when the probe cfg is set
  Then the fixture crate compiles without changes against the probe build
  And cargo-semver-checks, run with "--release-type minor" to compare the normal build with the probe build, reports no failure
```
cargo-semver-checks prints no "minor" verdict; a run with `--release-type minor` that reports no
failure shows that the added variants need no major release. The probe variants are hidden from
the public API without the probe cfg, so the cfg makes them visible to the check
(Q-semverminor-01).
```gherkin
Scenario: C001-TS-01043 — An exhaustive downstream match without a wildcard is refused
  Given a compile-fail test in a crate outside the workspace that matches the public message enum without a wildcard arm
  When the compile-fail test suite runs
  Then the compiler rejects the match as non-exhaustive
```

### C001-REQ-0123 — Emit raw stream events when partial messages are on
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE partial messages are enabled, THE SDK SHALL emit a stream-event message carrying each raw Messages API stream event of a model response other than `ping` and `error` (`message_start`, `content_block_start`, `content_block_delta` with text, input-JSON and thinking deltas, `content_block_stop`, `message_delta`, `message_stop`) in the order received.
- **Rationale:** F-08; streaming transport of RC-01 (C001-CAP-02). The list in the statement names the event types known in CHG-001 and is no closed set: an event of a type that the Messages API adds later is emitted unchanged as well, a `ping` event is not emitted, and an `error` event ends the response as a failure (C001-IF-014 §5 and §7; Q-streamevent-01, C001-REQ-0117).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0123.1

#### C001-AC-0123.1 — With partial messages on, each raw stream event other than ping and error is emitted in received order
```gherkin
@mock-model
Scenario: C001-TS-01044 — A text response yields its seven event kinds in order
  Given partial messages are enabled
  And the mock model client streams response 1 as message_start, content_block_start, content_block_delta "H", content_block_delta "i", content_block_stop, message_delta, message_stop
  When the developer runs query() with the prompt "Hi"
  Then the stream-event messages carry exactly those 7 events in that order with unchanged payloads
```
```gherkin
@mock-model
Scenario Outline: C001-TS-01045 — A <delta> delta is passed on unchanged
  Given partial messages are enabled
  And the mock model client streams a content block whose deltas are of kind "<delta>"
  When the developer runs query() with the prompt "Go"
  Then a stream-event message carries each "<delta>" delta with its payload unchanged

  Examples:
    | delta            |
    | text_delta       |
    | input_json_delta |
    | thinking_delta   |
```
```gherkin
@mock-model
Scenario Outline: C001-TS-01112 — An event of the later type "<type>" is emitted unchanged in its place
  Given partial messages are enabled
  And the mock model client streams response 1 as message_start, the event <event>, content_block_start, content_block_delta "Hi", content_block_stop, message_delta, message_stop
  When the developer runs query() with the prompt "Hi"
  Then the stream-event messages carry exactly those 7 events in that order
  And the second stream-event message holds "event": <event> with every field and value unchanged
  And the JSON of that message is valid against the message schema of C001-IF-003
  And the result message has subtype "success" and is_error false

  Examples:
    | type             | event                                                   |
    | future_event     | {"type":"future_event","data":{"n":1,"note":"later"}}   |
    | future_event     | {"type":"future_event"}                                 |
    | block_annotation | {"type":"block_annotation","index":0,"label":"cite"}    |
```
```gherkin
@mock-model
Scenario: C001-TS-01113 — A ping event is not emitted
  Given partial messages are enabled
  And the mock model client streams response 1 as message_start, ping, content_block_start, content_block_delta "Hi", ping, content_block_stop, message_delta, message_stop
  When the developer runs query() with the prompt "Hi"
  Then the stream-event messages carry exactly message_start, content_block_start, content_block_delta "Hi", content_block_stop, message_delta and message_stop in that order
  And no stream-event message holds an event of type "ping"
  And the result message has subtype "success" and is_error false
```
```gherkin
@mock-http
Scenario: C001-TS-01114 — An error event of the response stream is not emitted
  Given partial messages are enabled
  And the mock server answers request 1 with HTTP 200 whose event stream holds message_start and then an error event of type "overloaded_error"
  And the mock server answers request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then no stream-event message holds an event of type "error"
  And the result message has subtype "success"
```

An `error` event of the response stream is not emitted as a stream event: it ends the response as a
failure (C001-IF-014 §7). C001-TS-01114 checks this with partial messages on; C001-TS-02040
(retried) and C001-TS-02072 (failure after the last retry) cover the failure itself with partial
messages off. The stream events of request 1 before the failure are not checked here: the closing
of a cut stream belongs to C001-REQ-0125.

### C001-REQ-0124 — Keep complete assistant messages when partial messages are on
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE partial messages are enabled, THE SDK SHALL emit each complete assistant message before the stream event that stops its content block.
- **Rationale:** F-08 (complete assistant messages still arrive, each before its block's `content_block_stop`).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0124.1

#### C001-AC-0124.1 — Each complete assistant message precedes its block's content_block_stop event
```gherkin
@mock-model
Scenario: C001-TS-01046 — Two blocks, each complete message before its stop event
  Given partial messages are enabled
  And the mock model client streams response 1 with block 0 text "Plan" and block 1 an "echo" call
  When the developer runs query() with the prompt "Plan and echo"
  Then the assistant message holding "Plan" precedes the content_block_stop event with index 0
  And the assistant message holding the "echo" call precedes the content_block_stop event with index 1
```

### C001-REQ-0125 — Close a cut response stream with message_stop
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE partial messages are enabled, WHEN a model response stream is cut by an interrupt, a cancellation or a transport failure before its `message_stop` event, THE SDK SHALL emit a `message_stop` stream event for that response before any later message of the session.
- **Rationale:** F-08 (a cut stream still gets `message_stop`; `content_block_stop` and `message_delta` may be missing).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0125.1

#### C001-AC-0125.1 — A cut response stream gets a message_stop event before any later message
```gherkin
@mock-model
Scenario Outline: C001-TS-01047 — A stream cut by <cut> is closed with message_stop
  Given partial messages are enabled
  And the mock model client streams message_start, content_block_start and one content_block_delta of response 1, then waits 60 000 ms
  When <cut> happens after the content_block_delta was delivered
  Then the next item of the stream is a stream-event message carrying message_stop for response 1
  And every later item of the stream comes after it

  Examples:
    | cut                                                                  |
    | the developer interrupts the turn                                    |
    | the developer cancels the query                                      |
    | the mock model client fails the response with a transport failure     |
```

### C001-REQ-0126 — Emit no stream events by default
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE partial messages are disabled, which is the default, THE SDK SHALL NOT emit stream-event messages.
- **Rationale:** F-08, F-09 (`includePartialMessages` defaults to false).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0126.1

#### C001-AC-0126.1 — Without the partial-messages switch no stream-event message appears
```gherkin
@mock-model
Scenario: C001-TS-01048 — Default options yield no stream events
  Given the partial-messages switch is not set
  And the mock model client streams response 1 as 7 raw stream events
  When the developer runs query() with the prompt "Hi"
  Then the stream yields no stream-event message
```

### C001-REQ-0127 — End every turn with one result message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL end every turn that is not cancelled (C001-REQ-0140, C001-REQ-0141) with exactly one result message.
- **Rationale:** F-05, F-07 (a result message ends each turn).
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0127.1

#### C001-AC-0127.1 — Each turn that is not cancelled ends with exactly one result message
```gherkin
@mock-model
Scenario: C001-TS-01049 — Three turns give three result messages
  Given a Client session whose turns are scripted as: turn 1 text only, turn 2 two "echo" rounds, turn 3 a response with stop reason "future_reason"
  When the developer sends three user messages, each after the previous turn's result
  Then the stream yields exactly 3 result messages
  And each result message is the last message of its turn
```
```gherkin
@mock-model
Scenario: C001-TS-01050 — A cancelled turn yields no result message
  Given a query whose "slow_echo" call waits 60 000 ms
  When the developer cancels the query while the call runs
  Then the stream yields no result message
  And the last item of the stream is the typed cancellation error
```

### C001-REQ-0128 — Report the outcome fields of a turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give each result message these fields: the subtype; `is_error`; the terminal reason where C001-REQ-0130 assigns one; the stop reason of the turn's last model response; for subtype `success`, the result text, being the text of the turn's last assistant response; for an error subtype, the errors list; when a Messages API failure ended the turn, the HTTP status of the failed response if that status is 400 or above (C001-REQ-0225); the wall-clock duration of the turn in milliseconds; the time spent in model requests in milliseconds; the number of model requests of the turn; the turn usage (C001-REQ-0230); the per-model usage (C001-REQ-0231); the total estimated cost in USD (C001-REQ-0232); the permission denials (C001-US-0708); the session ID; and the answered user-message IDs (C001-REQ-0114).
- **Rationale:** F-07 result fields as read for the slice (C001-DEC-005); F-29 for usage and cost.
- **Parity note:** Fields of later features are absent: `structured_output`, `deferred_tool_use`, timing fields other than the two durations, `fast_mode_state`, `credential_expires_at`, `origin`, `queued_turn_count` and `result_index` (F-07).
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0128.1

#### C001-AC-0128.1 — The result message carries every listed outcome field
```gherkin
@mock-model
Scenario: C001-TS-01051 — A successful two-request turn reports its fields
  Given response 1 is an "echo" call with usage input 100, output 20, cache read 0, cache creation 50
  And response 2 is text "Done." with stop reason "end_turn" and usage input 150, output 30, cache read 50, cache creation 0
  When the developer runs query() with the prompt "Echo then finish"
  Then the result message has subtype "success", is_error false, terminal reason "completed", stop reason "end_turn" and result text "Done."
  And it reports 2 model requests, a duration in ms at least as large as its model-request time in ms, and turn usage input 250, output 50, cache read 50, cache creation 50
  And it carries per-model usage, a total estimated cost in USD, an empty permission-denials list, the session ID and the prompt's message ID
```
```gherkin
@mock-model
Scenario: C001-TS-01052 — An error result carries an errors list instead of a result text
  Given a max-turns limit of 1 and response 1 is an "echo" call with stop reason "tool_use"
  When the developer runs query() with the prompt "Echo"
  Then the result message has subtype "error_max_turns" and a non-empty errors list
  And it carries no result text
```
```gherkin
@mock-model
Scenario Outline: C001-TS-01102 — A turn ended by <failure> reports HTTP status <status>
  Given no fallback model is set and the mock model client fails request 1 with <failure>
  When the developer runs query() with the prompt "Hi"
  Then the result message has terminal reason "api_error" and is_error true
  And its HTTP status field is <status>

  Examples:
    | failure                                    | status |
    | HTTP 400 with error type "invalid_request_error" | 400    |
    | HTTP 401 with error type "authentication_error"  | 401    |
    | a connection failure with no HTTP response  | absent |
```

### C001-REQ-0129 — Use the slice's result subtypes
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL set the subtype of each result message to one of `success`, `error_max_turns`, `error_max_budget_usd` and `error_during_execution`.
- **Rationale:** F-07 subtypes as read for the slice (C001-DEC-005).
- **Parity note:** `error_max_structured_output_retries` belongs to structured output (F-28, later) and is not produced in CHG-001.
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0129.1

#### C001-AC-0129.1 — Result subtypes come only from the four slice values
```gherkin
@mock-model
Scenario Outline: C001-TS-01053 — <case> yields subtype <subtype>
  Given the session is scripted for the case "<case>"
  When the developer runs query() with the prompt "Go"
  Then the result message has subtype "<subtype>"

  Examples:
    | case                                                     | subtype                |
    | response 1 text with stop "end_turn"                     | success                |
    | max-turns 1 and response 1 an "echo" call                | error_max_turns        |
    | budget 0.01 USD and response 1 an "echo" call costing 0.012 USD | error_max_budget_usd |
    | response 1 with stop reason "future_reason"              | error_during_execution |
```

### C001-REQ-0130 — Use the slice's terminal reasons
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL take the terminal reason of a result message only from `completed`, `max_turns`, `budget_exhausted`, `aborted_streaming`, `aborted_tools`, `api_error`, `turn_setup_failed`, `prompt_too_long` and `rapid_refill_breaker`, each assigned by the requirement that names it.
- **Rationale:** F-07 lists 19 values; the requirements of this capability, of C001-CAP-02 and of C001-CAP-10 (`prompt_too_long`, `rapid_refill_breaker`; C001-US-1003) assign these nine.
- **Parity note:** The other ten reference values (`tool_deferred`, `hook_stopped`, `stop_hook_prevented`, `background_requested`, `blocking_limit`, `image_error`, `model_error`, `malformed_tool_use_exhausted`, `structured_output_retry_exhausted`, `tool_deferred_unavailable`) are not produced in CHG-001; consumers tolerate unknown values (F-06).
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0130.1

#### C001-AC-0130.1 — Terminal reasons come only from the nine slice values, each from its trigger
```gherkin
@mock-model
Scenario Outline: C001-TS-01054 — <trigger> yields terminal reason <reason>
  Given the session is scripted for the trigger "<trigger>"
  When the turn ends
  Then the result message has terminal reason "<reason>"

  Examples:
    | trigger                                                       | reason            |
    | response 1 text with stop "end_turn"                          | completed         |
    | max-turns 1 and response 1 an "echo" call                     | max_turns         |
    | budget 0.01 USD and response 1 an "echo" call costing 0.012 USD | budget_exhausted |
    | interrupt while response 1 streams                            | aborted_streaming |
    | interrupt while a "slow_echo" call runs                       | aborted_tools     |
    | the model client reports HTTP 400 for request 1               | api_error         |
    | the key helper fails 3 times before request 1                 | turn_setup_failed |
```
```gherkin
Scenario: C001-TS-01055 — No other terminal reason appears in the acceptance suite
  Given the Linux coverage run of the acceptance suite of CHG-001 has ended and its test helpers have recorded the result messages (20-plan lists the test helpers that record them)
  When the test collects their terminal reasons
  Then every terminal reason is one of completed, max_turns, budget_exhausted, aborted_streaming, aborted_tools, api_error, turn_setup_failed, prompt_too_long and rapid_refill_breaker
```

This scenario runs in the Linux coverage job only (C001-DOD-001).

### C001-REQ-0131 — Flag error outcomes
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL set `is_error` of a result message to true exactly when its subtype is an error subtype or its terminal reason is `api_error`.
- **Rationale:** F-07 (`success` does not imply an answer; check `is_error`); C001-REQ-0225.
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0131.1

#### C001-AC-0131.1 — is_error is true exactly for error subtypes and for api_error
```gherkin
@mock-model
Scenario Outline: C001-TS-01056 — Subtype <subtype> with terminal reason <reason> has is_error <is_error>
  Given the session is scripted to end its turn with subtype "<subtype>" and terminal reason "<reason>"
  When the turn ends
  Then the result message has is_error <is_error>

  Examples:
    | subtype                | reason           | is_error |
    | success                | completed        | false    |
    | success                | api_error        | true     |
    | error_max_turns        | max_turns        | true     |
    | error_max_budget_usd   | budget_exhausted | true     |
    | error_during_execution | aborted_tools    | true     |
```

### C001-REQ-0132 — Stop at the max-turns limit
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHERE a max-turns limit is set, WHEN the number of model requests in the turn reaches that limit and the last response ends with stop reason `tool_use` or `pause_turn`, THE SDK SHALL end the turn with a result message of subtype `error_max_turns` and terminal reason `max_turns`, without running that response's tool calls or sending a further model request.
- **Rationale:** F-07, F-09 (`maxTurns` counts the model requests of a turn: tool-call rounds plus the final one). Leaving the option unset means no limit (C001-REQ-0135). Calls left without a result get one per C001-REQ-0138.
- **Stories:** C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0132.1
- **Open items:** Whether the reference runs the last response's tool calls before it stops is not documented (C001-R-001 F-07); to be checked against the differential oracle.

#### C001-AC-0132.1 — Reaching the limit on a tool_use or pause_turn response ends the turn without running its calls
```gherkin
@mock-model
Scenario: C001-TS-01057 — The limit stops the turn before the second round's calls
  Given a max-turns limit of 2
  And responses 1 and 2 are each an "echo" call with stop reason "tool_use", and response 3 is text "Done"
  When the developer runs query() with the prompt "Echo repeatedly"
  Then the result message has subtype "error_max_turns" and terminal reason "max_turns"
  And the mock model client received exactly 2 requests and the "echo" handler ran exactly once
```
```gherkin
@mock-model
Scenario: C001-TS-01058 — Ending on the last allowed request is a success
  Given a max-turns limit of 2
  And response 1 is an "echo" call and response 2 is text "Done" with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo once"
  Then the result message has subtype "success" and terminal reason "completed"
```
```gherkin
@mock-model
Scenario: C001-TS-01059 — A limit of 1 runs no tool call
  Given a max-turns limit of 1 and response 1 is an "echo" call with stop reason "tool_use"
  When the developer runs query() with the prompt "Echo"
  Then the result message has subtype "error_max_turns" and the "echo" handler did not run
```
```gherkin
@mock-model
Scenario: C001-TS-01060 — No limit set lets 30 rounds run
  Given no max-turns limit is set and responses 1 to 30 are "echo" calls, response 31 text "Done"
  When the developer runs query() with the prompt "Echo 30 times"
  Then the result message has subtype "success" and reports 31 model requests
```
```gherkin
@oracle
Scenario: C001-TS-01061 — Tool calls of the last allowed response compared with the reference
  Given the SDK and the oracle run with maxTurns 1 and a prompt that makes the model call Read on "README.md"
  When both runs end
  Then the SDK's result subtype equals the oracle's
  And whether the oracle ran the Read call is recorded as a match or as a parity note
```

### C001-REQ-0133 — Stop when the budget is spent
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHERE a maximum budget in USD is set, WHEN the session's cumulative estimated cost (C001-REQ-0232) reaches or exceeds that budget after a model response that ends with stop reason `tool_use` or `pause_turn`, THE SDK SHALL end the turn with a result message of subtype `error_max_budget_usd` and terminal reason `budget_exhausted`, without running that response's tool calls or sending a further model request.
- **Rationale:** F-07 and RC-05 (the budget is compared after each response, so spend can overshoot by one response). The budget covers the whole session (F-26: clearing a conversation restarts it). Leaving the option unset means no limit.
- **Stories:** C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0133.1

#### C001-AC-0133.1 — Spend at or above the budget after a tool_use or pause_turn response ends the turn
```gherkin
@mock-model
Scenario: C001-TS-01062 — One response overshoots the budget
  Given a maximum budget of 0.01 USD
  And response 1 is an "echo" call with stop reason "tool_use" whose estimated cost is 0.012 USD
  When the developer runs query() with the prompt "Echo"
  Then the result message has subtype "error_max_budget_usd", terminal reason "budget_exhausted" and total estimated cost 0.012 USD
  And the "echo" handler did not run and the mock model client received exactly 1 request
```
```gherkin
@mock-model
Scenario Outline: C001-TS-01063 — Cumulative cost <cost> USD against a budget of 0.01 USD
  Given a maximum budget of 0.01 USD
  And response 1 is an "echo" call with stop reason "tool_use" whose estimated cost is <cost> USD, response 2 text "Done"
  When the developer runs query() with the prompt "Echo"
  Then the result message has subtype "<subtype>"

  Examples:
    | cost   | subtype              |
    | 0.0100 | error_max_budget_usd |
    | 0.0099 | success              |
```
```gherkin
@mock-model
Scenario: C001-TS-01064 — Overshoot on an end_turn response ends with success
  Given a maximum budget of 0.01 USD
  And response 1 is text "Done" with stop reason "end_turn" whose estimated cost is 0.012 USD
  When the developer runs query() with the prompt "Answer"
  Then the result message has subtype "success" and total estimated cost 0.012 USD
```

### C001-REQ-0134 — Refuse a turn once the budget is spent
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHERE a maximum budget in USD is set, WHEN a turn starts while the session's cumulative estimated cost already reaches or exceeds that budget, THE SDK SHALL end the turn with a result message of subtype `error_max_budget_usd` and terminal reason `budget_exhausted` without sending a model request.
- **Rationale:** Follows from C001-REQ-0133 for the next turn of a `Client` session (F-07).
- **Stories:** C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0134.1

#### C001-AC-0134.1 — A turn that starts with the budget spent ends without a model request
```gherkin
@mock-model
Scenario Outline: C001-TS-01065 — Turn 2 starts with a cumulative cost of <cost> USD
  Given a Client session with a maximum budget of 0.01 USD whose turn 1 ended with a cumulative estimated cost of <cost> USD
  When the developer sends the user message "Next"
  Then the result message of turn 2 has subtype "<subtype>"
  And the mock model client received <requests> request for turn 2

  Examples:
    | cost  | subtype              | requests |
    | 0.012 | error_max_budget_usd | 0        |
    | 0.010 | error_max_budget_usd | 0        |
    | 0.009 | success              | 1        |
```

### C001-REQ-0135 — Reject invalid limit values
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets a max-turns limit of 0 or a maximum budget that is not a finite number greater than 0, THEN THE SDK SHALL reject the options with a typed configuration error that names the option.
- **Rationale:** Story C001-US-0107 leaves the Rust value semantics to requirements; constitution Principle 5. No limit is expressed by leaving the option unset.
- **Parity note:** The reference treats `maxTurns: 0` as unlimited and rejects `maxBudgetUsd: 0` (F-07); here a limit of 0 turns is rejected as well.
- **Stories:** C001-US-0107, C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0135.1

#### C001-AC-0135.1 — A max-turns of 0 or a non-positive or non-finite budget is a typed configuration error
```gherkin
@mock-model
Scenario Outline: C001-TS-01066 — <option> = <value> is rejected
  Given an options builder with valid settings otherwise
  When the developer builds the options with <option> set to <value>
  Then building returns the typed configuration error naming "<option>"
  And the mock model client received no request

  Examples:
    | option         | value         |
    | max_turns      | 0             |
    | max_budget_usd | 0.0           |
    | max_budget_usd | -1.0          |
    | max_budget_usd | f64::NAN      |
    | max_budget_usd | f64::INFINITY |
```
```gherkin
Scenario: C001-TS-01067 — The smallest valid limits are accepted
  Given an options builder with valid settings otherwise
  When the developer builds the options with max_turns 1 and max_budget_usd 0.000001
  Then building succeeds
```

### C001-REQ-0136 — Require prices when a budget is set
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a maximum budget is set and the release's model table has no price for the model in use or for a fallback model, THEN THE SDK SHALL reject the options with a typed configuration error that names the model.
- **Rationale:** The budget relies on the client-side cost estimate (RC-05, C001-REQ-0232); without a price the estimate stays at 0 USD and the budget never ends a run (C001-REQ-0234).
- **Parity note:** The reference carries prices for its own models and has no such check; here a model ID without a price, for example a gateway model, cannot be combined with a budget.
- **Stories:** C001-US-0107, C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0136.1

#### C001-AC-0136.1 — A budget with an unpriced model or fallback is a typed configuration error naming the model
```gherkin
@mock-model
Scenario Outline: C001-TS-01068 — Budget with the unpriced <role> "<model>"
  Given a maximum budget of 1.0 USD, the model <primary> and the fallback list <fallbacks>
  When the developer builds the options
  Then building returns the typed configuration error naming "<model>"
  And the mock model client received no request

  Examples:
    | role           | primary            | fallbacks            | model           |
    | model in use   | "gateway-model-x"  | []                   | gateway-model-x |
    | fallback model | the default model  | ["gateway-model-y"]  | gateway-model-y |
```
```gherkin
Scenario: C001-TS-01069 — No budget with an unpriced model is accepted
  Given no maximum budget and the model "gateway-model-x"
  When the developer builds the options
  Then building succeeds
```

### C001-REQ-0137 — Interrupt a running turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer interrupts a running turn of a `Client` session, THE SDK SHALL stop the model request or the tool calls in progress and end the turn with a result message of subtype `error_during_execution` and terminal reason `aborted_streaming` when a model response was streaming, or `aborted_tools` when tool calls were running.
- **Rationale:** F-15 interrupt kept (C001-DEC-005); RC-09. Shell commands stop with their process trees (C001-US-0504); custom tool handlers per C001-REQ-0311; queued messages per C001-REQ-0113.
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0137.1

#### C001-AC-0137.1 — An interrupt stops the running work and ends the turn with an aborted terminal reason
```gherkin
@mock-model
Scenario: C001-TS-01070 — Interrupt while a response streams
  Given a Client turn whose response 1 streams one delta and then waits 60 000 ms
  When the developer interrupts the turn after the delta arrived
  Then the mock model client records request 1 as dropped
  And the result message has subtype "error_during_execution" and terminal reason "aborted_streaming"
```
```gherkin
@mock-model
Scenario: C001-TS-01071 — Interrupt while a tool call runs
  Given a Client turn in which a "slow_echo" call waiting 60 000 ms runs
  When the developer interrupts the turn
  Then the "slow_echo" handler observes cancellation
  And the result message has subtype "error_during_execution" and terminal reason "aborted_tools"
```
```gherkin
@mock-model
Scenario: C001-TS-01072 — Two simultaneous interrupts end the turn once
  Given a Client turn in which a "slow_echo" call waiting 60 000 ms runs
  When two tasks interrupt the turn at the same time
  Then both interrupt calls return without an error
  And the stream yields exactly one result message for the turn
```

### C001-REQ-0138 — Close tool calls left without a result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn ends while a tool call of the turn has no tool result, THE SDK SHALL record for that call an error tool result that states why the call did not complete.
- **Rationale:** RC-02 (every `tool_use` needs a `tool_result`): the session's next model request stays valid after an interrupt (C001-REQ-0137), a limit (C001-REQ-0132, C001-REQ-0133) or a truncated response (C001-REQ-0107). RC-09 (a tool that was running is not rerun).
- **Stories:** C001-US-0108, C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0138.1

#### C001-AC-0138.1 — Every call left open at the end of a turn gets an error tool result stating why
```gherkin
@mock-model
Scenario: C001-TS-01073 — Interrupted calls are closed before the next request
  Given a Client turn whose response 1 holds the "slow_echo" call "toolu_A" waiting 60 000 ms and the "write_note" call "toolu_B"
  And the developer has interrupted the turn while "toolu_A" ran
  When the developer sends the user message "Continue"
  Then the next request holds error tool results for "toolu_A" and "toolu_B" that state the turn was interrupted
  And the "write_note" handler never ran
```
```gherkin
@mock-model
Scenario Outline: C001-TS-01074 — A call left open by <cause> is closed
  Given a Client turn that ends by <cause> with the "echo" call "toolu_X" not run
  When the developer sends the user message "Continue"
  Then the next request holds an error tool result for "toolu_X" whose text names <reason>

  Examples:
    | cause                                             | reason                    |
    | a response with stop reason "max_tokens"          | the truncated response    |
    | the max-turns limit of 1                          | the max-turns limit       |
```

### C001-REQ-0139 — Accept an interrupt while idle
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE no turn of a `Client` session runs, WHEN the developer interrupts the session, THE SDK SHALL complete the interrupt request without changing the session.
- **Rationale:** F-15 (the reference resolves an interrupt call with a receipt).
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0139.1

#### C001-AC-0139.1 — An interrupt of an idle Client completes and changes nothing
```gherkin
@mock-model
Scenario: C001-TS-01075 — Interrupt between turns
  Given a Client session whose first turn has ended
  When the developer interrupts the session
  Then the interrupt call returns without an error and the stream yields no message
  And the next turn's request holds the same history as without the interrupt, followed by the new user message
```
```gherkin
@mock-model
Scenario: C001-TS-01076 — Repeated idle interrupts all complete
  Given a Client session whose first turn has ended
  When the developer interrupts the session 3 times in a row
  Then each interrupt call returns without an error
  And the stream yields no message
```

### C001-REQ-0140 — Cancel a query or a session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer cancels a query or a `Client` session, THE SDK SHALL stop the model request and the tool calls in progress and end the message stream with a typed cancellation error as its last item.
- **Rationale:** F-04 cancellation kept (C001-DEC-005); the reference's iterator throws `AbortError` (F-14). Shape: `cancel()`, `CancelHandle` and `Error::Cancelled` (C001-IF-001 §2, §14), within C001-DEC-002. Process trees: C001-US-0504.
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0140.1

#### C001-AC-0140.1 — Cancelling stops the work and ends the stream with a typed cancellation error
```gherkin
@mock-model
Scenario: C001-TS-01077 — Cancel a query while a response streams
  Given a query whose response 1 streams one delta and then waits 60 000 ms
  When the developer cancels the query through its cancel handle
  Then the last item of the stream is the typed cancellation error (Error::Cancelled)
  And the mock model client records request 1 as dropped and the stream yields no result message
```
```gherkin
@mock-model
Scenario: C001-TS-01078 — Cancel a Client session while a tool call runs
  Given a Client turn in which a "slow_echo" call waiting 60 000 ms runs
  When the developer cancels the session
  Then the "slow_echo" handler observes cancellation
  And the last item of the stream is the typed cancellation error
```
```gherkin
@mock-model
Scenario: C001-TS-01079 — Cancelling twice yields one cancellation error
  Given a query whose response 1 streams one delta and then waits 60 000 ms
  When the developer cancels the query twice from two tasks at the same time
  Then the stream yields exactly one cancellation error and then ends
```

### C001-REQ-0141 — Stop work when the stream or the Client is dropped
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer drops a session's message stream or its `Client` before the session has ended, THE SDK SHALL stop the model request and the tool calls in progress.
- **Rationale:** RC-09; story C001-US-0108 (the application releases its resources).
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0141.1

#### C001-AC-0141.1 — Dropping the stream or the Client stops the model request and the tool calls
```gherkin
@mock-model
Scenario: C001-TS-01080 — Dropping the stream during a tool call
  Given a query in which a "slow_echo" call waiting 60 000 ms runs
  When the developer drops the message stream
  Then the "slow_echo" handler observes cancellation within 1 s
```
```gherkin
@mock-model
Scenario: C001-TS-01081 — Dropping the Client during a streamed response
  Given a Client turn whose response 1 streams one delta and then waits 60 000 ms
  When the developer drops the Client
  Then the mock model client records request 1 as dropped within 1 s
```

### C001-REQ-0142 — Close a Client session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer closes a `Client` session, THE SDK SHALL interrupt the running turn if there is one, start no further turn and end the message stream after the last message it has produced.
- **Rationale:** F-04 `close()` kept (C001-DEC-005); the interrupted turn ends per C001-REQ-0137. `Client::close` completes when the stream has produced its last message (C001-IF-001 §2, §14). Closing again: C001-REQ-0154.
- **Parity note:** The reference's `close()` ends the CLI process at once (F-04); here the running turn first ends with its result message.
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0142.1

#### C001-AC-0142.1 — Close interrupts the running turn, starts no new turn and ends the stream
```gherkin
@mock-model
Scenario: C001-TS-01082 — Close during a running turn
  Given a Client turn in which a "slow_echo" call waiting 60 000 ms runs
  When the developer closes the session
  Then the stream yields the turn's result message with terminal reason "aborted_tools"
  And the stream ends after that result message
  And the close call completes only after the stream has yielded that result message
```
```gherkin
@mock-model
Scenario: C001-TS-01083 — Close discards queued messages
  Given a Client turn in which a "slow_echo" call waiting 60 000 ms runs and the queued user message "Later"
  When the developer closes the session
  Then the mock model client receives no request holding "Later"
  And the stream ends after the interrupted turn's result message
```
```gherkin
@mock-model
Scenario: C001-TS-01084 — Close an idle session
  Given a Client session whose first turn has ended
  When the developer closes the session
  Then the stream ends with no further message
```

### C001-REQ-0143 — Reject use of a closed session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sends a user message to, or interrupts, a `Client` session that was closed or cancelled, THEN THE SDK SHALL return a typed session-closed error.
- **Rationale:** Constitution Principle 5. `Error::SessionClosed`, code ERR-SES-003 ([errors.md](../../50-interfaces/errors.md) §1). A repeated close is no error (C001-REQ-0154).
- **Parity note:** The reference fails with the untyped message "ProcessTransport is not ready for writing" (F-14).
- **Stories:** C001-US-0108, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0143.1

#### C001-AC-0143.1 — Sending to or interrupting a closed or cancelled session returns the session-closed error
```gherkin
@mock-model
Scenario Outline: C001-TS-01085 — <action> after <ending> fails with the session-closed error
  Given a Client session that the developer has <ending>
  When the developer calls <action>
  Then the call returns the typed session-closed error (Error::SessionClosed, code ERR-SES-003)
  And the mock model client receives no further request

  Examples:
    | ending    | action                         |
    | closed    | send of the user message "Hi"  |
    | closed    | interrupt                      |
    | cancelled | send of the user message "Hi"  |
    | cancelled | interrupt                      |
```

### C001-REQ-0144 — Report errors as one typed enum
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL report every error of the public functions and streams that the `oxigent` crate defines, including error items of the message stream, as a variant of one public error enum that implements `std::error::Error`, is `Send`, `Sync` and `'static`, and converts with `From` from the `ProtocolError` and `RuleParseError` types of `oxigent-protocol`.
- **Rationale:** F-14 replaced by a native typed error set (C001-DEC-005); constitution Principle 5 (`thiserror`). Variants: `oxigent::Error` (C001-IF-001 §13); codes: [errors.md](../../50-interfaces/errors.md) §1. No secrets in error text (NFR-D-03). Scope: Q-errscope-01 (10-spec questions-log Round 17, defect D-003). `oxigent-protocol` cannot depend on `oxigent` (C001-CON-12), so its own fallible items keep the error types that C001-IF-002 declares, also where `oxigent` re-exports them. Its third public error type, `IdParseError`, has no conversion: the facade takes session IDs as text and reports an ID that is not a UUID as `Error::SessionNotFound` (C001-IF-001 §13; critic CR-44).
- **Parity note:** The reference has one error class, `AbortError`, and reports every other failure as a plain `Error` with a message (F-14); its process-exit and CLI-launch errors have no counterpart.
- **Stories:** C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0144.1

#### C001-AC-0144.1 — Every public error is a variant of one Error + Send + Sync + 'static enum
```gherkin
Scenario: C001-TS-01086 — The error enum has the required traits
  Given a test that calls a function bounded by std::error::Error + Send + Sync + 'static with the public error enum
  When the test crate compiles
  Then compilation succeeds
```
```gherkin
Scenario: C001-TS-01087 — Every fallible public item of oxigent returns the one error enum
  Given the rustdoc JSON of the crate "oxigent"
  When the test lists every public function and method defined in "oxigent" that returns Result, and the item type of every public stream of "oxigent", leaving out the items "oxigent" re-exports from "oxigent-protocol"
  Then every error type in the list is the public error enum "oxigent::Error"
  And the list holds at least "Client::connect", "Client::send", "Client::interrupt", "OptionsBuilder::build" and the item type of the stream returned by "query"
```
```gherkin
Scenario Outline: C001-TS-01109 — A <protocol_error> of oxigent-protocol converts into the one error enum
  Given an application function returning Result<(), oxigent::Error> that calls <call> and applies the "?" operator to its result
  When the application function runs
  Then it returns <variant>
  And the error's code() is "<code>"
  And its text is "<text>"

  Examples:
    | protocol_error | call                                          | variant                                                                                      | code        | text                                                              |
    | ProtocolError  | Message::from_json on the JSON value [1, 2]   | Error::Protocol                                                                              | ERR-INP-002 | invalid message JSON: <the ProtocolError's reason>                |
    | RuleParseError | "Bash(" parsed with FromStr for PermissionRule | Error::Config with option "permission_rule" and kind InvalidRule holding the rule "Bash(" and the RuleParseError's reason | ERR-CFG-011 | invalid permission rule Bash(: <the RuleParseError's reason>      |
```

### C001-REQ-0145 — Report other turn failures in the result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a failure that is neither a Messages API failure nor a tool failure ends a turn, THEN THE SDK SHALL end the turn with a result message of subtype `error_during_execution` whose errors list describes the failure, with terminal reason `turn_setup_failed` when the failure occurred before the turn's first model request and with no terminal reason when it occurred after that request.
- **Rationale:** F-07 (a crash yields a final `error_during_execution` result). None of the slice's terminal reasons (C001-REQ-0130) describes a failure after the first model request, for example a transcript write failure or an unknown stop reason (C001-REQ-0110); failures before that request include a key helper that keeps failing (C001-REQ-0210) and a transcript of a new session that cannot be created at the first turn's setup (C001-REQ-0901, Q-transcriptcreate-01); the field is optional (C001-IF-002 §5), as the turn state machine records ([state-machines.md](../../40-domain/state-machines.md) §1). `is_error` is true through the subtype (C001-REQ-0131). Messages API failures: C001-REQ-0224, C001-REQ-0225; tool failures: C001-REQ-0310.
- **Stories:** C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0145.1

#### C001-AC-0145.1 — A failure outside the API and the tools ends the turn with error_during_execution
```gherkin
@mock-model
Scenario: C001-TS-01088 — A failure before the first model request
  Given session persistence is on and the session directory path is occupied by a regular file
  When the developer runs query() with the prompt "Hi"
  Then the result message has subtype "error_during_execution" and terminal reason "turn_setup_failed"
  And its errors list names the session directory path and the mock model client received no request
```
The session directory is `projects/<key>/sessions/` of C001-IF-010 §2, under a temporary storage
directory set with the storage-directory option.
```gherkin
@mock-model
Scenario: C001-TS-01089 — A failure after the first model request
  Given session persistence is on and the transcript file is replaced by a directory after request 1 was answered with an "echo" call
  When the turn continues
  Then the result message has subtype "error_during_execution", is_error true and an errors list that names the transcript path
  And it carries no terminal reason
```

### C001-REQ-0146 — Do not panic on recoverable conditions
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT panic in library code on a recoverable condition, including malformed Messages API data, an invalid option value, a failing or panicking tool handler, a failed file-system operation and a failed subprocess.
- **Rationale:** Constitution Principle 5.
- **Stories:** C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0146.1

#### C001-AC-0146.1 — Recoverable failures never panic
```gherkin
@mock-model
Scenario Outline: C001-TS-01090 — <condition> causes no panic
  Given a panic hook that counts every panic in the test process except the panic that the "boom" custom tool handler raises itself
  And the session is set up for "<condition>"
  When the developer builds the options and runs the session to the end of its stream
  Then the panic count is 0
  And <outcome>

  Examples:
    | condition                                                           | outcome                                                                                      |
    | the mock model client returns a tool call whose input is "not json" | the stream ends with a result message or a typed error item                                  |
    | the mock model client returns a stream cut after message_start      | the stream ends with a result message or a typed error item                                  |
    | the options set max_turns to 0                                      | building the options returns the typed configuration error naming "max_turns" and no stream starts |
    | a "boom" custom tool handler panics                                 | the stream ends with a result message or a typed error item                                  |
    | the model calls Read on a file that does not exist                  | the stream ends with a result message or a typed error item                                  |
    | the model calls Bash with the shell path pointing to a missing file | the stream ends with a result message or a typed error item                                  |
```
The hook leaves out only the panic of the "boom" handler itself, so every other panic, the
runtime's included, still counts (Q-panichook-01). The `max_turns` 0 row ends at the build, as
C001-REQ-0135 and C001-TS-01066 require (Q-maxturnszero-01).

### C001-REQ-0147 — Reject missing directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the working directory or an additional directory does not exist or is not a directory when the developer builds the options, THEN THE SDK SHALL reject the options with a typed configuration error that names that directory.
- **Rationale:** F-09 (`cwd`, `additionalDirectories`); story C001-US-0110 (invalid configurations are rejected before the first model request).
- **Stories:** C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0147.1

#### C001-AC-0147.1 — A missing or non-directory working or additional directory is a typed configuration error
```gherkin
@mock-model
Scenario Outline: C001-TS-01091 — The <role> "<path>" is rejected
  Given an options builder with valid settings otherwise
  When the developer builds the options with the <role> "<path>"
  Then building returns the typed configuration error naming "<path>"
  And the mock model client received no request

  Examples:
    | role                 | path                   |
    | working directory    | <tmp>/does-not-exist   |
    | working directory    | <tmp>/regular-file.txt |
    | additional directory | <tmp>/missing-extra    |
    | additional directory | <tmp>/regular-file.txt |
```

### C001-REQ-0148 — Default the working directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no working directory, THE SDK SHALL use the process's current working directory at the time the options are built.
- **Rationale:** F-09 (`cwd` defaults to `process.cwd()`). Settings files found from the working directory: C001-CAP-08.
- **Stories:** C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0148.1

#### C001-AC-0148.1 — Without a working directory the process directory at build time is used
```gherkin
@mock-model
Scenario: C001-TS-01092 — The working directory is captured when the options are built
  Given the process's current directory is "<tmp>/a" and no working directory is set
  And the options are built, after which the process's current directory changes to "<tmp>/b"
  When the developer runs query() with those options
  Then the init message reports the working directory "<tmp>/a"
```

### C001-REQ-0149 — Resolve relative additional directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer gives an additional directory as a relative path, THE SDK SHALL resolve it against the working directory.
- **Rationale:** Makes C001-REQ-0147 independent of the process directory. Access granted by added directories: C001-US-0705.
- **Stories:** C001-US-0110
- **Priority:** Should
- **Acceptance:** C001-AC-0149.1

#### C001-AC-0149.1 — Relative additional directories resolve against the working directory
```gherkin
Scenario: C001-TS-01093 — "../shared" resolves next to the working directory
  Given the working directory "<tmp>/work/proj" and the existing directory "<tmp>/work/shared"
  When the developer builds the options with the additional directory "../shared"
  Then the built options report the additional directory "<tmp>/work/shared"
```
```gherkin
Scenario: C001-TS-01094 — A missing relative directory is reported by its resolved path
  Given the working directory "<tmp>/work/proj" and no directory "<tmp>/work/missing"
  When the developer builds the options with the additional directory "../missing"
  Then building returns the typed configuration error naming "<tmp>/work/missing"
```

### C001-REQ-0150 — Offer the core options as typed builder settings
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL offer the working directory, the additional directories, the max-turns limit, the maximum budget in USD and the partial-messages switch as typed settings of the options builder.
- **Rationale:** F-09 kept in part (C001-DEC-005); builder design points in C001-OA-002. Options owned elsewhere: model and fallback (C001-CAP-02), system prompt (C001-US-1101), tools (C001-CAP-03), permissions (C001-CAP-07), settings sources (C001-US-0801), sessions (C001-CAP-09), environment of tool subprocesses (C001-US-0503).
- **Parity note:** The reference's CLI-process options (`pathToClaudeCodeExecutable`, `executable`, `executableArgs`, `extraArgs`, `spawnClaudeCodeProcess`, `debugFile`) have no counterpart; `stderr` and `debug` give way to diagnostics (C001-REQ-0151) and `abortController` to cancellation (C001-REQ-0140).
- **Stories:** C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0150.1

#### C001-AC-0150.1 — The core options are typed settings of the builder
```gherkin
Scenario: C001-TS-01095 — All core options set through the builder
  Given an options builder
  When the developer sets the working directory "<tmp>", the additional directory "<tmp>/extra", max_turns 5, max_budget_usd 2.5 and partial messages on, then builds
  Then building succeeds and the built options report exactly those five values
```
```gherkin
Scenario: C001-TS-01096 — A wrongly typed value does not compile
  Given a compile-fail test that passes the string "5" to the max-turns setting of the builder
  When the compile-fail test suite runs
  Then the compiler rejects the call with a type mismatch
```

### C001-REQ-0151 — Deliver diagnostics through one mechanism
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer enables diagnostics, THE SDK SHALL deliver each warning and debug trace it produces as a diagnostic record with a severity level, a message and the session ID, through one documented diagnostics mechanism.
- **Rationale:** F-09 (`stderr` and `debug` replaced, C001-DEC-005); the mechanism is the `DiagnosticSink` trait, with optional `tracing` forwarding (C001-IF-001 §12; codes in [errors.md](../../50-interfaces/errors.md) §5). No secrets in diagnostic records (NFR-D-03).
- **Parity note:** The reference forwards the CLI child's standard error to a `stderr` callback and writes debug output (F-09); here the records come from the in-process runtime.
- **Stories:** C001-US-0111
- **Priority:** Should
- **Acceptance:** C001-AC-0151.1

#### C001-AC-0151.1 — With diagnostics on, warnings and debug traces arrive as records with level, message and session ID
```gherkin
@mock-model
Scenario: C001-TS-01097 — A warning arrives as a diagnostic record
  Given diagnostics are enabled at the debug level through a recording DiagnosticSink set in the options
  And the model in use is "gateway-model-x", which has no price in the model table
  When the developer runs query() with the prompt "Hi"
  Then the sink receives a record with severity warning, a message naming "gateway-model-x" and the session ID of the init message
  And it receives at least one record with severity debug carrying the same session ID
```
```gherkin
@mock-model
Scenario: C001-TS-01103 — Diagnostics forwarded to tracing arrive as tracing events
  Given diagnostics are enabled at the warning level with tracing forwarding and a test tracing subscriber that records events
  And the model in use is "gateway-model-x", which has no price in the model table
  When the developer runs query() with the prompt "Hi"
  Then the subscriber records a warning event whose message names "gateway-model-x" and whose fields carry the session ID of the init message
```
```gherkin
@mock-model
Scenario: C001-TS-01098 — Diagnostic records hold no secret
  Given diagnostics are enabled at the debug level and the API key is the canary value "sk-canary-7f3a9c2e51"
  When the developer runs query() with a retried request and a final success
  Then no diagnostic record contains "sk-canary-7f3a9c2e51" or any 8-character substring of it
```

### C001-REQ-0152 — Keep diagnostics inside the process unless routed
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT write diagnostics to standard output, standard error, a file or a network endpoint unless the developer routes them there.
- **Rationale:** C001-CON-05 (no network call the user did not initiate); story C001-US-0111.
- **Stories:** C001-US-0111
- **Priority:** Should
- **Acceptance:** C001-AC-0152.1

#### C001-AC-0152.1 — Unrouted diagnostics reach no standard stream, file or network endpoint
```gherkin
@mock-model
Scenario: C001-TS-01099 — Enabled but unrouted diagnostics stay in the process
  Given diagnostics are enabled at the debug level without a route, and the model in use has no price
  And session persistence is off
  When the developer runs query() in a child test process whose standard output and standard error are captured
  Then the captured standard output and standard error are empty
  And no file was created outside the working directory and no network connection was opened
```
```gherkin
@mock-model
Scenario: C001-TS-01100 — Diagnostics routed to standard error appear there
  Given diagnostics are enabled at the warning level and routed to standard error, and the model in use has no price
  When the developer runs query() in a child test process whose standard error is captured
  Then the captured standard error holds the warning naming the model
```

### C001-REQ-0153 — Reject an image with invalid data
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a user message given to `query()` or sent to a `Client` contains an image whose data is empty or is not valid base64 in the standard alphabet of RFC 4648 §4, THEN THE SDK SHALL reject that message with a typed invalid-input error before any model request for it, without adding the message to the session.
- **Rationale:** Constitution Principle 5 (typed errors; invalid input rejected before the first model request, story C001-US-0110). The Messages API refuses such an image with HTTP 400, and a refused message kept in the conversation would make every later request of the session fail (C001-REQ-0224). Unsupported media types cannot be given (C001-REQ-0115). Q-imageinput-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0103, C001-US-0109
- **Priority:** Should
- **Acceptance:** C001-AC-0153.1

#### C001-AC-0153.1 — An image with empty or non-base64 data is rejected before any model request and is not added to the session
```gherkin
@mock-model
Scenario Outline: C001-TS-01104 — A Client message whose image data is <case> is rejected
  Given a Client session whose first turn "Question 1" has ended with its result message
  When the developer sends a user message with the text "Describe this" and an "image/png" image whose data is "<data>"
  Then the send returns the typed invalid-input error
  And the mock model client receives no request for that message and the stream yields no message for it
  And when the developer then sends the user message "Question 2", the next request holds "Question 1" and "Question 2" and no "Describe this" text

  Examples:
    | case                                  | data              |
    | empty                                 |                   |
    | holding characters outside the alphabet | iVBOR*w0KGgo!     |
    | in the URL-safe alphabet of RFC 4648 §5 | iVBOR-w0KGgo_AAA  |
```
```gherkin
@mock-model
Scenario: C001-TS-01105 — A query() prompt with an empty image starts no turn
  Given the mock model client scripts response 1: text "Ok" with stop reason "end_turn"
  When the developer runs query() with a prompt holding the text "Describe this" and an "image/jpeg" image with empty data
  Then query() or the first stream item reports the typed invalid-input error
  And the mock model client received no request and the stream yields no result message
```
```gherkin
@mock-model
Scenario: C001-TS-01106 — Valid padded base64 data is accepted
  Given a Client session
  When the developer sends a user message with an "image/gif" image whose data is "R0lGODlhAQABAIAAAP8AAP8AACH5BAAAAAAALAAAAAABAAEAAAICRAEAOw=="
  Then the next request holds an image block with that data unchanged
  And no invalid-input error is returned
```

### C001-REQ-0154 — Complete a repeated close
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE a `Client` session is closing, closed or cancelled, WHEN the developer closes it, THE SDK SHALL complete that close request without an error and without a further message once the message stream has ended.
- **Rationale:** `Client` is `Clone` and every clone shares the session (C001-IF-001 §2), so several owners can close it without coordinating; the first close governs the session's end (C001-REQ-0142). Sending to or interrupting a closed session stays an error (C001-REQ-0143). Q-closetwice-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0108
- **Priority:** Should
- **Acceptance:** C001-AC-0154.1

#### C001-AC-0154.1 — Closing a closing, closed or cancelled session completes without an error and without a further message
```gherkin
@mock-model
Scenario Outline: C001-TS-01107 — Close after the session was <ending>
  Given a Client session that the developer has <ending> and whose message stream has ended
  When the developer closes the session
  Then the close call completes without an error
  And the message stream yields no further item and the mock model client receives no further request

  Examples:
    | ending    |
    | closed    |
    | cancelled |
```
```gherkin
@mock-model
Scenario: C001-TS-01108 — Two clones close a running session at the same time
  Given a Client session and a clone of it, with a turn in which a "slow_echo" call waiting 60 000 ms runs
  When the two clones close the session at the same time
  Then both close calls complete without an error
  And the stream yields exactly one result message, with terminal reason "aborted_tools", and then ends
```

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
