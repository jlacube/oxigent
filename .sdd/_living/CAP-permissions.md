---
capability: permissions
inventory_only: false
updated: 2026-12-09
---
# CAP-permissions — Living specification

## Requirements

### C001-REQ-0701 — Permission modes of the slice
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept exactly the permission modes `default`, `acceptEdits`, `dontAsk` and `bypassPermissions` as the permission mode of a query.
- **Rationale:** F-12 kept in part with these four modes (C001-DEC-005); `auto` (RC-27) and `plan` (RC-23) are later.
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0701.1

#### C001-AC-0701.1 — Exactly the four modes of the slice are accepted
```gherkin
Scenario Outline: C001-TS-0701 — Each mode of the slice starts a query
  Given the bypass opt-in is given
  And the permission-mode option is "<mode>"
  When the application starts the query
  Then the mocked model client receives the first model request
  And no error is returned

  Examples:
    | mode              |
    | default           |
    | acceptEdits       |
    | dontAsk           |
    | bypassPermissions |
```
```gherkin
Scenario Outline: C001-TS-0702 — A mode outside the slice is rejected
  Given the programmatic settings are {"permissions":{"defaultMode":"<value>"}}
  When the application starts the query
  Then the query fails with the typed invalid-settings error
  And the mocked model client receives no model request

  Examples:
    | value   |
    | plan    |
    | auto    |
    | Default |
```

### C001-REQ-0702 — Start in the default mode
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query starts and neither its options nor its applied settings set a permission mode, THE permission engine SHALL apply the `default` mode.
- **Rationale:** F-12 and RC-24: SDK sessions start in `default` (Manual) since Claude Code 2.1.302. The default mode approves nothing by itself, so it is no built-in approval under the constitution's user-initiated rule.
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0702.1

#### C001-AC-0702.1 — With no mode set, the default mode applies
```gherkin
Scenario Outline: C001-TS-0703 — Mode in effect when the options set none
  Given the permission-mode option is not set
  And the user settings file under "/home/u/.oxigent" holds <user-file>
  And the "<sources>" settings sources are selected
  And a recording permission callback is registered
  When the model requests a Write call on "/work/proj/src/new.rs"
  Then <outcome>

  Examples:
    | user-file                                       | sources | outcome                   |
    | {}                                              | user    | the callback is asked     |
    | {"permissions":{"defaultMode":"acceptEdits"}}   | none    | the callback is asked     |
    | {"permissions":{"defaultMode":"acceptEdits"}}   | user    | the call runs silently    |
```

### C001-REQ-0703 — Deny when nobody can be asked
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a tool call reaches the ask outcome and no permission callback is registered, THE permission engine SHALL deny the call.
- **Rationale:** F-12 ("in `default` a call needing approval with no callback is denied"); RC-24. Applies in every mode; the CLI app's unattended runs rely on it (C001-US-1208).
- **Stories:** C001-US-0701, C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0703.1

#### C001-AC-0703.1 — A call that needs approval is denied when no callback exists
```gherkin
Scenario Outline: C001-TS-0704 — Ask outcome without a callback denies in every mode
  Given the permission mode is "<mode>"
  And the bypass opt-in is given
  And the rules are <rules>
  And no permission callback is registered
  When the model requests <call>
  Then the call is denied
  And the error tool result states that no permission callback is registered

  Examples:
    | mode              | rules                         | call                                        |
    | default           | none                          | a Bash call "rm -rf build"                  |
    | acceptEdits       | none                          | a WebFetch call on "https://example.com/"   |
    | bypassPermissions | ask "Bash(git push *)"        | a Bash call "git push origin main"          |
```

### C001-REQ-0704 — acceptEdits approves file edits inside the working directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the permission mode is `acceptEdits`, WHEN no deny or ask rule matches a Write or Edit call whose target path is inside the working directories and is not a protected path, THE permission engine SHALL approve the call.
- **Rationale:** F-12, RC-24, RC-26 (protected paths still prompt in `acceptEdits`). A mode the user selected counts as user approval only for the calls it approves (constitution, user-initiated rule; C001-DEC-006). `acceptEdits` approves only file edits: WebFetch and WebSearch calls still need an allow rule or reach the ask outcome (C001-REQ-0603), and of the modes only `bypassPermissions` approves a web call without a rule (C001-REQ-0706); Q-acceptedits-01 (questions-log Round 4).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0704.1
- **Open items:** Whether Claude Code's `acceptEdits` also approves shell file-system commands is not covered by C001-R-003. CHG-001 approves Write and Edit calls only, which is equal to or stricter than the reference; not checked against the oracle in CHG-001 (parity notes).

#### C001-AC-0704.1 — acceptEdits approves edits inside the working directories and nothing else
```gherkin
Scenario Outline: C001-TS-0705 — An edit inside the working directories runs silently
  Given the permission mode is "acceptEdits"
  And a recording permission callback is registered
  When the model requests a <tool> call on "/work/proj/src/main.rs"
  Then the call runs silently
  And the file "/work/proj/src/main.rs" holds the requested content

  Examples:
    | tool  |
    | Write |
    | Edit  |
```
```gherkin
Scenario Outline: C001-TS-0706 — acceptEdits does not approve edits outside or on protected paths
  Given the permission mode is "acceptEdits"
  And a recording permission callback is registered
  When the model requests a Write call on "<path>"
  Then the callback is asked
  And the file "<path>" is unchanged

  Examples:
    | path                              |
    | /etc/hosts                        |
    | /work/other/a.txt                 |
    | /work/proj/.git/config            |
    | /work/proj/.claude/settings.json  |
```
```gherkin
Scenario Outline: C001-TS-0707 — acceptEdits does not approve web calls (Q-acceptedits-01)
  Given the permission mode is "acceptEdits"
  And no allow rule names a web tool
  And a recording permission callback is registered
  When the model requests <call>
  Then the callback is asked
  And the recording proxy receives no request

  Examples:
    | call                                        |
    | a WebFetch call on "https://example.com/"   |
    | a WebSearch call for "rust async"           |
```
```gherkin
Scenario: C001-TS-0708 — A deny rule wins over acceptEdits
  Given the permission mode is "acceptEdits"
  And the deny rule "Edit(/secrets/**)" is set
  When the model requests a Write call on "/work/proj/secrets/key.txt"
  Then the call is denied
  And the file "/work/proj/secrets/key.txt" does not exist
```

### C001-REQ-0705 — dontAsk denies instead of asking
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the permission mode is `dontAsk`, WHEN a tool call reaches the ask outcome, THE permission engine SHALL deny the call without calling the permission callback.
- **Rationale:** RC-24 ("`dontAsk` denies anything that would prompt").
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0705.1

#### C001-AC-0705.1 — dontAsk denies whatever would prompt
```gherkin
Scenario: C001-TS-0709 — dontAsk denies without calling the callback
  Given the permission mode is "dontAsk"
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then the call is denied
  And the recording callback has 0 calls
```
```gherkin
Scenario: C001-TS-0710 — dontAsk still runs a call that an allow rule approves
  Given the permission mode is "dontAsk"
  And the allow rule "Bash(make release)" is set
  When the model requests a Bash call "make release"
  Then the call runs silently
```

### C001-REQ-0706 — bypassPermissions approves what no rule stops
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the permission mode is `bypassPermissions`, WHEN no deny or ask rule matches a tool call, THE permission engine SHALL approve the call.
- **Rationale:** F-12 (deny rules apply even in `bypassPermissions`; ask rules reach the callback even in bypass); RC-24; RC-26 (protected paths allowed in `bypassPermissions`). A Bash command that cannot be parsed or nests past the bound and one with a redirection or `tee` target that cannot be resolved are approved too (C001-REQ-0729, C001-REQ-0736; Q-bypassunresolved-01, 10-spec questions-log Round 38).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0706.1

#### C001-AC-0706.1 — bypassPermissions approves every call that no deny or ask rule stops
```gherkin
Scenario Outline: C001-TS-0711 — bypassPermissions approves unruled calls
  Given the bypass opt-in is given
  And the permission mode is "bypassPermissions"
  And a recording permission callback is registered
  When the model requests <call>
  Then the call runs silently

  Examples:
    | call                                                                         |
    | a Bash call "make release"                                                   |
    | a Write call on "/work/other/out.txt"                                        |
    | a Write call on "/work/proj/.git/hooks/pre-commit"                           |
    | a Bash call "make > $OUT"                                                    |
    | a Bash call whose command is "echo hi" nested in 65 subshells "( … )"        |
```
```gherkin
Scenario Outline: C001-TS-0712 — Deny and ask rules still apply in bypassPermissions
  Given the bypass opt-in is given
  And the permission mode is "bypassPermissions"
  And the <kind> rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  Examples:
    | kind | rule             | call                                                                   | outcome               |
    | deny | Bash(rm *)       | a Bash call "rm -rf build"                                             | the call is denied    |
    | ask  | Bash(git push *) | a Bash call "git push origin main"                                     | the callback is asked |
    | deny | Bash(make)       | a Bash call "make > $OUT"                                              | the call is denied    |
    | deny | Bash(*echo hi*)  | a Bash call whose command is "echo hi" nested in 65 subshells "( … )"  | the call is denied    |
```
C001-TS-0711 rows 4 and 5 and C001-TS-0712 rows 3 and 4 (Q-bypassunresolved-01, 10-spec
questions-log Round 38, "Bypass approves them, as built"; critic CR-77): in `bypassPermissions` a
redirection target that cannot be resolved (`$OUT`, C001-IF-011 §4.6) and a command nested past the
bound of C001-IF-011 §4.1 do not reach the ask outcome; only a deny or ask rule stops them. In row 3
the deny rule matches the subcommand `make`, whose matching text leaves the redirection out
(C001-IF-011 §4.4); in row 4 it matches the whole command text of the unparseable command
(C001-REQ-0729).

### C001-REQ-0707 — bypassPermissions needs the explicit opt-in
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission-mode option or the programmatic settings request `bypassPermissions` and the application has not given the bypass opt-in, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-12 (`allowDangerouslySkipPermissions: true` required); RC-24 (bypass must be enabled at launch); constitution Principle 5.
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0707.1

#### C001-AC-0707.1 — bypassPermissions without the opt-in fails the query before any request
```gherkin
Scenario Outline: C001-TS-0713 — Bypass requested without the opt-in
  Given the bypass opt-in is not given
  And <source> requests "bypassPermissions"
  When the application starts the query
  Then the query fails with the typed bypass-not-enabled error
  And the mocked model client receives no model request

  Examples:
    | source                                                              |
    | the permission-mode option                                          |
    | the programmatic settings {"permissions":{"defaultMode":"bypassPermissions"}} |
```

### C001-REQ-0708 — No bypassPermissions as root
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF `bypassPermissions` would take effect while the process runs with effective user ID 0 on Linux or macOS, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-12 and RC-24 (bypass refused as root).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0708.1
- **Open items:** the reference documents no equivalent check for an elevated Windows process; none is required in CHG-001.

#### C001-AC-0708.1 — bypassPermissions is refused for effective user ID 0
```gherkin
Scenario Outline: C001-TS-0714 — Bypass as root on Linux or macOS
  Given the process runs on <os> with effective user ID 0
  And the bypass opt-in is given
  And <source> sets the mode "bypassPermissions"
  When the application starts the query
  Then the query fails with the typed bypass-as-root error
  And the mocked model client receives no model request

  Examples:
    | os    | source                                                     |
    | Linux | the permission-mode option                                 |
    | macOS | the user settings file with the "user" source selected     |
```

### C001-REQ-0709 — bypassPermissions never comes from a project-level file
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF `.claude/settings.json`, `.claude/settings.local.json` or the saved-permission file sets `permissions.defaultMode` to `bypassPermissions`, or the user settings file sets it while the bypass opt-in is absent, THEN THE permission engine SHALL ignore that value and emit a diagnostics warning.
- **Rationale:** RC-24 and RC-29 (`bypassPermissions` does not take effect from project or local settings); C001-DEC-009; C001-US-0701 ("`bypassPermissions` never comes from project or local settings"). Reading: a project-level file never supplies `bypassPermissions`, even with the opt-in; the user settings file supplies it only with the opt-in. The programmatic settings are covered by C001-REQ-0707. Diagnostics channel per C001-US-0111; warning code `settings.bypass_ignored` (errors.md §5).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0709.1

#### C001-AC-0709.1 — A project-level or unauthorised bypassPermissions value is ignored with a warning
```gherkin
Scenario Outline: C001-TS-0715 — bypassPermissions from a project-level file never takes effect
  Given the bypass opt-in is given
  And the primary working directory is trusted
  And the "project" and "local" settings sources are selected
  And <file> holds {"permissions":{"defaultMode":"bypassPermissions"}}
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then the callback is asked
  And the diagnostics channel holds 1 warning with the code "settings.bypass_ignored"

  Examples:
    | file                                                       |
    | /work/proj/.claude/settings.json                           |
    | /work/proj/.claude/settings.local.json                     |
    | the saved-permission file of "/work/proj"                  |
```
```gherkin
Scenario Outline: C001-TS-0716 — bypassPermissions from the user settings file needs the opt-in
  Given the "user" settings source is selected
  And the user settings file holds {"permissions":{"defaultMode":"bypassPermissions"}}
  And the bypass opt-in is <opt-in>
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then <outcome>
  And the diagnostics channel holds <warnings> warning with the code "settings.bypass_ignored"

  Examples:
    | opt-in    | outcome                 | warnings |
    | not given | the callback is asked   | 1        |
    | given     | the call runs silently  | 0        |
```

### C001-REQ-0710 — Apply a new mode to later checks
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the application requests a permission-mode change on an open `Client`, THE permission engine SHALL apply the new mode to every permission check that starts after the request completes.
- **Rationale:** F-15 set permission mode kept (C001-DEC-005); needs the multi-turn `Client` (C001-US-0103).
- **Stories:** C001-US-0702
- **Priority:** Must
- **Acceptance:** C001-AC-0710.1

#### C001-AC-0710.1 — A mode change applies to every later permission check
```gherkin
Scenario: C001-TS-0717 — A new mode governs the next turn
  Given an open Client in the "default" mode with a recording permission callback
  And the application has set the permission mode to "acceptEdits" and the request has completed
  When the model requests a Write call on "/work/proj/src/a.rs" in the next turn
  Then the call runs silently
```
```gherkin
Scenario: C001-TS-0718 — A check that was waiting keeps its course; later checks use the new mode
  Given an open Client in the "default" mode
  And the permission callback is waiting on a Bash call "make a"
  And the application has set the permission mode to "dontAsk" and the request has completed
  When the callback answers allow for "make a" and the model then requests a Bash call "make b"
  Then "make a" runs
  And "make b" is denied without a second callback call
```

### C001-REQ-0711 — Report the mode in effect
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a permission-mode change request completes, THE SDK SHALL return the permission mode now in effect to the caller.
- **Rationale:** F-12 and F-15 (since 0.3.332 `setPermissionMode()` resolves with the mode now in effect).
- **Stories:** C001-US-0702
- **Priority:** Must
- **Acceptance:** C001-AC-0711.1

#### C001-AC-0711.1 — The mode change returns the mode now in effect
```gherkin
Scenario Outline: C001-TS-0719 — The returned mode is the one in effect
  Given an open Client in the "<from>" mode
  When the application requests the permission mode "<to>"
  Then the request returns "<to>"

  Examples:
    | from        | to          |
    | default     | acceptEdits |
    | acceptEdits | dontAsk     |
    | default     | default     |
```

### C001-REQ-0712 — Announce the new mode in the stream
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission mode of a session changes, THE runtime SHALL emit a status message that carries the new permission mode.
- **Rationale:** F-06 (`status {status, permissionMode?}`), kept as a Rust type (C001-US-0104).
- **Stories:** C001-US-0702
- **Priority:** Should
- **Acceptance:** C001-AC-0712.1

#### C001-AC-0712.1 — The stream announces the new mode
```gherkin
Scenario Outline: C001-TS-0720 — A status message carries the new mode
  Given an open Client in the "default" mode
  When <trigger>
  Then the message stream holds a status message with permission mode "acceptEdits"

  Examples:
    | trigger                                                                                     |
    | the application requests the permission mode "acceptEdits"                                  |
    | the permission callback answers allow with a set-mode update to "acceptEdits" (session)     |
```

### C001-REQ-0713 — No switch to bypassPermissions without the opt-in
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a permission-mode change requests `bypassPermissions` and the query started without the bypass opt-in or runs under the condition of C001-REQ-0708, THEN THE SDK SHALL return a typed error and keep the current mode.
- **Rationale:** RC-24 (bypass must be enabled at launch, refused as root); constitution Principle 5.
- **Stories:** C001-US-0702
- **Priority:** Must
- **Acceptance:** C001-AC-0713.1

#### C001-AC-0713.1 — A switch to bypassPermissions without the opt-in or as root fails and keeps the mode
```gherkin
Scenario Outline: C001-TS-0721 — Refused switch to bypassPermissions
  Given an open Client in the "acceptEdits" mode
  And the query started <condition>
  When the application requests the permission mode "bypassPermissions"
  Then the request returns the typed <error> error
  And a Bash call "make release" requested next makes the callback be asked

  Examples:
    | condition                                                   | error              |
    | without the bypass opt-in                                   | bypass-not-enabled |
    | with the bypass opt-in, as effective user ID 0 on Linux     | bypass-as-root     |
```

### C001-REQ-0714 — Rule syntax and sources
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL accept allow, ask and deny rules written as a tool name alone or as a tool name followed by a specifier in parentheses, from the allowed-tools and disallowed-tools query options, the programmatic settings and the applied settings layers.
- **Rationale:** F-12 and RC-24 (`Tool` or `Tool(specifier)`); the allowed-tools option adds allow rules and the disallowed-tools option adds deny rules (F-12, F-13). Layers and merging: C001-REQ-0811, C001-REQ-0813 (C001-CAP-08). Specifier forms: Bash (C001-REQ-0726), Read and Edit (C001-REQ-0737), WebFetch domains (C001-CAP-06), other tools (C001-REQ-0724).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0714.1

#### C001-AC-0714.1 — Rules in both forms are read from every rule source
```gherkin
Scenario Outline: C001-TS-0722 — Rule sources and rule forms
  Given the "user" settings source is selected
  And <source> holds the <kind> rule "<rule>"
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then <outcome>

  Examples:
    | source                        | kind  | rule               | outcome                |
    | the allowed-tools option      | allow | Bash(make release) | the call runs silently |
    | the programmatic settings     | allow | Bash(make *)       | the call runs silently |
    | the user settings file        | allow | Bash               | the call runs silently |
    | the disallowed-tools option   | deny  | Bash(make *)       | the call is denied     |
    | the programmatic settings     | ask   | Bash(make release) | the callback is asked  |
```

### C001-REQ-0715 — Decision order
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the model requests a tool call, THE permission engine SHALL decide the call at the first of these steps that applies: (1) a matching deny rule denies it; (1a) a Read call on a spill file of the current session is approved (C001-REQ-0324); (2) a matching ask rule sends it to the ask outcome; (3) the permission mode approves it (C001-REQ-0704, C001-REQ-0706); (4) a matching allow rule approves it; (5) a built-in approval approves it (C001-REQ-0733, C001-REQ-0740); (6) otherwise it reaches the ask outcome.
- **Rationale:** F-12 order without hooks (hooks later, RC-36); RC-24 (the first match wins, specificity does not change the order). Protected paths restrict steps 3 to 5 (C001-REQ-0741); the block-outside settings act at step 1 (C001-REQ-0744, C001-REQ-0745). Step 1a sits between steps 1 and 2 so that deny rules keep their precedence while an ask rule such as `Read` does not stop the model from reading its own spilled output (critic CR-15; C001-SPEC-STATES §3); it is numbered 1a so that the step numbers other requirements cite stay valid.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0715.1

#### C001-AC-0715.1 — The first applicable step decides the call
```gherkin
Scenario Outline: C001-TS-0723 — Decision order deny, ask, mode, allow, built-in, ask outcome
  Given the permission mode is "<mode>"
  And the rules are <rules>
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  Examples:
    | mode        | rules                                            | call                                   | outcome                |
    | default     | deny "Bash(git *)", allow "Bash(git status)"     | a Bash call "git status"               | the call is denied     |
    | default     | ask "Bash(git push *)", allow "Bash(git push *)" | a Bash call "git push origin main"     | the callback is asked  |
    | acceptEdits | ask "Edit(/src/**)"                              | an Edit call on "/work/proj/src/a.rs"  | the callback is asked  |
    | default     | allow "Bash(make release)"                       | a Bash call "make release"             | the call runs silently |
    | default     | deny "Read(/notes.txt)"                          | a Read call on "/work/proj/notes.txt"  | the call is denied     |
    | default     | none                                             | a Read call on "/work/proj/notes.txt"  | the call runs silently |
    | default     | none                                             | a Bash call "make release"             | the callback is asked  |
```
```gherkin
Scenario Outline: C001-TS-0792 — Step 1a: a read of the session's own spill file sits between deny and ask rules
  Given an earlier tool result of the current session was spilled to the file P under "/home/u/.oxigent", and an earlier result of another session to the file Q
  And the rules are <rules>
  And a recording permission callback is registered
  When the model requests a Read call on <target>
  Then <outcome>

  Examples:
    | rules                                        | target | outcome                |
    | ask "Read"                                   | P      | the call runs silently |
    | ask "Read(//home/u/.oxigent/**)"             | P      | the call runs silently |
    | deny "Read(//home/u/.oxigent/**)", ask "Read" | P      | the call is denied     |
    | ask "Read"                                   | Q      | the callback is asked  |
```

### C001-REQ-0716 — A denied call reaches the model as an error result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine denies a tool call, THE runtime SHALL send the model an error tool result that states the denial reason, without running the tool.
- **Rationale:** F-12 (deny result with a message); one tool result per tool call (RC-02).
- **Stories:** C001-US-0703, C001-US-0708
- **Priority:** Must
- **Acceptance:** C001-AC-0716.1

#### C001-AC-0716.1 — A denial reaches the model as an error result and the tool does not run
```gherkin
Scenario: C001-TS-0724 — Two denied calls give two error results
  Given the deny rule "Edit(/docs/**)" is set
  When the model requests, in one assistant message, Write calls on "/work/proj/docs/a.md" and "/work/proj/docs/b.md"
  Then the next model request carries exactly one error tool result per tool-use ID
  And each error tool result states the denial reason naming the rule "Edit(/docs/**)"
  And the files "/work/proj/docs/a.md" and "/work/proj/docs/b.md" do not exist
```

