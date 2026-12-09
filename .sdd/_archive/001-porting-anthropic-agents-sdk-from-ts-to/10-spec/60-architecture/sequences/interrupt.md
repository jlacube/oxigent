---
id: "C001-SPEC-SEQ-interrupt"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# Interrupt during a Bash command (realizes C001-TS-01071, C001-TS-01073, C001-TS-0534, C001-TS-1289, C001-TS-1291)

Ctrl+C in the CLI app (or `Client::interrupt` from an application) while an approved Bash command
with child processes runs. Latency bound: C001-NFR-002. Semantics of interrupt, cancel, close and
drop: C001-IF-001 §14.

```mermaid
sequenceDiagram
  %% Flow: interrupt during a Bash command — realizes C001-TS-01071, C001-TS-01073, C001-TS-0534, C001-TS-1289, C001-TS-1291
  participant C001_COMP_015 as CLI app
  participant C001_COMP_014 as SDK facade
  participant C001_COMP_003 as Agent runtime
  participant C001_COMP_004 as Tool framework
  participant C001_COMP_012 as Bash tool
  participant C001_COMP_016 as Process runner
  participant SH as Shell process tree
  participant C001_COMP_007 as Session store
  C001_COMP_015->>C001_COMP_015: SIGINT while a turn runs
  C001_COMP_015->>C001_COMP_014: Client::interrupt()
  C001_COMP_014->>C001_COMP_003: interrupt turn
  C001_COMP_003->>C001_COMP_004: cancel turn token
  C001_COMP_004->>C001_COMP_012: cancellation signal
  C001_COMP_012->>C001_COMP_016: terminate process tree
  C001_COMP_016->>SH: SIGTERM to the group (Unix) or terminate Job Object (Windows)
  C001_COMP_016->>SH: SIGKILL to the group after 500 ms if still alive
  SH-->>C001_COMP_016: group empty
  C001_COMP_016-->>C001_COMP_012: terminated
  C001_COMP_012-->>C001_COMP_004: call ended
  C001_COMP_004-->>C001_COMP_003: interrupted error result for every unanswered call
  C001_COMP_003->>C001_COMP_007: append interrupted tool results and turn_end
  C001_COMP_003-->>C001_COMP_015: result (error_during_execution, aborted_tools)
  C001_COMP_014-->>C001_COMP_015: interrupt() completes
  alt single-turn run
    C001_COMP_015->>C001_COMP_014: Client::close()
    C001_COMP_015->>C001_COMP_015: exit 130
  else line-based conversation
    C001_COMP_015->>C001_COMP_015: wait for the next line, session kept open
  end
```
