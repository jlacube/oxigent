---
id: "C001-SPEC-DOMAIN"
artifact: spec/domain-model
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Domain model

Terms: [glossary-delta.md](glossary-delta.md). Lifecycles: [state-machines.md](state-machines.md).
Serialised forms: C001-IF-003 (messages), C001-IF-007 (settings), C001-IF-008 (trust record),
C001-IF-009 (transcript), C001-IF-015 (model table). Owning components:
[architecture.md](../60-architecture/architecture.md) §2.

## 1. Entity overview
```mermaid
classDiagram
  class Session {
    SessionId id
    PathBuf primary_cwd
    ModelId current_model
    PermissionMode mode
    SessionTotals totals
    bool persisted
  }
  class Turn {
    Vec~MessageId~ answered
    u32 model_requests
    TerminalReason terminal_reason
    ResultSubtype subtype
  }
  class ModelRequest {
    RequestKind kind
    ModelId model
    StopReason stop_reason
    Usage usage
  }
  class Message {
    <<enum>>
    Assistant
    User
    System
    StreamEvent
    Result
    Unknown
  }
  class ToolCall {
    String tool_use_id
    String tool_name
    Value input
    ToolCallState state
  }
  class ToolResult {
    bool is_error
    Option~ToolErrorKind~ error_kind
  }
  class PermissionContext {
    PermissionMode mode
    Vec~PermissionRule~ rules
    Vec~PathBuf~ working_dirs
    bool bypass_opt_in
  }
  class PermissionRule {
    RuleBehavior behavior
    String tool_name
    Option~String~ specifier
  }
  class SettingsLayer {
    LayerKind kind
    Option~PathBuf~ path
    Value content
  }
  class TrustRecord {
    Vec~TrustEntry~ entries
  }
  class Transcript {
    PathBuf path
    Vec~TranscriptRecord~ records
  }
  class SpillFile {
    PathBuf path
    u64 bytes
  }
  class Credential {
    Secret value
    CredentialSource source
  }
  class ModelTable {
    ModelId default_model
    Map aliases
    Map models
  }
  class ContextAccount {
    u64 context_size
    u64 threshold
    u8 consecutive_compactions
  }
  class ProjectContext {
    Vec~PathBuf~ files
    String text
  }
  Session "1" *-- "0..*" Turn
  Turn "1" *-- "1..*" ModelRequest
  Turn "1" --> "0..*" Message : produces
  ModelRequest "1" *-- "0..*" ToolCall
  ToolCall "1" -- "1" ToolResult
  Session "1" *-- "1" PermissionContext
  PermissionContext "1" o-- "0..*" PermissionRule
  SettingsLayer "1" o-- "0..*" PermissionRule
  Session "1" --> "1..5" SettingsLayer : applies
  Session "1" --> "0..1" Transcript : persisted as
  Session "1" --> "0..*" SpillFile
  Session "1" --> "1" Credential
  Session "1" --> "1" ContextAccount
  Session "1" --> "1" ProjectContext
  ModelRequest "1" --> "1" ModelTable : resolved by
  TrustRecord "1" --> "0..*" Session : decides trust of
```

## 2. Entities

### 2.1 Session
- **Owner:** C001-COMP-003 (runtime state); persisted by C001-COMP-007.
- **Attributes:** `id: SessionId` (UUID v4, lowercase hyphenated); `primary_cwd: PathBuf`
  (canonical absolute path; for a resumed or continued session the directory recorded in its
  transcript, C001-REQ-0929, C001-IF-001 §10); `additional_dirs: Vec<PathBuf>`; `current_model: ModelId` (after alias
  resolution and fallbacks); `untried_fallbacks: Vec<ModelId>`; `mode: PermissionMode`;
  `totals: SessionTotals` (per-model usage and cost, cumulative); `persisted: bool`;
  `system_prompt: SystemPromptSnapshot`; `pending_inputs: Vec<UserInput>` (messages sent while a
  turn runs); `state` (C001-SPEC-STATES §5).
- **Relationships:** has turns; has one permission context, one context account, one project
  context, one credential; persisted as at most one transcript; holds the session lock while open.
