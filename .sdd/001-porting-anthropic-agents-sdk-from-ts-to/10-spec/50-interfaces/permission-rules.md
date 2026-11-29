---
id: "C001-IF-011"
artifact: spec/interface
change: "CHG-001"
phase: 10-spec
status: draft
kind: conventions
---
# C001-IF-011 — Permission rules, Bash command analysis and fixed lists

Provider: C001-COMP-005. Decision order: C001-REQ-0715 and C001-SPEC-STATES §3. Bash rules are not
a security boundary (RK-6); threat model in [architecture.md](../60-architecture/architecture.md)
§6.1. The lists of §4 to §7 are compiled in, not configurable, and versioned with the release.

## §1 Rule sources
Allow, ask and deny rules come from the `allowed_tools` and `disallowed_tools` options (allow and
deny), the programmatic settings and the applied settings layers (`permissions.allow`, `.ask`,
`.deny`), and the session layer that holds `Session` permission updates (C001-REQ-0714,
C001-REQ-0813). Each rule keeps the layer it came from, because permission updates act on one layer
only (§10). For the decision, all layers are merged; order between them has no effect, because the
first matching step of C001-REQ-0715 wins.
The deny and ask rules of `.claude/settings.json` and `.claude/settings.local.json` apply whether
or not the folder is trusted; their allow rules and additional directories apply only while it is
trusted (C001-REQ-0822, C001-REQ-0823). A tool input changed by the permission callback is checked
again against step 1 of C001-REQ-0715 only (deny rules and block-outside settings, C001-REQ-0767;
C001-SPEC-STATES §3).

## §2 Rule grammar
```text
rule        = tool-name [ "(" specifier ")" ]
tool-name   = "*" / 1*64( ALPHA / DIGIT / "_" / "-" )
specifier   = 1*( any character except end of text )   ; the rule's last character is ")"
```
- Leading and trailing white space of the whole rule is removed; nothing else is normalised.
- `Tool()` (empty specifier), an unbalanced `(`, text after the closing `)`, or a tool name that
  does not match is a parse error: a typed error for options and programmatic settings
  (ERR-CFG-011, C001-REQ-0725), a skipped entry with a warning for files (C001-REQ-0817).
- Tool names are compared exactly (case-sensitive). `*` matches every tool in deny and ask rules
  (C001-REQ-0719); an allow rule with `*` in its tool name is ignored with warning
  `permissions.allow_glob_ignored` (C001-REQ-0720).
- A bare tool name matches every call of that tool; in a deny rule it also removes the tool from
  the model's tool definitions (C001-REQ-0717).

## §3 Specifier forms
| Tool | Specifier | Matches | Requirement |
|---|---|---|---|
| Bash | command pattern; `*` matches any characters including none; a trailing ` *` or `:*` also matches the command without arguments | the matching text of §4.4 of each subcommand | C001-REQ-0726 |
| Read, Edit | gitignore-style path pattern: `//p` absolute; `/p` relative to the primary working directory; `~/p` relative to the home directory; any other pattern relative to the primary working directory with gitignore semantics (a pattern without `/` matches a name at any depth) | the two normalised forms of the target path (§8), compared under the case rule of §6 (without regard to case on a case-insensitive file system); a pattern that matches a directory also matches every path below it (see "Directory patterns"); `Edit(...)` also matches Write calls; a Read deny also matches Edit and Write targets | C001-REQ-0721, C001-REQ-0722, C001-REQ-0737 |
| Read (Glob, Grep) | as Read | the search path of Glob and Grep calls (the primary working directory when absent), and as for Read a rule naming a directory also matches a search path below it | C001-REQ-0746 |

**Directory patterns** (C001-REQ-0737; critic CR-22). As in gitignore, a pattern that matches a
directory also matches every path below that directory: a path matches a Read or Edit rule when
the path itself or one of its ancestor directories matches the pattern, each checked in both forms
of §8. A deny rule `Read(//home/u/.ssh)` therefore denies a Read of `/home/u/.ssh/id_ed25519`, and
an allow rule `Read(//home/u)` approves Reads of every file below `/home/u` and Glob or Grep
searches of every directory below it. `Read(//home/u/.ssh/**)` matches the paths below the
directory, not the directory itself. The ancestors of a path that does not exist yet are the
directories of its normalised forms (§8), so the rule applies to new files too.
| WebFetch | `domain:<host>` or `domain:*.<host>` | URL host equal to `<host>`, or ending with `.<host>`, compared without regard to case; `*.<host>` does not match `<host>` itself | C001-REQ-0604, C001-REQ-0605 |
| any other tool, custom tools included | `param:value` | calls whose top-level scalar parameter `param` equals `value` (string compared exactly; number, boolean compared by their JSON text) | C001-REQ-0724 |

