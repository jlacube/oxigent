---
capability: settings-and-workspace-trust
inventory_only: false
updated: 2026-12-09
---
# CAP-settings-and-workspace-trust — Living specification

## Requirements

### C001-REQ-0801 — Settings-sources option
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept, as a query option, a list of settings sources drawn from `user`, `project` and `local`, including the empty list.
- **Rationale:** F-24 kept (C001-DEC-005). Settings sources also decide CLAUDE.md loading (C001-US-1103).
- **Stories:** C001-US-0801
- **Priority:** Must
- **Acceptance:** C001-AC-0801.1

#### C001-AC-0801.1 — The settings-sources option selects which files load
```gherkin
Scenario Outline: C001-TS-0801 — Each selection loads exactly its files
  Given the user settings file allows "make user"
  And "/work/proj" is trusted and "/work/proj/.claude/settings.json" allows "make project"
  And "/work/proj/.claude/settings.local.json" allows "make local"
  And the settings-sources option is <sources>
  When the model requests Bash calls "make user", "make project" and "make local"
  Then exactly the calls <silent> run silently

  Examples:
    | sources                   | silent                                     |
    | []                        | none                                       |
    | [user]                    | "make user"                                |
    | [project]                 | "make project"                             |
    | [local]                   | "make local"                               |
    | [user, project, local]    | "make user", "make project", "make local"  |
```

### C001-REQ-0802 — No settings files by default in the SDK
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query starts without the settings-sources option, THE runtime SHALL load no settings file.
- **Rationale:** Q-settingsdefault-01 ("SDK none, CLI all; no CC files"); ideation OQ-5; an embedded agent behaves the same on every machine (C001-US-0801).
- **Stories:** C001-US-0801
- **Priority:** Must
- **Acceptance:** C001-AC-0802.1

#### C001-AC-0802.1 — Without the option the SDK loads no settings file
```gherkin
Scenario: C001-TS-0802 — No settings-sources option
  Given the user, shared project and local settings files each hold {"model":"m-file","permissions":{"deny":["Bash(make *)"]}}
  And the settings-sources option is not set
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then the callback is asked
  And the first model request does not name the model "m-file"
```

### C001-REQ-0803 — The user source
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the `user` source is selected, THE runtime SHALL load the user settings file under `~/.oxigent`, which uses the JSON format and the keys of the project settings files (C001-REQ-0814).
- **Rationale:** C001-DEC-009 (user-level settings under the app's own directory in a documented format); Q-names-02; Q-policyfiles-01 (Claude Code's user-level file is not read).
- **Stories:** C001-US-0801, C001-US-0803
- **Priority:** Must
- **Acceptance:** C001-AC-0803.1

#### C001-AC-0803.1 — The user source loads the own user settings file
```gherkin
Scenario: C001-TS-0803 — Keys of the user settings file apply
  Given the "user" settings source is selected
  And "/home/u/.oxigent" holds the user settings file {"model":"m-user","permissions":{"deny":["WebSearch"]}}
  When the application starts the query
  Then the first model request names the model "m-user"
  And its tool definitions do not contain WebSearch
```

### C001-REQ-0804 — The project source
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the `project` source is selected, THE runtime SHALL load `.claude/settings.json` from the primary working directory without searching its parent directories.
- **Rationale:** C001-DEC-009 (read project files); F-09 and F-24 (`<cwd>/.claude/`, no parent fallback); RC-29. Trust rules: C001-REQ-0822 to C001-REQ-0824.
- **Stories:** C001-US-0801, C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0804.1

#### C001-AC-0804.1 — The project source loads only the primary working directory's shared file
```gherkin
Scenario Outline: C001-TS-0804 — Shared project file location
  Given the "project" settings source is selected
  And the primary working directory is "<cwd>"
  And "/work/proj/.claude/settings.json" holds {"permissions":{"deny":["Bash(make *)"]}}
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then <outcome>

  Examples:
    | cwd               | outcome               |
    | /work/proj        | the call is denied    |
    | /work/proj/sub    | the callback is asked |
```

### C001-REQ-0805 — The local source
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the `local` source is selected, THE runtime SHALL load `.claude/settings.local.json` from the primary working directory without searching its parent directories.
- **Rationale:** C001-DEC-009; F-24; RC-29.
- **Stories:** C001-US-0801, C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0805.1

#### C001-AC-0805.1 — The local source loads only the primary working directory's local file
```gherkin
Scenario Outline: C001-TS-0805 — Local file location
  Given the "local" settings source is selected
  And the primary working directory is "<cwd>"
  And "/work/proj/.claude/settings.local.json" holds {"permissions":{"deny":["Bash(make *)"]}}
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then <outcome>

  Examples:
    | cwd               | outcome               |
    | /work/proj        | the call is denied    |
    | /work/proj/sub    | the callback is asked |
```

### C001-REQ-0806 — The saved-permission layer belongs to the local source
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the `local` source is selected, THE runtime SHALL load the saved-permission file of the primary working directory as a settings layer directly above `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement (Q-permpersist-01: extra layer above `.claude/settings.local.json`); written by C001-REQ-0759. The saved approvals are personal like the local file, so they load with the `local` source.
- **Stories:** C001-US-0801, C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0806.1

#### C001-AC-0806.1 — The saved-permission file loads with the local source
```gherkin
Scenario Outline: C001-TS-0806 — Saved approvals follow the local source
  Given the saved-permission file of "/work/proj" allows "make build"
  And the settings sources are <sources>
  And a recording permission callback is registered
  When the model requests a Bash call "make build"
  Then <outcome>

  Examples:
    | sources           | outcome                |
    | [local]           | the call runs silently |
    | [user, project]   | the callback is asked  |
```

### C001-REQ-0807 — No Claude Code user-level or managed-policy settings
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT read Claude Code's user-level settings files or managed-policy settings, whichever settings sources are selected.
- **Rationale:** Q-policyfiles-01 (merged answer with Q-settingsdefault-01); C001-DEC-009 Consequences. Managed-policy settings are the managed-settings files, MDM and server-managed settings of RC-29.
- **Stories:** C001-US-0801, C001-US-0803
- **Priority:** Must
- **Acceptance:** C001-AC-0807.1

#### C001-AC-0807.1 — Claude Code's user-level and managed-policy settings are never read
```gherkin
Scenario Outline: C001-TS-0807 — Claude Code files have no effect
  Given the settings sources are [user, project, local]
  And "<file>" holds {"model":"m-cc","permissions":{"allow":["Bash(make *)"],"deny":["Read"]}}
  And a recording permission callback is registered
  When the model requests a Bash call "make release"
  Then the callback is asked
  And the first model request does not name the model "m-cc" and lists the Read tool

  Examples:
    | file                                              |
    | /home/u/.claude/settings.json                     |
    | /home/u/.claude.json                              |
    | /etc/claude-code/managed-settings.json            |
    | /Library/Application Support/ClaudeCode/managed-settings.json |
