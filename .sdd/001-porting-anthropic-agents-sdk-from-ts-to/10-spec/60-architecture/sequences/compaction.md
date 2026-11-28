---
id: "C001-SPEC-SEQ-compaction"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# Compaction (realizes C001-TS-1001, C001-TS-1009, C001-TS-1012, C001-TS-1015, C001-TS-1017, C001-TS-1019, C001-TS-1023, C001-TS-1033)

A tool-use response reached the effective compaction threshold; the compaction runs after its tool
results and before the continuation request (C001-REQ-1001). Failure branches (summary failure,
prompt too long, refill breaker): C001-SPEC-STATES §6.

```mermaid
sequenceDiagram
  %% Flow: compaction — realizes C001-TS-1001, C001-TS-1009, C001-TS-1012, C001-TS-1015, C001-TS-1017, C001-TS-1019, C001-TS-1023, C001-TS-1033
  participant APP as Application
  participant C001_COMP_003 as Agent runtime
  participant C001_COMP_008 as Context manager
  participant C001_COMP_009 as Prompt assembler
  participant C001_COMP_002 as Model client
  participant API as Anthropic Messages API
  participant C001_COMP_007 as Session store
  C001_COMP_003->>C001_COMP_008: context size of the latest response
  C001_COMP_008-->>C001_COMP_003: threshold reached
  C001_COMP_003-->>APP: status message "compacting"
  C001_COMP_008->>C001_COMP_002: summary request (history, compaction prompt, no beta feature)
  C001_COMP_002->>API: POST /v1/messages (same prefix and breakpoints)
  API-->>C001_COMP_002: summary text
  C001_COMP_002-->>C001_COMP_008: summary and usage (added to the turn)
  C001_COMP_008->>C001_COMP_008: replace history with the summary
  C001_COMP_008->>C001_COMP_009: rebuild system prompt, re-read project context
  C001_COMP_009-->>C001_COMP_008: new snapshot and context block
  C001_COMP_008->>C001_COMP_008: re-inject up to 5 recent files (over 20 000 bytes as path)
  C001_COMP_008->>C001_COMP_009: forget loaded subdirectory context
  C001_COMP_008-->>C001_COMP_003: compacted conversation
  C001_COMP_003-->>APP: compact boundary (trigger auto, pre_tokens)
  C001_COMP_003->>C001_COMP_007: append compaction and system_prompt records
  C001_COMP_003-->>APP: status message with no status
  C001_COMP_003->>C001_COMP_002: continuation request from the compacted conversation
```
