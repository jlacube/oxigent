---
id: "C001-CAP-11"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "System prompt and project context"
---
# C001-CAP-11 — Acceptance criteria and scenarios

Test setup shared by every scenario of this file:

- The mocked model client of ideation §8 records every request; "the system prompt" of a
  request is the system field it carries, and "the next request" is the next request it records.
- The **preset golden text** and the **base golden text** are the versioned prompt files of the
  running runtime version (C001-CON-07).
- The home directory is a fresh temporary directory `<home>`; the user memory file is
  `<home>/.oxigent/CLAUDE.md`. Unless a scenario says otherwise, the working directory is
  `<home>/repo/app` and the user, project and local sources are enabled.
- Each project-context file holds one marker text (for example `U-RULE`) so that a scenario can
  check whether and where its content is sent.
- `@oracle` = needs the opt-in Claude Code oracle (C001-DEC-003), is not part of the default CI
  run, and the parity notes (DOD-G-07) record any difference from Claude Code 2.1.332.

## C001-REQ-1101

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

## C001-REQ-1102

#### C001-AC-1102.1 — The preset option sends the runtime's preset prompt

```gherkin
Scenario: C001-TS-1103 — Preset prompt is sent
  Given the system prompt option selects the preset
  When the developer starts a query with the prompt "List the files"
  Then the system prompt of the first request starts with the preset golden text
  And the system prompt ends with the environment block
```

## C001-REQ-1103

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

## C001-REQ-1104

#### C001-AC-1104.1 — Without a system prompt option the base prompt is sent

```gherkin
Scenario: C001-TS-1106 — Base prompt by default
  Given no system prompt option is set
  When the developer starts a query with the prompt "Add 2 and 3"
  Then the system prompt of the first request equals the base golden text
  And the system prompt does not hold the preset golden text
```

## C001-REQ-1105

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

## C001-REQ-1106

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

## C001-REQ-1107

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

## C001-REQ-1108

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

## C001-REQ-1109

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

## C001-REQ-1110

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

## C001-REQ-1111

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

## C001-REQ-1112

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

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-1101 | TS-1101 | TS-1018 | TS-1102 | n/a: any string is sent unchanged; no failure path | n/a | n/a | n/a: the string is the developer's own input |
| C001-REQ-1102 | TS-1103 | TS-1110 | n/a: no limit in the requirement | n/a: the preset is compiled into the runtime; no failure path | n/a | n/a | n/a: no caller input |
| C001-REQ-1103 | TS-1104 | TS-1109 | TS-1105 | n/a: any appended string is accepted; no failure path | n/a | n/a | n/a: the appended text is the developer's own input |
| C001-REQ-1104 | TS-1106 | n/a: a single configuration (option unset) | n/a: no limit in the requirement | n/a: the base prompt is compiled into the runtime | n/a | n/a | n/a: no caller input |
| C001-REQ-1105 | TS-1107 | TS-1108, TS-1109 | TS-1017 | n/a: a transcript that cannot be read is C001-CAP-09 | n/a | TS-1107 | n/a: the recorded text comes from the app's own transcript |
| C001-REQ-1106 | TS-1110 | TS-1104, TS-1132 | TS-1111 | TS-1132 | n/a | n/a | n/a: the values come from the host |
| C001-REQ-1107 | TS-1112 | TS-1113, TS-1114, TS-1136 | TS-1115, TS-1133 | TS-1130 | TS-1113 | n/a: loaded once at session start | TS-1128, TS-1133 |
| C001-REQ-1108 | TS-1116 | n/a: one delivery form | n/a: no limit in the requirement | n/a: delivery has no failure path; read failures are C001-REQ-1112 | n/a | TS-1117 | n/a: the content is the user's own files |
| C001-REQ-1109 | TS-1118 | TS-1119, TS-1134, TS-1137 | TS-1120, TS-1134 | n/a: stripping has no failure path; an unclosed comment is kept (TS-1134) | n/a | n/a | n/a: stripping only removes text from a file the user controls |
| C001-REQ-1110 | TS-1121 | TS-1126 | TS-1125 | TS-1131 | TS-1126 | TS-1122, TS-1123 | TS-1124 |
| C001-REQ-1111 | TS-1127 | TS-1129, TS-1135 | TS-1128 | n/a: the files are never opened, so no read error can occur | TS-1127 | n/a | TS-1128, TS-1135 |
| C001-REQ-1112 | TS-1130 | TS-1131 | TS-1130 | TS-1130 | n/a | n/a | TS-1130 |

Notes on the n/a cells:

- **authorization** (n/a without text): the system prompt is set by the developer in code; no
  role or permission decides it. Where the settings sources act as the gate on which files are
  read, the row has a scenario (TS-1113, TS-1126, TS-1127).
- **concurrency/idempotency** (n/a without text): the system prompt and the session-start
  context are built once per session; repeated sends are covered by TS-1107 and TS-1117.
- TS-1017 and TS-1018 are defined in
  [CAP-10 acceptance](../CAP-10-context-compaction/acceptance.md).
