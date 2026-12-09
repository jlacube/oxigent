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
layer, subcommand, matching text, unquoted matching text, evaluating construct, evaluating
subcommand, repository check, session query, console of the runtime process) are defined in `40-domain/glossary-delta.md`. The **session layer** holds the rules and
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
- **Rationale:** F-12 (deny rules apply even in `bypassPermissions`; ask rules reach the callback even in bypass); RC-24; RC-26 (protected paths allowed in `bypassPermissions`). A Bash command that cannot be parsed or nests past the bound and one with a redirection or `tee` target that cannot be resolved are approved too (C001-REQ-0729, C001-REQ-0736; Q-bypassunresolved-01, 10-spec questions-log Round 38).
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
- **Statement:** IF a rule for Write, Glob or Grep has a path specifier, an allow rule has a `param:value` specifier, or a Bash rule has a specifier that names a redirection (C001-IF-011 §3), THEN THE permission engine SHALL ignore the rule and emit a diagnostics warning.
- **Rationale:** RC-24 (Write, Glob and Grep path rules do not match; use `Edit(...)` and `Read(...)`); RC-10 (parameter-level rules are deny and ask rules). Bash rules that name a redirection (critic CR-83; defect D-019): no matching text holds a redirection (C001-REQ-0728) and a redirection target is checked as a Read or Edit call (C001-REQ-0736), so a rule such as `Bash(curl * > *)` could match only a command whose operators are quoted. Which specifiers name a redirection, and the warning code `permissions.rule_never_matches` of all three cases, are C001-IF-011 §3. Code change in C001-T-134 (C001-IF-011 §11).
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
- **Statement:** WHEN the permission engine matches the specifier of a Bash rule against the matching text or the unquoted matching text of a subcommand, other than the specifier of an allow rule against a subcommand that only an exact rule approves (one whose leading assignments C001-REQ-0732 keeps, an evaluating construct or an evaluating subcommand, C001-REQ-0727), THE permission engine SHALL treat `*` as matching any sequence of characters including none, with a trailing ` *` or `:*` also matching the subcommand without arguments.
- **Rationale:** RC-25 (`Bash(ls *)` matches bare `ls`; `Bash(ls*)` also matches `lsof`; `:*` is an equivalent trailing wildcard). The two texts are those of C001-IF-011 §4.4, both without redirections; the unquoted matching text serves deny and ask rules only (C001-REQ-0728). Exceptions, each matched by equality with the whole matching text, `*` read as a literal character (C001-IF-011 §2, §3); none adds specifier syntax (the option "New exact-match specifier syntax" of Q-bashassignrule-01 was rejected), and deny and ask rules still match each of these subcommands as patterns (C001-REQ-0728, C001-REQ-0731):
  - **Kept leading assignments** (defect D-013; Q-bashassignrule-01, 10-spec questions-log Round 30, "Exact rule with the assignment"; C001-IF-011 §4.3; C001-T-133): `Bash(*)` and `Bash(FOO=bar *)` do not approve `FOO=bar make`, while `Bash(FOO=bar make)` does (C001-REQ-0732).
  - **Evaluating constructs and evaluating subcommands** (defect D-027; Q-evalallow-01, Round 34, "Exact rule for the construct"; Q-evalwords-01, Round 35, "Exact rule, every evaluating cmd"; C001-IF-011 §4.2; C001-T-134): `Bash(printf *)` does not approve `printf -v PATH %s ./bin`, and `Bash([[ *)` does not approve `[[ 'a[$(id)]' -eq 0 ]]`; examples in C001-IF-011 §4.2.
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0726.1

