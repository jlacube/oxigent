---
id: "C001-CAP-01"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Query API and agent loop"
---
# C001-CAP-01 — Requirements

Stories: [stories.md](stories.md). Statements name the system *the SDK*: the oxigent crates of
C001-CON-02 as a P-02 developer uses them. Greenfield change: requirements carry no Delta
([current-state.md](../../10-context/current-state.md)). A **Parity note** records a deliberate
difference from `@anthropic-ai/claude-agent-sdk` 0.3.332 (C001-DEC-007, C001-DEC-008, DOD-G-07).

### C001-REQ-0101 — Deliver a session's messages on one ordered stream
- **Pattern:** event-driven
- **Statement:** WHEN the developer starts a query with `query()` or opens a `Client` session, THE SDK SHALL deliver every message of that session on one asynchronous message stream (a Rust `Stream`) in the order in which it produces the messages.
- **Rationale:** F-04 kept as a Rust `Stream`; F-01 replaced by an in-process event stream (C001-DEC-005); `Client` per C001-DEC-002; RC-03.
- **Stories:** C001-US-0101, C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0101.1

### C001-REQ-0102 — Run the agent loop without an agent subprocess
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT start a subprocess to run the agent loop or to send a model request.
- **Rationale:** C001-CON-01, C001-DEC-003, C001-NG-01; F-01 replaced (C001-DEC-005); C001-SC-02. Tool subprocesses (C001-CAP-05) and the key helper (C001-REQ-0207) are not agent subprocesses.
- **Stories:** C001-US-0101
- **Priority:** Must
- **Acceptance:** C001-AC-0102.1

### C001-REQ-0103 — End a one-shot query's stream after its result
- **Pattern:** event-driven
- **Statement:** WHEN the turn of a query started with `query()` produces its result message, THE SDK SHALL end the message stream after that result message without an error item, whether the result reports success or an error.
- **Rationale:** Story C001-US-0101 asks for a Rust mapping of the F-04 failed-run contract under constitution Principle 5: the result message is the one in-band report of the outcome (C001-REQ-0131); typed errors cover failures outside it (C001-REQ-0144).
- **Parity note:** The reference yields the error result and then throws an error carrying the failure text (F-04); here the stream ends normally and the consumer reads the subtype and `is_error`.
- **Stories:** C001-US-0101
- **Priority:** Must
- **Acceptance:** C001-AC-0103.1

### C001-REQ-0104 — Run requested tool calls and continue the turn
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `tool_use`, THE SDK SHALL run the tool calls of that response and send their results to the model in the turn's next model request.
- **Rationale:** RC-02 loop contract; F-04 per-turn model. Each call first passes input validation and the permission engine (C001-REQ-0305). One model request with the SDK-side work it triggers is the agent step of NFR-D-02 (ideation G-6).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0104.1

### C001-REQ-0105 — Answer every tool call once, in one user message
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL answer the tool calls of a model response with exactly one tool result per call, each referencing its call's ID, all in one user message and in the order of the calls in the response.
- **Rationale:** RC-02 (one `tool_result` per `tool_use` block, in one user message). The order holds when calls run concurrently (C001-REQ-0318).
- **Stories:** C001-US-0102, C001-US-0304
- **Priority:** Must
- **Acceptance:** C001-AC-0105.1

### C001-REQ-0106 — End the turn when the model ends it
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `end_turn` or `stop_sequence`, THE SDK SHALL end the turn with a result message of subtype `success` and terminal reason `completed`.
- **Rationale:** RC-02. An empty `end_turn` after tool results also ends the turn; the SDK does not resend the same request (RC-02).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0106.1

### C001-REQ-0107 — Stop on a truncated response without running its tool calls
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `max_tokens`, THE SDK SHALL end the turn with a result message of subtype `success`, terminal reason `completed` and stop reason `max_tokens`, without running any tool call of that response.
- **Rationale:** RC-02 (`max_tokens` means truncated; an incomplete `tool_use` is not run). Calls left without a result get one per C001-REQ-0138.
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0107.1
- **Open items:** The reference may also report the assistant-message error `max_output_tokens` (F-07); to be checked against the opt-in differential oracle (C001-DEC-003).

