---
capability: system-prompt-and-project-context
inventory_only: false
updated: 2026-12-09
---
# CAP-system-prompt-and-project-context — Living specification

## Requirements

### C001-REQ-1101 — Use a custom system prompt string
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the system prompt option is a string, THE runtime SHALL send that string, unchanged, as the system prompt.
- **Rationale:** F-10 string form kept (C001-DEC-005). The string replaces the whole prompt, so no environment block is added.
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1101.1

#### C001-AC-1101.1 — A string system prompt is sent unchanged

```gherkin
Scenario: C001-TS-1101 — Custom string replaces the whole prompt
  Given the system prompt option is the string "You are a SQL reviewer."
  When the developer starts a query with the prompt "Check this query"
  Then the system prompt of the first request is exactly "You are a SQL reviewer."
  And the system prompt does not hold the working directory path
```

```gherkin
Scenario: C001-TS-1102 — Whitespace and non-ASCII characters are kept byte for byte
  Given the system prompt option is the string "  Réponds en français.\n\n"
  When the developer starts a query with the prompt "Bonjour"
  Then the system prompt of the first request is byte-identical to "  Réponds en français.\n\n"
```

### C001-REQ-1102 — Use the preset prompt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the system prompt option selects the preset, THE runtime SHALL send the runtime's preset prompt as the system prompt.
- **Rationale:** F-10 preset form kept; the preset is the runtime's own text, not Claude Code's (C001-NG-04, RC-07). The environment block that ends it is C001-REQ-1106.
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1102.1

#### C001-AC-1102.1 — The preset option sends the runtime's preset prompt

```gherkin
Scenario: C001-TS-1103 — Preset prompt is sent
  Given the system prompt option selects the preset
  When the developer starts a query with the prompt "List the files"
  Then the system prompt of the first request starts with the preset golden text
  And the system prompt ends with the environment block
```

### C001-REQ-1103 — Append text to the preset prompt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the system prompt option selects the preset with appended text, THE runtime SHALL send the preset prompt followed by the appended text as the system prompt.
- **Rationale:** F-10 `append` kept. The appended text precedes the environment block (C001-REQ-1106), so the static part of the prompt stays first for prompt caching (RC-04).
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1103.1

#### C001-AC-1103.1 — Appended text follows the preset and precedes the environment block

```gherkin
Scenario: C001-TS-1104 — Preset with appended text
  Given the system prompt option selects the preset with the appended text "Always answer in French."
  When the developer starts a query with the prompt "List the files"
  Then the system prompt of the first request holds, in this order, the preset golden text, "Always answer in French." and the environment block
```

```gherkin
Scenario: C001-TS-1105 — Multi-line appended text is kept verbatim
  Given the system prompt option selects the preset with an appended text of 3 lines and 2 000 characters
  When the developer starts a query with the prompt "List the files"
  Then the system prompt of the first request holds the 3 lines unchanged between the preset golden text and the environment block
```

### C001-REQ-1104 — Default to the base prompt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE no system prompt option is set, THE runtime SHALL send the runtime's base prompt, which instructs the model on tool use only, as the system prompt.
- **Rationale:** F-10: with no system prompt option, the TypeScript SDK sends a short tool-calling prompt, not the full preset. Keeping that default holds parity and keeps embedded agents free of coding-agent instructions they did not ask for. The CLI app selects the preset (C001-REQ-1203).
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1104.1

#### C001-AC-1104.1 — Without a system prompt option the base prompt is sent

```gherkin
Scenario: C001-TS-1106 — Base prompt by default
  Given no system prompt option is set
  When the developer starts a query with the prompt "Add 2 and 3"
  Then the system prompt of the first request equals the base golden text
  And the system prompt does not hold the preset golden text
```

### C001-REQ-1105 — Reuse the session's recorded system prompt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the system-prompt configuration of a session is unchanged, THE runtime SHALL send, in every model request of the session including requests after a resume, the system prompt text built at the session's first request or at its latest compaction.
- **Rationale:** F-10 and RC-07 (the prompt is recorded at the first request and reused on resume unless the configuration changes); RC-04 (a stable prefix keeps the prompt cache valid). Rebuild after compaction: C001-REQ-1006. The transcript content is owned by C001-CAP-09. A resumed session keeps its recorded working directory (C001-REQ-0929), so the reused environment block stays true after a resume from another directory.
- **Stories:** C001-US-1101
- **Priority:** Must
- **Acceptance:** C001-AC-1105.1