- **Invariants:**
  - **C001-INV-01** Every message of a session carries the session's ID and a message ID that is
    unique within the session (C001-REQ-0120).
  - **C001-INV-10** At most one query or process holds a session open without forking; a held
    session is marked by its session lock, and a transcript is only appended to, never rewritten;
    forking never changes the original transcript (C001-REQ-0919, C001-REQ-0922, C001-REQ-0905).

### 2.2 Turn
- **Owner:** C001-COMP-003.
- **Attributes:** `answered: Vec<MessageId>` (user messages the turn answers, C001-REQ-0114);
  `model_requests: u32` (agent-loop requests, counted against max turns, C001-REQ-0132);
  `started_at`, `ended_at`; `api_time: Duration`; `usage: Usage` (turn sum, C001-REQ-0230);
  `denials: Vec<PermissionDenial>`; `compactions_in_row: u8`; `subtype: ResultSubtype`;
  `terminal_reason: Option<TerminalReason>`; `stop_reason: Option<StopReason>`.
- **Relationships:** belongs to one session; contains model requests and tool calls; produces
  messages and exactly one result message unless cancelled.
- **Invariants:**
  - **C001-INV-03** A turn that is not cancelled ends with exactly one result message
    (C001-REQ-0127).
  - **C001-INV-04** `is_error` of a result message is true exactly when its subtype is an error
    subtype or its terminal reason is `api_error` (C001-REQ-0131).

### 2.3 ModelRequest
- **Owner:** C001-COMP-002 (sending), C001-COMP-003 (loop bookkeeping).
- **Attributes:** `kind: RequestKind` (`AgentLoop`, `Summary`, `WebFetchSecondary`,
  `WebSearchSecondary`); `model: ModelId`; `prefix_digest` (digest of tools, system prompt and
  project context); `attempt: u32` (retries); `api_message_id: Option<String>`;
  `stop_reason: Option<StopReason>`; `usage: Option<Usage>`; `emitted_content: bool` (an assistant
  message of the response was emitted, C001-REQ-0226).
- **Invariants:**
  - **C001-INV-05** The usage of one model response is counted once in turn, per-model and cost
    totals, keyed by its API message ID (C001-REQ-0233).
  - **C001-INV-11** Within a session, the request prefix (tool definitions, system prompt,
    project context) of agent-loop requests is byte-identical while model, tool set, system prompt
    configuration and effort are unchanged (C001-REQ-0227, C001-REQ-1105).

### 2.4 Message
- **Owner:** C001-COMP-001 (types), C001-COMP-003 (production).
- **Variants:** `Assistant` (one content block of a response), `User` (tool results and synthetic
  results), `System` (`Init`, `Status`, `CompactBoundary`, `ApiRetry`, `PermissionDenied`,
  `Informational`, `Unknown`), `StreamEvent`, `Result`, `Unknown` (raw JSON). Shapes: C001-IF-002,
  C001-IF-003. The subtype of a result message follows from its terminal reason (C001-IF-002 §5).
- **Invariants:** C001-INV-01; JSON round trip yields an equal value (C001-REQ-0118). A user
  message whose image data is empty or not valid base64 never enters the conversation: it is
  rejected with `Error::InvalidInput` before any model request (C001-REQ-0153).

### 2.5 ToolCall and ToolResult
- **Owner:** C001-COMP-004 (lifecycle), C001-COMP-005 (decision).
- **Attributes:** `tool_use_id`; `tool_name`; `input: serde_json::Value`; `schedule: ReadOnly |
  Mutating`; `state` (requested, invalid, denied, approved, running, completed, abandoned);
  result: `content` (text and image blocks), `is_error`, `error_kind: Option<ToolErrorKind>`.
- **Invariants:**
  - **C001-INV-02** Every tool call of a model response is answered by exactly one tool result;
    the results of one response travel in one user message in call order, and a turn that ends
    early records an error result for every unanswered call (C001-REQ-0105, C001-REQ-0138,
    C001-REQ-0917).
  - **C001-INV-06** A tool runs only after its input validated against its schema and the
    permission engine allowed the call (C001-REQ-0305, C001-REQ-0751).