### C001-REQ-0727 — Every subcommand must be approved
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine decides, at steps 4 and 5 of C001-REQ-0715, a Bash command that can be parsed, THE permission engine SHALL approve the command only when it has at least one subcommand and each of its subcommands, each evaluating construct counted as one (C001-IF-011 §4.2), matches an allow rule or belongs to the read-only command set, where an evaluating construct or an evaluating subcommand matches an allow rule only when the rule's specifier equals its matching text exactly, `*` read as a literal character.
- **Rationale:** RC-25 (compound commands are split on `&&`, `||`, `;`, `|`, `|&`, `&` and newlines; every subcommand must be allowed). The Bash tool uses Git Bash on Windows (Q-winshell-01), so the same Bash-syntax analysis applies on every OS. Parser build-or-reuse is an architecture choice (C001-R-003 §G). A command without a subcommand reaches the ask outcome with no suggestion (C001-IF-011 §4.2, §9; C001-REQ-0749). Redirections only (critic CR-82): for allow rules and the read-only command set, a simple command made of redirections only (no word, no assignment) is no subcommand, so `make && > out.txt` has the one subcommand `make` and `> out.txt` alone has none; its targets are checked by C001-IF-011 §4.6 (C001-IF-011 §4.2, §4.4 "Empty matching text"). Evaluating constructs and subcommands (defect D-027; Q-evalallow-01, 10-spec questions-log Round 34, "Exact rule for the construct"; Q-evalwords-01, Round 35, "Exact rule, every evaluating cmd"): parts of a command that make the shell evaluate text the analysis does not see, such as `[[ 'a[$(id)]' -eq 0 ]]` or `printf -v PATH %s ./bin`, are no longer approved by an unrelated rule (`Bash(ls)`) or a wildcard rule (`Bash(printf *)`); a bare `Bash` allow rule, having no specifier, matches none of them. Which parts count and their matching texts: C001-IF-011 §4.2, §4.4 "Matching text of an evaluating construct"; never read-only: C001-IF-011 §5 items 3 and 4; the exact rule is suggested (C001-REQ-0749). Builtins that take a name (Q-subscripttest-01, Round 37, "Builtins that take a name"; critic CR-79): a word that holds a `[` followed later by a `$` or a backquote makes a subcommand evaluating only when its command name is a builtin that takes a variable name (C001-IF-011 §4.2 "Evaluating subcommands"), so `unset 'a[$(id)]'` needs its exact rule while `Bash(awk *)` still approves `awk '{ n[$1]++ }' f`. The code change is in C001-T-134 (Q-t133split-01; C001-IF-011 §11).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0727.1

### C001-REQ-0728 — Deny and ask rules match any subcommand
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

### C001-REQ-0729 — Unparseable commands need approval
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Bash command cannot be parsed or nests deeper than the nesting bound of C001-IF-011 §4.1, THEN THE permission engine SHALL send the command to the ask outcome unless a deny rule matches the whole command text or the permission mode is `bypassPermissions`.
- **Rationale:** RC-25 (an unparseable command, for example a trailing `&&`, is not split and prompts). Bypass (Q-bypassunresolved-01, 10-spec questions-log Round 38, "Bypass approves them, as built"; critic CR-77): in `bypassPermissions` such a command is approved by C001-REQ-0706 when no deny or ask rule matches it, which keeps unattended bypass runs usable; rules are matched only against its whole text, so a part of it that a deny rule names can run with no prompt, as a command in `sh -c` can (RK-6). No code change for this mode: it is the built behaviour. Nesting bound (defect D-031, suspected, not yet confirmed by a test; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 4): a deeply nested command could overflow the stack of the analysis and abort the process, which no panic handler catches, against C001-NFR-009; above the bound the command counts as unparseable without being parsed. The bound, the kinds of nesting counted and how they are counted are C001-IF-011 §4.1. The code change, test first, is in C001-T-134 (Q-t133split-01; C001-IF-011 §11).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0729.1