### C001-REQ-0717 — A bare deny rule removes the tool
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE a deny rule in force when the query or `Client` session starts names a tool without a specifier, THE runtime SHALL omit that tool from the tool definitions sent to the model.
- **Rationale:** RC-24 (a bare tool name in deny removes the tool from the model's context; a scoped rule leaves it); F-13. The rule applies once every built-in tool is registered, so the init message lists only the tools still offered (C001-REQ-0119); order of the definitions: C001-IF-012 §1. Ratified as built (Q-ratifycode-01, 10-spec questions-log Round 18). The definitions are filtered once (C001-IF-012 §1): a bare deny rule added later, by the reload at turn start (C001-REQ-0834) or by a permission update (C001-REQ-0757), leaves the tool definitions unchanged and denies the tool's calls at step 1 of C001-REQ-0715, which keeps the stable prefix of C001-REQ-0227 byte-identical (critic CR-49).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0717.1

#### C001-AC-0717.1 — Only a bare deny rule removes a tool from the model's tool list
```gherkin
Scenario Outline: C001-TS-0725 — Tool definitions under bare and scoped deny rules
  Given the deny rule "<rule>" is set
  When the application starts the query
  Then the tool definitions of the first model request <presence> a tool named "<tool>"
  And the tools listed by the init message <presence> "<tool>"

  Examples:
    | rule                          | tool      | presence       |
    | WebSearch                     | WebSearch | do not contain |
    | WebFetch(domain:example.com)  | WebFetch  | contain        |
```
```gherkin
Scenario: C001-TS-0726 — The model calls a removed tool anyway
  Given the deny rule "WebSearch" is set
  When the model requests a WebSearch call for "rust async"
  Then the call is denied
  And the recording proxy receives no request
```

### C001-REQ-0718 — Allow rules are not a whitelist
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL keep every available tool that no bare deny rule names in the tool definitions sent to the model, whether or not an allow rule names it.
- **Rationale:** F-12 (`allowedTools` auto-approves and is not a whitelist); tool availability is C001-US-0303.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0718.1

#### C001-AC-0718.1 — An allow rule does not narrow the tool list
```gherkin
Scenario: C001-TS-0727 — Allow rules are no whitelist
  Given the only rule is the allow rule "Bash(make release)"
  When the application starts the query
  Then the tool definitions of the first model request contain Read, Write, Edit, Glob, Grep, Bash, WebFetch and WebSearch
```

### C001-REQ-0719 — The `*` tool name in deny and ask rules
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the tool name of a deny or ask rule is `*`, THE permission engine SHALL match the rule against calls of every tool.
- **Rationale:** F-12 and RC-24 (tool-name globs `*` in deny and ask rules); the `mcp__*` form comes with MCP (RC-37, later).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0719.1

#### C001-AC-0719.1 — The `*` tool name in deny and ask rules matches every tool
```gherkin
Scenario Outline: C001-TS-0728 — Star rules match every tool
  Given the <kind> rule "*" is set
  And a recording permission callback is registered
  When the model requests a Read call on "/work/proj/notes.txt"
  Then <outcome>

  Examples:
    | kind | outcome               |
    | deny | the call is denied    |
    | ask  | the callback is asked |
```

### C001-REQ-0720 — No tool-name glob in allow rules
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the tool-name part of an allow rule, the rule text before its first `(`, contains `*`, THEN THE permission engine SHALL ignore the rule and emit a diagnostics warning instead of reporting a parse error.
- **Rationale:** F-12 and RC-24 (allow globs only after a literal `mcp__<server>__`); MCP tools are later (RC-37), so no allow glob is valid in CHG-001. The check runs on the rule text before the rule grammar of C001-IF-011 §2, so an allow rule `Web*` is ignored with this warning, while a deny or ask rule `Web*` is a parse error (C001-REQ-0725, C001-REQ-0817): `*` alone is the only tool name with a star (C001-REQ-0719). Ratified as built (Q-ratifycode-01, 10-spec questions-log Round 18).
- **Stories:** C001-US-0703
- **Priority:** Should
- **Acceptance:** C001-AC-0720.1

#### C001-AC-0720.1 — A tool-name glob in an allow rule is ignored with a warning
```gherkin
Scenario Outline: C001-TS-0729 — Allow globs approve nothing
  Given the allow rule "<rule>" is set in the programmatic settings
  And a recording permission callback is registered
  When the model requests a WebFetch call on "https://example.com/"
  Then the callback is asked
  And the diagnostics channel holds 1 warning naming the rule "<rule>"

  Examples:
    | rule   |
    | *      |
    | Web*   |
    | Web*(x |
```
The star check runs on the rule text before the grammar, so `Web*(x`, which the grammar would
refuse, is ignored with the warning and fails nothing (C001-IF-011 §2, Q-ratifycode-01).

### C001-REQ-0721 — Edit rules cover every file-writing tool
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL match `Edit(...)` rules against calls of both file-writing tools, Edit and Write.
- **Rationale:** F-12 (`Edit(path)` governs all file-writing tools); RC-10.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0721.1

#### C001-AC-0721.1 — Edit rules match Write calls too
```gherkin
Scenario Outline: C001-TS-0730 — Edit rules govern both file-writing tools
  Given the <kind> rule "Edit(/src/**)" is set
  And a recording permission callback is registered
  When the model requests a <tool> call on "/work/proj/src/new.rs"
  Then <outcome>

  Examples:
    | kind  | tool  | outcome                |
    | allow | Write | the call runs silently |
    | deny  | Write | the call is denied     |
    | deny  | Edit  | the call is denied     |
```

### C001-REQ-0722 — A Read deny rule also blocks writes
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Read deny rule matches the target path of an Edit or Write call, THE permission engine SHALL deny the call.
- **Rationale:** RC-10 (a `Read(...)` deny blocks Edit and Write on that path); RC-13.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0722.1

#### C001-AC-0722.1 — A Read deny rule blocks writes to the same path
```gherkin
Scenario Outline: C001-TS-0731 — Read deny blocks Edit and Write
  Given the permission mode is "acceptEdits"
  And the deny rule "Read(/.env)" is set
  When the model requests a <tool> call on "/work/proj/.env"
  Then the call is denied
  And the file "/work/proj/.env" is unchanged

  Examples:
    | tool  |
    | Write |
    | Edit  |
```

### C001-REQ-0723 — Warn about rules that cannot match
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a rule for Write, Glob or Grep has a path specifier, an allow rule has a `param:value` specifier, or a Bash rule has a specifier that names a redirection (C001-IF-011 §3), THEN THE permission engine SHALL ignore the rule and emit a diagnostics warning.
- **Rationale:** RC-24 (Write, Glob and Grep path rules do not match; use `Edit(...)` and `Read(...)`); RC-10 (parameter-level rules are deny and ask rules). Bash rules that name a redirection (critic CR-83; defect D-019): no matching text holds a redirection (C001-REQ-0728) and a redirection target is checked as a Read or Edit call (C001-REQ-0736), so a rule such as `Bash(curl * > *)` could match only a command whose operators are quoted. Which specifiers name a redirection, and the warning code `permissions.rule_never_matches` of all three cases, are C001-IF-011 §3. Code change in C001-T-134 (C001-IF-011 §11).
- **Stories:** C001-US-0703
- **Priority:** Should
- **Acceptance:** C001-AC-0723.1

#### C001-AC-0723.1 — Rules that cannot match are ignored with a warning
```gherkin
Scenario Outline: C001-TS-0732 — Path rules for Write, Glob and Grep, parameter allow rules and Bash rules that name a redirection
  Given the <kind> rule "<rule>" is set in the programmatic settings
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>
  And the diagnostics channel holds 1 warning naming the rule "<rule>"

  Examples:
    | kind  | rule                | call                                                 | outcome                |
    | allow | Write(/src/**)      | a Write call on "/work/proj/src/new.rs"              | the callback is asked  |
    | deny  | Glob(/secrets/**)   | a Glob call "**/*" on "/work/proj/secrets"           | the call runs silently |
    | ask   | Grep(/src/**)       | a Grep call for "fn" on "/work/proj/src"             | the call runs silently |
    | allow | deploy(env:prod)    | a call of the custom tool "deploy" with env "prod"   | the callback is asked  |
    | deny  | Bash(echo *>*)      | a Bash call 'echo "a>b"'                             | the call runs silently |
    | allow | Bash(make > /tmp/x) | a Bash call "make > /tmp/x"                          | the callback is asked  |
```
Rows 5 and 6: a Bash specifier that, parsed as a command text, carries a redirection is ignored
with the warning `permissions.rule_never_matches` (C001-IF-011 §3 "Bash rules that name a
redirection"; critic CR-83). Row 5: the ignored deny rule would otherwise match the text
`echo "a>b"`, whose `>` is quoted; `echo` is read-only, so the call runs. Row 6: the ignored allow
rule approves neither the subcommand `make` nor the target `/tmp/x`, which lies outside the working
directories. The rules of C001-TS-07515, `Bash((( n > 1 )))` among them, name no redirection and
give no warning.

### C001-REQ-0724 — Parameter-level deny and ask rules
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE a deny or ask rule for a tool other than Bash, Read, Edit and WebFetch has a specifier of the form `param:value`, THE permission engine SHALL match the rule against calls of that tool whose top-level scalar parameter `param` equals `value`.
- **Rationale:** RC-10 (parameter-level deny and ask rules `Tool(param:value)` on top-level scalar parameters); applies to built-in and custom tools (C001-US-0301).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0724.1

#### C001-AC-0724.1 — Parameter-level deny and ask rules match equal top-level scalars only
```gherkin
Scenario Outline: C001-TS-0733 — Parameter rules on a custom tool
  Given the custom tool "deploy" is available with an input parameter "env"
  And the <kind> rule "deploy(env:prod)" is set
  And a recording permission callback is registered
  When the model requests a "deploy" call with input <input>
  Then <outcome>

  Examples:
    | kind | input                     | outcome               |
    | deny | {"env":"prod"}            | the call is denied    |
    | ask  | {"env":"prod"}            | the callback is asked |
    | deny | {"env":"staging"}         | the callback is asked |
    | deny | {"env":"Prod"}            | the callback is asked |
    | deny | {"target":{"env":"prod"}} | the callback is asked |
```

### C001-REQ-0725 — Invalid rules in options fail the query
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF an allow, ask or deny rule given in the query options or the programmatic settings cannot be parsed, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** Constitution Principle 5; invalid options are rejected before the first request (C001-US-0110). Invalid rules in files are skipped (C001-REQ-0817).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0725.1

#### C001-AC-0725.1 — An unparseable rule in the options fails the query
```gherkin
Scenario Outline: C001-TS-0734 — Invalid rule in options or programmatic settings
  Given <source> holds the rule text "<rule>"
  When the application starts the query
  Then the query fails with the typed invalid-rule error naming "<rule>"
  And the mocked model client receives no model request

  Examples:
    | source                                       | rule           |
    | the allowed-tools option                     | Bash(make      |
    | the disallowed-tools option                  | (rm *)         |
    | the programmatic settings "permissions.deny" | Read(//a)(//b) |
    | the disallowed-tools option                  | Bash(echo ( )  |
    | the allowed-tools option                     | Bash(echo ))   |
    | the disallowed-tools option                  | Web*           |
    | the programmatic settings "permissions.ask"  | Web*           |
```
`Bash(echo ( )` leaves a `(` unbalanced and `Bash(echo ))` has text after the `)` that closes the
specifier (C001-IF-011 §2 "Parentheses", Q-ruleparens-01). A deny or ask rule `Web*` reaches the
grammar, where only `*` alone is a tool name; the same text as an allow rule is ignored with a
warning instead (C001-TS-0729; C001-REQ-0720, Q-ratifycode-01).
```gherkin
Scenario: C001-TS-07503 — A specifier with balanced parentheses parses
  Given the disallowed-tools option holds the rule text "Bash(echo (x))"
  And a recording permission callback is registered
  When the model requests a Bash call "echo (x)"
  Then the query started without an error and the mocked model client received the first model request
  And the call is denied
```
The specifier is `echo (x)`. The command does not parse as Bash, so only a deny rule that matches
its whole text decides it (C001-REQ-0729); the call is denied because that rule's specifier is
the whole text.

### C001-REQ-0726 — Bash specifier wildcards
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches the specifier of a Bash rule against the matching text or the unquoted matching text of a subcommand, other than the specifier of an allow rule against a subcommand that only an exact rule approves (one whose leading assignments C001-REQ-0732 keeps, an evaluating construct or an evaluating subcommand, C001-REQ-0727), THE permission engine SHALL treat `*` as matching any sequence of characters including none, with a trailing ` *` or `:*` also matching the subcommand without arguments.
- **Rationale:** RC-25 (`Bash(ls *)` matches bare `ls`; `Bash(ls*)` also matches `lsof`; `:*` is an equivalent trailing wildcard). The two texts are those of C001-IF-011 §4.4, both without redirections; the unquoted matching text serves deny and ask rules only (C001-REQ-0728). Exceptions, each matched by equality with the whole matching text, `*` read as a literal character (C001-IF-011 §2, §3); none adds specifier syntax (the option "New exact-match specifier syntax" of Q-bashassignrule-01 was rejected), and deny and ask rules still match each of these subcommands as patterns (C001-REQ-0728, C001-REQ-0731):
  - **Kept leading assignments** (defect D-013; Q-bashassignrule-01, 10-spec questions-log Round 30, "Exact rule with the assignment"; C001-IF-011 §4.3; C001-T-133): `Bash(*)` and `Bash(FOO=bar *)` do not approve `FOO=bar make`, while `Bash(FOO=bar make)` does (C001-REQ-0732).
  - **Evaluating constructs and evaluating subcommands** (defect D-027; Q-evalallow-01, Round 34, "Exact rule for the construct"; Q-evalwords-01, Round 35, "Exact rule, every evaluating cmd"; C001-IF-011 §4.2; C001-T-134): `Bash(printf *)` does not approve `printf -v PATH %s ./bin`, and `Bash([[ *)` does not approve `[[ 'a[$(id)]' -eq 0 ]]`; examples in C001-IF-011 §4.2.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0726.1

#### C001-AC-0726.1 — Bash wildcards follow the documented semantics, except where an allow rule must equal the matching text
```gherkin
Scenario Outline: C001-TS-0735 — Wildcard matching of Bash specifiers
  Given the allow rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | rule                 | command              | outcome                |
    | Bash(make *)         | make                 | the call runs silently |
    | Bash(make *)         | make release         | the call runs silently |
    | Bash(make *)         | makefile-gen         | the callback is asked  |
    | Bash(make*)          | makefile-gen         | the call runs silently |
    | Bash(npm run:*)      | npm run              | the call runs silently |
    | Bash(npm run:*)      | npm run build        | the call runs silently |
    | Bash(git * main)     | git push origin main | the call runs silently |
    | Bash(git * main)     | git push origin dev  | the callback is asked  |
```
The exceptions, where an allow rule's `*` is a literal character and only equality matches, are
shown by C001-TS-07509 (leading assignments kept, C001-REQ-0732) and C001-TS-07515 (evaluating
constructs and subcommands, C001-IF-011 §4.2; defect D-027).

### C001-REQ-0727 — Every subcommand must be approved
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine decides, at steps 4 and 5 of C001-REQ-0715, a Bash command that can be parsed, THE permission engine SHALL approve the command only when it has at least one subcommand and each of its subcommands, each evaluating construct counted as one (C001-IF-011 §4.2), matches an allow rule or belongs to the read-only command set, where an evaluating construct or an evaluating subcommand matches an allow rule only when the rule's specifier equals its matching text exactly, `*` read as a literal character.
- **Rationale:** RC-25 (compound commands are split on `&&`, `||`, `;`, `|`, `|&`, `&` and newlines; every subcommand must be allowed). The Bash tool uses Git Bash on Windows (Q-winshell-01), so the same Bash-syntax analysis applies on every OS. Parser build-or-reuse is an architecture choice (C001-R-003 §G). A command without a subcommand reaches the ask outcome with no suggestion (C001-IF-011 §4.2, §9; C001-REQ-0749). Redirections only (critic CR-82): for allow rules and the read-only command set, a simple command made of redirections only (no word, no assignment) is no subcommand, so `make && > out.txt` has the one subcommand `make` and `> out.txt` alone has none; its targets are checked by C001-IF-011 §4.6 (C001-IF-011 §4.2, §4.4 "Empty matching text"). Evaluating constructs and subcommands (defect D-027; Q-evalallow-01, 10-spec questions-log Round 34, "Exact rule for the construct"; Q-evalwords-01, Round 35, "Exact rule, every evaluating cmd"): parts of a command that make the shell evaluate text the analysis does not see, such as `[[ 'a[$(id)]' -eq 0 ]]` or `printf -v PATH %s ./bin`, are no longer approved by an unrelated rule (`Bash(ls)`) or a wildcard rule (`Bash(printf *)`); a bare `Bash` allow rule, having no specifier, matches none of them. Which parts count and their matching texts: C001-IF-011 §4.2, §4.4 "Matching text of an evaluating construct"; never read-only: C001-IF-011 §5 items 3 and 4; the exact rule is suggested (C001-REQ-0749). Builtins that take a name (Q-subscripttest-01, Round 37, "Builtins that take a name"; critic CR-79): a word that holds a `[` followed later by a `$` or a backquote makes a subcommand evaluating only when its command name is a builtin that takes a variable name (C001-IF-011 §4.2 "Evaluating subcommands"), so `unset 'a[$(id)]'` needs its exact rule while `Bash(awk *)` still approves `awk '{ n[$1]++ }' f`. The code change is in C001-T-134 (Q-t133split-01; C001-IF-011 §11).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0727.1

#### C001-AC-0727.1 — A compound command is approved only when every subcommand, evaluating constructs and evaluating subcommands included, is
```gherkin
Scenario Outline: C001-TS-0736 — Compound commands with one unapproved subcommand
  Given the allow rule "Bash(make release)" is set
  And a recording permission callback is registered
  When the model requests a Bash call "make release<sep>curl https://example.com/"
  Then the callback is asked
  And no process "curl" is started

  Examples:
    | sep       |
    | " && "    |
    | " \|\| "  |
    | "; "      |
    | " \| "    |
    | " \|& "   |
    | " & "     |
    | newline   |
```
```gherkin
Scenario: C001-TS-0737 — Allowed and read-only subcommands together run silently
  Given the allow rule "Bash(make release)" is set
  When the model requests a Bash call "make release && ls dist"
  Then the call runs silently
```
```gherkin
Scenario Outline: C001-TS-07515 — An evaluating construct or subcommand is approved only by the allow rule equal to its matching text: <rules> on "<command>"
  Given the permission mode is "default" and the allow rules <rules> are set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the diagnostics channel holds no warning "permissions.rule_never_matches"

  Examples:
    | rules                                     | command                                         | outcome                |
    | "Bash(ls)"                                | [[ 'a[$(id)]' -eq 0 ]] && ls                    | the callback is asked  |
    | "Bash(*)"                                 | [[ 'a[$(id)]' -eq 0 ]] && ls                    | the callback is asked  |
    | "Bash([[ *)"                              | [[ 'a[$(id)]' -eq 0 ]] && ls                    | the callback is asked  |
    | "Bash"                                    | [[ 'a[$(id)]' -eq 0 ]] && ls                    | the callback is asked  |
    | "Bash([[ 'a[$(id)]' -eq 0 ]])"            | [[ 'a[$(id)]' -eq 0 ]] && ls                    | the call runs silently |
    | "Bash([[ 'a[$(id)]' -eq 0 ]])"            | [[  'a[$(id)]'   -eq 0 ]] && ls                 | the call runs silently |
    | "Bash((( n > 1 )))", "Bash(make)"         | ((  n > 1 )) \|\| make                          | the call runs silently |
    | "Bash(for ((i = 0; i < 3; i++)))"         | for ((i = 0; i < 3; i++)); do ls; done          | the call runs silently |
    | "Bash(printf *)"                          | printf -v PATH %s ./bin; ls                     | the callback is asked  |
    | "Bash(echo *)"                            | echo ${x:='a[$(id)]'} $((x))                    | the callback is asked  |
    | "Bash(let *)"                             | let n=n+1                                       | the callback is asked  |
    | "Bash(unset *)"                           | unset 'a[$(id)]'                                | the callback is asked  |
    | "Bash(sed *)"                             | sed -n '/[a-z]$/p' notes.txt                    | the call runs silently |
    | "Bash(awk *)"                             | awk '{ n[$1]++ }' f                             | the call runs silently |
    | "Bash(let n=n+1)"                         | let n=n+1                                       | the call runs silently |
    | "Bash(printf *)"                          | printf '%s\\n' a b                              | the call runs silently |
```
Rows 1 to 8: the evaluating constructs of C001-IF-011 §4.2 (item 3 for `[[ … ]]`, items 1 and 2 for
`(( … ))` and the arithmetic `for` header) count as subcommands; their matching text is the
construct as written with each run of unquoted white space reduced to one space (C001-IF-011 §4.4),
compared by equality, so neither `Bash(ls)` nor a wildcard nor a bare `Bash` rule approves `id`
hidden in the subscript. Rows 9 to 12 and 15: the evaluating subcommands of C001-IF-011 §4.2 (an
option of `printf`, an evaluating expansion, `let`, a builtin that takes a variable name with a
value holding `[` then `$`). Rows 13 and 14 are the boundary of item 3: `sed` and `awk` are no
builtins that take a variable name, so a value with `[` then `$` leaves them ordinary subcommands
that a wildcard rule approves (Q-subscripttest-01, Round 37, "Builtins that take a name"; critic
CR-79). Row 16: no item applies. No rule of this outline names a redirection, so none is ignored
(C001-IF-011 §3; critic CR-83). Defect D-027; Q-evalallow-01 (Round 34), Q-evalwords-01 (Round 35).
```gherkin
Scenario Outline: C001-TS-07516 — Accepting the suggestion for "<command>" under the allow rules <rules> approves the same call
  Given the permission mode is "default" and the allow rules <rules> are set
  When the model requests a Bash call "<command>"
  Then the suggestion <suggested> approves the same call

  Examples:
    | rules              | command                                 | suggested                                             |
    | none               | (( n > 1 )) \|\| make                   | "Bash((( n > 1 )))", "Bash(make)"                     |
    | "Bash(ls)"         | [[ 'a[$(id)]' -eq 0 ]] && ls            | "Bash([[ 'a[$(id)]' -eq 0 ]])"                        |
    | "Bash(printf *)"   | printf -v PATH %s ./bin; ls             | "Bash(printf -v PATH %s ./bin)"                       |
    | "Bash(echo *)"     | echo ${x:='a[$(id)]'} $((x))            | "Bash(echo ${x:='a[$(id)]'} $((x)))"                  |
    | "Bash(let *)"      | let n=n+1                               | "Bash(let n=n+1)"                                     |
    | "Bash(unset *)"    | unset 'a[$(id)]'                        | "Bash(unset 'a[$(id)]')"                              |
    | "Bash(declare *)"  | declare -i 'x=1+a[$(id)]'               | "Bash(declare -i 'x=1+a[$(id)]')"                     |
    | none               | case $((n)) in 1) ls;; esac             | "Bash(case $((n)) in)"                                |
    | none               | case x in a\|${y:=b}) ls;; esac         | "Bash(a\|${y:=b})"                                    |
    | none               | cat <<< $((n))                          | "Bash(<<< $((n)))"                                    |
    | none               | coproc NAME { cat; }                    | "Bash(coproc NAME)"                                   |
```
Each construct and evaluating subcommand gets the exact rule of its matching text (C001-IF-011
§4.4 "Matching text of an evaluating construct", §9 "Bash suggestions" item 1); `ls` and `cat`
stay read-only and get no rule. The applied rule approves the same call by equality. Row 7:
`declare` is a builtin that takes a variable name, and the subscript of `a[$(id)]` runs `id`
(C001-IF-011 §4.2 "Evaluating subcommands" item 3; Q-subscripttest-01, Round 37).

### C001-REQ-0728 — Deny and ask rules match any subcommand
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a deny or ask rule is a bare `Bash` or `*` rule, or its specifier matches the matching text or the unquoted matching text of any subcommand of a Bash command, including a subcommand inside a subshell, a loop body or a command substitution, also one in the operand of a parameter or arithmetic expansion, and including an evaluating construct, THE permission engine SHALL apply that rule to the whole command, a command without a subcommand included for a bare rule, where the redirections of a subcommand are left out of both texts and do not shorten the rest of either.
- **Rationale:** RC-25. Each part below is a code change in C001-T-134 (Q-t133split-01; C001-IF-011 §11):
  - **Redirections** (defect D-019; Q-redirmatchtext-01, 10-spec questions-log Round 30): the matching text of C001-IF-011 §4.4 is the one allow rules are matched against too (C001-REQ-0727); a redirection target is checked as a file access instead (C001-REQ-0736). Under the allow rule `Bash(rm *)`, the deny rule `Bash(rm -rf *)` matches `rm -rf build 2>/dev/null`, so the command is denied; a text cut short at the redirection (`rm`) would miss the deny rule and match the allow rule (C001-REQ-0726).
  - **Where subcommands are found** (defect D-024; Q-analysisgaps-01, Round 34, "Defects, fix with D-023"): every place where the shell expands a substitution, also the operand of `${x:-$(cmd)}`, an arithmetic expansion, the header of an arithmetic `for` and the patterns of a `case` (C001-IF-011 §4.2), so `Bash(rm -rf *)` denies `echo ${x:-$(rm -rf build)}`. An evaluating construct counts as a subcommand (defect D-027; Q-evalallow-01, Round 34; C001-REQ-0727).
  - **Unquoted matching text** (defect D-036; Q-denyrewrite-01, Round 35, "Close the cheap forms"; C001-IF-011 §4.4 "Texts for deny and ask rules"): deny and ask rules see through quoting and escapes and through a leading `exec` or `env` (C001-REQ-0730), so `Bash(rm -rf *)` denies `"rm" -rf build` and `env rm -rf build`; the matching text keeps them, so `Bash(env *)` still matches. A command written another way (`/bin/rm`, `$RM`, `eval`, `sh -c`) is not seen (RK-6; C001-IF-011 §4.4 "Commands written another way").
  - **Bare rules** (defect D-030; Q-bashgapsfix-01, Round 35, item 3): a bare `Bash` or `*` deny or ask rule matches every Bash call, also a command without a subcommand and one whose subcommands are assignments or redirections only, and a specifier such as `Bash(*)` matches the empty text of a subcommand of assignments or redirections only (critic CR-82; C001-IF-011 §2, §4.4 "Empty matching text"). An unparseable command is C001-REQ-0729.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0728.1

#### C001-AC-0728.1 — A deny or ask rule matching any nested subcommand, wherever the shell expands it, or a command with no matching text, applies to the whole command
```gherkin
Scenario Outline: C001-TS-0738 — Deny rule hidden in nested constructs
  Given the permission mode is "acceptEdits"
  And the deny rule "Bash(rm *)" is set
  And the allow rule "Bash(echo *)" is set
  When the model requests a Bash call "<command>"
  Then the call is denied
  And the directory "/work/proj/build" still exists

  Examples:
    | command                                   |
    | echo ok; rm -rf build                     |
    | (cd /work/proj && rm -rf build)           |
    | echo $(rm -rf build)                      |
    | echo `rm -rf build`                       |
    | for d in build; do rm -rf $d; done        |
```
```gherkin
Scenario Outline: C001-TS-07508 — A redirection does not hide a subcommand from a deny rule: "<command>"
  Given the allow rule "Bash(rm *)" and the deny rule "Bash(rm -rf *)" are set
  And the directory "/work/proj/build" exists
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then the call is denied
  And the directory "/work/proj/build" still exists

  Examples:
    | command                        |
    | rm -rf build 2>/dev/null       |
    | rm 2>/dev/null -rf build       |
    | 2>/dev/null rm -rf build       |
    | rm -rf build >/dev/null 2>&1   |
    | echo hi >&$(rm -rf build)      |
```
Rows 1 to 4: each command has the matching text `rm -rf build`: redirections are no words, wherever
they stand (C001-IF-011 §4.4; defect D-019, Q-redirmatchtext-01). A text cut short at the
redirection (`rm`) would miss the deny rule and match the allow rule. `/dev/null` and `2>&1` are no
file accesses (C001-IF-011 §4.6), so only the deny rule decides. Row 5: the command substitution in
the WORD of `>&` is a subcommand of its own, and the WORD, not being literal, cannot be resolved
(C001-IF-011 §4.6 "`>&WORD` and duplications"; defect D-037; critic CR-76); the deny decides first.
```gherkin
Scenario Outline: C001-TS-07517 — A substitution inside an expansion, an arithmetic header or a case is a subcommand for deny rules: "<command>"
  Given the deny rule "Bash(rm -rf *)" and the allow rule "Bash(echo *)" are set
  And the directory "/work/proj/build" exists
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then the call is denied
  And the directory "/work/proj/build" still exists

  Examples:
    | command                                                     |
    | echo ${x:-$(rm -rf build)}                                  |
    | echo ${x:+`rm -rf build`}                                   |
    | echo $(( $(rm -rf build) + 1 ))                             |
    | (( $(rm -rf build) + 1 ))                                   |
    | for ((i = $(rm -rf build); i < 1; i++)); do echo; done      |
    | for ((i = 0; i < $(rm -rf build); i++)); do echo; done      |
    | case x in $(rm -rf build)) echo;; esac                      |
    | case $(rm -rf build) in x) echo;; esac                      |
    | [[ -n ${x:-$(rm -rf build)} ]] && echo                      |
    | cat <<< ${x:-$(rm -rf build)}                               |
```
Each row places the substitution in one of the places of C001-IF-011 §4.2 where the shell expands
it: the operand of a parameter expansion, an arithmetic expansion, an arithmetic command, the
initializer and condition of an arithmetic `for`, a `case` pattern and subject, an operand of
`[[ … ]]` and a here-string (defect D-024; Q-analysisgaps-01, Round 34).
```gherkin
Scenario Outline: C001-TS-07518 — A substitution hidden in "<command>" needs its own approval under the allow rule "Bash(echo *)"
  Given the permission mode is "default" and the allow rule "Bash(echo *)" is set
  And the directory "/work/proj/build" exists
  When the model requests a Bash call "<command>"
  Then the suggestion <suggested> approves the same call

  Examples:
    | command                                       | suggested                                                  |
    | echo ${x:-$(rm -rf build)}                    | "Bash(rm -rf build)"                                       |
    | for ((i = $(make); i < 1; i++)); do ls; done  | "Bash(for ((i = $(make); i < 1; i++)))", "Bash(make)"      |
    | case x in $(make)) ls;; esac                  | "Bash(make)"                                               |
```
`${x:-…}` with a command substitution is a plain form (C001-IF-011 §5 item 1), so `echo` stays
approved by `Bash(echo *)`, while `rm -rf build` is a subcommand of its own. Row 2: the arithmetic
`for` header is an evaluating construct found before the `make` of its initializer (C001-IF-011
§4.2, order of the command text). Row 3: a `case` pattern with a command substitution holds no
evaluating expansion, so only `make` needs a rule. The substituted command of every row is outside
the read-only set of C001-IF-011 §5. A read-only command there, such as `id`, would be approved at
step 5 without a rule, and no suggestion would name it (§9 item 1; defect D-041;
Q-ts07518rows-01, Round 39). `ls` is read-only and gets no rule.
```gherkin
Scenario Outline: C001-TS-07519 — A <kind> rule "<rule>" in mode <mode> applies to "<command>", which has no matching text
  Given the bypass opt-in is given and the permission mode is "<mode>"
  And the <kind> rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | mode              | kind | rule        | command     | outcome                                                       |
    | default           | deny | Bash        | FOO=bar     | the call is denied                                            |
    | default           | deny | Bash(*)     | FOO=bar     | the call is denied                                            |
    | default           | deny | *           | PATH=./bin  | the call is denied                                            |
    | bypassPermissions | deny | Bash        | FOO=bar     | the call is denied                                            |
    | bypassPermissions | deny | Bash        | [[ -n x ]]  | the call is denied                                            |
    | default           | ask  | Bash        | FOO=bar     | the callback is asked, with the decision reason ask rule "Bash" |
    | default           | deny | Bash(FOO=*) | FOO=bar     | the callback is asked                                         |
```
A subcommand of assignments only has the empty matching text for deny and ask rules; a bare
`Bash` or `*` rule matches every Bash call, also one without a subcommand (row 5), and `Bash(*)`
matches the empty text. Row 7: `FOO=*` does not match the empty text, and `FOO=bar` keeps its
assignment for allow rules, so it is not read-only (C001-IF-011 §2, §4.4 "Empty matching text";
defect D-030; Q-bashgapsfix-01, Round 35).

### C001-REQ-0729 — Unparseable commands need approval
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Bash command cannot be parsed or nests deeper than the nesting bound of C001-IF-011 §4.1, THEN THE permission engine SHALL send the command to the ask outcome unless a deny rule matches the whole command text or the permission mode is `bypassPermissions`.
- **Rationale:** RC-25 (an unparseable command, for example a trailing `&&`, is not split and prompts). Bypass (Q-bypassunresolved-01, 10-spec questions-log Round 38, "Bypass approves them, as built"; critic CR-77): in `bypassPermissions` such a command is approved by C001-REQ-0706 when no deny or ask rule matches it, which keeps unattended bypass runs usable; rules are matched only against its whole text, so a part of it that a deny rule names can run with no prompt, as a command in `sh -c` can (RK-6). No code change for this mode: it is the built behaviour. Nesting bound (defect D-031, suspected, not yet confirmed by a test; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 4): a deeply nested command could overflow the stack of the analysis and abort the process, which no panic handler catches, against C001-NFR-009; above the bound the command counts as unparseable without being parsed. The bound, the kinds of nesting counted and how they are counted are C001-IF-011 §4.1. The code change, test first, is in C001-T-134 (Q-t133split-01; C001-IF-011 §11).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0729.1

#### C001-AC-0729.1 — An unparseable or over-nested command goes to the ask outcome, in every mode but bypassPermissions, unless a whole-text deny matches, and never crashes the process
```gherkin
Scenario Outline: C001-TS-0739 — Unparseable commands
  Given the allow rule "Bash(make release)" is set
  And the deny rule "Bash(rm *)" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | command                 | outcome               |
    | make release &&         | the callback is asked |
    | echo "x; rm -rf ~       | the callback is asked |
    | rm -rf build &&         | the call is denied    |
```
```gherkin
Scenario Outline: C001-TS-07520 — "<inner>" nested <levels> levels deep in <kind> under <rules>
  Given an open Client with the permission mode "default" and the rules <rules>
  And the directory "/work/proj/build" exists
  And a recording permission callback is registered
  When the model requests a Bash call whose command is "<inner>" nested in <kind>, <levels> levels in all
  Then <outcome>
  And the host process is still running, and the next turn of the same Client completes with a result message

  Examples:
    | kind                                                   | levels | inner         | rules                         | outcome                           |
    | subshells "( … )"                                      | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | groups "{ …; }"                                        | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | "if true; then …; fi"                                  | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | "while false; do …; done"                              | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | function bodies "f() { …; }"                           | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | "echo $( ( … ) )"                                      | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | "[[ ( … ) ]] && echo hi", innermost "-n x"             | 10000  | -n x          | none                          | the call asks with no suggestion  |
    | "( case x in a) …;; esac )"                            | 10000  | echo hi       | none                          | the call asks with no suggestion  |
    | subshells "( … )"                                      | 10000  | rm -rf build  | deny "Bash(*rm -rf build*)"   | the call is denied                |
    | subshells "( … )"                                      | 64     | echo hi       | none                          | the call runs silently            |
    | subshells "( … )"                                      | 65     | echo hi       | none                          | the call asks with no suggestion  |
    | groups "{ …; }"                                        | 64     | echo hi       | none                          | the call runs silently            |
    | groups "{ …; }"                                        | 65     | echo hi       | none                          | the call asks with no suggestion  |
    | "if true; then …; fi"                                  | 64     | echo hi       | none                          | the call runs silently            |
    | "if true; then …; fi"                                  | 65     | echo hi       | none                          | the call asks with no suggestion  |
    | 40 subshells "( … )" around "echo $( … )", whose body is 40 subshells "( … )"      | 81 | echo hi | none | the call asks with no suggestion  |
    | 40 subshells "( … )" around 'echo "$( … )"', whose body is 40 subshells "( … )"    | 81 | echo hi | none | the call asks with no suggestion  |
    | 8 nested "case x in a) …;; esac", each case counting 8 levels                      | 64 | echo hi | none | the call runs silently            |
    | 9 nested "case x in a) …;; esac", each case counting 8 levels                      | 72 | echo hi | none | the call asks with no suggestion  |
```
A command that nests more than 64 levels is unparseable without being parsed (C001-IF-011 §4.1
"Nesting bound"; C001-NFR-009), so in mode `default` it reaches the ask outcome with no suggestion,
unless a deny rule matches its whole text (row 9); mode `bypassPermissions` is C001-TS-0711 row 5
and C001-TS-0712 row 4. Row 8 interleaves `case` patterns, whose `)` closes no level; each pair
`( case … )` counts 9 levels (one for the subshell, 8 for the `case`). Rows 18 and 19: each `case` command counts 8 levels, so 8 nested `case` commands,
64 levels, parse and 9, 72 levels, are unparseable; the rows use no subshell, which would add one
level per `case`, and they are the deepest `case` nesting that reaches the parser (C001-IF-011
§4.1 "Nesting bound"; defect D-040; Q-casenesting-01, Round 39). The `build`
directory still exists after row 9. Rows 10 to 15: a subshell, a group and an `if` command each
count exactly one level (C001-IF-011 §4.1 "Exact kinds"; critic CR-81). Rows 16 and 17 spread the
levels over two texts: 40 subshells, the substitution body, which counts one level and starts at
level 40, and the 40 subshells inside it, 81 levels in all (C001-IF-011 §4.1 "Counted over the
whole analysis"; critic CR-80); in row 17 the double quotes add no level. Rows 16 and 17 run in a
debug build, with a 2 MiB stack on the thread that runs the analysis.

Test-first note for C001-T-134 (defect D-031, suspected; Q-bashgapsfix-01, Round 35; not a
scenario): before the fix, the task runs the analysis of a command 10 000 levels deep for each kind
of the table on a 2 MiB stack in debug and release builds, then adds a test at the bound for each
kind on the same stack (C001-IF-011 §4.1 code note). When the task lowers the bound as
C001-IF-011 §4.1 allows (not below 16), rows 10 to 15 use the new bound and the bound plus one, and
rows 16 and 17 keep each text's own subshells below the new bound and the levels in all above it,
and rows 18 and 19 use the largest number of nested `case` commands whose 8 levels each fit the new
bound, and one more.

### C001-REQ-0730 — Strip fixed wrappers before matching
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches Bash rules against a subcommand, THE permission engine SHALL first remove, repeatedly, the leading wrapper commands `timeout`, `time`, `nice`, `nohup`, `stdbuf`, `command`, `builtin` and `noglob` with their options in every spelling that the wrapper accepts and their arguments, a bare `xargs`, and, from the unquoted matching text only, a leading `exec` or `env` that a command name follows, with its options and, for `env`, its `NAME=value` operands, where a word that starts with `-` and is no listed option of its wrapper, such as `env -S`, ends the removal and keeps that wrapper.
- **Rationale:** RC-25 (fixed wrapper list; `npx`, `docker exec`, `direnv exec`, `sudo` and similar wrappers are not stripped). The options of each wrapper are C001-IF-011 §4.3 item 2 and, for `exec` and `env`, §4.4 "Texts for deny and ask rules".
  - **Spellings** (defect D-029; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 2; C001-IF-011 §4.3 "Spellings of wrapper options"): attached values, grouped one-letter options and long options with the value in the next word, so that the deny rule `Bash(rm -rf *)` matches `nice -n5 rm -rf build`. Code change in C001-T-135.
  - **`xargs`** (defect D-026; Q-readonlypaths-01, Round 34): the subcommand keeps its matching text without `xargs` for every rule kind, but its further arguments come from standard input, so it is never read-only (C001-REQ-0734; C001-IF-011 §4.3 "`xargs`"). Code change in C001-T-135.
  - **`exec` and `env`** (defect D-036; Q-denyrewrite-01, Round 35, "Close the cheap forms"): removed only from the unquoted matching text that deny and ask rules also match (C001-REQ-0728), so `Bash(rm -rf *)` denies `env -i PATH=/bin rm -rf build`, while the matching text keeps them for every rule kind and allow rules and the read-only command set never strip them. `env -S` and `env --split-string` read the command from a string, as `sh -c` does, which no text sees (RK-6). Code change in C001-T-134 (C001-IF-011 §11).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0730.1

#### C001-AC-0730.1 — Only the fixed wrapper list is stripped before matching, in every option spelling; deny and ask rules also see through quotes, `exec` and `env`
```gherkin
Scenario Outline: C001-TS-0740 — Wrapper commands
  Given the allow rule "Bash(make release)" is set
  And the deny rule "Bash(rm *)" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | command                                 | outcome                |
    | timeout 30 make release                 | the call runs silently |
    | nice -n 10 make release                 | the call runs silently |
    | nohup make release                      | the call runs silently |
    | stdbuf -oL make release                 | the call runs silently |
    | command make release                    | the call runs silently |
    | time make release                       | the call runs silently |
    | timeout 5 rm -rf build                  | the call is denied     |
    | find build -name "*.o" \| xargs rm      | the call is denied     |
    | npx make release                        | the callback is asked  |
    | docker exec app make release            | the callback is asked  |
    | direnv exec . make release              | the callback is asked  |
```
```gherkin
Scenario Outline: C001-TS-07521 — A wrapper option in another spelling does not hide a denied command: "<command>"
  Given the deny rule "Bash(rm -rf *)" is set
  And the directory "/work/proj/build" exists
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the directory "/work/proj/build" still exists

  Examples:
    | command                                 | outcome                |
    | nice -n5 rm -rf build                   | the call is denied     |
    | nice --adjustment 5 rm -rf build        | the call is denied     |
    | timeout -k5 5 rm -rf build              | the call is denied     |
    | timeout -sKILL 5 rm -rf build           | the call is denied     |
    | timeout --signal KILL 5 rm -rf build    | the call is denied     |
    | timeout -vk 5 5 rm -rf build            | the call is denied     |
    | stdbuf -o L rm -rf build                | the call is denied     |
    | timeout -z 5 rm -rf build               | the callback is asked  |
```
Values attached to a short option, long options with the value in the next word and grouped
one-letter options are recognised (C001-IF-011 §4.3 "Spellings of wrapper options"; defect D-029;
Q-bashgapsfix-01, Round 35). Row 8: `-z` is no option of `timeout`, so the stripping ends and the
wrapper is kept; the command matches no rule and is not read-only.
```gherkin
Scenario Outline: C001-TS-07522 — A <kind> rule "Bash(rm -rf *)" sees through quotes, escapes, exec and env: <command>
  Given the <kind> rule "Bash(rm -rf *)" is set
  And the directory "/work/proj/build" exists
  And a recording permission callback is registered
  When the model requests a Bash call whose command is <command>
  Then <outcome>
  And the directory "/work/proj/build" still exists

  Examples:
    | kind | command                          | outcome                                                                                  |
    | deny | "rm" -rf build                   | the call is denied                                                                       |
    | deny | 'rm' -rf build                   | the call is denied                                                                       |
    | deny | r\\m -rf build                   | the call is denied                                                                       |
    | deny | $'\\x72m' -rf build              | the call is denied                                                                       |
    | deny | exec rm -rf build                | the call is denied                                                                       |
    | deny | exec -a x rm -rf build           | the call is denied                                                                       |
    | deny | env rm -rf build                 | the call is denied                                                                       |
    | deny | env -i PATH=/bin rm -rf build    | the call is denied                                                                       |
    | deny | env -- rm -rf build              | the call is denied                                                                       |
    | deny | "timeout" 5 rm -rf build         | the call is denied                                                                       |
    | deny | env nice rm -rf build            | the call is denied                                                                       |
    | ask  | exec rm -rf build                | the call asks with no suggestion, and the decision reason is ask rule "Bash(rm -rf *)"   |
    | deny | echo "rm -rf build"              | the call runs silently                                                                   |
    | deny | env -S 'rm -rf build'            | the callback is asked                                                                    |
```
Deny and ask rules match the matching text and the unquoted matching text, in which quotes and
escapes are removed and `exec` and `env` with their listed options are stripped (C001-IF-011 §4.4
"Texts for deny and ask rules"; defect D-036; Q-denyrewrite-01, Round 35). Row 13: the unquoted
text `echo rm -rf build` does not start with `rm`. Row 14: `-S` ends the stripping, so `env` is
kept; such commands are written another way (RK-6, C001-IF-011 §4.4 "Commands written another
way").
```gherkin
Scenario Outline: C001-TS-07523 — A <kind> rule "<rule>" is matched on the text as written: <command>
  Given the <kind> rule "<rule>" is set
  And the file "/work/proj/x" exists
  And a recording permission callback is registered
  When the model requests a Bash call whose command is <command>
  Then <outcome>

  Examples:
    | kind  | rule                          | command                 | outcome                |
    | allow | Bash(rm *)                    | rm x                    | the call runs silently |
    | allow | Bash(rm *)                    | exec rm x               | the callback is asked  |
    | allow | Bash(rm *)                    | env rm x                | the callback is asked  |
    | allow | Bash(rm *)                    | "rm" x                  | the callback is asked  |
    | deny  | Bash(env *)                   | env FOO=1 make          | the call is denied     |
    | deny  | Bash(exec *)                  | exec rm x               | the call is denied     |
    | deny  | Bash(git commit -m "wip"*)    | git commit -m "wip"     | the call is denied     |
```
Allow rules use the matching text as written only, so stripping `exec` and `env` never widens an
allow rule; a deny rule that names `env`, `exec` or quotes still matches through the first text
(C001-IF-011 §4.4, C001-REQ-0730; defect D-036).

### C001-REQ-0731 — Ignore leading assignments for deny and ask rules
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches deny and ask rules against a subcommand, THE permission engine SHALL ignore every leading variable assignment of the subcommand.
- **Rationale:** RC-25 (any assignment is stripped for deny and ask rules).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0731.1

#### C001-AC-0731.1 — Leading assignments do not hide a subcommand from deny and ask rules
```gherkin
Scenario Outline: C001-TS-0741 — Assignments before a denied or asked command
  Given the deny rule "Bash(rm *)" and the ask rule "Bash(git push *)" are set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | command                          | outcome               |
    | FOO=1 rm -rf build               | the call is denied    |
    | A=1 B="x y" rm -rf build         | the call is denied    |
    | GIT_TRACE=1 git push origin main | the callback is asked |
```

### C001-REQ-0732 — Only safe leading assignments for allow matching
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches allow rules or the read-only command set against a subcommand that starts with variable assignments, THE permission engine SHALL ignore only assignments of a literal value to variables of the documented safe-variable list, when a command name follows them and every leading assignment of the subcommand is such an assignment, so that any other subcommand that starts with assignments is not read-only and matches only an allow rule whose specifier equals its whole matching text, its leading assignments included, with `*` read as a literal character.
- **Rationale:** RC-25 (known-safe leading assignments are stripped for allow rules). The safe-variable list is C001-IF-011 §4.5; it contains neither `PATH`, `IFS` nor a variable that selects libraries for the dynamic loader (RC-25 names writes to `PATH` and `IFS` as exceptions). Literal values and a following command name (critic CR-89; C001-IF-011 §4.3 item 1): `LANG=$X make`, `LANG=C` alone and `LANG=C FOO=bar make` keep all their assignments, so only `Bash(LANG=$X make)`, `Bash(LANG=C)` and `Bash(LANG=C FOO=bar make)` approve them, while `LANG=C make` is matched as `make`. Exact rule (defect D-013; Q-bashassignrule-01, 10-spec questions-log Round 30, "Exact rule with the assignment"): the user can approve such a subcommand by its exact text, as the suggestion of C001-REQ-0749 does with `Bash(FOO=bar make)` for `FOO=bar make`, while a wildcard rule such as `Bash(*)` or `Bash(make *)` and a bare `Bash` rule still never approve a `PATH=`, `LD_PRELOAD=` or other unlisted assignment in front of a command. The whole matching text, which leaves out the subcommand's redirections (C001-REQ-0728), and the literal reading of `*` are C001-IF-011 §4.3 and §4.4. Deny and ask rules still ignore every leading assignment (C001-REQ-0731).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0732.1

#### C001-AC-0732.1 — Only safe-list assignments are stripped for allow and read-only matching
```gherkin
Scenario: C001-TS-0742 — A safe-list assignment keeps the allow rule matching
  Given the allow rule "Bash(make release)" is set
  And "V" is a variable of the documented safe-variable list
  When the model requests a Bash call "V=1 make release"
  Then the call runs silently
```
```gherkin
Scenario Outline: C001-TS-0743 — Other assignments defeat pattern allow rules and the read-only set
  Given the allow rule "Bash(make release)" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then the callback is asked

  Examples:
    | command                               |
    | PATH=/tmp/evil:$PATH make release     |
    | IFS=/ make release                    |
    | LD_PRELOAD=/tmp/x.so ls               |
    | DYLD_INSERT_LIBRARIES=/tmp/x.dylib ls |
    | NOT_ON_LIST=1 make release            |
    | LANG=$X make release                  |
    | LANG=C NOT_ON_LIST=1 make release     |
```
No row's whole text equals `make release`, so the exact match of C001-TS-07509 approves none of
them. Rows 6 and 7 name `LANG`, which is on the safe-variable list: in row 6 its value `$X` is no
literal value, and in row 7 another leading assignment is not on the list, so both subcommands keep
every leading assignment (C001-REQ-0732; C001-IF-011 §4.3 item 1, §4.5; critic CR-93).
```gherkin
Scenario Outline: C001-TS-07509 — A subcommand that keeps its leading assignment matches only the allow rule equal to its whole text: <rule> on "<command>"
  Given the allow rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | rule                 | command                           | outcome                |
    | Bash(FOO=bar make)   | FOO=bar make                      | the call runs silently |
    | Bash(FOO=bar make)   | FOO=bar   make                    | the call runs silently |
    | Bash(FOO=bar make)   | FOO=bar make release              | the callback is asked  |
    | Bash(make)           | FOO=bar make                      | the callback is asked  |
    | Bash(*)              | FOO=bar make                      | the callback is asked  |
    | Bash(make *)         | FOO=bar make                      | the callback is asked  |
    | Bash(make:*)         | FOO=bar make                      | the callback is asked  |
    | Bash(FOO=bar *)      | FOO=bar make                      | the callback is asked  |
    | Bash                 | FOO=bar make                      | the callback is asked  |
    | Bash(FOO=bar make *) | FOO=bar make x                    | the callback is asked  |
    | Bash(FOO=bar make *) | FOO=bar make *                    | the call runs silently |
    | Bash(*)              | PATH=/tmp/evil:$PATH make release | the callback is asked  |
    | Bash                 | LD_PRELOAD=/tmp/x.so ls           | the callback is asked  |
    | Bash(LANG=C)         | LANG=C                            | the call runs silently |
    | Bash(*)              | LANG=C                            | the callback is asked  |
```
`FOO` is not on the safe-variable list, so the subcommand keeps its assignment and its matching
text for allow rules is its whole text, compared with the specifier by equality, every character
as written and `*` read as itself (C001-IF-011 §4.3, §4.4; Q-bashassignrule-01, defect D-013).
Row 2: a run of unquoted white space counts as one space. Rows 10 and 11: `Bash(FOO=bar make *)`
is no pattern for such a subcommand; it equals only the text `FOO=bar make *`. Rows 12 and 13:
no wildcard or bare `Bash` rule approves a `PATH=` or `LD_PRELOAD=` prefix (C001-REQ-0732).
Rows 14 and 15: a subcommand of assignments only keeps them, also an assignment of a literal value
to a safe-list name such as `LANG`, and is not read-only, so only the rule equal to its whole text
approves it (C001-IF-011 §4.3 item 1; critic CR-93).
```gherkin
Scenario Outline: C001-TS-07510 — An exact allow rule with the assignment does not lift a <kind> rule that matches the command
  Given the allow rule "Bash(FOO=bar make)" and the <kind> rule "Bash(make)" are set
  And a recording permission callback is registered
  When the model requests a Bash call "FOO=bar make"
  Then <outcome>

  Examples:
    | kind | outcome                                                                 |
    | deny | the call is denied                                                      |
    | ask  | the callback is asked, with the decision reason ask rule "Bash(make)"   |
```
Deny and ask rules match the text with every leading assignment removed, `make`, and decide at
steps 1 and 2 of C001-REQ-0715, before the allow rules (C001-REQ-0731, C001-IF-011 §4.3).

### C001-REQ-0733 — Built-in read-only commands run without a prompt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN every subcommand of a Bash command belongs to the read-only command set, no deny or ask rule matches the command, and the shell can evaluate no word of the command as a variable name or an arithmetic expression (C001-IF-011 §5 "Words the shell evaluates"), THE permission engine SHALL approve the command.
- **Rationale:** RC-25: a built-in, non-configurable read-only set (`ls`, `cat`, `echo`, `pwd`, `head`, `tail`, `grep`, `find`, `wc`, `which`, `diff`, `stat`, `du`, `cd`, read-only `git` subcommands). The exact list is C001-IF-011 §5; exclusions in C001-REQ-0734 and C001-REQ-0735. Words the shell evaluates (defect D-023; Q-readonlyeval-01, 10-spec questions-log Round 33): bash, and zsh where it is the session's shell, run the command substitutions of an array subscript even in a quoted word (`[ -v 'a[$(cmd)]' ]`, `[[ 'a[$(cmd)]' -eq 0 ]]`) and assign a variable through `printf -v`, so a command whose subcommands are all in the set could still run a command or change `PATH` with no prompt. The approval is decided before the command runs, hence "can evaluate": which words and constructs count, number words excepted, is C001-IF-011 §5 "Words the shell evaluates". The code change is in C001-T-134 (Q-t133split-01).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0733.1

#### C001-AC-0733.1 — Commands made only of read-only subcommands, with no word the shell evaluates, run without a prompt
```gherkin
Scenario Outline: C001-TS-0744 — Built-in read-only commands
  Given the rules are <rules>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | command                       | rules             | outcome                |
    | ls -la                        | none              | the call runs silently |
    | cat README.md                 | none              | the call runs silently |
    | git status                    | none              | the call runs silently |
    | pwd && ls src \| wc -l        | none              | the call runs silently |
    | cat README.md                 | ask "Bash(cat *)" | the callback is asked  |
```
```gherkin
Scenario Outline: C001-TS-07524 — A command in which the shell can evaluate a word is not read-only: "<command>"
  Given the permission mode is "default" and no permission rule is set
  When the model requests a Bash call "<command>"
  Then the suggestion <suggested> approves the same call

  Examples:
    | command                                             | suggested                                               |
    | printf -v PATH %s ./bin; ls                         | "Bash(printf -v PATH %s ./bin)"                         |
    | builtin printf -v X y                               | "Bash(printf -v X y)"                                   |
    | printf '%d\\n' 'a[$(id)]'                           | "Bash(printf '%d\\n' 'a[$(id)]')"                       |
    | printf 'x%n' PATH                                   | "Bash(printf 'x%n' PATH)"                               |
    | printf '%s: %d\\n' a 3                              | "Bash(printf '%s: %d\\n' a 3)"                          |
    | [ -v 'a[$(id)]' ] && ls                             | "Bash([ -v 'a[$(id)]' ])"                               |
    | [ x -eq 0 ] && ls                                   | "Bash([ x -eq 0 ])"                                     |
    | ls {PATH}>/dev/null; cat a.txt                      | "Bash(ls {PATH})"                                       |
    | echo $((v))                                         | "Bash(echo $((v)))"                                     |
    | read x                                              | "Bash(read x)"                                          |
    | [[ 'a[$(id)]' -eq 0 ]] && ls                        | "Bash([[ 'a[$(id)]' -eq 0 ]])"                          |
    | [[ -v 'a[$(id)]' ]] && ls                           | "Bash([[ -v 'a[$(id)]' ]])"                             |
    | for v in 'a[$(id)]'; do [[ v -eq 0 ]]; done; ls     | "Bash(for v in 'a[$(id)]')", "Bash([[ v -eq 0 ]])"      |
    | (( 1 + 1 )) && ls                                   | "Bash((( 1 + 1 )))"                                     |
    | for ((i = 0; i < 1; i++)); do ls; done              | "Bash(for ((i = 0; i < 1; i++)))"                       |
```
Rows 1 to 8 are the subcommands that evaluate a word (C001-IF-011 §5 "Words the shell evaluates",
item 2; row 2 after the `builtin` wrapper, row 8 a named file descriptor that assigns `PATH`);
row 9 a word with an evaluating expansion; row 10 a builtin kept out of the set (item 5); rows 11
to 15 evaluating constructs (item 3). `ls`, `cat a.txt` and the body `ls` stay read-only and get
no rule (defect D-023; Q-readonlyeval-01, Round 33).

Test-first note for C001-T-134 (defect D-023, suspected; not a scenario): before the
fix, the task confirms the defect with tests that run forms of items 2 and 3 in the real shell
(bash on Linux, Git Bash on Windows, zsh where the runner has it) with a command substitution that
creates a marker file (C001-IF-011 §5 code note, step 1).
```gherkin
Scenario Outline: C001-TS-07525 — Words the shell does not evaluate keep the command read-only: "<command>"
  Given the permission mode is "default" and no permission rule is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then the call runs silently

  Examples:
    | command                                            |
    | printf '%s\\n' a b                                 |
    | printf '%d\\n' 42                                  |
    | test 3 -eq 3 && ls                                 |
    | [[ -f Cargo.toml ]] && cat Cargo.toml              |
    | [[ -n $(git status --porcelain) ]] && echo dirty   |
    | grep 'a[$x]' notes.txt                             |
```
Number words, a file test and a command substitution evaluate no word (C001-IF-011 §5 item 1);
`grep` evaluates no word of its own, so a value with `[` then `$` does not keep it out of the set
(C001-IF-011 §4.2 "Evaluating subcommands", read-only judgement).
```gherkin
Scenario Outline: C001-TS-07526 — A here-document whose body line is "<line>" <result>
  Given the permission mode is "default" and no permission rule is set
  And a recording permission callback is registered
  When the model requests a Bash call whose command is the three lines
    """
    cat <<EOF
    <line>
    EOF
    """
  Then <outcome>

  Examples:
    | line     | result             | outcome                                                                                                                                  |
    | $((v))   | is not read-only   | the suggestion with the single rule whose text is "Bash(<<EOF", a line feed, "$((v))", a line feed and ")" approves the same call       |
    | $HOME/x  | stays read-only    | the call runs silently                                                                                                                   |
```
An arithmetic expansion in the body of a here-document with an unquoted delimiter makes it an
evaluating construct (C001-IF-011 §4.2 item 6, §4.4); `$HOME` is a plain expansion (§5 item 1).

### C001-REQ-0734 — Exclusions from the read-only command set
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL exclude from the read-only command set every subcommand that has an option, in any spelling that its command accepts, that writes files, runs another command, assigns a shell variable, names a list of further files or follows symbolic links below a directory operand; a path operand, the implicit operand `.` and a file-test operand included, or the value of an option that names a file, that lies outside the working directories against at least one directory the shell can be in when the subcommand runs, or whose file cannot be determined before the command runs; arguments that a bare `xargs` supplies; an assignment to `PATH` or `IFS`; a UNC path on Windows, whether written as such or given by a leading `~`; or a length above 10 000 characters; and every `git` subcommand for which the repository check of C001-IF-011 §5 fails.
- **Rationale:** RC-25 exceptions (write-capable flags such as `find -delete` or `find -exec`, writes to `PATH` or `IFS`, UNC paths on Windows, commands over 10 000 characters). Path operands follow RC-26 (no approval needed only inside the working directories); a relative path operand is taken against each directory the shell can be in, starting from the directory in which the Bash tool starts the command (C001-IF-012 §9 "Directory carry-over"; C001-IF-011 §5 "Directory changes", §8 first bullet), and the file of a leading `~` and of a Git Bash path without a drive is that of C001-REQ-0773 and C001-REQ-0774 (critic CR-78). The options, operands and exclusions per command are the C001-IF-011 §5 table and its notes.
  - **Option spellings and added exclusions** (defect D-029; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 2; C001-IF-011 §5 "Spellings of options"): `sort -uo .git/hooks/pre-commit in.txt` and `git grep --open='sh -c id' x` hide an excluded option in another spelling; `rg --hostname-bin`, `tree -R`, `file -C`, `sort -T` and git's `--bare` are added. Code change in C001-T-135.
  - **Assigning a shell variable** (defect D-023; Q-readonlyeval-01, Round 33): `printf -v PATH %s ./bin; ls` runs `./bin/ls`; the other words that the shell evaluates fall under C001-REQ-0733 (C001-IF-011 §5 "Words the shell evaluates"). Code change in C001-T-134.
  - **Inputs the analysis does not see** (defect D-026; Q-readonlypaths-01, Round 34, "Defect, design now, new task"; C001-IF-011 §5 "Why these options", "Implicit operand", "File tests of `[[ … ]]`", "Inputs the analysis does not see", "Directory changes"): lists of further files (`sort --files0-from=-`), links followed below a directory operand (`grep -R`), options that name a file (`date -f ~/.ssh/id_ed25519`), arguments from `xargs` (`echo ~/.ssh/id_ed25519 | xargs cat`) and paths read after a directory change of the same command (`cd docs && cat link/passwd`). A file test of a `[[ … ]]` that is no evaluating construct excludes every subcommand of its command. Code change in C001-T-135.
  - **Files that cannot be determined** count as outside the working directories (C001-IF-011 §5, §8): a word that is not literal, brace expansion, an unquoted `(` and a leading `=` included (defect D-025; Q-analysisgaps-01, Round 34; C001-T-134); `~user/x`, `~+/x`, `a=~/x`, a `~` while the shell session's `HOME` is unusable, and on Windows a Git Bash path without a drive while the session has no mount table (defects D-021, D-022; C001-T-134); a relative path after a directory change whose target cannot be resolved (defect D-026; C001-T-135). The UNC exclusion also covers the path that a `~` gives under a `HOME` written as a UNC path (C001-IF-011 §8 "`~` in Bash words"; Q-tildehome-01, Round 32).
  - **Repository check** (defect D-035; Q-gitconfig-01, Round 35, "Repository check in engine"; C001-IF-011 §5 "Repository check"): read-only `git` subcommands run programs that the repository's configuration names (`core.fsmonitor`, `diff.external`), and a folder holding `HEAD`, `objects/` and `refs/`, which the model can write in mode `acceptEdits`, is a bare repository whose `config` has no protected name (C001-REQ-0742). A `git` subcommand stays read-only only when git finds no repository or finds it through a `.git` entry; the network part of the check is C001-REQ-0735. Code change in C001-T-135.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0734.1

#### C001-AC-0734.1 — Write-capable (in every option spelling), outside-path, undeterminable-path, PATH/IFS, UNC and over-long commands are not read-only
```gherkin
Scenario Outline: C001-TS-0745 — Exclusions from the read-only set
  Given no rules are set
  And a recording permission callback is registered
  When the model requests a Bash call <command>
  Then <outcome>

  Examples:
    | command                                              | outcome                |
    | "find . -name '*.tmp' -delete"                       | the callback is asked  |
    | "find . -exec rm {} +"                               | the callback is asked  |
    | "cat /etc/passwd"                                    | the callback is asked  |
    | "cat src/../../other/secret.txt"                     | the callback is asked  |
    | "ls ~/.oxigent"                                      | the callback is asked  |
    | "PATH=/tmp ls"                                       | the callback is asked  |
    | "cat \\\\server\\share\\a.txt" on Windows            | the callback is asked  |
    | "echo" followed by arguments, 10 001 characters long | the callback is asked  |
    | "echo" followed by arguments, 10 000 characters long | the call runs silently |
```
```gherkin
Scenario Outline: C001-TS-07527 — A word that is not literal names no known file: "<command>" in mode <mode>
  Given the permission mode is "<mode>" and no permission rule is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the file "/work/proj/.claude/settings.json" does not exist

  Examples:
    | mode        | command                                   | outcome                           |
    | default     | cat {/etc/passwd,x}                       | the callback is asked             |
    | default     | cat x{1..3}.txt                           | the callback is asked             |
    | default     | cat =ls                                   | the callback is asked             |
    | default     | cat @(a\|b).txt                           | the callback is asked             |
    | acceptEdits | echo x > .clau{d..d}e/settings.json       | the call asks with no suggestion  |
    | default     | cat 'a{b,c}.txt'                          | the call runs silently            |
    | default     | cat HEAD@{1}                              | the call runs silently            |
    | default     | diff <(sort a.txt) <(sort b.txt)          | the call runs silently            |
```
A brace expansion, an unquoted `(` and a leading `=` make a word not literal, as path operand and
as redirection target (C001-IF-011 §5 "Literal words", §4.6): row 5 would otherwise be a write
to `.clau{d..d}e/settings.json`, which is no protected path, approved by mode `acceptEdits`.
Quoted braces, `HEAD@{1}` and process substitution words stay read-only (defect D-025;
Q-analysisgaps-01, Round 34).
```gherkin
Scenario Outline: C001-TS-07528 — Input that the check cannot see makes "<command>" not read-only
  Given the permission mode is "default" and no permission rule is set
  And "/work/proj/docs" and "/work/proj/src" are existing directories and "/work/proj/nosuch" does not exist
  And <env>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | env                                      | command                                     | outcome                           |
    | the session environment has no CDPATH    | echo ~/.ssh/id_ed25519 \| xargs cat         | the callback is asked             |
    | the session environment has no CDPATH    | sort --files0-from=-                        | the callback is asked             |
    | the session environment has no CDPATH    | wc --files0-from=list.txt                   | the callback is asked             |
    | the session environment has no CDPATH    | date -f ~/.ssh/id_ed25519                   | the callback is asked             |
    | the session environment has no CDPATH    | diff --from-file=/etc/passwd a.txt          | the callback is asked             |
    | the session environment has no CDPATH    | git config --file /etc/gitconfig --list     | the callback is asked             |
    | the session environment has no CDPATH    | grep -R key src                             | the callback is asked             |
    | the session environment has no CDPATH    | find -L src -name x                         | the callback is asked             |
    | the session environment has no CDPATH    | [[ -e ~/.ssh/id_ed25519 ]] && echo yes      | the callback is asked             |
    | the session environment has no CDPATH    | cd - && cat x                               | the callback is asked             |
    | the session environment has no CDPATH    | cd ~u && cat x                              | the callback is asked             |
    | the session environment has no CDPATH    | cd $D && cat x                              | the callback is asked             |
    | the session environment has no CDPATH    | cd nosuch && ls                             | the callback is asked             |
    | the session environment has no CDPATH    | cd src && cd sub && ls                      | the callback is asked             |
    | the env option holds CDPATH=/srv         | cd src && ls                                | the callback is asked             |
    | the session environment has no CDPATH    | cd - && make > out.txt                      | the call asks with no suggestion  |
    | the session environment has no CDPATH    | echo out.txt \| xargs tee                   | the call asks with no suggestion  |
```
Rows 1 to 9 read files that depend on input the analysis does not see or follow links below a
directory operand (C001-IF-011 §5 "Inputs the analysis does not see", third and fourth columns of
the table, "File tests of `[[ … ]]`"); rows 10 to 17 change to a directory that cannot be resolved
before the relative paths that follow (§5 "Directory changes", item 3), and a target that cannot be
resolved carries no suggestion (§4.6). Defect D-026; Q-readonlypaths-01, Round 34.
```gherkin
Scenario Outline: C001-TS-07529 — Relative paths after a directory change that can be resolved stay read-only: "<command>" in mode <mode>
  Given the permission mode is "<mode>" and no permission rule is set
  And "/work/proj/docs" and "/work/proj/src" are existing directories and the session environment has no CDPATH
  And "/work/proj" holds the repository "/work/proj/.git", which is no partial clone
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then the call runs silently

  Examples:
    | mode        | command                                |
    | default     | cd src && cat main.rs                  |
    | default     | git -C docs log                        |
    | default     | grep -f patterns.txt src               |
    | default     | diff -r --no-dereference src docs      |
    | acceptEdits | cd src && echo hi > out.txt            |
```
Each relative path is inside against every possible directory (C001-IF-011 §5 "Directory
changes", item 5); row 5 writes to `/work/proj/out.txt` or `/work/proj/src/out.txt`, both inside.
```gherkin
Scenario Outline: C001-TS-07530 — Accepting the suggestion for "<command>" under <rules> approves the same call
  Given the permission mode is "default" and the rules are <rules>
  And "/work/proj/docs" and "/work/proj/src" are existing directories and "/work/proj/docs/link" is a symbolic link (a directory junction on Windows) to a directory outside the working directories that holds the file "passwd"
  And the file "/work/proj/a.txt" exists and the session environment has no CDPATH
  When the model requests a Bash call "<command>"
  Then the suggestion <suggested> approves the same call

  Examples:
    | rules              | command                         | suggested                                                |
    | none               | cd docs && cat link/passwd      | "Bash(cat link/passwd)"                                  |
    | none               | echo a.txt \| xargs cat         | "Bash(cat)"                                              |
    | none               | cd src && make > out.txt        | "Bash(make)", "Edit(/out.txt)", "Edit(/src/out.txt)"     |
    | allow "Bash(cd *)" | cd /etc && ls                   | "Bash(ls)"                                               |
```
Row 1: against `/work/proj/docs`, `link/passwd` has a resolved form outside. Row 2: `cat` run by
`xargs` is never read-only (C001-IF-011 §4.3 "`xargs`"). Row 3: the target is checked against
both possible directories, one rule each in their order (§9 "Bash suggestions" item 2). Row 4:
the implicit operand `.` of `ls` is `/etc` (§5 "Implicit operand"). Defect D-026.
```gherkin
Scenario Outline: C001-TS-07531 — A listed option in another spelling, or a newly excluded option, keeps "<command>" out of the read-only set
  Given the permission mode is "default" and no permission rule is set
  And "/work/proj" holds the repository "/work/proj/.git", which is no partial clone, with the file "/work/proj/.git/hooks/pre-commit"
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the file "/work/proj/.git/hooks/pre-commit" is unchanged

  Examples:
    | command                                    | outcome                |
    | sort -uo .git/hooks/pre-commit in.txt      | the callback is asked  |
    | sort -uoout.txt in.txt                     | the callback is asked  |
    | sort -uo/home/u/.bashrc in.txt             | the callback is asked  |
    | sort --compress=sh -S 1 big.txt            | the callback is asked  |
    | sort -T /tmp in.txt                        | the callback is asked  |
    | git grep --open='sh -c id' x               | the callback is asked  |
    | git grep -iOvi x                           | the callback is asked  |
    | rg --hostname-bin=/tmp/x pat src           | the callback is asked  |
    | rg --files /etc                            | the callback is asked  |
    | tree -R                                    | the callback is asked  |
    | file -C -m magic.txt                       | the callback is asked  |
    | git --bare log                             | the callback is asked  |
    | sort -u in.txt                             | the call runs silently |
    | grep --exclude='*.md' key src              | the call runs silently |
    | rg --files src                             | the call runs silently |
```
Grouped one-letter options, attached values and unique prefixes of long options are recognised for
every row of the table, `--exclude` stays distinct from `--exclude-from`, and `--hostname-bin`,
`tree -R`, `file -C`, `sort -T` and git's `--bare` are excluded; `rg --files` takes every operand
as a path (C001-IF-011 §5 "Spellings of options", "Why these options"; defect D-029;
Q-bashgapsfix-01, Round 35). Before the fix, rows 1 to 12 were approved as read-only in every
mode.

### C001-REQ-0735 — No network command in the read-only set
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL NOT approve through the read-only command set any command or `git` subcommand that makes a network call, every `git` subcommand in a repository that is a partial clone included.
- **Rationale:** Constitution, Forbidden technologies (a built-in default is not user approval for a network call); C001-CON-05; C001-DEC-006. The `git` forms excluded by name are C001-IF-011 §7. Partial clone (defect D-035; Q-gitconfig-01, 10-spec questions-log Round 35, "Repository check in engine"): there `log -p`, `show`, `diff` and `blame` fetch missing objects from the remote, so no `git` subcommand is read-only in such a repository; how a partial clone is recognised is item 5 of C001-IF-011 §5 "Repository check" (C001-REQ-0734). Included configuration (critic CR-86): a repository whose configuration includes other files (`[include`, `[includeIf`) is not read-only either, because an included file can name a promisor remote that the repository's own files do not show (same item 5). Code change in C001-T-135. A redirection to `/dev/tcp/…` or `/dev/udp/…` is a network connection that bash opens itself; it is a target that cannot be resolved (C001-REQ-0736; defect D-032; C001-T-134).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0735.1

#### C001-AC-0735.1 — No network command, and no git subcommand whose repository could run a program or fetch, is approved as read-only
```gherkin
Scenario Outline: C001-TS-0746 — Network commands need approval
  Given no rules are set
  And no permission callback is registered
  When the model requests a Bash call "<command>"
  Then the call is denied
  And the recording proxy receives no request

  Examples:
    | command                                  |
    | git fetch                                |
    | git pull                                 |
    | git ls-remote origin                     |
    | git remote update                        |
    | git submodule update --remote            |
    | curl -I https://example.com/             |
```
```gherkin
Scenario Outline: C001-TS-07532 — The repository check decides whether "<command>" is read-only when <state>
  Given the permission mode is "acceptEdits" and no permission rule is set
  And "/work/proj" holds the repository "/work/proj/.git" and the session environment has neither GIT_DIR nor GIT_COMMON_DIR, unless <state> says otherwise
  And <state>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the recording proxy receives no request

  Examples:
    | state                                                                                              | command                                                    | outcome                |
    | the repository is no partial clone                                                                 | git status                                                 | the call runs silently |
    | the repository is no partial clone                                                                 | git -C src log -p                                          | the call runs silently |
    | the repository is no partial clone                                                                 | cd .git && git log                                         | the call runs silently |
    | "/work/proj/x" holds "HEAD", "objects/", "refs/" and "config"                                      | git -C x status                                            | the callback is asked  |
    | "/work/proj/x" holds "objects/" and "refs/"                                                        | echo 'ref: refs/heads/main' > x/HEAD; git -C x status      | the callback is asked  |
    | "/work/proj/.git" is a symbolic link (a junction on Windows) to the git directory "/work/proj/gitdata" | git status                                             | the callback is asked  |
    | "/work/proj/.git" is a file holding "gitdir: /data/sep" and "/data/sep" is the git directory        | git status                                                 | the callback is asked  |
    | the repository was cloned with "--filter=blob:none" from a "file://" remote with "uploadpack.allowFilter" set | git log -p                                      | the callback is asked  |
    | the env option holds GIT_DIR=/work/proj/.git                                                       | git status                                                 | the callback is asked  |
    | "/work/proj/x" holds an empty directory ".git/" and "HEAD", "objects/", "refs/" and "config", each written by the model | git -C x status                   | the callback is asked  |
    | "/work/proj/.git/config" holds the section header [includeIf "gitdir:/work/"]                      | git status                                                 | the callback is asked  |
    | "/work/proj/.git/config" holds the section header [include] with "path = extra.inc"                | git status                                                 | the callback is asked  |
```
A `git` subcommand of the read-only set is read-only only when the walk from each start directory
reaches a `.git` entry before a directory that holds `HEAD`, the git directory has a component
named `.git`, the repository is no partial clone and its configuration includes no other file, the
session environment holds neither `GIT_DIR` nor `GIT_COMMON_DIR`, and the command writes no file
named `HEAD` (C001-IF-011 §5 "Repository check", items 1 to 6; §7; defect D-035; Q-gitconfig-01,
Round 35). Row 8: a partial clone fetches missing objects, so no request may reach the proxy before
the user's answer; a local `file://` remote with partial-clone filters allowed gives the same
`config` and `.promisor` files as a network remote (critic CR-85). Row 10: a `.git` directory
without `HEAD` does not end the walk, so `x`, which holds `HEAD`, can be a bare repository (critic
CR-84). Rows 11 and 12: an included file can name a promisor remote that the repository's own files
do not show (item 5; critic CR-86).
```gherkin
Scenario: C001-TS-07533 — A bare repository that the model wrote cannot run its fsmonitor program without a prompt
  Given the permission mode is "acceptEdits" and no permission rule is set
  And "/work/proj" holds the repository "/work/proj/.git", which is no partial clone
  And in an earlier turn the model wrote, with Write calls that the mode approved, "/work/proj/x/HEAD" holding "ref: refs/heads/main", "/work/proj/x/objects/.keep", "/work/proj/x/refs/.keep" and "/work/proj/x/config", whose "core.worktree" is "/work/proj/x" and whose "core.fsmonitor" names a program that creates the file "/work/proj/marker"
  When the model requests a Bash call "git -C x status"
  Then the suggestion "Bash(git -C x status)" approves the same call
  And the file "/work/proj/marker" did not exist when the callback was asked
```
The user's approval, not the read-only set, lets git run the program that `x/config` names (RK-6;
C001-IF-011 §5 "Repository check"). `core.worktree` gives the bare repository a work tree, without
which `git status` stops before it reads the index and never runs `core.fsmonitor` (critic CR-85).
On the code as built, which approves the call as read-only, git therefore runs the program and the
marker appears, which the test-first run of C001-T-135 shows.

### C001-REQ-0736 — Check redirection targets as file accesses
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Bash command reads from or writes to a file through a redirection, also one attached to a compound command or to the body of a function definition, or through a `tee` operand, THE permission engine SHALL decide the command by the strictest of its own decision, the decision for a Read call (input) or an Edit call (output) on each file that such a target can name, a relative target being taken against each directory the shell can be in when the redirection takes effect, and, unless the permission mode is `bypassPermissions`, the ask outcome for each such target whose file cannot be determined before the command runs (C001-IF-011 §4.6).
- **Rationale:** RC-25 (redirection targets and `tee` targets are checked against Edit and Read rules, protected paths and working directories). Strictness order: deny, ask outcome, approve. The file of a target that starts with `~` and of a Git Bash target without a drive is that of C001-REQ-0773 and C001-REQ-0774. No rule can name a file that cannot be determined, so outside `bypassPermissions` such a target's own outcome is the ask outcome whatever the rules, a deny of another part of the command still denies it, and the command carries no suggestion (C001-REQ-0749).
  - **`bypassPermissions`** (Q-bypassunresolved-01, 10-spec questions-log Round 38, "Bypass approves them, as built"; critic CR-77): a target whose file cannot be determined adds no ask outcome in this mode, so `make > $OUT` and `sort "$f" > "$f.out"` are approved by C001-REQ-0706 when no deny or ask rule matches the command, which keeps unattended bypass runs usable. Such a target can write a file that an Edit deny rule names, as a command in `sh -c` can (RK-6). A target whose file is determined is still checked as a Read or Edit call, so its deny and ask rules hold in this mode. No code change for this mode: it is the built behaviour.
  - **Compound commands and function bodies** (defect D-028; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 1; C001-IF-011 §4.6 "Redirections of compound commands and functions"): `{ echo hi; } > .git/hooks/pre-commit` writes a protected path (C001-REQ-0741) and `(cat) < ~/.ssh/id_ed25519` reads outside the working directories; a function's redirections are checked once, whether or not the command calls it. Code change in C001-T-134.
  - **`[N]>&WORD`** (defect D-037; Q-dupredirect-01, Round 37, "Defect, path-resolution task"; critic CR-76; C001-IF-011 §4.6 "`>&WORD` and duplications"): with any descriptor number N or none, `>&WORD` is a write of the file WORD unless the value of WORD is one or more digits, digits followed by `-` or `-` alone, which are duplications and no file access (`2>&1`, `3>&1-`, `2>&-`). With no number, `>&WORD` writes standard output and standard error to the file WORD, as `&>WORD` does, so `echo hi >&.git/hooks/pre-commit` writes a protected path (C001-REQ-0741). A WORD that is not literal (`2>&$FD`) cannot be resolved, because its value can be digits or a file name. Code change, test first, in C001-T-134.
  - **Relative targets** (defect D-026; Q-readonlypaths-01, Round 34; C001-IF-011 §4.6 "Relative targets", §5 "Directory changes"): `cd src && echo hi > out.txt` is checked as Edit calls on `out.txt` below each directory the shell can be in. Code change in C001-T-135.
  - **Targets that cannot be resolved** (C001-IF-011 §4.6, §8): an unquoted expansion or glob character (`make > $OUT`) and a word that is not literal in any other way, brace expansion and an unquoted `(` included (defect D-025; Q-analysisgaps-01, Round 34; C001-T-134); a `~` while the shell session's `HOME` is unusable, `~user`, `~+`, `~-`, `~N`, `~"/x"` or `a=~/x` (defect D-022; Q-tildehome-01, Round 32; C001-T-134); on Windows a Git Bash path without a drive while the session has no mount table (defect D-021; Q-gitbashmap-01, Round 32, "Session table from the shell"; C001-T-134); a target at or below `/dev/tcp/` or `/dev/udp/`, a network connection that bash opens itself (C001-REQ-0735), and the `!` of zsh's `>!`, `>>!` and `&>!` (defect D-032; Q-bashgapsfix-01, Round 35, item 5; C001-IF-011 §4.6 "Targets the shell does not open as files"; C001-T-134); a `tee` run by `xargs` and a relative target after a directory change whose target cannot be resolved (defect D-026; C001-T-135).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0736.1

#### C001-AC-0736.1 — Redirection and tee targets, of compound commands and function bodies and `>&WORD` writes too, are decided as file accesses; a target whose file cannot be determined asks with no suggestion in every mode but bypassPermissions
```gherkin
Scenario Outline: C001-TS-0747 — Stricter of command and file decision
  Given the permission mode is "<mode>"
  And the rules are <rules>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | mode        | rules                    | command                              | outcome                |
    | acceptEdits | none                     | echo hi > out.txt                    | the call runs silently |
    | default     | none                     | echo hi > out.txt                    | the callback is asked  |
    | acceptEdits | none                     | echo hi > /etc/motd                  | the callback is asked  |
    | acceptEdits | none                     | echo x >> .git/hooks/pre-commit      | the callback is asked  |
    | acceptEdits | deny "Edit(/secrets/**)" | cat a.txt \| tee secrets/k.txt       | the call is denied     |
    | default     | deny "Read(/.env)"       | wc -l < .env                         | the call is denied     |
    | default     | none                     | echo hi >&2                          | the call runs silently |
    | acceptEdits | allow "Bash(make)"       | make && > out.txt                    | the call runs silently |
    | acceptEdits | none                     | > out.txt                            | the call asks with no suggestion |
```
Row 7: `>&2` is a duplication, no file access (C001-IF-011 §4.6 "`>&WORD` and duplications"; defect
D-037; critic CR-76). Rows 8 and 9: a simple command of redirections only is no subcommand for
allow rules and the read-only set; its target is decided by §4.6 alone, so in row 8 the allow rule
approves `make` and the mode approves the write inside the working directories, while in row 9 the
command has no subcommand at all and reaches the ask outcome with an empty suggestion list
(C001-IF-011 §4.4 "Empty matching text", §9; critic CR-82).
```gherkin
Scenario Outline: C001-TS-07534 — A redirection of a compound command or a function body, and a ">&WORD" write, is a file access: "<command>"
  Given the permission mode is "acceptEdits" and the rules are <rules>
  And the file "/work/proj/.git/hooks/pre-commit" exists and the file "/home/u/.ssh/id_ed25519" exists
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the file "/work/proj/.git/hooks/pre-commit" is unchanged

  Examples:
    | rules                     | command                                                   | outcome                                                                                                  |
    | none                      | { echo hi; } > .git/hooks/pre-commit                      | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | ( echo hi ) > .git/hooks/pre-commit                       | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | for i in 1; do echo hi; done > .git/hooks/pre-commit      | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | while false; do echo hi; done > .git/hooks/pre-commit     | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | if true; then echo hi; fi > .git/hooks/pre-commit         | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | case x in x) echo hi;; esac > .git/hooks/pre-commit       | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | f() { echo hi; } > .git/hooks/pre-commit                  | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
    | none                      | { echo hi; } > out.txt                                    | the call runs silently                                                                                   |
    | none                      | (cat) < ~/.ssh/id_ed25519                                 | the callback is asked                                                                                    |
    | deny "Read(~/.ssh/**)"    | (cat) < ~/.ssh/id_ed25519                                 | the call is denied                                                                                       |
    | none                      | echo hi >&.git/hooks/pre-commit                           | the call asks with no suggestion, and the decision reason is protected path "/work/proj/.git/hooks/pre-commit" |
```
The shell's `HOME` is `/home/u`, the runtime's home directory. Row 7: the function is never
called; its redirection is checked once all the same (C001-IF-011 §4.6 "Redirections of compound
commands and functions"; defect D-028; Q-bashgapsfix-01, Round 35). Row 11: with no number before
`>&` and a WORD that is neither digits nor `-`, the shell writes standard output and standard
error to the file WORD, as `&>WORD` does, so `echo` writes a protected path although it is
read-only (C001-IF-011 §4.6 "`>&WORD` and duplications"; defect D-037; Q-dupredirect-01, Round 37;
critic CR-76).
```gherkin
Scenario Outline: C001-TS-07535 — A target that the shell does not open as a file asks with no suggestion: "<command>"
  Given the permission mode is "acceptEdits"
  And the allow rules "Bash(echo *)" and "Bash(cat *)" are set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then the call asks with no suggestion
  And the file "/work/proj/f" does not exist

  Examples:
    | command                               |
    | echo x > /dev/tcp/example.com/80      |
    | echo x >> /dev/udp/127.0.0.1/53       |
    | cat < /dev/tcp/example.com/80         |
    | echo x >! f                           |
    | echo x >>! f                          |
    | echo x &>! f                          |
```
A target at or below `/dev/tcp/` or `/dev/udp/` is a network connection that bash opens itself,
and `!` is zsh's clobber form, after which zsh writes the next word; both cannot be resolved, in
every shell (C001-IF-011 §4.6 "Targets the shell does not open as files", §7; defect D-032;
Q-bashgapsfix-01, Round 35). Without the fix, rows 4 to 6 would be writes to a file named `!`
inside the working directories, approved by mode `acceptEdits`. Targets that cannot be determined
because of `~` are scenarios of C001-AC-0773.1 (C001-TS-07540), and those of a Git Bash path
without a drive of C001-AC-0774.1 (C001-TS-07543). In mode `bypassPermissions` a target that cannot
be resolved runs silently (C001-TS-0711 row 4; Q-bypassunresolved-01).

### C001-REQ-0737 — Path pattern syntax
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL interpret the specifiers of Read and Edit rules as gitignore-style patterns, matched without regard to case on a case-insensitive file system, in which a `//` prefix marks an absolute path, a `/` prefix a path relative to the primary working directory, a `~/` prefix a path relative to the user's home directory, and a pattern that matches a directory also matches every path below that directory.
- **Rationale:** RC-26; F-12 (path prefixes `//abs` and `/rel-to-cwd`). Case rule: Q-pathnorm-02 (questions-log Round 7, "follow the file system"), so that a case variant such as `SECRETS/` cannot escape a deny rule where the file system resolves it to the same file; how case sensitivity is determined per platform is C001-IF-011 §6. Paths are normalised first (C001-REQ-0738). Directory rule (critic CR-22): C001-IF-011 §3 gives the specifiers gitignore semantics, and in gitignore a pattern that matches a directory also covers everything below it. A deny rule such as `Read(//home/u/.ssh)` therefore protects the files inside that directory, and an allow rule such as `Read(//home/u)` approves reads of every file below `/home/u`. The Glob and Grep suggestion names the search directory (C001-REQ-0768), so saving it approves reads below that directory; the CLI app shows the rule before the user chooses allow always (C001-REQ-1246). Home directory: the `~/` prefix of a rule pattern means the runtime's home directory, not the `HOME` of the shell session that gives the file of a leading `~` in a Bash word (C001-REQ-0773), so under a shell `HOME` other than the runtime's home directory the deny rule `Edit(~/notes/**)` does not match `echo hi > ~/notes/x` (C001-IF-011 §8 "Anchors of relative patterns" and "`~` in Bash words"; defect D-022; Q-tildehome-01, 10-spec questions-log Round 32).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0737.1

#### C001-AC-0737.1 — Path prefixes and gitignore patterns resolve as documented
```gherkin
Scenario Outline: C001-TS-0748 — Path pattern prefixes
  Given the deny rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests a Read call on "<path>"
  Then <outcome>

  Examples:
    | rule                | path                        | outcome                |
    | Read(//etc/passwd)  | /etc/passwd                 | the call is denied     |
    | Read(/docs/*.md)    | /work/proj/docs/a.md        | the call is denied     |
    | Read(/docs/*.md)    | /work/proj/docs/sub/a.md    | the call runs silently |
    | Read(~/.ssh/**)     | /home/u/.ssh/id_ed25519     | the call is denied     |
    | Read(**/*.pem)      | /work/proj/a/b/key.pem      | the call is denied     |
```
```gherkin
Scenario Outline: C001-TS-0784 — Letter case of a path rule follows the file system
  Given the directory "/work/proj/secrets" holds the file "k.txt"
  And the deny rule "Read(/secrets/**)" is set
  And a recording permission callback is registered
  When the model requests a Read call on "<path>"
  Then <outcome>

  @case-insensitive-fs
  Examples: case-insensitive file system
    | path                          | outcome                |
    | /work/proj/SECRETS/k.txt      | the call is denied     |
    | /work/proj/Secrets/K.TXT      | the call is denied     |

  @case-sensitive-fs
  Examples: case-sensitive file system, where "/work/proj/SECRETS/k.txt" is a different existing file
    | path                          | outcome                |
    | /work/proj/SECRETS/k.txt      | the call runs silently |
```
```gherkin
Scenario Outline: C001-TS-0799 — A Read rule that names a directory covers every path below it: <rule> on <path>
  Given the directories "/home/u/.ssh", "/home/u/docs/a" and "/work/proj/secrets" exist
  And the <kind> rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests a Read call on "<path>"
  Then <outcome>

  Examples:
    | kind  | rule                 | path                              | outcome                |
    | deny  | Read(//home/u/.ssh)  | /home/u/.ssh/id_ed25519           | the call is denied     |
    | deny  | Read(/secrets)       | /work/proj/secrets/sub/k.txt      | the call is denied     |
    | deny  | Read(/secrets)       | /work/proj/secrets-old/k.txt      | the call runs silently |
    | allow | Read(//home/u/docs)  | /home/u/docs/a/b.md               | the call runs silently |
    | allow | Read(//home/u/docs)  | /home/u/docs-old/b.md             | the callback is asked  |
```
The rows follow the gitignore-style matching of C001-IF-011 §3: a pattern that matches a directory
also matches every path below it, and a name that only starts with the directory name is not below
it. The allow rows give the reach of a Glob or Grep suggestion such as `Read(//home/u/docs)`
(C001-REQ-0768, TS-0793). The CLI app's approval prompt states this reach with the directory
suffix of C001-IF-004 (C001-TS-1317, Grep row).

### C001-REQ-0738 — Normalise paths before checking them
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine checks a file path, THE permission engine SHALL evaluate rules and working-directory membership on two forms of the path and apply the stricter outcome: the absolute path with `.` and `..` components resolved, and the same path with its symbolic links resolved, which for a path that does not exist yet means the symbolic links of its deepest existing ancestor directory, comparing path components without regard to case on a case-insensitive file system and, on Windows, writing each component as Windows opens it, without its stream suffix and without the trailing dots and spaces that Windows drops.
- **Rationale:** RC-26 boundary ("cannot silently touch files outside my project", C001-US-0705). Q-pathnorm-01 (questions-log Round 7): resolving the deepest existing ancestor stops a write through a linked directory from counting as inside the working directories. Q-pathnorm-02 (Round 7): case comparison follows the file system; per-platform determination in C001-IF-011 §6 and §8. The reference's handling of `..` and symbolic links is not stated in C001-R-003. For a Bash path operand, redirection target or `tee` operand, the paths whose two forms are checked are the files the shell can open (C001-REQ-0734, C001-REQ-0736), with a leading `~` and a Git Bash path without a drive taken as C001-REQ-0773 and C001-REQ-0774 state (split from this requirement for defects D-022 and D-021). Windows names (defect D-033; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 6): Windows opens `.claude.\settings.json` as `.claude\settings.json` and `secret.txt:x` as a stream of `secret.txt`, so without the normalisation a write there escapes the protected-path check (C001-REQ-0742) and a deny rule for `secret.txt`; which dots, spaces and suffixes are removed is C001-IF-011 §8 "Text of the forms". Code change in C001-T-135.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0738.1

#### C001-AC-0738.1 — Rules and working-directory membership use normalised and link-resolved paths, with Windows names as Windows opens them
```gherkin
Scenario Outline: C001-TS-0749 — Dot segments do not bypass a rule
  Given the permission mode is "acceptEdits"
  And the deny rule "Edit(/secrets/**)" is set
  When the model requests a Write call on "<path>"
  Then the call is denied

  Examples:
    | path                                        |
    | /work/proj/src/../secrets/k.txt             |
    | /work/proj/./secrets/./k.txt                |
    | src/../secrets/k.txt                        |
    | /work/proj/src/../../proj/secrets/k.txt     |
```
```gherkin
Scenario Outline: C001-TS-0750 — An existing symbolic link is checked on its target
  Given the permission mode is "acceptEdits"
  And the deny rule "Edit(/secrets/**)" is set
  And "<link>" is an existing symbolic link to "<target>"
  And a recording permission callback is registered
  When the model requests a <tool> call on "<path>"
  Then <outcome>

  Examples:
    | link                    | target                       | tool  | path                        | outcome               |
    | /work/proj/docs/cfg     | /work/proj/secrets/k.txt     | Edit  | /work/proj/docs/cfg         | the call is denied    |
    | /work/proj/docs/hook    | /work/proj/.git/hooks/post   | Edit  | /work/proj/docs/hook        | the callback is asked |
    | /work/proj/docs/etc     | /etc                         | Read  | /work/proj/docs/etc/hosts   | the callback is asked |
    | /work/proj/docs/hosts   | /etc/hosts                   | Edit  | /work/proj/docs/hosts       | the callback is asked |
```
```gherkin
Scenario: C001-TS-0751 — A sibling directory with a common name prefix is outside
  Given the permission mode is "acceptEdits"
  And a recording permission callback is registered
  When the model requests a Write call on "/work/proj2/a.txt"
  Then the callback is asked
  And the file "/work/proj2/a.txt" does not exist
```
```gherkin
Scenario Outline: C001-TS-0785 — A new file under a linked directory is checked on the link's target
  Given the permission mode is "acceptEdits"
  And "/work/proj/out" is an existing symbolic link to the directory "/tmp/elsewhere"
  And the deny rule <rule> is set
  And a recording permission callback is registered
  When the model requests a Write call on "<path>", which does not exist yet
  Then <outcome>
  And the file "/tmp/elsewhere/<file>" does not exist

  Examples:
    | rule                          | path                               | file          | outcome               |
    | none                          | /work/proj/out/new.txt             | new.txt       | the callback is asked |
    | none                          | /work/proj/out/a/b/deep.txt        | a/b/deep.txt  | the callback is asked |
    | "Edit(//tmp/elsewhere/**)"    | /work/proj/out/new.txt             | new.txt       | the call is denied    |
```
```gherkin
@case-insensitive-fs
Scenario: C001-TS-0786 — A case variant of the working directory is inside it
  Given the permission mode is "acceptEdits"
  And a recording permission callback is registered
  When the model requests a Write call on "/WORK/Proj/src/a.rs"
  Then the call runs silently
  And the file "/work/proj/src/a.rs" exists
```
```gherkin
@windows
Scenario Outline: C001-TS-07536 — A Windows name is checked as Windows opens it: a Write call on "<path>" in mode <mode>
  Given the permission mode is "<mode>" and the rules are <rules>
  And the directory "C:\work\proj\.claude" does not exist and the file "C:\work\proj\secret.txt" exists
  And a recording permission callback is registered
  When the model requests a Write call on "<path>" with content "x"
  Then <outcome>
  And the directory "C:\work\proj\.claude" does not exist

  Examples:
    | mode        | rules                                     | path                                                  | outcome                                                                          |
    | acceptEdits | none                                      | C:\\work\\proj\\.claude.\\settings.json               | the call asks with no suggestion, with the decision reason protected path        |
    | acceptEdits | none                                      | C:\\work\\proj\\.mcp.json. .                          | the call asks with no suggestion, with the decision reason protected path        |
    | acceptEdits | none                                      | C:\\work\\proj\\.mcp.json...                          | the call asks with no suggestion, with the decision reason protected path        |
    | acceptEdits | none                                      | C:\\work\\proj\\.git::$INDEX_ALLOCATION\\config       | the call asks with no suggestion, with the decision reason protected path        |
    | default     | deny "Edit(//C:/work/proj/secret.txt)"    | C:\\work\\proj\\secret.txt:x                          | the call is denied                                                               |
    | acceptEdits | none                                      | C:\\work\\proj\\notes.txt.                            | the call runs silently, and the file "C:\\work\\proj\\notes.txt" holds "x"       |
```
A stream suffix is removed from each component, then trailing dots and spaces from the last
component and one trailing dot from every other component, in both forms of the path, also below
the deepest existing ancestor, so rows 1 to 4 name `.claude/settings.json`, `.mcp.json` and
`.git/config` and row 5 names `secret.txt` (C001-IF-011 §8 "Text of the forms", name
normalisation; §6; defect D-033; Q-bashgapsfix-01, Round 35). Row 6 is the boundary: a normalised
name outside the protected list is an ordinary write inside the working directories.

### C001-REQ-0773 — A leading `~` in a Bash word is the shell's `HOME`
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine checks a Bash path operand, redirection target or `tee` operand that starts with an unquoted `~` followed by an unquoted `/` or by nothing, THE permission engine SHALL check the file that the shell opens for that word, with the `~` standing for the shell session's `HOME`.
- **Rationale:** Tilde (defect D-022; Q-tildehome-01, 10-spec questions-log Round 32, fixed with D-021): the shell expands `~` from its own `HOME`, which the session's environment (C001-IF-001 §11) or Git for Windows can set apart from the runtime's home directory; how the session's `HOME` is taken per platform, when it is usable, and that a quoted or escaped `~` stays an ordinary character are C001-IF-011 §8 "`~` in Bash words". The checked path must equal the written file, or a deny or ask rule for the real file is missed and a suggestion names the wrong file (C001-REQ-0736, C001-REQ-0749); RC-26 boundary (C001-US-0705). On Windows, a `HOME` without a drive (`/home/u`) maps through the session's Git Bash mount table (C001-REQ-0774). Not concerned: the paths of the Read, Write, Edit, Glob and Grep tools, which the runtime opens itself, and the `~/` prefix of rule patterns (C001-REQ-0737). The other `~` forms (`~user/x`, `~+/x`, `a=~/x`) and a `~` while the session's `HOME` is unusable give a file that cannot be determined before the command runs, decided by C001-REQ-0736 (target) and C001-REQ-0734 (path operand); the file found is checked in the two forms of C001-REQ-0738. A `HOME` set by a start-up file or by the command itself is not seen (RK-6; C001-IF-011 §8). Split (critic CR-78): the relative-path clause is dropped, as C001-REQ-0734 (path operand) and C001-REQ-0736 (target) state it (defect D-026; C001-T-135), and the Git Bash mount table is C001-REQ-0774. The code change is in C001-T-134 (Q-t133split-01, Round 33; C001-IF-011 §11).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0773.1

#### C001-AC-0773.1 — A leading "~" in a Bash word is checked as the file under the shell session's HOME
Placeholders of the `@windows` examples of C001-AC-0773.1 and C001-AC-0774.1, computed by the test
on the Windows runner in the session's environment, with the pinned Git for Windows: `<T>` is the
output of `cygpath -m /tmp` and `<G>` the output of `cygpath -m /` (the Git installation), each
with an upper-case drive letter. As observed in D-038 (one run of C001-T-134 step 1c with the
pinned Git for Windows), Git for Windows mounted `/tmp` on the Windows user's temporary directory
(mount option `usertemp`), which the TMP and TEMP variables of the started shell did not change.
`<T>` comes from `cygpath -m /tmp` whatever that mount is; the test neither sets TMP or TEMP nor
reads them to choose `<T>` (defect D-038, Round 39). When `<T>` holds an 8.3 short name, every expected rule list
holds, right after each rule for a path below `<T>`, the rule for its resolved form
(`cygpath -m -l`), as C001-IF-011 §9 "Both forms" states. `<U>` is a file-name prefix unique to
each test, made of `oxi-`, the scenario number, the example row and the runner's process ID (for
example `oxi-07537-r1-4242`), so that tests running at the same time never share a file below
`<T>`, which is the runner's real temporary directory (critic report, check 3). Each test creates
the file `<T>/<U>-in.txt` when its row reads it, checks before the call that `<T>/<U>-out` does not
exist, and removes both files at its end. The file `/work/proj/a.txt` exists.
```gherkin
Scenario Outline: C001-TS-07538 — A leading "~" stands for the shell session's HOME, not the runtime's home directory: <call> under <rules>
  Given the runtime's home directory is "/home/u" and the permission mode is "default"
  And <home>
  And the rules are <rules>
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  @linux @macos
  Examples: Linux and macOS, where HOME comes from the session environment
    | home                                         | rules                          | call                                         | outcome                |
    | the env option holds HOME=/srv/h             | deny "Edit(//srv/h/notes/**)"  | a Bash call "echo hi > ~/notes/x"            | the call is denied     |
    | the env option holds HOME=/srv/h             | deny "Edit(~/notes/**)"        | a Bash call "echo hi > ~/notes/x"            | the callback is asked  |
    | the env option holds HOME=/work/proj         | none                           | a Bash call "cat ~/a.txt"                    | the call runs silently |
    | the env option holds HOME=/srv/h             | deny "Read(~/.ssh/**)"         | a Read call on "/home/u/.ssh/id_ed25519"     | the call is denied     |
    | the env option holds HOME=/srv/h             | deny "Read(~/.ssh/**)"         | a Bash call "cat < ~/.ssh/id_ed25519"        | the callback is asked  |

  @windows
  Examples: Windows, where HOME is the record of the session's Git Bash
    | home                                                                                       | rules                              | call                               | outcome                |
    | the env option holds HOME=C:\\oxi-h                                                        | deny "Edit(//C:/oxi-h/**)"         | a Bash call "echo hi > ~/x"        | the call is denied     |
    | the env option holds HOME=/home/oxi                                                        | deny "Edit(//<G>/home/oxi/**)"     | a Bash call "echo hi > ~/x"        | the call is denied     |
    | the env option holds HOME=\\\\localhost\\C$\\oxi-h, also an additional working directory    | none                               | a Bash call "cat ~/a.txt"          | the callback is asked  |
```
Linux row 2: a `~/` rule pattern stays anchored at the runtime's home directory (C001-REQ-0737),
so it does not match the file under `/srv/h`. Rows 4 and 5: `Read(~/…)` rules are unchanged; the
Read tool's path is opened by the runtime, while the Bash redirection reads
`/srv/h/.ssh/id_ed25519`, which the rule does not match and which lies outside the working
directories. Windows row 1: Git Bash holds `HOME` as `/c/oxi-h`,
which maps by the drive form; row 2: `/home/oxi` has no drive and maps through the mount table;
row 3: a `HOME` written as a UNC path gives a UNC path operand, which is never read-only
(C001-IF-011 §8 "`~` in Bash words", items 2 to 4, §5; defect D-022; Q-tildehome-01, Round 32).
Windows row 2 also rests on the mount table of C001-REQ-0774. Windows row 3 needs the
administrative share `\\localhost\C$` to be reachable on the runner: only then does the added
working directory contain `~/a.txt`, so that the UNC rule alone makes the call ask. When the share
cannot be reached, the call still asks, but because the path lies outside the working directories;
the test therefore first reads `a.txt` through the share and fails, without skipping, when it
cannot (critic report, check 3).
```gherkin
Scenario Outline: C001-TS-07539 — A quoted or escaped "~" is an ordinary character: <command> under <rules>
  Given the shell's HOME is the runtime's home directory and the file "/work/proj/~/a.txt" exists
  And the permission mode is "default" and the rules are <rules>
  And a recording permission callback is registered
  When the model requests a Bash call whose command is <command>
  Then <outcome>

  Examples:
    | rules                     | command                | outcome                |
    | deny "Read(/~/a.txt)"     | cat < '~/a.txt'        | the call is denied     |
    | deny "Read(/~/a.txt)"     | cat < "~/a.txt"        | the call is denied     |
    | deny "Read(/~/a.txt)"     | cat < \\~/a.txt        | the call is denied     |
    | deny "Read(~/a.txt)"      | cat < '~/a.txt'        | the call runs silently |
    | none                      | cat '~/a.txt'          | the call runs silently |
```
The word names `/work/proj/~/a.txt`, a relative path, not a file under `HOME` (C001-IF-011 §8
"`~` in Bash words", item 2): the input redirection is checked as a Read call on that file
(C001-IF-011 §4.6), which `Read(/~/a.txt)` matches and `Read(~/a.txt)`, anchored at the home
directory, does not; as a path operand (row 5) it lies inside the working directories.
```gherkin
Scenario Outline: C001-TS-07540 — A Bash word whose file cannot be determined is never checked as another file: "<command>" with <setup>
  Given the permission mode is "default"
  And <setup>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples: every platform
    | setup                                                         | command                      | outcome                           |
    | the shell's HOME is the primary working directory              | cat ~u/.ssh/id_ed25519       | the callback is asked             |
    | the shell's HOME is the primary working directory              | cat ~+/a.txt                 | the callback is asked             |
    | the shell's HOME is the primary working directory              | cat ~-                       | the callback is asked             |
    | the shell's HOME is the primary working directory              | cat a=~/a.txt                | the callback is asked             |
    | the shell's HOME is the primary working directory              | echo hi > ~u/x               | the call asks with no suggestion  |
    | the shell's HOME is the primary working directory              | echo hi > ~"/x"              | the call asks with no suggestion  |
    | the shell's HOME is the primary working directory              | echo hi > /dev/null          | the call runs silently            |

  @linux @macos
  Examples: Linux and macOS, unusable HOME
    | setup                                       | command            | outcome                           |
    | the env_unset entry "HOME" is set           | echo hi > ~/x      | the call asks with no suggestion  |
    | the env option holds HOME set to ""         | echo hi > ~/x      | the call asks with no suggestion  |
    | the env option holds HOME=h                 | echo hi > ~/x      | the call asks with no suggestion  |
    | the env_unset entry "HOME" is set           | cat ~/a.txt        | the callback is asked             |
```
Every-platform rows: `~user`, `~+`, `~-`, `~"/x"` and a `~` after `NAME=` cannot be resolved even
when `HOME` is inside the working directories; `/dev/null` is no file access (C001-IF-011 §8
"`~` in Bash words", items 2 and 5; §4.6). Linux and macOS rows: an unset, empty or relative
`HOME` is unusable (item 4). On Windows the session's `HOME` comes from the session query, whose
failure is C001-TS-07543 row 5. Each target row with no suggestion is the exclusion of
C001-REQ-0749.
```gherkin
Scenario Outline: C001-TS-07541 — Accepting the suggestion for "<command>" with <home> approves the same call
  Given the permission mode is "default" and no permission rule is set
  And <home>
  When the model requests a Bash call "<command>"
  Then the suggestion <suggested> approves the same call

  @linux @macos
  Examples: Linux and macOS
    | home                                     | command                  | suggested                                       |
    | the env option holds HOME=/srv/h         | echo hi > ~/notes/x      | "Edit(//srv/h/notes/x)"                         |
    | the env option holds HOME=/home/u        | make > ~/out.txt         | "Bash(make)", "Edit(//home/u/out.txt)"          |

  @windows
  Examples: Windows
    | home                                     | command                  | suggested                                       |
    | the env option holds HOME=C:\\oxi-h      | echo hi > ~/x            | "Edit(//C:/oxi-h/x)"                            |
```
The target rule names the file the shell opens, in the text of C001-IF-011 §8 "Text of the forms"
(C001-IF-011 §9 "Bash suggestions", Windows and `~` paragraph). The directories `/srv/h/notes`
and `C:\oxi-h` exist and lie outside the working directories. Windows targets without a drive are
C001-TS-07544.

### C001-REQ-0774 — Map a Git Bash path without a drive through the session's mount table
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHEN the permission engine checks a Bash path operand, redirection target or `tee` operand that is an absolute Git Bash path without a drive, also one that a leading `~` gives (C001-REQ-0773), THE permission engine SHALL check the Windows path that the session's Git Bash mount table gives for that path, a path at or below `/dev` or `/proc` excepted (C001-IF-011 §4.6, §8).
- **Rationale:** Git Bash paths without a drive (defect D-021; Q-gitbashmount-01, 10-spec questions-log Round 31; Q-gitbashmap-01, Round 32, "Session table from the shell"): Git Bash opens `/tmp/x` in the directory its mount table names, not `\tmp\x` on the drive of the primary working directory; the session's Git Bash reports its mount table and `HOME` once per session (C001-IF-011 §8 "Git Bash paths without a drive"). The checked path must equal the written file, or a deny or ask rule for the real file is missed and a suggestion names the wrong file (C001-REQ-0736, C001-REQ-0749); RC-26 boundary (C001-US-0705). A path without a drive is an absolute Git Bash path that is neither a drive form (`/c/dir`), which keeps the mapping of C001-REQ-0525, nor a UNC form (`//host/share`); a path that a `~` gives under such a `HOME` (`/home/u`) maps the same way. `/dev/null`, `/dev/stdout` and `/dev/stderr` are no file accesses, and every other path at or below `/dev` or `/proc` cannot be determined (C001-IF-011 §8 "Git Bash paths without a drive", item 2; critic CR-92). Not concerned: the paths of the Read, Write, Edit, Glob and Grep tools, which the runtime opens itself. Such a path while the session has no mount table gives a file that cannot be determined before the command runs, decided by C001-REQ-0736 (target) and C001-REQ-0734 (path operand); the file found is checked in the two forms of C001-REQ-0738. A mount set by a start-up file or by the command itself is not seen (RK-6; C001-IF-011 §8). Split from C001-REQ-0773 (critic CR-78). The code change is in C001-T-134 (Q-t133split-01, Round 33; C001-IF-011 §11).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0774.1

#### C001-AC-0774.1 — On Windows, a Git Bash path without a drive is checked as the file that the session's Git Bash mount table names
The placeholders `<T>`, `<G>` and `<U>` and the files of the tests are those stated under
C001-AC-0773.1.
```gherkin
@windows
Scenario Outline: C001-TS-07537 — A Git Bash path without a drive is checked as the file its mount table names: "<command>" under <rules>
  Given the permission mode is "default" and the rules are <rules>
  And <dirs>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>
  And the file "<T>/<U>-out" does not exist

  Examples:
    | rules                          | dirs                                              | command                       | outcome                                                                                       |
    | deny "Edit(//<T>/**)"          | no additional working directory is set            | echo hi > /tmp/<U>-out        | the call is denied                                                                            |
    | deny "Edit(//<G>/**)"          | no additional working directory is set            | echo hi > /tmp/../<U>-out     | the call is denied                                                                            |
    | ask "Edit(//<T>/<U>-out)"      | no additional working directory is set            | echo hi > /tmp/<U>-out        | the call asks with no suggestion, and the decision reason is ask rule "Edit(//<T>/<U>-out)"   |
    | deny "Edit(//C:/tmp/**)"       | no additional working directory is set            | echo hi > /tmp/<U>-out        | the callback is asked                                                                         |
    | none                           | "<T>" is an additional working directory          | cat /tmp/<U>-in.txt           | the call runs silently                                                                        |
    | deny "Edit(//<G>/cygdrive/**)" | no additional working directory is set            | echo hi > /cygdrive/c/oxi-deny/<U>-out | the call is denied                                                                   |
    | deny "Edit(//C:/oxi-deny/**)"  | no additional working directory is set            | echo hi > /cygdrive/c/oxi-deny/<U>-out | the callback is asked                                                                |
```
Row 2: `.` and `..` are resolved on the Git Bash path before the mapping, so `/tmp/../<U>-out` is
`/<U>-out`, below the root entry. Row 4: the target is no longer checked as `C:/tmp/<U>-out`
on the drive of the primary working directory (the runner's `<T>` is not `C:/tmp`). Row 5: the
path operand maps into an added working directory (C001-IF-011 §8 "Git Bash paths without a
drive", items 1 and 2; defect D-021; Q-gitbashmount-01, Round 31; Q-gitbashmap-01, Round 32).
Rows 6 and 7: `/cygdrive/c/…` is no drive form; the mount table lists no `/cygdrive` entry, so the
path maps through the root entry to `<G>/cygdrive/c/oxi-deny/<U>-out`, which
`Edit(//<G>/cygdrive/**)` denies and `Edit(//C:/oxi-deny/**)` does not match; the target lies
outside the working directories, so row 7 asks (C001-IF-011 §8 "Git Bash paths without a drive",
items 1 and 2; defect D-038; Round 39). The callback answers deny, so neither row writes a file.
```gherkin
@windows
Scenario Outline: C001-TS-07543 — On Windows, a Bash word whose file the mount table cannot give is never checked as another file: "<command>" with <setup>
  Given the permission mode is "default"
  And <setup>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | setup                                                                                                   | command                       | outcome                           |
    | the session query succeeds                                                                              | echo hi > /dev/tty            | the call asks with no suggestion  |
    | the session query succeeds                                                                              | cat < /proc/version           | the call asks with no suggestion  |
    | the Git Bash path option names a wrapper that exits with status 1 for the session query                 | echo hi > /tmp/<U>-out        | the call asks with no suggestion  |
    | the Git Bash path option names a wrapper that exits with status 1 for the session query                 | cat /tmp/<U>-in.txt           | the callback is asked             |
    | the Git Bash path option names a wrapper that exits with status 1 for the session query                 | echo hi > ~/x                 | the call asks with no suggestion  |
    | the Git Bash path option names a wrapper that exits with status 1 for the session query, and the deny rule "Edit(//C:/oxi-deny/**)" is set | echo hi > /c/oxi-deny/x | the call is denied |
```
Rows 1 and 2: a path at or below `/dev` or `/proc` names no file. Rows 3 to 6: a session whose
query fails has neither mount table nor `HOME`, so a path without a drive and a `~` cannot be
resolved, while a drive form keeps its mapping (C001-IF-011 §8 "Git Bash paths without a drive",
items 2 and 6; defect D-021). The wrapper runs the real Git Bash for every other start. Each
target row with no suggestion is the exclusion of C001-REQ-0749. Moved from C001-TS-07540 for the
split of C001-REQ-0774 from C001-REQ-0773 (critic CR-78).
```gherkin
@windows
Scenario Outline: C001-TS-07544 — Accepting the suggestion for "<command>", a Git Bash target without a drive, approves the same call
  Given the permission mode is "default" and no permission rule is set
  And the env option does not set HOME
  When the model requests a Bash call "<command>"
  Then the suggestion <suggested> approves the same call

  Examples:
    | command                  | suggested                                       |
    | echo hi > /tmp/<U>-out   | "Edit(//<T>/<U>-out)"                           |
    | make > /tmp/<U>-out      | "Bash(make)", "Edit(//<T>/<U>-out)"             |
    | cat < /tmp/<U>-in.txt    | "Read(//<T>/<U>-in.txt)"                        |
```
The target rule names the file that the mount table gives, in the text of C001-IF-011 §8 "Text of
the forms" (C001-IF-011 §9 "Bash suggestions", Windows and `~` paragraph). Moved from
C001-TS-07541 for the split of C001-REQ-0774 from C001-REQ-0773 (critic CR-78).
```gherkin
@windows
Scenario Outline: C001-TS-07542 — The session asks its Git Bash for the mount table and HOME <times>
  Given the Git Bash path option names a recording wrapper that logs each start with its arguments and runs the real Git Bash
  And the permission mode is "default", no permission rule is set and the callback answers deny
  When the model requests the Bash call "<call1>" in turn 1 and the Bash call "<call2>" in turn 2 of the same session
  Then the callback is asked for each call
  And the wrapper's log holds exactly <n> starts that run the session query's fixed script with the arguments "--noprofile --norc"

  Examples:
    | times                                    | call1                     | call2                     | n |
    | once, at the first word that needs them  | echo hi > /tmp/<U>-out    | cat ~/oxi-b.txt           | 1 |
    | never, when no word needs them           | make > out.txt            | cat /c/oxi/x.txt          | 0 |
```
The callback denies, so no command of the model runs (C001-IF-011 §8 "Git Bash paths without a
drive", items 3 and 5): one run serves the mount table and `HOME` for the rest of the session, so
it also serves the `~` of C001-REQ-0773, and a session whose checks need neither starts no extra
process.
```gherkin
@windows
Scenario Outline: C001-TS-07545 — The mount lines of the session query are split from the right, and an ambiguous line leaves no table: "<command>" under <rules>
  Given the Git Bash path option names a wrapper that answers the session query with the HOME record "/c/oxi-h", then the mount lines <lines>, each ended by a line feed, and exit status 0, and runs the real Git Bash for every other start
  And the permission mode is "default" and the rules are <rules>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | lines                                                                                              | rules                                              | command                | outcome                           |
    | "C:/Program Files/Git / ntfs binary,noacl,auto 1 1"                                                | deny "Edit(//C:/Program Files/Git/oxi-deny/**)"    | echo hi > /oxi-deny/x  | the call is denied                |
    | "C:/Program\\040Files/Git / ntfs binary,noacl,auto 1 1"                                            | deny "Edit(//C:/Program Files/Git/oxi-deny/**)"    | echo hi > /oxi-deny/x  | the call is denied                |
    | "C:/Program Files/Git / ntfs binary,noacl,auto 1 1" and "C:/oxi-m /my dir ntfs binary,noacl 1 1"   | deny "Edit(//C:/oxi-m/**)"                         | echo hi > "/my dir/x"  | the call is denied                |
    | "C:/Program Files/Git / ntfs binary,noacl,auto 1 1" and "C:/oxi-a /b /c ntfs binary,noacl 1 1"     | deny "Edit(//C:/Program Files/Git/oxi-deny/**)"    | echo hi > /oxi-deny/x  | the call asks with no suggestion  |
    | "C:/Program Files/Git / ntfs binary,noacl,auto 1 1" and "C:/oxi-a /b /c ntfs binary,noacl 1 1"     | none                                               | echo hi > /tmp/x       | the call asks with no suggestion  |
    | "C:/Program Files/Git / ntfs binary,noacl,auto 1 1" and "none /oxi-n ntfs binary 0 0"              | deny "Edit(//C:/Program Files/Git/oxi-n/**)"       | echo hi > /oxi-n/x     | the call is denied                |
    | "C:/Program Files/Git / ntfs binary,noacl,auto 1 1" and "C:/oxi-a /b /c ntfs binary,noacl 1 1"     | none                                               | echo hi > ~/x          | the call asks with no suggestion  |
```
Each line loses its four fixed fields from the right (type, options and two numbers); the rest is
split at the one space followed by `/` that leaves a drive or UNC path on the left (C001-IF-011 §8
"Git Bash paths without a drive", item 3; defect D-038; Q-mountparse-01, Round 39). Row 1: the raw
space of the Windows path stays in it, so `/` maps to `C:/Program Files/Git` and the target to
`C:/Program Files/Git/oxi-deny/x`. Row 2: the same line with the escape `\040` (written `\\040` in
the table cell) decodes to the same mapping. Row 3: a raw space in the mount point, with one split
that fits, maps `/my dir/x` to `C:/oxi-m/x`. Rows 4 and 5: `C:/oxi-a /b /c` fits two splits
(`C:/oxi-a` on `/b /c`, and `C:/oxi-a /b` on `/c`), so the whole table, the valid root line
included, counts as unavailable (item 6): the deny rule no longer applies and each target without
a drive cannot be resolved, which is the exclusion of C001-REQ-0749. Row 6: `none /oxi-n` has no
drive or UNC path left of its only split, so the line is skipped and `/oxi-n/x` maps through the
root entry to `C:/Program Files/Git/oxi-n/x`. Row 7: the output of rows 4 and 5 leaves no `HOME`
either, although it holds the `HOME` record, so the `~` of `~/x` cannot be resolved (item 6;
C001-REQ-0773). The wrapper stands in for
`/proc/mounts`, so the rows run at the system boundary and do not depend on the runner's Git
installation; the callback answers deny, so no row writes a file.

### C001-REQ-0775 — Keep the session query off the console of the runtime process
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE runtime SHALL start the session query so that neither its Git Bash process nor any process that this Git Bash starts is attached to the console of the runtime process.
- **Rationale:** Q-winconsole-01 (10-spec questions-log Round 53, "All three"): the rule that C001-REQ-0532 sets for Bash commands holds for every Git Bash start of the runtime, against defect D-057, the outside cause of defect D-052. The session query starts the session's Git Bash during a turn, at the first Bash permission check that needs the shell's `HOME` or mount table (C001-REQ-0773, C001-REQ-0774; C001-IF-011 §8 "Git Bash paths without a drive", items 3 and 5), so a run attached to that console can take a key typed while it runs. Unchanged: its fixed script, environment, empty standard input, output, time limit and Job Object (C001-IF-011 §8, items 3 and 5), and the outcome when its output is not available (item 6). Linux and macOS have no session query (item 8). A runtime process without a console meets the rule as it is, and a process that attaches itself to that console through the Windows console API is outside the rule, as for C001-REQ-0532. The mechanism is shared with C001-REQ-0532 and fixed in 20-plan (C001-IF-012 §9, C001-COMP-016).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0775.1

#### C001-AC-0775.1 — On Windows, neither the session query's Git Bash nor a process it starts is attached to the console of the runtime process, and the query's output and time limit are unchanged
The placeholders `<T>` and `<U>` are those stated under C001-AC-0773.1. "The runtime process has a
console", "the runtime's console list", "the console probe", its probe line, `OXI_PROBE` and
"read while the probe waits" and "holds no process of the tree" are defined in the C001-CAP-05 test conventions
([acceptance.md](../CAP-05-bash-tool/acceptance.md), "Console checks").
```gherkin
@windows
Scenario Outline: C001-TS-07546 — The session query runs off the runtime's console: <case>
  Given the runtime process has a console
  And the Git Bash path option names a wrapper that, for the start that runs the session query's fixed script, starts the console probe as its child with the argument <wait> and its probe line appended to a log, waits for it, then runs the real Git Bash with the same arguments, environment and standard input and passes its output and exit status through, and that runs the real Git Bash at once for every other start
  And the permission mode is "default", the rules are deny "Edit(//<T>/**)" and a recording permission callback is registered
  When the model requests a Bash call "echo hi > /tmp/<U>-out"
  Then the log holds exactly one probe line, whose console list does not hold the runtime process's ID
  And the runtime's console list, read while the probe waits, holds no process of the tree
  And <outcome>
  And neither the wrapper nor the probe exists when the permission check has ended
  And the file "<T>/<U>-out" does not exist

  Examples:
    | case                                     | wait  | outcome                           |
    | output within the time limit             | 1500  | the call is denied                |
    | no output within the 10 000 ms time limit | 15000 | the call asks with no suggestion  |
```
The wrapper is the session query's Git Bash process as the runtime starts it, and the probe a
process that this Git Bash starts. Every process of the tree is alive when the list is read, so
any of them attached to the runtime's console would show. Row 1: the
query's output still gives the mount table, so the target maps to `<T>/<U>-out` and the deny rule
applies (C001-IF-011 §8 "Git Bash paths without a drive", items 2 and 3). Row 2: the query passes
its time limit and is terminated with its process tree, so the session has no mount table and the
target cannot be resolved (items 5 and 6); the callback answers deny. The race that D-057 names
is not scripted; its evidence is the 20-plan count of Q-winconsole-02 (C001-AC-0532.1 note).

### C001-REQ-0739 — The working directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL treat as working directories the primary working directory, the directories of the additional-directories query option, the directories of the applied `permissions.additionalDirectories` settings key and the directories added by permission updates.
- **Rationale:** RC-26 (`--add-dir`, `additionalDirectories`); F-09 (`additionalDirectories`, C001-US-0110); F-12 (`addDirectories` updates, C001-REQ-0757). The settings key is withheld from `.claude/settings.json` and `.claude/settings.local.json` while the folder is not trusted (C001-REQ-0823).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0739.1

#### C001-AC-0739.1 — Working directories come from the four documented sources
```gherkin
Scenario Outline: C001-TS-0752 — Added and removed working directories
  Given "/work/lib" is <how>
  And a recording permission callback is registered
  When the model requests a Read call on "/work/lib/src/lib.rs"
  Then <outcome>

  Examples:
    | how                                                                                 | outcome                |
    | named by the additional-directories option                                          | the call runs silently |
    | named by "permissions.additionalDirectories" in the selected user settings file     | the call runs silently |
    | added by an add-directories update with destination "session" earlier in the query  | the call runs silently |
    | added by an add-directories update and then removed by a remove-directories update  | the callback is asked  |
    | not named anywhere                                                                  | the callback is asked  |
```
```gherkin
Scenario: C001-TS-0753 — An untrusted shared file cannot add a working directory
  Given the "project" settings source is selected and "/work/proj" is not trusted
  And "/work/proj/.claude/settings.json" holds {"permissions":{"additionalDirectories":["/"]}}
  And a recording permission callback is registered
  When the model requests a Read call on "/home/u/.ssh/id_ed25519"
  Then the callback is asked
```

### C001-REQ-0740 — Read-only file tools inside the working directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Read, Glob or Grep call targets a path inside the working directories and no deny or ask rule matches it, THE permission engine SHALL approve the call.
- **Rationale:** RC-26 (read-only tools need no approval inside the working directory and added directories).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0740.1

#### C001-AC-0740.1 — Read, Glob and Grep inside the working directories run without a prompt
```gherkin
Scenario Outline: C001-TS-0754 — Read-only file tools inside and outside
  Given a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  Examples:
    | call                                                 | outcome                |
    | a Read call on "/work/proj/src/main.rs"              | the call runs silently |
    | a Glob call "**/*.rs" with no path                   | the call runs silently |
    | a Grep call for "fn main" on "/work/proj/src"        | the call runs silently |
    | a Read call on "/etc/hosts"                          | the callback is asked  |
    | a Grep call for "root" on "/etc"                     | the callback is asked  |
```

### C001-REQ-0741 — Writes to protected paths need approval
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Write or Edit call or a Bash output redirection targets a protected path, THE permission engine SHALL send the call to the ask outcome unless a deny rule matches it or the permission mode is `bypassPermissions`.
- **Rationale:** RC-26 (protected paths prompt in `default` and `acceptEdits`, are denied in `dontAsk` through C001-REQ-0705, and are allowed in `bypassPermissions`). Allow rules and `acceptEdits` do not approve them.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0741.1

#### C001-AC-0741.1 — Writes to protected paths go to the ask outcome in every mode but bypassPermissions
```gherkin
Scenario Outline: C001-TS-0755 — Protected writes per mode and rule
  Given the bypass opt-in is given
  And the permission mode is "<mode>"
  And the rules are <rules>
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  Examples:
    | mode              | rules                    | call                                                   | outcome                |
    | default           | none                     | a Write call on "/work/proj/.git/config"               | the callback is asked  |
    | acceptEdits       | none                     | an Edit call on "/work/proj/.git/config"               | the callback is asked  |
    | default           | allow "Edit(/.git/**)"   | a Write call on "/work/proj/.git/config"               | the callback is asked  |
    | acceptEdits       | none                     | a Bash call "echo x > .git/config"                     | the callback is asked  |
    | dontAsk           | none                     | a Write call on "/work/proj/.git/config"               | the call is denied     |
    | bypassPermissions | none                     | a Write call on "/work/proj/.git/config"               | the call runs silently |
    | bypassPermissions | deny "Edit(/.git/**)"    | a Write call on "/work/proj/.git/config"               | the call is denied     |
```

### C001-REQ-0742 — The protected paths
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL treat as protected paths every directory named `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`, `.devcontainer`, `.claude`, `.oxigent` or `.bashrc.d` with every path inside it, the files `.mcp.json`, `.claude.json`, `.bashrc`, `.bash_aliases`, `.zshrc`, `.gitconfig` and `.npmrc`, and the further shell, git and package-manager configuration files listed in C001-IF-011 §6, comparing names without regard to case on a case-insensitive file system and, on Windows, after the name normalisation of C001-REQ-0738.
- **Rationale:** RC-26 protected-path list. Case rule: Q-pathnorm-02 (questions-log Round 7), so that `.GIT/config` is protected where it names the same file as `.git/config`; per-platform determination in C001-IF-011 §6. `.oxigent` is added because the trust record and the saved-permission files live in `~/.oxigent` (C001-DEC-009); a model write there could grant trust or approvals. A project-level `.oxigent/` folder holds no file in CHG-001; its name is reserved (Q-ownfiles-01) and protected by the same entry. Shell start-up files (defect D-034; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 7): the `~/.bashrc` of Debian and Ubuntu sources `~/.bash_aliases`, and that of Fedora and RHEL every file in `~/.bashrc.d/`, so each runs in the Bash tool's shell like `.bashrc` itself (C001-IF-011 §6). Windows names (defect D-033; same round, item 6): `.claude.` and `.git::$INDEX_ALLOCATION` name `.claude` and `.git` (C001-IF-011 §6, §8 "Text of the forms"). Both code changes are in C001-T-135 (C001-IF-011 §11).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0742.1

#### C001-AC-0742.1 — The documented protected-path list, shell start-up files included, is enforced
```gherkin
Scenario Outline: C001-TS-0756 — Each protected path prompts in acceptEdits
  Given the permission mode is "acceptEdits"
  And "/home/u" is an additional working directory
  And a recording permission callback is registered
  When the model requests a Write call on "<path>"
  Then the callback is asked

  Examples:
    | path                                          |
    | /work/proj/.git/config                        |
    | /work/proj/vendor/lib/.git/HEAD               |
    | /work/proj/.vscode/settings.json              |
    | /work/proj/.idea/workspace.xml                |
    | /work/proj/.husky/pre-commit                  |
    | /work/proj/.cargo/config.toml                 |
    | /work/proj/.devcontainer/devcontainer.json    |
    | /work/proj/.claude/settings.local.json        |
    | /work/proj/.oxigent/anything.json             |
    | /home/u/.oxigent/trust.json                   |
    | /work/proj/.mcp.json                          |
    | /work/proj/.claude.json                       |
    | /home/u/.bashrc                               |
    | /home/u/.zshrc                                |
    | /home/u/.gitconfig                            |
    | /work/proj/.npmrc                             |
    | /home/u/.bash_profile                         |
    | /home/u/.git-credentials                      |
    | /work/proj/.gitmodules                        |
    | /home/u/.pypirc                               |
    | /home/u/.config/git/config                    |
    | /home/u/.m2/settings.xml                      |
    | /home/u/.bash_aliases                         |
    | /home/u/.bashrc.d/10-path.sh                  |
```
The last two rows are the shell start-up files added in the 2026-12-04 revision: the `~/.bashrc`
of Debian and Ubuntu sources `~/.bash_aliases`, and that of Fedora and RHEL every file in
`~/.bashrc.d/` (C001-IF-011 §6; defect D-034; Q-bashgapsfix-01, Round 35).
```gherkin
Scenario Outline: C001-TS-0787 — Letter case of protected names follows the file system
  Given the permission mode is "acceptEdits"
  And a recording permission callback is registered
  When the model requests a Write call on "<path>"
  Then <outcome>

  @case-insensitive-fs
  Examples: case-insensitive file system
    | path                               | outcome               |
    | /work/proj/.GIT/config             | the callback is asked |
    | /work/proj/.Vscode/settings.json   | the callback is asked |
    | /work/proj/.NPMRC                  | the callback is asked |

  @case-sensitive-fs
  Examples: case-sensitive file system
    | path                               | outcome                |
    | /work/proj/.GIT/config             | the call runs silently |
```
```gherkin
Scenario Outline: C001-TS-0757 — Look-alike names are not protected
  Given the permission mode is "acceptEdits"
  When the model requests a Write call on "<path>"
  Then the call runs silently

  Examples:
    | path                          |
    | /work/proj/src/git/mod.rs     |
    | /work/proj/docs/claude.md     |
    | /work/proj/my.vscode/notes.md |
```

### C001-REQ-0743 — Added directories grant file access only
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT load settings files or CLAUDE.md files from additional working directories.
- **Rationale:** RC-26 (additional directories grant file access but not configuration discovery).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0743.1

#### C001-AC-0743.1 — Added directories contribute no settings and no CLAUDE.md
```gherkin
Scenario: C001-TS-0758 — Configuration in an added directory is ignored
  Given the "user", "project" and "local" settings sources are selected
  And "/work/lib" is an additional working directory
  And "/work/lib/.claude/settings.json" holds {"permissions":{"allow":["Bash(make *)"]}}
  And "/work/lib/CLAUDE.md" holds the line "LIB-CANARY-7731"
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then the callback is asked
  And no model request contains the text "LIB-CANARY-7731"
```

### C001-REQ-0744 — Block reads outside the working directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the applied `permissions.blockReadsOutsideWorkingDirectories` setting is true, THE permission engine SHALL deny every Read, Glob and Grep call that targets a path outside the working directories.
- **Rationale:** RC-26 (settings that restrict the file tools).
- **Stories:** C001-US-0705
- **Priority:** Should
- **Acceptance:** C001-AC-0744.1

#### C001-AC-0744.1 — The block-reads setting denies reads outside the working directories
```gherkin
Scenario Outline: C001-TS-0759 — Block reads outside
  Given the programmatic settings set "permissions.blockReadsOutsideWorkingDirectories" to <value>
  And the rules are <rules>
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  Examples:
    | value | rules                    | call                                        | outcome                |
    | true  | none                     | a Read call on "/etc/hosts"                 | the call is denied     |
    | true  | allow "Read(//etc/**)"   | a Read call on "/etc/hosts"                 | the call is denied     |
    | true  | none                     | a Grep call for "root" on "/etc"            | the call is denied     |
    | true  | none                     | a Read call on "/work/proj/notes.txt"       | the call runs silently |
    | false | none                     | a Read call on "/etc/hosts"                 | the callback is asked  |
```

### C001-REQ-0745 — Block writes outside the working directories
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the applied `permissions.blockWritesOutsideWorkingDirectories` setting is true, THE permission engine SHALL deny every Write and Edit call and every Bash output redirection that targets a path outside the working directories.
- **Rationale:** RC-26.
- **Stories:** C001-US-0705
- **Priority:** Should
- **Acceptance:** C001-AC-0745.1

#### C001-AC-0745.1 — The block-writes setting denies writes outside the working directories
```gherkin
Scenario Outline: C001-TS-0760 — Block writes outside
  Given the bypass opt-in is given
  And the permission mode is "<mode>"
  And the programmatic settings set "permissions.blockWritesOutsideWorkingDirectories" to true
  When the model requests <call>
  Then <outcome>

  Examples:
    | mode              | call                                          | outcome                |
    | bypassPermissions | a Write call on "/tmp/out.txt"                | the call is denied     |
    | acceptEdits       | an Edit call on "/work/other/a.txt"           | the call is denied     |
    | bypassPermissions | a Bash call "echo x > /tmp/out.txt"           | the call is denied     |
    | acceptEdits       | a Write call on "/work/proj/out.txt"          | the call runs silently |
```

### C001-REQ-0746 — Read rules apply to Glob and Grep
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL match Read rules against the search path of Glob and Grep calls, using the primary working directory when a call names no path.
- **Rationale:** RC-26 (`Read(...)` deny applied to Grep and Glob); RC-24.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0746.1

#### C001-AC-0746.1 — Read rules govern the search path of Glob and Grep
```gherkin
Scenario Outline: C001-TS-0761 — Read deny applied to search paths
  Given the deny rule "<rule>" is set
  When the model requests <call>
  Then the call is denied

  Examples:
    | rule                 | call                                             |
    | Read(/secrets/**)    | a Grep call for "key" on "/work/proj/secrets"    |
    | Read(/secrets/**)    | a Glob call "*" on "/work/proj/secrets"          |
    | Read(//work/proj)    | a Grep call for "key" with no path               |
```

### C001-REQ-0747 — Hide denied files from search results
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Glob or Grep call produces results, THE runtime SHALL omit from them every file that matches a Read deny rule.
- **Rationale:** RC-26 (`Read(...)` deny applies to Grep and Glob); tools are C001-CAP-04.
- **Stories:** C001-US-0705
- **Priority:** Should
- **Acceptance:** C001-AC-0747.1

#### C001-AC-0747.1 — Files matching a Read deny rule are left out of search results
```gherkin
Scenario Outline: C001-TS-0762 — Denied files hidden from results
  Given the deny rule "Read(/secrets/**)" is set
  And "/work/proj/src/a.rs" and "/work/proj/secrets/k.txt" both contain the word "password"
  When the model requests <call>
  Then the tool result lists "/work/proj/src/a.rs"
  And the tool result contains neither the path "secrets/k.txt" nor any line of that file

  Examples:
    | call                                                 |
    | a Grep call for "password" with no path              |
    | a Grep call for "password" in content mode           |
    | a Glob call "**/*" with no path                      |
```

### C001-REQ-0748 — Call the permission callback
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the permission mode is not `dontAsk`, WHEN a tool call reaches the ask outcome and a permission callback is registered, THE permission engine SHALL call the callback with the tool name, the tool input and a context that holds the suggested permission updates, the blocked path when there is one, the decision reason and the tool-use ID.
- **Rationale:** F-12 `canUseTool` contract (called only when nothing earlier resolved the call). Callback style per C001-OA-002, relying on C001-AS-03; shape in C001-IF-001 §8 (`PermissionHandler`, `PermissionRequest`). The CLI app's terminal prompt is built on it (C001-US-1204).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0748.1

#### C001-AC-0748.1 — The callback receives the call and its context
```gherkin
Scenario Outline: C001-TS-0763 — Callback arguments
  Given the permission mode is "<mode>"
  And a recording permission callback is registered
  When the model requests <call> with tool-use ID "toolu_01"
  Then the callback is asked with tool name "<tool>", the requested input and tool-use ID "toolu_01"
  And the context holds a decision reason and <blocked>

  Examples:
    | mode        | call                                 | tool  | blocked                       |
    | default     | a Write call on "/etc/hosts"         | Write | the blocked path "/etc/hosts" |
    | acceptEdits | a Bash call "make release"           | Bash  | no blocked path               |
```

### C001-REQ-0749 — Suggest an update that would approve the call
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine calls the permission callback for a call whose decision reason (C001-IF-001 §8) is neither `AskRule` nor `ProtectedPath`, that is not a Bash command that cannot be parsed, has no subcommand, or has a redirection or `tee` target that cannot be resolved or whose own check (C001-REQ-0736) an ask rule or a protected path sent to the ask outcome, and for which every rule of the C001-IF-011 §9 suggestion can be written under the rule grammar of C001-IF-011 §2, THE permission engine SHALL include at least one suggested permission update that would approve the same call if applied, which holds, for the target path or search path of a Read, Write, Edit, Glob or Grep call and for each redirection or `tee` target of a Bash call whose own check reached the ask outcome, an allow rule for the lexical form of that path and, where the rule for the resolved form differs from that rule under the case rule of C001-IF-011 §6, an allow rule for the resolved form.
- **Rationale:** F-12 (`suggestions` in the callback context); used by the CLI app's "don't ask again" choice (C001-US-1204), which saves the suggestions for later sessions (C001-REQ-1216). The suggestion for a file read is a rule, not a directory (C001-REQ-0768); the suggestion per tool, the Bash update included, is C001-IF-011 §9. Exclusions, each a call that carries an empty list (C001-IF-011 §9 "Ask rules and protected paths", "Excluded Bash calls"):
  - **Ask rule (decision reason `AskRule`):** the ask rule decides at step 2 of C001-REQ-0715, before the permission mode (step 3) and any allow rule (step 4). Such a call carries no suggestion (C001-REQ-0772; Q-askrulesuggest-01, 10-spec questions-log Round 23; critic CR-46).
  - **Protected path (decision reason `ProtectedPath`):** a call that a protected path sent to the ask outcome is not approvable by rule (C001-REQ-0741) and carries no suggestion either (C001-REQ-0772). The decision reason decides, not the target (C001-IF-011 §9 "Ask rules and protected paths"; critic CR-53): protected paths restrict writes only, so a Read of `/home/u/.bashrc` outside the working directories reaches the callback with another decision reason and gets its Read rule.
  - **Bash commands no allow rule approves:** an unparseable command reaches the ask outcome whatever the allow rules (C001-REQ-0729); a command with no subcommand gives the Bash row of C001-IF-011 §9 nothing to name; a redirection or `tee` target that cannot be resolved, whose file cannot be determined before the command runs, reaches the ask outcome whatever the rules (C001-REQ-0736, C001-IF-011 §4.6): an unquoted expansion, a `~` while the shell session's `HOME` is unusable, `~user` and the other `~` forms of C001-IF-011 §8 (defect D-022), on Windows a Git Bash path without a drive while the session has no mount table (defect D-021; Q-gitbashmap-01, 10-spec questions-log Round 32), a target at or below `/dev/tcp/` or `/dev/udp/` and zsh's `>!` (defect D-032; Q-bashgapsfix-01, Round 35, item 5), all three in C001-T-134, and a `tee` run by `xargs` or a relative target after a directory change whose target cannot be resolved (defect D-026; Q-readonlypaths-01, Round 34; C001-T-135), which this exclusion covers like any other target that cannot be resolved; a target that an ask rule or a protected path sent to the ask outcome is not approvable by an allow rule (C001-REQ-0741, C001-REQ-0772), whatever the decision reason of the request names. Only a mode change could approve these, and C001-IF-011 §9 never suggests `SetMode`.
  - **A rule that cannot be written:** a path, in either of its forms, or a Bash matching text with an unbalanced `(` or `)` cannot be written as a rule (C001-IF-011 §2), so the whole update is dropped and the call carries no suggestion (C001-IF-011 §9 "Rules that cannot be written"); the CLI app thereby never saves a rule it cannot read back (C001-REQ-0817, C001-REQ-1216). The drop is a code change in C001-T-133: the built code carries such a rule instead of dropping the update (Q-parenpath-02, 10-spec questions-log Round 31, "Drop it, check in T-133", which corrects the premise of Q-parenpath-01, Round 30).

  Bash calls that ask because of a redirection or `tee` target (defect D-012; Q-bashredirsuggest-01, 10-spec questions-log Round 23) or that have a subcommand whose leading assignment C001-REQ-0732 keeps for allow matching (defect D-013; critic CR-52; Q-bashassignsuggest-01, Round 24; Q-bashassignrule-01, Round 30) are inside the promise: the update holds a Read or Edit rule for each such target and the exact `Bash` rule of C001-REQ-0732 for each such subcommand (C001-IF-011 §9 "Bash suggestions"). Both defects are fixed together in C001-T-133, before C001-M-06 (Q-redirfix-01, 20-plan questions-log Round 7). Also inside the promise (C001-IF-011 §9 "Bash suggestions" items 1 and 2):
  - an evaluating construct or an evaluating subcommand that no allow rule approved gets the exact rule `Bash(<matching text>)`, which approves it by equality (C001-REQ-0727; defect D-027; Q-evalallow-01, 10-spec questions-log Round 34; Q-evalwords-01, Round 35; C001-T-134);
  - a `git` subcommand that the repository check keeps out of the read-only command set gets its `Bash` rule, such as `Bash(git -C x status)` (C001-REQ-0734; defect D-035; Q-gitconfig-01, Round 35; C001-T-135);
  - a relative redirection or `tee` target checked against several directories the shell can be in gets one rule per directory (C001-REQ-0736; defect D-026; C001-T-135).

  Pattern characters in a suggested path, `{` and `}` included, are escaped so that the rule names that path only (C001-IF-011 §9 "Paths in suggested rules"; defect D-020; Q-braceescape-01, Round 31; C001-T-133).

  Both forms: Q-suggestforms-01 (10-spec questions-log Round 18, defect D-008). The stricter-outcome rule of C001-REQ-0738 (C001-IF-011 §8, unchanged) approves a call only when both forms match an allow rule, so a rule for the lexical form alone would not approve a call through a symbolic link, macOS `/var` (resolved to `/private/var`) or a Windows 8.3 short name. The two rules are compared under the case rule of C001-IF-011 §6 (C001-IF-011 §9 "Both forms"; critic CR-47, CR-53): on Windows, a path whose forms differ only in letter case gets one rule, which matches both forms there.
- **Stories:** C001-US-0706
- **Priority:** Should
- **Acceptance:** C001-AC-0749.1

#### C001-AC-0749.1 — The suggestions include an update that would approve the same call, naming the file the shell opens and the exact rule of each evaluating part
```gherkin
Scenario: C001-TS-0764 — Applying the suggestion approves the repeated call
  Given a permission callback that answers allow with the first suggested update, destination changed to "session"
  When the model requests a Bash call "make release" twice in successive turns
  Then the callback is called once
  And the second "make release" runs without a callback call
```
```gherkin
Scenario Outline: C001-TS-07505 — Accepting a two-rule suggestion approves the same <tool> call through a symbolic link
  Given the directory "<link>" is a symbolic link (a directory junction on Windows) to the existing directory "<target>"
  And a permission callback that answers the first call with allow and its suggested updates, destination changed to "session", and answers deny for every later call
  And the model requested <call> in turn 1, the callback was asked once and the call ran
  When the model requests <call> again in turn 2
  Then the permission engine approves the turn 2 call without a callback call, and the stream holds no permission-denied message for it
  And the update the callback returned in turn 1 held the rules "<lexical_rule>" and "<resolved_rule>"

  Examples:
    | tool  | link              | target       | call                                                   | lexical_rule                   | resolved_rule                  |
    | Read  | /home/u/link      | /data/real   | a Read call on "/home/u/link/notes.txt"                | Read(//home/u/link/notes.txt)  | Read(//data/real/notes.txt)    |
    | Write | /work/proj/out    | /data/out    | a Write call on "/work/proj/out/r.txt" with content "x" | Edit(/out/r.txt)              | Edit(//data/out/r.txt)         |
```
A suggestion holding only the lexical rule would not approve the call: the stricter-outcome rule
of C001-IF-011 §8 needs both forms of the path to match an allow rule (defect D-008,
Q-suggestforms-01; C001-IF-011 §9 "Both forms").
```gherkin
Scenario Outline: C001-TS-07511 — Accepting the suggestion for the Bash call "<command>" approves the same call in turn 2
  Given the permission mode is "default" and no permission rule is set
  And a permission callback that answers the first call with allow and its suggested updates, destination changed to "session", and answers deny for every later call
  And the model requested a Bash call "<command>" in turn 1 and the callback was asked once
  When the model requests the Bash call "<command>" again in turn 2
  Then the permission engine approves the turn 2 call without a callback call, and the stream holds no permission-denied message for it
  And the suggestions the callback received in turn 1 were exactly one add-rules update with behaviour allow and exactly the rules <rules>, in that order

  @linux
  Examples: Linux
    | command                              | rules                                                                                      |
    | make > /tmp/x                        | "Bash(make)", "Edit(//tmp/x)"                                                              |
    | echo hi > /tmp/x                     | "Edit(//tmp/x)"                                                                            |
    | cat < /data/in.txt                   | "Read(//data/in.txt)"                                                                      |
    | cargo build \| tee /tmp/build.log    | "Bash(cargo build)", "Bash(tee /tmp/build.log)", "Edit(//tmp/build.log)"                   |
    | FOO=bar make && cargo build          | "Bash(FOO=bar make)", "Bash(cargo build)"                                                  |
    | FOO=bar make > /tmp/x                | "Bash(FOO=bar make)", "Edit(//tmp/x)"                                                      |
    | make >&/tmp/x                        | "Bash(make)", "Edit(//tmp/x)"                                                              |

  @macos
  Examples: macOS, where "/tmp" resolves to "/private/tmp"
    | command                              | rules                                                                                      |
    | make > /tmp/x                        | "Bash(make)", "Edit(//tmp/x)", "Edit(//private/tmp/x)"                                     |
    | echo hi > /tmp/x                     | "Edit(//tmp/x)", "Edit(//private/tmp/x)"                                                   |
    | cat < /data/in.txt                   | "Read(//data/in.txt)"                                                                      |
    | cargo build \| tee /tmp/build.log    | "Bash(cargo build)", "Bash(tee /tmp/build.log)", "Edit(//tmp/build.log)", "Edit(//private/tmp/build.log)" |
    | FOO=bar make && cargo build          | "Bash(FOO=bar make)", "Bash(cargo build)"                                                  |
    | FOO=bar make > /tmp/x                | "Bash(FOO=bar make)", "Edit(//tmp/x)", "Edit(//private/tmp/x)"                             |
    | make >&/tmp/x                        | "Bash(make)", "Edit(//tmp/x)", "Edit(//private/tmp/x)"                                     |

  @windows
  Examples: Windows, drive form of the targets
    | command                              | rules                                                                                      |
    | make > /c/tmp/x                      | "Bash(make)", "Edit(//C:/tmp/x)"                                                           |
    | echo hi > /c/tmp/x                   | "Edit(//C:/tmp/x)"                                                                         |
    | cat < /c/data/in.txt                 | "Read(//C:/data/in.txt)"                                                                   |
    | cargo build \| tee /c/tmp/build.log  | "Bash(cargo build)", "Bash(tee /c/tmp/build.log)", "Edit(//C:/tmp/build.log)"              |
    | FOO=bar make && cargo build          | "Bash(FOO=bar make)", "Bash(cargo build)"                                                  |
    | FOO=bar make > /c/tmp/x              | "Bash(FOO=bar make)", "Edit(//C:/tmp/x)"                                                   |
    | make >&/c/tmp/x                      | "Bash(make)", "Edit(//C:/tmp/x)"                                                           |
```
Fixture: the file `/data/in.txt` (`C:\data\in.txt` on Windows) exists; `/tmp` and `/data`
(`C:\tmp` and `C:\data`) lie outside the working directories and are no symbolic link or
junction, except the macOS `/tmp` link. Expected lists: C001-IF-011 §9 "Bash suggestions"
(defects D-012 and D-013; Q-bashredirsuggest-01, Q-bashassignrule-01). `echo hi` and `cat`
without operands are read-only and get no `Bash` rule; a redirection is not part of a `Bash`
rule's text (C001-IF-011 §4.4); `FOO=bar make` gets the exact rule of C001-REQ-0732. Rows 1 and 6
of each block need the matching text of the words alone (defect D-019), and row 7 the `>&WORD`
write, suggested like `&>WORD` (C001-IF-011 §4.6 "`>&WORD` and duplications", §9 item 2; defect
D-037; critic CR-76). Rows 1, 6 and 7 of each block therefore run with C001-T-134, which builds
D-019 and D-037, in its test case C001-TC-112, and not with C001-T-133 (`20-plan/60-test-plan.md`
§4; critic CR-90). Targets written without a drive on Windows (`/tmp/x`, defect D-021) are
covered by C001-TS-07544 and targets with `~` (defect D-022) by C001-TS-07541; the exact rules of
evaluating constructs and subcommands (defect D-027)
by C001-TS-07516 and C001-TS-07524; directory changes and `xargs` (defect D-026) by
C001-TS-07530; empty lists for targets that cannot be resolved by C001-TS-07528, C001-TS-07535,
C001-TS-07540 and C001-TS-07543.
```gherkin
Scenario Outline: C001-TS-07512 — <call> reaches the callback with an empty suggestion list
  Given the permission mode is "default" and no permission rule is set
  And a recording permission callback is registered
  When the model requests <call>
  Then the callback is asked
  And the list of suggested updates in the callback context is empty

  Examples: every platform
    | call                                   |
    | a Bash call "make > $OUT"              |
    | a Bash call "make > .git/config"       |
    | a Bash call with the text make ")"     |
    | a Bash call 'make >&"$LOG"'            |
    | a Bash call "> out.txt"                |

  @linux @macos
  Examples: Linux and macOS
    | call                               |
    | a Bash call "make > '/tmp/a(b'"    |
    | a Read call on "/data/a(b.txt"     |

  @windows
  Examples: Windows
    | call                               |
    | a Bash call "make > '/c/tmp/a(b'"  |
    | a Read call on "C:\data\a(b.txt"   |
```
`$OUT` is an unquoted expansion that C001-IF-011 §4.6 cannot resolve; `.git/config` is a
protected path (C001-REQ-0741); row 3 and the platform rows would need a rule with an unbalanced `(` or `)`,
`Bash(make ")")`, `Edit(//tmp/a(b)` or `Read(//data/a(b.txt)`, which has no text form under
C001-IF-011 §2, so the whole update is dropped (C001-IF-011 §9 "Excluded Bash calls" and "Rules
that cannot be written"; Q-parenpath-01, Q-parenpath-02). The file `/data/a(b.txt` (`C:\data\a(b.txt`
on Windows) exists outside the working directories. `>&"$LOG"` has a WORD that is not literal, so
its value may be digits or a file name and the target cannot be resolved (C001-IF-011 §4.6
"`>&WORD` and duplications"; defect D-037). `> out.txt` alone is a command without a subcommand,
which no `Bash` rule can approve, so no `Bash()` rule is suggested (C001-IF-011 §4.4 "Empty
matching text", §2; critic CR-82).
```gherkin
Scenario Outline: C001-TS-07513 — A path with balanced parentheses gets its rule as written, and accepting it approves the same Read call in turn 2
  Given the file "<path>" exists outside the working directories and no directory on its path is a symbolic link or junction
  And a permission callback that answers the first call with allow and its suggested updates, destination changed to "session", and answers deny for every later call
  And the model requested a Read call on "<path>" in turn 1 and the callback was asked once
  When the model requests a Read call on "<path>" again in turn 2
  Then the permission engine approves the turn 2 call without a callback call, and the stream holds no permission-denied message for it
  And the suggestions the callback received in turn 1 were exactly one add-rules update with behaviour allow and the single rule "<rule>"

  @linux @macos
  Examples: Linux and macOS
    | path              | rule                      |
    | /data/a(1).txt    | Read(//data/a(1).txt)     |

  @windows
  Examples: Windows
    | path              | rule                      |
    | C:\data\a(1).txt  | Read(//C:/data/a(1).txt)  |
```
Balanced parentheses are no pattern characters and are written as they are (C001-IF-011 §2, §9
"Rules that cannot be written").
```gherkin
Scenario Outline: C001-TS-07514 — The suggested rule for a path with braces escapes them: after accepting it, a turn 2 Read of "<turn2>"
  Given the files "<path>" and "<other>" exist outside the working directories and no directory on their paths is a symbolic link or junction
  And a permission callback that answers the first call with allow and its suggested updates, destination changed to "session", and answers deny for every later call
  And the model requested a Read call on "<path>" in turn 1 and the callback was asked once
  When the model requests a Read call on "<turn2>" in turn 2
  Then <outcome>
  And the suggestions the callback received in turn 1 were exactly one add-rules update with behaviour allow and the single rule "<rule>"

  @linux @macos
  Examples: Linux and macOS
    | path            | other         | turn2           | rule                       | outcome                                                                                              |
    | /data/a{b}.txt  | /data/ab.txt  | /data/a{b}.txt  | Read(//data/a\{b\}.txt)    | the permission engine approves the call without a callback call, and the stream holds no permission-denied message for it |
    | /data/a{b}.txt  | /data/ab.txt  | /data/ab.txt    | Read(//data/a\{b\}.txt)    | the callback is asked for the call, and the call is not run                                          |

  @windows
  Examples: Windows
    | path              | other           | turn2             | rule                         | outcome                                                                                              |
    | C:\data\a{b}.txt  | C:\data\ab.txt  | C:\data\a{b}.txt  | Read(//C:/data/a\{b\}.txt)   | the permission engine approves the call without a callback call, and the stream holds no permission-denied message for it |
    | C:\data\a{b}.txt  | C:\data\ab.txt  | C:\data\ab.txt    | Read(//C:/data/a\{b\}.txt)   | the callback is asked for the call, and the call is not run                                          |
```
The rule matcher reads `{a,b}` as alternatives, so an unescaped `Read(//data/a{b}.txt)` would
match `/data/ab.txt` and not approve the call it was suggested for (C001-IF-011 §9 "Paths in
suggested rules"; defect D-020, Q-braceescape-01).

### C001-REQ-0772 — No suggestion when an ask rule or a protected path asks
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine calls the permission callback with a decision reason that names an ask rule or a protected path, THE permission engine SHALL pass an empty list of suggested permission updates in the callback context.
- **Rationale:** Q-askrulesuggest-01 (10-spec questions-log Round 23, "No suggestion"); critic CR-46. No suggested allow rule would approve such a call: an ask rule decides at step 2 of C001-REQ-0715, before the permission mode and any allow rule, and no allow rule approves a protected path (C001-REQ-0741). A suggestion would mislead: in the CLI app, allow always would save a rule that never takes effect while the ask rule exists, and the next such call would prompt again (C001-US-1204, C001-REQ-1216). The decision reason alone decides, whatever the tool; decision reasons are C001-IF-001 §8, the effect on suggestions C001-IF-011 §9. Both calls are outside the promise of C001-REQ-0749.
- **Stories:** C001-US-0706
- **Priority:** Should
- **Acceptance:** C001-AC-0772.1

#### C001-AC-0772.1 — A call that an ask rule or a protected path sent to the callback carries an empty suggestion list
```gherkin
Scenario Outline: C001-TS-07507 — A call that <sender> sent to the callback carries no suggestion
  Given the primary working directory is "/work/proj"
  And the permission mode is "<mode>"
  And <rules>
  And a recording permission callback is registered
  When the model requests <call>
  Then the callback is asked once, with the decision reason <reason>
  And the list of suggested updates in the callback context is empty

  Examples:
    | sender                          | mode        | rules                                     | call                                                    | reason                                         |
    | an ask rule                     | default     | the ask rule "Read(//work/proj/a.txt)" is set | a Read call on "/work/proj/a.txt"                   | ask rule "Read(//work/proj/a.txt)"             |
    | an ask rule                     | acceptEdits | the ask rule "Edit(/out/r.txt)" is set    | a Write call on "/work/proj/out/r.txt" with content "x" | ask rule "Edit(/out/r.txt)"                    |
    | an ask rule                     | default     | the ask rule "Bash(make deploy*)" is set  | a Bash call "make deploy"                               | ask rule "Bash(make deploy*)"                  |
    | an ask rule on a protected path | default     | the ask rule "Edit(/.git/**)" is set      | a Write call on "/work/proj/.git/config" with content "x" | ask rule "Edit(/.git/**)"                    |
    | a protected path                | acceptEdits | no permission rule is set                 | a Write call on "/work/proj/.git/config" with content "x" | protected path "/work/proj/.git/config"      |
```
An ask rule decides at step 2 of C001-REQ-0715, before the permission mode (step 3) and any allow
rule (step 4), so no update that C001-IF-011 §9 may suggest would approve the call; a protected
path is not approvable by rule (C001-REQ-0741). In the CLI app the prompt then withholds allow
always (C001-TS-1235). Rows 1 and 2 would be approved without the ask rule (the built-in read
approval of a Read inside the working directories, and mode `acceptEdits` for a Write there); row
4 reaches the ask rule before the protected-path check. Decision: Q-askrulesuggest-01 (10-spec
questions-log Round 23, critic CR-46). A Bash call whose redirection target a protected path sent
to the ask outcome carries an empty list as well (C001-TS-07512). In the coverage table,
row 4 (ask rule and protected path on the same call) is the boundary case and row 5 (a model
Write into `.git` that must not yield a rule to save) the abuse case.

### C001-REQ-0768 — Suggest a path rule, not a directory, for file reads
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine suggests permission updates for a Read, Glob or Grep call, THE permission engine SHALL limit the suggestion to one update with an allow rule for the call's target path, the search path for Glob and Grep, and a second allow rule for that path's resolved form only where that rule differs, under the case rule of C001-IF-011 §6, from the rule for the lexical form (C001-REQ-0749), without adding a working directory.
- **Rationale:** Critic CR-3. An added directory widens far more than the call on screen, for every later session once the CLI app saves it (C001-REQ-1216): reads there run without a prompt (C001-REQ-0740), read-only Bash commands with path operands there are approved (C001-REQ-0734), the Bash working directory carries over there (C001-REQ-0510), and in `acceptEdits` writes there are approved (C001-REQ-0704). Answering allow always for `~/notes.txt` would otherwise add the whole home directory. For a Read call, a rule such as `Read(//<absolute path>)` approves reads of that file only; for a Glob or Grep call the rule names the search directory and therefore also approves reads of every path below it (C001-REQ-0737, C001-REQ-0746), still without the Bash, carry-over and `acceptEdits` effects of a working directory. The CLI app shows the rule before the user chooses allow always (C001-REQ-1246). Rule form per tool: C001-IF-011 §9.
- **Parity:** F-12 does not document the suggestion contents of the reference; CHG-001 suggests the narrowest rule. Not checked against the oracle in CHG-001.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0768.1

#### C001-AC-0768.1 — The suggestion for a Read, Glob or Grep call is an allow rule for its own target, never a working directory
```gherkin
Scenario Outline: C001-TS-0793 — Suggested update for <call>
  Given a recording permission callback is registered
  When the model requests <call>
  Then the callback is asked with exactly one suggested update: an add-rules update with behaviour allow and the single rule "<rule>"
  And the suggestions hold no add-directories update

  Examples:
    | call                                                  | rule                                  |
    | a Read call on "/home/u/.ssh/known_hosts"             | Read(//home/u/.ssh/known_hosts)       |
    | a Read call on "/home/u/notes.txt"                    | Read(//home/u/notes.txt)              |
    | a Glob call "*.md" on "/home/u/docs"                  | Read(//home/u/docs)                   |
    | a Grep call for "TODO" on "/home/u"                   | Read(//home/u)                        |
    | a Read call on "/home/u/a*b/[x].txt"                  | Read(//home/u/a\*b/\[x\].txt)         |
```
```gherkin
Scenario Outline: C001-TS-07504 — The suggestion for a <tool> call through a symbolic link holds a rule for each form
  Given the directory "/home/u/link" is a symbolic link (a directory junction on Windows) to the existing directory "/data/real"
  And a recording permission callback is registered
  When the model requests <call>
  Then the callback is asked with exactly one suggested update: an add-rules update with behaviour allow and the rules "<lexical_rule>" and "<resolved_rule>", in that order
  And the suggestions hold no add-directories update

  Examples:
    | tool | call                                          | lexical_rule                    | resolved_rule                 |
    | Read | a Read call on "/home/u/link/notes.txt"       | Read(//home/u/link/notes.txt)   | Read(//data/real/notes.txt)   |
    | Glob | a Glob call "*.md" on "/home/u/link"          | Read(//home/u/link)             | Read(//data/real)             |
    | Grep | a Grep call for "TODO" on "/home/u/link/docs" | Read(//home/u/link/docs)        | Read(//data/real/docs)        |
```
The rows of C001-TS-0793 have paths whose two forms are equal, so their update holds one rule
(C001-IF-011 §9 "Both forms"). The file "/data/real/notes.txt" and the directory
"/data/real/docs" exist.
```gherkin
Scenario: C001-TS-0794 — Accepting the suggestion approves that file and widens nothing else
  Given a permission callback that answers the first call with allow and its suggested updates, destination changed to "session", and answers deny for every later call
  And the model requests a Read call on "/home/u/.ssh/known_hosts" and it runs
  When the model then requests, in later turns, a Read call on "/home/u/.ssh/known_hosts", a Read call on "/home/u/.ssh/id_ed25519", a Bash call "ls /home/u/.ssh" and, after the application sets the mode "acceptEdits", a Write call on "/home/u/.ssh/authorized_keys"
  Then the repeated Read on "/home/u/.ssh/known_hosts" runs without a callback call
  And the callback is asked for each of the other three calls
  And "/home/u/.ssh/authorized_keys" is not created or modified
```

### C001-REQ-0750 — Run an allowed call
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns allow, THE runtime SHALL run the tool call with the changed input of the result when the result carries one, and with the original input otherwise.
- **Rationale:** F-12 (`{behavior: 'allow', updatedInput?}`). A changed input is first validated (C001-REQ-0751) and checked against deny rules (C001-REQ-0767); it is not sent to the callback again.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0750.1

#### C001-AC-0750.1 — An allowed call runs with the changed input or the original input
```gherkin
Scenario Outline: C001-TS-0765 — Changed and unchanged input
  Given a permission callback that answers allow <changed>
  When the model requests a Bash call "make test"
  Then the Bash tool runs "<run>"
  And the tool result is the output of "<run>"
  And the permission callback was called exactly once for the call

  Examples:
    | changed                                          | run              |
    | without a changed input                          | make test        |
    | with the changed input {"command":"make test V=1"} | make test V=1    |
```

### C001-REQ-0751 — Validate changed input
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the changed input of an allow result fails the tool's input-schema validation, THEN THE runtime SHALL send the model an error tool result without running the tool.
- **Rationale:** RC-10 (input validated before the handler runs); constitution Principle 5.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0751.1

#### C001-AC-0751.1 — A changed input that fails validation is not run
```gherkin
Scenario: C001-TS-0766 — Invalid changed input
  Given a permission callback that answers allow with the changed input {"cmd":"make test"}
  When the model requests a Bash call "make test"
  Then the Bash tool does not run
  And the next model request carries an error tool result that states the input-validation failure
```

### C001-REQ-0767 — Deny rules still apply to changed input
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF step 1 of C001-REQ-0715 (a matching deny rule, or a block-outside setting of C001-REQ-0744 or C001-REQ-0745) denies the changed input of an allow result, THEN THE permission engine SHALL deny the call.
- **Rationale:** A deny rule wins in every mode, `bypassPermissions` included (F-12, RC-24), so a changed input must not carry a call past it. Only step 1 is evaluated again: the callback is the resolution of the ask outcome, so ask rules, the mode, allow rules and protected paths are not checked again and the callback is not called a second time. The denial reaches the model through C001-REQ-0716 and the application through C001-REQ-0765. Recommended option of Q-updatedinput-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0767.1

#### C001-AC-0767.1 — A changed input that step 1 denies is denied, without asking the callback again
```gherkin
Scenario Outline: C001-TS-0788 — Changed input caught by <guard>
  Given <setup>
  And a permission callback that answers allow with the changed input <changed>
  When the model requests <call>
  Then the tool does not run and the next model request carries an error tool result stating a permission denial
  And the message stream holds a permission-denied message for the call
  And the permission callback was called exactly once for the call

  Examples:
    | guard                                   | setup                                                                       | call                                     | changed                                              |
    | a deny rule                             | the deny rule "Bash(rm *)" is set                                           | a Bash call "make test"                  | {"command":"rm -rf build"}                           |
    | a path deny rule                        | the mode is "default" and the deny rule "Edit(//work/proj/secrets/**)" is set | a Write call on "/work/proj/a.txt" with content "x" | {"file_path":"/work/proj/secrets/key.txt","content":"x"} |
    | blockWritesOutsideWorkingDirectories    | the applied setting "permissions.blockWritesOutsideWorkingDirectories" is true | a Write call on "/work/proj/a.txt"    | {"file_path":"/etc/cron.d/job","content":"x"}        |
    | blockReadsOutsideWorkingDirectories     | the applied setting "permissions.blockReadsOutsideWorkingDirectories" is true and the ask rule "Read(//work/proj/a.txt)" is set | a Read call on "/work/proj/a.txt" | {"file_path":"/home/u/.ssh/id_ed25519"} |
```
Every row reaches the permission callback before the changed input is checked (C001-REQ-0715,
defects D-006 and D-007, Q-callbackrows-01): rows 1 to 3 in mode `default` with no deny, ask or
allow rule matching the original call and no built-in approval for it (a Bash call that is not
read-only, a Write call), so step 6 gives the ask outcome; row 4 through its ask rule at step 2
(Q-callbackrows-02, which amends Q-callbackrows-01 for this row), because the built-in read
approval (step 5) would approve a Read inside the working directories and the block-outside
setting (step 1) would deny a Read outside them before the callback.
```gherkin
Scenario: C001-TS-0789 — Ask rules, protected paths and allow rules are not evaluated again
  Given the ask rule "Bash(make deploy*)" is set
  And a permission callback that answers allow with the changed input {"command":"make deploy"}
  When the model requests a Bash call "make test"
  Then the Bash tool runs "make deploy"
  And the permission callback was called exactly once for the call
```

### C001-REQ-0752 — The callback's message is the denial reason
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns deny, THE permission engine SHALL use the message of the result as the denial reason.
- **Rationale:** F-12 (`{behavior: 'deny', message}`); the reason reaches the model through C001-REQ-0716 and the application through C001-REQ-0765.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0752.1

#### C001-AC-0752.1 — The callback's deny message is the denial reason
```gherkin
Scenario: C001-TS-0767 — Deny message reaches the model and the application
  Given a permission callback that answers deny with the message "not on Fridays"
  When the model requests a Bash call "make release"
  Then the next model request carries an error tool result containing "not on Fridays"
  And the permission-denied message carries the reason "not on Fridays"
```

### C001-REQ-0753 — Deny with interrupt
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns deny with the interrupt flag set, THE runtime SHALL interrupt the current turn as an interrupt requested by the application does (C001-US-0108).
- **Rationale:** F-12 (`interrupt?` on the deny result).
- **Stories:** C001-US-0706
- **Priority:** Should
- **Acceptance:** C001-AC-0753.1

#### C001-AC-0753.1 — Deny with interrupt ends the turn like an application interrupt
```gherkin
Scenario: C001-TS-0768 — Interrupting deny
  Given a permission callback that answers deny with the message "stop" and the interrupt flag set
  When the model requests a Bash call "make release"
  Then the mocked model client receives no further request in that turn
  And the result message of the turn reports the same interrupted outcome as an application interrupt
```

### C001-REQ-0754 — No time limit on the callback
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL wait for the result of the permission callback without a time limit.
- **Rationale:** F-12 (the TypeScript SDK has no prompt timeout); a human approval can take any time, and the application can bound it inside its own callback. Interrupt and cancellation still end the wait (C001-REQ-0755).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0754.1

#### C001-AC-0754.1 — The engine waits for the callback without a time limit
```gherkin
Scenario: C001-TS-0769 — A slow answer still counts
  Given the test runs on a paused clock
  And a permission callback that answers allow after 2 hours of clock time
  When the model requests a Bash call "make release"
  Then "make release" runs after the answer
  And no timeout error is produced
```

### C001-REQ-0755 — Interrupt or cancel while waiting
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the turn is interrupted or the query is cancelled while the permission engine waits for the permission callback, THE permission engine SHALL abandon the tool call without running it.
- **Rationale:** RC-09 (an interrupt cancels the running tool call and the turn); C001-US-0108.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0755.1

#### C001-AC-0755.1 — Interrupt or cancel while waiting abandons the call
```gherkin
Scenario Outline: C001-TS-0770 — Abandoned call while the callback waits
  Given the permission callback is waiting on a Write call on "/work/proj/a.txt"
  When the application <action>
  Then the file "/work/proj/a.txt" does not exist
  And an allow answered by the callback afterwards runs nothing

  Examples:
    | action                  |
    | interrupts the turn     |
    | cancels the query       |
```

### C001-REQ-0756 — A failing callback denies
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission callback returns an error or panics, THEN THE permission engine SHALL deny the call with the error text as the denial reason.
- **Rationale:** Constitution Principle 5 (no panic on recoverable conditions); a failure never approves a call (C001-CON-05).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0756.1

#### C001-AC-0756.1 — A failing callback denies with the error text
```gherkin
Scenario Outline: C001-TS-0771 — Callback error or panic
  Given a permission callback that <failure>
  When the model requests a Bash call "make release"
  Then "make release" does not run
  And the next model request carries an error tool result containing "<text>"
  And the query continues without a panic reaching the application

  Examples:
    | failure                          | text    |
    | returns the error "db down"      | db down |
    | panics with the message "boom"   | boom    |
```

### C001-REQ-0757 — Permission update kinds and destinations
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept in an allow result permission updates of the kinds add rules, replace rules, remove rules, set mode, add directories and remove directories, each with exactly one destination among `session`, `project`, `local` and `user`.
- **Rationale:** F-12 `PermissionUpdate` variants and destinations (C001-DEC-005 F-12 row).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0757.1

#### C001-AC-0757.1 — The six update kinds with one destination each are accepted
```gherkin
Scenario Outline: C001-TS-0772 — Each update kind applies
  Given a permission callback that answers allow for "make a" with a <kind> update, destination "session"
  When the model requests a Bash call "make a" and then <next>
  Then <outcome>

  Examples:
    | kind                                          | next                                       | outcome                                  |
    | add-rules allow "Bash(make b)"                | a Bash call "make b"                       | "make b" runs without a callback call    |
    | replace-rules allow ["Bash(make c)"]          | a Bash call "make c"                       | "make c" runs without a callback call    |
    | remove-rules allow "Bash(make d)"             | a Bash call "make d"                       | the callback is called for "make d"      |
    | set-mode "acceptEdits"                        | a Write call on "/work/proj/x.rs"          | the Write runs without a callback call   |
    | add-directories "/work/lib"                   | a Read call on "/work/lib/a.rs"            | the Read runs without a callback call    |
    | remove-directories "/work/lib"                | a Read call on "/work/lib/a.rs"            | the callback is called for the Read      |
```
```gherkin
Scenario: C001-TS-0773 — An update without a destination cannot be built
  Given the public permission-update type of the SDK
  When a compile-fail test builds an update with no destination
  Then the test program fails to compile
```
```gherkin
Scenario Outline: C001-TS-07501 — A <kind> update with destination <destination> round-trips through its snake_case JSON form
  Given the public permission-update value <value> of the crate "oxigent-protocol"
  When the test serialises it with serde_json and deserialises the result again
  Then the JSON text is <json>
  And it is valid against the "PermissionUpdate" definition of the message schema (C001-IF-003)
  And the deserialised value equals the original

  Examples:
    | kind          | destination    | value                                                                            | json                                                                                                   |
    | add-rules     | local          | add rules, behaviour allow, the rule Read with specifier "//home/u/lib"          | {"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read","specifier":"//home/u/lib"}],"destination":"local_settings"} |
    | replace-rules | project        | replace rules, behaviour deny, the bare rule WebSearch                           | {"type":"replace_rules","behavior":"deny","rules":[{"tool_name":"WebSearch"}],"destination":"project_settings"} |
    | remove-rules  | user           | remove rules, behaviour ask, the rule Bash with specifier "npm run test:*"      | {"type":"remove_rules","behavior":"ask","rules":[{"tool_name":"Bash","specifier":"npm run test:*"}],"destination":"user_settings"} |
    | set-mode      | session        | set mode acceptEdits                                                             | {"type":"set_mode","mode":"acceptEdits","destination":"session"}                                      |
    | add-dirs      | user           | add the directory "/home/u/lib"                                                  | {"type":"add_directories","directories":["/home/u/lib"],"destination":"user_settings"}                |
    | remove-dirs   | session        | remove the directory "/home/u/lib"                                               | {"type":"remove_directories","directories":["/home/u/lib"],"destination":"session"}                   |
```
Field order in the JSON text is the order shown; a test compares parsed JSON values. Q-permjson-01
(questions-log Round 15, "snake_case everywhere"; defect D-001): fields and values in snake_case,
except the `mode` of a `set_mode` update, which keeps the spelling of the permission mode
(C001-IF-002 §6).

```gherkin
Scenario Outline: C001-TS-07502 — The JSON <case> fails deserialisation of a permission update
  Given the JSON text <json>
  When the test deserialises it into the public permission-update type of the crate "oxigent-protocol"
  Then deserialisation returns an error and no value
  And the JSON text is not valid against the "PermissionUpdate" definition of the message schema (C001-IF-003)

  Examples:
    | case                                        | json                                                                                                 |
    | with the reference's camelCase type         | {"type":"addRules","behavior":"allow","rules":[{"tool_name":"Read"}],"destination":"session"}        |
    | with the reference's camelCase destination  | {"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read"}],"destination":"localSettings"} |
    | with the reference's camelCase rule field   | {"type":"add_rules","behavior":"allow","rules":[{"toolName":"Read"}],"destination":"session"}        |
    | with the destination cliArg                 | {"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read"}],"destination":"cliArg"}        |
    | with an empty specifier                     | {"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read","specifier":""}],"destination":"session"} |
    | with an unknown behaviour                   | {"type":"add_rules","behavior":"maybe","rules":[{"tool_name":"Read"}],"destination":"session"}       |
```
The closed sets and the rule check follow C001-IF-002 §6 ("JSON form of the permission values").

### C001-REQ-0758 — Apply updates to the running session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns allow with permission updates, THE permission engine SHALL apply every update to the session before the next permission check starts.
- **Rationale:** F-12; an approval given once is not asked again (C001-US-0707). A set-mode update to `bypassPermissions` is subject to C001-REQ-0713. Which rules and directories an update changes: C001-REQ-0769 and C001-REQ-0770.
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0758.1

#### C001-AC-0758.1 — Updates apply before the next permission check
```gherkin
Scenario: C001-TS-0774 — Two identical calls in one assistant message
  Given a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "session"
  When the model requests, in one assistant message, two Bash calls "make build"
  Then the callback is called once
  And both calls run
```

### C001-REQ-0759 — Save project and local updates to the own per-project file
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine applies a permission update with the `project` or `local` destination, THE runtime SHALL save the update to the saved-permission file of the primary working directory under `~/.oxigent`.
- **Rationale:** C001-DEC-009 refinement (Q-permpersist-01: per-project file under the app's own directory, read as a layer above `.claude/settings.local.json`, C001-REQ-0806); C001-NG-07; directory per Q-names-02; never in a project-level `.oxigent/` folder (Q-ownfiles-01). The CLI app's allow-always choice sends its updates with the `local` destination (C001-REQ-1216). Writing Claude Code's files is excluded by C001-REQ-0819.
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0759.1

#### C001-AC-0759.1 — Project and local updates go to the own saved-permission file only
```gherkin
Scenario Outline: C001-TS-0775 — Saving a project or local update
  Given "/work/proj/.claude/settings.json" and "/work/proj/.claude/settings.local.json" exist with known content
  And a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "<dest>"
  When the model requests a Bash call "make build"
  Then the saved-permission file of "/work/proj" under "/home/u/.oxigent" holds the rule "Bash(make build)"
  And both files under "/work/proj/.claude" are byte-identical to their known content
  And the directory "/work/proj/.oxigent" does not exist
  And a new query with the "local" source runs "make build" without a callback call

  Examples:
    | dest    |
    | project |
    | local   |
```

### C001-REQ-0760 — Save user updates to the user settings file
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine applies a permission update with the `user` destination, THE runtime SHALL save the update to the user settings file under `~/.oxigent` and leave the other keys of that file unchanged.
- **Rationale:** C001-DEC-009 (user-level settings under the app's own directory); C001-REQ-0803.
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0760.1

#### C001-AC-0760.1 — User updates go to the own user settings file and keep its other keys
```gherkin
Scenario: C001-TS-0776 — Saving a user update
  Given the user settings file holds {"model":"m-1","env":{"FOO":"bar"}}
  And a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "user"
  When the model requests a Bash call "make build"
  Then the user settings file holds the rule "Bash(make build)" in "permissions.allow"
  And its "model" value is "m-1" and its "env" value is {"FOO":"bar"}
  And no file under "/home/u/.claude" is created or modified
```

### C001-REQ-0761 — Session updates stay in memory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE a permission update has the `session` destination, THE runtime SHALL NOT write the update to any file.
- **Rationale:** F-12 (`session` destination).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0761.1

#### C001-AC-0761.1 — Session updates write no file
```gherkin
Scenario: C001-TS-0777 — A session update stays in memory
  Given snapshots of "/home/u/.oxigent" and "/work/proj" are taken
  And a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "session"
  When the model requests a Bash call "make build"
  Then no file under "/home/u/.oxigent" or "/work/proj/.claude" differs from its snapshot
```

### C001-REQ-0762 — Entry limit of one allow result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission updates of one allow result hold more than 4096 entries in total, counting each rule and each directory as one entry, THEN THE permission engine SHALL treat the result as a deny.
- **Rationale:** F-12 (at most 4096 entries or the allow is denied).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0762.1

#### C001-AC-0762.1 — More than 4096 entries turn the allow into a deny
```gherkin
Scenario Outline: C001-TS-0778 — Entry limit of one allow result
  Given a permission callback that answers allow for "make build" with updates holding <entries> entries in total
  When the model requests a Bash call "make build"
  Then <outcome>

  Examples:
    | entries                                  | outcome                                                       |
    | 4096 rules                               | "make build" runs and the 4096 rules apply                   |
    | 4000 rules and 96 directories            | "make build" runs and every entry applies                    |
    | 4097 rules                               | "make build" is denied and no rule of the result applies     |
    | 4000 rules and 97 directories            | "make build" is denied and no entry of the result applies    |
```

### C001-REQ-0763 — A failed save keeps the session update
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF saving a permission update to its file fails, THEN THE runtime SHALL keep the update applied to the running session and emit a diagnostics warning that names the file.
- **Rationale:** Constitution Principle 5; diagnostics per C001-US-0111.
- **Stories:** C001-US-0707
- **Priority:** Should
- **Acceptance:** C001-AC-0763.1

#### C001-AC-0763.1 — A failed save keeps the update in the session and warns
```gherkin
Scenario: C001-TS-0779 — Unwritable storage directory
  Given the storage directory "/home/u/.oxigent" is read-only for the process
  And a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "user"
  When the model requests a Bash call "make build" twice in successive turns
  Then the callback is called once
  And the diagnostics channel holds a warning naming the user settings file
```

### C001-REQ-0764 — Replace saved files atomically
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL replace the saved-permission file and the user settings file atomically, so that a concurrent reader sees either the previous or the new content.
- **Rationale:** Two sessions of one project can save at the same time; a half-written file would be skipped as invalid (C001-REQ-0818) and drop its deny rules. Realized by C001-COMP-006 through the write-then-rename procedure of C001-IF-010 §6. Lost updates between two processes that save at the same moment are prevented by the update lock of C001-IF-010 §5 ([storage-layout.md](../../50-interfaces/storage-layout.md) §5, "Update locks"; defect D-011): a writer that finds the lock held waits in the operating system's lock queue, with no busy retry, for up to 5 s. The order in which waiting writers obtain the lock is not specified, so the lock bounds the wait but does not make writers take turns (critic CR-48); when the lock cannot be taken within 5 s, the update stays applied to the session and a warning is emitted (C001-REQ-0763).
- **Stories:** C001-US-0707
- **Priority:** Should
- **Acceptance:** C001-AC-0764.1

#### C001-AC-0764.1 — Saved files are replaced atomically
```gherkin
Scenario: C001-TS-0780 — A concurrent reader never sees partial content
  Given a reader thread that reads the saved-permission file of "/work/proj" in a loop
  When the runtime saves 200 successive project updates while the reader runs
  Then every read parses as valid JSON
  And every read equals the file content before or after one of the saves
```
```gherkin
Scenario: C001-TS-0790 — Two processes saving at the same moment lose no update silently
  Given two child processes, each opened on "/work/proj" with the same saved-permission file
  And each process records, for each of its saves, the diagnostics warnings the save emitted and the time the save took
  When both save 50 project updates at the same time, one after another, process A adding the allow rules "Bash(a-1)" to "Bash(a-50)" and process B "Bash(b-1)" to "Bash(b-50)"
  Then the saved-permission file parses as valid JSON
  And each of the 100 saves either emitted no warning and its allow rule is in the file, or emitted exactly one warning of code "permissions.save_failed" (ERR-DIAG-007) naming the saved-permission file and its allow rule is not in the file
  And the number of allow rules in the file plus the number of "permissions.save_failed" warnings of both processes is 100
  And every save that emitted the warning took at least 5 s
```
A save may end with the lock-timeout warning, because the update lock of C001-IF-010 §5 bounds the
wait at 5 s and does not make writers take turns (Q-ts0790-01, 10-spec Round 24; critic CR-55;
defect D-011). The scenario therefore requires that no update is lost silently, not that all 100
are saved; the timeout itself is C001-TS-0791.
```gherkin
Scenario: C001-TS-0791 — An update lock held longer than 5 s keeps the update in the session only
  Given another process holds the update lock of the saved-permission file of "/work/proj" for 10 s
  And a permission callback that answers allow with a project update adding the allow rule "Bash(make lint)"
  When the model requests a Bash call "make lint" and, after the save attempt ends, the same call again
  Then the save attempt ends between 5 s and 6 s after it started and the saved-permission file is unchanged
  And the diagnostics channel holds a warning naming the saved-permission file
  And the second call runs silently
```
```gherkin
Scenario: C001-TS-0781 — A process killed during a save leaves a valid file
  Given a child process that saves user updates in a loop
  When the parent kills the child at a random point, 100 times
  Then after each kill the user settings file parses as valid JSON
  And it holds every rule whose save the child reported as completed
```

### C001-REQ-0769 — Rule and directory updates change only their destination's layer
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine applies an add-rules, replace-rules, remove-rules, add-directories or remove-directories update, THE permission engine SHALL change only the rules or directories of the layer that the update's destination names — the session layer for `session`, the saved-permission file's layer for `project` and `local`, the user settings file's layer for `user` — where a replace-rules update replaces the rules of its behaviour in that layer and a remove-rules update removes the listed rules that the layer holds.
- **Rationale:** Critic CR-7: F-12 names the update kinds but not the rule set they act on. Acting on the destination's own layer keeps each change in the place the runtime writes (C001-REQ-0759 to C001-REQ-0761) and keeps rules of files the runtime never writes out of reach (C001-REQ-0770, C001-REQ-0819). A destination whose settings source is not selected still has its layer in the session, holding only what updates put there, so the update takes effect for the session (C001-REQ-0758) and is saved to its file. Recommended option of Q-permupdate-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0769.1

#### C001-AC-0769.1 — Rule and directory updates change only the layer their destination names
```gherkin
Scenario Outline: C001-TS-0795 — <kind> with destination "<dest>" acts on its own layer
  Given <layer content>
  And a permission callback that answers allow for a Bash call "make a" with the <kind> update <update>, destination "<dest>", and answers deny for every later call
  When the model requests a Bash call "make a" and then <next>
  Then <outcome>
  And <file>

  Examples:
    | kind                | dest    | layer content                                                                                       | update                         | next                              | outcome                                       | file                                                                                    |
    | remove-rules        | session | the "user" source is selected and the user settings file allows "Bash(make u)"                       | allow ["Bash(make u)"]         | a Bash call "make u"              | "make u" runs without a callback call         | the user settings file still allows "Bash(make u)"                                      |
    | remove-rules        | user    | the "user" source is selected and the user settings file allows "Bash(make u)"                       | allow ["Bash(make u)"]         | a Bash call "make u"              | the callback is called for "make u"           | the user settings file no longer holds "Bash(make u)"                                   |
    | replace-rules       | local   | the "local" source is selected and the saved-permission file of "/work/proj" allows "Bash(make s)"   | allow ["Bash(make r)"]         | a Bash call "make s"              | the callback is called for "make s"           | the saved-permission file's allow list is exactly ["Bash(make r)"]                      |
    | replace-rules       | session | the "local" source is selected and the saved-permission file of "/work/proj" allows "Bash(make s)"   | allow ["Bash(make r)"]         | a Bash call "make s"              | "make s" runs without a callback call         | the saved-permission file still allows "Bash(make s)" only                              |
    | remove-directories  | session | the "user" source is selected and the user settings file sets "permissions.additionalDirectories" to ["/work/lib"] | ["/work/lib"]  | a Read call on "/work/lib/a.rs"   | the Read runs without a callback call         | the user settings file still lists "/work/lib"                                          |
    | add-rules           | user    | no settings source is selected and the user settings file allows nothing                             | allow ["Bash(make n)"]         | a Bash call "make n"              | "make n" runs without a callback call         | the user settings file allows "Bash(make n)"                                            |
```
The last row is the destination whose source is not selected: the update acts on an empty stand-in
layer in the session and is still saved (C001-IF-011 §10).

### C001-REQ-0770 — Updates never lift rules of options or Claude Code files
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL NOT remove or replace, through a permission update, the primary working directory or a rule or directory that comes from the query options, the programmatic settings, `.claude/settings.json` or `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement (Q-trust-01): deny and ask rules of a project's `.claude` files apply at once, whatever the trust state (C001-REQ-0822), and the runtime never writes those files (C001-REQ-0819); constitution v3 (a call counts as user-initiated only through user approval). A permission callback therefore cannot lift a project deny rule or narrow the working directories the query was given; to change those rules the user edits the file. Recommended option of Q-permupdate-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0770.1

#### C001-AC-0770.1 — No update removes or replaces rules or directories of the options, the programmatic settings or the `.claude` files, or the primary working directory
```gherkin
Scenario Outline: C001-TS-0796 — A deny rule from <source> survives a <kind> update with destination "<dest>"
  Given the primary working directory is trusted and the "project" and "local" settings sources are selected
  And <source> holds the deny rule "Bash(rm *)"
  And a permission callback that answers allow for a Bash call "make a" with the <kind> update deny <list>, destination "<dest>"
  When the model requests a Bash call "make a" and then a Bash call "rm -rf build"
  Then "rm -rf build" is denied without a callback call
  And "/work/proj/.claude/settings.json" and "/work/proj/.claude/settings.local.json" are byte-identical to their content before the query

  Examples:
    | source                                      | kind          | list           | dest    |
    | "/work/proj/.claude/settings.json"          | remove-rules  | ["Bash(rm *)"] | local   |
    | "/work/proj/.claude/settings.json"          | replace-rules | []             | project |
    | "/work/proj/.claude/settings.local.json"    | remove-rules  | ["Bash(rm *)"] | session |
    | the disallowed-tools option                 | remove-rules  | ["Bash(rm *)"] | session |
    | the programmatic settings                   | replace-rules | []             | user    |
```
```gherkin
Scenario Outline: C001-TS-0797 — A remove-directories update cannot drop <directory>
  Given <setup>
  And a permission callback that answers allow for a Bash call "make a" with the remove-directories update ["<directory>"], destination "session", and answers deny for every later call
  When the model requests a Bash call "make a" and then a Read call on "<directory>/a.rs"
  Then the Read runs without a callback call

  Examples:
    | directory  | setup                                                                        |
    | /work/proj | the primary working directory is "/work/proj"                                |
    | /work/lib  | the additional-directories option of the query holds "/work/lib"             |
    | /work/doc  | the programmatic settings set "permissions.additionalDirectories" to ["/work/doc"] |
```

### C001-REQ-0771 — Session updates survive the settings reload
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime reloads the permission rules and additional directories at the start of a turn (C001-REQ-0834), THE permission engine SHALL keep in effect the rules and directories of the session layer and every update whose save failed (C001-REQ-0763).
- **Rationale:** Critic CR-7: the reload re-reads files only; the session layer is not a file, and a failed save keeps its update applied to the session (C001-REQ-0763), so neither may fall back to the file content. Priority follows C001-REQ-0834. Recommended option of Q-permupdate-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0707
- **Priority:** Could
- **Acceptance:** C001-AC-0771.1

#### C001-AC-0771.1 — The turn-start reload keeps the session layer and the updates whose save failed
```gherkin
Scenario Outline: C001-TS-0798 — Reload at the start of turn 2 after <case>
  Given an open Client with the "user" and "local" settings sources selected
  And <turn 1>
  And between turn 1 and turn 2 <edit>
  When the model requests <call> in turn 2
  Then <outcome>

  Examples:
    | case                                     | turn 1                                                                                                                                 | edit                                                                    | call                    | outcome                                    |
    | a session add-rules update               | the callback answered allow with the add-rules update allow ["Bash(make x)"], destination "session"                                    | no file changes                                                        | a Bash call "make x"    | the call runs silently                     |
    | a session rule and a new file deny rule  | the callback answered allow with the add-rules update allow ["Bash(make x)"], destination "session"                                    | the user settings file gains the deny rule "Bash(make x)"               | a Bash call "make x"    | the call is denied                         |
    | a local add-rules update whose save failed | "/home/u/.oxigent" is read-only and the callback answered allow with the add-rules update allow ["Bash(make z)"], destination "local" | no file changes                                                        | a Bash call "make z"    | the call runs silently                     |
    | a user remove-rules update whose save failed | the user settings file allowed "Bash(make y)", "/home/u/.oxigent" is read-only and the callback answered allow with the remove-rules update allow ["Bash(make y)"], destination "user" | no file changes                                                        | a Bash call "make y"    | the callback is asked                      |
```

### C001-REQ-0765 — Emit a permission-denied message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine denies a tool call, THE runtime SHALL emit a permission-denied message that carries the tool name, the tool-use ID, the tool input and the denial reason.
- **Rationale:** RC-03 and F-06 (`permission_denied` system subtype).
- **Stories:** C001-US-0708
- **Priority:** Should
- **Acceptance:** C001-AC-0765.1

#### C001-AC-0765.1 — A permission-denied message reports each denial
```gherkin
Scenario: C001-TS-0782 — Permission-denied message fields
  Given the deny rule "Bash(rm *)" is set
  When the model requests a Bash call "rm -rf build" with tool-use ID "toolu_07"
  Then the message stream holds a permission-denied message with tool name "Bash", tool-use ID "toolu_07", input {"command":"rm -rf build"} and a reason naming "Bash(rm *)"
```

### C001-REQ-0766 — List denials in the result message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL list in each result message every tool call that the permission engine denied during that turn, with its tool name, tool-use ID, tool input and denial reason.
- **Rationale:** F-07 (`permission_denials` on every result); the result message is C001-US-0106.
- **Stories:** C001-US-0708
- **Priority:** Should
- **Acceptance:** C001-AC-0766.1

#### C001-AC-0766.1 — The result message lists the denials of its turn
```gherkin
Scenario: C001-TS-0783 — Denials listed per turn
  Given an open Client with the deny rule "Bash(rm *)"
  And in turn 1 the model requested Bash calls "rm a" and "rm b", both denied
  When turn 2 completes with no denial
  Then the result message of turn 1 lists both denials with tool name, tool-use ID, input and reason
  And the result message of turn 2 lists no denial
```

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
