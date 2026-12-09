---
id: "C001-CAP-08"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Settings and workspace trust"
---
# C001-CAP-08 — Requirements

Terms used below (settings source, settings layer, programmatic settings, user settings file,
shared project settings file, saved-permission file, sensitive keys, workspace trust, trust
record, trust handler, storage directory) are defined in `40-domain/glossary-delta.md`. Settings
and trust are realized by C001-COMP-006. The own directory `~/.oxigent` (in the user's home
directory) is the app's own directory of C001-DEC-009 and Q-names-02; its file layout is
C001-IF-010, the settings format C001-IF-007 and the trust record format C001-IF-008. A
project-level `.oxigent/` folder holds no file in CHG-001; the name is reserved (Q-ownfiles-01).
The **shared project settings file** is `.claude/settings.json`; the **sensitive keys** are those
listed in C001-REQ-0823, and workspace trust governs them in both `.claude/settings.json` and
`.claude/settings.local.json` (Q-trustlocal-01, questions-log Round 7). Defaults follow
Q-settingsdefault-01 and Q-policyfiles-01 (questions-log Round 1). The change is greenfield, so
requirements carry no Delta.

## Settings sources (C001-US-0801)

### C001-REQ-0801 — Settings-sources option
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept, as a query option, a list of settings sources drawn from `user`, `project` and `local`, including the empty list.
- **Rationale:** F-24 kept (C001-DEC-005). Settings sources also decide CLAUDE.md loading (C001-US-1103).
- **Stories:** C001-US-0801
- **Priority:** Must
- **Acceptance:** C001-AC-0801.1

### C001-REQ-0802 — No settings files by default in the SDK
- **Pattern:** event-driven
- **Statement:** WHEN a query starts without the settings-sources option, THE runtime SHALL load no settings file.
- **Rationale:** Q-settingsdefault-01 ("SDK none, CLI all; no CC files"); ideation OQ-5; an embedded agent behaves the same on every machine (C001-US-0801).
- **Stories:** C001-US-0801
- **Priority:** Must
- **Acceptance:** C001-AC-0802.1

### C001-REQ-0803 — The user source
- **Pattern:** optional-feature
- **Statement:** WHERE the `user` source is selected, THE runtime SHALL load the user settings file under `~/.oxigent`, which uses the JSON format and the keys of the project settings files (C001-REQ-0814).
- **Rationale:** C001-DEC-009 (user-level settings under the app's own directory in a documented format); Q-names-02; Q-policyfiles-01 (Claude Code's user-level file is not read).
- **Stories:** C001-US-0801, C001-US-0803
- **Priority:** Must
- **Acceptance:** C001-AC-0803.1

### C001-REQ-0804 — The project source
- **Pattern:** optional-feature
- **Statement:** WHERE the `project` source is selected, THE runtime SHALL load `.claude/settings.json` from the primary working directory without searching its parent directories.
- **Rationale:** C001-DEC-009 (read project files); F-09 and F-24 (`<cwd>/.claude/`, no parent fallback); RC-29. Trust rules: C001-REQ-0822 to C001-REQ-0824.
- **Stories:** C001-US-0801, C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0804.1

### C001-REQ-0805 — The local source
- **Pattern:** optional-feature
- **Statement:** WHERE the `local` source is selected, THE runtime SHALL load `.claude/settings.local.json` from the primary working directory without searching its parent directories.
- **Rationale:** C001-DEC-009; F-24; RC-29.
- **Stories:** C001-US-0801, C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0805.1