#### C001-AC-1105.1 — The recorded system prompt is reused while the configuration is unchanged

```gherkin
Scenario: C001-TS-1107 — Every request of a session carries the same system prompt
  Given the system prompt option selects the preset
  And the mock answers the first turn with 2 tool_use responses followed by an end_turn response
  When the developer sends a second user message and the mock answers it with an end_turn response
  Then the 4 requests of the session carry byte-identical system prompts
```

```gherkin
Scenario: C001-TS-1108 — A resumed session reuses its recorded prompt
  Given a session transcript whose configuration selects the preset and whose recorded system prompt is "RECORDED-PROMPT-R1"
  When the developer resumes the session with the preset selected and sends "Continue"
  Then the system prompt of the next request is "RECORDED-PROMPT-R1"
```

```gherkin
Scenario: C001-TS-1109 — A changed configuration on resume builds a new prompt
  Given a session transcript recorded with the preset and the appended text "Rule A"
  When the developer resumes the session with the preset and the appended text "Rule B" and sends "Continue"
  Then the system prompt of the next request holds "Rule B" and does not hold "Rule A"
```

### C001-REQ-1106 — Describe the working environment in the preset prompt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the preset prompt is used, THE runtime SHALL end the system prompt with an environment block that states the working directory, the platform, the operating-system version, and either the shell that the Bash tool runs commands with or, when the runtime finds no shell for the Bash tool, that no shell is available.
- **Rationale:** RC-07 environment block. On Windows the shell is Git Bash (Q-winshell-01, C001-US-0505); on Windows without Git Bash the Bash tool fails with the shell-not-found error (C001-REQ-0523, C001-REQ-0524), and stating that no shell is available lets the model avoid Bash calls that would fail. The block is built once per session (C001-REQ-1105), so it does not break the cached prefix (RC-04). The version comes from the OS-version lookup (glossary; C001-REQ-1113); when the lookup gives none, C001-REQ-1114 applies; one completed lookup serves every block of the process (C001-REQ-1115). A git status snapshot (`includeGitInstructions`), attribution lines and skill or subagent lists are not added in CHG-001: the model can run `git status` through the Bash tool, and the other items belong to later features (parity notes).
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1106.1

#### C001-AC-1106.1 — The preset prompt ends with the working-environment block

```gherkin
Scenario Outline: C001-TS-1110 — Environment block per platform
  Given the system prompt option selects the preset
  And the runtime runs on <platform> with the working directory "<dir>"
  When the developer starts a query with the prompt "Where am I?"
  Then the environment block at the end of the system prompt states the working directory "<dir>", the platform "<platform>", the shell "<shell>" and the operating-system version that the host reports

  Examples:
    | platform | dir                    | shell                                  |
    | linux    | /home/ci/repo          | /bin/bash                              |
    | macos    | /Users/ci/repo         | /bin/bash                              |
    | windows  | C:\Users\ci\repo       | C:\Program Files\Git\bin\bash.exe      |
```

```gherkin
Scenario: C001-TS-1111 — A working directory with spaces and non-ASCII characters is stated verbatim
  Given the system prompt option selects the preset
  And the working directory is "/home/ci/my project/Zoë"
  When the developer starts a query with the prompt "Where am I?"
  Then the environment block states the working directory "/home/ci/my project/Zoë"
```

```gherkin
Scenario: C001-TS-1132 — Without a shell for the Bash tool the block says that no shell is available
  Given the system prompt option selects the preset
  And the runtime runs on windows without Git for Windows and with no Git Bash path option
  When the developer starts a query with the prompt "Where am I?"
  Then the environment block at the end of the system prompt states that no shell is available
  And the environment block names no bash.exe path
```

