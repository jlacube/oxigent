---
id: "C001-CAP-07"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Permissions"
---
# C001-CAP-07 — Acceptance criteria and scenarios

Fixture used by every scenario unless the scenario states otherwise: the primary working
directory is `/work/proj`, the home directory is `/home/u`, the process does not run as root, the
query runs with the **mocked model client** (ideation §8), which requests the tool call named in
the `When` step, and no settings sources are selected. Phrases with a fixed meaning:

- **the callback is asked** — the registered recording permission callback is called exactly once
  for that call; it answers deny with the message `test-deny` unless the scenario says otherwise.
- **the call runs silently** — the tool runs and the callback is not called.
- **the call is denied** — the tool does not run, the next model request carries an error tool
  result for the call, and the callback is not called.
- **the call asks with no suggestion** — the callback is asked and the list of suggested updates
  in its context is empty.
- **the suggestion `<rules>` approves the same call** — the callback is asked; the suggestions in
  its context are exactly one add-rules update with behaviour allow and exactly the listed rules,
  in that order; the callback answers allow with that update, destination changed to `session`;
  when the model requests the same call again in the next turn, the permission engine approves it
  without a callback call and the stream holds no permission-denied message for it.

Path examples use POSIX form; on Windows the same scenarios run with drive-letter paths.
Answers applied: Q-acceptedits-01 (C001-TS-0704, C001-TS-0707), Q-ownfiles-01 (C001-TS-0756,
C001-TS-0775), Q-pathnorm-01 (C001-TS-0785), Q-pathnorm-02 (C001-TS-0784, C001-TS-0786,
C001-TS-0787), Q-permupdate-01 (C001-TS-0795 to C001-TS-0798; layers and effects per
C001-IF-011 §10; confirmed by P-01 in Q-assumptions-01, so no scenario rests on an assumption).
Defects D-021 to D-037 (2026-12-04 revision; C001-IF-011 §11): Q-gitbashmap-01, Q-tildehome-01
(C001-TS-07537 to C001-TS-07544), Q-readonlyeval-01 (C001-TS-07524 to C001-TS-07526),
Q-analysisgaps-01 (C001-TS-07517, C001-TS-07518, C001-TS-07527), Q-evalallow-01 and
Q-evalwords-01 (C001-TS-07515, C001-TS-07516), Q-readonlypaths-01 (C001-TS-07528 to
C001-TS-07530), Q-bashgapsfix-01 (C001-TS-07519 to C001-TS-07521, C001-TS-07531,
C001-TS-07534 to C001-TS-07536, rows of C001-TS-0756), Q-denyrewrite-01 (C001-TS-07522,
C001-TS-07523), Q-gitconfig-01 (C001-TS-07532, C001-TS-07533). Re-review of the revision (critic
CR-76 to CR-86): Q-dupredirect-01, defect D-037 (`>&WORD` rows of C001-TS-0747, C001-TS-07508,
C001-TS-07511, C001-TS-07512, C001-TS-07534), Q-bypassunresolved-01 (rows 4 and 5 of C001-TS-0711
and rows 3 and 4 of C001-TS-0712), Q-subscripttest-01 (C001-TS-07515, C001-TS-07516). Defects
D-038, D-040 and D-041 (2026-12-05 revision, Round 39): Q-mountparse-01 and the `/tmp` and
`/cygdrive` facts of the round (placeholder `<T>` of C001-AC-0773.1, rows 6 and 7 of
C001-TS-07537, C001-TS-07545), Q-casenesting-01 (rows 18 and 19 of C001-TS-07520),
Q-ts07518rows-01 (rows 2 and 3 of C001-TS-07518). Gherkin table cells write a
backslash as `\\` and a `|` as `\|`.
Tags: `@case-insensitive-fs` = the fixture directories lie on a case-insensitive
file system (Windows, macOS default volume) and `@case-sensitive-fs` = on a case-sensitive one
(Linux), per the case rule of C001-IF-011 §6. `@linux`, `@macos` and `@windows` = the examples
run on that operating system's job only; Windows examples use the primary working directory
`C:\work\proj` and give Bash paths in the Git Bash drive form (`/c/tmp/x`, C001-IF-011 §8).

