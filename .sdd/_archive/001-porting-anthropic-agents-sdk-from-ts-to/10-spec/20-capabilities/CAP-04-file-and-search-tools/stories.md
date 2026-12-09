---
id: "C001-CAP-04"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "File and search tools"
---
# C001-CAP-04 — File and search tools: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-04.
Every call of these tools passes the permission engine (C001-CAP-07); path rules are C001-US-0705.

### C001-US-0401 — Let the agent read text files
- **As a** P-02 Rust SDK developer
- **I want** a built-in Read tool that returns a text file with line numbers, pages through long files, and refuses directories, binary files and oversized whole-file reads with guidance
- **So that** my agent can inspect files without me writing a tool
- **Value / outcome:** the most used tool of a coding agent, built in
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-04
- **Context & notes:** RC-11, text form (per-call output cap, whole-file size refusal, empty-file and past-the-end notices). A partial read does not count as a read for the read-before-edit rule (RC-11, C001-US-0403). Tool input fields per F-13 `FileReadInput`.
- **Out of scope:** image, PDF and notebook forms of Read (RC-20, later).
- **Requirements:** C001-REQ-0401, C001-REQ-0402, C001-REQ-0403, C001-REQ-0404, C001-REQ-0405, C001-REQ-0406, C001-REQ-0407, C001-REQ-0408, C001-REQ-0409, C001-REQ-0410, C001-REQ-0411, C001-REQ-0412, C001-REQ-0413, C001-REQ-0429, C001-REQ-0430, C001-REQ-0453
- **Traces to:** C001-GOAL-03; F-13; RC-11

### C001-US-0402 — Let the agent create or replace a file
- **As a** P-03 CLI app user
- **I want** the agent's Write tool to create a file or replace its whole content, and to refuse to overwrite an existing file it has not read when the model requires a prior read
- **So that** new files appear as asked and existing work is not overwritten blindly
- **Value / outcome:** safe whole-file writes
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-04
- **Context & notes:** RC-12 (never appends or merges; read-before-overwrite rule depends on the model, RK-10; UTF-8 output; refusal to write U+FFFD into a non-UTF-8 file). File-writing calls are governed by `Edit(...)` rules (C001-US-0703).
- **Requirements:** C001-REQ-0401, C001-REQ-0414, C001-REQ-0415, C001-REQ-0416, C001-REQ-0417, C001-REQ-0418, C001-REQ-0419
- **Traces to:** C001-GOAL-03; F-13; RC-12; RK-10

### C001-US-0403 — Let the agent edit a file by exact replacement
- **As a** P-03 CLI app user
- **I want** the agent's Edit tool to replace an exact string that occurs once in a file it has read, or every occurrence when asked, and to refuse ambiguous or missing matches
- **So that** the agent never changes my files in ways I cannot predict
- **Value / outcome:** precise, reviewable edits
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-04
- **Context & notes:** RC-13 (no regular expressions, no fuzzy matching; read-before-edit rule depends on the model, RK-10; a file changed on disk after the read can still be edited when the match is unambiguous; non-UTF-8 files refused with the UTF-16 LE BOM exception). `Read(...)` deny rules apply before any check (RC-13).
- **Out of scope:** MultiEdit (legacy, C001-R-003 Conflicting evidence).
- **Requirements:** C001-REQ-0401, C001-REQ-0420, C001-REQ-0421, C001-REQ-0422, C001-REQ-0423, C001-REQ-0424, C001-REQ-0425, C001-REQ-0426, C001-REQ-0427, C001-REQ-0428, C001-REQ-0429, C001-REQ-0430, C001-REQ-0431
- **Traces to:** C001-GOAL-03; F-13; RC-13; RK-10

### C001-US-0404 — Let the agent find files by pattern
- **As a** P-02 Rust SDK developer
- **I want** a built-in Glob tool that finds files by a glob pattern with `**` and brace alternatives, sorted by modification time and capped with a truncation flag
- **So that** my agent locates files without spawning shell commands
- **Value / outcome:** portable file discovery on every platform
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-04
- **Context & notes:** RC-14 (does not filter by `.gitignore` by default; a null byte in the pattern or path is an error). Claude Code leaves Glob and Grep out of the default tool set on macOS and Linux (RC-14); CHG-001 includes them on Linux, macOS and Windows (C001-REQ-0452), and the difference is recorded in the parity notes (DOD-G-07).
- **Requirements:** C001-REQ-0401, C001-REQ-0432, C001-REQ-0433, C001-REQ-0434, C001-REQ-0435, C001-REQ-0436, C001-REQ-0437, C001-REQ-0452
- **Traces to:** C001-GOAL-03; F-13; RC-14

### C001-US-0405 — Let the agent search file contents
- **As a** P-02 Rust SDK developer
- **I want** a built-in Grep tool that searches file contents with ripgrep regular-expression syntax, returns matching files, matching lines or counts, filters by glob or file type, and pages its output
- **So that** my agent finds code and text across a project
- **Value / outcome:** the search capability of Claude Code without a ripgrep install
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-04
- **Context & notes:** RC-15 (output modes `files_with_matches`, `content`, `count`; multiline; `head_limit` and `offset`; gitignored files skipped; the regex engine's diagnostic returned for an invalid pattern). `Read(...)` deny rules apply to Grep and Glob on a best-effort basis (RC-26).
- **Requirements:** C001-REQ-0401, C001-REQ-0438, C001-REQ-0439, C001-REQ-0440, C001-REQ-0441, C001-REQ-0442, C001-REQ-0443, C001-REQ-0444, C001-REQ-0445, C001-REQ-0446, C001-REQ-0447, C001-REQ-0448, C001-REQ-0449, C001-REQ-0450, C001-REQ-0451, C001-REQ-0452, C001-REQ-0454
- **Traces to:** C001-GOAL-03; F-13; RC-15, RC-26
