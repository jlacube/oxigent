---
id: "C001-SPEC-STATES"
artifact: spec/state-machines
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — State machines

Entities: [domain-model.md](domain-model.md). Every terminal reason, subtype and stop reason is a
value of C001-IF-003. Owning components are named per section.

## 1. Turn (query and turn lifecycle, interrupt, terminal reasons)
Owner: C001-COMP-003. A `query()` session runs one turn; a `Client` session runs turns one after
another (C001-REQ-0111 to C001-REQ-0113).

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> SettingUp : user message or pending inputs
  SettingUp --> Ending : budget already spent
  SettingUp --> Ending : setup failure
  SettingUp --> Ending : interrupt
  SettingUp --> Compacting : context size reached threshold
  SettingUp --> Requesting : setup done
  Requesting --> Requesting : retry, pause_turn, refusal with fallback
  Requesting --> RunningTools : tool_use within limits
  Requesting --> Compacting : window exceeded or first prompt-too-long rejection
  Requesting --> Ending : end_turn, stop_sequence, max_tokens, refusal without fallback
  Requesting --> Ending : max turns or budget reached
  Requesting --> Ending : API failure, unknown stop reason, prompt stays too long
  Requesting --> Ending : interrupt
  RunningTools --> Requesting : all results ready
  RunningTools --> Compacting : all results ready and threshold reached
  RunningTools --> Ending : interrupt or deny with interrupt
  Compacting --> Requesting : summary applied
  Compacting --> Ending : summary failed or refill breaker
  Ending --> Idle : result message emitted
  Idle --> [*] : close or one-shot query done
  SettingUp --> Cancelled : cancel or drop
  Requesting --> Cancelled : cancel or drop
  RunningTools --> Cancelled : cancel or drop
  Compacting --> Cancelled : cancel or drop
  Cancelled --> [*]