### C001-REQ-0108 — Continue a paused turn
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `pause_turn`, THE SDK SHALL send a further model request whose conversation ends with the paused response's content unchanged.
- **Rationale:** RC-02 (a server-side tool loop hit its iteration limit; server-side WebSearch, C001-CAP-06). Each continuation is a model request, so the max-turns limit and the budget bound it (C001-REQ-0132, C001-REQ-0133).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0108.1
- **Open items:** RC-02 recommends a retry cap for `pause_turn`; the reference's cap is not documented in C001-R-003, so this slice bounds continuations through C001-REQ-0132 and C001-REQ-0133 only.

### C001-REQ-0109 — End the turn on a refusal with no fallback left
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `refusal` and no untried fallback model remains (C001-REQ-0214), THE SDK SHALL end the turn with a result message of subtype `success`, terminal reason `completed` and stop reason `refusal`.
- **Rationale:** RC-02 (`refusal` carries stop details and can be retried on a fallback model); RC-06.
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0109.1

### C001-REQ-0110 — Reject an unknown stop reason
- **Pattern:** unwanted-behaviour
- **Statement:** IF a model response ends with a stop reason that the SDK does not know, THEN THE SDK SHALL end the turn with a result message of subtype `error_during_execution` whose errors list names that stop reason.
- **Rationale:** The forward-compatibility rules of F-06 apply to messages the SDK emits, not to loop control: with an unknown stop reason the SDK cannot tell whether to continue. `model_context_window_exceeded` is a known stop reason, handled by C001-CAP-10 (RC-08). The result carries no terminal reason (C001-REQ-0145).
- **Stories:** C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0110.1

### C001-REQ-0111 — Start a turn for a message sent while idle
- **Pattern:** complex
- **Statement:** WHILE a `Client` session is open and no turn runs, WHEN the developer sends a user message, THE SDK SHALL start a new turn with that message.
- **Rationale:** F-05 streaming input as an idiomatic `Client` (C001-DEC-002); RC-03.
- **Stories:** C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0111.1

### C001-REQ-0112 — Deliver a message sent during a turn
- **Pattern:** complex
- **Statement:** WHILE a turn of a `Client` session runs, WHEN the developer sends a user message, THE SDK SHALL include that message in the turn's next model request, after the tool calls of the current model response have finished.
- **Rationale:** F-05 and RC-09 (a message sent while tools run reaches the model after those tool calls finish, within the same turn).
- **Stories:** C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0112.1

### C001-REQ-0113 — Start a new turn for undelivered messages
- **Pattern:** event-driven
- **Statement:** WHEN a turn ends while user messages sent during it have not reached the model, THE SDK SHALL start a new turn with those messages.
- **Rationale:** F-05 (if the turn ends first, a new turn starts); F-15 and RC-09 (messages queued before an interrupt are sent afterwards). Closing the session overrides this (C001-REQ-0142).
- **Stories:** C001-US-0103, C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0113.1

### C001-REQ-0114 — Match results to the messages they answer
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL list in each result message the message IDs of the user messages that the turn answered.
- **Rationale:** F-05 (`uuid` on the sent message, `user_message_uuids` on the result).
- **Stories:** C001-US-0103, C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0114.1

### C001-REQ-0115 — Send image content of user messages
- **Pattern:** event-driven
- **Statement:** WHEN a user message sent to a `Client` contains an image given as base64 data with media type `image/png`, `image/jpeg`, `image/gif` or `image/webp`, THE SDK SHALL send that image to the model as an image content block of that user message.
- **Rationale:** F-05 (image input through Messages API content blocks with a base64 source). The media type is a value of the closed `ImageMediaType` enum of the user-input type (C001-IF-001 §2), so an image of another media type cannot be given to the SDK; a later release can add a variant (C001-REQ-0122). Invalid image data: C001-REQ-0153.
- **Stories:** C001-US-0103
- **Priority:** Must
- **Acceptance:** C001-AC-0115.1

