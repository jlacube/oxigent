---
id: "C001-CAP-01"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Query API and agent loop"
---
# C001-CAP-01 — Query API and agent loop: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-01.

### C001-US-0101 — Run a one-shot query and consume its messages as a stream
- **As a** P-02 Rust SDK developer
- **I want** to call `query()` with a prompt and options and receive the run's messages as a Rust `Stream`
- **So that** I can embed an agent in my Rust program without a subprocess
- **Value / outcome:** the primary entry point of the SDK, with no Claude Code CLI to install
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** F-04 is kept as a Rust `query()` returning a `Stream` with close and cancellation, and F-01 is replaced by an in-process event stream with no subprocess and no control protocol (C001-DEC-005, C001-NG-01, C001-NG-02). Single-shot prompt input per F-05. The TypeScript contract for a failed single-shot run (error result, then a thrown error, F-04) gets a Rust mapping in requirements under constitution Principle 5. An event can follow the result message, so consumers drain the stream (F-04).
- **Out of scope:** priority and origin semantics of prompt input (F-40, later).
- **Requirements:** C001-REQ-0101, C001-REQ-0102, C001-REQ-0103
- **Traces to:** C001-GOAL-01, C001-GOAL-02; F-01, F-04, F-05; RC-03; C001-DEC-002, C001-DEC-003, C001-DEC-005

### C001-US-0102 — Let the agent loop run tool calls until the model ends its turn
- **As a** P-02 Rust SDK developer
- **I want** the runtime to execute the tool calls the model requests, send their results back and continue until the model ends the turn
- **So that** one prompt can complete a multi-step task
- **Value / outcome:** the agent loop that the Claude Code CLI provided in the TypeScript design now runs in-process
- **Priority:** Must · **Size hint:** L · **Capability:** C001-CAP-01
- **Context & notes:** Stop-reason contract of RC-02 (`tool_use`, `end_turn`, `stop_sequence`, `max_tokens`, `pause_turn`, `refusal`, `model_context_window_exceeded`); one tool result per tool call, in one user message (RC-02). Each call passes the permission engine (C001-CAP-07) and runs through the tool framework (C001-CAP-03). Context overflow is handled by C001-CAP-10. The system prompt and loop prompts are written from scratch (C001-CON-07).
- **Requirements:** C001-REQ-0104, C001-REQ-0105, C001-REQ-0106, C001-REQ-0107, C001-REQ-0108, C001-REQ-0109, C001-REQ-0110, C001-REQ-0305
- **Traces to:** C001-GOAL-02, C001-GOAL-03; F-04; RC-02; C001-DEC-003

### C001-US-0103 — Hold a multi-turn conversation through a Client
- **As a** P-02 Rust SDK developer
- **I want** a builder-made `Client` to which I send follow-up messages, including image content, while the session stays open
- **So that** I can build chat-style and long-running agents
- **Value / outcome:** the streaming-input mode of the TypeScript SDK with an idiomatic Rust type
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** `Client` per C001-DEC-002 (facade crate: `query()` plus a builder-made `Client`). Streaming input per F-05: a message sent while tools run reaches the model after those tool calls finish; each turn ends with its own result; results are matched to the messages that started them (F-05). Mid-session permission-mode change is C001-US-0702.
- **Requirements:** C001-REQ-0101, C001-REQ-0111, C001-REQ-0112, C001-REQ-0113, C001-REQ-0114, C001-REQ-0115, C001-REQ-0153
- **Traces to:** C001-GOAL-01; F-04, F-05; RC-03, RC-09; C001-DEC-002