```

| From | Event | Guard | To | Effect |
|---|---|---|---|---|
| Idle | user message sent, or turn ended with pending inputs | session open | SettingUp | Record answered message IDs (C001-REQ-0114); reload permission settings (C001-REQ-0834); then, at the first turn of a new persisted session, and at each later turn while its transcript does not exist, create `projects/<key>/` with `project.json` and `sessions/`, take its session lock unless the session already holds it, then create its transcript (C001-REQ-0901, Q-transcriptcreate-01; C001-IF-010 §1, §5; [architecture.md](../60-architecture/architecture.md) §6.2) |
| SettingUp | turn start | budget set and cumulative cost ≥ budget | Ending | subtype `error_max_budget_usd`, terminal `budget_exhausted`, no request (C001-REQ-0134) |
| SettingUp | key helper failed 3 times, files of a new session not created, record of the turn's user message not appended, or another failure before the first request | — | Ending | subtype `error_during_execution`, terminal `turn_setup_failed`; the turn's user message is added neither to the history nor to the transcript (C001-REQ-0145, C001-REQ-0210, C001-REQ-0901; C001-IF-010 §1; [architecture.md](../60-architecture/architecture.md) §6.2) |
| SettingUp | interrupt | key-helper run in progress | Ending | Terminate the run's process tree, then subtype `error_during_execution`, terminal `turn_setup_failed`; no request; the turn's user message is added neither to the history nor to the transcript (C001-REQ-0243, C001-REQ-0145) |
| SettingUp | turn start | context size of latest response ≥ threshold | Compacting | See §6 (C001-REQ-1001) |
| SettingUp | turn start | otherwise | Requesting | Append the record of the turn's user message (persisted session, C001-REQ-0903), then add the message to the history, then send agent-loop request |
| Requesting | transient failure before any assistant message emitted | retries left | Requesting | Emit API retry message, back off (C001-REQ-0221, C001-REQ-0222) |
| Requesting | HTTP 529 after last retry, or stop `refusal` | untried fallback left | Requesting | Switch model for the session (C001-REQ-0214, C001-REQ-0215) |
| Requesting | stop `pause_turn` | below max turns and budget | Requesting | Resend with paused content unchanged (C001-REQ-0108) |
| Requesting | stop `tool_use` | below max turns and budget | RunningTools | Emit assistant messages; validate, decide, schedule calls (C001-REQ-0104, C001-REQ-0318) |
| Requesting | stop `tool_use` or `pause_turn` | model requests = max turns | Ending | `error_max_turns`, terminal `max_turns`; calls left unrun (C001-REQ-0132) |
| Requesting | stop `tool_use` or `pause_turn` | cumulative cost ≥ budget | Ending | `error_max_budget_usd`, terminal `budget_exhausted` (C001-REQ-0133) |
| Requesting | stop `end_turn` or `stop_sequence` | — | Ending | `success`, terminal `completed` (C001-REQ-0106) |
| Requesting | stop `max_tokens` | — | Ending | `success`, `completed`, stop `max_tokens`; calls not run (C001-REQ-0107) |
| Requesting | stop `refusal` | no untried fallback | Ending | `success`, `completed`, stop `refusal` (C001-REQ-0109) |
| Requesting | unknown stop reason | — | Ending | `error_during_execution` naming the stop reason (C001-REQ-0110) |
| Requesting | stop `model_context_window_exceeded` | — | Compacting | (C001-REQ-1012) |
| Requesting | prompt-too-long rejection | compaction possible for this request | Compacting | Resend once afterwards (C001-REQ-1011) |
| Requesting | prompt-too-long rejection | no compaction possible | Ending | `error_during_execution`, terminal `prompt_too_long`, errors list stating the cause; replaces the `api_error` result of C001-REQ-0225 (C001-REQ-1013) |
| Requesting | non-retryable failure, unparseable data, or retries exhausted | no fallback applies | Ending | Assistant message with `error` category; `success`, `is_error` true, terminal `api_error`, HTTP status (C001-REQ-0224, C001-REQ-0225) |
| Requesting | interrupt | response streaming, or key-helper rerun of C001-REQ-0208 in progress | Ending | `error_during_execution`, terminal `aborted_streaming`; `message_stop` closes a cut stream when partial messages are on; a rerun's process tree is terminated first (C001-REQ-0137, C001-REQ-0125, C001-REQ-0243) |
| RunningTools | last scheduled call finished | context below threshold | Requesting | One user message with all results in call order, then pending inputs (C001-REQ-0105, C001-REQ-0112) |
| RunningTools | last scheduled call finished | threshold reached | Compacting | (C001-REQ-1001) |
| RunningTools | interrupt, or callback deny with interrupt flag | — | Ending | Kill process trees, signal handlers; `error_during_execution`, terminal `aborted_tools` (C001-REQ-0137, C001-REQ-0753, C001-REQ-0518) |
| Compacting | summary applied | — | Requesting | §6 |
| Compacting | summary request failed | — | Ending | terminal `api_error`, no compact boundary (C001-REQ-1015) |
| Compacting | refill breaker | 3 refilling compactions in the turn | Ending | `error_during_execution`, terminal `rapid_refill_breaker`, errors list stating the cause (C001-REQ-1014) |
| Ending | — | — | Idle | Error tool result for every unanswered call (C001-REQ-0138); transcript `turn_end` record (C001-REQ-0904) when the session's transcript exists; a turn whose setup could not create it records nothing (C001-IF-010 §1); emit the one result message (C001-REQ-0127); pending inputs start a new turn unless closing (C001-REQ-0113, C001-REQ-0142) |
| any active state | cancel, or stream or `Client` dropped | — | Cancelled | Stop request and tools; on cancel, terminate the process tree of a key-helper run in progress (C001-REQ-0243); no result; stream ends with `Error::Cancelled` for cancel (C001-REQ-0140, C001-REQ-0141) |

**Terminal reasons by cause** (C001-REQ-0130): `completed` (§1 end rows), `max_turns`,
`budget_exhausted`, `aborted_streaming`, `aborted_tools`, `api_error` (failed model or summary
request), `turn_setup_failed`, `prompt_too_long`, `rapid_refill_breaker`. A failure that is neither
a Messages API nor a tool failure after the first request ends the turn with
`error_during_execution` and no terminal reason (C001-REQ-0145). The subtype paired with each
terminal reason is fixed in C001-IF-002 §5 and enforced by C001-IF-003: `aborted_streaming`,
`aborted_tools`, `turn_setup_failed`, `prompt_too_long` and `rapid_refill_breaker` always come with
`error_during_execution` (C001-REQ-1013, C001-REQ-1014).

## 2. Tool call
Owner: C001-COMP-004, decision by C001-COMP-005 (§3).

```mermaid
stateDiagram-v2
  [*] --> Requested
  Requested --> Unavailable : tool not available
  Requested --> Invalid : input fails schema
  Requested --> Deciding : input valid
  Deciding --> Denied : deny decision, or changed input denied by a deny rule
  Deciding --> Invalid : changed input fails schema
  Deciding --> Approved : allow decision
  Deciding --> Abandoned : interrupt or cancel while waiting
  Approved --> Running : scheduled
  Running --> Completed : handler or tool returned
  Running --> Abandoned : interrupt, cancel or drop
  Unavailable --> [*]
  Invalid --> [*]
  Denied --> [*]
  Completed --> [*]
  Abandoned --> [*]