### C001-REQ-0116 — Represent messages as one typed enum
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL represent every message it produces as a variant of one public message enum with variants for assistant messages, user messages including tool results, system messages, stream events and result messages, where system messages have the subtypes init, status, compact boundary and the subtypes that C001-REQ-0222 (API retry) and C001-US-0708 (permission denied) require.
- **Rationale:** F-06 kept as Rust types (C001-DEC-005, C001-DEC-008); the types live in the protocol layer, crate `oxigent-protocol`, without I/O (ideation §8, Q-names-02). Status and compact-boundary content: C001-CAP-07, C001-CAP-10.
- **Parity note:** The reference union has 40 members (F-06); the long tail (F-23, rate-limit events of F-29, F-40) is later.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0116.1

### C001-REQ-0117 — Tolerate unknown message kinds and fields
- **Pattern:** event-driven
- **Statement:** WHEN the SDK deserialises a message from JSON that has an unknown type, subtype or field, THE SDK SHALL return a message value instead of an error, using the unknown-message variant that holds the raw JSON for an unknown message type or subtype, and the unknown user content block that holds the raw JSON of the tool-result block for a tool-result content item of unknown type.
- **Rationale:** F-06 forward-compatibility rules (unknown values and fields are tolerated); explicit unknown-variant fallback (ideation §8, C001-R-002). A tool-result content item has no unknown variant of its own, so the whole tool-result block is kept as the unknown user content block: recorded as built in Q-serdeasbuilt-01 (10-spec questions-log Round 19, hand-off §4 item 3; C001-IF-002 §1). Which unknown fields a message keeps: C001-REQ-0118.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0117.1

### C001-REQ-0118 — Round-trip messages through JSON
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL serialise every message to JSON such that deserialising that JSON returns an equal message, where a message deserialised from JSON keeps the unknown fields of its message-level objects (C001-IF-002 §1) and drops the unknown fields of its nested content blocks and `Usage`, `ModelUsage`, `ImageSource`, `ToolResultBlock`, `CompactMetadata` and `PermissionDenial` values.
- **Rationale:** The CLI app's JSON-lines stream carries the protocol types (C001-DEC-010); it is no wire-format promise towards Claude Code (C001-CON-09, C001-NG-02). Scope recorded as built in Q-serdeasbuilt-01 (10-spec questions-log Round 19, hand-off §4 item 1): a lossless trip of nested values would need catch-all fields on every nested type (the rejected option). Values held as raw JSON (the unknown-message variant, unknown content blocks, a tool-result block with an unknown content item, C001-REQ-0117) round-trip unchanged.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0118.1

### C001-REQ-0119 — Start every session with an init message
- **Pattern:** event-driven
- **Statement:** WHEN a query or `Client` session starts, THE SDK SHALL emit as the session's first message a system init message carrying the session ID, the working directory, the model ID in use, the permission mode, the names of the available tools, the credential source (C001-REQ-0205) and the SDK version.
- **Rationale:** F-06 init fields; F-03 credential source. Session ID semantics: C001-CAP-09.
- **Parity note:** The reference init also lists MCP servers, slash commands, skills, plugins, agents, output style, betas and a capabilities array (later features) and reports `claude_code_version`; here the SDK version takes its place.
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0119.1

### C001-REQ-0120 — Identify every message
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give every message it produces the session ID and a message ID (a UUID) that is unique within the session.
- **Rationale:** F-06 (`uuid` and `session_id` on every message).
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0120.1

### C001-REQ-0121 — Emit one assistant message per content block
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL emit one assistant message per content block of a model response, each carrying the response's API message ID.
- **Rationale:** F-06 (one content block per assistant message; the messages of one response share `message.id`). The shared ID drives usage de-duplication (C001-REQ-0233).
- **Stories:** C001-US-0104
- **Priority:** Must
- **Acceptance:** C001-AC-0121.1