### C001-REQ-1113 — Keep the OS-version lookup off the console of the runtime process on Windows
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE runtime SHALL start each OS-version lookup so that no process of the lookup's process tree is attached to the console of the runtime process.
- **Rationale:** Defect D-066, found by the C001-DOD-032 release review: the OS-version lookup (glossary) of the environment block of C001-REQ-1106 started its process outside the process runner of C001-COMP-016. Q-d066-01 (10-spec questions-log Round 57, "Route through the runner (Recommended)"): the lookup goes through that runner, so the rule that C001-REQ-0532 sets for Bash commands, and Q-winconsole-01 for the key helper (C001-REQ-0242) and the session query (C001-REQ-0775), holds for it as a fourth start of the runtime. How often the lookup runs is C001-REQ-1115. Unchanged: the operating-system version that the block states (C001-REQ-1106). A runtime process without a console meets the rule as it is, and a process that attaches itself to that console through the Windows console API is outside the rule, as for C001-REQ-0532. Ending the lookup's process tree needs no requirement of its own: as for the session query, whose Job Object is an interface rule and no requirement (C001-REQ-0775; C001-IF-011 §8), the lookup runs in the runner's Job Object with kill-on-close, assigned before the lookup's code runs (C001-IF-012 §9 "Process tree" and "Console on Windows", item 3). On macOS the lookup goes through the same runner with no console change (Q-d066-01); on Linux the lookup reads the version file (glossary) and starts no process. The mechanism is shared with C001-REQ-0532 and fixed in 20-plan (C001-IF-012 §9, C001-COMP-016). Priority follows C001-REQ-1106, on whose lookup this requirement depends.
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1113.1

#### C001-AC-1113.1 — On Windows, no process of the OS-version lookup's process tree is attached to the console of the runtime process, and the block still states the version
```gherkin
@windows
Scenario: C001-TS-1138 — The OS-version lookup runs off the runtime's console
  Given the runtime process has a console
  And the lookup seam keeps the lookup's program "cmd" and replaces its arguments with "/D /C" and a command line that runs the console probe, named by its Windows path, with the argument 1500, appends its probe line to the fresh file "<tmp>/probe.log" and then runs "ver"
  And the system prompt option selects the preset
  When the developer starts a query with the prompt "Where am I?"
  Then "<tmp>/probe.log" holds exactly one probe line, whose console list does not hold the runtime process's ID
  And the runtime's console list, read while the probe waits, holds no process of the tree
  And the environment block at the end of the system prompt states the operating-system version that the test reads from "cmd /D /C ver"
```
The test uses the lookup seam and changes no registry value: an earlier draft set the current
user's cmd AutoRun value, a host-wide setting that a failed or killed test could leave in place
(Round 57). With the seam, the runner starts the same program with the same settings as the
release build, whose command is `cmd /D /C ver`; only the command line after `/C` differs, and the
start of `cmd /D /C ver` itself is checked by the windows row of C001-TS-1110. The command line
names the probe by its Windows path, not by `OXI_PROBE` (test conventions above). The query makes no tool call, so the lookup is the only cmd start of
the runtime. The tree is the lookup's cmd and the probe that it starts; cmd waits for the probe, so
both are alive when the list is read, and the probe inherits the console of cmd. The probe line
goes to the file, so the standard output of the lookup holds only the version line, which the test
compares with its own run of `cmd /D /C ver`. The race that D-057 names is not scripted; its
evidence is the 20-plan count of Q-winconsole-02 (C001-AC-0532.1 note).

### C001-REQ-1114 — State an unknown operating-system version when the lookup gives none
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the OS-version lookup fails to start, exits with a non-zero status, writes nothing other than white space to its standard output or does not end within its time limit, or on Linux the version file cannot be read or holds nothing other than white space, THEN THE runtime SHALL state the operating-system version as `unknown` in the environment block.
- **Rationale:** C001-REQ-1106 names no outcome for a lookup that gives no version; this requirement records it in the revision for defect D-066 (Q-d066-01, 10-spec questions-log Round 57). The code that D-066 reported writes `unknown` when the lookup fails, but `macOS ` or `Linux ` with no version after it when the lookup's output or the version file holds nothing other than white space (`crates/oxigent-core/src/prompt/environment.rs` › `read_os_version`); the D-066 task (C001-T-072) changes these cases to `unknown` (critic CR-154). The version file is named in the glossary entry "OS-version lookup". The rest of the block and the session start are unaffected, so a host that cannot report its version still gets a working session (constitution Principle 5). The time limit is the one of C001-IF-012 §9 "Console on Windows", item 7, after which the runner stops the lookup with its process tree. A lookup that ends in one of these cases is completed, so every later block of the process keeps `unknown` and no later session start repeats the lookup (C001-REQ-1115). Priority follows C001-REQ-1106.
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1114.1

#### C001-AC-1114.1 — When the OS-version lookup gives no version, the block states `unknown` and the session still starts