Rules that can never match are ignored with warning `permissions.rule_never_matches`: a Write,
Glob or Grep rule with a specifier, and an allow rule with a `param:value` specifier
(C001-REQ-0723).

## §4 Bash command analysis
### §4.1 Parsing
The command text is parsed with a Bash-syntax parser (build-or-reuse is an ADR candidate for
20-plan, C001-R-003 §G) on every platform, because the Bash tool uses Git Bash on Windows
(Q-winshell-01). The parser recognises pipelines, lists (`&&`, `||`, `;`, `&`, newline, `|`,
`|&`), subshells `( … )`, groups `{ …; }`, command substitution `$( … )` and backquotes, process
substitution `<( … )` and `>( … )`, `if`, `while`, `until`, `for`, `case`, function definitions,
redirections and here-documents. A command that does not parse, for example with a trailing `&&`
or an unterminated quote, is unparseable: ask outcome unless a deny rule matches the whole command
text (C001-REQ-0729).

### §4.2 Subcommands
Every simple command at any nesting depth is a subcommand, including the commands inside
substitutions, subshells and loop bodies (C001-REQ-0727, C001-REQ-0728). Deny and ask rules apply
when they match any subcommand; allow rules and the read-only command set approve only when every
subcommand is approved (C001-REQ-0727, C001-REQ-0733).

### §4.3 Stripping before matching
1. Leading variable assignments: for deny and ask rules all are removed (C001-REQ-0731); for allow
   rules and the read-only set, only assignments of §4.5 names with a literal value (no `$`,
   backquote, `$(`, `<(`, `>(`) are removed, and any other assignment makes the subcommand match
   no allow rule and not read-only (C001-REQ-0732).
2. Leading wrappers, repeatedly (C001-REQ-0730): `timeout` with `-s SIG`, `--signal=SIG`, `-k DUR`,
   `--kill-after=DUR`, `--preserve-status`, `--foreground`, `-v`, then its duration; `time` with
   `-p`; `nice` with `-n N`, `--adjustment=N` or `-N`; `nohup`; `stdbuf` with `-i`, `-o`, `-e`
   modes or their long forms; `command` with `-p`; `builtin`; `noglob`; `xargs` without any option.
   Not stripped: `npx`, `docker exec`, `direnv exec`, `env`, `sudo`, `xargs` with options.
   `command -v NAME` and `command -V NAME` are lookups and read-only.

### §4.4 Matching text
The subcommand's source text after §4.3, with leading and trailing white space removed and every
run of unquoted white space reduced to one space; quotes and escapes are kept as written. The
specifier of §3 is matched against the whole matching text.

### §4.5 Safe-variable list
`LANG`, `LANGUAGE`, `LC_ALL`, `LC_COLLATE`, `LC_CTYPE`, `LC_MESSAGES`, `LC_MONETARY`, `LC_NUMERIC`,
`LC_TIME`, `TZ`, `TERM`, `COLUMNS`, `LINES`, `NO_COLOR`, `FORCE_COLOR`, `CLICOLOR`,
`CLICOLOR_FORCE`, `RUST_BACKTRACE`, `RUST_LOG`, `NODE_ENV`, `PYTHONUNBUFFERED`,
`PYTHONDONTWRITEBYTECODE`, `CI`.

Never safe, by design of the list (C001-REQ-0732): `PATH`, `IFS`, every `LD_*` and `DYLD_*` name
(dynamic loader), `BASH_ENV`, `ENV`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `PROMPT_COMMAND`, `HOME`, names
ending in `PATH` (`PYTHONPATH`, `NODE_PATH`, `CLASSPATH`, …) or `_OPTIONS` (`NODE_OPTIONS`,
`JAVA_TOOL_OPTIONS`, …), `GIT_*`, `PAGER`, `EDITOR`, `VISUAL`, and every name not listed above.

### §4.6 Redirections and `tee`
Each file operand of `<` (read), `>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>` (write), `<>` (read and
write), and each operand of `tee` (write) is checked as a Read call (read) or an Edit call (write)
on that path, protected paths and working directories included; the command's decision is the
strictest of its own decision and these (deny, then ask outcome, then approve) (C001-REQ-0736,
C001-REQ-0741, C001-REQ-0745). `/dev/null`, `/dev/stdout`, `/dev/stderr` and file-descriptor
duplications (`2>&1`) are not file accesses. A redirection target containing an unquoted
expansion (`$`, glob characters) cannot be resolved and sends the command to the ask outcome.