### C001-REQ-0122 — Let public enums gain variants without a breaking change
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL declare its public message, message-subtype and error enums so that a minor release can add a variant without breaking code that compiled against the previous release.
- **Rationale:** Story C001-US-0104 (code keeps compiling when kinds are added); constitution Principle 3. The facade `oxigent` and `oxigent-protocol` carry the semver promise (Q-crates-01). Public enums and read-only structs are `#[non_exhaustive]` (C001-IF-001 §1, C001-IF-002).
- **Stories:** C001-US-0104, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0122.1

### C001-REQ-0123 — Emit raw stream events when partial messages are on
- **Pattern:** optional-feature
- **Statement:** WHERE partial messages are enabled, THE SDK SHALL emit a stream-event message carrying each raw Messages API stream event of a model response other than `ping` and `error` (`message_start`, `content_block_start`, `content_block_delta` with text, input-JSON and thinking deltas, `content_block_stop`, `message_delta`, `message_stop`) in the order received.
- **Rationale:** F-08; streaming transport of RC-01 (C001-CAP-02). The list in the statement names the event types known in CHG-001 and is no closed set: an event of a type that the Messages API adds later is emitted unchanged as well, a `ping` event is not emitted, and an `error` event ends the response as a failure (C001-IF-014 §5 and §7; Q-streamevent-01, C001-REQ-0117).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0123.1