```gherkin
@windows @macos
Scenario Outline: C001-TS-1139 — A lookup that gives no version leaves the version unknown
  Given the system prompt option selects the preset
  And the lookup seam sets the lookup's time limit to 1 000 ms and replaces its program with <program>
  When the developer starts a query with the prompt "Where am I?"
  Then the environment block at the end of the system prompt states the operating-system version "unknown"
  And the environment block states the query's working directory, the platform, and the same shell line as a block built in the same job without the seam
  And the mock receives the first request of the session within 5 000 ms of the query start

  Examples:
    | case                         | program                                                              |
    | fails to start               | the path "<tmp>/missing/no-such-program", which does not exist       |
    | exits with a non-zero status | a program that writes "10.0.1" and exits with status 3               |
    | writes only white space      | a program that writes "  \r\n\t \r\n" and exits with status 0         |
    | writes nothing               | a program that writes nothing and exits with status 0                |
    | exceeds its time limit       | a program that writes "10.0.1" and then waits 30 000 ms              |
```

```gherkin
@linux
Scenario Outline: C001-TS-1140 — A Linux version file that gives no version leaves the version unknown: <case>
  Given the system prompt option selects the preset
  And the lookup seam replaces the path of the version file with "<tmp>/<file>", which <state>
  When the developer starts a query with the prompt "Where am I?"
  Then the environment block at the end of the system prompt states the operating-system version "unknown"
  And the mock receives the first request of the session

  Examples:
    | case                   | file      | state                                                   |
    | missing file           | osrelease | does not exist                                          |
    | a directory            | osrelease | is a directory                                          |
    | only white space       | osrelease | is a readable file that holds "  \n\t \n" and nothing else |
```
The "exceeds its time limit" row writes a version before it waits, so the block states `unknown`
only because the run ended at the time limit and not because the output was empty. "Within
5 000 ms" lets that row's 1 000 ms limit and the runner's stop pass and fails a start that waits for
the program's 30 000 ms. "A block built in the same job without the seam" is the environment block
of a query that the job starts in a test process that does not use the seam, with the same working
directory. On Linux the lookup starts no process (C001-IF-012 §9 "Console on Windows", item 7), so
C001-TS-1139 runs on Windows and macOS and C001-TS-1140 on Linux.

### C001-REQ-1115 — Reuse the first completed OS-version lookup for the whole process
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL state, in every environment block of a process, the operating-system version, or `unknown`, that the first completed OS-version lookup of the process gave, without starting an OS-version lookup after that one.
- **Rationale:** Critic CR-153: C001-TS-1141 checks that a later session of the process keeps the first lookup's outcome and starts no lookup, a rule that only the rationales of C001-REQ-1113 and C001-REQ-1114 stated before. The operating-system version does not change while the process runs, so one lookup per process is enough, and later session starts add no process start and no wait (`crates/oxigent-core/src/prompt/environment.rs` › `os_version`). A lookup is completed when it gives a version or ends in one of the cases of C001-REQ-1114, the end at its time limit included. A lookup stopped by an interrupt, a cancel or the drop of the session start that runs it is not completed, so the next session start of the process runs the lookup again (C001-IF-012 §9 "Console on Windows", item 7). The rule covers the block rebuilt after a compaction (C001-REQ-1105, C001-REQ-1006). Priority follows C001-REQ-1106.
- **Stories:** C001-US-1102
- **Priority:** Should
- **Acceptance:** C001-AC-1115.1

#### C001-AC-1115.1 — Every environment block of a process states the outcome of the first completed lookup, no lookup starts after it, and a lookup stopped by a cancel is run again

```gherkin
@windows @macos
Scenario Outline: C001-TS-1141 — A later session of the process keeps the first lookup's outcome and does not repeat the lookup: <case>
  Given the lookup seam sets the lookup's time limit to 1 000 ms and replaces its program with a program that appends one line to "<tmp>/starts.log" and then <behaviour>
  And a first session of the test process with the preset selected has sent its first request, whose environment block states the operating-system version "<version>"
  When the developer starts a second session in the same test process with the preset selected and the prompt "Where am I?"
  Then the environment block of the second session's first request states the operating-system version "<version>"
  And "<tmp>/starts.log" holds exactly one line

  Examples:
    | case                   | behaviour                                 | version |
    | a version              | writes "10.0.1" and exits with status 0   | 10.0.1  |
    | a non-zero exit        | exits with status 3                       | unknown |
    | the time limit reached | writes "10.0.1" and then waits 30 000 ms  | unknown |
```

