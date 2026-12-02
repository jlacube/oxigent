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
rule        = tool-name [ "(" specifier ")" ]        ; when present, ")" is the rule's last character
tool-name   = "*" / 1*64( ALPHA / DIGIT / "_" / "-" )
specifier   = 1*( balanced / other-char )
balanced    = "(" *( balanced / other-char ) ")"
other-char  = any character except "(" and ")"
```
- Leading and trailing white space of the whole rule is removed; nothing else is normalised.
- **Parentheses** (Q-ruleparens-01, answered by P-01 in Round 19 of the 10-spec questions log, as
  built). The tool name is the text before the rule's first `(`. The specifier runs from that `(`
  to the `)` that balances it, which must be the rule's last character; parentheses inside the
  specifier must therefore balance, quoted or not. `Bash(echo (a))` has the specifier
  `echo (a)`; `Bash(echo ( )` (unbalanced) and `Bash(echo ))`, `Read(//a)(//b)` (text after the
  closing `)`) do not parse.
- `Tool()` (empty specifier), an unbalanced `(`, text after the closing `)`, or a tool name that
  does not match is a parse error: a typed error for options and programmatic settings
  (ERR-CFG-011, C001-REQ-0725), a skipped entry with a warning for files (C001-REQ-0817).
- Tool names are compared exactly (case-sensitive). `*` matches every tool in deny and ask rules
  (C001-REQ-0719).
- **Star check before the grammar** (C001-REQ-0720; Q-ratifycode-01, ratified by P-01 in Round 18,
  as built in C001-M-03). It runs on the trimmed rule text before the grammar: when the tool-name
  part (the text before the first `(`, or the whole text without one) contains `*`, an allow rule
  is ignored with warning `permissions.allow_glob_ignored` (ERR-DIAG-005), whatever the rest of
  the text, so `*`, `Web*` and `Web*(x` in an allow rule all give that warning and no parse error.
  Deny and ask rules go on to the grammar, where only `*` alone is a tool name: deny or ask `*`
  matches every tool, deny or ask `Web*` is a parse error.
- A bare tool name matches every call of that tool; in a deny rule it also removes the tool from
  the model's tool definitions (C001-REQ-0717).

## §3 Specifier forms
| Tool | Specifier | Matches | Requirement |
|---|---|---|---|
| Bash | command pattern; `*` matches any characters including none; a trailing ` *` or `:*` also matches the command without arguments | the matching text of §4.4 of each subcommand | C001-REQ-0726 |
| Read, Edit | gitignore-style path pattern: `//p` absolute; `/p` relative to the primary working directory, anchored at both of its forms (§8 "Anchors of relative patterns"); `~/p` relative to the home directory; any other pattern relative to the primary working directory with gitignore semantics (a pattern without `/` matches a name at any depth) | the two normalised forms of the target path (§8), compared under the case rule of §6 (without regard to case on a case-insensitive file system); a pattern that matches a directory also matches every path below it (see "Directory patterns"); `Edit(...)` also matches Write calls; a Read deny also matches Edit and Write targets | C001-REQ-0721, C001-REQ-0722, C001-REQ-0737 |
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
- **Text of the forms** (critic CR-47). Both forms are held, matched and written into rules as
  text with `/` as separator. On Linux and macOS that text is the path as the operating system
  gives it. On Windows:
  - every `\` becomes `/`;
  - the verbatim prefix `\\?\` that `std::fs::canonicalize` returns is removed when the
    remainder is a drive path: `\\?\C:\Work\a.txt` has the resolved form `C:/Work/a.txt`. A path
    with another prefix keeps it, written with `/`: a UNC path `\\srv\share\a` has the lexical
    form `//srv/share/a` and the resolved form `//?/UNC/srv/share/a`, so its two forms always
    differ;
  - the drive letter is upper case in both forms;
  - every other letter keeps its case: in the lexical form as the path was given (after the Git
    Bash mapping above), in the resolved form as `std::fs::canonicalize` returns it, which on
    NTFS is the case stored on disk. The two forms of a path can therefore differ in letter case
    alone, and Windows compares them without regard to case (§6).

  This is the prefix and drive-letter rule of the canonical path of C001-IF-010 §3, with `/` as
  separator. A path that is not valid Unicode is converted with `to_string_lossy`.
- Components compare under the case rule of §6; where the case sensitivity is unknown, each form
  is evaluated both case-sensitively and without regard to case and the stricter outcome applies.
- **Absolute patterns** (critic CR-47). A `//p` pattern names the path `/p`: the text after `//`,
  with one `/` put back in front (`//home/u/a.txt` names `/home/u/a.txt`). On Windows, when the
  text after `//` starts with a drive, the pattern names that drive path instead:
  `//C:/Work/a.txt`, `//c:/Work/a.txt` and the Git Bash form `//c/Work/a.txt` all name
  `C:/Work/a.txt`, the drive letter compared upper case. A `//p` pattern has no anchor.
- **Anchors of relative patterns** (critic CR-47). A Read or Edit pattern relative to the primary
  working directory (`/p` and the other relative patterns of §3) is anchored at both forms of
  that directory, its lexical form and its resolved form (only the lexical form when the
  directory cannot be canonicalised). A `~/p` pattern is anchored the same way at both forms of
  the home directory. Each form of the target path matches such a pattern when it matches it
  under either anchor; approval still needs both forms of the path to match (above). Example:
  under a primary working directory `/var/folders/x/proj`, whose resolved form is
  `/private/var/folders/x/proj` (macOS), the rule `Read(/a.txt)` matches the lexical form
  `/var/folders/x/proj/a.txt` under the lexical anchor and the resolved form
  `/private/var/folders/x/proj/a.txt` under the resolved anchor, and approves the Read.
  Working-directory membership (next bullet) compares each form with the same form of the
  working directories instead.
- Working directories: the primary working directory, the additional-directories option, the
  applied `permissions.additionalDirectories` and directories added by permission updates
  (C001-REQ-0739). Each is held in both forms (lexical and canonical). A path is inside when, in
  the same form, it equals one of them or has it as an ancestor, compared under the case rule.

## §9 Suggested updates
For a call that reaches the callback, the request carries at least one suggestion with
destination `Session` that would approve the same call (C001-REQ-0749), except for the calls that
requirement excludes, which no update of this section would approve:

- a call whose decision reason (C001-IF-001 §8) is `AskRule` or `ProtectedPath`, that is a call
  that an ask rule or a protected path sent to the ask outcome (C001-REQ-0741, C001-REQ-0772); it
  carries no suggestion ("Ask rules and protected paths" below);
- a Bash command that cannot be parsed (§4.1, C001-REQ-0729) or has no subcommand (§4.2);
- a Bash command with a subcommand whose leading variable assignment is not removed for allow
  rules (§4.3, C001-REQ-0732);
- until defect D-012 is fixed, a Bash command with a redirection or `tee` target whose own check
  (§4.6, C001-REQ-0736) reaches the ask outcome (Bash row of the table below).

What the excluded Bash calls carry is stated in "Excluded Bash calls" below.

Each suggestion is the narrowest rule that approves the call: an `AddRules` update with behavior
allow that names the call's own target (C001-REQ-0768 for Read, Glob and Grep).

| Call | Suggestion |
|---|---|
| Bash | One `AddRules { Allow, [Bash(<matching text>), …] }` update with one rule for each subcommand not yet approved, each text once; the matching text is the one for allow rules (§4.3, §4.4), so a subcommand that has none gets no rule ("Excluded Bash calls" below). Known gap, defect D-012 (Q-bashredirsuggest-01, answered by P-01 in Round 23 of the 10-spec questions log: fix later): the update names subcommands only, never a Read or Edit rule for a redirection or `tee` target (§4.6), so when such a target gives the ask outcome the update does not approve the call (`make > /tmp/x` gets `Bash(make)`), or there is no suggestion when every subcommand is approved (`echo hi > /tmp/x`). These calls are left out of the promise of C001-REQ-0749 until D-012 is fixed |
| Write, Edit | `AddRules { Allow, [Edit(/<path relative to the primary working directory>)] }`, or `[Edit(//<absolute path>)]` outside it |
| Read | `AddRules { Allow, [Read(/<path relative to the primary working directory>)] }` for a file below that directory, or `[Read(//<absolute path of the file>)]` otherwise |
| Glob, Grep | `AddRules { Allow, [Read(/<search path relative to the primary working directory>)] }` for a search path below that directory, or `[Read(//<absolute search path>)]` otherwise, the primary working directory itself included (Read rules match the search path, §3, C001-REQ-0746); for a search directory the rule also approves Reads of every path below it (§3, "Directory patterns") |
| WebFetch | `AddRules { Allow, [WebFetch(domain:<host>)] }` |
| WebSearch, custom tools | `AddRules { Allow, [<tool name>] }` |

- **Paths in suggested rules** are the lexical form of §8, in the text of §8 "Text of the forms"
  (`/` as separator; on Windows an upper-case drive letter and no `\\?\` prefix). `/<path
  relative to the primary working directory>` is `/` followed by the path's text below that
  directory; it is used when the path's text starts with the text of that directory's lexical
  form followed by `/`, compared exactly, so on Windows a path written in another letter case
  than the directory gets the `//` form, which approves the same call (§8 "Absolute patterns",
  compared under the case rule of §6). `//<absolute path>` is `//` followed by the path's text
  without its first `/`, the inverse of §8 "Absolute patterns": `Read(//home/u/.ssh/known_hosts)`,
  on Windows `Read(//C:/Users/u/notes.txt)`. The pattern characters `*`, `?`, `[`, `]` and `\` in
  the path are escaped with `\`, so the rule names that path only.
- **Both forms** (Q-suggestforms-01, answered by P-01 in Round 18 of the 10-spec questions log;
  defect D-008; critic CR-47, CR-53). §8 approves a Read, Edit, Write, Glob or Grep call only
  when both forms of its path match an allow rule. The suggested update therefore holds the rule
  of the table above for the lexical form and, where it differs from that rule, the rule the same
  table gives for the resolved form (a symbolic link, macOS `/var` and `/private/var`, a Windows
  8.3 short name). For the resolved form, a path relative to the primary working directory is
  taken relative to the resolved form of that directory; both rules are written and escaped as
  above, the resolved form in the text of §8 "Text of the forms". Whether the two rules differ is
  decided on their texts, compared under the case rule of §6 at the path; differing path forms
  alone do not add a rule:
  - on Windows the texts are compared without regard to case, so a path whose two forms differ
    only in letter case gets one rule: a Read outside the working directories of
    `C:\Users\u\NOTES.txt`, stored on disk as `notes.txt`, gets `Read(//C:/Users/u/NOTES.txt)`
    only;
  - on Linux they are compared exactly;
  - on macOS, where the case rule is unknown and an approval needs both comparisons, also
    exactly.

  One rule is enough when the texts are equal: under that comparison a `//` pattern matches both
  forms, and a `/` pattern matches each form under the anchor of the same form (§8 "Anchors of
  relative patterns"). The rules form one `AddRules` update, so accepting the suggestion approves
  the same call (C001-REQ-0749); the approval rule of §8 is unchanged.
- **Ask rules and protected paths** (C001-REQ-0772; critic CR-46, CR-53; Q-askrulesuggest-01,
  answered by P-01 in Round 23 of the 10-spec questions log). The request carries no suggestion,
  an empty `suggestions` list, when the decision reason of the ask outcome (C001-IF-001 §8,
  `DecisionReason`) is one of these two; the reason alone decides it, whatever the tool and
  whatever the name of the path:
  - `AskRule { rule }`: an ask rule sent the call to the ask outcome at step 2 of C001-REQ-0715,
    before the permission mode (step 3) and the allow rules (step 4), so no allow rule approves
    the call while that ask rule is in effect, and C001-REQ-0749 excludes it. A suggestion would
    mislead: in the CLI app, "allow always" would save a rule that never takes effect while the
    ask rule exists, and the next such call would prompt again (C001-US-1204). The request also
    carries no blocked path. This holds for a Read inside the working directories, for a Write
    or Edit call on a protected path, because the ask rule decides before the protected-path
    check, and for a Bash call that a `Bash` ask rule sent there. Example: under the ask rule
    `Read(//work/proj/a.txt)`, with the primary working directory `/work/proj`, a Read of
    `/work/proj/a.txt` reaches the callback with decision reason `AskRule` naming that rule and
    no suggestion.
  - `ProtectedPath { path }` (C001-REQ-0741): a write to a protected path that no ask rule sent
    to the ask outcome first; no allow rule approves it.

  The protected-path check restricts writes only: Write and Edit calls and Bash output
  redirections (C001-REQ-0741). A Read, Glob or Grep call on a path with a protected name (§6)
  never gets the decision reason `ProtectedPath`, so the name alone removes no suggestion.
  Example: with the primary working directory `/work/proj`, the mode `default` and no permission
  rule set, a Read of `/home/u/.bashrc`, whose two forms are equal, reaches the callback with the
  decision reason `OutsideWorkingDirectories` and the suggestion
  `AddRules { Allow, [Read(//home/u/.bashrc)] }`.

  Code change for C001-T-130: as built (`crates/oxigent-core/src/permission/engine.rs` ›
  `Inner::suggestions`), the early return without suggestions covers `ProtectedPath` only, and
  an `AskRule` call gets the update of the table above. The change adds `AskRule` to that early
  return (one match arm, and the function's doc comment), with a test that a call sent by an ask
  rule carries an empty `suggestions` list.
- **Excluded Bash calls** (critic CR-52; Q-bashassignsuggest-01, answered by P-01 in Round 24 of
  the 10-spec questions log: "Fold into D-012"). The Bash calls that C001-REQ-0749 excludes carry
  what the Bash row of the table gives them. As built (`crates/oxigent-core/src/permission/engine.rs`
  › `Inner::suggestions`; `crates/oxigent-core/src/permission/bash/model.rs` ›
  `SubCommand::matching_text`):
  - a command that cannot be parsed (§4.1), or that has no subcommand (§4.2), carries an empty
    `suggestions` list;
  - a subcommand whose leading assignment §4.3 does not remove for allow rules has no matching
    text for allow rules, so the update names no rule for it and names the other subcommands not
    yet approved. `FOO=bar make` carries an empty list. `FOO=bar make && cargo build`, with
    neither subcommand approved, carries `AddRules { Allow, [Bash(cargo build)] }`, which does
    not approve the call: in the CLI app, "allow always" saves that rule, and the next such call
    is asked again;
  - a command with a redirection or `tee` target: the known gap of the Bash row (D-012).

  The empty lists are correct: no update of this section would approve those calls, and the CLI
  app then withholds "allow always" (C001-TS-1235).

  **Known gap:** a list that names other subcommands of a call with an excluded subcommand, as for
  `FOO=bar make && cargo build`, is defect D-013 in `change.md`. P-01 folded it into D-012; both
  are fixed before C001-M-06 (Q-redirfix-01, answered by P-01 in Round 7 of the 20-plan questions
  log), with a revision of this section and of C001-REQ-0749. Until then a test expects the lists
  above. Because §4.3 lets no allow rule match the excluded subcommand, that revision can either
  give such a call an empty list or change §4.3 (C001-REQ-0732); no `AddRules` update approves it
  under the present §4.3.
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