### C001-REQ-0124 — Keep complete assistant messages when partial messages are on
- **Pattern:** optional-feature
- **Statement:** WHERE partial messages are enabled, THE SDK SHALL emit each complete assistant message before the stream event that stops its content block.
- **Rationale:** F-08 (complete assistant messages still arrive, each before its block's `content_block_stop`).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0124.1

### C001-REQ-0125 — Close a cut response stream with message_stop
- **Pattern:** complex
- **Statement:** WHILE partial messages are enabled, WHEN a model response stream is cut by an interrupt, a cancellation or a transport failure before its `message_stop` event, THE SDK SHALL emit a `message_stop` stream event for that response before any later message of the session.
- **Rationale:** F-08 (a cut stream still gets `message_stop`; `content_block_stop` and `message_delta` may be missing).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0125.1

### C001-REQ-0126 — Emit no stream events by default
- **Pattern:** optional-feature
- **Statement:** WHERE partial messages are disabled, which is the default, THE SDK SHALL NOT emit stream-event messages.
- **Rationale:** F-08, F-09 (`includePartialMessages` defaults to false).
- **Stories:** C001-US-0105
- **Priority:** Should
- **Acceptance:** C001-AC-0126.1

### C001-REQ-0127 — End every turn with one result message
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL end every turn that is not cancelled (C001-REQ-0140, C001-REQ-0141) with exactly one result message.
- **Rationale:** F-05, F-07 (a result message ends each turn).
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0127.1

### C001-REQ-0128 — Report the outcome fields of a turn
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL give each result message these fields: the subtype; `is_error`; the terminal reason where C001-REQ-0130 assigns one; the stop reason of the turn's last model response; for subtype `success`, the result text, being the text of the turn's last assistant response; for an error subtype, the errors list; when a Messages API failure ended the turn, the HTTP status of the failed response if that status is 400 or above (C001-REQ-0225); the wall-clock duration of the turn in milliseconds; the time spent in model requests in milliseconds; the number of model requests of the turn; the turn usage (C001-REQ-0230); the per-model usage (C001-REQ-0231); the total estimated cost in USD (C001-REQ-0232); the permission denials (C001-US-0708); the session ID; and the answered user-message IDs (C001-REQ-0114).
- **Rationale:** F-07 result fields as read for the slice (C001-DEC-005); F-29 for usage and cost.
- **Parity note:** Fields of later features are absent: `structured_output`, `deferred_tool_use`, timing fields other than the two durations, `fast_mode_state`, `credential_expires_at`, `origin`, `queued_turn_count` and `result_index` (F-07).
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0128.1

### C001-REQ-0129 — Use the slice's result subtypes
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL set the subtype of each result message to one of `success`, `error_max_turns`, `error_max_budget_usd` and `error_during_execution`.
- **Rationale:** F-07 subtypes as read for the slice (C001-DEC-005).
- **Parity note:** `error_max_structured_output_retries` belongs to structured output (F-28, later) and is not produced in CHG-001.
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0129.1

### C001-REQ-0130 — Use the slice's terminal reasons
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL take the terminal reason of a result message only from `completed`, `max_turns`, `budget_exhausted`, `aborted_streaming`, `aborted_tools`, `api_error`, `turn_setup_failed`, `prompt_too_long` and `rapid_refill_breaker`, each assigned by the requirement that names it.
- **Rationale:** F-07 lists 19 values; the requirements of this capability, of C001-CAP-02 and of C001-CAP-10 (`prompt_too_long`, `rapid_refill_breaker`; C001-US-1003) assign these nine.
- **Parity note:** The other ten reference values (`tool_deferred`, `hook_stopped`, `stop_hook_prevented`, `background_requested`, `blocking_limit`, `image_error`, `model_error`, `malformed_tool_use_exhausted`, `structured_output_retry_exhausted`, `tool_deferred_unavailable`) are not produced in CHG-001; consumers tolerate unknown values (F-06).
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0130.1

### C001-REQ-0131 — Flag error outcomes
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL set `is_error` of a result message to true exactly when its subtype is an error subtype or its terminal reason is `api_error`.
- **Rationale:** F-07 (`success` does not imply an answer; check `is_error`); C001-REQ-0225.
- **Stories:** C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0131.1

### C001-REQ-0132 — Stop at the max-turns limit
- **Pattern:** complex
- **Statement:** WHERE a max-turns limit is set, WHEN the number of model requests in the turn reaches that limit and the last response ends with stop reason `tool_use` or `pause_turn`, THE SDK SHALL end the turn with a result message of subtype `error_max_turns` and terminal reason `max_turns`, without running that response's tool calls or sending a further model request.
- **Rationale:** F-07, F-09 (`maxTurns` counts the model requests of a turn: tool-call rounds plus the final one). Leaving the option unset means no limit (C001-REQ-0135). Calls left without a result get one per C001-REQ-0138.
- **Stories:** C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0132.1
- **Open items:** Whether the reference runs the last response's tool calls before it stops is not documented (C001-R-001 F-07); to be checked against the differential oracle.

### C001-REQ-0133 — Stop when the budget is spent
- **Pattern:** complex
- **Statement:** WHERE a maximum budget in USD is set, WHEN the session's cumulative estimated cost (C001-REQ-0232) reaches or exceeds that budget after a model response that ends with stop reason `tool_use` or `pause_turn`, THE SDK SHALL end the turn with a result message of subtype `error_max_budget_usd` and terminal reason `budget_exhausted`, without running that response's tool calls or sending a further model request.
- **Rationale:** F-07 and RC-05 (the budget is compared after each response, so spend can overshoot by one response). The budget covers the whole session (F-26: clearing a conversation restarts it). Leaving the option unset means no limit.
- **Stories:** C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0133.1

### C001-REQ-0134 — Refuse a turn once the budget is spent
- **Pattern:** complex
- **Statement:** WHERE a maximum budget in USD is set, WHEN a turn starts while the session's cumulative estimated cost already reaches or exceeds that budget, THE SDK SHALL end the turn with a result message of subtype `error_max_budget_usd` and terminal reason `budget_exhausted` without sending a model request.
- **Rationale:** Follows from C001-REQ-0133 for the next turn of a `Client` session (F-07).
- **Stories:** C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0134.1

### C001-REQ-0135 — Reject invalid limit values
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets a max-turns limit of 0 or a maximum budget that is not a finite number greater than 0, THEN THE SDK SHALL reject the options with a typed configuration error that names the option.
- **Rationale:** Story C001-US-0107 leaves the Rust value semantics to requirements; constitution Principle 5. No limit is expressed by leaving the option unset.
- **Parity note:** The reference treats `maxTurns: 0` as unlimited and rejects `maxBudgetUsd: 0` (F-07); here a limit of 0 turns is rejected as well.
- **Stories:** C001-US-0107, C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0135.1

### C001-REQ-0136 — Require prices when a budget is set
- **Pattern:** unwanted-behaviour
- **Statement:** IF a maximum budget is set and the release's model table has no price for the model in use or for a fallback model, THEN THE SDK SHALL reject the options with a typed configuration error that names the model.
- **Rationale:** The budget relies on the client-side cost estimate (RC-05, C001-REQ-0232); without a price the estimate stays at 0 USD and the budget never ends a run (C001-REQ-0234).
- **Parity note:** The reference carries prices for its own models and has no such check; here a model ID without a price, for example a gateway model, cannot be combined with a budget.
- **Stories:** C001-US-0107, C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0136.1

### C001-REQ-0137 — Interrupt a running turn
- **Pattern:** event-driven
- **Statement:** WHEN the developer interrupts a running turn of a `Client` session, THE SDK SHALL stop the model request or the tool calls in progress and end the turn with a result message of subtype `error_during_execution` and terminal reason `aborted_streaming` when a model response was streaming, or `aborted_tools` when tool calls were running.
- **Rationale:** F-15 interrupt kept (C001-DEC-005); RC-09. Shell commands stop with their process trees (C001-US-0504); custom tool handlers per C001-REQ-0311; queued messages per C001-REQ-0113.
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0137.1

### C001-REQ-0138 — Close tool calls left without a result
- **Pattern:** event-driven
- **Statement:** WHEN a turn ends while a tool call of the turn has no tool result, THE SDK SHALL record for that call an error tool result that states why the call did not complete.
- **Rationale:** RC-02 (every `tool_use` needs a `tool_result`): the session's next model request stays valid after an interrupt (C001-REQ-0137), a limit (C001-REQ-0132, C001-REQ-0133) or a truncated response (C001-REQ-0107). RC-09 (a tool that was running is not rerun).
- **Stories:** C001-US-0108, C001-US-0107
- **Priority:** Must
- **Acceptance:** C001-AC-0138.1

### C001-REQ-0139 — Accept an interrupt while idle
- **Pattern:** complex
- **Statement:** WHILE no turn of a `Client` session runs, WHEN the developer interrupts the session, THE SDK SHALL complete the interrupt request without changing the session.
- **Rationale:** F-15 (the reference resolves an interrupt call with a receipt).
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0139.1

### C001-REQ-0140 — Cancel a query or a session
- **Pattern:** event-driven
- **Statement:** WHEN the developer cancels a query or a `Client` session, THE SDK SHALL stop the model request and the tool calls in progress and end the message stream with a typed cancellation error as its last item.
- **Rationale:** F-04 cancellation kept (C001-DEC-005); the reference's iterator throws `AbortError` (F-14). Shape: `cancel()`, `CancelHandle` and `Error::Cancelled` (C001-IF-001 §2, §14), within C001-DEC-002. Process trees: C001-US-0504.
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0140.1

### C001-REQ-0141 — Stop work when the stream or the Client is dropped
- **Pattern:** event-driven
- **Statement:** WHEN the developer drops a session's message stream or its `Client` before the session has ended, THE SDK SHALL stop the model request and the tool calls in progress.
- **Rationale:** RC-09; story C001-US-0108 (the application releases its resources).
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0141.1

### C001-REQ-0142 — Close a Client session
- **Pattern:** event-driven
- **Statement:** WHEN the developer closes a `Client` session, THE SDK SHALL interrupt the running turn if there is one, start no further turn and end the message stream after the last message it has produced.
- **Rationale:** F-04 `close()` kept (C001-DEC-005); the interrupted turn ends per C001-REQ-0137. `Client::close` completes when the stream has produced its last message (C001-IF-001 §2, §14). Closing again: C001-REQ-0154.
- **Parity note:** The reference's `close()` ends the CLI process at once (F-04); here the running turn first ends with its result message.
- **Stories:** C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0142.1

### C001-REQ-0143 — Reject use of a closed session
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sends a user message to, or interrupts, a `Client` session that was closed or cancelled, THEN THE SDK SHALL return a typed session-closed error.
- **Rationale:** Constitution Principle 5. `Error::SessionClosed`, code ERR-SES-003 ([errors.md](../../50-interfaces/errors.md) §1). A repeated close is no error (C001-REQ-0154).
- **Parity note:** The reference fails with the untyped message "ProcessTransport is not ready for writing" (F-14).
- **Stories:** C001-US-0108, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0143.1

### C001-REQ-0144 — Report errors as one typed enum
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL report every error of the public functions and streams that the `oxigent` crate defines, including error items of the message stream, as a variant of one public error enum that implements `std::error::Error`, is `Send`, `Sync` and `'static`, and converts with `From` from the `ProtocolError` and `RuleParseError` types of `oxigent-protocol`.
- **Rationale:** F-14 replaced by a native typed error set (C001-DEC-005); constitution Principle 5 (`thiserror`). Variants: `oxigent::Error` (C001-IF-001 §13); codes: [errors.md](../../50-interfaces/errors.md) §1. No secrets in error text (NFR-D-03). Scope: Q-errscope-01 (10-spec questions-log Round 17, defect D-003). `oxigent-protocol` cannot depend on `oxigent` (C001-CON-12), so its own fallible items keep the error types that C001-IF-002 declares, also where `oxigent` re-exports them. Its third public error type, `IdParseError`, has no conversion: the facade takes session IDs as text and reports an ID that is not a UUID as `Error::SessionNotFound` (C001-IF-001 §13; critic CR-44).
- **Parity note:** The reference has one error class, `AbortError`, and reports every other failure as a plain `Error` with a message (F-14); its process-exit and CLI-launch errors have no counterpart.
- **Stories:** C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0144.1

### C001-REQ-0145 — Report other turn failures in the result
- **Pattern:** unwanted-behaviour
- **Statement:** IF a failure that is neither a Messages API failure nor a tool failure ends a turn, THEN THE SDK SHALL end the turn with a result message of subtype `error_during_execution` whose errors list describes the failure, with terminal reason `turn_setup_failed` when the failure occurred before the turn's first model request and with no terminal reason when it occurred after that request.
- **Rationale:** F-07 (a crash yields a final `error_during_execution` result). None of the slice's terminal reasons (C001-REQ-0130) describes a failure after the first model request, for example a transcript write failure or an unknown stop reason (C001-REQ-0110); failures before that request include a key helper that keeps failing (C001-REQ-0210) and a transcript of a new session that cannot be created at the first turn's setup (C001-REQ-0901, Q-transcriptcreate-01); the field is optional (C001-IF-002 §5), as the turn state machine records ([state-machines.md](../../40-domain/state-machines.md) §1). `is_error` is true through the subtype (C001-REQ-0131). Messages API failures: C001-REQ-0224, C001-REQ-0225; tool failures: C001-REQ-0310.
- **Stories:** C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0145.1

### C001-REQ-0146 — Do not panic on recoverable conditions
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT panic in library code on a recoverable condition, including malformed Messages API data, an invalid option value, a failing or panicking tool handler, a failed file-system operation and a failed subprocess.
- **Rationale:** Constitution Principle 5.
- **Stories:** C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0146.1

### C001-REQ-0147 — Reject missing directories
- **Pattern:** unwanted-behaviour
- **Statement:** IF the working directory or an additional directory does not exist or is not a directory when the developer builds the options, THEN THE SDK SHALL reject the options with a typed configuration error that names that directory.
- **Rationale:** F-09 (`cwd`, `additionalDirectories`); story C001-US-0110 (invalid configurations are rejected before the first model request).
- **Stories:** C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0147.1

### C001-REQ-0148 — Default the working directory
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no working directory, THE SDK SHALL use the process's current working directory at the time the options are built.
- **Rationale:** F-09 (`cwd` defaults to `process.cwd()`). Settings files found from the working directory: C001-CAP-08.
- **Stories:** C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0148.1

### C001-REQ-0149 — Resolve relative additional directories
- **Pattern:** event-driven
- **Statement:** WHEN the developer gives an additional directory as a relative path, THE SDK SHALL resolve it against the working directory.
- **Rationale:** Makes C001-REQ-0147 independent of the process directory. Access granted by added directories: C001-US-0705.
- **Stories:** C001-US-0110
- **Priority:** Should
- **Acceptance:** C001-AC-0149.1

### C001-REQ-0150 — Offer the core options as typed builder settings
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL offer the working directory, the additional directories, the max-turns limit, the maximum budget in USD and the partial-messages switch as typed settings of the options builder.
- **Rationale:** F-09 kept in part (C001-DEC-005); builder design points in C001-OA-002. Options owned elsewhere: model and fallback (C001-CAP-02), system prompt (C001-US-1101), tools (C001-CAP-03), permissions (C001-CAP-07), settings sources (C001-US-0801), sessions (C001-CAP-09), environment of tool subprocesses (C001-US-0503).
- **Parity note:** The reference's CLI-process options (`pathToClaudeCodeExecutable`, `executable`, `executableArgs`, `extraArgs`, `spawnClaudeCodeProcess`, `debugFile`) have no counterpart; `stderr` and `debug` give way to diagnostics (C001-REQ-0151) and `abortController` to cancellation (C001-REQ-0140).
- **Stories:** C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0150.1

### C001-REQ-0151 — Deliver diagnostics through one mechanism
- **Pattern:** optional-feature
- **Statement:** WHERE the developer enables diagnostics, THE SDK SHALL deliver each warning and debug trace it produces as a diagnostic record with a severity level, a message and the session ID, through one documented diagnostics mechanism.
- **Rationale:** F-09 (`stderr` and `debug` replaced, C001-DEC-005); the mechanism is the `DiagnosticSink` trait, with optional `tracing` forwarding (C001-IF-001 §12; codes in [errors.md](../../50-interfaces/errors.md) §5). No secrets in diagnostic records (NFR-D-03).
- **Parity note:** The reference forwards the CLI child's standard error to a `stderr` callback and writes debug output (F-09); here the records come from the in-process runtime.
- **Stories:** C001-US-0111
- **Priority:** Should
- **Acceptance:** C001-AC-0151.1

### C001-REQ-0152 — Keep diagnostics inside the process unless routed
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT write diagnostics to standard output, standard error, a file or a network endpoint unless the developer routes them there.
- **Rationale:** C001-CON-05 (no network call the user did not initiate); story C001-US-0111.
- **Stories:** C001-US-0111
- **Priority:** Should
- **Acceptance:** C001-AC-0152.1

### C001-REQ-0153 — Reject an image with invalid data
- **Pattern:** unwanted-behaviour
- **Statement:** IF a user message given to `query()` or sent to a `Client` contains an image whose data is empty or is not valid base64 in the standard alphabet of RFC 4648 §4, THEN THE SDK SHALL reject that message with a typed invalid-input error before any model request for it, without adding the message to the session.
- **Rationale:** Constitution Principle 5 (typed errors; invalid input rejected before the first model request, story C001-US-0110). The Messages API refuses such an image with HTTP 400, and a refused message kept in the conversation would make every later request of the session fail (C001-REQ-0224). Unsupported media types cannot be given (C001-REQ-0115). Q-imageinput-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0103, C001-US-0109
- **Priority:** Should
- **Acceptance:** C001-AC-0153.1

### C001-REQ-0154 — Complete a repeated close
- **Pattern:** complex
- **Statement:** WHILE a `Client` session is closing, closed or cancelled, WHEN the developer closes it, THE SDK SHALL complete that close request without an error and without a further message once the message stream has ended.
- **Rationale:** `Client` is `Clone` and every clone shares the session (C001-IF-001 §2), so several owners can close it without coordinating; the first close governs the session's end (C001-REQ-0142). Sending to or interrupting a closed session stays an error (C001-REQ-0143). Q-closetwice-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0108
- **Priority:** Should
- **Acceptance:** C001-AC-0154.1