```gherkin
@windows @macos
Scenario: C001-TS-1142 — A lookup stopped by a cancel of the session start runs again at the next session start
  Given the lookup seam sets the lookup's time limit to 60 000 ms and replaces its program with a program that appends one line to "<tmp>/starts.log" and then, when the file held no line before, waits 30 000 ms, and otherwise writes "10.0.1" and exits with status 0
  And the developer has run query() with the preset selected and the prompt "Hi", and "<tmp>/starts.log" holds one line
  And the developer has cancelled that query and its stream has ended with the typed cancellation error (Error::Cancelled)
  When the developer runs query() a second time in the same test process with the preset selected and the prompt "Where am I?"
  Then the environment block of the second query's first request states the operating-system version "10.0.1"
  And "<tmp>/starts.log" holds exactly two lines
  And the mock recorded no request of the first query
```
The "the time limit reached" row of C001-TS-1141 checks that a run ended at its time limit counts
as completed, and C001-TS-1142 that a run stopped by a cancel does not (C001-REQ-1115). In
C001-TS-1142 the first run's 30 000 ms wait stays inside the 60 000 ms limit, so only the cancel
stops it. The interrupt and the drop of a session start stop a run in the same way; they are not
scripted. Both scenarios run on Windows and macOS only: on Linux the lookup reads the version file
and starts no process.

### C001-REQ-1107 — Load project context at session start
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a session starts, THE runtime SHALL assemble the project context from these files in this order: the user memory file when the user source is enabled; then, for each directory from the filesystem root down to the working directory, `CLAUDE.md` and `.claude/CLAUDE.md` when the project source is enabled, except `.claude/CLAUDE.md` of the user's home directory, followed by `CLAUDE.local.md` when the local source is enabled.
- **Rationale:** RC-31 load order (broad to specific; closer files last; `CLAUDE.local.md` after `CLAUDE.md` in each directory); F-25 (loading per settings source); C001-DEC-005 (basic hierarchy loading); Q-settingsdefault-01 and Q-policyfiles-01 (own user memory file instead of `~/.claude/CLAUDE.md`). `.claude/CLAUDE.md` of the home directory is Claude Code's user-level file, so the walk skips it when the working directory is the home directory or lies below it (C001-REQ-1111); `CLAUDE.md` and `CLAUDE.local.md` of the home directory are ordinary ancestor files. Files that do not exist are skipped silently.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1107.1

#### C001-AC-1107.1 — Project context is assembled from the enabled sources in broad-to-specific order

```gherkin
Scenario: C001-TS-1112 — Full load order with all sources enabled
  Given "<home>/.oxigent/CLAUDE.md" holds "U-RULE"
  And "<home>/repo/CLAUDE.md" holds "R-RULE", "<home>/repo/.claude/CLAUDE.md" holds "RC-RULE" and "<home>/repo/CLAUDE.local.md" holds "RL-RULE"
  And "<home>/repo/app/CLAUDE.md" holds "A-RULE"
  When a session starts in "<home>/repo/app"
  Then the project context holds, in this order, "U-RULE", "R-RULE", "RC-RULE", "RL-RULE" and "A-RULE"
```

```gherkin
Scenario Outline: C001-TS-1113 — Only the files of enabled sources are loaded
  Given the files of C001-TS-1112 exist
  And the enabled settings sources are <sources>
  When a session starts in "<home>/repo/app"
  Then the project context holds exactly <markers>

  Examples:
    | sources        | markers                              |
    | user           | U-RULE                               |
    | project        | R-RULE, RC-RULE, A-RULE              |
    | local          | RL-RULE                              |
    | project, local | R-RULE, RC-RULE, RL-RULE, A-RULE     |
    | none           | no marker and no project-context block |
```

```gherkin
Scenario: C001-TS-1114 — Missing files are skipped silently
  Given the only project-context file is "<home>/repo/app/CLAUDE.md" holding "A-RULE"
  When a session starts in "<home>/repo/app"
  Then the project context holds "A-RULE" only
  And the diagnostics channel holds no warning about project-context files
```

```gherkin
Scenario: C001-TS-1115 — Working directory at the filesystem root
  Given the working directory is the filesystem root and the root holds "CLAUDE.md" with "ROOT-RULE"
  And no user memory file exists
  When a session starts
  Then the project context holds "ROOT-RULE" only
```

