---
id: "C001-CAP-11"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "System prompt and project context"
---
# C001-CAP-11 — System prompt and project context: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-11.

### C001-US-1101 — Configure the system prompt
- **As a** P-02 Rust SDK developer
- **I want** to replace the system prompt with my own text, use the runtime's preset prompt, or append my text to the preset
- **So that** I control the agent's role and instructions
- **Value / outcome:** agents specialised for the developer's use case
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-11
- **Context & notes:** F-10 is kept: string, preset and append forms (C001-DEC-005). The preset prompt and the tool descriptions are written from scratch, versioned and reviewed (C001-CON-07, RK-9). With no system prompt option, the TypeScript SDK sends a short tool-calling prompt (F-10); the Rust default is set in requirements. The prompt is recorded at a session's first request and reused on resume (F-10, RC-07).
- **Out of scope:** cache-control forms of the system prompt (F-10 part, later).
- **Requirements:** C001-REQ-1101, C001-REQ-1102, C001-REQ-1103, C001-REQ-1104, C001-REQ-1105
- **Traces to:** C001-GOAL-01; F-10; RC-04, RC-07; C001-DEC-005; C001-NG-04

### C001-US-1102 — Tell the model about its working environment
- **As a** P-02 Rust SDK developer
- **I want** the runtime to tell the model its working directory, platform, shell and operating-system version
- **So that** the agent picks commands and paths that work on the machine it runs on
- **Value / outcome:** fewer failed commands
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-11
- **Context & notes:** RC-07 environment block. Whether a git status snapshot and other injected context (RC-07) are included is set in requirements. On Windows without Git Bash the block states that no shell is available (C001-REQ-1106). The block is placed so that the cached prefix stays stable (RC-04). On Windows the OS-version lookup does not share the console of the runtime process, as Bash commands do not (defect D-066; Q-d066-01). A lookup that gives no version leaves `unknown` in the block. One completed lookup serves every block of the process.
- **Requirements:** C001-REQ-1106, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115
- **Traces to:** C001-GOAL-03; RC-04, RC-07

### C001-US-1103 — Load my project's CLAUDE.md instructions
- **As a** P-03 CLI app user
- **I want** the CLAUDE.md and CLAUDE.local.md files of my working directory and its parent directories loaded as context at session start, and those of a subdirectory loaded when the agent works on files in it
- **So that** the agent follows the instructions my project already has
- **Value / outcome:** existing project instructions work unchanged
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-11
- **Context & notes:** F-25 is kept in part: basic CLAUDE.md hierarchy loading (C001-DEC-005); project CLAUDE.md files are read per C001-DEC-009. Load order, `.claude/CLAUDE.md` alternative, comment stripping and injection as context rather than system prompt per RC-31. Loading follows the settings sources (F-25, C001-US-0801). Claude Code's managed-policy and user-level CLAUDE.md files are not read, also when the parent-directory walk reaches the home directory; the app's own user memory file `~/.oxigent/CLAUDE.md`, which moves with the storage directory (C001-REQ-0808), is read when the user source is enabled (Q-settingsdefault-01 + Q-policyfiles-01, questions-log Round 1).
- **Out of scope:** `@path` imports, `.claude/rules/`, auto memory and output styles (F-25 parts, RC-32, later).
- **Requirements:** C001-REQ-1107, C001-REQ-1108, C001-REQ-1109, C001-REQ-1110, C001-REQ-1111, C001-REQ-1112
- **Traces to:** C001-GOAL-03; F-25; RC-31; C001-DEC-005, C001-DEC-009