TS IDs of this capability use the block `C001-TS-0701` to `C001-TS-0799`, which is full with
C001-TS-0799. Further CAP-07 scenarios use the overflow block `C001-TS-07501` to `C001-TS-07599`,
following the convention of CAP-04 (`C001-TS-04501` to `C001-TS-04599`); IDs are never renumbered.

## C001-REQ-0701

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

## C001-REQ-0702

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

## C001-REQ-0703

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

## C001-REQ-0704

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

## C001-REQ-0705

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

## C001-REQ-0706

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

## C001-REQ-0707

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

## C001-REQ-0708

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

## C001-REQ-0709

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

## C001-REQ-0710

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

## C001-REQ-0711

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

## C001-REQ-0712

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

## C001-REQ-0713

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

## C001-REQ-0714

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

## C001-REQ-0715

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

## C001-REQ-0716

#### C001-AC-0716.1 — A denial reaches the model as an error result and the tool does not run
```gherkin
Scenario: C001-TS-0724 — Two denied calls give two error results
  Given the deny rule "Edit(/docs/**)" is set
  When the model requests, in one assistant message, Write calls on "/work/proj/docs/a.md" and "/work/proj/docs/b.md"
  Then the next model request carries exactly one error tool result per tool-use ID
  And each error tool result states the denial reason naming the rule "Edit(/docs/**)"
  And the files "/work/proj/docs/a.md" and "/work/proj/docs/b.md" do not exist
```

## C001-REQ-0717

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

## C001-REQ-0718

#### C001-AC-0718.1 — An allow rule does not narrow the tool list
```gherkin
Scenario: C001-TS-0727 — Allow rules are no whitelist
  Given the only rule is the allow rule "Bash(make release)"
  When the application starts the query
  Then the tool definitions of the first model request contain Read, Write, Edit, Glob, Grep, Bash, WebFetch and WebSearch
```

## C001-REQ-0719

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

## C001-REQ-0720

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

## C001-REQ-0721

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

## C001-REQ-0722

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

## C001-REQ-0723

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

## C001-REQ-0724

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

## C001-REQ-0725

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

## C001-REQ-0726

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

## C001-REQ-0727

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

## C001-REQ-0728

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

## C001-REQ-0729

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

## C001-REQ-0730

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

## C001-REQ-0731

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

## C001-REQ-0732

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

## C001-REQ-0733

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

## C001-REQ-0734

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

## C001-REQ-0735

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

## C001-REQ-0736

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

## C001-REQ-0737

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

## C001-REQ-0738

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

## C001-REQ-0773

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

## C001-REQ-0774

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

## C001-REQ-0775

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

## C001-REQ-0739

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

## C001-REQ-0740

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

## C001-REQ-0741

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

## C001-REQ-0742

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

## C001-REQ-0743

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

## C001-REQ-0744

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

## C001-REQ-0745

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

## C001-REQ-0746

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

## C001-REQ-0747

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

## C001-REQ-0748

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

## C001-REQ-0749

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

## C001-REQ-0772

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

## C001-REQ-0768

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

## C001-REQ-0750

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

## C001-REQ-0751

#### C001-AC-0751.1 — A changed input that fails validation is not run
```gherkin
Scenario: C001-TS-0766 — Invalid changed input
  Given a permission callback that answers allow with the changed input {"cmd":"make test"}
  When the model requests a Bash call "make test"
  Then the Bash tool does not run
  And the next model request carries an error tool result that states the input-validation failure
```

## C001-REQ-0767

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

## C001-REQ-0752

#### C001-AC-0752.1 — The callback's deny message is the denial reason
```gherkin
Scenario: C001-TS-0767 — Deny message reaches the model and the application
  Given a permission callback that answers deny with the message "not on Fridays"
  When the model requests a Bash call "make release"
  Then the next model request carries an error tool result containing "not on Fridays"
  And the permission-denied message carries the reason "not on Fridays"
```

## C001-REQ-0753

#### C001-AC-0753.1 — Deny with interrupt ends the turn like an application interrupt
```gherkin
Scenario: C001-TS-0768 — Interrupting deny
  Given a permission callback that answers deny with the message "stop" and the interrupt flag set
  When the model requests a Bash call "make release"
  Then the mocked model client receives no further request in that turn
  And the result message of the turn reports the same interrupted outcome as an application interrupt
```