### C001-REQ-0730 — Strip fixed wrappers before matching
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine matches Bash rules against a subcommand, THE permission engine SHALL first remove, repeatedly, the leading wrapper commands `timeout`, `time`, `nice`, `nohup`, `stdbuf`, `command`, `builtin` and `noglob` with their options in every spelling that the wrapper accepts and their arguments, a bare `xargs`, and, from the unquoted matching text only, a leading `exec` or `env` that a command name follows, with its options and, for `env`, its `NAME=value` operands, where a word that starts with `-` and is no listed option of its wrapper, such as `env -S`, ends the removal and keeps that wrapper.
- **Rationale:** RC-25 (fixed wrapper list; `npx`, `docker exec`, `direnv exec`, `sudo` and similar wrappers are not stripped). The options of each wrapper are C001-IF-011 §4.3 item 2 and, for `exec` and `env`, §4.4 "Texts for deny and ask rules".
  - **Spellings** (defect D-029; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 2; C001-IF-011 §4.3 "Spellings of wrapper options"): attached values, grouped one-letter options and long options with the value in the next word, so that the deny rule `Bash(rm -rf *)` matches `nice -n5 rm -rf build`. Code change in C001-T-135.
  - **`xargs`** (defect D-026; Q-readonlypaths-01, Round 34): the subcommand keeps its matching text without `xargs` for every rule kind, but its further arguments come from standard input, so it is never read-only (C001-REQ-0734; C001-IF-011 §4.3 "`xargs`"). Code change in C001-T-135.
  - **`exec` and `env`** (defect D-036; Q-denyrewrite-01, Round 35, "Close the cheap forms"): removed only from the unquoted matching text that deny and ask rules also match (C001-REQ-0728), so `Bash(rm -rf *)` denies `env -i PATH=/bin rm -rf build`, while the matching text keeps them for every rule kind and allow rules and the read-only command set never strip them. `env -S` and `env --split-string` read the command from a string, as `sh -c` does, which no text sees (RK-6). Code change in C001-T-134 (C001-IF-011 §11).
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
- **Statement:** WHEN the permission engine matches allow rules or the read-only command set against a subcommand that starts with variable assignments, THE permission engine SHALL ignore only assignments of a literal value to variables of the documented safe-variable list, when a command name follows them and every leading assignment of the subcommand is such an assignment, so that any other subcommand that starts with assignments is not read-only and matches only an allow rule whose specifier equals its whole matching text, its leading assignments included, with `*` read as a literal character.
- **Rationale:** RC-25 (known-safe leading assignments are stripped for allow rules). The safe-variable list is C001-IF-011 §4.5; it contains neither `PATH`, `IFS` nor a variable that selects libraries for the dynamic loader (RC-25 names writes to `PATH` and `IFS` as exceptions). Literal values and a following command name (critic CR-89; C001-IF-011 §4.3 item 1): `LANG=$X make`, `LANG=C` alone and `LANG=C FOO=bar make` keep all their assignments, so only `Bash(LANG=$X make)`, `Bash(LANG=C)` and `Bash(LANG=C FOO=bar make)` approve them, while `LANG=C make` is matched as `make`. Exact rule (defect D-013; Q-bashassignrule-01, 10-spec questions-log Round 30, "Exact rule with the assignment"): the user can approve such a subcommand by its exact text, as the suggestion of C001-REQ-0749 does with `Bash(FOO=bar make)` for `FOO=bar make`, while a wildcard rule such as `Bash(*)` or `Bash(make *)` and a bare `Bash` rule still never approve a `PATH=`, `LD_PRELOAD=` or other unlisted assignment in front of a command. The whole matching text, which leaves out the subcommand's redirections (C001-REQ-0728), and the literal reading of `*` are C001-IF-011 §4.3 and §4.4. Deny and ask rules still ignore every leading assignment (C001-REQ-0731).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0732.1

### C001-REQ-0733 — Built-in read-only commands run without a prompt
- **Pattern:** event-driven
- **Statement:** WHEN every subcommand of a Bash command belongs to the read-only command set, no deny or ask rule matches the command, and the shell can evaluate no word of the command as a variable name or an arithmetic expression (C001-IF-011 §5 "Words the shell evaluates"), THE permission engine SHALL approve the command.
- **Rationale:** RC-25: a built-in, non-configurable read-only set (`ls`, `cat`, `echo`, `pwd`, `head`, `tail`, `grep`, `find`, `wc`, `which`, `diff`, `stat`, `du`, `cd`, read-only `git` subcommands). The exact list is C001-IF-011 §5; exclusions in C001-REQ-0734 and C001-REQ-0735. Words the shell evaluates (defect D-023; Q-readonlyeval-01, 10-spec questions-log Round 33): bash, and zsh where it is the session's shell, run the command substitutions of an array subscript even in a quoted word (`[ -v 'a[$(cmd)]' ]`, `[[ 'a[$(cmd)]' -eq 0 ]]`) and assign a variable through `printf -v`, so a command whose subcommands are all in the set could still run a command or change `PATH` with no prompt. The approval is decided before the command runs, hence "can evaluate": which words and constructs count, number words excepted, is C001-IF-011 §5 "Words the shell evaluates". The code change is in C001-T-134 (Q-t133split-01).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0733.1