### C001-REQ-0806 — The saved-permission layer belongs to the local source
- **Pattern:** optional-feature
- **Statement:** WHERE the `local` source is selected, THE runtime SHALL load the saved-permission file of the primary working directory as a settings layer directly above `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement (Q-permpersist-01: extra layer above `.claude/settings.local.json`); written by C001-REQ-0759. The saved approvals are personal like the local file, so they load with the `local` source.
- **Stories:** C001-US-0801, C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0806.1

### C001-REQ-0807 — No Claude Code user-level or managed-policy settings
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT read Claude Code's user-level settings files or managed-policy settings, whichever settings sources are selected.
- **Rationale:** Q-policyfiles-01 (merged answer with Q-settingsdefault-01); C001-DEC-009 Consequences. Managed-policy settings are the managed-settings files, MDM and server-managed settings of RC-29.
- **Stories:** C001-US-0801, C001-US-0803
- **Priority:** Must
- **Acceptance:** C001-AC-0807.1

### C001-REQ-0808 — Storage directory for tenants and tests
- **Pattern:** optional-feature
- **Statement:** WHERE the application sets the storage-directory option, THE runtime SHALL use that directory in place of `~/.oxigent` for the user settings file, the user memory file, the trust record, the saved-permission files and session storage.
- **Rationale:** F-24 multi-tenant isolation recipe (per-tenant `CLAUDE_CONFIG_DIR`); "for every tenant" (C001-US-0801). The user memory file (`CLAUDE.md` of the storage directory, C001-REQ-1107) moves with the other files (C001-IF-010 §1), so tenants do not share instructions. Option `storage_dir` of C001-IF-001 §9.
- **Stories:** C001-US-0801
- **Priority:** Should
- **Acceptance:** C001-AC-0808.1

### C001-REQ-0809 — A missing file is an empty layer
- **Pattern:** unwanted-behaviour
- **Statement:** IF a settings file of a selected source does not exist, THEN THE runtime SHALL treat its layer as empty without emitting a warning.
- **Rationale:** Most projects have no `.claude/settings.local.json`; a warning would be noise (C001-US-0111).
- **Stories:** C001-US-0801
- **Priority:** Must
- **Acceptance:** C001-AC-0809.1

## Project settings files, precedence and honoured keys (C001-US-0802)

### C001-REQ-0810 — The CLI app loads every source
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL select the `user`, `project` and `local` settings sources for every run.
- **Rationale:** Q-settingsdefault-01 (the CLI app loads the own user file, the project file with workspace trust, the local file and the saved-permission layer through C001-REQ-0806); zero-migration adoption (C001-US-0802).
- **Stories:** C001-US-0802, C001-US-0803
- **Priority:** Must
- **Acceptance:** C001-AC-0810.1

### C001-REQ-0811 — Precedence of scalar keys
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL take each scalar settings key from the highest applied layer that sets it, in the order programmatic settings, saved-permission file, `.claude/settings.local.json`, `.claude/settings.json`, user settings file.
- **Rationale:** RC-29 (local over shared project over user; the command-line layer above them); F-24 (`settings` overrides scalar file values); C001-DEC-009 refinement (saved layer above `.claude/settings.local.json`).
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0811.1

### C001-REQ-0812 — Dedicated options win over settings
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL apply the value of a dedicated query option, such as the permission mode or the model, in preference to the same value from any settings layer.
- **Rationale:** F-24 and RC-29 (command-line values above file values); options per C001-US-0110.
- **Stories:** C001-US-0802, C001-US-0804
- **Priority:** Must
- **Acceptance:** C001-AC-0812.1

### C001-REQ-0813 — List keys merge
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL combine the entries of the list keys `permissions.allow`, `permissions.ask`, `permissions.deny` and `permissions.additionalDirectories` from every applied layer and from the allowed-tools and disallowed-tools query options.
- **Rationale:** RC-29 (list keys such as `permissions.allow` merge across files); F-24 (`allowedTools` and `settings` rules add to file rules).
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0813.1

### C001-REQ-0814 — Honoured settings keys
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL apply the settings keys `permissions.allow`, `permissions.ask`, `permissions.deny`, `permissions.defaultMode`, `permissions.additionalDirectories`, `permissions.blockReadsOutsideWorkingDirectories`, `permissions.blockWritesOutsideWorkingDirectories`, `env`, `apiKeyHelper`, `model` and `autoCompactWindow`, and ignore every other key without a warning.
- **Rationale:** C001-US-0802 (keys of later features are ignored; requirements list the honoured keys). Keys come from RC-08, RC-24, RC-26, RC-29 and C001-DEC-009; `apiKeyHelper` semantics are C001-CAP-02, `model` is C001-US-0203, `autoCompactWindow` is the compaction threshold of C001-REQ-1016 (RC-08). A capability that needs a further key adds it here.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0814.1

### C001-REQ-0815 — Apply the env key to the session environment
- **Pattern:** optional-feature
- **Statement:** WHERE an applied settings layer sets the `env` key, THE runtime SHALL add its variables to the environment that tool subprocesses receive and that the runtime's environment-derived configuration reads, replacing host-process values of the same name.
- **Rationale:** RC-29 (`env` values); C001-US-0805 (a shared `env` can redirect API traffic, so it is a sensitive key). The tool-subprocess environment option is C001-US-0503; environment-derived authentication is C001-CAP-02.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0815.1

### C001-REQ-0816 — The host process environment stays untouched
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT modify the environment variables of the host process.
- **Rationale:** The runtime is in-process (C001-CON-01); changing the host's environment would affect the embedding application and is not thread-safe in Rust.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0816.1

### C001-REQ-0817 — Skip invalid entries with a warning
- **Pattern:** unwanted-behaviour
- **Statement:** IF an entry of a loaded settings file has a value that the settings format of C001-IF-007 does not accept, being of the wrong type, outside the allowed values or below the minimum, or holds a permission rule that cannot be parsed, THEN THE runtime SHALL skip that entry and emit a diagnostics warning that names the file and the key.
- **Rationale:** RC-29 (invalid entries are skipped with a warning); diagnostics channel per C001-US-0111; warning code `settings.invalid_entry` (errors.md §5). Examples: a `permissions.defaultMode` that is not one of the four modes, an `autoCompactWindow` below 100 000 tokens (C001-CAP-10 parity notes, C001-REQ-1017).
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0817.1

### C001-REQ-0818 — Skip an unparseable file at query start
- **Pattern:** unwanted-behaviour
- **Statement:** IF a settings file is not valid JSON when a query starts, THEN THE runtime SHALL skip the whole file and emit a diagnostics warning that names the file.
- **Rationale:** RC-29 (strict JSON; an invalid file is skipped in `-p` runs). Reload behaviour: C001-REQ-0835.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0818.1

### C001-REQ-0819 — Never write Claude Code's files
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT create, modify or delete files in a project's `.claude` folder or in Claude Code's user-level directory `~/.claude` to store settings, permission updates, trust decisions or session transcripts.
- **Rationale:** C001-NG-07; C001-DEC-009 and its Round-12 refinements; C001-CON-04. File writes the model makes through approved tool calls are governed by C001-CAP-07.
- **Stories:** C001-US-0802
- **Priority:** Must
- **Acceptance:** C001-AC-0819.1

## Programmatic settings (C001-US-0804)

### C001-REQ-0820 — Programmatic settings layer
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept a settings value in the query options and apply it as the highest settings layer, whichever settings sources are selected.
- **Rationale:** F-24 `settings` option (flag-settings layer: overrides scalar file values, adds permission rules to file rules). It is configuration the developer supplied, so workspace trust does not apply to it.
- **Stories:** C001-US-0804
- **Priority:** Should
- **Acceptance:** C001-AC-0820.1

### C001-REQ-0821 — Invalid programmatic settings fail the query
- **Pattern:** unwanted-behaviour
- **Statement:** IF the programmatic settings are JSON text that does not parse or hold a key with a value that the settings format of C001-IF-007 does not accept, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-24 (a `settings` JSON string that does not parse fails `query()`); constitution Principle 5; C001-US-0109. Error code ERR-CFG-012 (errors.md §1). A value the format does not accept is one of the wrong type, outside the allowed values or below the minimum, for example an `autoCompactWindow` below 100 000 tokens (C001-REQ-1017).
- **Stories:** C001-US-0804
- **Priority:** Should
- **Acceptance:** C001-AC-0821.1

## Workspace trust (C001-US-0805)

### C001-REQ-0822 — Deny and ask rules apply at once
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL apply the deny and ask rules of `.claude/settings.json` and `.claude/settings.local.json` whether or not the primary working directory is trusted.
- **Rationale:** C001-DEC-009 refinement (Q-trust-01); RC-29. The local file is governed like the shared file (Q-trustlocal-01, questions-log Round 7).
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0822.1

### C001-REQ-0823 — Withhold sensitive keys until the folder is trusted
- **Pattern:** state-driven
- **Statement:** WHILE the primary working directory is not trusted, THE runtime SHALL withhold the sensitive keys `permissions.allow`, `permissions.defaultMode`, `permissions.additionalDirectories`, `env` and `apiKeyHelper` of `.claude/settings.json` and of `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement (allow rules, default mode, `env` and `apiKeyHelper` only after trust); RC-29 (`additionalDirectories` also waits for trust). Q-trustlocal-01 (questions-log Round 7): a cloned repository can commit `.claude/settings.local.json`, and the CLI app always loads the local source (C001-REQ-0810), so its sensitive keys wait for trust too. An allow rule from an untrusted file is not user configuration (C001-CON-05, C001-DEC-006). The saved-permission file and the user settings file live in the storage directory, outside any repository, and are not withheld. Applies to reloaded content too (C001-REQ-0834, C001-REQ-0836).
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0823.1

