---
id: "C001-CAP-07"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Permissions"
---
# C001-CAP-07 — Requirements

Terms used below (permission engine, ask outcome, working directories, protected path, read-only
command set, bypass opt-in, permission update, saved-permission file, user settings file, session
layer) are defined in `40-domain/glossary-delta.md`. The **session layer** holds the rules and
directories that permission updates with the `session` destination set; it lives in memory only
(C001-REQ-0761, C001-REQ-0769). The permission engine is C001-COMP-005; rule grammar,
Bash analysis and the fixed lists are C001-IF-011; the callback and option shapes are C001-IF-001
§8. A tool call reaches the **ask outcome** at step 2 or step 6 of C001-REQ-0715;
C001-REQ-0703, C001-REQ-0705 and C001-REQ-0748 decide what happens then. The **working
directories** are those of C001-REQ-0739. The own directory `~/.oxigent` is the app's own
directory of C001-DEC-009 (Q-names-02); its file layout is C001-IF-010. Bash permission rules
are not a security boundary (RC-25, RK-6); the threat model is
[architecture.md §6.1](../../60-architecture/architecture.md#61-threat-model). The change is
greenfield, so requirements carry no Delta.

## Permission modes (C001-US-0701)

### C001-REQ-0701 — Permission modes of the slice
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept exactly the permission modes `default`, `acceptEdits`, `dontAsk` and `bypassPermissions` as the permission mode of a query.
- **Rationale:** F-12 kept in part with these four modes (C001-DEC-005); `auto` (RC-27) and `plan` (RC-23) are later.
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0701.1

### C001-REQ-0702 — Start in the default mode
- **Pattern:** event-driven
- **Statement:** WHEN a query starts and neither its options nor its applied settings set a permission mode, THE permission engine SHALL apply the `default` mode.
- **Rationale:** F-12 and RC-24: SDK sessions start in `default` (Manual) since Claude Code 2.1.302. The default mode approves nothing by itself, so it is no built-in approval under the constitution's user-initiated rule.
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0702.1

### C001-REQ-0703 — Deny when nobody can be asked
- **Pattern:** event-driven
- **Statement:** WHEN a tool call reaches the ask outcome and no permission callback is registered, THE permission engine SHALL deny the call.
- **Rationale:** F-12 ("in `default` a call needing approval with no callback is denied"); RC-24. Applies in every mode; the CLI app's unattended runs rely on it (C001-US-1208).
- **Stories:** C001-US-0701, C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0703.1

### C001-REQ-0704 — acceptEdits approves file edits inside the working directories
- **Pattern:** complex
- **Statement:** WHILE the permission mode is `acceptEdits`, WHEN no deny or ask rule matches a Write or Edit call whose target path is inside the working directories and is not a protected path, THE permission engine SHALL approve the call.
- **Rationale:** F-12, RC-24, RC-26 (protected paths still prompt in `acceptEdits`). A mode the user selected counts as user approval only for the calls it approves (constitution, user-initiated rule; C001-DEC-006). `acceptEdits` approves only file edits: WebFetch and WebSearch calls still need an allow rule or reach the ask outcome (C001-REQ-0603), and of the modes only `bypassPermissions` approves a web call without a rule (C001-REQ-0706); Q-acceptedits-01 (questions-log Round 4).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0704.1
- **Open items:** Whether Claude Code's `acceptEdits` also approves shell file-system commands is not covered by C001-R-003. CHG-001 approves Write and Edit calls only, which is equal to or stricter than the reference; not checked against the oracle in CHG-001 (parity notes).

### C001-REQ-0705 — dontAsk denies instead of asking
- **Pattern:** complex
- **Statement:** WHILE the permission mode is `dontAsk`, WHEN a tool call reaches the ask outcome, THE permission engine SHALL deny the call without calling the permission callback.
- **Rationale:** RC-24 ("`dontAsk` denies anything that would prompt").
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0705.1

### C001-REQ-0706 — bypassPermissions approves what no rule stops
- **Pattern:** complex
- **Statement:** WHILE the permission mode is `bypassPermissions`, WHEN no deny or ask rule matches a tool call, THE permission engine SHALL approve the call.
- **Rationale:** F-12 (deny rules apply even in `bypassPermissions`; ask rules reach the callback even in bypass); RC-24; RC-26 (protected paths allowed in `bypassPermissions`).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0706.1

### C001-REQ-0707 — bypassPermissions needs the explicit opt-in
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission-mode option or the programmatic settings request `bypassPermissions` and the application has not given the bypass opt-in, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-12 (`allowDangerouslySkipPermissions: true` required); RC-24 (bypass must be enabled at launch); constitution Principle 5.
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0707.1

### C001-REQ-0708 — No bypassPermissions as root
- **Pattern:** unwanted-behaviour
- **Statement:** IF `bypassPermissions` would take effect while the process runs with effective user ID 0 on Linux or macOS, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** F-12 and RC-24 (bypass refused as root).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0708.1
- **Open items:** the reference documents no equivalent check for an elevated Windows process; none is required in CHG-001.

### C001-REQ-0709 — bypassPermissions never comes from a project-level file
- **Pattern:** unwanted-behaviour
- **Statement:** IF `.claude/settings.json`, `.claude/settings.local.json` or the saved-permission file sets `permissions.defaultMode` to `bypassPermissions`, or the user settings file sets it while the bypass opt-in is absent, THEN THE permission engine SHALL ignore that value and emit a diagnostics warning.
- **Rationale:** RC-24 and RC-29 (`bypassPermissions` does not take effect from project or local settings); C001-DEC-009; C001-US-0701 ("`bypassPermissions` never comes from project or local settings"). Reading: a project-level file never supplies `bypassPermissions`, even with the opt-in; the user settings file supplies it only with the opt-in. The programmatic settings are covered by C001-REQ-0707. Diagnostics channel per C001-US-0111; warning code `settings.bypass_ignored` (errors.md §5).
- **Stories:** C001-US-0701
- **Priority:** Must
- **Acceptance:** C001-AC-0709.1

## Mode change during a session (C001-US-0702)

### C001-REQ-0710 — Apply a new mode to later checks
- **Pattern:** event-driven
- **Statement:** WHEN the application requests a permission-mode change on an open `Client`, THE permission engine SHALL apply the new mode to every permission check that starts after the request completes.
- **Rationale:** F-15 set permission mode kept (C001-DEC-005); needs the multi-turn `Client` (C001-US-0103).
- **Stories:** C001-US-0702
- **Priority:** Must
- **Acceptance:** C001-AC-0710.1

### C001-REQ-0711 — Report the mode in effect
- **Pattern:** event-driven
- **Statement:** WHEN a permission-mode change request completes, THE SDK SHALL return the permission mode now in effect to the caller.
- **Rationale:** F-12 and F-15 (since 0.3.332 `setPermissionMode()` resolves with the mode now in effect).
- **Stories:** C001-US-0702
- **Priority:** Must
- **Acceptance:** C001-AC-0711.1

### C001-REQ-0712 — Announce the new mode in the stream
- **Pattern:** event-driven
- **Statement:** WHEN the permission mode of a session changes, THE runtime SHALL emit a status message that carries the new permission mode.
- **Rationale:** F-06 (`status {status, permissionMode?}`), kept as a Rust type (C001-US-0104).
- **Stories:** C001-US-0702
- **Priority:** Should
- **Acceptance:** C001-AC-0712.1

### C001-REQ-0713 — No switch to bypassPermissions without the opt-in
- **Pattern:** unwanted-behaviour
- **Statement:** IF a permission-mode change requests `bypassPermissions` and the query started without the bypass opt-in or runs under the condition of C001-REQ-0708, THEN THE SDK SHALL return a typed error and keep the current mode.
- **Rationale:** RC-24 (bypass must be enabled at launch, refused as root); constitution Principle 5.
- **Stories:** C001-US-0702
- **Priority:** Must
- **Acceptance:** C001-AC-0713.1

## Allow, ask and deny rules (C001-US-0703)

### C001-REQ-0714 — Rule syntax and sources
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL accept allow, ask and deny rules written as a tool name alone or as a tool name followed by a specifier in parentheses, from the allowed-tools and disallowed-tools query options, the programmatic settings and the applied settings layers.
- **Rationale:** F-12 and RC-24 (`Tool` or `Tool(specifier)`); the allowed-tools option adds allow rules and the disallowed-tools option adds deny rules (F-12, F-13). Layers and merging: C001-REQ-0811, C001-REQ-0813 (C001-CAP-08). Specifier forms: Bash (C001-REQ-0726), Read and Edit (C001-REQ-0737), WebFetch domains (C001-CAP-06), other tools (C001-REQ-0724).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0714.1

### C001-REQ-0715 — Decision order
- **Pattern:** event-driven
- **Statement:** WHEN the model requests a tool call, THE permission engine SHALL decide the call at the first of these steps that applies: (1) a matching deny rule denies it; (1a) a Read call on a spill file of the current session is approved (C001-REQ-0324); (2) a matching ask rule sends it to the ask outcome; (3) the permission mode approves it (C001-REQ-0704, C001-REQ-0706); (4) a matching allow rule approves it; (5) a built-in approval approves it (C001-REQ-0733, C001-REQ-0740); (6) otherwise it reaches the ask outcome.
- **Rationale:** F-12 order without hooks (hooks later, RC-36); RC-24 (the first match wins, specificity does not change the order). Protected paths restrict steps 3 to 5 (C001-REQ-0741); the block-outside settings act at step 1 (C001-REQ-0744, C001-REQ-0745). Step 1a sits between steps 1 and 2 so that deny rules keep their precedence while an ask rule such as `Read` does not stop the model from reading its own spilled output (critic CR-15; C001-SPEC-STATES §3); it is numbered 1a so that the step numbers other requirements cite stay valid.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0715.1

### C001-REQ-0716 — A denied call reaches the model as an error result
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine denies a tool call, THE runtime SHALL send the model an error tool result that states the denial reason, without running the tool.
- **Rationale:** F-12 (deny result with a message); one tool result per tool call (RC-02).
- **Stories:** C001-US-0703, C001-US-0708
- **Priority:** Must
- **Acceptance:** C001-AC-0716.1

### C001-REQ-0717 — A bare deny rule removes the tool
- **Pattern:** optional-feature
- **Statement:** WHERE a deny rule in force when the query or `Client` session starts names a tool without a specifier, THE runtime SHALL omit that tool from the tool definitions sent to the model.
- **Rationale:** RC-24 (a bare tool name in deny removes the tool from the model's context; a scoped rule leaves it); F-13. The rule applies once every built-in tool is registered, so the init message lists only the tools still offered (C001-REQ-0119); order of the definitions: C001-IF-012 §1. Ratified as built (Q-ratifycode-01, 10-spec questions-log Round 18). The definitions are filtered once (C001-IF-012 §1): a bare deny rule added later, by the reload at turn start (C001-REQ-0834) or by a permission update (C001-REQ-0757), leaves the tool definitions unchanged and denies the tool's calls at step 1 of C001-REQ-0715, which keeps the stable prefix of C001-REQ-0227 byte-identical (critic CR-49).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0717.1

### C001-REQ-0718 — Allow rules are not a whitelist
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL keep every available tool that no bare deny rule names in the tool definitions sent to the model, whether or not an allow rule names it.
- **Rationale:** F-12 (`allowedTools` auto-approves and is not a whitelist); tool availability is C001-US-0303.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0718.1

### C001-REQ-0719 — The `*` tool name in deny and ask rules
- **Pattern:** event-driven
- **Statement:** WHEN the tool name of a deny or ask rule is `*`, THE permission engine SHALL match the rule against calls of every tool.
- **Rationale:** F-12 and RC-24 (tool-name globs `*` in deny and ask rules); the `mcp__*` form comes with MCP (RC-37, later).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0719.1

### C001-REQ-0720 — No tool-name glob in allow rules
- **Pattern:** unwanted-behaviour
- **Statement:** IF the tool-name part of an allow rule, the rule text before its first `(`, contains `*`, THEN THE permission engine SHALL ignore the rule and emit a diagnostics warning instead of reporting a parse error.
- **Rationale:** F-12 and RC-24 (allow globs only after a literal `mcp__<server>__`); MCP tools are later (RC-37), so no allow glob is valid in CHG-001. The check runs on the rule text before the rule grammar of C001-IF-011 §2, so an allow rule `Web*` is ignored with this warning, while a deny or ask rule `Web*` is a parse error (C001-REQ-0725, C001-REQ-0817): `*` alone is the only tool name with a star (C001-REQ-0719). Ratified as built (Q-ratifycode-01, 10-spec questions-log Round 18).
- **Stories:** C001-US-0703
- **Priority:** Should
- **Acceptance:** C001-AC-0720.1

### C001-REQ-0721 — Edit rules cover every file-writing tool
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL match `Edit(...)` rules against calls of both file-writing tools, Edit and Write.
- **Rationale:** F-12 (`Edit(path)` governs all file-writing tools); RC-10.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0721.1

### C001-REQ-0722 — A Read deny rule also blocks writes
- **Pattern:** event-driven
- **Statement:** WHEN a Read deny rule matches the target path of an Edit or Write call, THE permission engine SHALL deny the call.
- **Rationale:** RC-10 (a `Read(...)` deny blocks Edit and Write on that path); RC-13.
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0722.1

### C001-REQ-0723 — Warn about rules that cannot match
- **Pattern:** unwanted-behaviour
- **Statement:** IF a rule for Write, Glob or Grep has a path specifier, or an allow rule has a `param:value` specifier, THEN THE permission engine SHALL ignore the rule and emit a diagnostics warning.
- **Rationale:** RC-24 (Write, Glob and Grep path rules do not match; use `Edit(...)` and `Read(...)`); RC-10 (parameter-level rules are deny and ask rules).
- **Stories:** C001-US-0703
- **Priority:** Should
- **Acceptance:** C001-AC-0723.1

### C001-REQ-0724 — Parameter-level deny and ask rules
- **Pattern:** optional-feature
- **Statement:** WHERE a deny or ask rule for a tool other than Bash, Read, Edit and WebFetch has a specifier of the form `param:value`, THE permission engine SHALL match the rule against calls of that tool whose top-level scalar parameter `param` equals `value`.
- **Rationale:** RC-10 (parameter-level deny and ask rules `Tool(param:value)` on top-level scalar parameters); applies to built-in and custom tools (C001-US-0301).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0724.1

### C001-REQ-0725 — Invalid rules in options fail the query
- **Pattern:** unwanted-behaviour
- **Statement:** IF an allow, ask or deny rule given in the query options or the programmatic settings cannot be parsed, THEN THE SDK SHALL fail the query with a typed error before the first model request.
- **Rationale:** Constitution Principle 5; invalid options are rejected before the first request (C001-US-0110). Invalid rules in files are skipped (C001-REQ-0817).
- **Stories:** C001-US-0703
- **Priority:** Must
- **Acceptance:** C001-AC-0725.1

## Bash command analysis (C001-US-0704)

### C001-REQ-0726 — Bash specifier wildcards
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches the specifier of a Bash rule against a subcommand, THE permission engine SHALL treat `*` as matching any sequence of characters including none, with a trailing ` *` or `:*` also matching the subcommand without arguments.
- **Rationale:** RC-25 (`Bash(ls *)` matches bare `ls`; `Bash(ls*)` also matches `lsof`; `:*` is an equivalent trailing wildcard).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0726.1

### C001-REQ-0727 — Every subcommand must be approved
- **Pattern:** event-driven
- **Statement:** WHEN a Bash command consists of subcommands joined by `&&`, `||`, `;`, `|`, `|&`, `&` or a newline, THE permission engine SHALL approve the command at steps 4 and 5 of C001-REQ-0715 only when each subcommand matches an allow rule or belongs to the read-only command set.
- **Rationale:** RC-25 (compound commands are split; every subcommand must be allowed). The Bash tool uses Git Bash on Windows (Q-winshell-01), so the same Bash-syntax analysis applies on every OS. Parser build-or-reuse is an architecture choice (C001-R-003 §G).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0727.1

### C001-REQ-0728 — Deny and ask rules match any subcommand
- **Pattern:** event-driven
- **Statement:** WHEN a deny or ask rule matches any subcommand of a Bash command, including a subcommand inside a subshell, a command substitution or a loop body, THE permission engine SHALL apply that rule to the whole command.
- **Rationale:** RC-25.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0728.1

### C001-REQ-0729 — Unparseable commands need approval
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Bash command cannot be parsed, THEN THE permission engine SHALL send the command to the ask outcome unless a deny rule matches the whole command text.
- **Rationale:** RC-25 (an unparseable command, for example a trailing `&&`, is not split and prompts).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0729.1

### C001-REQ-0730 — Strip fixed wrappers before matching
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches Bash rules against a subcommand, THE permission engine SHALL first remove the leading wrapper commands `timeout`, `time`, `nice`, `nohup`, `stdbuf`, `command`, `builtin` and `noglob` with their own options and arguments, and a bare `xargs`.
- **Rationale:** RC-25 (fixed wrapper list; `npx`, `docker exec`, `direnv exec` and similar are not stripped).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0730.1

### C001-REQ-0731 — Ignore leading assignments for deny and ask rules
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches deny and ask rules against a subcommand, THE permission engine SHALL ignore every leading variable assignment of the subcommand.
- **Rationale:** RC-25 (any assignment is stripped for deny and ask rules).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0731.1

### C001-REQ-0732 — Only safe leading assignments for allow matching
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches allow rules or the read-only command set against a subcommand that starts with variable assignments, THE permission engine SHALL ignore only assignments to variables of the documented safe-variable list, so that a subcommand with any other leading assignment matches no allow rule and is not read-only.
- **Rationale:** RC-25 (known-safe leading assignments are stripped for allow rules). The safe-variable list is C001-IF-011 §4.5; it contains neither `PATH`, `IFS` nor a variable that selects libraries for the dynamic loader (RC-25 names writes to `PATH` and `IFS` as exceptions).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0732.1

### C001-REQ-0733 — Built-in read-only commands run without a prompt
- **Pattern:** event-driven
- **Statement:** WHEN every subcommand of a Bash command belongs to the read-only command set and no deny or ask rule matches the command, THE permission engine SHALL approve the command.
- **Rationale:** RC-25: a built-in, non-configurable read-only set (`ls`, `cat`, `echo`, `pwd`, `head`, `tail`, `grep`, `find`, `wc`, `which`, `diff`, `stat`, `du`, `cd`, read-only `git` subcommands). The exact list is C001-IF-011 §5; exclusions in C001-REQ-0734 and C001-REQ-0735.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0733.1

### C001-REQ-0734 — Exclusions from the read-only command set
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL exclude from the read-only command set every subcommand that has an option that writes files or runs another command, a path operand outside the working directories, an assignment to `PATH` or `IFS`, a UNC path on Windows, or a length above 10 000 characters.
- **Rationale:** RC-25 exceptions (write-capable flags such as `find -delete` or `find -exec`, writes to `PATH` or `IFS`, UNC paths on Windows, commands over 10 000 characters); path operands follow RC-26 (no approval needed only inside the working directories).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0734.1

### C001-REQ-0735 — No network command in the read-only set
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL NOT approve through the read-only command set any command or `git` subcommand that makes a network call.
- **Rationale:** Constitution, Forbidden technologies (a built-in default is not user approval for a network call); C001-CON-05; C001-DEC-006.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0735.1

### C001-REQ-0736 — Check redirection targets as file accesses
- **Pattern:** event-driven
- **Statement:** WHEN a Bash command reads from or writes to a file through a redirection or a `tee` operand, THE permission engine SHALL decide the command by the stricter of its own decision and the decision for a Read call (input) or an Edit call (output) on each such file.
- **Rationale:** RC-25 (redirection targets and `tee` targets are checked against Edit and Read rules, protected paths and working directories). Strictness order: deny, ask outcome, approve.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0736.1

## Path rules and working directories (C001-US-0705)

### C001-REQ-0737 — Path pattern syntax
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL interpret the specifiers of Read and Edit rules as gitignore-style patterns, matched without regard to case on a case-insensitive file system, in which a `//` prefix marks an absolute path, a `/` prefix a path relative to the primary working directory, a `~/` prefix a path relative to the user's home directory, and a pattern that matches a directory also matches every path below that directory.
- **Rationale:** RC-26; F-12 (path prefixes `//abs` and `/rel-to-cwd`). Case rule: Q-pathnorm-02 (questions-log Round 7, "follow the file system"), so that a case variant such as `SECRETS/` cannot escape a deny rule where the file system resolves it to the same file; how case sensitivity is determined per platform is C001-IF-011 §6. Paths are normalised first (C001-REQ-0738). Directory rule (critic CR-22): C001-IF-011 §3 gives the specifiers gitignore semantics, and in gitignore a pattern that matches a directory also covers everything below it. A deny rule such as `Read(//home/u/.ssh)` therefore protects the files inside that directory, and an allow rule such as `Read(//home/u)` approves reads of every file below `/home/u`. The Glob and Grep suggestion names the search directory (C001-REQ-0768), so saving it approves reads below that directory; the CLI app shows the rule before the user chooses allow always (C001-REQ-1246).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0737.1

### C001-REQ-0738 — Normalise paths before checking them
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine checks a file path, THE permission engine SHALL evaluate rules and working-directory membership on two forms of the path and apply the stricter outcome: the absolute path with `.` and `..` components resolved, and the same path with its symbolic links resolved, which for a path that does not exist yet means the symbolic links of its deepest existing ancestor directory, comparing path components without regard to case on a case-insensitive file system.
- **Rationale:** RC-26 boundary ("cannot silently touch files outside my project", C001-US-0705). Q-pathnorm-01 (questions-log Round 7): resolving the deepest existing ancestor stops a write through a linked directory from counting as inside the working directories. Q-pathnorm-02 (Round 7): case comparison follows the file system; per-platform determination in C001-IF-011 §6 and §8. The reference's handling of `..` and symbolic links is not stated in C001-R-003.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0738.1

### C001-REQ-0739 — The working directories
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL treat as working directories the primary working directory, the directories of the additional-directories query option, the directories of the applied `permissions.additionalDirectories` settings key and the directories added by permission updates.
- **Rationale:** RC-26 (`--add-dir`, `additionalDirectories`); F-09 (`additionalDirectories`, C001-US-0110); F-12 (`addDirectories` updates, C001-REQ-0757). The settings key is withheld from `.claude/settings.json` and `.claude/settings.local.json` while the folder is not trusted (C001-REQ-0823).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0739.1

### C001-REQ-0740 — Read-only file tools inside the working directories
- **Pattern:** event-driven
- **Statement:** WHEN a Read, Glob or Grep call targets a path inside the working directories and no deny or ask rule matches it, THE permission engine SHALL approve the call.
- **Rationale:** RC-26 (read-only tools need no approval inside the working directory and added directories).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0740.1

### C001-REQ-0741 — Writes to protected paths need approval
- **Pattern:** event-driven
- **Statement:** WHEN a Write or Edit call or a Bash output redirection targets a protected path, THE permission engine SHALL send the call to the ask outcome unless a deny rule matches it or the permission mode is `bypassPermissions`.
- **Rationale:** RC-26 (protected paths prompt in `default` and `acceptEdits`, are denied in `dontAsk` through C001-REQ-0705, and are allowed in `bypassPermissions`). Allow rules and `acceptEdits` do not approve them.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0741.1

### C001-REQ-0742 — The protected paths
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL treat as protected paths every directory named `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`, `.devcontainer`, `.claude` or `.oxigent` with every path inside it, the files `.mcp.json`, `.claude.json`, `.bashrc`, `.zshrc`, `.gitconfig` and `.npmrc`, and the further shell, git and package-manager configuration files listed in C001-IF-011 §6, comparing names without regard to case on a case-insensitive file system.
- **Rationale:** RC-26 protected-path list. Case rule: Q-pathnorm-02 (questions-log Round 7), so that `.GIT/config` is protected where it names the same file as `.git/config`; per-platform determination in C001-IF-011 §6. `.oxigent` is added because the trust record and the saved-permission files live in `~/.oxigent` (C001-DEC-009); a model write there could grant trust or approvals. A project-level `.oxigent/` folder holds no file in CHG-001; its name is reserved (Q-ownfiles-01) and protected by the same entry.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0742.1

### C001-REQ-0743 — Added directories grant file access only
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT load settings files or CLAUDE.md files from additional working directories.
- **Rationale:** RC-26 (additional directories grant file access but not configuration discovery).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0743.1

### C001-REQ-0744 — Block reads outside the working directories
- **Pattern:** optional-feature
- **Statement:** WHERE the applied `permissions.blockReadsOutsideWorkingDirectories` setting is true, THE permission engine SHALL deny every Read, Glob and Grep call that targets a path outside the working directories.
- **Rationale:** RC-26 (settings that restrict the file tools).
- **Stories:** C001-US-0705
- **Priority:** Should
- **Acceptance:** C001-AC-0744.1

### C001-REQ-0745 — Block writes outside the working directories
- **Pattern:** optional-feature
- **Statement:** WHERE the applied `permissions.blockWritesOutsideWorkingDirectories` setting is true, THE permission engine SHALL deny every Write and Edit call and every Bash output redirection that targets a path outside the working directories.
- **Rationale:** RC-26.
- **Stories:** C001-US-0705
- **Priority:** Should
- **Acceptance:** C001-AC-0745.1

### C001-REQ-0746 — Read rules apply to Glob and Grep
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL match Read rules against the search path of Glob and Grep calls, using the primary working directory when a call names no path.
- **Rationale:** RC-26 (`Read(...)` deny applied to Grep and Glob); RC-24.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0746.1

### C001-REQ-0747 — Hide denied files from search results
- **Pattern:** event-driven
- **Statement:** WHEN a Glob or Grep call produces results, THE runtime SHALL omit from them every file that matches a Read deny rule.
- **Rationale:** RC-26 (`Read(...)` deny applies to Grep and Glob); tools are C001-CAP-04.
- **Stories:** C001-US-0705
- **Priority:** Should
- **Acceptance:** C001-AC-0747.1

## Permission callback (C001-US-0706)

### C001-REQ-0748 — Call the permission callback
- **Pattern:** complex
- **Statement:** WHILE the permission mode is not `dontAsk`, WHEN a tool call reaches the ask outcome and a permission callback is registered, THE permission engine SHALL call the callback with the tool name, the tool input and a context that holds the suggested permission updates, the blocked path when there is one, the decision reason and the tool-use ID.
- **Rationale:** F-12 `canUseTool` contract (called only when nothing earlier resolved the call). Callback style per C001-OA-002, relying on C001-AS-03; shape in C001-IF-001 §8 (`PermissionHandler`, `PermissionRequest`). The CLI app's terminal prompt is built on it (C001-US-1204).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0748.1

### C001-REQ-0749 — Suggest an update that would approve the call
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine calls the permission callback for a call whose decision reason (C001-IF-001 §8) is neither `AskRule` nor `ProtectedPath` and that is not a Bash command that cannot be parsed, has no subcommand, has a subcommand whose leading variable assignment makes it match no allow rule (C001-REQ-0732), or has a redirection or `tee` target whose own check (C001-REQ-0736) reaches the ask outcome, THE permission engine SHALL include at least one suggested permission update that would approve the same call if applied, which for a Read, Write, Edit, Glob or Grep call holds an allow rule for the lexical form of its target path or search path and, where the rule for the resolved form differs from that rule under the case rule of C001-IF-011 §6, an allow rule for the resolved form.
- **Rationale:** F-12 (`suggestions` in the callback context); used by the CLI app's "don't ask again" choice (C001-US-1204), which saves the suggestions for later sessions (C001-REQ-1216). The suggestion for a file read is a rule, not a directory (C001-REQ-0768); the suggestion per tool is listed in C001-IF-011 §9. Exclusions, each a call that no update C001-IF-011 §9 may suggest would approve:
  - **Ask rule (decision reason `AskRule`):** the ask rule decides at step 2 of C001-REQ-0715, before the permission mode (step 3) and any allow rule (step 4). Such a call carries no suggestion (C001-REQ-0772; Q-askrulesuggest-01, 10-spec questions-log Round 23; critic CR-46).
  - **Protected path (decision reason `ProtectedPath`):** a call that a protected path sent to the ask outcome is not approvable by rule (C001-REQ-0741) and carries no suggestion either (C001-REQ-0772). The decision reason decides, not the target (C001-IF-011 §9 "Ask rules and protected paths"; critic CR-53): protected paths restrict writes only, so a Read of `/home/u/.bashrc` outside the working directories reaches the callback with another decision reason and gets its Read rule.
  - **Bash commands no allow rule approves:** an unparseable command reaches the ask outcome whatever the allow rules (C001-REQ-0729); a command with no subcommand gives the Bash row of C001-IF-011 §9 nothing to name; a subcommand with a leading assignment that C001-REQ-0732 does not ignore (C001-IF-011 §4.3) matches no allow rule, a bare `Bash` rule included. Only a mode change could approve these, and C001-IF-011 §9 never suggests `SetMode`. What a compound command with such a subcommand carries is defect D-013 in `change.md` (critic CR-52): as built, the rules for its other subcommands, which do not approve the call (`FOO=bar make && cargo build` gets `Bash(cargo build)` only). P-01 chose to fold it into D-012 (Q-bashassignsuggest-01, 10-spec questions-log Round 24).
  - **Redirection and `tee` targets (interim, defect D-012 in `change.md`):** a target is decided as a Read or Edit call (C001-REQ-0736), but the Bash row of C001-IF-011 §9 names subcommands only, so `make > /tmp/x` gets `Bash(make)`, which does not approve the call, and `echo hi > /tmp/x` gets no suggestion. P-01 chose to fix this later (Q-bashredirsuggest-01, 10-spec questions-log Round 23); the exclusion ends when D-012 is fixed.

  D-012 and D-013 are fixed together before C001-M-06 (Q-redirfix-01, 20-plan questions-log Round 7; Q-bashassignsuggest-01).

  Both forms: Q-suggestforms-01 (10-spec questions-log Round 18, defect D-008). The stricter-outcome rule of C001-REQ-0738 (C001-IF-011 §8, unchanged) approves a call only when both forms match an allow rule, so a rule for the lexical form alone would not approve a call through a symbolic link, macOS `/var` (resolved to `/private/var`) or a Windows 8.3 short name. The two rules are compared under the case rule of C001-IF-011 §6 (C001-IF-011 §9 "Both forms"; critic CR-47, CR-53): on Windows, a path whose forms differ only in letter case gets one rule, which matches both forms there.
- **Stories:** C001-US-0706
- **Priority:** Should
- **Acceptance:** C001-AC-0749.1
- **Open items:** The redirection and `tee` exclusion is interim and is removed with the fix of D-012; the same fix covers D-013, both before C001-M-06 (Q-redirfix-01). A target that contains an unquoted expansion cannot be resolved and reaches the ask outcome (C001-IF-011 §4.6), so no Read or Edit rule approves it; the fix of D-012 needs to keep that case excluded.

### C001-REQ-0772 — No suggestion when an ask rule or a protected path asks
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine calls the permission callback with a decision reason that names an ask rule or a protected path, THE permission engine SHALL pass an empty list of suggested permission updates in the callback context.
- **Rationale:** Q-askrulesuggest-01 (10-spec questions-log Round 23, "No suggestion"); critic CR-46. No suggested allow rule would approve such a call: an ask rule decides at step 2 of C001-REQ-0715, before the permission mode and any allow rule, and no allow rule approves a protected path (C001-REQ-0741). A suggestion would mislead: in the CLI app, allow always would save a rule that never takes effect while the ask rule exists, and the next such call would prompt again (C001-US-1204, C001-REQ-1216). The decision reason alone decides, whatever the tool; decision reasons are C001-IF-001 §8, the effect on suggestions C001-IF-011 §9. Both calls are outside the promise of C001-REQ-0749.
- **Stories:** C001-US-0706
- **Priority:** Should
- **Acceptance:** C001-AC-0772.1

### C001-REQ-0768 — Suggest a path rule, not a directory, for file reads
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine suggests permission updates for a Read, Glob or Grep call, THE permission engine SHALL limit the suggestion to one update with an allow rule for the call's target path, the search path for Glob and Grep, and a second allow rule for that path's resolved form only where that rule differs, under the case rule of C001-IF-011 §6, from the rule for the lexical form (C001-REQ-0749), without adding a working directory.
- **Rationale:** Critic CR-3. An added directory widens far more than the call on screen, for every later session once the CLI app saves it (C001-REQ-1216): reads there run without a prompt (C001-REQ-0740), read-only Bash commands with path operands there are approved (C001-REQ-0734), the Bash working directory carries over there (C001-REQ-0510), and in `acceptEdits` writes there are approved (C001-REQ-0704). Answering allow always for `~/notes.txt` would otherwise add the whole home directory. For a Read call, a rule such as `Read(//<absolute path>)` approves reads of that file only; for a Glob or Grep call the rule names the search directory and therefore also approves reads of every path below it (C001-REQ-0737, C001-REQ-0746), still without the Bash, carry-over and `acceptEdits` effects of a working directory. The CLI app shows the rule before the user chooses allow always (C001-REQ-1246). Rule form per tool: C001-IF-011 §9.
- **Parity:** F-12 does not document the suggestion contents of the reference; CHG-001 suggests the narrowest rule. Not checked against the oracle in CHG-001.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0768.1

### C001-REQ-0750 — Run an allowed call
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns allow, THE runtime SHALL run the tool call with the changed input of the result when the result carries one, and with the original input otherwise.
- **Rationale:** F-12 (`{behavior: 'allow', updatedInput?}`). A changed input is first validated (C001-REQ-0751) and checked against deny rules (C001-REQ-0767); it is not sent to the callback again.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0750.1

### C001-REQ-0751 — Validate changed input
- **Pattern:** unwanted-behaviour
- **Statement:** IF the changed input of an allow result fails the tool's input-schema validation, THEN THE runtime SHALL send the model an error tool result without running the tool.
- **Rationale:** RC-10 (input validated before the handler runs); constitution Principle 5.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0751.1

### C001-REQ-0767 — Deny rules still apply to changed input
- **Pattern:** unwanted-behaviour
- **Statement:** IF step 1 of C001-REQ-0715 (a matching deny rule, or a block-outside setting of C001-REQ-0744 or C001-REQ-0745) denies the changed input of an allow result, THEN THE permission engine SHALL deny the call.
- **Rationale:** A deny rule wins in every mode, `bypassPermissions` included (F-12, RC-24), so a changed input must not carry a call past it. Only step 1 is evaluated again: the callback is the resolution of the ask outcome, so ask rules, the mode, allow rules and protected paths are not checked again and the callback is not called a second time. The denial reaches the model through C001-REQ-0716 and the application through C001-REQ-0765. Recommended option of Q-updatedinput-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0767.1

### C001-REQ-0752 — The callback's message is the denial reason
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns deny, THE permission engine SHALL use the message of the result as the denial reason.
- **Rationale:** F-12 (`{behavior: 'deny', message}`); the reason reaches the model through C001-REQ-0716 and the application through C001-REQ-0765.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0752.1

### C001-REQ-0753 — Deny with interrupt
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns deny with the interrupt flag set, THE runtime SHALL interrupt the current turn as an interrupt requested by the application does (C001-US-0108).
- **Rationale:** F-12 (`interrupt?` on the deny result).
- **Stories:** C001-US-0706
- **Priority:** Should
- **Acceptance:** C001-AC-0753.1

### C001-REQ-0754 — No time limit on the callback
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL wait for the result of the permission callback without a time limit.
- **Rationale:** F-12 (the TypeScript SDK has no prompt timeout); a human approval can take any time, and the application can bound it inside its own callback. Interrupt and cancellation still end the wait (C001-REQ-0755).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0754.1

### C001-REQ-0755 — Interrupt or cancel while waiting
- **Pattern:** event-driven
- **Statement:** WHEN the turn is interrupted or the query is cancelled while the permission engine waits for the permission callback, THE permission engine SHALL abandon the tool call without running it.
- **Rationale:** RC-09 (an interrupt cancels the running tool call and the turn); C001-US-0108.
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0755.1

### C001-REQ-0756 — A failing callback denies
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission callback returns an error or panics, THEN THE permission engine SHALL deny the call with the error text as the denial reason.
- **Rationale:** Constitution Principle 5 (no panic on recoverable conditions); a failure never approves a call (C001-CON-05).
- **Stories:** C001-US-0706
- **Priority:** Must
- **Acceptance:** C001-AC-0756.1

## Saved permission updates (C001-US-0707)

### C001-REQ-0757 — Permission update kinds and destinations
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL accept in an allow result permission updates of the kinds add rules, replace rules, remove rules, set mode, add directories and remove directories, each with exactly one destination among `session`, `project`, `local` and `user`.
- **Rationale:** F-12 `PermissionUpdate` variants and destinations (C001-DEC-005 F-12 row).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0757.1

### C001-REQ-0758 — Apply updates to the running session
- **Pattern:** event-driven
- **Statement:** WHEN the permission callback returns allow with permission updates, THE permission engine SHALL apply every update to the session before the next permission check starts.
- **Rationale:** F-12; an approval given once is not asked again (C001-US-0707). A set-mode update to `bypassPermissions` is subject to C001-REQ-0713. Which rules and directories an update changes: C001-REQ-0769 and C001-REQ-0770.
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0758.1

### C001-REQ-0759 — Save project and local updates to the own per-project file
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine applies a permission update with the `project` or `local` destination, THE runtime SHALL save the update to the saved-permission file of the primary working directory under `~/.oxigent`.
- **Rationale:** C001-DEC-009 refinement (Q-permpersist-01: per-project file under the app's own directory, read as a layer above `.claude/settings.local.json`, C001-REQ-0806); C001-NG-07; directory per Q-names-02; never in a project-level `.oxigent/` folder (Q-ownfiles-01). The CLI app's allow-always choice sends its updates with the `local` destination (C001-REQ-1216). Writing Claude Code's files is excluded by C001-REQ-0819.
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0759.1

### C001-REQ-0760 — Save user updates to the user settings file
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine applies a permission update with the `user` destination, THE runtime SHALL save the update to the user settings file under `~/.oxigent` and leave the other keys of that file unchanged.
- **Rationale:** C001-DEC-009 (user-level settings under the app's own directory); C001-REQ-0803.
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0760.1

### C001-REQ-0761 — Session updates stay in memory
- **Pattern:** optional-feature
- **Statement:** WHERE a permission update has the `session` destination, THE runtime SHALL NOT write the update to any file.
- **Rationale:** F-12 (`session` destination).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0761.1

### C001-REQ-0762 — Entry limit of one allow result
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission updates of one allow result hold more than 4096 entries in total, counting each rule and each directory as one entry, THEN THE permission engine SHALL treat the result as a deny.
- **Rationale:** F-12 (at most 4096 entries or the allow is denied).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0762.1

### C001-REQ-0763 — A failed save keeps the session update
- **Pattern:** unwanted-behaviour
- **Statement:** IF saving a permission update to its file fails, THEN THE runtime SHALL keep the update applied to the running session and emit a diagnostics warning that names the file.
- **Rationale:** Constitution Principle 5; diagnostics per C001-US-0111.
- **Stories:** C001-US-0707
- **Priority:** Should
- **Acceptance:** C001-AC-0763.1

### C001-REQ-0764 — Replace saved files atomically
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL replace the saved-permission file and the user settings file atomically, so that a concurrent reader sees either the previous or the new content.
- **Rationale:** Two sessions of one project can save at the same time; a half-written file would be skipped as invalid (C001-REQ-0818) and drop its deny rules. Realized by C001-COMP-006 through the write-then-rename procedure of C001-IF-010 §6. Lost updates between two processes that save at the same moment are prevented by the update lock of C001-IF-010 §5 ([storage-layout.md](../../50-interfaces/storage-layout.md) §5, "Update locks"; defect D-011): a writer that finds the lock held waits in the operating system's lock queue, with no busy retry, for up to 5 s. The order in which waiting writers obtain the lock is not specified, so the lock bounds the wait but does not make writers take turns (critic CR-48); when the lock cannot be taken within 5 s, the update stays applied to the session and a warning is emitted (C001-REQ-0763).
- **Stories:** C001-US-0707
- **Priority:** Should
- **Acceptance:** C001-AC-0764.1

### C001-REQ-0769 — Rule and directory updates change only their destination's layer
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine applies an add-rules, replace-rules, remove-rules, add-directories or remove-directories update, THE permission engine SHALL change only the rules or directories of the layer that the update's destination names — the session layer for `session`, the saved-permission file's layer for `project` and `local`, the user settings file's layer for `user` — where a replace-rules update replaces the rules of its behaviour in that layer and a remove-rules update removes the listed rules that the layer holds.
- **Rationale:** Critic CR-7: F-12 names the update kinds but not the rule set they act on. Acting on the destination's own layer keeps each change in the place the runtime writes (C001-REQ-0759 to C001-REQ-0761) and keeps rules of files the runtime never writes out of reach (C001-REQ-0770, C001-REQ-0819). A destination whose settings source is not selected still has its layer in the session, holding only what updates put there, so the update takes effect for the session (C001-REQ-0758) and is saved to its file. Recommended option of Q-permupdate-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0769.1

### C001-REQ-0770 — Updates never lift rules of options or Claude Code files
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL NOT remove or replace, through a permission update, the primary working directory or a rule or directory that comes from the query options, the programmatic settings, `.claude/settings.json` or `.claude/settings.local.json`.
- **Rationale:** C001-DEC-009 refinement (Q-trust-01): deny and ask rules of a project's `.claude` files apply at once, whatever the trust state (C001-REQ-0822), and the runtime never writes those files (C001-REQ-0819); constitution v3 (a call counts as user-initiated only through user approval). A permission callback therefore cannot lift a project deny rule or narrow the working directories the query was given; to change those rules the user edits the file. Recommended option of Q-permupdate-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0707
- **Priority:** Must
- **Acceptance:** C001-AC-0770.1

### C001-REQ-0771 — Session updates survive the settings reload
- **Pattern:** event-driven
- **Statement:** WHEN the runtime reloads the permission rules and additional directories at the start of a turn (C001-REQ-0834), THE permission engine SHALL keep in effect the rules and directories of the session layer and every update whose save failed (C001-REQ-0763).
- **Rationale:** Critic CR-7: the reload re-reads files only; the session layer is not a file, and a failed save keeps its update applied to the session (C001-REQ-0763), so neither may fall back to the file content. Priority follows C001-REQ-0834. Recommended option of Q-permupdate-01 applied under the fatigue rule (Q-fatigue-01) and confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0707
- **Priority:** Could
- **Acceptance:** C001-AC-0771.1

## Reported denials (C001-US-0708)

### C001-REQ-0765 — Emit a permission-denied message
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine denies a tool call, THE runtime SHALL emit a permission-denied message that carries the tool name, the tool-use ID, the tool input and the denial reason.
- **Rationale:** RC-03 and F-06 (`permission_denied` system subtype).
- **Stories:** C001-US-0708
- **Priority:** Should
- **Acceptance:** C001-AC-0765.1

### C001-REQ-0766 — List denials in the result message
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL list in each result message every tool call that the permission engine denied during that turn, with its tool name, tool-use ID, tool input and denial reason.
- **Rationale:** F-07 (`permission_denials` on every result); the result message is C001-US-0106.
- **Stories:** C001-US-0708
- **Priority:** Should
- **Acceptance:** C001-AC-0766.1

## Parity notes (input to DOD-G-07)

Reference: `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007).

| Requirement | Reference behaviour | Rust behaviour | Parity |
|---|---|---|---|
| C001-REQ-0701 | Modes `default`, `acceptEdits`, `bypassPermissions`, `plan`, `dontAsk`, `auto` (F-12) | Four modes | Difference: `plan` and `auto` later (C001-DEC-005; RC-23, RC-27) |
| C001-REQ-0708 | Bypass refused as root (F-12) | Refused for effective user ID 0 on Linux and macOS | Holds; no Windows check documented in the reference |
| C001-REQ-0715 | Order hooks, deny, ask, mode, allow, `canUseTool` (F-12) | Same order without hooks; built-in approvals before the callback | Difference: hooks later (RC-36) |
| C001-REQ-0720, C001-REQ-0723 | Allow globs after `mcp__<server>__`; Write, Glob and Grep path rules silently never match (F-12, RC-24) | Ignored with a diagnostics warning | Rust adds a warning; MCP later (RC-37) |
| C001-REQ-0725 | Response to an unparseable rule in options not documented | Typed error before the first request | Rust-specific (Principle 5) |
| C001-REQ-0704 | Whether `acceptEdits` also approves shell file-system commands is not stated in C001-R-003 | Write and Edit calls only | Equal or stricter; not checked against the oracle in CHG-001 |
| C001-REQ-0715 | Read of the session's own spill file not documented | Approved after deny rules and before ask rules (step 1a) | Rust-specific |
| C001-REQ-0732 | "Known-safe" assignments stripped for allow rules; list not documented (RC-25) | Documented safe-variable list of C001-IF-011 §4.5, without `PATH`, `IFS` or loader variables | Possible difference in the list; not checked against the oracle in CHG-001 |
| C001-REQ-0734, C001-REQ-0737, C001-REQ-0738, C001-REQ-0742 | Path operands of read-only commands, `..`, symbolic links and letter case: handling not stated in C001-R-003 | Path operands must be inside the working directories; normalised and link-resolved paths (deepest existing ancestor for a new path), stricter outcome; case-insensitive comparison on a case-insensitive file system | Possibly stricter than the reference (Q-pathnorm-01, Q-pathnorm-02) |
| C001-REQ-0741, C001-REQ-0742 | Protected-path list with exceptions under `.claude`; interplay with allow rules not stated (RC-26) | `.oxigent` added; no `.claude` exceptions; allow rules do not approve protected writes | Stricter than or equal to the reference |
| C001-REQ-0748 | Context also carries `signal`, `mcpServer`, `agentID`, `requestId`, `defaultToNo`, `suppressAlwaysAllowRule`; a `null` result is valid when the app answered the control request itself (F-12) | MCP and subagent fields absent (later); cancellation by interrupt or cancel (C001-REQ-0755); no `null` result (no control protocol) | Capability holds; fields of later features absent |
| C001-REQ-0753 | `interrupt` flag on deny (F-12) | Same | Holds |
| C001-REQ-0767 | Whether an `updatedInput` is checked again against deny rules is not documented (F-12) | Deny rules and block-outside settings checked again; nothing else | Possibly stricter than the reference (Q-updatedinput-01) |
| C001-REQ-0756 | Behaviour of a rejected `canUseTool` promise not documented | Deny with the error text | Rust-specific (Principle 5) |
| C001-REQ-0757 | Destinations also include `cliArg` (F-12) | `session`, `project`, `local`, `user` | Difference: no `cliArg` (no CLI child process) |
| C001-REQ-0768 | Suggestion contents not documented (F-12) | A path rule for file reads (one per path form where the two rules differ under the case rule of C001-IF-011 §6), never a directory | Rust-specific; not checked against the oracle in CHG-001 |
| C001-REQ-0772 | Suggestions for a call sent to the callback by an ask rule or a protected path not documented (F-12) | No suggestion | Rust-specific; not checked against the oracle in CHG-001 |
| C001-REQ-0769, C001-REQ-0770, C001-REQ-0771 | `localSettings` and `projectSettings` updates edit the `.claude` files, so a remove update can drop their rules (F-12, RC-24); the rule set a `session` update acts on is not documented | Each update acts on its destination's own layer; rules of the options and the `.claude` files are never removed; session changes survive the turn-start reload | Difference by C001-DEC-009 (Q-permupdate-01) |
| C001-REQ-0759 | `project` updates go to the shared `.claude/settings.json`, `local` updates to `.claude/settings.local.json` (F-12, RC-24) | Both saved to the own per-project file under `~/.oxigent` | Difference by C001-DEC-009: saved rules are not shared with teammates or with Claude Code |
| C001-REQ-0760 | `user` updates go to `~/.claude/settings.json` | Saved to the user settings file under `~/.oxigent` | Difference by C001-DEC-009 |
| C001-REQ-0766 | `permission_denials` items carry tool name, tool-use ID and input (F-07) | Same plus the denial reason | Rust adds the reason |
| — | Subagent mode inheritance; `permissionPrompts: 'none'`; `AskUserQuestion` through `canUseTool` (F-12) | Not in CHG-001 | Later (F-22, RC-23) |