### C001-REQ-0734 — Exclusions from the read-only command set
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

### C001-REQ-0735 — No network command in the read-only set
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL NOT approve through the read-only command set any command or `git` subcommand that makes a network call, every `git` subcommand in a repository that is a partial clone included.
- **Rationale:** Constitution, Forbidden technologies (a built-in default is not user approval for a network call); C001-CON-05; C001-DEC-006. The `git` forms excluded by name are C001-IF-011 §7. Partial clone (defect D-035; Q-gitconfig-01, 10-spec questions-log Round 35, "Repository check in engine"): there `log -p`, `show`, `diff` and `blame` fetch missing objects from the remote, so no `git` subcommand is read-only in such a repository; how a partial clone is recognised is item 5 of C001-IF-011 §5 "Repository check" (C001-REQ-0734). Included configuration (critic CR-86): a repository whose configuration includes other files (`[include`, `[includeIf`) is not read-only either, because an included file can name a promisor remote that the repository's own files do not show (same item 5). Code change in C001-T-135. A redirection to `/dev/tcp/…` or `/dev/udp/…` is a network connection that bash opens itself; it is a target that cannot be resolved (C001-REQ-0736; defect D-032; C001-T-134).
- **Stories:** C001-US-0704
- **Priority:** Must
- **Acceptance:** C001-AC-0735.1

### C001-REQ-0736 — Check redirection targets as file accesses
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

## Path rules and working directories (C001-US-0705)

### C001-REQ-0737 — Path pattern syntax
- **Pattern:** ubiquitous
- **Statement:** THE permission engine SHALL interpret the specifiers of Read and Edit rules as gitignore-style patterns, matched without regard to case on a case-insensitive file system, in which a `//` prefix marks an absolute path, a `/` prefix a path relative to the primary working directory, a `~/` prefix a path relative to the user's home directory, and a pattern that matches a directory also matches every path below that directory.
- **Rationale:** RC-26; F-12 (path prefixes `//abs` and `/rel-to-cwd`). Case rule: Q-pathnorm-02 (questions-log Round 7, "follow the file system"), so that a case variant such as `SECRETS/` cannot escape a deny rule where the file system resolves it to the same file; how case sensitivity is determined per platform is C001-IF-011 §6. Paths are normalised first (C001-REQ-0738). Directory rule (critic CR-22): C001-IF-011 §3 gives the specifiers gitignore semantics, and in gitignore a pattern that matches a directory also covers everything below it. A deny rule such as `Read(//home/u/.ssh)` therefore protects the files inside that directory, and an allow rule such as `Read(//home/u)` approves reads of every file below `/home/u`. The Glob and Grep suggestion names the search directory (C001-REQ-0768), so saving it approves reads below that directory; the CLI app shows the rule before the user chooses allow always (C001-REQ-1246). Home directory: the `~/` prefix of a rule pattern means the runtime's home directory, not the `HOME` of the shell session that gives the file of a leading `~` in a Bash word (C001-REQ-0773), so under a shell `HOME` other than the runtime's home directory the deny rule `Edit(~/notes/**)` does not match `echo hi > ~/notes/x` (C001-IF-011 §8 "Anchors of relative patterns" and "`~` in Bash words"; defect D-022; Q-tildehome-01, 10-spec questions-log Round 32).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0737.1

### C001-REQ-0738 — Normalise paths before checking them
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine checks a file path, THE permission engine SHALL evaluate rules and working-directory membership on two forms of the path and apply the stricter outcome: the absolute path with `.` and `..` components resolved, and the same path with its symbolic links resolved, which for a path that does not exist yet means the symbolic links of its deepest existing ancestor directory, comparing path components without regard to case on a case-insensitive file system and, on Windows, writing each component as Windows opens it, without its stream suffix and without the trailing dots and spaces that Windows drops.
- **Rationale:** RC-26 boundary ("cannot silently touch files outside my project", C001-US-0705). Q-pathnorm-01 (questions-log Round 7): resolving the deepest existing ancestor stops a write through a linked directory from counting as inside the working directories. Q-pathnorm-02 (Round 7): case comparison follows the file system; per-platform determination in C001-IF-011 §6 and §8. The reference's handling of `..` and symbolic links is not stated in C001-R-003. For a Bash path operand, redirection target or `tee` operand, the paths whose two forms are checked are the files the shell can open (C001-REQ-0734, C001-REQ-0736), with a leading `~` and a Git Bash path without a drive taken as C001-REQ-0773 and C001-REQ-0774 state (split from this requirement for defects D-022 and D-021). Windows names (defect D-033; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 6): Windows opens `.claude.\settings.json` as `.claude\settings.json` and `secret.txt:x` as a stream of `secret.txt`, so without the normalisation a write there escapes the protected-path check (C001-REQ-0742) and a deny rule for `secret.txt`; which dots, spaces and suffixes are removed is C001-IF-011 §8 "Text of the forms". Code change in C001-T-135.
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0738.1

