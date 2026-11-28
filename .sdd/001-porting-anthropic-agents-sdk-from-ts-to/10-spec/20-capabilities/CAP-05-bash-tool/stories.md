---
id: "C001-CAP-05"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Bash tool"
---
# C001-CAP-05 — Bash tool: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-05.
Every command passes Bash permission analysis (C001-US-0704).

### C001-US-0501 — Let the agent run shell commands
- **As a** P-02 Rust SDK developer
- **I want** a built-in Bash tool that runs a command in a non-interactive shell with a timeout and returns its output and exit status
- **So that** my agent can build, test and inspect projects
- **Value / outcome:** the execution capability of a coding agent
- **Priority:** Must · **Size hint:** L · **Capability:** C001-CAP-05
- **Context & notes:** RC-16 (one process per command; default and maximum timeouts; exit code 1 counts as a valid result for the listed search commands; shell start-up files). Claude Code moves a timed-out foreground command to the background (RC-16); background shells are later (RC-17), so this slice terminates a timed-out command and returns an error result (C001-REQ-0505, C001-REQ-0518), and the difference is recorded in the parity notes (DOD-G-07). Bash permission rules are not a security boundary (RK-6); the threat model is stated in the architecture step.
- **Out of scope:** background shells, Monitor and task control (RC-17); OS-level sandbox (RC-28).
- **Requirements:** C001-REQ-0501, C001-REQ-0502, C001-REQ-0503, C001-REQ-0504, C001-REQ-0505, C001-REQ-0506, C001-REQ-0507, C001-REQ-0508, C001-REQ-0509, C001-REQ-0523
- **Traces to:** C001-GOAL-03; F-13; RC-16; RK-6

### C001-US-0502 — Keep the working directory between commands within the workspace
- **As a** P-02 Rust SDK developer
- **I want** a command's directory change to carry over to the next command only when the command succeeds and ends inside the working directory or an added directory, with a notice when the directory is reset
- **So that** multi-step shell work behaves predictably and stays inside the workspace
- **Value / outcome:** predictable command sequences
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-05
- **Context & notes:** RC-16 working-directory rules and reset notice; environment variables do not persist between commands (RC-16). Added directories come from the options (C001-US-0110) and settings (RC-26).
- **Requirements:** C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512, C001-REQ-0513, C001-REQ-0514, C001-REQ-0525
- **Traces to:** C001-GOAL-03; RC-16, RC-26

### C001-US-0503 — Set the environment of tool subprocesses
- **As a** P-02 Rust SDK developer
- **I want** to set environment variables for the shell commands the agent runs
- **So that** commands see the toolchain paths and settings my application chooses
- **Value / outcome:** controlled execution environment
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-05
- **Context & notes:** F-09: `env` applies to the environment of tool subprocesses (C001-DEC-005). The TypeScript SDK replaces the child environment and the Python SDK merges it (F-09); CHG-001 merges `env` over the inherited environment, with an opt-in empty base (C001-REQ-0515, C001-REQ-0517), and the difference is recorded in the parity notes. `env` from a shared project settings file applies only after workspace trust (C001-DEC-009); the SDK loads no settings file unless the caller lists sources (Q-settingsdefault-01). Values are not logged (NFR-D-03).
- **Requirements:** C001-REQ-0515, C001-REQ-0516, C001-REQ-0517, C001-REQ-0526
- **Traces to:** C001-GOAL-01; F-09; RC-16; C001-DEC-005, C001-DEC-009

### C001-US-0504 — Stop a command and its child processes
- **As a** P-03 CLI app user
- **I want** the whole process tree of a running command terminated when the turn is interrupted, the query is cancelled or the command times out
- **So that** no orphaned processes keep running on my machine
- **Value / outcome:** clean stops
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-05
- **Context & notes:** RC-09 (process tree terminated on stop; a resumed session does not rerun a tool that was running when the process died). Process-group handling differs on Unix and Windows; the crate choice is made in 20-plan (C001-R-003 §G).
- **Requirements:** C001-REQ-0505, C001-REQ-0518
- **Traces to:** C001-GOAL-03; RC-09, RC-16

### C001-US-0505 — Run shell commands on Windows
- **As a** P-02 Rust SDK developer
- **I want** the Bash tool to work on Windows as it does on Linux and macOS
- **So that** the agents I build run on all three platforms
- **Value / outcome:** NFR-D-07 holds for the most platform-dependent tool
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-05
- **Context & notes:** Claude Code uses Git Bash on Windows and offers a separate PowerShell tool (RC-16); risk RK-5. Windows shell strategy: Git Bash is required on Windows; on Windows without Git Bash the Bash tool reports a typed "shell not found" error, and a PowerShell tool is a later change (Q-winshell-01).
- **Requirements:** C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0524, C001-REQ-0525
- **Traces to:** C001-GOAL-03, C001-GOAL-06; RC-16; NFR-D-07; RK-5