```

| From | Event | Guard | To | Effect |
|---|---|---|---|---|
| Requested | dispatch | name not available | Unavailable | Error result naming the tool (C001-REQ-0316) |
| Requested | dispatch | input invalid | Invalid | Error result describing the failure (C001-REQ-0304) |
| Deciding | decision deny | — | Denied | Error result with reason; permission-denied message; denial recorded (C001-REQ-0716, C001-REQ-0765, C001-REQ-0766) |
| Deciding | callback allowed with a changed input | changed input fails the schema | Invalid | Error result, tool not run (C001-REQ-0751) |
| Deciding | callback allowed with a changed input | input valid; step 1 of C001-REQ-0715 denies it (§3 RecheckDeny) | Denied | Error result with reason; permission-denied message (C001-REQ-0767, C001-REQ-0716, C001-REQ-0765) |
| Approved | its group's turn | read-only group or mutating alone | Running | (C001-REQ-0318) |
| Running | result | — | Completed | Spill oversized text (C001-REQ-0321, C001-REQ-0322); handler error or panic becomes an error result (C001-REQ-0307, C001-REQ-0308) |
| Running, Deciding | interrupt, cancel, drop | — | Abandoned | Cancellation signal to handler (C001-REQ-0311); process tree killed (C001-REQ-0518); error result "interrupted" (C001-REQ-0138) |

## 3. Permission decision
Owner: C001-COMP-005. Order of C001-REQ-0715; rule grammar and lists in C001-IF-011.

```mermaid
stateDiagram-v2
  [*] --> DenyRules
  DenyRules --> Denied : deny rule or block-outside setting matches
  DenyRules --> Approved : read of own spill file
  DenyRules --> AskRules : no match
  AskRules --> AskOutcome : ask rule matches
  AskRules --> Protected : no match
  Protected --> Approved : protected write and mode bypassPermissions
  Protected --> AskOutcome : protected write otherwise
  Protected --> Mode : not a protected write
  Mode --> Approved : bypassPermissions, or acceptEdits for edit in working directories
  Mode --> AskOutcome : Bash command unparseable or target file undetermined, mode not bypassPermissions
  Mode --> AllowRules : otherwise
  AllowRules --> Approved : allow rule matches every subcommand
  AllowRules --> BuiltIn : no match
  BuiltIn --> Approved : read-only command set or read tool in working directories
  BuiltIn --> AskOutcome : otherwise
  AskOutcome --> Denied : mode dontAsk or no callback
  AskOutcome --> Waiting : callback registered
  Waiting --> Approved : allow without changed input
  Waiting --> RecheckDeny : allow with changed input
  Waiting --> Denied : deny, error, panic, more than 4096 update entries
  Waiting --> Abandoned : interrupt or cancel
  RecheckDeny --> Denied : deny rule or block-outside setting matches the changed input
  RecheckDeny --> Approved : no match
  Approved --> [*]
  Denied --> [*]
  Abandoned --> [*]