## §5 Read-only command set
A subcommand is read-only when its command name (after §4.3) is listed, its options avoid the
exclusions, and every path operand, after §8 normalisation, lies inside the working directories
(C001-REQ-0733, C001-REQ-0734). General exclusions: a subcommand longer than 10 000 characters, an
assignment to `PATH` or `IFS`, a UNC path operand on Windows (`\\host\share`, `//host/share`), a
redirection to a file (checked by §4.6 instead).

| Command | Path operands | Excluded options or forms |
|---|---|---|
| `ls`, `cat`, `head`, `tail`, `wc`, `stat`, `file`, `du`, `realpath`, `readlink`, `basename`, `dirname`, `nl`, `cmp` | all operands | — |
| `tree` | all operands | `-o` |
| `diff` | all operands | — |
| `sort` | all operands | `-o`, `--output`, `--compress-program` |
| `uniq` | first operand | a second operand (output file) |
| `cut`, `tr` | operands of `cut` | — |
| `grep`, `egrep`, `fgrep` | operands after the pattern; `-f FILE` | — |
| `rg` | operands after the pattern | `--pre`, `--pre-glob`, `-z`, `--search-zip` |
| `find` | starting points | `-delete`, `-exec`, `-execdir`, `-ok`, `-okdir`, `-fprint`, `-fprint0`, `-fprintf`, `-fls` |
| `cd` | the target directory | — |
| `echo`, `printf`, `pwd`, `true`, `false`, `test`, `[`, `which`, `type`, `whoami`, `id`, `uname` | none | — |
| `date` | none | `-s`, `--set` |
| `git` | `-C <dir>` and path operands of the subcommand | global options `-c`, `--config-env`, `--exec-path`, `--git-dir`, `--work-tree`, `--namespace`; see the git row below |

**Read-only `git` subcommands:** `status`, `log`, `show`, `diff`, `blame`, `shortlog`, `describe`,
`rev-parse`, `rev-list`, `ls-files`, `ls-tree`, `cat-file`, `merge-base`, `grep`; `reflog` with no
argument or `show`; `branch` with listing options only (`-a`, `-r`, `-v`, `-vv`, `--list`,
`--show-current`, `--contains`, `--merged`, `--no-merged`, `--sort`, `--format`, `--color`,
`--no-color`); `tag` with no argument or listing options only (`-l`, `--list`, `-n`, `--contains`,
`--points-at`, `--sort`, `--format`); `remote` with no argument or `-v`; `config` with `--get`,
`--get-all`, `--get-regexp`, `--list` or `-l`; `stash list`; `stash show`; `worktree list`.
Excluded options of these: `--output`, `--ext-diff`, `-O`, `--open-files-in-pager`.

## §6 Protected paths
A path is protected when (C001-REQ-0742):
- a component is one of the directory names `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`,
  `.devcontainer`, `.claude`, `.oxigent`; or
- its file name is one of `.mcp.json`, `.claude.json`, `.bashrc`, `.bash_profile`, `.bash_login`,
  `.bash_logout`, `.profile`, `.zshrc`, `.zshenv`, `.zprofile`, `.zlogin`, `.zlogout`, `.inputrc`,
  `.gitconfig`, `.git-credentials`, `.gitmodules`, `.npmrc`, `.yarnrc`, `.yarnrc.yml`,
  `bunfig.toml`, `.pypirc`, `pip.conf`, `pip.ini`, `.condarc`, `.gemrc`, `NuGet.Config`,
  `nuget.config`; or
- it ends with one of `.config/fish/config.fish`, `.config/git/config`,
  `.config/git/credentials`, `.m2/settings.xml`, `.gradle/gradle.properties`.

Names compare under the case rule below. The storage directory (`.oxigent`) is protected wherever
it is, so the model cannot write trust or approvals. Unlike Claude Code, `.claude` has no
exceptions (C001-CAP-07 parity notes).