```gherkin
Scenario: C001-TS-1133 — Working directory equal to the home directory
  Given "<home>/.oxigent/CLAUDE.md" holds "U-RULE"
  And "<home>/CLAUDE.md" holds "HOME-PROJECT", "<home>/.claude/CLAUDE.md" holds "CC-USER" and "<home>/CLAUDE.local.md" holds "HOME-LOCAL"
  When a session starts in "<home>"
  Then the project context holds, in this order, "U-RULE", "HOME-PROJECT" and "HOME-LOCAL"
  And no request of the session holds "CC-USER"
```

```gherkin
@oracle
Scenario: C001-TS-1136 — Compare loading CLAUDE.md and .claude/CLAUDE.md of one directory with Claude Code
  Given a repository directory R that holds "CLAUDE.md" with "ROOT-RULE" and ".claude/CLAUDE.md" with "DOT-RULE", and no other project-context file
  When the runtime and Claude Code 2.1.332 each start a session in R with the project source enabled and the same model
  Then the parity notes record, for each, whether the project context holds "ROOT-RULE" and "DOT-RULE" and in which order
```

### C001-REQ-1108 — Deliver project context in the conversation
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL deliver the project context as a context block in the conversation, ahead of the first user prompt of the session, and not in the system prompt.
- **Rationale:** RC-31 and F-25 (content injected into the conversation as a system reminder, not into the system prompt); F-10. The block precedes the conversation so that it is part of the cached prefix (RC-04).
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1108.1

#### C001-AC-1108.1 — Project context is delivered in the conversation ahead of the first prompt

```gherkin
Scenario: C001-TS-1116 — Context block precedes the first prompt and stays out of the system prompt
  Given "<home>/repo/app/CLAUDE.md" holds "Use tabs."
  When the developer starts a query with the prompt "Format main.rs"
  Then the first message of the first request holds a project-context block with "Use tabs." before the text "Format main.rs"
  And the system prompt of the first request does not hold "Use tabs."
```

```gherkin
Scenario: C001-TS-1117 — The context block is delivered once per session
  Given a session whose first turn delivered the project context "Use tabs."
  When the developer sends the second user message "Now format lib.rs"
  Then the request for the second turn holds "Use tabs." exactly once, ahead of the first user prompt of the session
```

### C001-REQ-1109 — Strip block-level HTML comments
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL remove every block-level HTML comment, being the text from a `<!--` that starts a line after at most three spaces of indentation, outside a fenced code block, through the first `-->` that follows it, from the content of each project-context file before it adds the content to the project context.
- **Rationale:** RC-31 (block-level HTML comments are stripped before injection). The definition follows the CommonMark HTML block that starts with `<!--`. Not removed, so kept unchanged: an inline comment (a `<!--` that follows other text on its line), a comment inside a fenced or indented code block, and a `<!--` with no `-->` after it, so that no instruction text is lost silently. Text after the closing `-->` on its line stays.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1109.1

#### C001-AC-1109.1 — Block-level HTML comments are removed before injection

```gherkin
Scenario: C001-TS-1118 — A one-line block comment is removed
  Given "<home>/repo/app/CLAUDE.md" holds the lines "Line A", "<!-- maintainer note -->" and "Line B"
  When a session starts in "<home>/repo/app"
  Then the project context holds "Line A" and "Line B"
  And the project context does not hold "maintainer note"
```

```gherkin
Scenario: C001-TS-1119 — A block comment spanning 4 lines is removed
  Given "<home>/repo/app/CLAUDE.md" holds "Keep me", then a comment from "<!--" to "-->" over 4 lines holding "HIDDEN-1" and "HIDDEN-2", then "Keep me too"
  When a session starts in "<home>/repo/app"
  Then the project context holds "Keep me" and "Keep me too"
  And the project context holds neither "HIDDEN-1" nor "HIDDEN-2"
```

```gherkin
Scenario: C001-TS-1120 — Comments on the first and the last line of a file are removed
  Given "<home>/repo/app/CLAUDE.md" holds the lines "<!-- top -->", "Body rule" and "<!-- bottom -->"
  When a session starts in "<home>/repo/app"
  Then the project context holds "Body rule"
  And the project context holds neither "top" nor "bottom"
```