## C001-REQ-0754

#### C001-AC-0754.1 — The engine waits for the callback without a time limit
```gherkin
Scenario: C001-TS-0769 — A slow answer still counts
  Given the test runs on a paused clock
  And a permission callback that answers allow after 2 hours of clock time
  When the model requests a Bash call "make release"
  Then "make release" runs after the answer
  And no timeout error is produced
```

## C001-REQ-0755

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

## C001-REQ-0756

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

## C001-REQ-0757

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

## C001-REQ-0758

#### C001-AC-0758.1 — Updates apply before the next permission check
```gherkin
Scenario: C001-TS-0774 — Two identical calls in one assistant message
  Given a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "session"
  When the model requests, in one assistant message, two Bash calls "make build"
  Then the callback is called once
  And both calls run
```

## C001-REQ-0759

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

## C001-REQ-0760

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

## C001-REQ-0761

#### C001-AC-0761.1 — Session updates write no file
```gherkin
Scenario: C001-TS-0777 — A session update stays in memory
  Given snapshots of "/home/u/.oxigent" and "/work/proj" are taken
  And a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "session"
  When the model requests a Bash call "make build"
  Then no file under "/home/u/.oxigent" or "/work/proj/.claude" differs from its snapshot
```

## C001-REQ-0762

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

## C001-REQ-0763

#### C001-AC-0763.1 — A failed save keeps the update in the session and warns
```gherkin
Scenario: C001-TS-0779 — Unwritable storage directory
  Given the storage directory "/home/u/.oxigent" is read-only for the process
  And a permission callback that answers allow with the add-rules update allow "Bash(make build)", destination "user"
  When the model requests a Bash call "make build" twice in successive turns
  Then the callback is called once
  And the diagnostics channel holds a warning naming the user settings file
```

## C001-REQ-0764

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

## C001-REQ-0769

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

## C001-REQ-0770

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

## C001-REQ-0771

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

## C001-REQ-0765

#### C001-AC-0765.1 — A permission-denied message reports each denial
```gherkin
Scenario: C001-TS-0782 — Permission-denied message fields
  Given the deny rule "Bash(rm *)" is set
  When the model requests a Bash call "rm -rf build" with tool-use ID "toolu_07"
  Then the message stream holds a permission-denied message with tool name "Bash", tool-use ID "toolu_07", input {"command":"rm -rf build"} and a reason naming "Bash(rm *)"
```

## C001-REQ-0766