```

| From | Event | Guard | To | Effect |
|---|---|---|---|---|
| DenyRules | evaluate | deny rule matches the call, any Bash subcommand or the whole text of a Bash command that cannot be parsed, or a Read deny matches an Edit or Write target; block-outside setting applies | Denied | Reason names the rule or setting (C001-REQ-0715, C001-REQ-0722, C001-REQ-0728, C001-REQ-0729, C001-REQ-0744, C001-REQ-0745) |
| DenyRules | evaluate | Read of a spill file of the current session | Approved | The spill-file approval comes right after the deny rules and before the ask rules, so no ask rule reaches it (C001-REQ-0324, C001-REQ-0715) |
| AskRules | evaluate | ask rule matches the call, any Bash subcommand or the whole text of a Bash command that cannot be parsed | AskOutcome | Decision reason `AskRule`, in every mode, `bypassPermissions` included (C001-REQ-0715, C001-REQ-0706) |
| Protected | evaluate | Write, Edit or output redirection to a protected path | Approved or AskOutcome | Approved only in `bypassPermissions` (C001-REQ-0741) |
| Mode | evaluate | `acceptEdits`, Write or Edit inside the working directories | Approved | Web calls are not approved by `acceptEdits` (Q-acceptedits-01) (C001-REQ-0704) |
| Mode | evaluate | `bypassPermissions` in effect | Approved | Also a Bash command that cannot be parsed or nests deeper than the bound of C001-IF-011 §4.1, and a Bash redirection or `tee` target whose file cannot be determined before the command runs, once no deny or ask rule matched the command or another part of it; no rule is checked against that file or those parts (RK-6) (C001-REQ-0706; Q-bypassunresolved-01, 10-spec questions-log Round 38) |
| Mode | evaluate | mode other than `bypassPermissions`, and a Bash command that cannot be parsed or nests deeper than the bound of C001-IF-011 §4.1, or a Bash redirection or `tee` target whose file cannot be determined before the command runs (C001-IF-011 §4.6, §8) | AskOutcome | No allow rule, read-only set or mode approves it, `acceptEdits` included; no suggestion (C001-REQ-0729, C001-REQ-0736, C001-REQ-0749; C001-IF-011 §4.6 "In every mode but `bypassPermissions`") |
| AllowRules | evaluate | every subcommand matches an allow rule or the read-only set; redirection targets also approved | Approved | Safe leading assignments only (C001-REQ-0727, C001-REQ-0732, C001-REQ-0736) |
| BuiltIn | evaluate | all subcommands read-only; or Read, Glob, Grep inside the working directories | Approved | Never for web calls (C001-REQ-0733, C001-REQ-0740, C001-REQ-0735) |
| AskOutcome | — | `dontAsk`, or no callback | Denied | (C001-REQ-0705, C001-REQ-0703) |
| AskOutcome | — | callback registered | Waiting | Call with request and suggestions; no time limit (C001-REQ-0748, C001-REQ-0749, C001-REQ-0754) |
| Waiting | allow | ≤ 4096 entries, no changed input | Approved | Apply each update to the target layer of its destination only, before the next check; save per destination (C001-REQ-0758 to C001-REQ-0761, C001-REQ-0769, C001-REQ-0770; C001-IF-011 §10) |
| Waiting | allow with changed input | ≤ 4096 entries, changed input valid | RecheckDeny | Apply and save updates as above; the tool framework validated the changed input first, and an invalid one ends the call without a re-check (§2, C001-REQ-0751) |
| RecheckDeny | evaluate step 1 of C001-REQ-0715 on the changed input, on both path forms of C001-IF-011 §8 | deny rule or block-outside setting matches | Denied | Reason names the rule or setting; ask rules, mode, protected paths, allow rules and built-in approvals are not evaluated again and the callback is not called again (C001-REQ-0767, C001-REQ-0716, C001-REQ-0765) |
| RecheckDeny | evaluate | no match | Approved | The tool runs with the changed input (C001-REQ-0750) |
| Waiting | deny, error, panic, or > 4096 entries | — | Denied | Message or error text as reason; interrupt flag interrupts the turn (C001-REQ-0752, C001-REQ-0753, C001-REQ-0756, C001-REQ-0762) |
| Waiting | interrupt or cancel | — | Abandoned | Call not run (C001-REQ-0755) |

The stricter-of rule for redirection and `tee` targets (C001-REQ-0736) and the stricter-of rule for
the lexical and resolved path forms (C001-REQ-0738; for a path that does not exist yet, the
resolved form uses its deepest existing ancestor) run the flow per target and keep the strictest
outcome in the order Denied, AskOutcome, Approved. A target whose file cannot be determined
matches no rule and no protected path, so its flow reaches Mode, which approves it in
`bypassPermissions` and otherwise sends it to AskOutcome (Q-bypassunresolved-01). Path patterns, protected-path names and
working-directory membership compare without regard to case on a case-insensitive file system
(C001-REQ-0737, C001-REQ-0742; case rule of C001-IF-011 §6).

## 4. Workspace trust
Owner: C001-COMP-006. Decided once per session when the `project` or the `local` source is loaded
(C001-REQ-0825); the decision governs the sensitive keys of `.claude/settings.json` and
`.claude/settings.local.json` alike (C001-REQ-0823, C001-REQ-0824, Q-trustlocal-01). Only a
**loaded project file** counts for asking the handler: `.claude/settings.json` when the `project`
source is selected, `.claude/settings.local.json` when the `local` source is selected
(C001-REQ-0830). Reloaded content follows the decided state (C001-REQ-0834). The trust record
holds trusted folders only: no transition writes a "not trusted" decision, so an untrusted folder
is undecided again at the next session (C001-REQ-0826, Q-trustno-01).

```mermaid
stateDiagram-v2
  [*] --> Undecided
  Undecided --> Trusted : trust option trusted
  Undecided --> Untrusted : trust option not trusted
  Undecided --> Trusted : trust record holds the folder
  Undecided --> AskingHandler : sensitive key in a loaded project file and handler registered
  Undecided --> Untrusted : otherwise
  AskingHandler --> Trusted : trust once
  AskingHandler --> Trusted : trust and remember, record entry added
  AskingHandler --> Untrusted : do not trust, error or panic, nothing recorded
  Trusted --> [*]
  Untrusted --> [*]