### C001-REQ-0824 — A trusted folder applies every honoured key
- **Pattern:** state-driven
- **Statement:** WHILE the primary working directory is trusted, THE runtime SHALL apply every honoured key of `.claude/settings.json` and of `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement; honoured keys per C001-REQ-0814; `bypassPermissions` stays excluded (C001-REQ-0709).
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0824.1

### C001-REQ-0825 — Look up the trust record
- **Pattern:** event-driven
- **Statement:** WHEN a query loads the `project` or the `local` source and no trust option is set, THE runtime SHALL treat the primary working directory as trusted if the trust record under `~/.oxigent` holds its canonical absolute path.
- **Rationale:** C001-DEC-009 refinement (trust given once; record in the app's own directory); trust option per C001-REQ-0829. The `local` source is included because its file's sensitive keys wait for trust (C001-REQ-0823, Q-trustlocal-01). The record holds trusted folders only (C001-REQ-0826; Q-trustno-01). Canonical path and record format: C001-IF-010 §3, C001-IF-008.
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0825.1

### C001-REQ-0826 — Remember a trust decision
- **Pattern:** event-driven
- **Statement:** WHEN a trust decision to trust and remember the primary working directory is given, THE runtime SHALL add the directory's canonical absolute path to the trust record under `~/.oxigent`.
- **Rationale:** C001-DEC-009 refinement; the CLI app asks the question (C001-US-1205), the SDK side is C001-REQ-0830. Only a decision to trust is recorded: a decision not to trust is never written to the trust record, so the question can be asked again at a later query (Q-trustno-01, questions-log Round 6). Atomic write per C001-IF-010 §6.
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0826.1

### C001-REQ-0827 — Trust never comes from the project
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT read a trust decision from any file inside the project directory.
- **Rationale:** A trust decision committed to a repository would defeat the purpose of C001-US-0805; C001-DEC-009 keeps the record in the app's own directory.
- **Stories:** C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0827.1

### C001-REQ-0828 — Owner-only access to own settings files
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL create the user settings file, the trust record and the saved-permission files with access for the owning user only, file mode 0600 and directory mode 0700, on Linux and macOS.
- **Rationale:** The user settings file can hold API credentials in `env` (NFR-D-03); another local user must not be able to add trust or approvals.
- **Stories:** C001-US-0803, C001-US-0805
- **Priority:** Must
- **Acceptance:** C001-AC-0828.1

## Trust decision from the application (C001-US-0806)

### C001-REQ-0829 — Trust option and trust handler
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept, as a query option, either a trust decision for the primary working directory, trusted or not trusted, or an async trust handler.
- **Rationale:** C001-DEC-009 (trust step in CHG-001); C001-US-0806. The option decides before the trust record (C001-REQ-0825); the handler answers trust for this query, trust and remember (C001-REQ-0826), or do not trust, which is not remembered (Q-trustno-01). Shape in C001-IF-001 §9 (`trust_decision`, `TrustHandler`).
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0829.1

### C001-REQ-0830 — Ask the trust handler
- **Pattern:** event-driven
- **Statement:** WHEN `.claude/settings.json` while the `project` source is selected, or `.claude/settings.local.json` while the `local` source is selected, holds at least one sensitive key, no trust option decides the primary working directory, the trust record does not hold it and a trust handler is registered, THE runtime SHALL call the trust handler with the directory path and the names of the sensitive keys present in those loaded files.
- **Rationale:** C001-US-0806; the CLI app's terminal question is built on this handler (C001-US-1205). Both files count (Q-trustlocal-01), each only when its source is selected: a key in a file that is not loaded can never take effect, so it neither triggers the question nor appears in the request (critic CR-10). C001-IF-001 §9 and C001-SPEC-STATES §4 carry the same condition.
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0830.1

### C001-REQ-0831 — Untrusted unless decided
- **Pattern:** unwanted-behaviour
- **Statement:** IF no trust option, trust-record entry or trust handler decides the trust of the primary working directory, THEN THE runtime SHALL treat the directory as not trusted.
- **Rationale:** C001-DEC-009 refinement (sensitive keys only after the user has trusted the folder); constitution user-initiated rule.
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0831.1

### C001-REQ-0832 — A failing trust handler means not trusted
- **Pattern:** unwanted-behaviour
- **Statement:** IF the trust handler returns an error or panics, THEN THE runtime SHALL treat the primary working directory as not trusted and emit a diagnostics warning.
- **Rationale:** Constitution Principle 5; a failure never grants trust.
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0832.1

### C001-REQ-0833 — Report withheld keys
- **Pattern:** event-driven
- **Statement:** WHEN the runtime withholds one or more sensitive keys, THE runtime SHALL emit an informational message that names each withheld key and contains none of their values.
- **Rationale:** C001-US-0806; F-06 informational subtype (tag `settings_not_in_effect` seen in the reference); values can hold secrets (NFR-D-03).
- **Stories:** C001-US-0806
- **Priority:** Must
- **Acceptance:** C001-AC-0833.1

## Settings changes during a session (C001-US-0807)

### C001-REQ-0834 — Reload permission settings at each turn
- **Pattern:** event-driven
- **Statement:** WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as these files are on disk at that moment.
- **Rationale:** RC-29 (files are watched and reloaded during a session). Reading at turn start gives a defined point at which changes apply. The default mode, `apiKeyHelper`, `model`, `autoCompactWindow` and the `env` key stay as loaded at query start, except the proxy variables of `env`, which C001-REQ-0836 re-applies; the two reloads were split by critic CR-31 so that each can be verified on its own. Trust rules apply to reloaded content (C001-REQ-0822, C001-REQ-0823). Rules and directories that permission updates set in the session layer, and updates whose save failed, stay in effect (C001-REQ-0771). A bare deny rule that the reload adds denies the tool's calls without changing the tool definitions (C001-REQ-0717).
- **Stories:** C001-US-0807
- **Priority:** Could
- **Acceptance:** C001-AC-0834.1

### C001-REQ-0836 — Re-apply the proxy variables of the env key at each turn
- **Pattern:** event-driven
- **Statement:** WHEN a turn starts, THE runtime SHALL apply the proxy variables `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, `http_proxy`, `https_proxy` and `no_proxy` of the `env` key of the loaded settings files, as these files are on disk at that moment, to the proxy rules of C001-IF-014 §2 only, the environment of tool subprocesses and of the key helper keeping the values applied at query start.
- **Rationale:** Q-proxyreload-01 (10-spec questions-log Round 13, "Re-apply proxy vars"): a proxy value changed in a settings file takes effect from the next turn, passes the proxy value check of C001-REQ-0240, and the model client follows it (C001-ADR-001 point 4). Split from C001-REQ-0834 by critic CR-31, so C001-REQ-0240 depends on this reload only. The reload feeds the proxy rules only: the rejected option of Q-proxyreload-01 (re-applying the whole `env` key) would change the Bash environment, the credential and the base URL mid-session and bypass the start checks of C001-REQ-0206 and C001-REQ-0237. A Bash command of a later turn therefore still sees the proxy variables applied at query start (C001-REQ-0515). The host process environment is not read again; the re-applied variables overlay the host values read at query start (C001-REQ-0815, C001-REQ-0816). Trust rules apply to reloaded content (C001-REQ-0822, C001-REQ-0823), so a proxy variable of a project or local file stays withheld while the folder is not trusted. A file that is not valid JSON at the reload keeps its earlier content (C001-REQ-0835).
- **Stories:** C001-US-0807
- **Priority:** Could
- **Acceptance:** C001-AC-0836.1