### 2.6 PermissionContext and PermissionRule
- **Owner:** C001-COMP-005; rules from options and settings layers via C001-COMP-006.
- **Attributes:** `mode: PermissionMode`; `bypass_opt_in: bool`; `rules: Vec<PermissionRule>` each
  with `behavior` (`Allow`, `Ask`, `Deny`), `tool_name` (or `*`), `specifier: Option<String>`,
  `origin` (the layer: option, programmatic, saved, local, project, user, or the session layer of
  `Session` updates); `working_dirs: Vec<PathBuf>` (each held in lexical and canonical form,
  compared under the case rule of C001-IF-011 §6 and §8, and with its layer);
  `block_reads_outside: bool`; `block_writes_outside: bool`; `session_updates:
  Vec<PermissionUpdate>` (the updates applied in this session, in order, kept so that those whose
  save failed are applied again after the reload at turn start, C001-REQ-0771, C001-IF-011 §10).
  Rule grammar: C001-IF-011.
- **Invariants:**
  - **C001-INV-07** A matching deny rule denies the call whatever the mode or callback, also when
    it matches an input the callback changed; a write to a protected path is never approved by an
    allow rule, by `acceptEdits` or by a built-in approval; no permission update removes or
    replaces the primary working directory or a rule or directory of the options, the programmatic
    settings, `.claude/settings.json` or `.claude/settings.local.json` (C001-REQ-0715,
    C001-REQ-0741, C001-REQ-0767, C001-REQ-0770; C001-IF-011 §10).
  - **C001-INV-09** `bypassPermissions` is in effect only when the bypass opt-in was given, it
    did not come from `.claude/settings.json`, `.claude/settings.local.json` or the saved-permission
    file, and the process does not run with effective user ID 0 on Linux or macOS
    (C001-REQ-0707 to C001-REQ-0709, C001-REQ-0713, C001-REQ-0914).
  - **C001-INV-14** No network request of a WebFetch or WebSearch call is sent before the
    permission engine allowed that call; no built-in approval applies to web calls
    (C001-REQ-0602, C001-REQ-0603, C001-REQ-0735).

### 2.7 PermissionUpdate
- **Owner:** C001-COMP-005 (apply), C001-COMP-006 (save).
- **Attributes:** `kind` (`AddRules`, `ReplaceRules`, `RemoveRules` with `behavior` and `rules`;
  `SetMode`; `AddDirectories`, `RemoveDirectories`); `destination` (`Session`, `Project`, `Local`,
  `User`). An allow decision carries at most 4096 entries (C001-REQ-0762).
- **Relationships:** acts on exactly one target layer chosen by its destination: the session layer
  (`Session`), the saved-permission file (`Project`, `Local`) or the user settings file (`User`)
  (C001-REQ-0769); effect per kind and the reload rule in C001-IF-011 §10. Suggestions of the
  permission engine are `AddRules` with behavior allow naming the call's own target only
  (C001-REQ-0768; C001-IF-011 §9).

### 2.8 SettingsLayer and EffectiveSettings
- **Owner:** C001-COMP-006.
- **Attributes:** `kind` (`Programmatic`, `SavedPermissions`, `Local`, `Project`, `User`, in
  precedence order, C001-REQ-0811); `path: Option<PathBuf>`; `content` (valid entries only,
  C001-REQ-0817); `withheld: Vec<String>` (sensitive keys withheld; `Project` and `Local` layers
  only, C001-REQ-0823); `loaded_at`. `EffectiveSettings` is the merge: scalars from the highest
  layer, list keys concatenated (C001-REQ-0813). Format: C001-IF-007.
- **Invariants:**
  - **C001-INV-08** The sensitive keys of `.claude/settings.json` and `.claude/settings.local.json`
    are applied only while the primary working directory is trusted, their deny and ask rules
    always apply, and no trust decision is read from a file inside the project (C001-REQ-0822,
    C001-REQ-0823, C001-REQ-0827; Q-trustlocal-01).
  - **C001-INV-12** The runtime creates, modifies or deletes no file in a project's `.claude`
    folder or in `~/.claude`, and never modifies the host process's environment (C001-REQ-0819,
    C001-REQ-0816).

### 2.9 TrustRecord
- **Owner:** C001-COMP-006. File: `trust.json` (C001-IF-008).
- **Attributes:** `entries: Vec<TrustEntry>` with `path` (canonical absolute) and `trusted_at`
  (RFC 3339 UTC). Trusted folders only: an entry is added by a "trust and remember" answer
  (C001-REQ-0826); a "do not trust" answer, a trust option and a failing handler write nothing
  (Q-trustno-01).