**Case rule** (C001-REQ-0737, C001-REQ-0738, C001-REQ-0742; Q-pathnorm-02 "follow the file
system"). Whether a path lies on a case-insensitive file system is decided per path, at its
deepest existing ancestor (§8), once per path and check:

| Platform | Decision | Comparison |
|---|---|---|
| Windows | assumed case-insensitive (the Win32 default; a per-directory case-sensitivity flag is not consulted) | without regard to case |
| macOS | unknown for every path: the check `pathconf(<deepest existing ancestor>, _PC_CASE_SENSITIVE)` needs a safe wrapper (C001-CON-16), and the pinned `nix` offers none for Apple targets (C001-T-003 outcome, `docs/dependencies.md`), so `case_rule_at` returns Unknown, the stricter outcome, until the dependency offers the query (Q-macoscase-01, answered by P-01 in Round 12; C001-ADR-008). With the query available: 0 = case-insensitive, 1 = case-sensitive, a failed check = unknown | evaluated both ways; the stricter outcome applies (§8) |
| Linux and other Unix | assumed case-sensitive | exact |

"Without regard to case" means both sides are compared after Unicode lowercasing
(`str::to_lowercase`) of each path component and of the pattern text; Unicode normalisation forms
are not folded. The rule covers path patterns of Read and Edit rules (§3), protected-path names
(this section), working-directory membership (§8) and the read-only command set's path operands
(§5). Tool names and Bash command patterns stay case-sensitive (§2, §3).

## §7 Network commands
No command that makes a network call is read-only (C001-REQ-0735). The read-only set of §5 holds
none, and these `git` forms are excluded explicitly: `fetch`, `pull`, `push`, `clone`,
`ls-remote`, `remote update`, `remote show`, `remote prune`, `submodule` (every form),
`archive --remote`, `send-email`.

## §8 Path normalisation and working directories
- Relative paths resolve against the primary working directory, or for Bash path operands against
  the shell's current directory (C001-REQ-0401). On Windows, Git Bash forms `/c/dir` are mapped to
  `C:\dir` before checks (C001-REQ-0525).
- Rules, protected paths and working-directory membership are evaluated on two forms of the path,
  and the stricter outcome applies in the order deny, ask outcome, approve (C001-REQ-0738):
  1. **Lexical form:** the absolute path with `.` and `..` components resolved textually.
  2. **Resolved form:** for an existing path, `std::fs::canonicalize` of it. For a path that does
     not exist yet (Q-pathnorm-01): the deepest existing ancestor of the absolute path is found by
     walking up its components; that ancestor is canonicalised (its symbolic links resolved) and
     the remaining, non-existent components are appended, their `.` and `..` resolved textually.
     When canonicalisation fails for another reason (for example a directory without search
     permission), the resolved form counts as outside every working directory and matches no
     allow rule, so the stricter-outcome rule never approves such a path through membership or
     an allow rule; deny and ask rules still match its lexical form.
- Components compare under the case rule of §6; where the case sensitivity is unknown, each form
  is evaluated both case-sensitively and without regard to case and the stricter outcome applies.
- Working directories: the primary working directory, the additional-directories option, the
  applied `permissions.additionalDirectories` and directories added by permission updates
  (C001-REQ-0739). Each is held in both forms (lexical and canonical). A path is inside when, in
  the same form, it equals one of them or has it as an ancestor, compared under the case rule.

## §9 Suggested updates
For a call that reaches the callback and does not target a protected path, the request carries at
least one suggestion with destination `Session` that would approve the same call (C001-REQ-0749).
Each suggestion is the narrowest rule that approves the call: an `AddRules` update with behavior
allow that names the call's own target (C001-REQ-0768 for Read, Glob and Grep).

| Call | Suggestion |
|---|---|
| Bash | `AddRules { Allow, [Bash(<matching text>)] }` for each subcommand not yet approved |
| Write, Edit | `AddRules { Allow, [Edit(/<path relative to the primary working directory>)] }`, or `[Edit(//<absolute path>)]` outside it |
| Read outside the working directories | `AddRules { Allow, [Read(//<absolute path of the file>)] }` |
| Glob, Grep outside the working directories | `AddRules { Allow, [Read(//<absolute search path>)] }` (Read rules match the search path, §3, C001-REQ-0746); for a search directory the rule also approves Reads of every path below it (§3, "Directory patterns") |
| WebFetch | `AddRules { Allow, [WebFetch(domain:<host>)] }` |
| WebSearch, custom tools | `AddRules { Allow, [<tool name>] }` |

- **Paths in suggested rules** are the lexical form of §8, written with `/` as separator. The
  pattern characters `*`, `?`, `[`, `]` and `\` in the path are escaped with `\`, so the rule names
  that path only.
- **Never suggested:** `AddDirectories`, `RemoveDirectories`, `ReplaceRules`, `RemoveRules` and
  `SetMode`. Accepting a suggestion therefore never adds a working directory. For example, a Read
  of `~/.ssh/known_hosts` suggests `Read(//home/<user>/.ssh/known_hosts)`, not the directory
  `~/.ssh`. As a result, the built-in read approval, read-only commands, Bash directory carry-over
  and `acceptEdits` writes never extend to such a directory without being asked (C001-REQ-0740, C001-REQ-0734,
  C001-REQ-0510, C001-REQ-0704), and a Read suggestion approves its own file only. A Glob or Grep
  suggestion names the search directory, so it approves Reads below that directory (§3), and the
  CLI app's prompt says so (C001-IF-004, "Permission handler").
- **Parity:** F-12 does not document the reference's suggestion contents; the narrowest rule is
  recorded with C001-REQ-0768.

The CLI app shows every suggestion in its approval prompt and sends exactly the shown suggestions
back with destination `Local` when the user answers "allow always" (C001-REQ-1216, C001-REQ-1246;
C001-IF-004, "Permission handler").

## §10 Permission updates on the layered rule set
Applies to the updates of an allow decision (C001-REQ-0757 to C001-REQ-0763, C001-REQ-0769,
C001-REQ-0770) and to the reload at turn start (C001-REQ-0834, C001-REQ-0771; Q-permupdate-01,
confirmed by P-01 in Round 12, Q-assumptions-01).

**Layers.** Rules and directories are held per layer:

- each layer as loaded or reloaded: the options (allowed and disallowed tools, the
  additional-directories option), the programmatic settings, the saved-permission file,
  `.claude/settings.local.json`, `.claude/settings.json` and the user settings file;
- the **session layer**: an in-memory layer that starts empty with each query, a resumed session
  included (C001-REQ-0916).

**Target layer.** Each update acts on exactly one layer, chosen by its destination:

| Destination | Target layer | Saved to |
|---|---|---|
| `Session` | session layer | nothing (C001-REQ-0761) |
| `Project`, `Local` | saved-permission file of the primary working directory | that file (C001-REQ-0759) |
| `User` | user settings file | that file, other keys unchanged (C001-REQ-0760) |

- No update changes the layers of the options, the programmatic settings,
  `.claude/settings.json` or `.claude/settings.local.json`, and no update removes the primary
  working directory; the runtime never writes the `.claude` files (C001-REQ-0770, C001-REQ-0819,
  C001-INV-07).
- When the target file's layer is not loaded because its source is not selected (C001-REQ-0802,
  C001-REQ-0806), the update acts in the session on an empty stand-in layer for that file, and the
  file is still saved.

**Effect by kind** (`b` is the update's behavior: allow, ask or deny):

| Kind | Effect on the target layer |
|---|---|
| `AddRules { b, rules }` | appends each listed rule that is not yet in the layer's `b` list |
| `ReplaceRules { b, rules }` | the layer's `b` list becomes exactly the listed rules |
| `RemoveRules { b, rules }` | removes from the layer's `b` list each rule equal to a listed one; a listed rule that is not in that layer has no effect, even when another layer holds an equal rule |
| `AddDirectories { directories }` | appends each directory not yet in the layer's `additionalDirectories` |
| `RemoveDirectories { directories }` | removes equal directories from that list; the primary working directory and the directories of other layers stay working directories |
| `SetMode { mode }` | sets the session's permission mode now, `bypassPermissions` subject to C001-REQ-0713; with a file destination it also saves `permissions.defaultMode` to that file, where a `bypassPermissions` value is ignored when loaded (C001-REQ-0709) |

- Rules are equal when their parsed `PermissionRule` values are equal: same tool name and same
  specifier text, compared exactly (C001-IF-002 §6). Directories are equal when they are equal in
  one of the two forms of §8 under the case rule of §6.
- **Deny rules.** A permission callback can therefore remove a deny rule only from the layer of its
  update's destination: the session layer, the saved-permission file or the user settings file,
  all of which only updates or the user write. The deny rules of `.claude/settings.json`,
  `.claude/settings.local.json`, the programmatic settings and the disallowed-tools option are out
  of reach of every update (C001-REQ-0770).

**Order and timing.** Updates apply in the order of the decision, before the next permission check
(C001-REQ-0758). Saving follows C001-IF-010 §5 and §6. A failed save leaves the update applied in
the session (C001-REQ-0763).

**Reload at turn start** (C001-REQ-0834, C001-REQ-0771):

1. The file layers are read again from disk, so changes made to a file apply from that turn on;
   the session layer is kept unchanged.
2. This session's rule and directory updates whose save failed are applied again, in their
   original order, on top of the re-read file layers, so they stay in effect for the session.
   Updates that were saved are already in the re-read files.
3. `SetMode` is not applied again: the mode is not reloaded (C001-REQ-0834).
4. Of the other keys, only the proxy variables of `env` are re-applied, to the proxy rules of
   C001-IF-014 §2; the rule is in the `env` description of C001-IF-007 (C001-REQ-0836,
   Q-proxyreload-01, answered by P-01 in Round 13). The rest of `env`, `apiKeyHelper`, `model`
   and `autoCompactWindow` stay as loaded at query start.
