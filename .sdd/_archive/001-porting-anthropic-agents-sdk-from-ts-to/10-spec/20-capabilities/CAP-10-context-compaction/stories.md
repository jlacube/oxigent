---
id: "C001-CAP-10"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Context compaction"
---
# C001-CAP-10 — Context compaction: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-10.

### C001-US-1001 — Compact the conversation automatically near the context limit
- **As a** P-02 Rust SDK developer
- **I want** the runtime to summarise older history when the conversation nears the model's context window, and to tell me through a compacting status and a compact-boundary message
- **So that** long sessions keep working without my intervention
- **Value / outcome:** sessions longer than one context window
- **Priority:** Must · **Size hint:** L · **Capability:** C001-CAP-10
- **Context & notes:** F-33 is kept in part: automatic compaction with its compact-boundary and status messages (C001-DEC-005). RC-08: model-dependent trigger thresholds; a client-side summary as Claude Code does, or the Messages API's server-side compaction (beta). The choice with its fallback is made in C001-REQ-1003 (client-side summary; RK-12). The compaction prompt is written from scratch (C001-CON-07, RK-9). The boundary message carries the trigger and the token count before compaction (F-33).
- **Out of scope:** the manual compaction command and compaction hooks (F-33 parts; RC-36, RC-38, later).
- **Requirements:** C001-REQ-1001, C001-REQ-1002, C001-REQ-1003, C001-REQ-1004, C001-REQ-1005
- **Traces to:** C001-GOAL-03; F-06, F-33; RC-08; C001-DEC-005; RK-12

### C001-US-1002 — Keep essential context after compaction
- **As a** P-03 CLI app user
- **I want** the system prompt, my project's instructions and the files the agent was working on to be restored after a compaction
- **So that** the agent does not forget my project's rules or its current task
- **Value / outcome:** continuity across compactions
- **Priority:** Should · **Size hint:** M · **Capability:** C001-CAP-10
- **Context & notes:** RC-08 re-injection after compaction (system prompt, project CLAUDE.md, recently read or edited files within size limits; nested CLAUDE.md files reload on demand). A resumed session starts from the last compaction summary (RC-30). The limits are set in requirements.
- **Requirements:** C001-REQ-1006, C001-REQ-1007, C001-REQ-1008, C001-REQ-1009, C001-REQ-1010
- **Traces to:** C001-GOAL-03; F-33; RC-08, RC-30, RC-31

### C001-US-1003 — Stop compaction loops and report context overflow
- **As a** P-02 Rust SDK developer
- **I want** the run to end with a defined error result, instead of looping, when compaction cannot bring the conversation under the limit or the API reports that the context window is exceeded
- **So that** my application never hangs or spends tokens without progress at the context limit
- **Value / outcome:** bounded failure at the context limit
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-10
- **Context & notes:** RC-08 (auto-compaction stops after repeated attempts when one tool output refills the window; detection of `model_context_window_exceeded` and of a prompt-too-long error); terminal reasons `prompt_too_long` and `rapid_refill_breaker` (F-07); stop-reason handling (RC-02).
- **Requirements:** C001-REQ-1011, C001-REQ-1012, C001-REQ-1013, C001-REQ-1014, C001-REQ-1015
- **Traces to:** C001-GOAL-03; F-07, F-33; RC-02, RC-08

### C001-US-1004 — Set the compaction threshold
- **As a** P-02 Rust SDK developer
- **I want** to set the context size at which automatic compaction starts, within the model's limits
- **So that** I trade context length against cost
- **Value / outcome:** cost control on long sessions
- **Priority:** Could · **Size hint:** S · **Capability:** C001-CAP-10
- **Context & notes:** RC-08 (user-settable compaction window with a lower bound in Claude Code). The setting can come from options or the `autoCompactWindow` settings key (C001-CAP-08, C001-REQ-0814); a settings-file value below the lower bound is skipped with a warning (C001-REQ-0817).
- **Requirements:** C001-REQ-1016, C001-REQ-1017, C001-REQ-1018
- **Traces to:** C001-GOAL-03; F-33; RC-08