### C001-US-0104 — Match on typed messages
- **As a** P-02 Rust SDK developer
- **I want** every message the runtime produces to be a variant of a typed Rust enum (assistant, user and tool result, system init, status, compact boundary, stream event, result), with an explicit fallback for unknown variants
- **So that** my code handles each kind of message exhaustively and keeps compiling when kinds are added
- **Value / outcome:** the TypeScript message union as Rust types, without a wire-format promise
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** F-06 is kept as Rust types: the five core types plus stream events, compact boundary and status (C001-DEC-005, C001-DEC-008). The init message reports session ID, working directory, model, permission mode and tool list (F-06). Forward-compatibility rules of F-06 (unknown values are tolerated). Message types live in the protocol layer without I/O (ideation §8).
- **Out of scope:** the long tail of message types (F-23, F-29 rate-limit events, F-40).
- **Requirements:** C001-REQ-0116, C001-REQ-0117, C001-REQ-0118, C001-REQ-0119, C001-REQ-0120, C001-REQ-0121, C001-REQ-0122
- **Traces to:** C001-GOAL-01; F-06; RC-03; C001-DEC-008

### C001-US-0105 — Receive partial message events while the model streams
- **As a** P-02 Rust SDK developer
- **I want** to opt in to partial events carrying text, tool-input and thinking deltas as the model generates them
- **So that** my user interface shows output as it is produced
- **Value / outcome:** responsive applications on long answers
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-01
- **Context & notes:** F-08: raw Messages API stream events; complete assistant messages still arrive; an interrupted stream still ends with a defined end event (F-08). Streaming transport per RC-01 (C001-CAP-02).
- **Requirements:** C001-REQ-0123, C001-REQ-0124, C001-REQ-0125, C001-REQ-0126
- **Traces to:** C001-GOAL-01; F-08; RC-01, RC-03

### C001-US-0106 — Read the outcome of a run from its result message
- **As a** P-02 Rust SDK developer
- **I want** each turn to end with a result message that states success or the error subtype, the terminal reason, the final text, the duration, the number of turns, usage, cost and the permission denials
- **So that** I can tell why a run stopped and what it cost
- **Value / outcome:** one place to check the outcome of every turn
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** F-07 is kept. A `success` subtype does not imply an answer; `is_error` is checked (F-07). Terminal reasons and subtypes that belong to later features (structured output, hooks, background work, tool deferral) are not produced; requirements list the slice's set. Usage and cost come from C001-US-0207; denials from C001-US-0708.
- **Out of scope:** `error_max_structured_output_retries` and `structured_output` (F-28, later).
- **Requirements:** C001-REQ-0114, C001-REQ-0127, C001-REQ-0128, C001-REQ-0129, C001-REQ-0130, C001-REQ-0131, C001-REQ-0225
- **Traces to:** C001-GOAL-01; F-07; RC-02, RC-05

### C001-US-0107 — Bound a run by turns and by budget
- **As a** P-02 Rust SDK developer
- **I want** to set a maximum number of turns and a maximum estimated spend in USD for a run
- **So that** a run cannot loop or spend without limit
- **Value / outcome:** predictable cost and duration of embedded agents
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-01
- **Context & notes:** `maxTurns` and `maxBudgetUsd` (F-07, F-09). The budget is compared after each response and can overshoot by one response (F-07, RC-05). The TypeScript SDK treats 0 turns as unlimited and rejects a budget of 0 (F-07); the Rust value semantics are set in requirements. Limit outcomes appear as result subtypes (C001-US-0106).
- **Requirements:** C001-REQ-0132, C001-REQ-0133, C001-REQ-0134, C001-REQ-0135, C001-REQ-0136, C001-REQ-0138
- **Traces to:** C001-GOAL-01; F-07, F-09; RC-02, RC-05