### C001-REQ-0773 — A leading `~` in a Bash word is the shell's `HOME`
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine checks a Bash path operand, redirection target or `tee` operand that starts with an unquoted `~` followed by an unquoted `/` or by nothing, THE permission engine SHALL check the file that the shell opens for that word, with the `~` standing for the shell session's `HOME`.
- **Rationale:** Tilde (defect D-022; Q-tildehome-01, 10-spec questions-log Round 32, fixed with D-021): the shell expands `~` from its own `HOME`, which the session's environment (C001-IF-001 §11) or Git for Windows can set apart from the runtime's home directory; how the session's `HOME` is taken per platform, when it is usable, and that a quoted or escaped `~` stays an ordinary character are C001-IF-011 §8 "`~` in Bash words". The checked path must equal the written file, or a deny or ask rule for the real file is missed and a suggestion names the wrong file (C001-REQ-0736, C001-REQ-0749); RC-26 boundary (C001-US-0705). On Windows, a `HOME` without a drive (`/home/u`) maps through the session's Git Bash mount table (C001-REQ-0774). Not concerned: the paths of the Read, Write, Edit, Glob and Grep tools, which the runtime opens itself, and the `~/` prefix of rule patterns (C001-REQ-0737). The other `~` forms (`~user/x`, `~+/x`, `a=~/x`) and a `~` while the session's `HOME` is unusable give a file that cannot be determined before the command runs, decided by C001-REQ-0736 (target) and C001-REQ-0734 (path operand); the file found is checked in the two forms of C001-REQ-0738. A `HOME` set by a start-up file or by the command itself is not seen (RK-6; C001-IF-011 §8). Split (critic CR-78): the relative-path clause is dropped, as C001-REQ-0734 (path operand) and C001-REQ-0736 (target) state it (defect D-026; C001-T-135), and the Git Bash mount table is C001-REQ-0774. The code change is in C001-T-134 (Q-t133split-01, Round 33; C001-IF-011 §11).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0773.1

### C001-REQ-0774 — Map a Git Bash path without a drive through the session's mount table
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHEN the permission engine checks a Bash path operand, redirection target or `tee` operand that is an absolute Git Bash path without a drive, also one that a leading `~` gives (C001-REQ-0773), THE permission engine SHALL check the Windows path that the session's Git Bash mount table gives for that path, a path at or below `/dev` or `/proc` excepted (C001-IF-011 §4.6, §8).
- **Rationale:** Git Bash paths without a drive (defect D-021; Q-gitbashmount-01, 10-spec questions-log Round 31; Q-gitbashmap-01, Round 32, "Session table from the shell"): Git Bash opens `/tmp/x` in the directory its mount table names, not `\tmp\x` on the drive of the primary working directory; the session's Git Bash reports its mount table and `HOME` once per session (C001-IF-011 §8 "Git Bash paths without a drive"). The checked path must equal the written file, or a deny or ask rule for the real file is missed and a suggestion names the wrong file (C001-REQ-0736, C001-REQ-0749); RC-26 boundary (C001-US-0705). A path without a drive is an absolute Git Bash path that is neither a drive form (`/c/dir`), which keeps the mapping of C001-REQ-0525, nor a UNC form (`//host/share`); a path that a `~` gives under such a `HOME` (`/home/u`) maps the same way. `/dev/null`, `/dev/stdout` and `/dev/stderr` are no file accesses, and every other path at or below `/dev` or `/proc` cannot be determined (C001-IF-011 §8 "Git Bash paths without a drive", item 2; critic CR-92). Not concerned: the paths of the Read, Write, Edit, Glob and Grep tools, which the runtime opens itself. Such a path while the session has no mount table gives a file that cannot be determined before the command runs, decided by C001-REQ-0736 (target) and C001-REQ-0734 (path operand); the file found is checked in the two forms of C001-REQ-0738. A mount set by a start-up file or by the command itself is not seen (RK-6; C001-IF-011 §8). Split from C001-REQ-0773 (critic CR-78). The code change is in C001-T-134 (Q-t133split-01, Round 33; C001-IF-011 §11).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0774.1