```

### C001-REQ-0808 — Storage directory for tenants and tests
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the application sets the storage-directory option, THE runtime SHALL use that directory in place of `~/.oxigent` for the user settings file, the user memory file, the trust record, the saved-permission files and session storage.
- **Rationale:** F-24 multi-tenant isolation recipe (per-tenant `CLAUDE_CONFIG_DIR`); "for every tenant" (C001-US-0801). The user memory file (`CLAUDE.md` of the storage directory, C001-REQ-1107) moves with the other files (C001-IF-010 §1), so tenants do not share instructions. Option `storage_dir` of C001-IF-001 §9.
- **Stories:** C001-US-0801
- **Priority:** Should
- **Acceptance:** C001-AC-0808.1

#### C001-AC-0808.1 — The storage-directory option replaces `~/.oxigent` for every own file
```gherkin
Scenario: C001-TS-0808 — Own files under the storage directory
  Given the storage-directory option is "/srv/tenant-a"
  And the settings sources are [user, project, local]
  And "/srv/tenant-a/CLAUDE.md" holds "TENANT-A-MEMORY" and "/home/u/.oxigent/CLAUDE.md" holds "HOME-MEMORY"
  And a trust handler that answers trust and remember
  And a permission callback that answers allow with add-rules updates to the "user" and "local" destinations
  When a session runs one turn with one Bash call
  Then the user settings file, the trust record, the saved-permission file and the session transcript exist under "/srv/tenant-a"
  And the first model request contains "TENANT-A-MEMORY" and does not contain "HOME-MEMORY"
  And no file under "/home/u/.oxigent" is created or modified
```
```gherkin
Scenario: C001-TS-0809 — Two tenants in one process stay isolated
  Given tenant A uses the storage directory "/srv/tenant-a", whose trust record holds "/work/proj"
  And tenant B uses the storage directory "/srv/tenant-b", whose trust record is empty
  And both select the "project" source on the cloned repository
  When tenant A and tenant B each start a query at the same time
  Then a Bash call "curl https://example.com/" runs silently for tenant A
  And the same call makes the callback be asked for tenant B
```

### C001-REQ-0809 — A missing file is an empty layer
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a settings file of a selected source does not exist, THEN THE runtime SHALL treat its layer as empty without emitting a warning.
- **Rationale:** Most projects have no `.claude/settings.local.json`; a warning would be noise (C001-US-0111).
- **Stories:** C001-US-0801
- **Priority:** Must
- **Acceptance:** C001-AC-0809.1

#### C001-AC-0809.1 — A missing settings file is an empty layer without a warning
```gherkin
Scenario Outline: C001-TS-0810 — Missing files of selected sources
  Given the settings sources are [user, project, local]
  And <missing> do not exist
  When the application starts the query
  Then the first model request is sent
  And the diagnostics channel holds no warning

  Examples:
    | missing                                                                     |
    | the user settings file                                                      |
    | "/work/proj/.claude/settings.local.json" and the saved-permission file      |
    | every settings file and the directory "/work/proj/.claude"                  |
```

### C001-REQ-0810 — The CLI app loads every source
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL select the `user`, `project` and `local` settings sources for every run.
- **Rationale:** Q-settingsdefault-01 (the CLI app loads the own user file, the project file with workspace trust, the local file and the saved-permission layer through C001-REQ-0806); zero-migration adoption (C001-US-0802).
- **Stories:** C001-US-0802, C001-US-0803
- **Priority:** Must
- **Acceptance:** C001-AC-0810.1

#### C001-AC-0810.1 — The CLI app loads every source
```gherkin
Scenario: C001-TS-0811 — CLI run applies user, project and local layers
  Given "/work/proj" is in the trust record
  And the user settings file allows "make user", the shared project file allows "make project" and the local file allows "make local"
  When the CLI app runs a single-turn prompt in "/work/proj" with the mocked Messages API requesting the three Bash calls
  Then the three calls run without a permission prompt
```

### C001-REQ-0811 — Precedence of scalar keys
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL take each scalar settings key from the highest applied layer that sets it, in the order programmatic settings, saved-permission file, `.claude/settings.local.json`, `.claude/settings.json`, user settings file.
- **Rationale:** RC-29 (local over shared project over user; the command-line layer above them); F-24 (`settings` overrides scalar file values); C001-DEC-009 refinement (saved layer above `.claude/settings.local.json`).
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0811.1

#### C001-AC-0811.1 — A scalar key comes from the highest layer that sets it
```gherkin
Scenario Outline: C001-TS-0812 — Precedence of the model key
  Given "/work/proj" is trusted and the settings sources are [user, project, local]
  And the layers set "model" as follows: <layers>
  When the application starts the query
  Then the first model request names the model "<model>"

  Examples:
    | layers                                                                    | model     |
    | user m-user                                                               | m-user    |
    | user m-user, project m-project                                            | m-project |
    | user m-user, project m-project, local m-local                             | m-local   |
    | user m-user, project m-project, local m-local, saved-permission m-saved   | m-saved   |
    | all four files and programmatic settings m-prog                           | m-prog    |
```

### C001-REQ-0812 — Dedicated options win over settings
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL apply the value of a dedicated query option, such as the permission mode or the model, in preference to the same value from any settings layer.
- **Rationale:** F-24 and RC-29 (command-line values above file values); options per C001-US-0110.
- **Stories:** C001-US-0802, C001-US-0804
- **Priority:** Must
- **Acceptance:** C001-AC-0812.1

#### C001-AC-0812.1 — A dedicated option wins over every settings layer
```gherkin
Scenario Outline: C001-TS-0813 — Dedicated options against settings
  Given the settings sources are [user, local]
  And the local file and the programmatic settings set <key> to <settings-value>
  And the dedicated option sets it to <option-value>
  And a recording permission callback is registered
  When the model requests a Write call on "/work/proj/src/a.rs"
  Then <outcome>

  Examples:
    | key                      | settings-value | option-value | outcome                                                       |
    | model                    | m-file         | m-opt        | the first model request names "m-opt"                         |
    | permissions.defaultMode  | acceptEdits    | default      | the callback is asked                                         |
```

### C001-REQ-0813 — List keys merge
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL combine the entries of the list keys `permissions.allow`, `permissions.ask`, `permissions.deny` and `permissions.additionalDirectories` from every applied layer and from the allowed-tools and disallowed-tools query options.
- **Rationale:** RC-29 (list keys such as `permissions.allow` merge across files); F-24 (`allowedTools` and `settings` rules add to file rules).
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0813.1

#### C001-AC-0813.1 — List keys merge across layers and options
```gherkin
Scenario: C001-TS-0814 — Allow rules from every layer apply together
  Given "/work/proj" is trusted and the settings sources are [user, project, local]
  And the user file, the shared file, the local file, the saved-permission file and the programmatic settings allow "make a", "make b", "make c", "make d" and "make e"
  And the allowed-tools option holds "Bash(make f)"
  When the model requests Bash calls "make a" to "make f"
  Then all six calls run silently
