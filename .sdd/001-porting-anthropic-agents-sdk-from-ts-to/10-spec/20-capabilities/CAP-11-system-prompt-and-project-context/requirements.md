---
id: "C001-CAP-11"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "System prompt and project context"
---
# C001-CAP-11 — Requirements

Terms used below (preset prompt, base prompt, environment block, project context,
project-context file, user memory file) are defined in `40-domain/glossary-delta.md`. The preset
prompt, the base prompt and the tool descriptions are written from scratch, versioned and
reviewed (C001-CON-07, C001-NG-04, RK-9); their quality is measured by C001-NFR-016.

File locations follow C001-DEC-009 and the answers to Q-settingsdefault-01 and Q-policyfiles-01
(questions-log Round 1): the runtime reads project and ancestor CLAUDE.md files and the app's own
user memory file `~/.oxigent/CLAUDE.md` (`%USERPROFILE%\.oxigent\CLAUDE.md` on Windows), which
moves with the storage-directory option (C001-REQ-0808); it reads no Claude Code user-level or
managed-policy file. Which settings sources are enabled is decided by C001-CAP-08
(C001-US-0801): the SDK enables none unless the caller lists them, and the CLI app enables the
user, project and local sources (C001-REQ-1204). The system prompt and project context are
realized by C001-COMP-009; the files read are listed in C001-IF-010 §8.

## System prompt configuration (C001-US-1101)

### C001-REQ-1101 — Use a custom system prompt string
- **Pattern:** optional-feature
- **Statement:** WHERE the system prompt option is a string, THE runtime SHALL send that string, unchanged, as the system prompt.
- **Rationale:** F-10 string form kept (C001-DEC-005). The string replaces the whole prompt, so no environment block is added.
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1101.1

### C001-REQ-1102 — Use the preset prompt
- **Pattern:** optional-feature
- **Statement:** WHERE the system prompt option selects the preset, THE runtime SHALL send the runtime's preset prompt as the system prompt.
- **Rationale:** F-10 preset form kept; the preset is the runtime's own text, not Claude Code's (C001-NG-04, RC-07). The environment block that ends it is C001-REQ-1106.
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1102.1

### C001-REQ-1103 — Append text to the preset prompt
- **Pattern:** optional-feature
- **Statement:** WHERE the system prompt option selects the preset with appended text, THE runtime SHALL send the preset prompt followed by the appended text as the system prompt.
- **Rationale:** F-10 `append` kept. The appended text precedes the environment block (C001-REQ-1106), so the static part of the prompt stays first for prompt caching (RC-04).
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1103.1

### C001-REQ-1104 — Default to the base prompt
- **Pattern:** optional-feature
- **Statement:** WHERE no system prompt option is set, THE runtime SHALL send the runtime's base prompt, which instructs the model on tool use only, as the system prompt.
- **Rationale:** F-10: with no system prompt option, the TypeScript SDK sends a short tool-calling prompt, not the full preset. Keeping that default holds parity and keeps embedded agents free of coding-agent instructions they did not ask for. The CLI app selects the preset (C001-REQ-1203).
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1104.1

### C001-REQ-1105 — Reuse the session's recorded system prompt
- **Pattern:** state-driven
- **Statement:** WHILE the system-prompt configuration of a session is unchanged, THE runtime SHALL send, in every model request of the session including requests after a resume, the system prompt text built at the session's first request or at its latest compaction.
- **Rationale:** F-10 and RC-07 (the prompt is recorded at the first request and reused on resume unless the configuration changes); RC-04 (a stable prefix keeps the prompt cache valid). Rebuild after compaction: C001-REQ-1006. The transcript content is owned by C001-CAP-09. A resumed session keeps its recorded working directory (C001-REQ-0929), so the reused environment block stays true after a resume from another directory.
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1105.1

## Working environment (C001-US-1102)

### C001-REQ-1106 — Describe the working environment in the preset prompt
- **Pattern:** optional-feature
- **Statement:** WHERE the preset prompt is used, THE runtime SHALL end the system prompt with an environment block that states the working directory, the platform, the operating-system version, and either the shell that the Bash tool runs commands with or, when the runtime finds no shell for the Bash tool, that no shell is available.
- **Rationale:** RC-07 environment block. On Windows the shell is Git Bash (Q-winshell-01, C001-US-0505); on Windows without Git Bash the Bash tool fails with the shell-not-found error (C001-REQ-0523, C001-REQ-0524), and stating that no shell is available lets the model avoid Bash calls that would fail. The block is built once per session (C001-REQ-1105), so it does not break the cached prefix (RC-04). The version comes from the OS-version lookup (glossary; C001-REQ-1113); when the lookup gives none, C001-REQ-1114 applies; one completed lookup serves every block of the process (C001-REQ-1115). A git status snapshot (`includeGitInstructions`), attribution lines and skill or subagent lists are not added in CHG-001: the model can run `git status` through the Bash tool, and the other items belong to later features (parity notes).
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1106.1