### C001-REQ-0775 — Keep the session query off the console of the runtime process
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE runtime SHALL start the session query so that neither its Git Bash process nor any process that this Git Bash starts is attached to the console of the runtime process.
- **Rationale:** Q-winconsole-01 (10-spec questions-log Round 53, "All three"): the rule that C001-REQ-0532 sets for Bash commands holds for every Git Bash start of the runtime, against defect D-057, the outside cause of defect D-052. The session query starts the session's Git Bash during a turn, at the first Bash permission check that needs the shell's `HOME` or mount table (C001-REQ-0773, C001-REQ-0774; C001-IF-011 §8 "Git Bash paths without a drive", items 3 and 5), so a run attached to that console can take a key typed while it runs. Unchanged: its fixed script, environment, empty standard input, output, time limit and Job Object (C001-IF-011 §8, items 3 and 5), and the outcome when its output is not available (item 6). Linux and macOS have no session query (item 8). A runtime process without a console meets the rule as it is, and a process that attaches itself to that console through the Windows console API is outside the rule, as for C001-REQ-0532. The mechanism is shared with C001-REQ-0532 and fixed in 20-plan (C001-IF-012 §9, C001-COMP-016).
- **Stories:** C001-US-0705
- **Priority:** Must
- **Acceptance:** C001-AC-0775.1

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
- **Statement:** THE permission engine SHALL treat as protected paths every directory named `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`, `.devcontainer`, `.claude`, `.oxigent` or `.bashrc.d` with every path inside it, the files `.mcp.json`, `.claude.json`, `.bashrc`, `.bash_aliases`, `.zshrc`, `.gitconfig` and `.npmrc`, and the further shell, git and package-manager configuration files listed in C001-IF-011 §6, comparing names without regard to case on a case-insensitive file system and, on Windows, after the name normalisation of C001-REQ-0738.
- **Rationale:** RC-26 protected-path list. Case rule: Q-pathnorm-02 (questions-log Round 7), so that `.GIT/config` is protected where it names the same file as `.git/config`; per-platform determination in C001-IF-011 §6. `.oxigent` is added because the trust record and the saved-permission files live in `~/.oxigent` (C001-DEC-009); a model write there could grant trust or approvals. A project-level `.oxigent/` folder holds no file in CHG-001; its name is reserved (Q-ownfiles-01) and protected by the same entry. Shell start-up files (defect D-034; Q-bashgapsfix-01, 10-spec questions-log Round 35, item 7): the `~/.bashrc` of Debian and Ubuntu sources `~/.bash_aliases`, and that of Fedora and RHEL every file in `~/.bashrc.d/`, so each runs in the Bash tool's shell like `.bashrc` itself (C001-IF-011 §6). Windows names (defect D-033; same round, item 6): `.claude.` and `.git::$INDEX_ALLOCATION` name `.claude` and `.git` (C001-IF-011 §6, §8 "Text of the forms"). Both code changes are in C001-T-135 (C001-IF-011 §11).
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
| C001-REQ-0732 | "Known-safe" assignments stripped for allow rules; list not documented, nor how allow rules match a subcommand with another assignment (RC-25) | Documented safe-variable list of C001-IF-011 §4.5, without `PATH`, `IFS` or loader variables; only literal values before a command name are ignored; a subcommand with any other leading assignment, a non-literal value or no command name matches only an allow rule equal to its whole matching text (Q-bashassignrule-01; critic CR-89) | Possible difference in the list; exact-text match Rust-specific; not checked against the oracle in CHG-001 |
| C001-REQ-0726, C001-REQ-0727 | Every subcommand must be allowed (RC-25); whether `[[ … ]]`, `(( … ))`, loop, `case` and coprocess headers count as subcommands, and how wildcard allow rules treat a command that makes the shell evaluate hidden code, not stated | Evaluating constructs count as subcommands; they and evaluating subcommands match only an allow rule equal to their matching text; a command without a subcommand reaches the ask outcome | Rust-specific, stricter; not checked against the oracle in CHG-001 (Q-evalallow-01, Q-evalwords-01) |
| C001-REQ-0728, C001-REQ-0730 | Fixed wrappers and bare `xargs` stripped; deny rules are no security boundary (`/bin/rm`, `sh -c`, RC-25); quoting, `exec`, `env`, wrapper option spellings, bare rules on commands without a subcommand, and whether a deny or ask specifier sees the redirections of a command, not stated | Deny and ask rules also match the unquoted matching text, which strips `exec` and `env`; wrapper options in every spelling; a bare `Bash` or `*` deny or ask rule matches every Bash call; a Bash deny or ask specifier no longer sees redirections, so one that names a redirection, such as `Bash(curl * > *)`, does not match by it (warning: C001-IF-011 §4.4): rules for redirection targets are written as Edit and Read rules, which C001-REQ-0736 applies to each target | Possibly stricter, except for deny and ask specifiers that name a redirection, which may match less than in the reference (critic CR-83); not checked against the oracle in CHG-001 (Q-denyrewrite-01, Q-bashgapsfix-01, Q-redirmatchtext-01) |
| C001-REQ-0729 | An unparseable command prompts (RC-25); nesting limit not stated | A command nested deeper than the bound of C001-IF-011 §4.1 is unparseable | Rust-specific (C001-NFR-009) |
| C001-REQ-0734, C001-REQ-0735 | Read-only `git` subcommands (RC-25); option spellings, lists of further files, followed links, `xargs` inputs, directory changes inside a command, repository configuration and partial clones not stated | Exclusions of C001-IF-011 §5; a relative path operand checked against each directory the shell can be in, starting from the Bash tool's current directory; a `git` subcommand is read-only only after the repository check, and never in a partial clone | Possibly stricter; not checked against the oracle in CHG-001 (Q-readonlypaths-01, Q-gitconfig-01) |
| C001-REQ-0736 | Redirection and `tee` targets checked (RC-25); redirections of compound commands and function bodies, `/dev/tcp/`, `/dev/udp/` and zsh's `>!` not stated | Redirections of compound commands and function bodies checked; relative targets against each directory the shell can be in; `/dev/tcp/`, `/dev/udp/` and `>!` targets cannot be resolved | Possibly stricter; not checked against the oracle in CHG-001 (Q-bashgapsfix-01) |
| C001-REQ-0734, C001-REQ-0737, C001-REQ-0738, C001-REQ-0742 | Path operands of read-only commands, `..`, symbolic links, letter case and Windows name forms (trailing dots and spaces, stream suffixes): handling not stated in C001-R-003 | Path operands must be inside the working directories; normalised and link-resolved paths (deepest existing ancestor for a new path), stricter outcome; case-insensitive comparison on a case-insensitive file system; on Windows each component as Windows opens it | Possibly stricter than the reference (Q-pathnorm-01, Q-pathnorm-02, Q-bashgapsfix-01) |
| C001-REQ-0773, C001-REQ-0774 | Which file a Bash word starting with `~`, or on Windows a Git Bash path without a drive, names for the permission check: not stated in C001-R-003 | The file the shell opens: `~` from the shell session's `HOME`; on Windows a path without a drive through the session's Git Bash mount table; a word whose file cannot be determined asks (target) or is not read-only (operand) | Rust-specific; not checked against the oracle in CHG-001 (Q-tildehome-01, Q-gitbashmap-01) |
| C001-REQ-0741, C001-REQ-0742 | Protected-path list with exceptions under `.claude`; its shell and git configuration files are listed only in part (`.bashrc`, `.zshrc`, `.gitconfig`, …); interplay with allow rules not stated (RC-26) | `.oxigent` added; `.bash_aliases` and `.bashrc.d` listed (Q-bashgapsfix-01); no `.claude` exceptions; allow rules do not approve protected writes | Stricter than or equal to the reference; the full reference list not checked against the oracle in CHG-001 |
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