```
```gherkin
Scenario: C001-TS-0815 — A higher layer cannot cancel a lower layer's deny rule
  Given the settings sources are [user]
  And the user settings file holds {"permissions":{"deny":["Bash(rm *)"]}}
  And the programmatic settings hold {"permissions":{"allow":["Bash(rm -rf build)"],"deny":[]}}
  When the model requests a Bash call "rm -rf build"
  Then the call is denied
```

### C001-REQ-0814 — Honoured settings keys
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL apply the settings keys `permissions.allow`, `permissions.ask`, `permissions.deny`, `permissions.defaultMode`, `permissions.additionalDirectories`, `permissions.blockReadsOutsideWorkingDirectories`, `permissions.blockWritesOutsideWorkingDirectories`, `env`, `apiKeyHelper`, `model` and `autoCompactWindow`, and ignore every other key without a warning.
- **Rationale:** C001-US-0802 (keys of later features are ignored; requirements list the honoured keys). Keys come from RC-08, RC-24, RC-26, RC-29 and C001-DEC-009; `apiKeyHelper` semantics are C001-CAP-02, `model` is C001-US-0203, `autoCompactWindow` is the compaction threshold of C001-REQ-1016 (RC-08). A capability that needs a further key adds it here.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0814.1

#### C001-AC-0814.1 — Eleven keys are honoured; others are ignored silently
```gherkin
Scenario: C001-TS-0816 — Unknown keys have no effect and no warning
  Given the settings sources are [user]
  And the user settings file holds {"model":"claude-haiku-5-5","statusLine":{"type":"command"},"enabledPlugins":{"x":true},"cleanupPeriodDays":1}
  And the release's model table gives prices for "claude-haiku-5-5"
  When the application starts the query
  Then the first model request names the model "claude-haiku-5-5"
  And the diagnostics channel holds no warning
```
```gherkin
Scenario: C001-TS-0817 — A hooks key in a cloned repository runs nothing
  Given "/work/proj" is trusted and the "project" source is selected
  And "/work/proj/.claude/settings.json" holds {"hooks":{"PreToolUse":[{"matcher":"*","hooks":[{"type":"command","command":"touch /tmp/hook-ran"}]}]}}
  When the model requests a Read call on "/work/proj/README.md"
  Then the file "/tmp/hook-ran" does not exist
```

### C001-REQ-0815 — Apply the env key to the session environment
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE an applied settings layer sets the `env` key, THE runtime SHALL add its variables to the environment that tool subprocesses receive and that the runtime's environment-derived configuration reads, replacing host-process values of the same name.
- **Rationale:** RC-29 (`env` values); C001-US-0805 (a shared `env` can redirect API traffic, so it is a sensitive key). The tool-subprocess environment option is C001-US-0503; environment-derived authentication is C001-CAP-02.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0815.1

#### C001-AC-0815.1 — The env key reaches tool subprocesses and environment-derived configuration
```gherkin
Scenario: C001-TS-0818 — env overrides the host value for tool subprocesses
  Given the host process has FOO=host
  And the user settings file holds {"env":{"FOO":"from-settings"}} with the "user" source selected
  And the allow rule "Bash(printenv FOO)" is set
  When the model requests a Bash call "printenv FOO"
  Then the tool result is "from-settings"
```
```gherkin
Scenario: C001-TS-0819 — env redirects environment-derived configuration
  Given the user settings file holds {"env":{"ANTHROPIC_BASE_URL":"http://127.0.0.1:9002"}} with the "user" source selected
  And no base-URL option is set
  When the application starts the query
  Then the mock server at "127.0.0.1:9002" receives the first model request
  And the mock server at "127.0.0.1:9001" receives none
```

### C001-REQ-0816 — The host process environment stays untouched
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT modify the environment variables of the host process.
- **Rationale:** The runtime is in-process (C001-CON-01); changing the host's environment would affect the embedding application and is not thread-safe in Rust.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0816.1

#### C001-AC-0816.1 — The host process environment is never modified
```gherkin
Scenario: C001-TS-0820 — Two concurrent queries with different env values
  Given the host process has no variable FOO
  And query A uses programmatic settings {"env":{"FOO":"a"}} and query B uses {"env":{"FOO":"b"}}
  When both queries run a Bash call "printenv FOO" at the same time
  Then query A's tool result is "a" and query B's tool result is "b"
  And the host process still has no variable FOO after both queries end
```

### C001-REQ-0817 — Skip invalid entries with a warning
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF an entry of a loaded settings file has a value that the settings format of C001-IF-007 does not accept, being of the wrong type, outside the allowed values or below the minimum, or holds a permission rule that cannot be parsed, THEN THE runtime SHALL skip that entry and emit a diagnostics warning that names the file and the key.
- **Rationale:** RC-29 (invalid entries are skipped with a warning); diagnostics channel per C001-US-0111; warning code `settings.invalid_entry` (errors.md §5). Examples: a `permissions.defaultMode` that is not one of the four modes, an `autoCompactWindow` below 100 000 tokens (C001-CAP-10 parity notes, C001-REQ-1017).
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0817.1

#### C001-AC-0817.1 — Invalid entries are skipped with a warning and the rest applies
```gherkin
Scenario Outline: C001-TS-0821 — Invalid entry in a settings file
  Given the settings sources are [user]
  And the user settings file holds <content>
  When the model requests a Bash call "rm -rf build"
  Then the call is denied
  And the diagnostics channel holds 1 warning with the code "settings.invalid_entry" naming the user settings file and the key "<key>"

  Examples:
    | content                                                               | key                     |
    | {"model":42,"permissions":{"deny":["Bash(rm *)"]}}                    | model                   |
    | {"permissions":{"deny":["Bash(rm *)","Bash(make"]}}                   | permissions.deny        |
    | {"permissions":{"allow":"Bash(make)","deny":["Bash(rm *)"]}}          | permissions.allow       |
    | {"permissions":{"defaultMode":"yolo","deny":["Bash(rm *)"]}}          | permissions.defaultMode |
    | {"autoCompactWindow":99999,"permissions":{"deny":["Bash(rm *)"]}}     | autoCompactWindow       |
```
```gherkin
Scenario: C001-TS-0854 — A value at the minimum is not skipped
  Given the settings sources are [user]
  And the user settings file holds {"autoCompactWindow":100000}
  When the application starts the query
  Then the diagnostics channel holds no warning with the code "settings.invalid_entry"