### C001-REQ-1113 — Keep the OS-version lookup off the console of the runtime process on Windows
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE runtime SHALL start each OS-version lookup so that no process of the lookup's process tree is attached to the console of the runtime process.
- **Rationale:** Defect D-066, found by the C001-DOD-032 release review: the OS-version lookup (glossary) of the environment block of C001-REQ-1106 started its process outside the process runner of C001-COMP-016. Q-d066-01 (10-spec questions-log Round 57, "Route through the runner (Recommended)"): the lookup goes through that runner, so the rule that C001-REQ-0532 sets for Bash commands, and Q-winconsole-01 for the key helper (C001-REQ-0242) and the session query (C001-REQ-0775), holds for it as a fourth start of the runtime. How often the lookup runs is C001-REQ-1115. Unchanged: the operating-system version that the block states (C001-REQ-1106). A runtime process without a console meets the rule as it is, and a process that attaches itself to that console through the Windows console API is outside the rule, as for C001-REQ-0532. Ending the lookup's process tree needs no requirement of its own: as for the session query, whose Job Object is an interface rule and no requirement (C001-REQ-0775; C001-IF-011 §8), the lookup runs in the runner's Job Object with kill-on-close, assigned before the lookup's code runs (C001-IF-012 §9 "Process tree" and "Console on Windows", item 3). On macOS the lookup goes through the same runner with no console change (Q-d066-01); on Linux the lookup reads the version file (glossary) and starts no process. The mechanism is shared with C001-REQ-0532 and fixed in 20-plan (C001-IF-012 §9, C001-COMP-016). Priority follows C001-REQ-1106, on whose lookup this requirement depends.
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1113.1

### C001-REQ-1114 — State an unknown operating-system version when the lookup gives none
- **Pattern:** unwanted-behaviour
- **Statement:** IF the OS-version lookup fails to start, exits with a non-zero status, writes nothing other than white space to its standard output or does not end within its time limit, or on Linux the version file cannot be read or holds nothing other than white space, THEN THE runtime SHALL state the operating-system version as `unknown` in the environment block.
- **Rationale:** C001-REQ-1106 names no outcome for a lookup that gives no version; this requirement records it in the revision for defect D-066 (Q-d066-01, 10-spec questions-log Round 57). The code that D-066 reported writes `unknown` when the lookup fails, but `macOS ` or `Linux ` with no version after it when the lookup's output or the version file holds nothing other than white space (`crates/oxigent-core/src/prompt/environment.rs` › `read_os_version`); the D-066 task (C001-T-072) changes these cases to `unknown` (critic CR-154). The version file is named in the glossary entry "OS-version lookup". The rest of the block and the session start are unaffected, so a host that cannot report its version still gets a working session (constitution Principle 5). The time limit is the one of C001-IF-012 §9 "Console on Windows", item 7, after which the runner stops the lookup with its process tree. A lookup that ends in one of these cases is completed, so every later block of the process keeps `unknown` and no later session start repeats the lookup (C001-REQ-1115). Priority follows C001-REQ-1106.
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1114.1

### C001-REQ-1115 — Reuse the first completed OS-version lookup for the whole process
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL state, in every environment block of a process, the operating-system version, or `unknown`, that the first completed OS-version lookup of the process gave, without starting an OS-version lookup after that one.
- **Rationale:** Critic CR-153: C001-TS-1141 checks that a later session of the process keeps the first lookup's outcome and starts no lookup, a rule that only the rationales of C001-REQ-1113 and C001-REQ-1114 stated before. The operating-system version does not change while the process runs, so one lookup per process is enough, and later session starts add no process start and no wait (`crates/oxigent-core/src/prompt/environment.rs` › `os_version`). A lookup is completed when it gives a version or ends in one of the cases of C001-REQ-1114, the end at its time limit included. A lookup stopped by an interrupt, a cancel or the drop of the session start that runs it is not completed, so the next session start of the process runs the lookup again (C001-IF-012 §9 "Console on Windows", item 7). The rule covers the block rebuilt after a compaction (C001-REQ-1105, C001-REQ-1006). Priority follows C001-REQ-1106.
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1115.1

## Project CLAUDE.md files (C001-US-1103)

### C001-REQ-1107 — Load project context at session start
- **Pattern:** event-driven
- **Statement:** WHEN a session starts, THE runtime SHALL assemble the project context from these files in this order: the user memory file when the user source is enabled; then, for each directory from the filesystem root down to the working directory, `CLAUDE.md` and `.claude/CLAUDE.md` when the project source is enabled, except `.claude/CLAUDE.md` of the user's home directory, followed by `CLAUDE.local.md` when the local source is enabled.
- **Rationale:** RC-31 load order (broad to specific; closer files last; `CLAUDE.local.md` after `CLAUDE.md` in each directory); F-25 (loading per settings source); C001-DEC-005 (basic hierarchy loading); Q-settingsdefault-01 and Q-policyfiles-01 (own user memory file instead of `~/.claude/CLAUDE.md`). `.claude/CLAUDE.md` of the home directory is Claude Code's user-level file, so the walk skips it when the working directory is the home directory or lies below it (C001-REQ-1111); `CLAUDE.md` and `CLAUDE.local.md` of the home directory are ordinary ancestor files. Files that do not exist are skipped silently.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1107.1