### C001-US-0108 — Interrupt a turn, cancel a query or close a session
- **As a** P-02 Rust SDK developer
- **I want** to interrupt the running turn, cancel a query, or close a session, and get a defined end of the message stream in each case
- **So that** my application stays responsive and releases its resources
- **Value / outcome:** user-controlled stop of an agent at any time
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** F-15 interrupt and F-04 close and cancellation are kept (C001-DEC-005). RC-09: an interrupt cancels the running tool call and the turn; messages queued earlier are then sent; the interrupted turn ends with an `error_during_execution` result (F-15). Running shell commands stop with their process trees (C001-US-0504). Interrupt, cancel, close and drop: C001-IF-001 §14 (C001-DEC-002 leaves cancellation details to the spec).
- **Requirements:** C001-REQ-0113, C001-REQ-0137, C001-REQ-0138, C001-REQ-0139, C001-REQ-0140, C001-REQ-0141, C001-REQ-0142, C001-REQ-0143, C001-REQ-0154, C001-REQ-0311
- **Traces to:** C001-GOAL-01; F-04, F-15; RC-09; C001-DEC-002

### C001-US-0109 — Handle failures through typed errors
- **As a** P-02 Rust SDK developer
- **I want** every failure that the SDK reports outside the message stream to be a variant of a typed error enum
- **So that** I can match failures and recover without parsing message strings
- **Value / outcome:** explicit, matchable errors instead of the TypeScript SDK's plain error strings
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** F-14 is replaced by a native typed error set; process-exit and CLI-launch errors are dropped (C001-DEC-005; constitution Principle 5). In-band failures stay in messages: result error subtypes (F-07), assistant-message errors and retry events (C001-US-0205). Tool failures do not fail the query (F-14, C001-US-0302). Library code does not panic on recoverable conditions (Principle 5). Variants: C001-IF-001 §13; codes: [errors.md](../../50-interfaces/errors.md).
- **Requirements:** C001-REQ-0122, C001-REQ-0143, C001-REQ-0144, C001-REQ-0145, C001-REQ-0146, C001-REQ-0153, C001-REQ-0206, C001-REQ-0224, C001-REQ-0307, C001-REQ-0308, C001-REQ-0310
- **Traces to:** C001-GOAL-01; F-14; RC-01, RC-02

### C001-US-0110 — Configure a query through a typed options builder
- **As a** P-02 Rust SDK developer
- **I want** to set the core options (working directory, additional directories, limits, partial messages, and the options owned by other capabilities) through a builder with typed values
- **So that** invalid configurations are rejected before the first model request
- **Value / outcome:** the TypeScript `Options` object as an idiomatic Rust builder
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-01
- **Context & notes:** F-09 is kept in part: without CLI-process fields (executable path and arguments, extra arguments, custom spawn, debug file) and without fields of later features (C001-DEC-005). Fields owned elsewhere: model and fallback (C001-US-0203), system prompt (C001-US-1101), tools (C001-US-0303), permissions (C001-CAP-07), settings sources (C001-US-0801), sessions (C001-CAP-09), environment of tool subprocesses (C001-US-0503). Project settings load from the working directory's `.claude/` folder with no parent fallback (F-09). Builder design points: C001-OA-002.
- **Requirements:** C001-REQ-0135, C001-REQ-0147, C001-REQ-0148, C001-REQ-0149, C001-REQ-0150, C001-REQ-0213, C001-REQ-0235
- **Traces to:** C001-GOAL-01; F-09; RC-02; C001-DEC-002

### C001-US-0111 — Receive runtime diagnostics through one documented channel
- **As a** P-02 Rust SDK developer
- **I want** the runtime's diagnostic output (warnings such as skipped settings entries, and debug traces) delivered through one documented mechanism that I switch on and route
- **So that** I can troubleshoot runs without a CLI child process's standard error
- **Value / outcome:** a replacement for the TypeScript `stderr` and `debug` options
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-01
- **Context & notes:** F-09: the `stderr` and `debug` options act on the CLI child process and are replaced by a diagnostics mechanism defined in the spec (C001-DEC-005). No secrets in diagnostics (NFR-D-03). Diagnostics never leave the process unless the developer routes them (C001-CON-05). The mechanism is chosen in the interface and architecture steps.
- **Requirements:** C001-REQ-0151, C001-REQ-0152
- **Traces to:** C001-GOAL-01; F-09, F-14; C001-DEC-005; NFR-D-03