```gherkin
Scenario Outline: C001-TS-1134 — <case>
  Given "<home>/repo/app/CLAUDE.md" holds <content>
  When a session starts in "<home>/repo/app"
  Then the project context <outcome>

  Examples:
    | case                                              | content                                                                       | outcome                                                       |
    | A comment indented by 3 spaces is removed         | the lines "Rule A", "   <!-- GONE -->" and "Rule B"                            | holds "Rule A" and "Rule B" and does not hold "GONE"          |
    | Text after the closing marker stays               | the lines "<!-- GONE --> KEPT-TAIL" and "Rule B"                              | holds "KEPT-TAIL" and "Rule B" and does not hold "GONE"       |
    | An inline comment is kept                         | the line "Use tabs <!-- INLINE-KEPT --> always"                               | holds "Use tabs <!-- INLINE-KEPT --> always" unchanged        |
    | A comment indented by 4 spaces is kept            | the lines "Rule A", "", "    <!-- CODE-KEPT -->" and "Rule B"                 | holds "<!-- CODE-KEPT -->"                                    |
    | A comment in a fenced code block is kept          | the lines "~~~", "<!-- FENCE-KEPT -->" and "~~~" (a tilde code fence)          | holds "<!-- FENCE-KEPT -->"                                   |
    | An unclosed comment is kept                       | the lines "Rule A", "<!-- OPEN-KEPT" and "Rule B"                             | holds "<!-- OPEN-KEPT", "Rule A" and "Rule B"                 |
```

```gherkin
@oracle
Scenario: C001-TS-1137 — Compare comment stripping with Claude Code
  Given a repository directory R whose "CLAUDE.md" holds the six contents of C001-TS-1134 and the block comments of C001-TS-1118 and C001-TS-1119, separated by blank lines
  When the runtime and Claude Code 2.1.332 each start a session in R with the project source enabled and the same model
  Then the parity notes record, for each marker text, whether each one's project context holds it
```

### C001-REQ-1110 — Load subdirectory project context on demand
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a file tool reads, writes or edits a file in a subdirectory of the working directory, THE runtime SHALL add to the conversation, before the next model request, the project-context files of each directory between the working directory and the file's directory, the file's directory included, that the session has not loaded yet.
- **Rationale:** RC-31 (files in subdirectories load on demand); the enabled sources and the home-directory exclusion of C001-REQ-1107 apply. Added directories grant file access, not configuration discovery (RC-26), so files under them do not trigger loading. Reload after compaction: C001-REQ-1009.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1110.1

#### C001-AC-1110.1 — Project context of a subdirectory loads when a file tool first works in it

```gherkin
Scenario Outline: C001-TS-1121 — A file tool in a subdirectory loads the context of each directory on the way
  Given "<home>/repo/app/src/CLAUDE.md" holds "S-RULE" and "<home>/repo/app/src/lib/CLAUDE.md" holds "L-RULE"
  And the first request of the session held neither "S-RULE" nor "L-RULE"
  When the <tool> tool uses "src/lib/x.rs"
  Then the next request holds project-context blocks with "S-RULE" and "L-RULE"

  Examples:
    | tool  |
    | Read  |
    | Write |
    | Edit  |
```

```gherkin
Scenario: C001-TS-1122 — A loaded subdirectory is not loaded again
  Given a session that loaded "S-RULE" and "L-RULE" when the Read tool read "src/lib/x.rs"
  When the Read tool reads "src/lib/y.rs"
  Then the next request holds "S-RULE" and "L-RULE" exactly once each
```

```gherkin
Scenario: C001-TS-1123 — Concurrent reads in one subdirectory load its context once
  Given "<home>/repo/app/src/lib/CLAUDE.md" holds "L-RULE" and the session has not loaded it
  When the runtime runs 4 concurrent Read calls for "src/lib/a.rs", "src/lib/b.rs", "src/lib/c.rs" and "src/lib/d.rs"
  Then the next request holds "L-RULE" exactly once
```

```gherkin
Scenario Outline: C001-TS-1124 — Files outside the working directory load no project context
  Given "<dir>/CLAUDE.md" holds "OUTSIDE-RULE"
  And "<dir>" is <relation>
  When the Read tool reads "<path>"
  Then the next request does not hold "OUTSIDE-RULE"

  Examples:
    | dir                 | relation                                  | path                          |
    | <home>/repo/other   | a sibling of the working directory        | ../other/y.rs                 |
    | <home>/repo/other   | reached through a path with ".."          | src/../../other/y.rs          |
    | /data/shared        | an added directory of the session         | /data/shared/z.txt            |
```

```gherkin
Scenario: C001-TS-1125 — A file directly in the working directory adds no context
  Given the session has loaded the project context at session start
  When the Read tool reads "main.rs" in the working directory
  Then the next request holds no project-context block other than the one delivered at session start
```