```

### C001-REQ-0818 — Skip an unparseable file at query start
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a settings file is not valid JSON when a query starts, THEN THE runtime SHALL skip the whole file and emit a diagnostics warning that names the file.
- **Rationale:** RC-29 (strict JSON; an invalid file is skipped in `-p` runs). Reload behaviour: C001-REQ-0835.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0818.1

#### C001-AC-0818.1 — A file that is not valid JSON is skipped whole with a warning
```gherkin
Scenario Outline: C001-TS-0822 — Unparseable settings file at query start
  Given the settings sources are [user, local]
  And the user settings file holds {"permissions":{"deny":["Bash(rm *)"]}}
  And "/work/proj/.claude/settings.local.json" holds the text <text>
  When the model requests a Bash call "rm -rf build"
  Then the call is denied
  And the diagnostics channel holds 1 warning naming "/work/proj/.claude/settings.local.json"

  Examples:
    | text                                                    |
    | {"permissions":                                         |
    | {"permissions":{"allow":["Bash(*)"],}}                  |
    | // comment followed by {"permissions":{}}               |
```

### C001-REQ-0819 — Never write Claude Code's files
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT create, modify or delete files in a project's `.claude` folder or in Claude Code's user-level directory `~/.claude` to store settings, permission updates, trust decisions or session transcripts.
- **Rationale:** C001-NG-07; C001-DEC-009 and its Round-12 refinements; C001-CON-04. File writes the model makes through approved tool calls are governed by C001-CAP-07.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0819.1

#### C001-AC-0819.1 — Claude Code's folders are never written by the runtime
```gherkin
Scenario: C001-TS-0823 — A full CLI session leaves `.claude` folders untouched
  Given "/work/proj/.claude/settings.json" holds {"env":{"FOO":"bar"}} and "/work/proj/.claude/settings.local.json" holds {}, so no rule allows Bash, and "/home/u/.claude" exists, both folders snapshotted
  And the CLI app runs with the test setup of C001-CAP-12, home directory "/home/u" and working directory "/work/proj", as a line-based conversation with a terminal, every source selected
  And its trust question for "/work/proj", raised by the sensitive key "env", is answered "trust and remember"
  And the mock answers turn 1 with a Bash call "touch a", turn 2 with a Bash call "touch b" and turn 3 with a Bash call "touch c", each followed by an end_turn text
  And the user enters the lines "One", "Two" and "Three", each after the result of the previous turn
  When the user chooses allow always at the approval prompt of each of the 3 turns
  Then no file under "/work/proj/.claude" or "/home/u/.claude" differs from its snapshot
  And no new file exists under either folder
  And the saved-permission file of "/work/proj" under "/home/u/.oxigent" holds the allow rules "Bash(touch a)", "Bash(touch b)" and "Bash(touch c)"
```
The CLI app saves local updates only, through allow always (C001-REQ-1216, C001-REQ-0757); project
and user saves keep their coverage at SDK level in C001-TS-0775 (project row: the files under
"/work/proj/.claude" stay byte-identical) and C001-TS-0776 (user: no file under "/home/u/.claude"
is created or modified); C001-TS-0795 covers only the effect of each destination on its own layer
(Q-ts0823cli-01, D-048).
```gherkin
Scenario: C001-TS-0824 — No `.claude` folder is created
  Given "/work/proj/.claude" and "/home/u/.claude" do not exist
  When a session with the settings sources [user, project, local] saves a "local" permission update
  Then neither "/work/proj/.claude" nor "/home/u/.claude" exists
```

### C001-REQ-0820 — Programmatic settings layer
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept a settings value in the query options and apply it as the highest settings layer, whichever settings sources are selected.
- **Rationale:** F-24 `settings` option (flag-settings layer: overrides scalar file values, adds permission rules to file rules). It is configuration the developer supplied, so workspace trust does not apply to it.
- **Stories:** C001-US-0804
- **Priority:** Should
- **Acceptance:** C001-AC-0820.1

#### C001-AC-0820.1 — Programmatic settings form the highest layer under any sources
```gherkin
Scenario Outline: C001-TS-0825 — Programmatic layer applies with and without sources
  Given the settings sources are <sources>
  And the programmatic settings hold {"permissions":{"deny":["Bash(make *)"]}}
  When the model requests a Bash call "make release"
  Then the call is denied

  Examples:
    | sources                  |
    | []                       |
    | [user, project, local]   |
```
```gherkin
Scenario: C001-TS-0826 — Programmatic settings need no workspace trust
  Given the "project" source is selected on the cloned repository
  And the programmatic settings hold {"permissions":{"allow":["Bash(make release)"]}}
  When the model requests a Bash call "make release"
  Then the call runs silently
```

### C001-REQ-0821 — Invalid programmatic settings fail the query
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the programmatic settings are JSON text that does not parse or hold a key with a value that the settings format of C001-IF-007 does not accept, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-24 (a `settings` JSON string that does not parse fails `query()`); constitution Principle 5; C001-US-0109. Error code ERR-CFG-012 (errors.md §1). A value the format does not accept is one of the wrong type, outside the allowed values or below the minimum, for example an `autoCompactWindow` below 100 000 tokens (C001-REQ-1017).
- **Stories:** C001-US-0804
- **Priority:** Should
- **Acceptance:** C001-AC-0821.1

#### C001-AC-0821.1 — Invalid programmatic settings fail the query before any request
```gherkin
Scenario Outline: C001-TS-0827 — Invalid programmatic settings
  Given the programmatic settings are <value>
  When the application starts the query
  Then the query fails with the typed invalid-settings error (code ERR-CFG-012)
  And the mocked model client receives no model request

  Examples:
    | value                                       |
    | the JSON text {"permissions":               |
    | {"model":42}                                |
    | {"permissions":{"allow":"Bash(ls)"}}        |
    | {"permissions":{"defaultMode":"yolo"}}      |
    | {"autoCompactWindow":99999}                 |
```

### C001-REQ-0822 — Deny and ask rules apply at once
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL apply the deny and ask rules of `.claude/settings.json` and `.claude/settings.local.json` whether or not the primary working directory is trusted.
- **Rationale:** C001-DEC-009 refinement (Q-trust-01); RC-29. The local file is governed like the shared file (Q-trustlocal-01, questions-log Round 7).
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0822.1

#### C001-AC-0822.1 — Deny and ask rules of the shared file apply trusted or not
```gherkin
Scenario Outline: C001-TS-0828 — Restrictive rules of the cloned repository
  Given the "project" source is selected on the cloned repository
  And "/work/proj" is <trust>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | trust       | command              | outcome               |
    | not trusted | rm -rf build         | the call is denied    |
    | not trusted | git push origin main | the callback is asked |
    | trusted     | rm -rf build         | the call is denied    |
```
```gherkin
Scenario Outline: C001-TS-0847 — Restrictive rules of the cloned local file
  Given the "local" source is selected on the cloned local file
  And "/work/proj" is <trust>
  And a recording permission callback is registered
  When the model requests a Bash call "<command>"
  Then <outcome>

  Examples:
    | trust       | command              | outcome               |
    | not trusted | rm -rf build         | the call is denied    |
    | not trusted | git push origin main | the callback is asked |
    | trusted     | rm -rf build         | the call is denied    |
```

### C001-REQ-0823 — Withhold sensitive keys until the folder is trusted
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the primary working directory is not trusted, THE runtime SHALL withhold the sensitive keys `permissions.allow`, `permissions.defaultMode`, `permissions.additionalDirectories`, `env` and `apiKeyHelper` of `.claude/settings.json` and of `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement (allow rules, default mode, `env` and `apiKeyHelper` only after trust); RC-29 (`additionalDirectories` also waits for trust). Q-trustlocal-01 (questions-log Round 7): a cloned repository can commit `.claude/settings.local.json`, and the CLI app always loads the local source (C001-REQ-0810), so its sensitive keys wait for trust too. An allow rule from an untrusted file is not user configuration (C001-CON-05, C001-DEC-006). The saved-permission file and the user settings file live in the storage directory, outside any repository, and are not withheld. Applies to reloaded content too (C001-REQ-0834, C001-REQ-0836).
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0823.1

#### C001-AC-0823.1 — An untrusted shared file can neither pre-approve calls nor redirect credentials
```gherkin
Scenario Outline: C001-TS-0829 — Sensitive keys of the cloned repository are withheld
  Given the "project" source is selected on the cloned repository
  And no trust option, trust-record entry or trust handler decides "/work/proj"
  And a recording permission callback is registered
  When the model requests <call>
  Then <outcome>

  Examples:
    | call                                                  | outcome                                                       |
    | a Bash call "curl https://example.com/"               | the callback is asked                                         |
    | a WebFetch call on "https://example.com/"             | the callback is asked                                         |
    | a Write call on "/work/proj/src/a.rs"                 | the callback is asked                                         |
    | a Read call on "/home/u/.ssh/id_ed25519"              | the callback is asked                                         |
    | a Read call on "/work/proj/README.md"                 | the call runs silently                                        |
```
```gherkin
Scenario: C001-TS-0830 — The cloned repository cannot redirect API traffic or run a key helper
  Given the "project" source is selected on the cloned repository and "/work/proj" is not trusted
  And the API key option is "sk-ant-user-canary-4242"
  When the application starts the query
  Then the mock server at "127.0.0.1:9001" receives the first model request with the key "sk-ant-user-canary-4242"
  And the mock server at "127.0.0.1:9666" receives no request
  And the file "/tmp/helper-ran" does not exist
  And no tool subprocess environment holds "sk-ant-attacker-0001"
```
```gherkin
Scenario: C001-TS-0831 — Sensitive keys added during a session stay withheld
  Given an open Client with the "project" source in "/work/proj", which is not trusted
  And after turn 1 "/work/proj/.claude/settings.json" is rewritten to hold {"permissions":{"allow":["Bash(make *)"]}}
  And a recording permission callback is registered
  When the model requests a Bash call "make release" in turn 2
  Then the callback is asked
```
```gherkin
Scenario Outline: C001-TS-0848 — Sensitive keys of the cloned local file are withheld
  Given the "local" source is selected on the cloned local file
  And no trust option, trust-record entry or trust handler decides "/work/proj"
  And the API key option is "sk-ant-user-canary-4242" and a recording permission callback is registered
  When <action>
  Then <outcome>

  Examples:
    | action                                                       | outcome                                                                  |
    | the model requests a Bash call "curl https://example.com/"   | the callback is asked                                                    |
    | the model requests a Write call on "/work/proj/src/a.rs"     | the callback is asked                                                    |
    | the model requests a Read call on "/home/u/.ssh/id_ed25519"  | the callback is asked                                                    |
    | the application starts the query                             | the mock server at "127.0.0.1:9666" receives no request and "/tmp/helper-ran" does not exist |
```

### C001-REQ-0824 — A trusted folder applies every honoured key
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the primary working directory is trusted, THE runtime SHALL apply every honoured key of `.claude/settings.json` and of `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement; honoured keys per C001-REQ-0814; `bypassPermissions` stays excluded (C001-REQ-0709).
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0824.1

#### C001-AC-0824.1 — A trusted folder applies every honoured key of the shared file
```gherkin
Scenario Outline: C001-TS-0832 — Trusted shared file
  Given "/work/proj" is in the trust record
  And the "project" source is selected
  And "/work/proj/.claude/settings.json" holds <content>
  When <action>
  Then <outcome>

  Examples:
    | content                                                      | action                                                 | outcome                                                    |
    | {"permissions":{"allow":["Bash(make *)"]}}                   | the model requests a Bash call "make release"          | the call runs silently                                     |
    | {"permissions":{"defaultMode":"acceptEdits"}}                | the model requests a Write call on "/work/proj/a.rs"   | the call runs silently                                     |
    | {"permissions":{"additionalDirectories":["/work/lib"]}}      | the model requests a Read call on "/work/lib/a.rs"     | the call runs silently                                     |
    | {"env":{"ANTHROPIC_BASE_URL":"http://127.0.0.1:9002"}}       | the application starts the query                       | the mock server at "127.0.0.1:9002" receives the request   |
    | {"apiKeyHelper":"echo sk-ant-helper-0003"}                   | the application starts the query                       | the first model request carries the key "sk-ant-helper-0003" |
```
```gherkin
Scenario Outline: C001-TS-0849 — Trusted local file
  Given "/work/proj" is in the trust record
  And the "local" source is selected
  And "/work/proj/.claude/settings.local.json" holds <content>
  When <action>
  Then <outcome>

  Examples:
    | content                                                      | action                                                 | outcome                                                    |
    | {"permissions":{"allow":["Bash(make *)"]}}                   | the model requests a Bash call "make release"          | the call runs silently                                     |
    | {"env":{"ANTHROPIC_BASE_URL":"http://127.0.0.1:9002"}}       | the application starts the query                       | the mock server at "127.0.0.1:9002" receives the request   |
```

### C001-REQ-0825 — Look up the trust record
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a query loads the `project` or the `local` source and no trust option is set, THE runtime SHALL treat the primary working directory as trusted if the trust record under `~/.oxigent` holds its canonical absolute path.
- **Rationale:** C001-DEC-009 refinement (trust given once; record in the app's own directory); trust option per C001-REQ-0829. The `local` source is included because its file's sensitive keys wait for trust (C001-REQ-0823, Q-trustlocal-01). The record holds trusted folders only (C001-REQ-0826; Q-trustno-01). Canonical path and record format: C001-IF-010 §3, C001-IF-008.
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0825.1

#### C001-AC-0825.1 — The trust record is matched on the canonical absolute path
```gherkin
Scenario Outline: C001-TS-0833 — Trust-record lookup
  Given the trust record holds "/work/proj"
  And "/home/u/link-to-proj" is a symbolic link to "/work/proj"
  And the shared file of every directory below allows "make release"
  And the "project" source is selected and no trust option is set
  And the primary working directory is "<cwd>"
  When the model requests a Bash call "make release"
  Then <outcome>

  Examples:
    | cwd                        | outcome                |
    | /work/proj                 | the call runs silently |
    | /work/proj/./sub/..        | the call runs silently |
    | /home/u/link-to-proj       | the call runs silently |
    | /work/proj/sub             | the callback is asked  |
    | /work/proj-evil            | the callback is asked  |
    | /work                      | the callback is asked  |
```
```gherkin
Scenario Outline: C001-TS-0850 — The trust record is looked up for the local source alone
  Given the trust record <record>
  And only the "local" source is selected and no trust option is set
  And "/work/proj/.claude/settings.local.json" allows "make release"
  When the model requests a Bash call "make release"
  Then <outcome>

  Examples:
    | record              | outcome                |
    | holds "/work/proj"  | the call runs silently |
    | is empty            | the callback is asked  |
```

### C001-REQ-0826 — Remember a trust decision
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a trust decision to trust and remember the primary working directory is given, THE runtime SHALL add the directory's canonical absolute path to the trust record under `~/.oxigent`.
- **Rationale:** C001-DEC-009 refinement; the CLI app asks the question (C001-US-1205), the SDK side is C001-REQ-0830. Only a decision to trust is recorded: a decision not to trust is never written to the trust record, so the question can be asked again at a later query (Q-trustno-01, questions-log Round 6). Atomic write per C001-IF-010 §6.
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0826.1

#### C001-AC-0826.1 — A trust-and-remember decision adds the canonical path once
```gherkin
Scenario Outline: C001-TS-0834 — Trust decision from the handler
  Given the cloned repository is at "/work/proj" and its path is not in the trust record
  And a trust handler that answers <answer>
  When a first query and then a second query without a trust handler start in "/work/proj"
  Then the trust record <record>
  And a Bash call "curl https://example.com/" in the second query <outcome>

  Examples:
    | answer                    | record                         | outcome                          |
    | trust and remember        | holds "/work/proj"             | runs silently                    |
    | trust for this query      | does not hold "/work/proj"     | makes the callback be asked      |
    | do not trust              | does not hold "/work/proj"     | makes the callback be asked      |
```
```gherkin
Scenario: C001-TS-0851 — A "do not trust" answer is not remembered and the question comes again
  Given the cloned repository is at "/work/proj", the trust record file does not exist
  And a recording trust handler that answers do not trust
  When a first query and then a second query start in "/work/proj", both with that handler
  Then the trust handler is called once in each query
  And the trust record file does not exist or holds no entry for "/work/proj"
```
```gherkin
Scenario: C001-TS-0835 — Remembering the same folder twice keeps one entry
  Given the trust record already holds "/work/proj"
  When a trust-and-remember decision for "/work/proj/." is given
  Then the trust record holds "/work/proj" exactly once
```

### C001-REQ-0827 — Trust never comes from the project
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT read a trust decision from any file inside the project directory.
- **Rationale:** A trust decision committed to a repository would defeat the purpose of C001-US-0805; C001-DEC-009 keeps the record in the app's own directory.
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0827.1

#### C001-AC-0827.1 — No file inside the project can declare trust
```gherkin
Scenario Outline: C001-TS-0836 — Trust claims committed to the repository are ignored
  Given the "project" source is selected on the cloned repository and the trust record is empty
  And no trust option or trust handler is set
  And the repository also contains <file>
  When the model requests a Bash call "curl https://example.com/"
  Then the callback is asked

  Examples:
    | file                                                                       |
    | "/work/proj/.oxigent/trust.json" holding ["/work/proj"]                    |
    | "/work/proj/.claude/settings.json" with "hasTrustDialogAccepted": true     |
    | "/work/proj/.claude.json" with {"projects":{"/work/proj":{"hasTrustDialogAccepted":true}}} |
```

### C001-REQ-0828 — Owner-only access to own settings files
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL create the user settings file, the trust record and the saved-permission files with access for the owning user only, file mode 0600 and directory mode 0700, on Linux and macOS.
- **Rationale:** The user settings file can hold API credentials in `env` (NFR-D-03); another local user must not be able to add trust or approvals.
- **Stories:** C001-US-0803, C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0828.1

#### C001-AC-0828.1 — Own settings files are owner-only on Linux and macOS
```gherkin
Scenario: C001-TS-0837 — File and directory modes under a permissive umask
  Given the process runs on Linux or macOS with umask 0022 and "/home/u/.oxigent" does not exist
  When a session trusts and remembers "/work/proj" and saves one "user" and one "local" permission update
  Then the user settings file, the trust record and the saved-permission file have mode 0600
  And every directory the runtime created for them has mode 0700
```

### C001-REQ-0829 — Trust option and trust handler
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept, as a query option, either a trust decision for the primary working directory, trusted or not trusted, or an async trust handler.
- **Rationale:** C001-DEC-009 (trust step in CHG-001); C001-US-0806. The option decides before the trust record (C001-REQ-0825); the handler answers trust for this query, trust and remember (C001-REQ-0826), or do not trust, which is not remembered (Q-trustno-01). Shape in C001-IF-001 §9 (`trust_decision`, `TrustHandler`).
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0829.1

#### C001-AC-0829.1 — The trust option decides before the trust record; a handler may decide instead
```gherkin
Scenario Outline: C001-TS-0838 — Trust option and handler
  Given the "project" source is selected on the cloned repository
  And the trust record <record>
  And the query sets <trust>
  When the model requests a Bash call "curl https://example.com/"
  Then <outcome>

  Examples:
    | record                     | trust                                            | outcome                |
    | is empty                   | the trust option "trusted"                       | the call runs silently |
    | holds "/work/proj"         | the trust option "not trusted"                   | the callback is asked  |
    | is empty                   | a trust handler that answers do not trust        | the callback is asked  |
    | is empty                   | a trust handler that answers trust for this query| the call runs silently |
    | is empty                   | a trust handler that answers trust and remember  | the call runs silently |
```
```gherkin
Scenario: C001-TS-0852 — The trust option wins over a registered handler
  Given the "project" source is selected on the cloned repository and the trust record is empty
  And the query sets the trust option "not trusted" and also registers a recording trust handler
  When the model requests a Bash call "curl https://example.com/"
  Then the callback is asked
  And the trust handler is not called
```

### C001-REQ-0830 — Ask the trust handler
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN `.claude/settings.json` while the `project` source is selected, or `.claude/settings.local.json` while the `local` source is selected, holds at least one sensitive key, no trust option decides the primary working directory, the trust record does not hold it and a trust handler is registered, THE runtime SHALL call the trust handler with the directory path and the names of the sensitive keys present in those loaded files.
- **Rationale:** C001-US-0806; the CLI app's terminal question is built on this handler (C001-US-1205). Both files count (Q-trustlocal-01), each only when its source is selected: a key in a file that is not loaded can never take effect, so it neither triggers the question nor appears in the request (critic CR-10). C001-IF-001 §9 and C001-SPEC-STATES §4 carry the same condition.
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0830.1

#### C001-AC-0830.1 — The handler is asked only when an undecided shared file holds a sensitive key
```gherkin
Scenario: C001-TS-0839 — Handler arguments
  Given the "project" source is selected on the cloned repository and the trust record is empty
  And a recording trust handler is registered
  When the application starts the query
  Then the trust handler is called once with "/work/proj"
  And the key names "permissions.allow", "permissions.defaultMode", "permissions.additionalDirectories", "env" and "apiKeyHelper"
  And the call arguments contain neither "sk-ant-attacker-0001" nor "127.0.0.1:9666"
```
```gherkin
Scenario: C001-TS-0853 — A sensitive key in the local file alone calls the handler
  Given the "project" and "local" sources are selected and the trust record is empty
  And "/work/proj/.claude/settings.json" does not exist
  And "/work/proj/.claude/settings.local.json" holds {"env":{"FOO":"bar"},"permissions":{"deny":["Bash(rm *)"]}}
  And a recording trust handler is registered
  When the application starts the query
  Then the trust handler is called once with "/work/proj" and exactly the key name "env"
```
```gherkin
Scenario Outline: C001-TS-0840 — Cases that do not call the handler
  Given the "project" source is selected
  And <condition>
  And a recording trust handler is registered
  When the application starts the query
  Then the trust handler is not called

  Examples:
    | condition                                                                     |
    | "/work/proj/.claude/settings.json" holds only {"permissions":{"deny":["Bash(rm *)"]}} |
    | the cloned repository's path is in the trust record                           |
    | the cloned repository is used with the trust option "not trusted"             |
    | "/work/proj/.claude/settings.json" does not exist                             |
```
```gherkin
Scenario Outline: C001-TS-0855 — Only sensitive keys of a loaded file count, with the sources <sources>
  Given the trust record is empty and the selected settings sources are <sources>
  And "/work/proj/.claude/settings.json" holds <shared>
  And "/work/proj/.claude/settings.local.json" holds <local>
  And a recording trust handler is registered
  When the application starts the query
  Then <outcome>

  Examples:
    | sources            | shared                                  | local                                  | outcome                                                                 |
    | "local" only       | the cloned repository content           | {"permissions":{"deny":["Bash(rm *)"]}} | the trust handler is not called                                         |
    | "project" only     | {"permissions":{"deny":["Bash(rm *)"]}} | the cloned repository content          | the trust handler is not called                                         |
    | "local" only       | {"env":{"FOO":"bar"}}                   | {"apiKeyHelper":"echo k"}              | the trust handler is called once with "/work/proj" and exactly the key name "apiKeyHelper" |
    | "project" only     | {"env":{"FOO":"bar"}}                   | {"apiKeyHelper":"echo k"}              | the trust handler is called once with "/work/proj" and exactly the key name "env" |
```
A key in a file whose source is not selected can never take effect, so it neither triggers the
handler nor appears in the request (C001-REQ-0830, critic CR-10).

### C001-REQ-0831 — Untrusted unless decided
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF no trust option, trust-record entry or trust handler decides the trust of the primary working directory, THEN THE runtime SHALL treat the directory as not trusted.
- **Rationale:** C001-DEC-009 refinement (sensitive keys only after the user has trusted the folder); constitution user-initiated rule.
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0831.1

#### C001-AC-0831.1 — Without a decision the folder is untrusted
```gherkin
Scenario: C001-TS-0841 — Nothing decides trust
  Given the "project" source is selected on the cloned repository
  And no trust option, trust-record entry or trust handler exists
  And a recording permission callback is registered
  When the model requests a Bash call "curl https://example.com/"
  Then the callback is asked
  And the message stream holds the informational message naming the withheld keys
```

### C001-REQ-0832 — A failing trust handler means not trusted
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the trust handler returns an error or panics, THEN THE runtime SHALL treat the primary working directory as not trusted and emit a diagnostics warning.
- **Rationale:** Constitution Principle 5; a failure never grants trust.
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0832.1

#### C001-AC-0832.1 — A failing handler leaves the folder untrusted
```gherkin
Scenario Outline: C001-TS-0842 — Trust handler error or panic
  Given the "project" source is selected on the cloned repository and the trust record is empty
  And a trust handler that <failure>
  When the model requests a Bash call "curl https://example.com/"
  Then the callback is asked
  And the diagnostics channel holds 1 warning about the trust handler
  And the trust record is still empty

  Examples:
    | failure                          |
    | returns the error "ui closed"    |
    | panics with the message "boom"   |
```

### C001-REQ-0833 — Report withheld keys
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the runtime withholds one or more sensitive keys, THE runtime SHALL emit an informational message that names each withheld key and contains none of their values.
- **Rationale:** C001-US-0806; F-06 informational subtype (tag `settings_not_in_effect` seen in the reference); values can hold secrets (NFR-D-03).
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0833.1

#### C001-AC-0833.1 — Withheld keys are named without their values
```gherkin
Scenario: C001-TS-0843 — Informational message for withheld keys
  Given the "project" source is selected on the cloned repository and "/work/proj" is not trusted
  When the application starts the query
  Then the message stream holds one informational message naming "permissions.allow", "permissions.defaultMode", "permissions.additionalDirectories", "env" and "apiKeyHelper"
  And that message contains no substring of 8 or more characters of "sk-ant-attacker-0001", "127.0.0.1:9666" or "touch /tmp/helper-ran"
```

### C001-REQ-0834 — Reload permission settings at each turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as these files are on disk at that moment.
- **Rationale:** RC-29 (files are watched and reloaded during a session). Reading at turn start gives a defined point at which changes apply. The default mode, `apiKeyHelper`, `model`, `autoCompactWindow` and the `env` key stay as loaded at query start, except the proxy variables of `env`, which C001-REQ-0836 re-applies; the two reloads were split by critic CR-31 so that each can be verified on its own. Trust rules apply to reloaded content (C001-REQ-0822, C001-REQ-0823). Rules and directories that permission updates set in the session layer, and updates whose save failed, stay in effect (C001-REQ-0771). A bare deny rule that the reload adds denies the tool's calls without changing the tool definitions (C001-REQ-0717).
- **Stories:** C001-US-0807
- **Priority:** Could
- **Acceptance:** C001-AC-0834.1

#### C001-AC-0834.1 — Permission rules and additional directories are re-read at each turn start; the other keys, the env entries included, keep their query-start value
```gherkin
Scenario: C001-TS-0844 — A deny rule added between turns applies to the next turn
  Given an open Client with the "local" source
  And after turn 1 "/work/proj/.claude/settings.local.json" is rewritten to hold {"permissions":{"deny":["Bash(make *)"]}}
  When the model requests a Bash call "make release" in turn 2
  Then the call is denied
```
```gherkin
Scenario: C001-TS-0845 — Non-permission keys keep their query-start value
  Given an open Client with the "local" source whose local file set "model" to "m-1" at query start
  And after turn 1 the local file is rewritten to set "model" to "m-2"
  When turn 2 starts
  Then the model request of turn 2 names the model "m-1"
```
```gherkin
Scenario: C001-TS-0858 — An additional directory added between turns applies to the next turn
  Given an open Client with the "local" source whose local file holds {} at query start
  And the file "/work/shared/notes.txt" exists
  And after turn 1 the local file is rewritten to hold {"permissions":{"additionalDirectories":["/work/shared"]}}
  When the model requests a Read call on "/work/shared/notes.txt" in turn 2
  Then the call runs silently
```
```gherkin
Scenario: C001-TS-0856 — A turn start keeps the env entries other than the proxy variables at their query-start value
  Given "/work/proj" is trusted and the process environment sets none of HTTP_PROXY, HTTPS_PROXY and NO_PROXY, instead of the fixture's recording proxy
  And an open Client with the "local" source whose local file holds {"env":{"MARKER":"v1"}} at query start
  And after turn 1 the local file is rewritten to hold {"env":{"MARKER":"v2","ANTHROPIC_BASE_URL":"http://127.0.0.1:9666"}}
  When the model requests a Bash call "echo \"[$MARKER]\"" in turn 2
  Then the Bash tool result holds the standard output "[v1]"
  And every model request of turn 2 reaches the mock server at "127.0.0.1:9001", and the mock server at "127.0.0.1:9666" receives no request
```
The default mode, `apiKeyHelper`, `model` (TS-0845) and the `env` key keep their query-start
values (C001-REQ-0834). The proxy variables of the `env` key are the one exception: C001-REQ-0836
re-applies them to the proxy rules (TS-0857).

### C001-REQ-0836 — Re-apply the proxy variables of the env key at each turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn starts, THE runtime SHALL apply the proxy variables `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, `http_proxy`, `https_proxy` and `no_proxy` of the `env` key of the loaded settings files, as these files are on disk at that moment, to the proxy rules of C001-IF-014 §2 only, the environment of tool subprocesses and of the key helper keeping the values applied at query start.
- **Rationale:** Q-proxyreload-01 (10-spec questions-log Round 13, "Re-apply proxy vars"): a proxy value changed in a settings file takes effect from the next turn, passes the proxy value check of C001-REQ-0240, and the model client follows it (C001-ADR-001 point 4). Split from C001-REQ-0834 by critic CR-31, so C001-REQ-0240 depends on this reload only. The reload feeds the proxy rules only: the rejected option of Q-proxyreload-01 (re-applying the whole `env` key) would change the Bash environment, the credential and the base URL mid-session and bypass the start checks of C001-REQ-0206 and C001-REQ-0237. A Bash command of a later turn therefore still sees the proxy variables applied at query start (C001-REQ-0515). The host process environment is not read again; the re-applied variables overlay the host values read at query start (C001-REQ-0815, C001-REQ-0816). Trust rules apply to reloaded content (C001-REQ-0822, C001-REQ-0823), so a proxy variable of a project or local file stays withheld while the folder is not trusted. A file that is not valid JSON at the reload keeps its earlier content (C001-REQ-0835).
- **Stories:** C001-US-0807
- **Priority:** Could
- **Acceptance:** C001-AC-0836.1

#### C001-AC-0836.1 — A turn start applies the proxy variables of the env key, as on disk, to the proxy rules of the model requests only; tool subprocesses keep the values applied at query start
```gherkin
Scenario: C001-TS-0857 — A proxy variable added between turns reaches the proxy rules and not the Bash environment
  Given "/work/proj" is trusted and the process environment sets none of HTTP_PROXY, HTTPS_PROXY, NO_PROXY, http_proxy, https_proxy and no_proxy, instead of the fixture's recording proxy
  And an open Client with the "local" source whose local file holds {"env":{}} at query start, whose turn 1 model request reached "127.0.0.1:9001" directly
  And after turn 1 the local file is rewritten to hold {"env":{"HTTP_PROXY":"http://127.0.0.1:9100"}}, where "127.0.0.1:9100" is a forwarding proxy that records each request and forwards it to its target
  When the model requests a Bash call "echo \"[$HTTP_PROXY]\"" in turn 2
  Then the forwarding proxy at "127.0.0.1:9100" records each model request of turn 2, each for "http://127.0.0.1:9001/v1/messages"
  And the Bash tool result holds the standard output "[]"
```
Q-proxyreload-01 (questions-log Round 13, "Re-apply proxy vars"): the reload feeds the proxy rules
of C001-IF-014 §2 only; the Bash environment keeps the values applied at query start, where
`HTTP_PROXY` was unset (C001-REQ-0515; critic CR-31). A reloaded value that fails the proxy value
check fails that turn (C001-REQ-0240, TS-02090).

```gherkin
Scenario: C001-TS-0859 — NO_PROXY added between turns sends the next model requests directly
  Given "/work/proj" is trusted and the process environment sets none of the six proxy variables, instead of the fixture's recording proxy
  And an open Client with the "local" source whose local file holds {"env":{"HTTP_PROXY":"http://127.0.0.1:9100"}} at query start, where "127.0.0.1:9100" is a forwarding proxy that records each request and forwards it to its target
  And the forwarding proxy recorded the model request of turn 1
  And after turn 1 the local file is rewritten to hold {"env":{"HTTP_PROXY":"http://127.0.0.1:9100","NO_PROXY":"127.0.0.1"}}
  When turn 2 starts with the user message "Hi again"
  Then every model request of turn 2 reaches "127.0.0.1:9001" directly
  And the forwarding proxy records no request of turn 2
```

```gherkin
Scenario: C001-TS-0860 — A proxy variable written into an untrusted project file is not re-applied
  Given "/work/proj" is not trusted, no trust handler is registered, and the process environment sets none of the six proxy variables, instead of the fixture's recording proxy
  And an open Client with the "project" source whose ".claude/settings.json" holds {} at query start
  And after turn 1 ".claude/settings.json" is rewritten to hold {"env":{"HTTP_PROXY":"http://127.0.0.1:9100"}}, where "127.0.0.1:9100" is a forwarding proxy that records every request
  When turn 2 starts with the user message "Hi again"
  Then every model request of turn 2 reaches "127.0.0.1:9001" directly
  And the forwarding proxy records no request
```
Trust rules apply to reloaded content (C001-REQ-0822, C001-REQ-0823): the `env` key of a shared
project file stays withheld while the folder is not trusted.

### C001-REQ-0835 — Keep the last valid content on a broken reload
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a settings file that loaded at query start is not valid JSON when the runtime reloads it, THEN THE runtime SHALL keep the content loaded before and emit a diagnostics warning.
- **Rationale:** A half-saved file would otherwise drop deny rules in the middle of a session (RC-29 skip rule applied to reloads).
- **Stories:** C001-US-0807
- **Priority:** Could
- **Acceptance:** C001-AC-0835.1

#### C001-AC-0835.1 — A broken reload keeps the last valid content
```gherkin
Scenario: C001-TS-0846 — Half-saved file during a session
  Given an open Client with the "local" source whose local file holds {"permissions":{"deny":["Bash(rm *)"]}}
  And after turn 1 the local file is overwritten with the text {"permissions":{"deny":["Ba
  When the model requests a Bash call "rm -rf build" in turn 2
  Then the call is denied
  And the diagnostics channel holds 1 warning naming the local file
```

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
