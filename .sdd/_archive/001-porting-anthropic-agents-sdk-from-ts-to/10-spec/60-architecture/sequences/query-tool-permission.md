---
id: "C001-SPEC-SEQ-query-tool-permission"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# Query with tool use and permission prompt (realizes C001-TS-01006, C001-TS-01009, C001-TS-01088, C001-TS-0763, C001-TS-0764, C001-TS-0765, C001-TS-1234, C001-TS-1237, C001-TS-1238, C001-TS-1240)

The CLI app (C001-COMP-015) stands for any application: it registered the permission handler
through the facade (C001-IF-001 §8, C001-IF-004). An Edit call on a file inside the working
directory in mode `default` with no matching rule reaches the ask outcome (C001-SPEC-STATES §3).
The suggestion is the narrowest rule, `Edit(/<relative path>)` (C001-IF-011 §9); the prompt shows
it before the user can answer "allow always", and the saved update acts only on the
saved-permission file's layer (C001-IF-011 §10). When result text of an earlier turn put a control
character on standard output, the terminal restore sequence precedes the prompt (C001-IF-004,
"Terminal state"). The turn's setup first reloads the permission rules and then, at the first
turn of a new persisted session and at each later turn while its transcript does not exist,
creates the session's files, keeping a session lock that an earlier failed setup took; it then
appends the prompt's record and only then adds the prompt to the history, before the first model
request (C001-SPEC-STATES §1). A failure in either step ends the turn with `turn_setup_failed`,
and the turn's prompt is added neither to the history nor to the transcript (C001-IF-010 §1, §5;
Q-transcriptcreate-01; [architecture.md](../architecture.md) §6.2).

```mermaid
sequenceDiagram
  %% Flow: query with tool use and permission prompt — realizes C001-TS-01006, C001-TS-01009, C001-TS-01088, C001-TS-0763, C001-TS-0764, C001-TS-0765, C001-TS-1234, C001-TS-1237, C001-TS-1238, C001-TS-1240
  participant C001_COMP_015 as CLI app
  participant C001_COMP_014 as SDK facade
  participant C001_COMP_003 as Agent runtime
  participant C001_COMP_002 as Model client
  participant API as Anthropic Messages API
  participant C001_COMP_004 as Tool framework
  participant C001_COMP_005 as Permission engine
  participant C001_COMP_006 as Settings and trust
  participant C001_COMP_011 as Edit tool
  participant C001_COMP_007 as Session store
  C001_COMP_015->>C001_COMP_014: Client::send(prompt)
  C001_COMP_014->>C001_COMP_014: check image data of the message (none here)
  C001_COMP_014->>C001_COMP_003: start turn with message ID
  C001_COMP_003->>C001_COMP_006: reload permission rules (turn start)
  opt new persisted session whose transcript does not exist yet (first turn, or a later turn after a failed creation)
    C001_COMP_003->>C001_COMP_007: create the session's files
    C001_COMP_007->>C001_COMP_007: projects/key/ with project.json, sessions/, take sessions/id.lock unless already held, remove a file at id.jsonl that is no transcript (C001-IF-010 §4), create id.jsonl with session_start and system_prompt records unless it is a transcript
    alt a directory, the lock or the transcript cannot be created
      C001_COMP_007-->>C001_COMP_003: storage error naming the path, a lock already taken kept
      C001_COMP_003-->>C001_COMP_015: result error_during_execution, turn_setup_failed, errors name the path, no model request, prompt not kept
    end
  end
  C001_COMP_003->>C001_COMP_007: append message record (origin prompt)
  alt the record cannot be appended
    C001_COMP_007-->>C001_COMP_003: storage error naming the transcript
    C001_COMP_003-->>C001_COMP_015: result error_during_execution, turn_setup_failed, no model request, prompt not added to the history
  end
  C001_COMP_003->>C001_COMP_003: add the prompt to the history
  C001_COMP_003->>C001_COMP_002: agent-loop request (stable prefix, 2 breakpoints)
  C001_COMP_002->>API: POST /v1/messages, stream
  API-->>C001_COMP_002: SSE text block, tool_use Edit, stop tool_use
  C001_COMP_002-->>C001_COMP_003: events and usage (counted once)
  C001_COMP_003-->>C001_COMP_015: assistant message per content block
  C001_COMP_003->>C001_COMP_007: append message record (origin response)
  C001_COMP_003->>C001_COMP_004: dispatch tool calls of the response
  C001_COMP_004->>C001_COMP_004: validate input against the Edit schema
  C001_COMP_004->>C001_COMP_005: decide(Edit call)
  C001_COMP_005->>C001_COMP_005: steps 1 to 5 do not apply, ask outcome
  C001_COMP_005->>C001_COMP_005: suggestion: AddRules Allow Edit(/relative path), the narrowest rule
  C001_COMP_005->>C001_COMP_015: PermissionHandler::decide(request, suggestions)
  C001_COMP_015->>C001_COMP_015: discard typed-ahead lines and unread terminal input
  opt standard output of the run has held a control character other than line feed and tab
    C001_COMP_015->>C001_COMP_015: write the terminal restore sequence to standard error
  end
  C001_COMP_015->>C001_COMP_015: prompt on standard error: tool, input and the rule allow always saves (escaped)
  C001_COMP_015->>C001_COMP_015: read the next line typed after the prompt
  alt allow always
    C001_COMP_015-->>C001_COMP_005: Allow with exactly the shown updates, destination Local
    C001_COMP_005->>C001_COMP_005: apply to the saved-permission layer before the next check
    C001_COMP_005->>C001_COMP_006: save to permissions.json (lock, atomic replace)
    opt the answer carries a changed input (an application's callback)
      C001_COMP_004->>C001_COMP_004: validate the changed input against the schema
      C001_COMP_005->>C001_COMP_005: re-check deny rules and block-outside settings only
    end
    C001_COMP_005-->>C001_COMP_004: approved
    C001_COMP_004->>C001_COMP_011: call(input, ToolContext)
    C001_COMP_011-->>C001_COMP_004: ToolOutput
  else deny
    C001_COMP_015-->>C001_COMP_005: Deny "denied by the user"
    C001_COMP_005-->>C001_COMP_004: denied with reason
    C001_COMP_004-->>C001_COMP_003: error tool result, denial recorded
    C001_COMP_003-->>C001_COMP_015: permission-denied message
  end
  C001_COMP_004-->>C001_COMP_003: one result per call, in call order
  C001_COMP_003-->>C001_COMP_015: user message with tool results
  C001_COMP_003->>C001_COMP_007: append message record (origin tool_results)
  C001_COMP_003->>C001_COMP_002: next agent-loop request
  C001_COMP_002->>API: POST /v1/messages, stream
  API-->>C001_COMP_002: SSE text block, stop end_turn
  C001_COMP_002-->>C001_COMP_003: events and usage
  C001_COMP_003-->>C001_COMP_015: assistant message
  C001_COMP_003->>C001_COMP_007: append response and turn_end records
  C001_COMP_003-->>C001_COMP_015: result message (success, completed, denials, usage, cost)
```
