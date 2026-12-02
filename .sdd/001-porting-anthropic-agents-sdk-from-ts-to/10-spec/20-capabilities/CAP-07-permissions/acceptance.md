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

Path examples use POSIX form; on Windows the same scenarios run with drive-letter paths.
Answers applied: Q-acceptedits-01 (C001-TS-0704, C001-TS-0707), Q-ownfiles-01 (C001-TS-0756,
C001-TS-0775), Q-pathnorm-01 (C001-TS-0785), Q-pathnorm-02 (C001-TS-0784, C001-TS-0786,
C001-TS-0787), Q-permupdate-01 (C001-TS-0795 to C001-TS-0798; layers and effects per
C001-IF-011 §10; confirmed by P-01 in Q-assumptions-01, so no scenario rests on an assumption).
Tags: `@case-insensitive-fs` = the fixture directories lie on a case-insensitive
file system (Windows, macOS default volume) and `@case-sensitive-fs` = on a case-sensitive one
(Linux), per the case rule of C001-IF-011 §6.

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
    | call                                                  |
    | a Bash call "make release"                            |
    | a Write call on "/work/other/out.txt"                 |
    | a Write call on "/work/proj/.git/hooks/pre-commit"    |
```
```gherkin
Scenario Outline: C001-TS-0712 — Deny and ask rules still apply in bypassPermissions
  Given the bypass opt-in is given
  And the permission mode is "bypassPermissions"
  And the <kind> rule "<rule>" is set
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | kind | rule             | command              | outcome               |
    | deny | Bash(rm *)       | rm -rf build         | the call is denied    |
    | ask  | Bash(git push *) | git push origin main | the callback is asked |
```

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
Scenario Outline: C001-TS-0732 — Path rules for Write, Glob and Grep and parameter allow rules
  Given the <kind> rule "<rule>" is set in the programmatic settings
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>
  And the diagnostics channel holds 1 warning naming the rule "<rule>"

  Examples:
    | kind  | rule              | call                                                 | outcome                |
    | allow | Write(/src/**)    | a Write call on "/work/proj/src/new.rs"              | the callback is asked  |
    | deny  | Glob(/secrets/**) | a Glob call "**/*" on "/work/proj/secrets"           | the call runs silently |
    | ask   | Grep(/src/**)     | a Grep call for "fn" on "/work/proj/src"             | the call runs silently |
    | allow | deploy(env:prod)  | a call of the custom tool "deploy" with env "prod"   | the callback is asked  |
```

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

#### C001-AC-0726.1 — Bash wildcards follow the documented semantics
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

## C001-REQ-0727

#### C001-AC-0727.1 — A compound command is approved only when every subcommand is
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

## C001-REQ-0728

#### C001-AC-0728.1 — A deny or ask rule matching any nested subcommand applies to the whole command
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

## C001-REQ-0729

#### C001-AC-0729.1 — An unparseable command goes to the ask outcome unless a whole-text deny matches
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

## C001-REQ-0730

#### C001-AC-0730.1 — Only the fixed wrapper list is stripped before matching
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
Scenario Outline: C001-TS-0743 — Other assignments defeat allow rules and the read-only set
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
```

## C001-REQ-0733

#### C001-AC-0733.1 — Commands made only of read-only subcommands run without a prompt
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

## C001-REQ-0734

#### C001-AC-0734.1 — Write-capable, outside-path, PATH/IFS, UNC and over-long commands are not read-only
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

## C001-REQ-0735

#### C001-AC-0735.1 — No network command is approved as read-only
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

## C001-REQ-0736

#### C001-AC-0736.1 — Redirection and tee targets are decided as file accesses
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
```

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

#### C001-AC-0738.1 — Rules and working-directory membership use normalised and link-resolved paths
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

#### C001-AC-0742.1 — The documented protected-path list is enforced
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
```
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

#### C001-AC-0749.1 — The suggestions include an update that would approve the same call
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
questions-log Round 23, critic CR-46). Bash calls that ask only because of a redirect or `tee`
target are left out until defect D-012 is fixed (Q-bashredirsuggest-01). In the coverage table,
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
| C001-REQ-0706 | TS-0711 | TS-0712 | n/a | n/a | TS-0712 | n/a | n/a |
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
| C001-REQ-0726 | TS-0735 | TS-0735 | TS-0735 | n/a | n/a | n/a | n/a |
| C001-REQ-0727 | TS-0737 | TS-0736 | n/a | n/a | TS-0736 | n/a | TS-0736 |
| C001-REQ-0728 | TS-0738 | n/a | n/a | n/a | TS-0738 | n/a | TS-0738 |
| C001-REQ-0729 | TS-0739 | TS-0739 | n/a | TS-0739 | n/a | n/a | TS-0739 |
| C001-REQ-0730 | TS-0740 | TS-0740 | TS-0740 | n/a | n/a | n/a | TS-0740 |
| C001-REQ-0731 | TS-0741 | n/a | n/a | n/a | n/a | n/a | TS-0741 |
| C001-REQ-0732 | TS-0742 | n/a | n/a | n/a | TS-0743 | n/a | TS-0743 |
| C001-REQ-0733 | TS-0744 | TS-0744 | n/a | n/a | TS-0744 | n/a | n/a |
| C001-REQ-0734 | TS-0745 | n/a | TS-0745 | n/a | TS-0745 | n/a | TS-0745 |
| C001-REQ-0735 | TS-0746 | n/a | n/a | n/a | TS-0746 | n/a | TS-0746 |
| C001-REQ-0736 | TS-0747 | TS-0747 | n/a | n/a | TS-0747 | n/a | TS-0747 |
| C001-REQ-0737 | TS-0748 | TS-0748, TS-0784, TS-0799 | TS-0748, TS-0784, TS-0799 | n/a | n/a | n/a | TS-0784, TS-0799 |
| C001-REQ-0738 | TS-0749 | TS-0750, TS-0786 | TS-0751, TS-0785 | n/a | TS-0750, TS-0785 | n/a | TS-0749, TS-0750, TS-0751, TS-0785 |
| C001-REQ-0739 | TS-0752 | TS-0752 | n/a | n/a | TS-0753 | n/a | TS-0753 |
| C001-REQ-0740 | TS-0754 | TS-0754 | n/a | n/a | TS-0754 | n/a | n/a |
| C001-REQ-0741 | TS-0755 | TS-0755 | n/a | n/a | TS-0755 | n/a | TS-0755 |
| C001-REQ-0742 | TS-0756 | TS-0787 | TS-0757, TS-0787 | n/a | TS-0756 | n/a | TS-0756, TS-0787 |
| C001-REQ-0743 | TS-0758 | n/a | n/a | n/a | TS-0758 | n/a | TS-0758 |
| C001-REQ-0744 | TS-0759 | TS-0759 | n/a | n/a | TS-0759 | n/a | n/a |
| C001-REQ-0745 | TS-0760 | TS-0760 | n/a | n/a | TS-0760 | n/a | n/a |
| C001-REQ-0746 | TS-0761 | TS-0761 | n/a | n/a | TS-0761 | n/a | n/a |
| C001-REQ-0747 | TS-0762 | TS-0762 | n/a | n/a | n/a | n/a | TS-0762 |
| C001-REQ-0748 | TS-0763 | TS-0763 | n/a | n/a | n/a | n/a | n/a |
| C001-REQ-0749 | TS-0764 | TS-0793, TS-07505 | TS-07505 | n/a | TS-0764, TS-07505 | TS-0764 | n/a |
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
  which the abuse rows of C001-REQ-0727 to C001-REQ-0747 cover; Bash rules are not a security
  boundary (RC-25).