### C001-REQ-0835 — Keep the last valid content on a broken reload
- **Pattern:** unwanted-behaviour
- **Statement:** IF a settings file that loaded at query start is not valid JSON when the runtime reloads it, THEN THE runtime SHALL keep the content loaded before and emit a diagnostics warning.
- **Rationale:** A half-saved file would otherwise drop deny rules in the middle of a session (RC-29 skip rule applied to reloads).
- **Stories:** C001-US-0807
- **Priority:** Could
- **Acceptance:** C001-AC-0835.1

## Parity notes (input to DOD-G-07)

Reference: `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007).

| Requirement | Reference behaviour | Rust behaviour | Parity |
|---|---|---|---|
| C001-REQ-0802 | `settingSources` omitted loads all three sources (F-24) | No settings file loaded | Difference by Q-settingsdefault-01 |
| C001-REQ-0803 | `user` is `~/.claude/settings.json` (F-24) | User settings file under `~/.oxigent` | Difference by C001-DEC-009 |
| C001-REQ-0806 | No saved-permission layer; approvals go to `.claude/settings.local.json` (RC-24) | Own saved-permission file, a layer above `.claude/settings.local.json` | Difference by C001-DEC-009 refinement |
| C001-REQ-0807 | Managed policy, `~/.claude.json` and the user file load regardless of `settingSources` (F-24, RC-29) | None read | Difference by Q-policyfiles-01; `managedSettings` option later |
| C001-REQ-0808 | `CLAUDE_CONFIG_DIR` environment variable moves the home-directory files (F-24, RC-29) | Storage-directory option | Capability holds through an option |
| C001-REQ-0811 | Managed, command line, local, shared project, user (RC-29) | Programmatic, saved-permission, local, shared project, user | Difference: no managed tier; saved layer added |
| C001-REQ-0814 | Full settings schema (RC-29) | Eleven honoured keys; others ignored | Difference: keys of later features ignored |
| C001-REQ-0815, C001-REQ-0816 | Settings `env` applies to the CLI process; the SDK `env` option replaces the child environment (F-09) | Session environment overlay; host environment never modified | Rust-specific (in-process runtime) |
| C001-REQ-0823 | Allow rules, `additionalDirectories` and most `env` values wait for trust (RC-29) | Also `defaultMode` and `apiKeyHelper`, and every `env` value, in `.claude/settings.json` and `.claude/settings.local.json` | Stricter, by C001-DEC-009 refinement and Q-trustlocal-01 |
| C001-REQ-0826 | Trust decisions stored in `~/.claude.json` (RC-29) | Trust record under `~/.oxigent`, holding trusted folders only; a decision not to trust is not recorded | Difference by C001-DEC-009 and Q-trustno-01 |
| C001-REQ-0829 to C001-REQ-0832 | Workspace-trust handling for SDK sessions not documented in C001-R-001 | Trust option or handler; untrusted by default | Rust-specific |
| C001-REQ-0833 | Informational message with tag `settings_not_in_effect` (F-06) | Informational message naming the withheld keys | Holds |
| C001-REQ-0834, C001-REQ-0836 | Files watched and reloaded during a session (RC-29) | Permission rules, directories and the proxy variables of `env` re-read at each turn start; the rest of `env` fixed at query start | Difference: changes apply from the next turn (Q-proxyreload-01) |
| — | `resolveSettings`, `matchDeniedModels`, `filterEscalatingDefaultMode`, `projectConfigRoot` (F-24) | Not in CHG-001 | Later |