- **Relationships:** consulted when the `project` or the `local` source is loaded and no trust
  option decides (C001-REQ-0825); a listed folder is trusted for both project files.

### 2.10 Transcript and TranscriptRecord
- **Owner:** C001-COMP-007. Format: C001-IF-009; location: C001-IF-010.
- **Attributes:** `session_id`; `path`; records of kinds `session_start`, `system_prompt`,
  `message`, `compaction`, `turn_end` (forward-compatible: unknown kinds are skipped on read). The
  `cwd` of the last `turn_end` record, else of `session_start`, is the working directory of the
  session when it is resumed (C001-IF-001 §10).
- **Invariants:** C001-INV-10.

### 2.11 SpillFile
- **Owner:** C001-COMP-007 (location), C001-COMP-004 and C001-COMP-012 (content).
- **Attributes:** `path` (`<spill dir>/<tool_use_id>.txt`, or an image extension for
  C001-REQ-0309); `bytes` (Bash spill capped at 64 MiB, C001-REQ-0323).

### 2.12 Credential
- **Owner:** C001-COMP-010.
- **Attributes:** `value: Secret` (redacted `Debug` and `Display`); `kind` (`ApiKey`,
  `BearerToken`); `source: CredentialSource` (C001-REQ-0203); key-helper command when the source
  is a key helper.
- **Invariants:**
  - **C001-INV-13** No secret value (API key, bearer token, key-helper output, `env` values)
    appears in diagnostics, `Debug` or `Display` output, error values, transcripts or produced
    messages (C001-NFR-003).

### 2.13 ModelTable and ModelEntry
- **Owner:** C001-COMP-002. Release data, format C001-IF-015.
- **Attributes:** `default_model`; `aliases: Map<String, ModelId>`; the review date of the table;
  per model: `context_window: u64`, `thinking` (adaptive and enabled support, and the rule for
  disabled thinking: accepted, rejected, or accepted only up to effort level `high`,
  C001-REQ-0219), `effort: Vec<Effort>`, `prior_read: Required | Relaxed` (C001-REQ-0418,
  C001-REQ-0419), `prices` (USD per million tokens per token kind; USD per web search; optional
  price tiers by prompt tokens, C001-REQ-0232). Field names: C001-IF-015 (Q-modeltable-01).

### 2.14 Usage, ModelUsage and SessionTotals
- **Owner:** C001-COMP-002 (accounting), C001-COMP-003 (reporting).
- **Attributes:** `input_tokens`, `output_tokens`, `cache_read_input_tokens`,
  `cache_creation_input_tokens`, `web_search_requests`; `ModelUsage` adds `cost_usd`;
  `SessionTotals` maps model ID to `ModelUsage` and holds `total_cost_usd`. Restored from the
  transcript on resume or fork (C001-REQ-0915).

### 2.15 ContextAccount
- **Owner:** C001-COMP-008.
- **Attributes:** `context_size` (of the latest agent-loop response); `threshold` (effective
  compaction threshold for the current model, C001-REQ-1002, C001-REQ-1018);
  `consecutive_compactions` (within the turn); `compacted_for_request: bool`; `recent_files`
  (up to 5 most recent file-tool paths, C001-REQ-1008).
- **Invariants:**
  - **C001-INV-15** Within one turn the runtime runs at most 3 consecutive compactions whose next
    response refills the threshold, compacts at most once for one rejected request, and never
    compacts for a summary request (C001-REQ-1011, C001-REQ-1013, C001-REQ-1014).

### 2.16 SystemPromptSnapshot and ProjectContext
- **Owner:** C001-COMP-009.
- **Attributes:** snapshot `text`, `config_digest` (digest of the system-prompt configuration),
  `built_at` (first request or latest compaction, C001-REQ-1105); project context `files`
  (ordered, C001-REQ-1107), `text` (HTML block comments removed, C001-REQ-1109),
  `loaded_dirs` (directories whose project-context files were loaded, C001-REQ-1110).

### 2.17 ShellState and ReadState
- **Owner:** C001-COMP-012 (shell), C001-COMP-011 (reads).
- **Attributes:** shell `current_dir` (start directory of the next Bash command,
  C001-REQ-0509 to C001-REQ-0512); `shell: ShellLocation`. Read state: per canonical path,
  `fully_read: bool`, `partial_view_seen: bool`, `shell_read: bool` (C001-REQ-0431).