```gherkin
Scenario: C001-TS-1126 — On-demand loading respects the enabled sources
  Given only the project source is enabled
  And "<home>/repo/app/src/CLAUDE.md" holds "S-RULE" and "<home>/repo/app/src/CLAUDE.local.md" holds "SL-RULE"
  When the Read tool reads "src/x.rs"
  Then the next request holds "S-RULE"
  And the next request does not hold "SL-RULE"
```

### C001-REQ-1111 — Never read Claude Code's user-level or managed-policy CLAUDE.md
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT read Claude Code's user-level CLAUDE.md file or any of its managed-policy CLAUDE.md files.
- **Rationale:** Q-settingsdefault-01 and Q-policyfiles-01 (questions-log Round 1): no Claude Code user or managed-policy files in CHG-001; C001-DEC-009 (own user-level storage). The paths are listed in RC-31. The prohibition covers `~/.claude/CLAUDE.md` when the ancestor walk of C001-REQ-1107 or the on-demand loading of C001-REQ-1110 reaches the home directory.
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1111.1

#### C001-AC-1111.1 — Claude Code's user-level and managed-policy CLAUDE.md files are never read

```gherkin
Scenario: C001-TS-1127 — The app's own user memory file is read instead of Claude Code's
  Given "<home>/.oxigent/CLAUDE.md" holds "OX-USER" and "<home>/.claude/CLAUDE.md" holds "CC-USER"
  When a session starts in "<home>/repo/app"
  Then the project context holds "OX-USER"
  And no request of the session holds "CC-USER"
```

```gherkin
Scenario: C001-TS-1128 — The ancestor walk through the home directory skips Claude Code's user file
  Given the project source is enabled and the working directory "<home>/repo/app" is below the home directory
  And "<home>/CLAUDE.md" holds "HOME-PROJECT" and "<home>/.claude/CLAUDE.md" holds "CC-USER"
  When a session starts in "<home>/repo/app"
  Then the project context holds "HOME-PROJECT"
  And no request of the session holds "CC-USER"
```

```gherkin
Scenario Outline: C001-TS-1129 — Managed-policy CLAUDE.md files are not read
  Given the managed-policy CLAUDE.md path that RC-31 lists for <platform> holds "CC-POLICY"
  When a session starts on <platform> with all sources enabled
  Then no request of the session holds "CC-POLICY"

  Examples:
    | platform |
    | linux    |
    | macos    |
    | windows  |
```

```gherkin
Scenario: C001-TS-1135 — On-demand loading under the home directory skips Claude Code's user file
  Given the working directory is "<home>" and the project source is enabled
  And "<home>/.claude/CLAUDE.md" holds "CC-USER" and "<home>/.claude/notes.txt" exists
  When the model calls Read on "<home>/.claude/notes.txt"
  Then no request of the session holds "CC-USER"
```

### C001-REQ-1112 — Skip an unreadable project-context file with a warning
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a project-context file exists but cannot be read or is not valid UTF-8, THEN THE runtime SHALL skip that file and report a warning that names its path through the diagnostics channel.
- **Rationale:** RC-29 practice for invalid configuration (skip with a warning); diagnostics channel per C001-US-0111; constitution Principle 5 (no panic on a recoverable condition).
- **Stories:** C001-US-1103
- **Priority:** Must
- **Acceptance:** C001-AC-1112.1

#### C001-AC-1112.1 — An unreadable or non-UTF-8 project-context file is skipped with a warning

```gherkin
Scenario Outline: C001-TS-1130 — The bad file is skipped and the others still load
  Given "<home>/repo/CLAUDE.md" holds "R-RULE"
  And "<home>/repo/app/CLAUDE.md" <problem>
  When a session starts in "<home>/repo/app"
  Then the diagnostics channel holds a warning that names the path "<home>/repo/app/CLAUDE.md"
  And the project context holds "R-RULE"
  And the mock receives the first request of the session

  Examples:
    | problem                                              |
    | holds the bytes FF FE 00 41                          |
    | has the mode 000 (Linux and macOS runners only)      |
```

```gherkin
Scenario: C001-TS-1131 — A bad subdirectory file loaded on demand is skipped with a warning
  Given "<home>/repo/app/src/CLAUDE.md" holds the bytes FF FE 00 41
  When the Read tool reads "src/x.rs"
  Then the diagnostics channel holds a warning that names the path "<home>/repo/app/src/CLAUDE.md"
  And the mock receives the next request with the Read result
```

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