```

| From | Event | Guard | To | Effect |
|---|---|---|---|---|
| Undecided | session start | trust option set | Trusted or Untrusted | Option decides before the record; never recorded (C001-REQ-0829) |
| Undecided | session start | no trust option; trust record holds the canonical path | Trusted | (C001-REQ-0825) |
| Undecided | session start | no option, no record entry; a loaded project file holds a sensitive key; handler registered | AskingHandler | Call with the canonical path and the names of the sensitive keys present in the loaded project files (C001-REQ-0830; C001-IF-001 §9) |
| Undecided | session start | no option, entry or handler decides | Untrusted | Nothing recorded (C001-REQ-0831) |
| AskingHandler | answer trust once | — | Trusted | Nothing recorded (C001-REQ-0829) |
| AskingHandler | answer trust and remember | — | Trusted | Add the canonical path with `trusted_at` to the trust record, atomically (C001-REQ-0826; C001-IF-008, C001-IF-010 §6) |
| AskingHandler | answer do not trust | — | Untrusted | Nothing recorded; the next session asks again (C001-REQ-0829, C001-REQ-1219, Q-trustno-01) |
| AskingHandler | error or panic | — | Untrusted | Warning diagnostic; nothing recorded (C001-REQ-0832) |
| Untrusted | sensitive keys present in either file | — | Untrusted | Withhold them; informational message naming them, no values (C001-REQ-0823, C001-REQ-0833); deny and ask rules of both files still apply (C001-REQ-0822) |
| Trusted | — | — | Trusted | Every honoured key of both files applies, `bypassPermissions` excepted (C001-REQ-0824, C001-REQ-0709) |

## 5. Session lifecycle (including session-in-use)
Owner: C001-COMP-003 with C001-COMP-007 (storage and lock).

```mermaid
stateDiagram-v2
  [*] --> Resolving
  Resolving --> Failed : storage directory not resolvable, session not found, or invalid prompt of query()
  Resolving --> Opening : new, continued, resumed or forked session
  Opening --> Failed : session in use, transcript unreadable, recorded directory missing, missing credential, invalid ANTHROPIC_BASE_URL, invalid proxy value, bypass refused, storage error
  Opening --> Idle : init message emitted
  Idle --> TurnRunning : user message
  TurnRunning --> Idle : result message
  Idle --> Closing : close, or one-shot turn done
  TurnRunning --> Closing : close
  Closing --> Closed : running turn ended, lock released
  Idle --> Cancelled : cancel or drop
  TurnRunning --> Cancelled : cancel or drop
  Cancelled --> Closed : lock released, temporary spill directory deleted
  Closing --> Closing : close again
  Closed --> Closed : close again
  Failed --> [*]
  Closed --> [*]