#### C001-AC-0766.1 — The result message lists the denials of its turn
```gherkin
Scenario: C001-TS-0783 — Denials listed per turn
  Given an open Client with the deny rule "Bash(rm *)"
  And in turn 1 the model requested Bash calls "rm a" and "rm b", both denied
  When turn 2 completes with no denial
  Then the result message of turn 1 lists both denials with tool name, tool-use ID, input and reason
  And the result message of turn 2 lists no denial
```

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-0701 | TS-0701 | n/a | TS-0702 | TS-0702 | n/a | n/a | n/a |
| C001-REQ-0702 | TS-0703 | TS-0703 | n/a | n/a | TS-0703 | n/a | n/a |
| C001-REQ-0703 | TS-0704 | TS-0704 | n/a | n/a | TS-0704 | n/a | n/a |
| C001-REQ-0704 | TS-0705 | TS-0707 | TS-0706 | n/a | TS-0706, TS-0708 | n/a | TS-0749, TS-0750 |
| C001-REQ-0705 | TS-0709 | TS-0710 | n/a | n/a | TS-0709 | n/a | n/a |
| C001-REQ-0706 | TS-0711 | TS-0712 | TS-0711, TS-0712 | n/a | TS-0712 | n/a | TS-0712 |
| C001-REQ-0707 | TS-0713 | TS-0713 | n/a | TS-0713 | TS-0713 | n/a | n/a |
| C001-REQ-0708 | TS-0714 | TS-0714 | n/a | TS-0714 | TS-0714 | n/a | n/a |
| C001-REQ-0709 | TS-0715 | TS-0716 | n/a | n/a | TS-0716 | n/a | TS-0715 |
| C001-REQ-0710 | TS-0717 | n/a | n/a | n/a | n/a | TS-0718 | n/a |
| C001-REQ-0711 | TS-0719 | TS-0719 | n/a | TS-0721 | n/a | TS-0719 | n/a |
| C001-REQ-0712 | TS-0720 | TS-0720 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0713 | TS-0721 | TS-0721 | n/a | TS-0721 | TS-0721 | n/a | n/a |
| C001-REQ-0714 | TS-0722 | TS-0722 | n/a | TS-0734 | n/a | n/a | n/a |
| C001-REQ-0715 | TS-0723 | TS-0723, TS-0792 | TS-0792 | n/a | TS-0723, TS-0792 | n/a | TS-0792 |
| C001-REQ-0716 | TS-0724 | n/a | n/a | n/a | n/a | TS-0724 | n/a |
| C001-REQ-0717 | TS-0725 | TS-0725 | n/a | n/a | n/a | n/a | TS-0726 |
| C001-REQ-0718 | TS-0727 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0719 | TS-0728 | TS-0728 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0720 | TS-0729 | TS-0734 | TS-0729 | TS-0729 | TS-0729 | n/a | TS-0729 |
| C001-REQ-0721 | TS-0730 | TS-0730 | n/a | n/a | TS-0730 | n/a | n/a |
| C001-REQ-0722 | TS-0731 | TS-0731 | n/a | n/a | TS-0731 | n/a | n/a |
| C001-REQ-0723 | TS-0732 | TS-0732 | n/a | TS-0732 | TS-0732 | n/a | n/a |
| C001-REQ-0724 | TS-0733 | TS-0733 | TS-0733 | n/a | n/a | n/a | TS-0733 |
| C001-REQ-0725 | TS-0734 | TS-0734, TS-07503 | TS-0734, TS-07503 | TS-0734 | n/a | n/a | n/a |
| C001-REQ-0726 | TS-0735 | TS-0735, TS-07515 | TS-0735, TS-07515 | n/a | TS-07515 | n/a | TS-07515 |
| C001-REQ-0727 | TS-0737 | TS-0736, TS-07515, TS-07516 | TS-07515 | n/a | TS-0736, TS-07515 | n/a | TS-0736, TS-07515, TS-07516 |
| C001-REQ-0728 | TS-0738 | TS-07508, TS-07517, TS-07518 | TS-07508, TS-07519 | n/a | TS-0738, TS-07508, TS-07517, TS-07519 | n/a | TS-0738, TS-07508, TS-07517, TS-07518, TS-07519 |
| C001-REQ-0729 | TS-0739 | TS-0739, TS-07520, TS-0711, TS-0712 | TS-07520 | TS-0739, TS-07520 | n/a | n/a | TS-0739, TS-07520 |
| C001-REQ-0730 | TS-0740 | TS-0740, TS-07521 | TS-0740, TS-07521, TS-07522 | n/a | TS-07523 | n/a | TS-0740, TS-07522, TS-07523 |
| C001-REQ-0731 | TS-0741 | n/a | n/a | n/a | n/a | n/a | TS-0741 |
| C001-REQ-0732 | TS-0742, TS-07509 | TS-07509 | TS-07509 | n/a | TS-0743, TS-07509, TS-07510 | n/a | TS-0743, TS-07509, TS-07510 |
| C001-REQ-0733 | TS-0744 | TS-0744, TS-07525, TS-07526 | TS-07525 | n/a | TS-0744, TS-07524 | n/a | TS-07524, TS-07526 |
| C001-REQ-0734 | TS-0745 | TS-07529 | TS-0745, TS-07527, TS-07531 | n/a | TS-0745, TS-07528 | n/a | TS-0745, TS-07527, TS-07528, TS-07530, TS-07531 |
| C001-REQ-0735 | TS-0746 | TS-07532 | TS-07532 | n/a | TS-0746, TS-07532 | n/a | TS-0746, TS-07532, TS-07533 |
| C001-REQ-0736 | TS-0747 | TS-0747, TS-07534, TS-07529, TS-07530, TS-0711 | TS-0747, TS-07534, TS-07535, TS-07528 | n/a | TS-0747, TS-07534, TS-0712 | n/a | TS-0747, TS-07534, TS-07535, TS-07508, TS-07528 |
| C001-REQ-0737 | TS-0748 | TS-0748, TS-0784, TS-0799, TS-07538 | TS-0748, TS-0784, TS-0799, TS-07539 | n/a | n/a | n/a | TS-0784, TS-0799 |
| C001-REQ-0738 | TS-0749 | TS-0750, TS-0786, TS-07536 | TS-0751, TS-0785, TS-07536 | n/a | TS-0750, TS-0785 | n/a | TS-0749, TS-0750, TS-0751, TS-0785, TS-07536 |
| C001-REQ-0773 | TS-07538 | TS-07538, TS-07539, TS-07541 | TS-07540 | TS-07540, TS-07545 | TS-07538 | TS-07542 | TS-07538, TS-07540 |
| C001-REQ-0774 | TS-07537, TS-07544 | TS-07537, TS-07538, TS-07544, TS-07545 | TS-07537, TS-07543, TS-07545 | TS-07543, TS-07545 | TS-07537 | TS-07542 | TS-07537, TS-07543 |
| C001-REQ-0775 | TS-07546 | n/a: one start per session (C001-TS-07542) | TS-07546 | TS-07546 | TS-07546 | n/a: one session query per session (C001-TS-07542) | n/a: the query's fixed script takes no input from the model; a process that attaches itself to the runtime's console through the Windows console API is outside the rule (C001-REQ-0775) |
| C001-REQ-0739 | TS-0752 | TS-0752 | n/a | n/a | TS-0753 | n/a | TS-0753 |
| C001-REQ-0740 | TS-0754 | TS-0754 | n/a | n/a | TS-0754 | n/a | n/a |
| C001-REQ-0741 | TS-0755 | TS-0755 | n/a | n/a | TS-0755 | n/a | TS-0755 |
| C001-REQ-0742 | TS-0756 | TS-0787 | TS-0757, TS-0787 | n/a | TS-0756 | n/a | TS-0756, TS-0787, TS-07536 |
| C001-REQ-0743 | TS-0758 | n/a | n/a | n/a | TS-0758 | n/a | TS-0758 |
| C001-REQ-0744 | TS-0759 | TS-0759 | n/a | n/a | TS-0759 | n/a | n/a |
| C001-REQ-0745 | TS-0760 | TS-0760 | n/a | n/a | TS-0760 | n/a | n/a |
| C001-REQ-0746 | TS-0761 | TS-0761 | n/a | n/a | TS-0761 | n/a | n/a |
| C001-REQ-0747 | TS-0762 | TS-0762 | n/a | n/a | n/a | n/a | TS-0762 |
| C001-REQ-0748 | TS-0763 | TS-0763 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0749 | TS-0764, TS-07511 | TS-0793, TS-07505, TS-07511, TS-07513, TS-07516, TS-07524, TS-07530, TS-07541, TS-07544 | TS-07505, TS-07512, TS-07513, TS-07514, TS-07528, TS-07535, TS-07540, TS-07543, TS-07545 | n/a | TS-0764, TS-07505, TS-07511, TS-07514, TS-07516, TS-07541, TS-07544 | TS-0764 | TS-07512, TS-07514, TS-07533, TS-07535 |
| C001-REQ-0772 | TS-07507 | TS-07507 | TS-07507 | n/a | TS-07507 | n/a | TS-07507 |
| C001-REQ-0768 | TS-0793 | TS-0793, TS-07504 | TS-0794, TS-07504 | n/a | TS-0794 | n/a | TS-0793, TS-0794 |
| C001-REQ-0750 | TS-0765 | TS-0765 | n/a | TS-0766, TS-0788 | n/a | n/a | n/a |
| C001-REQ-0751 | TS-0766 | n/a | n/a | TS-0766 | n/a | n/a | n/a |
| C001-REQ-0767 | TS-0788 | TS-0789 | n/a | TS-0788 | TS-0788, TS-0789 | n/a | TS-0788 |
| C001-REQ-0752 | TS-0767 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0753 | TS-0768 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0754 | TS-0769 | n/a | TS-0769 | n/a | n/a | n/a | n/a |
| C001-REQ-0755 | TS-0770 | TS-0770 | n/a | n/a | n/a | TS-0770 | n/a |
| C001-REQ-0756 | TS-0771 | TS-0771 | n/a | TS-0771 | TS-0771 | n/a | n/a |
| C001-REQ-0757 | TS-0772 | TS-0772, TS-07501 | TS-07502 | TS-0773, TS-07502 | n/a | n/a | n/a |
| C001-REQ-0758 | TS-0774 | TS-0772 | n/a | n/a | n/a | TS-0774 | n/a |
| C001-REQ-0759 | TS-0775 | TS-0775 | n/a | TS-0779 | n/a | n/a | TS-0775 |
| C001-REQ-0760 | TS-0776 | n/a | n/a | TS-0779 | n/a | n/a | TS-0776 |
| C001-REQ-0761 | TS-0777 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0762 | TS-0778 | TS-0778 | TS-0778 | TS-0778 | n/a | n/a | TS-0778 |
| C001-REQ-0763 | TS-0779 | n/a | n/a | TS-0779 | n/a | n/a | n/a |
| C001-REQ-0764 | TS-0780 | TS-0790 | TS-0791 | TS-0781, TS-0790, TS-0791 | n/a | TS-0780, TS-0790 | TS-0781 |
| C001-REQ-0769 | TS-0795 | TS-0795 | TS-0795 | n/a | TS-0796 | n/a | TS-0796 |
| C001-REQ-0770 | TS-0796 | TS-0797 | TS-0797 | n/a | TS-0796, TS-0797 | n/a | TS-0796 |
| C001-REQ-0771 | TS-0798 | TS-0798 | TS-0798 | TS-0798 | n/a | TS-0798 | n/a |
| C001-REQ-0765 | TS-0782 | n/a | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0766 | TS-0783 | TS-0783 | n/a | n/a | n/a | n/a | n/a |