### C001-REQ-1108 — Deliver project context in the conversation
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL deliver the project context as a context block in the conversation, ahead of the first user prompt of the session, and not in the system prompt.
- **Rationale:** RC-31 and F-25 (content injected into the conversation as a system reminder, not into the system prompt); F-10. The block precedes the conversation so that it is part of the cached prefix (RC-04).
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1108.1

### C001-REQ-1109 — Strip block-level HTML comments
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL remove every block-level HTML comment, being the text from a `<!--` that starts a line after at most three spaces of indentation, outside a fenced code block, through the first `-->` that follows it, from the content of each project-context file before it adds the content to the project context.
- **Rationale:** RC-31 (block-level HTML comments are stripped before injection). The definition follows the CommonMark HTML block that starts with `<!--`. Not removed, so kept unchanged: an inline comment (a `<!--` that follows other text on its line), a comment inside a fenced or indented code block, and a `<!--` with no `-->` after it, so that no instruction text is lost silently. Text after the closing `-->` on its line stays.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1109.1

### C001-REQ-1110 — Load subdirectory project context on demand
- **Pattern:** event-driven
- **Statement:** WHEN a file tool reads, writes or edits a file in a subdirectory of the working directory, THE runtime SHALL add to the conversation, before the next model request, the project-context files of each directory between the working directory and the file's directory, the file's directory included, that the session has not loaded yet.
- **Rationale:** RC-31 (files in subdirectories load on demand); the enabled sources and the home-directory exclusion of C001-REQ-1107 apply. Added directories grant file access, not configuration discovery (RC-26), so files under them do not trigger loading. Reload after compaction: C001-REQ-1009.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1110.1

### C001-REQ-1111 — Never read Claude Code's user-level or managed-policy CLAUDE.md
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT read Claude Code's user-level CLAUDE.md file or any of its managed-policy CLAUDE.md files.
- **Rationale:** Q-settingsdefault-01 and Q-policyfiles-01 (questions-log Round 1): no Claude Code user or managed-policy files in CHG-001; C001-DEC-009 (own user-level storage). The paths are listed in RC-31. The prohibition covers `~/.claude/CLAUDE.md` when the ancestor walk of C001-REQ-1107 or the on-demand loading of C001-REQ-1110 reaches the home directory.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1111.1

### C001-REQ-1112 — Skip an unreadable project-context file with a warning
- **Pattern:** unwanted-behaviour
- **Statement:** IF a project-context file exists but cannot be read or is not valid UTF-8, THEN THE runtime SHALL skip that file and report a warning that names its path through the diagnostics channel.
- **Rationale:** RC-29 practice for invalid configuration (skip with a warning); diagnostics channel per C001-US-0111; constitution Principle 5 (no panic on a recoverable condition).
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1112.1

## Parity notes (input to DOD-G-07)

Reference: `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007).

| Requirement | Reference behaviour | Rust behaviour | Parity |
|---|---|---|---|
| C001-REQ-1102, C001-REQ-1103 | Preset `claude_code` is Claude Code's unpublished prompt (F-10, RC-07) | Own preset written from scratch (C001-NG-04) | Capability holds; wording and agent behaviour differ (RK-9, C001-NFR-016) |
| C001-REQ-1104 | Unset option sends a short tool-calling prompt (F-10) | Base prompt written from scratch, tool use only | Holds |
| C001-REQ-1105 | `snapshot: false` turns reuse off; `string[]` with a dynamic boundary and `excludeDynamicSections` (F-10) | Not offered | Later (cache-control forms, C001-DEC-005) |
| C001-REQ-1106 | Environment block plus git status snapshot, attribution lines, skill and subagent lists (RC-07, F-25) | Environment block only | Difference: git status snapshot not added; the rest belongs to later features |
| C001-REQ-1107 | Also reads managed-policy CLAUDE.md, `~/.claude/CLAUDE.md`, `AGENTS.md` in place of CLAUDE.md, `@path` imports and `.claude/rules/` (RC-31, RC-32) | Reads `~/.oxigent/CLAUDE.md` instead of the Claude Code user file; no managed-policy file; no `AGENTS.md`, imports or rules | Difference (Q-policyfiles-01; RC-32 later) |
| C001-REQ-1107 | `CLAUDE.md` and `.claude/CLAUDE.md` in one directory (RC-31) | Both loaded, `CLAUDE.md` first | Compared with the reference by a differential test against the oracle (C001-AS-01), which inspects the project context the oracle records |
| C001-REQ-1109 | "Block-level HTML comments" stripped (RC-31); exact rule not documented | CommonMark-style block comment outside code blocks; inline and unterminated comments kept | Compared with the reference by a differential test against the oracle (C001-AS-01), which inspects the project context the oracle records |
| C001-REQ-1107 | TypeScript SDK loads all settings sources by default, so CLAUDE.md files load by default (F-24) | SDK loads no source by default, so no CLAUDE.md file loads unless the caller lists sources; the CLI app enables user, project and local | Difference (Q-settingsdefault-01) |