```

| From | Event | Guard | To | Effect |
|---|---|---|---|---|
| Resolving | start | persisted session, new, resumed, continued or forked; no `storage_dir` option and no home directory | Failed | `Error::Storage`, ERR-STO-001 (`cannot use ~/.oxigent: no home directory`), before the session lookup and any model request; the storage directory is resolved first (C001-REQ-0808, C001-REQ-0901; C001-IF-010 §1) |
| Resolving | start | `resume` ID not a UUID or no transcript in any project (a directory that cannot be read counts as holding none, C001-IF-010 §4) | Failed | `Error::SessionNotFound` (C001-REQ-0918, C001-REQ-0920) |
| Resolving | start | `continue`, none for the directory, `require_existing_session` unset | Opening | New session (C001-REQ-0909) |
| Resolving | start | `continue`, none for the directory, `require_existing_session` set | Failed | `Error::SessionNotFound` before the first model request (C001-REQ-0928, C001-REQ-1229) |
| Resolving | `query()` start | prompt holds an image with empty or invalid base64 data | Failed | `Error::InvalidInput` as the only item; no session created (C001-REQ-0153) |
| Opening | start | resume, or continue that found its transcript, without fork, and the session lock is held | Failed | `Error::SessionInUse` (C001-REQ-0919; C001-IF-010 §5) |
| Opening | start | resume, or continue that found its transcript, without fork, persistence on or off: the session lock file cannot be opened, created or locked for a reason other than a lock held elsewhere; or, persisted, the interrupted-call result cannot be appended to the transcript | Failed | `Error::Storage` (ERR-STO-001) naming the path, before any model request; a lock already taken is released (C001-REQ-0901, C001-REQ-0917; C001-IF-010 §1, §5; Q-resumestorage-01) |
| Opening | start | resume, continue that found its transcript, or fork; the transcript cannot be read, or holds an invalid line other than a cut last line or a record of an unknown kind (C001-IF-009) | Failed | `Error::TranscriptUnreadable`, ERR-SES-004, before any model request; a lock already taken is released (C001-REQ-0911, C001-NFR-009) |
| Opening | start | permission mode `bypassPermissions` would take effect and the process runs with effective user ID 0 (Linux, macOS) | Failed | `Error::BypassNotAllowed` with reason `RunningAsRoot`, ERR-PERM-002, before any model request (C001-REQ-0708; C001-IF-001 §3) |
| Opening | start | resume or continue, forked or not; the working directory recorded in the transcript no longer exists or is not a directory | Failed | `Error::Config` `DirectoryNotFound`, ERR-CFG-004, before any model request (C001-REQ-0929; C001-IF-001 §10) |
| Opening | start | fork | Idle | New ID; copy records written so far; original untouched, its lock not taken; the recorded working directory becomes the primary working directory, with warning ERR-DIAG-015 when the query's working directory differs (C001-REQ-0921, C001-REQ-0922, C001-REQ-0924, C001-REQ-0929, C001-REQ-0930; C001-IF-001 §10); the copy is written at the first turn's setup (§1) |
| Opening | start | resume or continue | Idle | Take lock, persistence on or off (C001-IF-010 §5); the recorded working directory becomes the primary working directory, with warning ERR-DIAG-015 when the query's working directory differs; settings, trust and project context of that directory; restore history from last compaction, system prompt, model, mode, totals; close dangling tool call (C001-REQ-0912 to C001-REQ-0917, C001-REQ-0929, C001-REQ-0930; C001-IF-001 §10) |
| Opening | start | no credential source set to a non-empty value | Failed | `Error::MissingCredential` (C001-REQ-0206) |
| Opening | start | no `base_url` option; `ANTHROPIC_BASE_URL` non-empty and not an absolute http or https URL | Failed | `Error::Config`, ERR-CFG-016 (C001-REQ-0237) |
| Opening | start | a non-empty `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` or `http_proxy` value of the merged environment is not an absolute http or https URL with a host, whatever the base URL's scheme and the WebFetch opt-in | Failed | `Error::Config` `UnsupportedProxyValue`, ERR-CFG-021, naming the first rejected variable as it is set and never its value, before any model request (C001-REQ-0239; C001-IF-014 §2 "Proxy value check") |
| Opening | start | — | Idle | Settings and trust (§4), project context, new session ID, init message first (C001-REQ-0119, C001-REQ-0902); the transcript with its `session_start` record is created at the first turn's setup, not here (§1, C001-REQ-0901) |
| Idle, TurnRunning | `send` with an image with empty or invalid base64 data | — | unchanged | `Error::InvalidInput`; the message is not added and no turn starts or joins (C001-REQ-0153) |
| Closing, Closed, Cancelled | `send` or `interrupt` | — | unchanged | `Error::SessionClosed` (C001-REQ-0143) |
| Closing | — | — | Closed | Interrupt running turn, its result is the last message; no new turn (C001-REQ-0142) |
| Closing, Closed, Cancelled | `close` again | — | unchanged | Completes with `Ok(())` once the stream has ended; no further message (C001-REQ-0154) |
| Cancelled | — | persistence off | Closed | Delete temporary spill directory (C001-REQ-0927) |

## 6. Compaction
Owner: C001-COMP-008, with C001-COMP-009 (rebuild) and C001-COMP-007 (records).

```mermaid
stateDiagram-v2
  [*] --> Normal
  Normal --> Summarising : threshold reached, window exceeded, or compactable rejection
  Normal --> Breaker : threshold reached after 3 refilling compactions
  Normal --> TooLong : rejection not compactable
  Summarising --> Rebuilding : summary returned
  Summarising --> Failed : summary request failed
  Summarising --> TooLong : summary request rejected as too long
  Rebuilding --> Normal : boundary emitted
  Breaker --> [*]
  Failed --> [*]
  TooLong --> [*]