Reasons for a bare `n/a` in a column:

- **alternate:** the requirement has one path; its variants are rows of the happy-path outline.
- **boundary:** the requirement has no numeric, positional or length limit.
- **error:** the requirement defines no failure of its own; its outcome on bad input belongs to
  another requirement named in its Rationale, or the denial is itself the happy path.
- **authorization:** the requirement neither approves a call nor changes who may approve one; it
  shapes messages, tool lists or argument passing whose approval is decided under C001-REQ-0715.
- **concurrency/idempotency:** the requirement is evaluated once per call or per query start with
  no state shared between calls; concurrent calls are covered under C001-REQ-0710,
  C001-REQ-0716, C001-REQ-0755, C001-REQ-0758 and C001-REQ-0764.
- **abuse:** no attacker-controlled input reaches the requirement beyond the model's tool calls,
  which the abuse rows of C001-REQ-0727 to C001-REQ-0747, C001-REQ-0773 and C001-REQ-0774 cover;
  Bash rules are not a security boundary (RC-25).

The defects D-021 to D-037 sit under the requirements of C001-IF-011 §11, with these placements:
D-022 under C001-AC-0773.1 and D-021 under C001-AC-0774.1, the requirements split from
C001-REQ-0738 for them (critic CR-78); D-026 (§11: C001-REQ-0740) under C001-AC-0734.1, whose path
operands it concerns, its relative redirection targets also in the C001-REQ-0736 row: rows 16 and
17 of C001-TS-07528, row 5 of C001-TS-07529 and row 3 of C001-TS-07530; the wrapper spellings of
D-029 under C001-AC-0730.1 and its option spellings under C001-AC-0734.1; D-037 under
C001-AC-0736.1, with its rows in C001-TS-07508, C001-TS-07511 and C001-TS-07512. In the
C001-REQ-0736 row, C001-TS-0711 and C001-TS-0712 count for their rows 4 and 3 (`make > $OUT` in
mode `bypassPermissions`), and C001-TS-07508 for its row 5. The C001-REQ-0773 and C001-REQ-0774
concurrency/idempotency cells are the one session query per session (C001-TS-07542), which on
Windows gives both the mount table and `HOME`; the C001-REQ-0773 error cell counts C001-TS-07545
for its row 7 (no `HOME` after an ambiguous mount line). The defects D-038, D-040 and D-041
(Round 39) sit in existing rows: D-038 under C001-AC-0774.1 (rows 6 and 7 of C001-TS-07537 and
C001-TS-07545),
D-040 under C001-AC-0729.1 (rows 18 and 19 of C001-TS-07520) and D-041 under C001-AC-0728.1
(rows 2 and 3 of C001-TS-07518).