```

| From | Event | Guard | To | Effect |
|---|---|---|---|---|
| Normal | before next request | context size ≥ effective threshold (C001-REQ-1002, C001-REQ-1016, C001-REQ-1018) | Summarising | Status `compacting` (C001-REQ-1004); refilling count +1 when this is the first response after a compaction, else reset to 0 |
| Normal | stop `model_context_window_exceeded` | — | Summarising | (C001-REQ-1012) |
| Normal | prompt-too-long rejection | not a summary request, not yet compacted for it, history before latest user message exists | Summarising | Resend once after rebuild (C001-REQ-1011) |
| Normal | prompt-too-long rejection | otherwise | TooLong | Turn ends, subtype `error_during_execution`, terminal `prompt_too_long` (C001-REQ-1013) |
| Normal | threshold reached | refilling count = 3 | Breaker | Turn ends, subtype `error_during_execution`, terminal `rapid_refill_breaker` (C001-REQ-1014) |
| Summarising | summary returned | — | Rebuilding | Replace history with the summary (C001-REQ-1003) |
| Summarising | non-retryable failure or retries exhausted | — | Failed | Status cleared; turn ends, terminal `api_error`, no boundary (C001-REQ-1015) |
| Rebuilding | — | — | Normal | Rebuild system prompt (C001-REQ-1006); re-inject project context and up to 5 recent files (C001-REQ-1007, C001-REQ-1008); reset loaded subdirectories (C001-REQ-1009); status cleared (Q-compactorder-01); emit compact boundary `auto` with pre-compaction context size (C001-REQ-1005); append boundary and summary records (C001-REQ-1010) |
