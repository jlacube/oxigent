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
- A bare tool name matches every call of that tool, except that a bare `Bash` allow rule does not
  match a subcommand that keeps its leading assignments (§4.3), an evaluating construct or an
  evaluating subcommand (§4.2), and, like `Bash(*)`, approves no command without a subcommand,
  `> out.txt` alone among them (§4.2, §4.4 "Empty matching text"); in a deny rule it also
  removes the tool from the model's tool definitions (C001-REQ-0717). A bare `Bash` or `*` deny or
  ask rule matches every Bash call, whatever its subcommands: also a command without a subcommand
  and one whose subcommands are assignments or redirections only (§4.4, "Empty matching text";
  defect D-030).

## §3 Specifier forms
| Tool | Specifier | Matches | Requirement |
|---|---|---|---|
| Bash | command pattern; `*` matches any characters including none; a trailing ` *` or `:*` also matches the command without arguments; an allow rule matches a subcommand that keeps its leading assignments (§4.3), an evaluating construct or an evaluating subcommand (§4.2) only when its specifier equals that subcommand's matching text exactly | the matching text of §4.4 of each subcommand, evaluating constructs included; for deny and ask rules also its unquoted matching text (§4.4) | C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0732 |
| Read, Edit | gitignore-style path pattern: `//p` absolute; `/p` relative to the primary working directory, anchored at both of its forms (§8 "Anchors of relative patterns"); `~/p` relative to the runtime's home directory (§8 "Anchors of relative patterns"; not the shell's `HOME` of §8 "`~` in Bash words"); any other pattern relative to the primary working directory with gitignore semantics (a pattern without `/` matches a name at any depth) | the two normalised forms of the target path (§8), compared under the case rule of §6 (without regard to case on a case-insensitive file system); a pattern that matches a directory also matches every path below it (see "Directory patterns"); `Edit(...)` also matches Write calls; a Read deny also matches Edit and Write targets | C001-REQ-0721, C001-REQ-0722, C001-REQ-0737 |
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

**Bash rules that name a redirection** (critic CR-83; defect D-019). A Bash rule of any behaviour
whose specifier names a redirection is ignored with the same warning (ERR-DIAG-006, whose fix
"Use Edit(...) or Read(...) rules" is the advice): the specifier, parsed as a command text (§4.1)
with each `*` read as an ordinary character, parses, and one of its own simple or compound
commands carries a redirection of §4.6 (a duplication included; a here-document and a here-string
excepted), one inside a command or process substitution not counted. Examples: `Bash(curl * > *)`,
`Bash(*2>&1*)`, `Bash(make > /tmp/x)`. No matching text holds a redirection (§4.4 "Redirections
are not part of the matching text"), so such a rule could match only a command whose operator
characters are quoted, which is not what it names; its targets are Edit and Read calls (§4.6).
A specifier that does not parse is kept as it is. Kept as well, because their operators are no
redirections: arithmetic and `[[ … ]]` comparisons (`Bash((( n > 1 )))`), process substitutions
(`Bash(diff <(*) *)`), and the exact rules of evaluating constructs that §9 suggests, a
here-string or here-document construct included (`Bash(<<< $((n)))`). No rule that §9 suggests is
ignored by this check, because none holds a redirection.

## §4 Bash command analysis
### §4.1 Parsing
The command text is parsed with a Bash-syntax parser (build-or-reuse is an ADR candidate for
20-plan, C001-R-003 §G) on every platform, because the Bash tool uses Git Bash on Windows
(Q-winshell-01). The parser recognises pipelines, lists (`&&`, `||`, `;`, `&`, newline, `|`,
`|&`), subshells `( … )`, groups `{ …; }`, command substitution `$( … )` and backquotes, process
substitution `<( … )` and `>( … )`, `if`, `while`, `until`, `for`, `case`, function definitions,
redirections and here-documents. A command that does not parse, for example with a trailing `&&`
or an unterminated quote, is unparseable: ask outcome unless a deny rule matches the whole command
text (C001-REQ-0729); in `bypassPermissions` it is approved unless a deny or ask rule matches that
text (C001-REQ-0706; §4.6 "In every mode but `bypassPermissions`").

**Nesting bound** (C001-NFR-009, C001-REQ-0729; defects D-031, D-040). The analysis never overflows the stack of the
thread that runs it, whatever the command text: a stack overflow aborts the process, which no panic
handler catches. A command whose subshells, groups, compound commands (`if`, `case`, `for`,
`select`, `while`, `until`), function bodies, parenthesised `[[ ( … ) ]]` expressions and
re-parsed texts nest more than 64 levels deep in all, counted as below, is unparseable, without
being parsed:

- **Counted over the whole analysis** (critic CR-80). The levels add up across the texts that the
  analysis parses. Each text that §4.2 parses again, a command substitution, backquote or process
  substitution body, the operand of a parameter expansion or an arithmetic text (defect D-024),
  counts one level of its own and starts at the level at which it stands in the text that holds
  it, quoted or not. The bound of 64 therefore limits the depth of the whole analysis, which walks
  a re-parsed text while the frames of the enclosing text are still on the stack, not the depth
  of one text.
- **Exact kinds** (critic CR-81). A subshell `( … )`, a group `{ …; }` and an `if` command, from
  `if` to its `fi` with its `then`, `elif` and `else` parts, each count exactly one level; a
  `case` command, from `case` to its `esac` with all its items, counts exactly 8 levels (next
  bullet). For the other kinds the engine may count more levels than the shell sees, never fewer:
  an over-count only makes a command unparseable.
- **A `case` counts 8 levels** (defect D-040; Q-casenesting-01, answered by P-01 in Round 39 of
  the 10-spec questions log, "Each case counts 8 levels"). The time brush-parser 0.5.0 takes to
  parse a text grows exponentially with the depth of its nested `case` commands (D-040), so a
  text that the bound admits with one level per `case` could hold the permission check for
  hours. Counted 8 levels each, at most 8 nested `case` commands fit in the bound of 64. A
  deeper text, such as 9 nested `case` commands or 8 inside one subshell, is unparseable without
  being parsed.
- **No level.** Quoted text, comments and here-document bodies hold no level, apart from the
  substitutions in them, which count as above when they are parsed again; a long commit message
  or a file written through a here-document does not reach the bound.

Code change for C001-T-134 (defect D-031; Q-bashgapsfix-01, answered by P-01 in Round 35 of the
10-spec questions log, "7 defects, split by code area"; suspected, not yet confirmed by a test):
as built, `crates/oxigent-core/src/permission/bash.rs` › `analyse` catches panics only, and
`permission/bash/adapter.rs` bounds only the nesting of substitutions (`MAX_DEPTH`); brush-parser
0.5.0 bounds its tokenizer's nesting of expansions (32) but not the nesting of subshells, groups
and compound commands in its grammar. The task first runs the analysis of a command 10 000 levels
deep for each kind of nesting (`( … )`, `{ …; }`, `if`, `while`, a function body, `$( ( … ) )`,
`[[ ( … ) ]]`, and interleavings such as `( case x in a) ( case x in a) …`, whose pattern `)`
closes no level) on a 2 MiB stack in debug and release builds, and also 64 levels inside each of
`MAX_DEPTH` nested substitutions, unquoted and inside double quotes (`$( ( … $( ( … ) ) … ) )`,
`"$( ( … "$( … )" … ) )"`, `${x:-$( ( … ) )}`). It then adds a check before each parse that
counts as stated above and takes the level at which the text stands (for example a scan that
skips quoted text, comments and here-document bodies, counts `(`, `{`, `[[` and the opening
keywords as levels, counts `if` once up to its `fi` and `case` 8 times up to its `esac`, and never
lets an unmatched closer lower the count below that of the enclosing opener), and a test at the
bound for each kind on the same stack: 64 levels in all pass, 65 are unparseable, also when they
are spread over nested substitutions. `MAX_DEPTH` may stay as a second limit; a value below the
bound only makes more commands unparseable. When the analysis at 64 levels overflows a 2 MiB stack
in a debug build, the task lowers the bound (not below 16) or runs the analysis on a thread with a
larger stack.

Code change for C001-T-134 (defect D-040; Q-casenesting-01): the check above counts each `case`
command as 8 levels, so the `case` test at the bound takes 8 nested `case` commands (parsed) and
9 (unparseable without being parsed), and the `( case x in a) …;; esac )` nesting of D-040, 9
levels per step, is unparseable from its 8th step on, before brush-parser 0.5.0 sees it.

### §4.2 Subcommands
Every simple command at any nesting depth is a subcommand, including the commands inside
substitutions, subshells and loop bodies (C001-REQ-0727, C001-REQ-0728). A command substitution,
backquote or process substitution is found wherever the shell expands it: in a word, also inside
the operand of a parameter expansion (`${x:-$(cmd)}`) and inside an arithmetic expansion
(`$(( $(cmd) + 1 ))`); in the expression of an arithmetic command `(( … ))` and in the three
expressions of an arithmetic `for (( …; …; … ))`; in the operands of `[[ … ]]`, the words of a
`for` list, the subject and the patterns of a `case`; in redirection targets and here-strings; and
in the body of a here-document whose delimiter is unquoted. Deny and ask rules apply when they
match any subcommand; allow rules and the read-only command set approve only when the command has
at least one subcommand and every subcommand is approved (C001-REQ-0727, C001-REQ-0733; a command
without a subcommand gets the ask outcome, §9). For allow rules and the read-only set, a simple
command made of redirections only (no word, no assignment) is no subcommand; §4.6 checks its
targets (§4.4 "Empty matching text"). The evaluating constructs below count as subcommands.

**Evaluating constructs** (defect D-027; Q-evalallow-01, answered by P-01 in Round 34 of the
10-spec questions log, "Exact rule for the construct"; C001-REQ-0727, C001-REQ-0728,
C001-REQ-0749). Some parts of a command that are no simple command evaluate text that the analysis
does not see: a name whose value holds a subscript runs the command substitutions written in it
(§5 "Words the shell evaluates"). Each of these parts, at any nesting depth, is an **evaluating
construct**:

1. an arithmetic command `(( … ))`;
2. the header of an arithmetic `for`, from `for` to the `))` that closes `(( …; …; … ))`;
3. a conditional `[[ … ]]` that holds the operator `-v` or `-R`, an arithmetic operator (`-eq`,
   `-ne`, `-lt`, `-le`, `-gt`, `-ge`) one of whose two operands is not a number word (§5), or an
   operand that holds an evaluating expansion (§5);
4. the header of a `for` or `select`, from its keyword to the last word of its list, when a word
   of the list holds an evaluating expansion or an unquoted `(` (zsh's glob qualifiers, such as
   `*(e:…:)`, run code), or when the value of a word of the list holds a `[` followed later by a
   `$` or a backquote: the loop gives that value to its name, and an arithmetic evaluation of the
   name in the same command runs the substitution (`for v in 'a[$(id)]'; do [[ v -eq 0 ]]; done`);
5. the subject of a `case` that holds an evaluating expansion, as `case <subject> in`, and the
   pattern list of a `case` item one of whose patterns holds one, as its patterns and the `|`
   between them, without an opening `(` and without the closing `)`;
6. a here-string whose word holds an evaluating expansion, and a here-document with an unquoted
   delimiter whose body holds one;
7. a coprocess, from `coproc` to the start of its command (`coproc` or `coproc NAME`): it assigns
   the array that it names (`COPROC` when it names none), and a name that the shell assigns keeps
   its value for the rest of the command (§5 "Words the shell evaluates").

A `[[ … ]]`, `for`, `select`, `case`, here-string or here-document that is not an evaluating
construct is no subcommand, as before; the commands of the substitutions in it are subcommands
of their own. An evaluating construct:

- is found in the order of the command text, among the other subcommands;
- has the matching text of §4.4 "Matching text of an evaluating construct", the same for deny,
  ask and allow rules;
- is matched by deny and ask rules as a pattern, as any subcommand (C001-REQ-0728);
- is approved by an allow rule only when the rule's specifier equals its matching text exactly,
  every character compared as written and `*` read as itself, as for a subcommand that keeps its
  leading assignments (§4.3, defect D-013); no specifier with a wildcard, a trailing ` *` or `:*`
  matches it as a pattern, and no bare `Bash` allow rule matches it;
- is never read-only (§5);
- gets the exact rule `Bash(<matching text>)` in the suggestion of §9, when no allow rule
  approved it.

Examples, mode `default`, primary working directory `/work/proj`: under the allow rule
`Bash(ls)`, `[[ 'a[$(id)]' -eq 0 ]] && ls` has the subcommands `[[ 'a[$(id)]' -eq 0 ]]` (an
evaluating construct, item 3) and `ls`. At step 4 of C001-REQ-0715 `ls` matches `Bash(ls)` and the
construct matches no rule; at step 5 the construct is not read-only; the call reaches the
permission callback with `AddRules { Allow, [Bash([[ 'a[$(id)]' -eq 0 ]])] }`. Once applied (§10),
the same call is approved at step 4. `Bash(*)` and `Bash([[ *)` do not approve it.

**Evaluating subcommands** (defect D-027; Q-evalwords-01, answered by P-01 in Round 35 of the
10-spec questions log, "Exact rule, every evaluating cmd"; C001-REQ-0726, C001-REQ-0727,
C001-REQ-0749). A simple command can run hidden code as well, through a word that the shell
evaluates (§5 "Words the shell evaluates"): under the allow rule `Bash(echo *)`,
`echo ${x:='a[$(id)]'} $((x))` assigns `x` and then runs `id` through its value, and under
`Bash(printf *)`, `printf -v PATH %s ./bin` changes `PATH` for the rest of the command. A
subcommand, after §4.3, is an **evaluating subcommand** when:

1. it is a form of §5 item 2 ("Subcommands that evaluate a word"): `printf` with an option, with
   `%n`, or with a numeric conversion and an argument that is not a number word; `test` or `[`
   with `-v`, `-R`, or an arithmetic operator beside a word that is not a number word; a word
   `{name}` followed directly by a redirection operator;
2. its command name is `let`, which evaluates each argument as an arithmetic expression;
3. its command name is a **builtin that takes a variable name**, `read`, `unset`, `declare`,
   `typeset`, `local`, `export`, `readonly`, `mapfile`, `readarray`, `getopts`, `wait`, zsh's
   `vared`, or zsh's `print` with the option `-v` (alone or in a group of one-letter options,
   `-rv`), and one of its words has a value that holds a `[` followed later by a `$` or a
   backquote, the test of item 4 of "Evaluating constructs" above: such a builtin may evaluate
   the subscript of the name it is given (`unset 'a[$(id)]'`, `declare -i 'x=1+a[$(id)]'`).
   Whether it does can depend on the shell's variables when it runs: bash evaluates the subscript
   of `unset 'a[$(id)]'` only when `a` already is an indexed or associative array (defect D-039,
   bash 5.2.26), and the same command can create that array first (`a=(x); unset 'a[$(id)]'`),
   so the subcommand counts as evaluating whatever the shell's variables (P-01's request in
   Round 39 of the 10-spec questions log; no rule change). The value of a literal word is that of §5 "Literal words"; for any other word it is its text with quotes
   and escapes removed. External programs evaluate no shell subscript, and the test does not
   apply to any command outside the list: `awk '{ n[$1]++ }' f`, `sed 's/[ ]*$//' f` and
   `git commit -m "fix [ci] $x"` are no evaluating subcommands (Q-subscripttest-01, answered by
   P-01 in Round 37 of the 10-spec questions log, "Builtins that take a name"; critic CR-79). The
   other ways in which a shell evaluates a name are items 1, 2 and 4, the constructs of
   "Evaluating constructs" above, and the `for` list test of its item 4, which stays; or
4. one of its words holds an evaluating expansion (§5 item 1).

An evaluating subcommand keeps the stripping of §4.3 and the matching text of §4.4, and:

- is matched by deny and ask rules as a pattern, as any subcommand (C001-REQ-0728);
- is approved by an allow rule only when the rule's specifier equals its matching text exactly,
  every character compared as written and `*` read as itself, as an evaluating construct is; no
  specifier with a wildcard, a trailing ` *` or `:*` matches it as a pattern, and no bare `Bash`
  allow rule matches it;
- is judged by the read-only set as any subcommand (§5): the forms of item 1 and the words of
  item 4 already keep it out, and the builtins of item 3 are not in the §5 table (§5 item 5);
- gets the exact rule `Bash(<matching text>)` in the suggestion of §9, when no allow rule
  approved it.

Examples, mode `default`, primary working directory `/work/proj`, no rule other than the one
named:

| Command | Allow rule | Outcome |
|---|---|---|
| `printf -v PATH %s ./bin; ls` | `Bash(printf *)` | callback; `AddRules { Allow, [Bash(printf -v PATH %s ./bin)] }` (item 1; `ls` is read-only) |
| `echo ${x:='a[$(id)]'} $((x))` | `Bash(echo *)` | callback; `AddRules { Allow, [Bash(echo ${x:='a[$(id)]'} $((x)))] }` (item 4) |
| `let n=n+1` | `Bash(let *)` | callback; `AddRules { Allow, [Bash(let n=n+1)] }` (item 2) |
| `unset 'a[$(id)]'` | `Bash(unset *)` | callback; `AddRules { Allow, [Bash(unset 'a[$(id)]')] }` (item 3) |
| `declare -i 'x=1+a[$(id)]'` | `Bash(declare *)` | callback; `AddRules { Allow, [Bash(declare -i 'x=1+a[$(id)]')] }` (item 3) |
| `sed -n '/[a-z]$/p' notes.txt` | `Bash(sed *)` | approved: `sed` takes no variable name, so item 3 does not apply |
| `printf '%s\n' a b` | `Bash(printf *)` | approved: no item applies |

Code change for C001-T-134 (Q-t133split-01; defect D-027, with the evaluating subcommands of
Q-evalwords-01 and the scope of item 3 of Q-subscripttest-01 folded in): as built,
`crates/oxigent-core/src/permission/bash/adapter.rs` › `Walker::compound` lists no subcommand for
`[[ … ]]`, `(( … ))`, an arithmetic `for`, a `for` header, a `case` or a coprocess header, and
`permission/bash/model.rs` › `SubCommand` has no kind for them, so allow rules decide on the simple
commands alone: the allow rule `Bash(ls)` approves `[[ 'a[$(id)]' -eq 0 ]] && ls` and `id` runs
with no prompt. `permission/bash/matcher.rs` › `approved_by_rules` matches every other subcommand
as a pattern, so `Bash(printf *)` approves `printf -v PATH %s ./bin`. The task writes the tests of
the scenarios derived from this paragraph and from "Evaluating subcommands" first, then has the
adapter, the only module that names brush-parser types (C001-ADR-002), emit each evaluating
construct into the command model with its matching text, and mark each evaluating subcommand,
with a kind that `matcher.rs` matches by equality for allow rules and as a pattern for deny and
ask rules; `permission/bash/readonly.rs` › `read_only_operands` never approves a construct;
`permission/engine.rs` › `Inner::suggestions` names both like any subcommand. The value test of
item 3 runs only on the subcommands whose command name, after §4.3, is one of the builtins listed
there, with a test that `Bash(awk *)` still approves `awk '{ n[$1]++ }' f`.

Code change for C001-T-134 (Q-t133split-01; defect D-024;
Q-analysisgaps-01, answered by P-01 in Round 34 of the 10-spec questions log, "Defects, fix with
D-023"; suspected from the code, not yet confirmed by a test): as built
(`crates/oxigent-core/src/permission/bash/adapter.rs` › `Walker::pieces`,
`Walker::compound`), the walker skips the `ParameterExpansion` and `ArithmeticExpression` pieces of
a word, whose operand texts brush-parser 0.5.0 keeps unparsed (for example
`ParameterExpr::UseDefaultValues` › `default_value`), walks only the body of
`CompoundCommand::ArithmeticForClause`, not its `initializer`, `condition` and `updater`, and does
not walk the `patterns` of a `CaseItem`. A substitution in one of those places is no subcommand: the
deny rule `Bash(rm -rf *)` does not deny `echo ${x:-$(rm -rf build)}`, the allow rule
`Bash(echo *)` approves it, and `for ((i = $(id); i < 1; i++)); do ls; done` is approved as
read-only (the arithmetic `for` header is an evaluating construct, D-027, but `id` must still be
found as a subcommand of its own, for deny and ask rules and for the suggestion). The fix parses
those texts again, the operands of parameter expansions as words and arithmetic expressions as
double-quoted text, as the walker already does for `(( … ))`, and adds a test for each place
listed above.

### §4.3 Stripping before matching
1. Leading variable assignments (C001-REQ-0731, C001-REQ-0732):
   - for deny and ask rules, all are removed;
   - for allow rules and the read-only set, all are removed when each of them assigns a §4.5 name
     a literal value (no `$`, backquote, `$(`, `<(`, `>(`). Otherwise, and also when the
     subcommand consists of assignments only, the subcommand **keeps its leading assignments**:
     nothing is removed from it, neither an assignment nor a wrapper of item 2, and it is not
     read-only. Such a subcommand matches only an allow rule whose specifier equals its whole
     matching text (§4.4) exactly, every character compared as written and `*` read as itself;
     no specifier with a wildcard, a trailing ` *` or `:*` matches it as a pattern, and no bare
     `Bash` rule matches it (Q-bashassignrule-01, answered by P-01 in Round 30 of the 10-spec
     questions log; defect D-013).

   Examples, for allow rules: `FOO=bar make` keeps its assignment and has the matching text
   `FOO=bar make`, which only `Bash(FOO=bar make)` matches; `Bash(make)`, `Bash(*)`,
   `Bash(FOO=bar *)`, `Bash(FOO=bar make:*)` and a bare `Bash` rule do not.
   `LANG=C FOO=bar make` keeps both assignments (`LANG=C FOO=bar make`),
   `FOO=bar timeout 5 make` keeps its wrapper too (`FOO=bar timeout 5 make`), and `FOO=bar` alone
   has the matching text `FOO=bar`. `LANG=C make` removes `LANG=C` and has the matching text
   `make`. For deny and ask rules the first three have the matching text `make`, so
   `Bash(FOO=bar make)` in an allow rule never lifts a deny or ask rule that matches `make`:
   those decide at steps 1 and 2 of C001-REQ-0715, before the allow rules.

   Other uses of this stripping, such as the exit-code rule of C001-REQ-0506 (C001-IF-012 §9),
   remove every leading assignment, as for deny and ask rules.
2. Leading wrappers, repeatedly (C001-REQ-0730): `timeout` with `-s SIG`, `--signal=SIG`, `-k DUR`,
   `--kill-after=DUR`, `--preserve-status`, `--foreground`, `-v`, then its duration; `time` with
   `-p`; `nice` with `-n N`, `--adjustment=N` or `-N`; `nohup`; `stdbuf` with `-i`, `-o`, `-e`
   modes or their long forms; `command` with `-p`; `builtin`; `noglob`; `xargs` without any option.
   Not stripped: `npx`, `docker exec`, `direnv exec`, `env`, `exec`, `sudo`, `xargs` with options.
   For deny and ask rules only, `exec` and `env` are also stripped in the unquoted matching text
   of §4.4 ("Texts for deny and ask rules", defect D-036); the matching text keeps them.
   `command -v NAME` and `command -V NAME` are lookups and read-only.

   **Spellings of wrapper options** (C001-REQ-0730; defect D-029). A wrapper's options are recognised in every
   spelling that the wrapper accepts: a value in the next word or attached to its short option
   (`-k 5`, `-k5`, `-sKILL`, `nice -n5`), a long option with `=value` or with the value in the
   next word (`--signal KILL`), and one-letter options grouped in one word (`timeout -vk 5 5`).
   A word that starts with `-` and is no option of the wrapper ends the stripping, and the
   wrapper is kept, as built; the wrapper then fails on it and runs no command.

   **`xargs`** (defect D-026). A subcommand from which a bare `xargs` is stripped runs with further
   arguments that `xargs` reads from standard input, which the analysis does not see. It keeps its
   matching text without `xargs` for deny, ask and allow rules (C001-REQ-0730), so `Bash(cat *)`
   approves `find . -name '*.md' | xargs cat`, but it is never read-only, and the operands of a
   `tee` so run are targets that cannot be resolved (§4.6, §5 "Inputs the analysis does not
   see").

   Code change for C001-T-135 (defect D-029; Q-bashgapsfix-01, answered by P-01 in Round
   35 of the 10-spec questions log, "7 defects, split by code area"): as built,
   `crates/oxigent-core/src/permission/bash/model.rs` › `wrapper_len` knows the separate-word forms
   of `timeout -s`/`-k` and `nice -n`, the attached forms of `stdbuf` and the `=` forms of the
   long options only: `nice -n5 rm -rf build` keeps `nice`, so the deny rule `Bash(rm -rf *)`
   does not match it. The change recognises every spelling above, with a test per wrapper and
   spelling. `wrapper_len` also changes for D-026 (the `xargs` mark, C001-T-135) and D-036
   (`exec` and `env`, C001-T-134); see §11.

### §4.4 Matching text
The matching text of a subcommand, for deny and ask rules or for allow rules, is made of the words
that §4.3 leaves for that purpose, from the first of them to the subcommand's last word: the
command name and its arguments, each word as written in the command text (quotes, escapes and the
text of a process substitution kept), separated by one space. A run of unquoted white space
between two words therefore counts as one space, and white space inside quotes or after an escape
is kept. The specifier of §3 is matched against the whole matching text: as a pattern, or, for an
allow rule, exactly for a subcommand that keeps its leading assignments (§4.3), for an evaluating
subcommand and for an evaluating construct (§4.2; a construct has its own matching text below).
Deny and ask rules are matched against a second text as well ("Texts for deny and ask rules"
below).

**Redirections are not part of the matching text** (Q-redirmatchtext-01, answered by P-01 in
Round 30 of the 10-spec questions log; defect D-019, C001-REQ-0728). A redirection of §4.6 (its
file descriptor, operator and target, `2>&1` included), a here-document and a here-string are no
words, wherever they stand in the simple command: before the command name, between two words or
after the last word. §4.6 checks their targets instead. A deny or ask rule therefore matches a
subcommand whatever redirections it carries, and a Bash rule whose specifier names a redirection
is ignored with a warning (§3 "Bash rules that name a redirection"). An unparseable command has no
words: deny rules match its whole text, redirections included (§4.1, C001-REQ-0729).

| Subcommand | Matching text for deny and ask rules | Matching text for allow rules |
|---|---|---|
| `rm -rf build 2>/dev/null` | `rm -rf build` | `rm -rf build` |
| `rm 2>/dev/null -rf build` | `rm -rf build` | `rm -rf build` |
| `2>/dev/null rm -rf build` | `rm -rf build` | `rm -rf build` |
| `make > /tmp/x` | `make` | `make` |
| `cat <<EOF` (with its here-document) | `cat` | `cat` |
| `  cargo   build  'a  b'  2>&1` | `cargo build 'a  b'` | `cargo build 'a  b'` |
| `FOO=bar make > /tmp/x` | `make` | `FOO=bar make` (keeps its assignment, §4.3) |

Example (defect D-019): under the allow rule `Bash(rm *)` and the deny rule `Bash(rm -rf *)`,
`rm -rf build 2>/dev/null` has the matching text `rm -rf build`, which the deny rule matches at
step 1 of C001-REQ-0715: the call is denied and the permission callback is not called. Its target
`/dev/null` is no file access (§4.6).

**Matching text of an evaluating construct** (defect D-027; §4.2). It is the same for deny, ask
and allow rules, and is the construct's text as written, quotes and escapes kept, with each run
of unquoted white space reduced to one space and no white space at either end:

| Construct (§4.2) | Matching text |
|---|---|
| `((  n > 1 ))` | `(( n > 1 ))` |
| `for ((i = 0; i < 3; i++)); do ls; done` | `for ((i = 0; i < 3; i++))` (the body's `ls` is a subcommand of its own) |
| `[[ 'a[$(id)]'  -eq 0 ]]` | `[[ 'a[$(id)]' -eq 0 ]]` |
| `for v in 'a[$(id)]'; do …; done` | `for v in 'a[$(id)]'` |
| `case $((n)) in 1) ls;; esac` | `case $((n)) in` |
| `case x in a\|${y:=b}) ls;; esac` | `a\|${y:=b}` (the pattern list) |
| `cat <<< $((n))` | `<<< $((n))` |
| `coproc NAME { cat; }` | `coproc NAME` |

A here-document construct has the matching text `<<` or `<<-`, its delimiter word as written, a
line feed, and its body lines as written up to the closing delimiter line, which is left out; the
white space of the body is kept, as in quotes. Redirections attached to a construct are no part
of its matching text (§4.6 checks their targets).

**Empty matching text** (C001-REQ-0728; §2; defects D-030, D-019). A subcommand that §4.3 leaves
without a word for deny and ask rules, one made of assignments only (`FOO=bar`, `PATH=./bin`) or
of redirections only (`> out.txt`, `< in.txt >> log`, a here-document with no command), has the
empty matching text for them: a deny or ask specifier matches it when it matches the empty text
(`Bash(*)` does), and a bare `Bash` or `*` deny or ask rule matches it, as it matches every Bash
call.

For allow rules and the read-only set (critic CR-82):

- a subcommand made of assignments only keeps them and has them as its matching text (§4.3 item
  1; `FOO=bar` gets the exact rule `Bash(FOO=bar)`);
- a simple command made of redirections only, with no word and no assignment, is **no
  subcommand**: it needs no approval of its own, and §4.6 alone decides it by its targets, as
  for the redirections of a compound command. Its targets are file accesses of the command; a
  here-document or here-string in it that is an evaluating construct (§4.2 item 6) stays a
  subcommand. A command with no other subcommand is a command without a subcommand, which gets
  the ask outcome with an empty suggestion list (§4.2, §9 "Excluded Bash calls"): `> out.txt`
  alone reaches the ask outcome in every mode but `bypassPermissions`, `acceptEdits` included.
  `make && > out.txt` has the one subcommand
  `make`: under the allow rule `Bash(make)` and in mode `acceptEdits` it runs silently, its
  write inside the working directories being approved by the mode (C001-REQ-0704), and in mode
  `default` it gets `AddRules { Allow, [Edit(/out.txt)] }`.

No allow rule is therefore matched against the empty text, and §9 never suggests `Bash()`, which
§2 rejects.

Code change for C001-T-134 (defect D-030; Q-bashgapsfix-01,
answered by P-01 in Round 35 of the 10-spec questions log, "7 defects, split by code area"): as
built, `crates/oxigent-core/src/permission/bash/matcher.rs` › `restriction_matches` tries a rule only on
the subcommands that have a matching text (`SubCommand::matching_text` returns `None` for
assignments only), so neither a bare `Bash` deny rule nor `Bash(*)` matches `FOO=bar`, or a
command without a subcommand such as `[[ -v 'a[$(id)]' ]]` (until D-027 makes it one), and in mode
`bypassPermissions` such a command runs although a bare `Bash` deny rule, added by the reload at
turn start (C001-REQ-0834) or by a permission update, is in force. The change matches a bare
`Bash` or `*` deny or ask rule on every parsed command, and a deny or ask specifier on the empty
text of a subcommand made of assignments only or of redirections only, with a test for each.

**Texts for deny and ask rules** (defect D-036; Q-denyrewrite-01, answered by P-01 in Round 35 of
the 10-spec questions log, "Close the cheap forms"; C001-REQ-0728, C001-REQ-0730; RK-6). A deny or
ask rule applies to a subcommand when its specifier matches one of two texts:

1. the matching text above: the words that §4.3 leaves for deny and ask rules, as written; and
2. the **unquoted matching text**: the subcommand's words with their quotes and escapes removed
   as the shell removes them, so that `"rm"`, `'rm'`, `r\m` and `$'\x72m'` all give `rm`, while an
   expansion such as `$RM` stays as written. The stripping of §4.3 for deny and ask rules is
   applied to these values, so a wrapper is recognised whatever its quoting, and here it also
   removes, repeatedly and together with the wrappers of §4.3 item 2, only when a command name
   follows:
   - `exec` with its options `-c`, `-l` and `-a NAME`;
   - `env` with its options `-`, `-i`, `--ignore-environment`, `-0`, `--null`, `-v`, `--debug`,
     `-u NAME`, `--unset=NAME`, `-C DIR`, `--chdir=DIR`, `-P PATH`, `-a NAME`, `--argv0=NAME`,
     `--default-signal`, `--ignore-signal`, `--block-signal` (each with or without `=SIG`),
     `--list-signal-handling` and `--`, then every word whose value holds `=`;

   each option in the spellings of §4.3 "Spellings of wrapper options". A word that starts with
   `-` and is no listed option ends the stripping, and the wrapper is kept: `env -S` and
   `env --split-string` read the command from a string, as `sh -c` does. The remaining values
   are joined by one space.

Text 1 keeps `exec`, `env` and the quotes as written, so a rule that names them, such as
`Bash(env *)` or `Bash(git commit -m "wip"*)`, still matches. Allow rules and the read-only set
use text 1 only: `env` and `exec` are not stripped for them (C001-REQ-0730). An evaluating
construct (§4.2) and an unparseable command (§4.1) have their own text only. Redirections are no
part of either text, and the subcommand of "Empty matching text" has the empty text in both.

| Subcommand | Unquoted matching text | Under the deny rule `Bash(rm -rf *)` |
|---|---|---|
| `"rm" -rf build`, `r\m -rf build`, `$'\x72m' -rf build` | `rm -rf build` | denied |
| `exec rm -rf build`, `exec -a x rm -rf build` | `rm -rf build` | denied |
| `env rm -rf build`, `env -i PATH=/bin rm -rf build`, `env -- rm -rf build` | `rm -rf build` | denied |
| `"timeout" 5 rm -rf build`, `env nice rm -rf build` | `rm -rf build` | denied |
| `echo "rm -rf build"` | `echo rm -rf build` | not matched |
| `env -S 'rm -rf build'` | `env -S rm -rf build` | not matched: `-S` ends the stripping |

**Commands written another way** (RK-6; architecture §6.1). Neither text sees a command that runs
the same program in another way: `Bash(rm -rf *)` does not match `/bin/rm -rf build`,
`$RM -rf build`, `eval 'rm -rf build'`, `sh -c 'rm -rf build'`, `env -S 'rm -rf build'`,
`sudo rm -rf build`, or an alias that the command defines on one line and uses on the next (the
Bash tool enables alias expansion, C001-REQ-0508). None of these is read-only, so each needs an
allow rule, the mode or the user's approval.

Code change for C001-T-134 (defect D-036; Q-denyrewrite-01, answered by P-01 in Round 35 of
the 10-spec questions log): as built,
`crates/oxigent-core/src/permission/bash/matcher.rs` › `restriction_matches` matches each deny and
ask specifier against `SubCommand::matching_text(Purpose::Restriction)`, the words as written, and
`permission/bash/model.rs` › `wrapper_len` recognises a wrapper by its text as written and strips
neither `exec` nor `env`: the deny rule `Bash(rm -rf *)` misses `"rm" -rf build`,
`exec rm -rf build` and `env rm -rf build`. The task writes the tests of the table above first;
then has the adapter give each word its value (C001-ADR-002), builds the unquoted matching text
with the stripping above, and matches deny and ask specifiers against both texts, with a test
that `Bash(env *)` still denies `env FOO=1 make`. D-029 (C001-T-135) changes `wrapper_len`
too (§11).

Code change for C001-T-134 (Q-t133split-01; defect D-019, suspected, not yet confirmed by a
test): as built
(`crates/oxigent-core/src/permission/bash/model.rs` › `SubCommand::matching_text`,
`crates/oxigent-core/src/permission/bash/adapter.rs` › `Walker::simple`), the matching text is
the source span of the whole simple command, taken from brush-parser 0.5.0's
`SimpleCommand::location()`, from the first word left by §4.3 on. That text holds a redirection
that stands between or after the words, and when the parser gives a redirection no location
(`IoRedirect::location()` returns `None`) the span may end early, so `rm -rf build 2>/dev/null`
may get the matching text `rm`. The task writes the tests of the table and example above first,
then builds the matching text from the words alone, each from its own source span, so that
neither a redirection nor a missing location changes it. With the same change it leaves a simple
command of redirections only out of the subcommands that allow rules and the read-only set must
approve, keeping it for deny and ask rules with the empty text ("Empty matching text"; critic
CR-82), and has `permission/rules.rs` › `never_matches` ignore a Bash rule whose specifier names a
redirection, through a function of the Bash analysis that parses the specifier (§3 "Bash rules
that name a redirection"; critic CR-83), with a test for each example there and a test that
`Bash((( n > 1 )))` and `Bash(<<< $((n)))` are kept. `SubCommand::matching_text` is also changed
by D-013 (C001-T-133), which C001-T-134 keeps (§11).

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
Each file operand of `<` (read), `>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>`, `[N]>&WORD` other
than a duplication (write, below), `<>` (read and write), and each operand of `tee` (write) is
checked as a Read call (read) or an Edit call (write) on that path, protected paths and working
directories included; the command's decision is the strictest of its own decision and these
(deny, then ask outcome, then approve) (C001-REQ-0736, C001-REQ-0741, C001-REQ-0745).
`/dev/null`, `/dev/stdout`, `/dev/stderr` and file-descriptor duplications are not file
accesses. A redirection target containing an unquoted expansion (`$`, glob characters) cannot be
resolved and sends the command to the ask outcome; so does a target or `tee` operand that is not
a literal word in any other way (§5 "Literal words": an unquoted `(`, or a brace expansion such as
`{a,b}` or `{d..d}`). A target or `tee` operand that starts with `~` is the file under the shell
session's `HOME` (§8 "`~` in Bash words", Q-tildehome-01), and on Windows one written as a Git
Bash path without a drive (`/tmp/x`) is the file that the session's mount table names (§8 "Git
Bash paths without a drive", Q-gitbashmap-01); a target whose file §8 cannot determine cannot be
resolved either.

**`>&WORD` and duplications** (defect D-037; Q-dupredirect-01, answered by P-01 in Round 37 of
the 10-spec questions log, "Defect, path-resolution task"; critic CR-76). The operators `>&` and
`<&`, with or without a number `N` before them, are decided on the value of their WORD (§5
"Literal words"):

- **Duplication:** the value is one or more ASCII digits (`2>&1`, `>&2`, `0<&3`), digits followed
  by `-` (bash's move form `3>&1-`), or `-` alone (close, `2>&-`). It opens no file.
- **Write:** `[N]>&WORD` with any other literal value is a write of the file WORD, checked as an
  Edit call and suggested (§9 item 2) like `&>WORD`. With no number, or the number 1, bash and zsh
  write standard output and standard error to the file WORD, as `&>WORD` does
  (`echo hi >&.git/hooks/pre-commit` writes a protected path); with another number the engine
  checks the write all the same.
- **`<&WORD`** with any other literal value opens no file: bash refuses it with an error and runs
  no command, and zsh's `<&p` reads its coprocess. It is no file access.
- A WORD that is not a literal word cannot be resolved (`2>&$FD`, `>&"$LOG"`, `<&$FD`): after
  `>&` its value can be digits or a file name, and one rule serves both operators. The command
  substitutions in it are subcommands of their own (§4.2). A WORD written `!` follows "Targets
  the shell does not open as files" below.

- **Redirections of compound commands and functions** (C001-REQ-0736; defect D-028). A redirection attached to
  a compound command (`{ …; }`, `( … )`, `for`, `select`, `while`, `until`, `if`, `case`,
  `[[ … ]]`, `(( … ))`, a coprocess) or to the body of a function definition is a file access of
  the command, checked as above like the redirections of a simple command. A function's
  redirections apply each time it is called; they are checked once, whether or not the command
  calls it. `{ echo hi; } > .git/hooks/pre-commit` therefore reaches the ask outcome with the
  decision reason `ProtectedPath`, and `(cat) < ~/.ssh/id_ed25519` is checked as a Read call on
  that key.
- **Relative targets** are resolved against the directory the shell is in when the redirection
  takes effect: the session's current directory, changed by the directory changes of the command
  that come before it (§5 "Directory changes"). A relative target that a directory change makes
  unresolvable (§5) cannot be resolved.
- **Targets the shell does not open as files** (defect D-032). A target at or below `/dev/tcp/` or `/dev/udp/`
  is a network connection that bash opens itself (C001-REQ-0735), and a target written `!` is
  zsh's clobber form `>!`, `>>!`, `&>!` or `>&!`, after which zsh writes the next word, which a
  bash parser reads as an argument (C001-REQ-0736): both cannot be resolved, so the command
  reaches the ask outcome with an empty suggestion list, in every shell.
- **`tee` run by `xargs`** (defect D-026): its operands come from standard input, so it has a
  target that cannot be resolved (§4.3 item 2).
- **In every mode but `bypassPermissions`** (Q-bypassunresolved-01, answered by P-01 in Round 38
  of the 10-spec questions log, "Bypass approves them, as built"; critic CR-77). A target that
  cannot be resolved, and a command that cannot be parsed or nests past the bound (§4.1,
  C001-REQ-0729), reach the ask outcome in every mode except `bypassPermissions`, `acceptEdits`
  included: no allow rule, read-only approval or mode approves them, and only a deny of the
  command or of another part of it decides first. In `bypassPermissions`, C001-REQ-0706 approves
  them unless a deny or ask rule matches the command or another part of it (C001-SPEC-STATES §3).
  No rule can be checked against the file such a target names or against the parts of such a
  command, so in that mode a deny rule for that file or part does not stop it, as it does not
  stop a command written as `sh -c '…'` (RK-6): `make > $OUT` runs with no prompt under the deny
  rule `Edit(//etc/**)` when `OUT` holds `/etc/x`.

As built, with no code change (Q-bypassunresolved-01): `crates/oxigent-core/src/permission/engine.rs`
› `Inner::bash_call` gives a `FileAccess::Unresolvable` target the outcome approve when the mode
is `bypassPermissions` and the ask outcome in every other mode, and decides the mode (step 3)
before it asks for `Analysis::Unparseable`, after the deny and ask rules have been matched
against the whole text.

Code change for C001-T-134 (defect D-037; Q-dupredirect-01, answered by P-01 in Round 37 of the
10-spec questions log; test first): as built, brush-parser 0.5.0 gives `[N]>&WORD` and `[N]<&WORD`
as `IoRedirect::File(_, DuplicateOutput | DuplicateInput, IoFileRedirectTarget::Duplicate(word))`
for any word (`parser/peg.rs` › `io_fd_duplication_source`), and
`crates/oxigent-core/src/permission/bash/redirect.rs` › `access_of` already takes `[N]>&WORD` as
a write when WORD as written is neither all digits nor `-`, so `echo hi >&.git/hooks/pre-commit`
is probably checked as a protected write already; no test covers it. The as-built code differs
from the list above in three points: it decides on the word as written, not on its value
(`>&"1"` counts as a write of the file `1`); it takes the move form `>&1-` as a write of the file
`1-`; and `permission/bash/adapter.rs` › `redirect_nested_text` walks `Filename` targets only, so
a command substitution in a `>&` or `<&` target is no subcommand and the deny rule
`Bash(rm -rf *)` does not deny `echo hi >&$(rm -rf build)`, which asks instead. The task writes
the tests of the scenarios derived from this section first, records which fail, then decides on
the value, takes the move form as a duplication, and walks duplication targets for substitutions.

Code change for C001-T-134 (defects D-028 for the compound commands and function bodies, D-032
for the targets the shell does not open as files; Q-bashgapsfix-01, answered by P-01 in Round 35
of the 10-spec questions log, "7 defects, split by code area"): as built,
`crates/oxigent-core/src/permission/bash/adapter.rs` › `Walker::command` walks the redirections
of `Command::Compound` for substitutions only and records them in no `SubCommand::redirects`, and
for `Command::Function` it walks `FunctionBody.0` and ignores the redirections of
`FunctionBody.1`; `permission/bash/redirect.rs` › `file_accesses` reads the redirections of simple
commands only. `{ echo hi; } > .git/hooks/pre-commit` is therefore approved as read-only in every
mode, with no check of the write, and `(cat) < ~/.ssh/id_ed25519` reads the key with no prompt;
`>! file` and `/dev/tcp/…` targets are checked as files named `!` and `/dev/tcp/…`. The change
records the redirections of compound commands and function bodies as file accesses of the
command, treats the targets of the previous bullets as unresolvable, and adds a test for each
compound kind and each of these targets.

## §5 Read-only command set
A subcommand is read-only when its command name (after §4.3) is listed, it is not run by `xargs`
(§4.3 item 2), every word that §4.3 leaves is a literal word ("Literal words" below), its options
and operands avoid the exclusions of the table, in every spelling ("Spellings of options" below),
and of item 2 of "Words the shell evaluates" below, and every path operand, after §8 normalisation
against the directory the shell is in when the subcommand runs ("Directory changes" below), lies
inside the working directories (C001-REQ-0733, C001-REQ-0734); for `git`, the repository check
below also passes (C001-REQ-0735; defect D-035). An evaluating construct (§4.2) is
never read-only; the other subcommands of the same command are judged on their own. General
exclusions: a subcommand longer than 10 000 characters, a
subcommand that keeps its leading assignments (§4.3; an assignment to `PATH` or `IFS` among them),
a UNC path operand on Windows (`\\host\share`, `//host/share`), also when a `~` gives it (§8).
A path operand that starts with `~` is normalised through the shell session's `HOME` (§8 "`~` in
Bash words", Q-tildehome-01), and on Windows one written as a Git Bash path without a drive
through the session's mount table (§8 "Git Bash paths without a drive", Q-gitbashmap-01); an
operand whose file §8 cannot determine counts as outside the working directories. A redirection is no path operand
and does not exclude the subcommand: §4.6 checks its target as a Read or Edit call, and the
command's decision is the stricter of the two (`echo hi > /tmp/x` is read-only as `echo hi`, and
its write to `/tmp/x` is checked as an Edit call).

| Command | Path operands | Options whose value is a path operand | Excluded options or forms |
|---|---|---|---|
| `cat`, `head`, `tail`, `stat`, `readlink`, `basename`, `dirname`, `nl`, `cmp` | all operands | — | — |
| `ls` | all operands; `.` when there is none | — | `-L` or `--dereference` together with `-R` or `--recursive` |
| `wc` | all operands | — | `--files0-from` |
| `file` | all operands | `-m`, `--magic-file` | `-f`, `--files-from`, `-C`, `--compile` |
| `du` | all operands; `.` when there is none | `-X`, `--exclude-from` | `--files0-from`, `-L`, `--dereference` |
| `realpath` | all operands | `--relative-to`, `--relative-base` | — |
| `tree` | all operands; `.` when there is none | `--gitfile`, `--infofile` | `-o`, `-R`, `-l` |
| `diff` | all operands | `--from-file`, `--to-file`, `-X`, `--exclude-from` | `-r` or `--recursive` without `--no-dereference` |
| `sort` | all operands | `--random-source` | `-o`, `--output`, `--compress-program`, `-T`, `--temporary-directory`, `--files0-from` |
| `uniq` | first operand | — | a second operand (output file) |
| `cut`, `tr` | operands of `cut` | — | — |
| `grep`, `egrep`, `fgrep` | operands after the pattern; `.` when there is none and `-r`, `--recursive` or `-d recurse` is given | `-f`, `--file`, `--exclude-from` | `-R`, `--dereference-recursive`, `-S` (BSD `grep`, macOS) |
| `rg` | operands after the pattern, every operand with `--files` or `--type-list`; `.` when there is none | `-f`, `--file`, `--ignore-file` | `--pre`, `--pre-glob`, `-z`, `--search-zip`, `--hostname-bin`, `-L`, `--follow` |
| `find` | starting points; `.` when there is none | `-newer`, `-anewer`, `-cnewer`, `-samefile`, and `-newerXY` when `Y` is not `t` | `-delete`, `-exec`, `-execdir`, `-ok`, `-okdir`, `-fprint`, `-fprint0`, `-fprintf`, `-fls`, `-files0-from`, `-L`, `-follow` |
| `cd` | the target directory ("Directory changes" below) | — | the forms whose target cannot be resolved ("Directory changes" below) |
| `echo`, `pwd`, `true`, `false`, `which`, `type`, `whoami`, `id`, `uname` | none | — | — |
| `printf` | none | — | any option (`-v NAME`); a format with `%n`; a numeric conversion or `*` with an argument that is not a number word ("Words the shell evaluates", item 2) |
| `test`, `[` | the word after each file test `-a`, `-b`, `-c`, `-d`, `-e`, `-f`, `-g`, `-h`, `-k`, `-p`, `-r`, `-s`, `-u`, `-w`, `-x`, `-G`, `-L`, `-N`, `-O`, `-S`, and the words before and after `-ef`, `-nt`, `-ot`, unless that word is itself one of these operators | — | the operators `-v`, `-R`; an arithmetic operator beside a word that is not a number word ("Words the shell evaluates", item 2) |
| `date` | none | `-f`, `--file`, `-r`, `--reference` | `-s`, `--set` |
| `git` | `-C <dir>`, the path operands of the subcommand, and `.` when there is no `-C` | the options of the git paragraph below | global options `-c`, `--config-env`, `--exec-path`, `--git-dir`, `--work-tree`, `--namespace`, `--bare`; see the git paragraph and the repository check below |

**Why these options** (defect D-026; Q-readonlypaths-01, answered by P-01 in Round 34 of the
10-spec questions log, "Defect, design now, new task"; C001-REQ-0734). An option of the third
column names a file that the command reads; its value is checked like any path operand, so
`date -f ~/.ssh/id_ed25519` (which prints each line it cannot read as a date) and
`diff --from-file=/etc/passwd a.txt` are not read-only, while `grep -f patterns.txt src` is. The
fourth column adds to the options that write files or run another command (C001-REQ-0734), which
are excluded whatever their value (`--hostname-bin` of `rg` runs the program it names; `-R` of
`tree` writes `00Tree.html` files; `-C` of `file` writes a compiled magic file; `-T` of `sort`
writes temporary files in that directory), two kinds of input that the check cannot see:

- **Lists of further files**: `--files0-from`, `--files-from`, `-f` of `file`, `-files0-from` of
  `find`. The files named in the list are read, and the list's content, standard input when it
  is `-`, is not known before the command runs.
- **Symbolic links followed below a directory operand**: `grep -R`, `rg -L`, `find -L`, `du -L`,
  `ls -RL`, `tree -l`, and `diff -r`, which follows them unless `--no-dereference` is given. A
  directory operand inside the working directories can hold a link to a directory outside them;
  the check sees the operand, not the files the recursion reaches through the link (C001-REQ-0738
  checks the forms of the operand itself).

**Implicit operand.** A command of the table that reads the current directory when it has no path
operand (`ls`, `du`, `tree`, `find`, `rg`, recursive `grep`, `git`) has the path operand `.`: the
directory the shell is in when it runs ("Directory changes" below). `ls` alone is read-only in the
session's current directory, which carry-over keeps inside the working directories
(C001-REQ-0510); after `cd /etc`, approved by an allow rule `Bash(cd *)`, it is not.

**File tests of `[[ … ]]`.** A `[[ … ]]` that is no evaluating construct (§4.2) is no subcommand,
so its file tests are checked on the command: the read-only set approves no subcommand of a command
whose `[[ … ]]` holds a file test of the `test` row whose operand is not a literal word or lies
outside the working directories. `[[ -f Cargo.toml ]] && cat Cargo.toml` stays read-only;
`[[ -e ~/.ssh/id_ed25519 ]] && echo yes` is not, as `test -e ~/.ssh/id_ed25519` is not.

**Spellings of options** (C001-REQ-0734; defect D-029). The options of the table are recognised in every
spelling that the command accepts, so that no other spelling hides a listed option:

- For every command of the table except `find`, `test` and `[`, a word before a `--` word that
  starts with a single `-` followed by two or more characters is a group of one-letter options
  (`-uo` is `-u -o`). A listed one-letter option is present when its letter is any character of
  the group after the `-`; when it takes a value, the value is the rest of the group after its
  letter or, when its letter ends the group, the next word (`sort -uo out.txt in.txt`,
  `sort -uoout.txt in.txt`, `git grep -iOvi x`). A letter inside another option's attached value
  counts too; that can only exclude a subcommand or add a path operand, never approve one.
- A word `--name` or `--name=value` is a listed long option whose full name starts with `name`,
  because GNU tools and git accept a unique prefix of a long option (`sort --compress=sh`,
  `git grep --open='sh -c id' x`), unless `name` is itself the full name of another option of the
  same command (`--exclude` of `grep`, `diff` and `du` is not `--exclude-from`; `--info` of `tree`
  is not `--infofile`; `--ignore` of `rg` is not `--ignore-file`). A listed long option that
  takes a value has it after `=` or in the next word.
- `find` options and predicates, and the operators of `test` and `[`, are matched as whole words.

**Read-only `git` subcommands:** `status`, `log`, `show`, `diff`, `blame`, `shortlog`, `describe`,
`rev-parse`, `rev-list`, `ls-files`, `ls-tree`, `cat-file`, `merge-base`, `grep`; `reflog` with no
argument or `show`; `branch` with listing options only (`-a`, `-r`, `-v`, `-vv`, `--list`,
`--show-current`, `--contains`, `--merged`, `--no-merged`, `--sort`, `--format`, `--color`,
`--no-color`); `tag` with no argument or listing options only (`-l`, `--list`, `-n`, `--contains`,
`--points-at`, `--sort`, `--format`); `remote` with no argument or `-v`; `config` with `--get`,
`--get-all`, `--get-regexp`, `--list` or `-l`; `stash list`; `stash show`; `worktree list`.
Excluded options of these: `--output`, `--ext-diff`, `-O`, `--open-files-in-pager` (in every
spelling: `--open=…` runs the pager command it names). Options whose value is a path operand
(defect D-026): `blame` `--contents`, `-S` and `--ignore-revs-file`; `grep` `-f`; `ls-files` `-X`
and `--exclude-from`; `config` `-f` and `--file`; `rev-parse` `--resolve-git-dir`. The global
option `--bare` is excluded: it makes the current directory the repository, so git reads its
configuration from a file without a protected name (§6).

**Repository check** (defect D-035; Q-gitconfig-01, answered by P-01 in Round 35 of the 10-spec
questions log, "Repository check in engine"; C001-REQ-0734, C001-REQ-0735). Read-only `git`
subcommands run programs that the repository's configuration names: `core.fsmonitor` (`status`),
`diff.external` and the `textconv` and `command` of diff drivers (`diff`, `log -p`, `show`,
`blame`), the `clean` filter of a filter driver (`status`, `diff`), `gpg.program` (`log` and
`show` with signatures), `core.pager` (with `-p`); in a partial clone, `log -p`, `show`, `diff`
and `blame` also fetch missing objects from the remote (C001-REQ-0735). Git finds the repository
by walking up from the directory it starts in, and takes a directory that holds `HEAD`,
`objects/` and `refs/` as a bare repository, whose `config` has no protected name (§6): a model
can create one with writes that mode `acceptEdits` approves inside the working directories, and a
project can contain one. A `git` subcommand of the read-only set is therefore read-only only when
each of these holds:

1. **Environment.** The session environment (C001-IF-001 §11) holds neither `GIT_DIR` nor
   `GIT_COMMON_DIR`; with either, git takes the repository from it without a walk.
2. **Start directories.** The directories git can start in are the possible directories of
   "Directory changes" below at the subcommand, each changed by the git command's `-C` options in
   their order (each `-C` relative to the directory before it), in both forms of §8. A start
   directory that cannot be resolved already makes the subcommand not read-only, through its
   `-C` operand or its implicit operand `.`.
3. **Walk.** From each start directory up to the root of its form, at each directory in turn:
   - when the directory is named `.git` and holds an entry named `HEAD`, or holds an entry named
     `.git` that is a file, a link, or a directory holding an entry named `HEAD`, the repository
     is found through a `.git` entry: the walk ends and items 4 and 5 apply;
   - otherwise, when the directory holds an entry named `HEAD`, it can be a bare repository: the
     subcommand is not read-only;
   - otherwise the walk goes on with the parent directory.

   This is git's own order, `.git` before the directory itself. A `.git` directory without `HEAD`
   does not end the walk (critic CR-84): git rejects such a directory and goes on to test the
   directory that holds it as a bare repository, and so does the walk, so an empty `x/.git/` next
   to a model-written `x/HEAD` and `x/config` makes `git -C x status` not read-only. Names compare
   under the case rule of §6, on Windows after the name normalisation of §8 "Text of the forms". A
   walk that reaches the root finds no repository, and git then reads only the user's
   configuration: the check passes. A directory whose entries cannot be read makes the subcommand
   not read-only. The `HEAD` test is wider than git's, which also needs `objects/` and `refs/` (or
   a `commondir` file) and a valid `HEAD`, so a folder that git would not take as a bare
   repository costs a prompt, never an approval. One case is left to RK-6: a `.git` directory that
   holds `HEAD` but that git rejects (a damaged repository) ends the walk, while git goes on to the
   folder that holds it; making or damaging a `.git` directory needs the user (§6).
4. **Git directory.** The git directory is the `.git` directory, or the directory named `.git`
   that the walk started in or reached, or, for a `.git` file, the directory that its `gitdir:`
   line names, relative to the file's directory when the line holds a relative path. When the git
   directory holds a `commondir` file, the directory that file names is the common directory,
   which holds the shared `config` and objects. The subcommand is not read-only when a `.git` file
   has no readable `gitdir:` line, or when the git directory or the common directory has no
   component named `.git` in one of its two forms (§8), because its `config` is then no
   protected path: a `.git` link to another folder, a `.git` file that names a folder elsewhere
   (`git clone --separate-git-dir`), a linked worktree of a bare repository. Linked worktrees and
   submodules of a repository with a `.git` directory keep their git directories below it and
   pass.
5. **Partial clone and includes.** The subcommand is not read-only when the git directory or the
   common directory holds a `config` or `config.worktree` file whose text contains `promisor`,
   `partialclone` or `[include`, compared without regard to case (the last also finds the
   `[includeIf` section headers), or an `objects/pack/` directory that holds a file whose name
   ends in `.promisor` (C001-REQ-0735). An included file can name a promisor remote that the
   repository's own files do not show, so a repository whose configuration includes other files
   costs a prompt (critic CR-86). A file or directory of this item that exists but cannot be read
   makes the subcommand not read-only too.
6. **Same-command writes.** The subcommand is not read-only when the command has a redirection
   or `tee` target (§4.6) whose file name is `HEAD` under the case rule of §6: the check runs
   before the command, and such a write can make a folder a repository before git starts.
   A command that runs with no allow rule, no `bypassPermissions` and no answer of the user
   creates files only through such targets (§5 excludes the options that write); a subcommand
   that an allow rule approves (`Bash(cp *)`) runs with the user's approval (RK-6).
7. **Time of the check.** The walk and the reads of items 4 and 5 take place once, at the
   permission check, off the session task (architecture §6, "Performance"). A change that
   another process makes after the check is not seen (RK-6; architecture §6.1).

What stays the user's (RK-6), like a start-up file: the configuration of a repository found
through a `.git` entry, which lies in its `.git/` directory (protected, §6) and includes no other
file (item 5); the user's configuration (`~/.gitconfig`, `.config/git/config`, both protected,
the system configuration, and the files that the `GIT_CONFIG_*` variables of the session
environment name), a promisor remote that it names included; and the drivers and filters of that
configuration that a `.gitattributes` file selects, which the model can write.

Examples, primary working directory `/work/proj` holding the repository `/work/proj/.git`, which
is no partial clone; mode `acceptEdits`; no permission rule; `GIT_DIR` unset:

| Command | Outcome |
|---|---|
| `git status`, `git -C src log -p`, `cd .git && git log` | read-only: each walk reaches the `.git` entry, or starts in the directory named `.git`, first |
| `git -C x status`, where `x` holds `HEAD`, `objects/`, `refs/` and a `config`, all written by the model | not read-only: `x` holds `HEAD`; `AddRules { Allow, [Bash(git -C x status)] }` |
| `echo 'ref: refs/heads/main' > x/HEAD; git -C x status` | not read-only: the command writes a file named `HEAD`; `AddRules { Allow, [Bash(git -C x status)] }` |
| `git status` where `/work/proj/.git` is a link to `/work/proj/gitdata` | not read-only: the resolved form of the git directory has no `.git` component |
| `git -C x status`, where `x` holds an empty directory `.git/` and the model-written `HEAD`, `objects/`, `refs/` and `config` | not read-only: `x/.git` holds no `HEAD`, so the walk tests `x`, which holds `HEAD`; `AddRules { Allow, [Bash(git -C x status)] }` |
| `git log -p` in a repository cloned with `--filter=blob:none` | not read-only: partial clone; `AddRules { Allow, [Bash(git log -p)] }` |
| `git status` where `/work/proj/.git/config` holds `[includeIf "gitdir:/work/"]` | not read-only: the configuration includes other files (item 5); `AddRules { Allow, [Bash(git status)] }` |
| `git status` with `GIT_DIR` in the session environment | not read-only (item 1) |

Code change for C001-T-135 (defect D-035; Q-gitconfig-01, answered by P-01 in Round 35 of
the 10-spec questions log; the `HEAD` test of a `.git` directory and the include test added for
critic CR-84 and CR-86): as built, `crates/oxigent-core/src/permission/bash/readonly.rs` ›
`git` decides on the command's words alone and reads no file, so in mode `acceptEdits` a model
that writes `x/HEAD`, `x/objects/`, `x/refs/` and an `x/config` that sets `core.fsmonitor`, each
write approved inside the working directories, then has `git -C x status` approved as read-only,
and git runs the program that `x/config` names; a partial clone fetches with no prompt. The task
writes the tests of the scenarios derived from this paragraph first; then has the engine run
items 1 to 6 for each `git` subcommand that the words leave read-only, with the start directories
of the D-026 change (same task) and the session environment of C001-IF-001 §11, on the blocking
pool.

Code change for C001-T-135 (defect D-029; Q-bashgapsfix-01, answered by P-01 in Round 35
of the 10-spec questions log, "7 defects, split by code area"; option spellings and the exclusions
added in this revision): as built, `crates/oxigent-core/src/permission/bash/readonly.rs` ›
`without`, `after_pattern`, `find` and `git` compare each word with the listed options exactly,
or by the prefix of the listed option followed by `=` or (for short options) by an attached
value, and know neither groups of one-letter options nor abbreviated long options:
`sort -uo .git/hooks/pre-commit in.txt` writes a protected path, `sort -uo/home/u/.bashrc in.txt`
writes outside the working directories, `sort --compress=sh -S 1 big.txt` and
`git grep --open='sh -c id' x` run a program, all approved as read-only with no prompt in every
mode. `--hostname-bin` of `rg`, `-R` of `tree`, `-C` of `file`, `-T` of `sort` and git's `--bare`
are not excluded; `rg --files /etc` counts `/etc` as the pattern, not as a path operand. The change
applies "Spellings of options" in one place used by every row, adds the exclusions of the table,
and adds a test per row for each spelling.

**Literal words** (as built, `crates/oxigent-core/src/permission/bash/model.rs` › `literal`,
except for `(`, brace expansion, a leading `=` and process substitution words, see the code note). A literal word is a word whose value is known
before the command runs. Its value is the word with its quotes and escapes removed. Outside single
quotes it holds no `$` and no backquote, and unquoted it holds no glob character (`*`, `?`, a `[`
that a `]` follows), no `(` (an extended glob such as `@(…)`, or a zsh glob qualifier such as
`(e:…:)`, which runs code) and no brace expansion: a `{…}` that holds an unquoted `,` or `..`
(`{a,b}`, `{1..3}`), which the shell turns into other words. `HEAD@{1}` holds neither and is
literal. A word that starts with an unquoted `=` is not literal either: zsh replaces `=name` by the
path of the command `name` (`cat =ls` reads `/bin/ls`), and one rule serves both shells. A leading
`~` follows §8 "`~` in Bash words". §4.6 applies the same definition to redirection targets and
`tee` operands.

A process substitution word `<( … )` or `>( … )` is a pipe, not a file: it is no path operand and
does not make its subcommand not read-only; its commands are subcommands of their own (§4.2), so
`diff <(sort a.txt) <(sort b.txt)` is read-only when `sort a.txt` and `sort b.txt` are.

Code change for C001-T-134 (Q-t133split-01; defect D-025;
Q-analysisgaps-01, answered by P-01 in Round 34 of the 10-spec questions log, "Defects, fix with
D-023"; suspected from the code, not yet confirmed by a test): as built, `literal` treats `(`,
`{`, `}` and a leading `=` as ordinary characters. `cat {/etc/passwd,x}`
therefore counts as reading `/work/proj/{/etc/passwd,x}` and is read-only, while the shell reads
`/etc/passwd`; and `echo x > .clau{d..d}e/settings.json` is checked as a write to
`.clau{d..d}e/settings.json`, which is no protected path (§6), so mode `acceptEdits` approves a
write to `.claude/settings.json` (C001-REQ-0742). The fix adds these cases to `literal`, which
serves §4.6 and this section alike, keeps process substitution words out of the path operands
(the adapter marks them, `adapter.rs` › `Collected::item`), and adds a test for each.

**Words the shell evaluates** (defect D-023; Q-readonlyeval-01, answered by P-01 in Round 33 of
the 10-spec questions log, "Log a defect, fix in T-133", the fix taken by C001-T-134, the task
split from C001-T-133, Q-t133split-01; C001-REQ-0733, C001-REQ-0734). Bash, and zsh where it is the
session's shell (C001-IF-012 §9 "Shell"), evaluate some words as a variable name or an arithmetic
expression:

- a variable name with a subscript (`a[…]`) has its subscript evaluated, and the shell runs the
  command substitutions written in it even when the word was quoted: `'a[$(cmd)]'` holds no
  substitution that §4.2 finds and names no file, yet `[ -v 'a[$(cmd)]' ]` runs `cmd`;
- in an arithmetic expression each variable name is replaced by its value, which is evaluated
  again as an expression, so a plain name runs a command when its value holds such a subscript;
  within one command a `for` loop can give it that value
  (`for v in 'a[$(cmd)]'; do [[ v -eq 0 ]]; done`);
- a name that the shell assigns keeps its new value for the rest of the command:
  `printf -v PATH %s ./bin; ls` runs `./bin/ls` (against C001-REQ-0734).

The analysis evaluates none of these words. The read-only set therefore approves no subcommand in
which such an evaluation can happen:

1. **Number words.** A number word is a literal word whose value is an optional `+` or `-`, one or
   more ASCII digits, and optionally a `.` followed by one or more ASCII digits (`42`, `-1`,
   `3.5`). A name, a subscript or any other text is no number word, quoted or not, and a word that
   is not literal is none.

   **Evaluating expansions** (defect D-027; used by §4.2 and below). Outside single quotes, an
   evaluating expansion is:
   - an arithmetic expansion `$(( … ))` or `$[ … ]`;
   - a parameter expansion in braces that has none of the plain forms: `${name}`, `${N}`, a
     special parameter (`${@}`, `${*}`, `${#}`, `${?}`, `${-}`, `${$}`, `${!}`, `${0}`),
     `${#name}`, `${name[@]}`, `${name[*]}`, `${#name[@]}`, `${#name[*]}`, and `${name OP word}`
     with `OP` one of `-`, `:-`, `+`, `:+`, `?`, `:?`, `#`, `##`, `%`, `%%`, `/`, `//`, `/#`,
     `/%`, `^`, `^^`, `,`, `,,` and a `word` that holds no evaluating expansion. Every other
     braced form evaluates, in particular a subscript `${name[…]}` other than `[@]` and `[*]`,
     an indirection `${!…}`, a transformation `${…@…}` (`@P` runs the command substitutions of
     the value), a substring `${name:offset}` or `${name:offset:length}` (arithmetic), an
     assignment `${name=word}` or `${name:=word}`, and zsh's parameter flags `${(…)…}`;
   - an unbraced `$name` followed directly by `[`, which zsh reads as a subscript.

   An unbraced `$name`, `$N` or special parameter is plain: it gives its value as text and
   evaluates nothing, so `cat <<EOF` with the body line `$HOME` stays read-only (architecture
   §6.2, "Evaluating expansions, defined once"); a read-only subcommand still has literal words
   only.
2. **Subcommands that evaluate a word** are not read-only, whatever their path operands:
   - `printf` with an option, that is a word that starts with `-`, other than `--`, before its
     format: `-v NAME` and `-vNAME` assign `NAME` in bash and zsh;
   - `printf` whose format, the first word after its options and an optional `--`, holds the
     conversion `%n`: zsh assigns the number of characters written so far to the variable that
     the argument names;
   - `printf` whose format holds a conversion other than `%s`, `%b`, `%q`, `%c` and `%%`, or a `*`
     width or precision, and that has an argument after the format that is not a number word:
     zsh evaluates the argument of a numeric conversion, and of a `*`, as an arithmetic
     expression. `printf '%d\n' 42` stays read-only; `printf '%d\n' 'a[$(cmd)]'` and
     `printf '%s: %d\n' a 3` are not;
   - `test` and `[` with a word `-v` or `-R` among their arguments: the variable lookup evaluates a
     subscript;
   - `test` and `[` with a word `-eq`, `-ne`, `-lt`, `-le`, `-gt` or `-ge` whose word just before
     or just after it is not a number word: zsh evaluates both operands as arithmetic expressions.
     Bash's `test` and `[` accept integers only, but one rule serves both shells;
   - a subcommand with a word `{name}` (a shell variable name in braces) followed directly by a
     redirection operator (`ls {PATH}>/dev/null`): bash and zsh open a new file descriptor and
     assign its number to `name`, while a bash parser that has no such form, brush-parser 0.5.0
     among them, reads `{PATH}` as a word.
3. **Evaluating constructs.** The parts of a command that evaluate outside its simple commands
   (`(( … ))`, an arithmetic `for`, an evaluating `[[ … ]]`, `for`, `select` or `case` header, a
   here-string or here-document with an evaluating expansion, a coprocess) are the evaluating
   constructs of §4.2: each is a subcommand of the command that is never read-only (defect
   D-027). The other subcommands of the command are judged on their own: `ls` in
   `(( 1 + 1 )) && ls` is read-only. A command or process substitution in a construct is no
   reason: its commands are subcommands of their own (§4.2). The words of a simple command need
   no rule here, because a read-only subcommand has literal words only ("Literal words" above), so
   `echo $((v))` and `echo ${x@P}` are not read-only already.
4. **What such a command gets.** The read-only set approves neither the subcommands of item 2 nor
   the evaluating constructs of item 3 at step 5 of C001-REQ-0715. The command falls to the
   normal decision order: deny and ask rules match its subcommands and constructs (steps 1 and
   2), the permission mode decides at step 3, an allow rule approves a subcommand at step 4, and
   otherwise the call reaches the permission callback with the suggestions of §9 ("Bash
   suggestions"). An evaluating construct is approved at step 4 only by an allow rule equal to its
   matching text (§4.2; Q-evalallow-01, answered by P-01 in Round 34 of the 10-spec questions
   log, "Exact rule for the construct"), so `Bash(ls)` no longer approves
   `[[ 'a[$(cmd)]' -eq 0 ]] && ls`. A subcommand of item 2, and every other evaluating subcommand
   of §4.2 (a `let`, a builtin that takes a variable name with a word whose value holds a
   subscript, a word with an evaluating expansion),
   is likewise approved at step 4 only by an allow rule equal to its matching text (defect D-027;
   Q-evalwords-01, answered by P-01 in Round 35 of the 10-spec questions log, "Exact rule, every
   evaluating cmd"): `Bash(printf *)` does not approve `printf -v PATH %s ./bin`, nor
   `Bash(echo *)` `echo ${x:='a[$(id)]'} $((x))`, which assigns `x` and then runs `id` through
   its value; each gets its exact rule in the suggestion (§9).
5. **Kept out of the set.** Builtins that assign or evaluate by design are not in the table and a
   subcommand so named is never read-only: `read`, `mapfile`, `readarray`, `declare`, `typeset`,
   `local`, `export`, `readonly`, `unset`, `let`, `eval`, `source`, `.`, `getopts`, `set`, `shift`,
   `alias`, `unalias`, `hash`, `enable`, `trap`, `shopt`, `pushd`, `popd`, `exec`, and zsh's
   `print`, `vared` and `chdir`; a builtin not in the table is never read-only in any case. The
   rules apply to the command name that §4.3 leaves: `builtin printf -v X y` is `printf -v X y`.
6. **Examples.** Primary working directory `/work/proj`, mode `default`, no permission rule, any
   platform and shell. "Not read-only" means that the call reaches the permission callback with
   the suggestion shown:

   | Command | Outcome | Reason |
   |---|---|---|
   | `printf -v PATH %s ./bin; ls` | not read-only; `AddRules { Allow, [Bash(printf -v PATH %s ./bin)] }` | item 2, option; `ls` stays read-only |
   | `[ -v 'a[$(id)]' ] && ls` | not read-only; `AddRules { Allow, [Bash([ -v 'a[$(id)]' ])] }` | item 2, `-v` |
   | `printf '%d\n' 'a[$(id)]'`, `printf 'x%n' PATH`, `[ x -eq 0 ] && ls` | not read-only | item 2, forms that zsh evaluates |
   | `[[ 'a[$(id)]' -eq 0 ]] && ls` | not read-only; `AddRules { Allow, [Bash([[ 'a[$(id)]' -eq 0 ]])] }` | item 3, `[[ … ]]`; `ls` stays read-only |
   | `[[ -v 'a[$(id)]' ]] && ls` | not read-only; `AddRules { Allow, [Bash([[ -v 'a[$(id)]' ]])] }` | item 3, `-v` |
   | `for v in 'a[$(id)]'; do [[ v -eq 0 ]]; done; ls` | not read-only; `AddRules { Allow, [Bash(for v in 'a[$(id)]'), Bash([[ v -eq 0 ]])] }` | item 3: the `for` list value holds `[` then `$`; `v` is no number word |
   | `cat <<EOF` with the body line `$((v))` | not read-only; `AddRules { Allow, [Bash(<<EOF` line feed `$((v))` line feed `)] }` | item 3, arithmetic expansion in a here-document body |
   | `(( 1 + 1 )) && ls` | not read-only; `AddRules { Allow, [Bash((( 1 + 1 )))] }` | item 3, arithmetic command |
   | `for ((i = 0; i < 1; i++)); do ls; done` | not read-only; `AddRules { Allow, [Bash(for ((i = 0; i < 1; i++)))] }` | item 3, arithmetic `for` |
   | `ls {PATH}>/dev/null; cat a.txt` | not read-only; `AddRules { Allow, [Bash(ls {PATH})] }` | item 2, named file descriptor assigns `PATH` |
   | `printf '%s\n' a b`, `printf '%d\n' 42`, `test 3 -eq 3 && ls` | read-only | number words only |
   | `[[ -f Cargo.toml ]] && cat Cargo.toml` | read-only | `-f` evaluates no word; `Cargo.toml` lies inside |
   | `[[ -n $(git status --porcelain) ]] && echo dirty` | read-only | a command substitution; `git status --porcelain` is read-only |
   | `cat <<EOF` with the body line `$HOME/x` | read-only | `$HOME` is a plain expansion |

Code change for C001-T-134 (Q-t133split-01; defect D-023,
suspected, not yet confirmed by a test; the constructs of item 3 follow the D-027 note of §4.2):
as built,
`crates/oxigent-core/src/permission/bash/readonly.rs` › `NO_OPERANDS` holds `printf`, `test` and
`[` without any option or operand check, so every form of item 2 is read-only;
`permission/bash/adapter.rs` › `Walker::compound` lists no subcommand for `[[ … ]]` (`test_expr`
only looks for command substitutions in its operands), for `(( … ))` or for an arithmetic `for`,
and no check looks at the words outside subcommands, so `permission/engine.rs` ›
`Inner::sub_approved`, through `permission/bash/matcher.rs` › `all_approved`, approves every
command of item 3 whose subcommands are read-only. The task:

1. confirms D-023 first, with tests that run forms of items 2 and 3 in the real shell (bash on
   Linux, Git Bash on Windows, zsh where the runner has it) with a command substitution that
   creates a marker file;
2. writes the tests of the scenarios that the test designer derives from this section;
3. applies item 2 in `read_only_operands`, named file descriptors included (a word `{name}`
   whose source span ends where a redirection's begins); has the adapter, the only module that
   names brush-parser types (C001-ADR-002), decide the evaluating expansions of item 1 on the
   word pieces (`WordPiece::ArithmeticExpression`, and the `ParameterExpr` variants other than the
   plain forms) and emit the evaluating constructs of item 3 (`ExtendedTestExpr::UnaryTest` with
   `UnaryPredicate::ShellVariableIsSetAndAssigned` or `ShellVariableIsSetAndNameRef`,
   `ExtendedTestExpr::BinaryTest` with an `Arithmetic…` predicate, `CompoundCommand::Arithmetic`,
   `CompoundCommand::ArithmeticForClause`, `ForClauseCommand`, `CaseItem` and
   `CoprocessCommand`, here-strings and here-documents) as the D-027 note of §4.2 describes,
   instead of a flag that removes the read-only set from the whole command.

**Inputs the analysis does not see** (defect D-026; Q-readonlypaths-01, answered by P-01 in Round
34 of the 10-spec questions log, "Defect, design now, new task"; C001-REQ-0734). A subcommand is
not read-only when the files it reads depend on input that is not known before the command runs:

- arguments that `xargs` reads from standard input (§4.3 item 2): `echo ~/.ssh/id_ed25519 | xargs
  cat` is not read-only, whatever `echo` prints;
- lists of further files and symbolic links followed below a directory operand (the fourth
  column of the table, "Why these options");
- a directory change whose target cannot be resolved, for the relative paths after it
  ("Directory changes" below).

**Directory changes** (defect D-026; C001-REQ-0734, C001-REQ-0736). The shell resolves a relative
path against the directory it is in when the subcommand runs, which the command itself can change.
The engine therefore resolves each relative path operand, the implicit operand `.` and each
relative redirection or `tee` target (§4.6) against every directory the shell can be in at that
point:

1. **Start directory.** The directory the command starts in: the session's current directory for
   the Bash tool (C001-IF-012 §9, "Directory carry-over"), or the primary working directory when
   the start-directory check of C001-IF-012 §9 would reset it, as that check would decide at the
   time of the permission check (§8, first bullet).
2. **Directory changes.** A subcommand whose command name after §4.3 is `cd`, `pushd`, `popd` or
   zsh's `chdir`, whatever approves it (the read-only set, an allow rule, the mode).
3. **Target.** `cd DIR`, `chdir DIR` and `pushd DIR`, with the options `-L`, `-P`, `-e` and `--`
   before `DIR`, have the target `DIR`, resolved by §8 against the directory before the change
   ("`~` in Bash words", Git Bash paths); `cd` and `chdir` without an operand have the target `~`.
   The target **cannot be resolved** when:
   - the operand is `-` (the previous directory, `OLDPWD`), or a word `-N` or `+N` (an entry of
     the directory stack); `popd` in every form, and `pushd` without a directory operand;
   - there is more than one operand (zsh's `cd OLD NEW` replaces `OLD` by `NEW` in the current
     path), or the option `-@`;
   - the operand is not a literal word, or §8 cannot determine its file;
   - the target is not an existing directory at the time of the check: bash's `cdable_vars` and
     zsh's `CDABLE_VARS`, which a start-up file can set, then take the operand as the name of a
     variable that holds the directory;
   - the operand is relative, its first component is neither `.` nor `..`, and the session
     environment (C001-IF-001 §11) holds a non-empty `CDPATH`, through which the shell searches
     other directories first;
   - the operand is relative and the change stands inside a loop body or a function body, which
     can run it more than once, or another directory change stands before it (item 4).
4. **Possible directories.** The directories the shell can be in when a subcommand runs are the
   start directory and the target of each directory change that stands before it in the command
   text, or anywhere inside a loop body or a function body of the command (which can run before
   it). A change counts whether or not it runs (`cd a || cat x`, `(cd a); cat x`, `cd a | cat x`),
   which can only add directories.
5. **Check.** A relative path is inside the working directories only when it is inside, in both
   forms of §8, against each possible directory; when one possible directory cannot be resolved,
   the relative path cannot be resolved either: as a path operand it counts as outside the working
   directories, as a redirection or `tee` target it sends the command to the ask outcome with an
   empty suggestion list (§4.6, §9 "Excluded Bash calls"). The target of a read-only `cd` is
   itself a path operand checked this way. Absolute paths and `~` paths do not depend on the
   directory.
6. **Not seen** (RK-6): a directory change made by text that the shell evaluates (`eval`,
   `source`, `.`), by a function or alias of a start-up file, by a start-up file's `cd` hook
   (zsh's `chpwd`), or by a `CDPATH` that a start-up file or the command sets. None of these
   subcommands is read-only, so such a change runs only after an allow rule, the mode or the user
   approved it.
7. **Examples.** Primary working directory and session directory `/work/proj`, mode `default`, no
   permission rule, `CDPATH` unset, `docs` and `src` existing directories, `docs/link` a symbolic
   link to `/etc`:

   | Command | Outcome |
   |---|---|
   | `cd src && cat main.rs` | read-only: `main.rs` is inside against `/work/proj` and against `/work/proj/src` |
   | `cd docs && cat link/passwd` | not read-only: against `/work/proj/docs`, `link/passwd` has the resolved form `/etc/passwd`; `AddRules { Allow, [Bash(cat link/passwd)] }` |
   | `cd - && cat x`, `cd ~u && cat x`, `cd $D && cat x` | not read-only: the target cannot be resolved, so neither can `x` |
   | `cd build && ls` when `build` does not exist | not read-only: the target cannot be resolved |
   | `cd src && cd sub && ls` | not read-only: a relative target after another change |
   | `cd src && echo hi > out.txt` | read-only as `cd src` and `echo hi`; the write is checked as Edit calls on `/work/proj/out.txt` and `/work/proj/src/out.txt` |
   | `cd /etc && ls`, under the allow rule `Bash(cd *)` | `cd /etc` is approved by the rule; `ls` is not read-only, its implicit operand `.` being `/etc`; `AddRules { Allow, [Bash(ls)] }` |
   | `cd src && ls` with `CDPATH=/srv` in the session environment | not read-only: the shell may change to `/srv/src` |
   | `git -C docs log` | read-only: `-C docs` is inside |

Code change for C001-T-135, the new task before C001-M-06 (Q-readonlypaths-01; defect D-026): as
built,
`crates/oxigent-core/src/permission/engine.rs` › `Inner::operand_path` and `Inner::operand_inside`
resolve every relative Bash path against `EngineConfig::cwd`, the primary working directory, not
the session's current directory of the Bash tool, and know no directory change of the command;
`permission/bash/readonly.rs` › `read_only_operands` checks the first operand of `cd` only (so
`cd -` counts as the directory `/work/proj/-`) and none of the options of the third column;
`permission/bash/model.rs` › `wrapper_len` strips a bare `xargs` without a trace, so
`echo ~/.ssh/id_ed25519 | xargs cat` is approved as read-only. A Bash permission check gets no
current directory at all (`permission/gate.rs` › `GateRequest`). The task writes the tests of the
scenarios derived from "Inputs the analysis does not see", "Directory changes", the table and its
notes first; then passes the Bash tool's start directory (C001-COMP-012, `ShellState`) with each
Bash permission check, has the adapter record for each subcommand whether it stands in a loop body
or a function body, computes the possible directories over the subcommands in the order of the
command text, adds the options of the third and fourth columns, the implicit operand and the
file-test operands of `test`, `[` and `[[ … ]]` to `read_only_operands` (the last through the
adapter), and marks a subcommand from which `xargs` was stripped.

## §6 Protected paths
A path is protected when (C001-REQ-0742):
- a component is one of the directory names `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`,
  `.devcontainer`, `.claude`, `.oxigent`, `.bashrc.d`; or
- its file name is one of `.mcp.json`, `.claude.json`, `.bashrc`, `.bash_profile`, `.bash_login`,
  `.bash_logout`, `.bash_aliases`, `.profile`, `.zshrc`, `.zshenv`, `.zprofile`, `.zlogin`,
  `.zlogout`, `.inputrc`,
  `.gitconfig`, `.git-credentials`, `.gitmodules`, `.npmrc`, `.yarnrc`, `.yarnrc.yml`,
  `bunfig.toml`, `.pypirc`, `pip.conf`, `pip.ini`, `.condarc`, `.gemrc`, `NuGet.Config`,
  `nuget.config`; or
- it ends with one of `.config/fish/config.fish`, `.config/git/config`,
  `.config/git/credentials`, `.m2/settings.xml`, `.gradle/gradle.properties`.

Names compare under the case rule below, on Windows after the name normalisation of §8 "Text of
the forms" (`.claude.` and `.git::$INDEX_ALLOCATION` name `.claude` and `.git`). The storage
directory (`.oxigent`) is protected wherever it is, so the model cannot write trust or approvals.
Unlike Claude Code, `.claude` has no exceptions (C001-CAP-07 parity notes). `.bash_aliases` and
`.bashrc.d/` are added in the 2026-12-04 revision (defect D-034): the `~/.bashrc` of Debian and Ubuntu sources
`~/.bash_aliases`, and that of Fedora and RHEL every file in `~/.bashrc.d/`, so each is a start-up
file of the Bash tool's shell (C001-IF-012 §9 "Execution"), like `.bashrc` itself (architecture
§6.1, agent configuration).

Code change for C001-T-135 (defect D-034; Q-bashgapsfix-01, answered by P-01 in Round 35
of the 10-spec questions log, "7 defects, split by code area"):
`crates/oxigent-core/src/permission/protected.rs` gains the two names, with a test for each.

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
`archive --remote`, `send-email`. A redirection to `/dev/tcp/…` or `/dev/udp/…` is a network
connection that bash opens itself; it cannot be resolved (§4.6; defect D-032). In a partial clone,
`log -p`, `show`, `diff` and `blame` fetch missing objects from the remote, so no `git`
subcommand run there is read-only (§5 "Repository check", item 5; defect D-035).

## §8 Path normalisation and working directories
- Relative paths resolve against the primary working directory (C001-REQ-0401), or for Bash path
  operands, redirection targets and `tee` operands against the directory the shell is in when the
  subcommand runs: the session's current directory for the Bash tool at the time of the check,
  changed by the directory changes of the command (§5 "Directory changes"; defect D-026). A start
  directory that the Bash tool resets between the check and the start (C001-IF-012 §9,
  start-directory check) is not checked again (RK-6). On Windows, Git Bash drive forms `/c/dir` are
  mapped to `C:\dir` before checks (C001-REQ-0525), for every tool. A Bash path without a drive
  follows the next bullet, and a Bash word that starts with `~` the bullet after it.
- **Git Bash paths without a drive** (Windows only; defect D-021, Q-gitbashmount-01, answered by
  P-01 in Round 31 of the 10-spec questions log; Q-gitbashmap-01, answered by P-01 in Round 32,
  "Session table from the shell"; C001-REQ-0774, C001-REQ-0736, C001-REQ-0738):
  1. **Paths concerned.** A Bash redirection or `tee` target (§4.6) or a Bash path operand (§5),
     which Git Bash itself opens, written as an absolute Git Bash path that is neither a drive
     form (`/c/dir`, `/c`) nor a UNC form (`//host/share/...`): `/tmp/x`, `/usr/bin/env`,
     `/etc/hosts`, `/`; also such a path that a `~` gives under a `HOME` without a drive (next
     bullet). Read on Windows terms, `/tmp/x` names `\tmp\x` on the drive of the
     primary working directory; Git Bash opens the file that its mount table names instead. The
     paths of the Read, Write, Edit, Glob and Grep tools are opened by the runtime, not by Git
     Bash, and are not mapped this way.
  2. **Mapping.** First the `.` and `..` components are resolved textually on the Git Bash path,
     as Git Bash does (`/tmp/../etc/x` is `/etc/x`). A path at or below `/dev` or `/proc` names
     no file on disk: apart from the three device paths of §4.6 that are no file accesses, it
     cannot be resolved. Otherwise the entry of the mount table whose mount point is the longest
     prefix of the path by whole components, compared under the Windows case rule of §6, gives
     the Windows directory, and the remaining components are appended to it. The root entry `/`
     matches every path, so every such path maps. The mapped path is the path as given for the
     two forms of the next bullet, written in the text of "Text of the forms" below.
  3. **Session query.** The session's Git Bash (C001-IF-012 §9 "Shell", located by
     C001-COMP-016) prints the shell's `HOME` and its mount table once per session. It is started
     with the session's environment (C001-IF-001 §11), because Git Bash sets its `HOME` from it;
     without start-up files (`--noprofile --norc`, `BASH_ENV` and `ENV` removed from its
     environment); with an empty standard input; off the console of the runtime process, so that
     neither its Git Bash nor any process this Git Bash starts is attached to that console, under
     the rule that C001-IF-012 §9 "Console on Windows" sets for a Bash command (C001-REQ-0775;
     D-057); and with a fixed script of shell builtins that
     prints `HOME`, then copies `/proc/mounts` to standard output. The script takes no input from the model or the
     command. Standard output holds, in this order:
     - **`HOME` record:** the byte `H`, the value of `HOME` as the shell holds it after its start,
       and a NUL byte, when `HOME` is set; the byte `U` and a NUL byte when it is not. No
       environment value holds a NUL byte (C001-REQ-0526), so the first NUL byte ends the record
       and a value with spaces or line feeds is read whole;
     - **mount table:** one line per mount, holding the Windows path, written with `/`
       (`C:/Program Files/Git`), the mount point, the type, the options and two numbers,
       separated by spaces. Git for Windows writes a space inside the Windows path or the mount
       point as it is (`C:/Program Files/Git / ntfs binary,noacl,auto 1 1`; defect D-038), and
       another build may escape it. Each line is read in three steps (Q-mountparse-01, answered
       by P-01 in Round 39 of the 10-spec questions log, "Split right, refuse ambiguity"):
       - **Fixed fields.** A line with fewer than six space-separated fields is skipped.
         Otherwise its last four fields, the type, the options and the two numbers, none of which
         holds a space, are removed.
       - **Split.** The rest is split at the one space followed by `/` that leaves a drive or UNC
         path on its left, the Windows path, and a text that starts with `/` on its right, the
         mount point. A line that no such split fits is skipped. When more than one split fits
         one line, as in `C:/a /b /c ntfs binary 0 0` (`C:/a` on `/b /c`, or `C:/a /b` on `/c`),
         the whole output counts as not available (item 6).
       - **Escapes.** In both parts, each `\040` (space), `\011` (tab), `\012` (line feed) and
         `\134` (backslash) is replaced by the character it stands for. The parts are decoded
         after the split, so an escaped space never makes a second split fit.

     In the run of C001-T-134 step 1c (D-038), Git for Windows' `/tmp` mount (option `usertemp`)
     named the Windows user's temporary directory although the started shell's `TMP` and `TEMP`
     named another directory. The mapping does not depend on where `/tmp` is mounted: it takes
     every mount as the table gives it. C001-T-134, the task split from
     C001-T-133 (Q-t133split-01), verifies this format on the Windows runner with the pinned Git
     for Windows, as C001-T-052 verified `pwd -W` (C001-IF-012 §9). Its step 1c found that Git
     Bash neither lists `/cygdrive` nor opens `/cygdrive/c/x` as `C:\x` (bash 5.2.26, D-038), so
     `/cygdrive/…` is no drive form and maps through the root entry like any other path (item 2).
  4. **Example.** With Git for Windows installed in `C:\Program Files\Git` and a Windows user `u`
     whose temporary directory is `C:\Users\u\AppData\Local\Temp`, the table holds the line
     `C:/Program Files/Git / ntfs binary,noacl,auto 1 1` and a `/tmp` line with the option
     `usertemp` that names that directory, and maps `/` to `C:/Program Files/Git` and `/tmp` to
     `C:/Users/u/AppData/Local/Temp`. `/tmp/x` then has the lexical form
     `C:/Users/u/AppData/Local/Temp/x`, `/usr/bin/env` the lexical form
     `C:/Program Files/Git/usr/bin/env`, and `/tmp/../etc/x` the lexical form
     `C:/Program Files/Git/etc/x`. A deny rule `Edit(//C:/Users/u/AppData/Local/Temp/**)` denies
     `echo hi > /tmp/x` at step 1 of C001-REQ-0715. The `HOME` record of the same output
     typically holds `/c/Users/u`.
  5. **When.** At the first Bash permission check of the session that needs the file of a path of
     item 1 or of a word whose `~` stands for `HOME` (next bullet); that check waits for the
     output, and the output is kept for the session. A session that never needs either starts no
     extra process, and one run serves both. The run is off the session task (architecture §6,
     "Performance"), in its own process group or Job Object, with a time limit of 10 000 ms; an
     interrupt or cancel of the turn terminates it like a command (C001-REQ-0518) and the output
     is then not kept, so the next such check runs it again. Although the run falls during a turn,
     it is started off the console of the runtime process (item 3; C001-REQ-0775), so it reads no
     key typed there; that rule leaves its Job Object, its assignment and its termination as they
     are for a command (C001-IF-012 §9 "Console on Windows", item 3).
  6. **When the output is not available.** The shell is not found (C001-REQ-0523), it fails to
     start, exits with a non-zero status or passes the time limit, or its output has no `HOME`
     record, no entry for `/` or a mount line that more than one split fits (item 3, D-038): the
     session has neither table nor `HOME` for the rest of the session, and a debug diagnostic
     without a code says so once. Each path of item 1, and each
     word whose `~` stands for `HOME` (next bullet), then cannot be resolved: as a redirection or
     `tee` target it sends the command to the ask outcome like any target that §4.6 cannot
     resolve, with an empty suggestion list (§9 "Excluded Bash calls"), the ask message naming
     the target; as a path operand it counts as outside the working directories (§5). Drive forms
     keep their mapping. Such a target reaches the ask outcome in every mode except
     `bypassPermissions`, where C001-REQ-0706 approves it unless a deny or ask rule matches the
     command or another part of it (§4.6 "In every mode but `bypassPermissions`";
     C001-SPEC-STATES §3; Q-bypassunresolved-01).
  7. **Changes during the session** are not seen: a `mount` call in a command or a start-up file,
     or an edit of the Git installation's `/etc/fstab`, leaves the session's table as it was
     (RK-6: Bash rules are not a security boundary).
  8. **Linux and macOS:** no mapping and no session query: a path without a drive is a native
     path there, and `HOME` comes from the session's environment (next bullet, item 3).

  Code change for C001-T-134 (Q-t133split-01; defect D-021, C001-REQ-0774):
  as built
  (`crates/oxigent-core/src/permission/engine.rs` › `Inner::operand_path`, `native`;
  `permission/path.rs` › `from_git_bash`), only the drive form is mapped, and every other
  absolute Git Bash path is joined to the primary working directory with `Path::join`, which on
  Windows keeps only that directory's drive: `/tmp/x` is checked as `C:/tmp/x`. The change has
  C001-COMP-016 run the session query beside `process/shell.rs` › `SessionShell`, maps the
  paths of item 1 in `operand_path` (Bash operands and targets only, not the `target` of the file
  tools), and adds the tests of the scenarios that the test designer derives from this bullet.
  The mount lines are read as item 3 states, raw spaces and escapes both (defect D-038;
  Q-mountparse-01).
- **`~` in Bash words** (every platform; defect D-022, Q-tildehome-01, answered by P-01 in Round
  32 of the 10-spec questions log, "Defect, fix in T-133 with D-021"; C001-REQ-0773,
  C001-REQ-0736, C001-REQ-0738). The shell replaces a leading `~` by its own `HOME` before it opens the file, so
  the engine checks the file under that `HOME`, not under the runtime's home directory:
  1. **Words concerned.** A Bash path operand (§5), redirection target or `tee` operand (§4.6),
     examined as written in the command, before its quotes are removed (§4.4). The paths of the
     Read, Write, Edit, Glob and Grep tools are opened by the runtime and are not concerned, and
     a `~/p` rule pattern stays anchored at the runtime's home directory ("Anchors of relative
     patterns" below).
  2. **Tilde prefix.**
     - A word that starts with an unquoted `~` followed by an unquoted `/` or by nothing (`~`,
       `~/x`, `~/"my file"`): the `~` stands for the session's `HOME` (item 3). The path is the
       text of `HOME` followed by the rest of the word, quotes removed, as the shell builds it
       (`~/x` under `HOME` `/home/u` is `/home/u/x`). That path then follows every rule for a
       path written that way: on Windows the drive form above, the previous bullet for a path
       without a drive, and the UNC exclusion of §5.
     - A word that starts with an unquoted `~` followed by any other character (`~u/x`, `~+/x`,
       `~-`, `~1`, `~"/x"`) cannot be resolved. The shell gives such a word a user's home
       directory, its current or previous directory, an entry of its directory stack, or leaves
       it as written; the engine looks none of these up.
     - A word that starts with a quoted or escaped `~` (`'~/x'`, `"~/x"`, `\~/x`) is not
       expanded: its `~` is an ordinary character, and the path is relative (first bullet).
     - A word that starts with a shell variable name and `=` (`a=~/x`, `P=/opt:~/x`) and holds an
       unquoted `~` right after that `=` or after an unquoted `:` cannot be resolved: bash, outside
       POSIX mode as the Bash tool runs it, expands such a `~` in a command argument too. The
       rule holds for all three kinds of word of item 1, a redirection target included, where
       bash leaves it as written, so that one rule serves them. A `~` anywhere else in a word is
       an ordinary character (`notes.txt~`).
  3. **`HOME` of the session.**
     - Linux and macOS: the value of `HOME` in the environment that C001-IF-001 §11 gives the
       Bash tool's commands: the host environment unless `empty_base_env(true)`, overlaid by the
       `env` settings key as applied at query start and by the `env` option, without the
       `env_unset` names. It is taken once, when the session starts. No process is started,
       because bash and zsh take `HOME` from that environment as it is.
     - Windows: the `HOME` record of the session query (previous bullet, item 3), the value as the
       session's Git Bash holds it after its start. It can differ from the environment's value:
       Git for Windows sets `HOME` when the environment has none and writes a Windows value in
       Git Bash form (`C:\Users\u` as `/c/Users/u`). The runtime does not derive it from `HOME`,
       `HOMEDRIVE`, `HOMEPATH` or `USERPROFILE` itself.
  4. **Usable `HOME`.** `HOME` is usable when its value is an absolute path: on Linux and macOS a
     value that starts with `/`; on Windows a value that starts with `/` (a Git Bash path) or
     with a drive letter, `:` and `/` or `\`. When `HOME` is unset, empty or anything else (`h`,
     `C:h`), or on Windows when the session has no query output (previous bullet, item 6), each
     word whose `~` stands for `HOME` cannot be resolved. The shell would take an unset `HOME`
     from the user account, give `~/x` as `/x` under an empty one and as a path below its current
     directory under a relative one; the engine imitates none of these.
  5. **A word that cannot be resolved** is treated as a path of item 1 of the previous bullet
     without a table (its item 6): as a redirection or `tee` target it sends the command to the
     ask outcome with an empty suggestion list (§4.6, §9 "Excluded Bash calls"); as a path
     operand it counts as outside the working directories (§5). No such word is checked, or
     approved, as another path.
  6. **Changes are not seen:** a `HOME` that a start-up file sets (the `~/.bashrc` or `~/.zshrc`
     of the prelude, `BASH_ENV`; C001-IF-012 §9 "Execution") or that the command sets before the
     word (`export HOME=/x && cat ~/y`) leaves the session's `HOME` as it was (RK-6).
  7. **Examples.** Linux, primary working directory and shell's current directory `/work/proj`,
     runtime home directory `/home/u`, mode `default`:
     - with the `env` option `HOME` = `/srv/h`, `echo hi > ~/notes/x` is checked as an Edit call
       on `/srv/h/notes/x`: a deny rule `Edit(//srv/h/notes/**)` denies it at step 1 of
       C001-REQ-0715, a deny rule `Edit(~/notes/**)`, anchored at `/home/u`, does not match it,
       and with no rule the request suggests `AddRules { Allow, [Edit(//srv/h/notes/x)] }`;
     - with the `env` option `HOME` = `/work/proj`, `cat ~/a.txt` is read-only (§5): its operand
       is `/work/proj/a.txt`;
     - with `env_unset("HOME")`, or the `env` option setting `HOME` to the empty string or to
       `h`, `echo hi > ~/x` reaches the ask outcome with an empty suggestion list, and
       `cat ~/a.txt` is not read-only;
     - whatever `HOME`, `cat ~u/.ssh/id_ed25519`, `cat ~+/a.txt` and `cat a=~/x` are not
       read-only, and `cat '~/a.txt'` reads, and is checked as, `/work/proj/~/a.txt`.

     Windows, with the session query output of the previous bullet's example: under a `HOME`
     record `/c/Users/u`, `echo hi > ~/x` is checked as an Edit call on `C:/Users/u/x`; under a
     `HOME` record `/home/u`, `~/x` maps through the mount table to
     `C:/Program Files/Git/home/u/x`; under a `U` record, it cannot be resolved.

  Code change for C001-T-134 (Q-t133split-01; defect D-022):
  as built, the engine's home directory is the
  runtime's (`crates/oxigent/src/start.rs` › `engine` passes `std::env::home_dir()`: the host
  `HOME` on Linux and macOS, the user profile directory on Windows), and
  `crates/oxigent-core/src/permission/engine.rs` › `Inner::operand_path` maps `~` and `~/…` to it
  after `permission/bash/model.rs` › `literal` has removed the quotes, so `'~/x'` is mapped as
  well. Every other word that starts with `~` is joined to the working directory as a relative
  path, so `cat ~u/.ssh/id_ed25519` counts as reading `/work/proj/~u/.ssh/id_ed25519` and is
  approved as read-only while the shell reads the key in `u`'s home directory. The change takes
  `HOME` from the environment that `start.rs` › `tool_env` builds on Linux and macOS and from
  the session query of C001-COMP-016 on Windows, decides item 2 on the word as written
  (`permission/bash/redirect.rs` › `file_accesses`, `permission/bash/readonly.rs` ›
  `read_only_operands`), applies the UNC exclusion of §5 to the path a `~` gives, and adds the
  tests of the scenarios that the test designer derives from this bullet.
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
    alone, and Windows compares them without regard to case (§6);
  - **name normalisation** (C001-REQ-0738, C001-REQ-0742; defect D-033): each component other than the drive
    is written as Windows opens it. A stream suffix, from the first `:` of the component on, is
    removed (`a.txt:s` and `.git::$INDEX_ALLOCATION` name `a.txt` and `.git`); then trailing
    dots and spaces are removed from the last component, and one trailing dot from every other
    component (`.claude./settings.json` names `.claude/settings.json`, `.mcp.json ` names
    `.mcp.json`). This applies to the components that the resolved form appends to the deepest
    existing ancestor too. A component made only of dots and spaces beyond `.` and `..` is kept as
    written.

  Code change for C001-T-135 (defect D-033; Q-bashgapsfix-01, answered by P-01 in Round
  35 of the 10-spec questions log, "7 defects, split by code area"): as built,
  `crates/oxigent-core/src/permission/path.rs` › `lexical` and `resolved` keep each component as
  given, and `permission/protected.rs` › `is_protected_text` compares the names as written. While
  `.claude` does not exist, a Write of `C:\work\proj\.claude.\settings.json` in mode `acceptEdits`
  is no write to a protected path for the engine, and Windows creates `.claude\settings.json`; a
  deny rule `Edit(//C:/work/proj/secret.txt)` misses a write to `secret.txt:x`. The change applies
  the normalisation to both forms on Windows, with a test for each form of name.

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
  the runtime's home directory (`std::env::home_dir`), whatever the shell's `HOME` ("`~` in Bash
  words" above). Each form of the target path matches such a pattern when it matches it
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
requirement excludes. The first three kinds are calls that no update of this section would
approve:

- a call whose decision reason (C001-IF-001 §8) is `AskRule` or `ProtectedPath`, that is a call
  that an ask rule or a protected path sent to the ask outcome (C001-REQ-0741, C001-REQ-0772); it
  carries no suggestion ("Ask rules and protected paths" below);
- a Bash command that cannot be parsed (§4.1, C001-REQ-0729) or has no subcommand (§4.2; a
  command of redirections only among them, §4.4 "Empty matching text");
- a Bash command with a redirection or `tee` target that §4.6 cannot resolve, or whose own check
  (§4.6, C001-REQ-0736) an ask rule or a protected path sent to the ask outcome, whatever the
  decision reason of the request names;
- a call for which a rule of its update cannot be written in the text form of §2: the rule's text
  does not parse back, under §2, to the same rule, for example because a path or a Bash matching
  text that the rule would name holds a `(` or `)` that does not balance. Such an update could
  approve the call in the session, but the CLI app saves suggestions as rule text, which could
  not be read back ("Rules that cannot be written" below).

What the excluded Bash calls carry is stated in "Excluded Bash calls" below. The other Bash calls
are not excluded: a call that asks because of a redirection or `tee` target gets the rule of that
target (defect D-012), and a subcommand that keeps its leading assignments (§4.3) gets the exact
rule of its whole matching text (defect D-013) ("Bash suggestions" below).

Each suggestion is the narrowest rule that approves the call: an `AddRules` update with behavior
allow that names the call's own target (C001-REQ-0768 for Read, Glob and Grep).

| Call | Suggestion |
|---|---|
| Bash | One `AddRules { Allow, [Bash(<matching text>), …, <target rules>] }` update: a `Bash` rule for each subcommand not yet approved, then the Read or Edit rules of each redirection or `tee` target whose own check reached the ask outcome ("Bash suggestions" below) |
| Write, Edit | `AddRules { Allow, [Edit(/<path relative to the primary working directory>)] }`, or `[Edit(//<absolute path>)]` outside it |
| Read | `AddRules { Allow, [Read(/<path relative to the primary working directory>)] }` for a file below that directory, or `[Read(//<absolute path of the file>)]` otherwise |
| Glob, Grep | `AddRules { Allow, [Read(/<search path relative to the primary working directory>)] }` for a search path below that directory, or `[Read(//<absolute search path>)]` otherwise, the primary working directory itself included (Read rules match the search path, §3, C001-REQ-0746); for a search directory the rule also approves Reads of every path below it (§3, "Directory patterns") |
| WebFetch | `AddRules { Allow, [WebFetch(domain:<host>)] }` |
| WebSearch, custom tools | `AddRules { Allow, [<tool name>] }` |

- **Bash suggestions** (defects D-012, D-013; C001-REQ-0732, C001-REQ-0736, C001-REQ-0749). The
  update is built from the decision of the same call (§4.2 to §4.6), not from a second analysis,
  so suggestion and decision cannot disagree. It takes from that decision the subcommands that
  neither an allow rule nor the read-only set approved (steps 4 and 5 of C001-REQ-0715) and the
  file accesses of §4.6, each with the outcome, the decision reason and the two path forms (§8) of
  its own check. It holds, each rule text once and in this order:
  1. `Bash(<matching text>)` for each such subcommand, in the order found; the matching text is
     the one for allow rules (§4.3, §4.4), without redirections. For a subcommand that keeps its
     leading assignments (§4.3) it is the whole text, assignments and wrappers included, and the
     rule matches that subcommand exactly (Q-bashassignrule-01, answered by P-01 in Round 30 of
     the 10-spec questions log): `FOO=bar make` gets `Bash(FOO=bar make)`, which approves
     `FOO=bar make` and no other command. An evaluating construct and an evaluating subcommand
     (§4.2) are such subcommands: each gets `Bash(<its matching text>)`, which approves it by
     equality only (defect D-027; Q-evalallow-01, answered by P-01 in Round 34 of the 10-spec
     questions log; Q-evalwords-01, answered in Round 35);
  2. for each file access whose own check reached the ask outcome, in the order found (per
     subcommand, its redirections, then its `tee` operands), the rule that the table above gives
     for the call it was checked as: the Read row's rule for a read (`<`), the Write, Edit row's
     rule for a write (`>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>`, `[N]>&WORD` other than a
     duplication (§4.6; defect D-037), a `tee` operand), and for `<>` the rule of each of its two
     checks that reached the ask outcome. A redirection of a compound command, of a function body
     or of a simple command of redirections only (§4.4 "Empty matching text") is a file access of
     the command like any other and gets its rule in the same way. Paths follow "Paths in
     suggested rules" and "Both forms" below. A relative target checked against several possible
     directories (§5 "Directory changes") is several file accesses, one per possible directory,
     in the order of those directories, and each gets its rule.

  A file access that its own check approved gets no rule, for example a read inside the working
  directories (C001-REQ-0740) or a write there in mode `acceptEdits` (C001-REQ-0704). The target
  rule is a `Read(...)` or `Edit(...)` rule because §4.6 checks the target as a Read or Edit call;
  a `Write(...)` rule with a specifier never matches (§3, C001-REQ-0723). Like the rules of the
  Read and Write, Edit rows, it names the file, not its directory, so accepting it approves writes
  to no other file.

  Examples, with the primary working directory `/work/proj`, mode `default` and no permission
  rule, on Linux, where `/tmp` and `/data` lie outside the working directories and are not
  symbolic links. Each update, once applied (§10), approves the same call when it is requested
  again:
  - `make > /tmp/x` gets `AddRules { Allow, [Bash(make), Edit(//tmp/x)] }`. At step 4 `make`
    matches `Bash(make)`, and the write to `/tmp/x`, checked as an Edit call, matches
    `Edit(//tmp/x)` in both forms (§8); the strictest outcome of §4.6 is approve. `make >&/tmp/x`
    gets the same update: `>&/tmp/x` writes the file `/tmp/x` (§4.6, defect D-037).
  - `echo hi > /tmp/x` gets `AddRules { Allow, [Edit(//tmp/x)] }`. `echo hi` is read-only (§5,
    step 5), so no `Bash` rule is needed; the write is approved as above.
  - `cargo build | tee /tmp/build.log` gets `AddRules { Allow, [Bash(cargo build), Bash(tee
    /tmp/build.log), Edit(//tmp/build.log)] }`. Each subcommand matches its own rule at step 4,
    and the `tee` operand, checked as an Edit call, matches the Edit rule.
  - `cat < /data/in.txt` gets `AddRules { Allow, [Read(//data/in.txt)] }`. `cat` without
    operands is read-only; the read of `/data/in.txt`, checked as a Read call, matches the Read
    rule at step 4.
  - `FOO=bar make && cargo build` gets `AddRules { Allow, [Bash(FOO=bar make), Bash(cargo
    build)] }`. `FOO=bar make` keeps its assignment (§4.3) and matches `Bash(FOO=bar make)`
    exactly at step 4; `cargo build` matches `Bash(cargo build)`.
  - `FOO=bar make > /tmp/x` gets `AddRules { Allow, [Bash(FOO=bar make), Edit(//tmp/x)] }`: the
    redirection is not part of the matching text (§4.4).
  - `make > $OUT` and `make > .git/config` get an empty list ("Excluded Bash calls" below), as
    does `make > '/tmp/a(b'` ("Rules that cannot be written" below).
  - `[[ 'a[$(id)]' -eq 0 ]] && ls` gets `AddRules { Allow, [Bash([[ 'a[$(id)]' -eq 0 ]])] }`:
    `ls` is read-only, and the evaluating construct matches its rule by equality at step 4
    (defect D-027). `(( n > 1 )) || make` gets
    `AddRules { Allow, [Bash((( n > 1 ))), Bash(make)] }`.
  - `cd src && make > out.txt` gets `AddRules { Allow, [Bash(make), Edit(/out.txt),
    Edit(/src/out.txt)] }`: `cd src` is read-only, and `out.txt` is checked against both
    possible directories (§5 "Directory changes"; defect D-026). `cd - && make > out.txt` gets
    an empty list: its target cannot be resolved.
  - `echo a.txt | xargs cat` gets `AddRules { Allow, [Bash(cat)] }`: `cat` run by `xargs` is not
    read-only (§4.3 item 2), and `Bash(cat)` approves it at step 4.

  On macOS, where `/tmp` resolves to `/private/tmp`, each `Edit(//tmp/…)` rule above is followed
  by `Edit(//private/tmp/…)` ("Both forms"). On Windows, with the primary working directory
  `C:\work\proj`, the targets written in the Git Bash drive form (`make > /c/tmp/x`, §8) and
  `C:\tmp` no symbolic link or junction, each target rule is `Edit(//C:/tmp/…)`, one per path
  because its two forms differ at most in letter case, and a `tee` subcommand's rule keeps its
  operand as written (`Bash(tee /c/tmp/build.log)`). A target written without a drive is the
  file that the session's mount table names (§8 "Git Bash paths without a drive",
  Q-gitbashmap-01): with the table of the example there, `make > /tmp/x` gets
  `AddRules { Allow, [Bash(make), Edit(//C:/Users/u/AppData/Local/Temp/x)] }`, and when the
  temporary directory is written with a short (8.3) name, such as `C:\Users\RUNNER~1\...`, the
  rule of its resolved form follows ("Both forms"). On every platform, a target written with `~`
  is the file under the shell session's `HOME` (§8 "`~` in Bash words", Q-tildehome-01): under
  `HOME` `/home/u` on Linux, `make > ~/out.txt` gets
  `AddRules { Allow, [Bash(make), Edit(//home/u/out.txt)] }`, and on Windows under the `HOME`
  record `/c/Users/u`, `AddRules { Allow, [Bash(make), Edit(//C:/Users/u/out.txt)] }`.

  Code change for C001-T-133 (defect D-012; Q-redirfix-01): as built,
  `crates/oxigent-core/src/permission/engine.rs` › `Inner::suggestions` analyses the command a
  second time and names only the subcommands that no allow rule or read-only approval covers, with
  no rule for a target: `make > /tmp/x` gets `[Bash(make)]` and `echo hi > /tmp/x` an empty list,
  neither of which approves the call. The change builds the update from the decision of the same
  call, items 1 and 2 above, with a test for each example. The example `make > /tmp/x`, whose
  `Bash` rule depends on the matching text without redirections of D-019, passes once C001-T-134
  has built that text (§11 "Order of the tasks").
- **Paths in suggested rules** are the lexical form of §8, in the text of §8 "Text of the forms"
  (`/` as separator; on Windows an upper-case drive letter and no `\\?\` prefix), of the path the
  decision checked: the call's target or search path, or the path of a Bash redirection or `tee`
  target as §4.6 and §8 resolve it. `/<path relative to the primary working directory>` is `/`
  followed by the path's text below that directory; it is used when the path's text starts with the text of that directory's lexical
  form followed by `/`, compared exactly, so on Windows a path written in another letter case
  than the directory gets the `//` form, which approves the same call (§8 "Absolute patterns",
  compared under the case rule of §6). `//<absolute path>` is `//` followed by the path's text
  without its first `/`, the inverse of §8 "Absolute patterns": `Read(//home/u/.ssh/known_hosts)`,
  on Windows `Read(//C:/Users/u/notes.txt)`. The pattern characters `*`, `?`, `[`, `]`, `{`, `}`
  and `\` in the path are escaped with `\`, so the rule names that path only: the matcher reads
  `{a,b}` as alternatives, as it does in base directories (`permission/pattern.rs` › `escape`).
  Parentheses are not pattern characters and are not escaped ("Rules that cannot be written").

  Code change for C001-T-133 (defect D-020, C001-REQ-0749; Q-braceescape-01, answered by P-01 in
  Round 31 of the 10-spec questions log, "Log a defect, fix in T-133"): as built,
  `crates/oxigent-core/src/permission/suggest.rs` › `escape_pattern` does not escape `{` and `}`,
  so a suggested rule for `/data/a{b}.txt` matches `/data/ab.txt` instead and does not approve
  the call. The task adds both characters to `escape_pattern`, with a test that the suggestion
  for a Read of `/data/a{b}.txt` outside the working directories approves the same call once
  applied (§10).
- **Both forms** (Q-suggestforms-01, answered by P-01 in Round 18 of the 10-spec questions log;
  defect D-008; critic CR-47, CR-53). §8 approves a Read, Edit, Write, Glob or Grep call, and a
  Bash redirection or `tee` target checked as a Read or Edit call (§4.6), only when both forms of
  its path match an allow rule. The suggested update therefore holds, for each such path, the
  rule of the table above for the lexical form and, where it differs from that rule, the rule the
  same table gives for the resolved form (a symbolic link, macOS `/var` and `/private/var`, a
  Windows 8.3 short name), the two rules of one path next to each other, the lexical form's
  first. For the resolved form, a path relative to the primary working directory is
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

  A Bash call has one decision reason for several parts, its subcommands and its file accesses
  (§4.6), and that reason can name a part other than a target that an ask rule or a protected
  path sent to the ask outcome. Such a target leaves the list empty as well ("Excluded Bash
  calls" below).

  The protected-path check restricts writes only: Write and Edit calls and Bash output
  redirections (C001-REQ-0741). A Read, Glob or Grep call on a path with a protected name (§6)
  never gets the decision reason `ProtectedPath`, so the name alone removes no suggestion.
  Example: with the primary working directory `/work/proj`, the mode `default` and no permission
  rule set, a Read of `/home/u/.bashrc`, whose two forms are equal, reaches the callback with the
  decision reason `OutsideWorkingDirectories` and the suggestion
  `AddRules { Allow, [Read(//home/u/.bashrc)] }`.

  Code change for C001-T-130 (done; no defect, Q-askrulesuggest-01): as built (`crates/oxigent-core/src/permission/engine.rs` ›
  `Inner::suggestions`), the early return without suggestions covers `ProtectedPath` only, and
  an `AskRule` call gets the update of the table above. The change adds `AskRule` to that early
  return (one match arm, and the function's doc comment), with a test that a call sent by an ask
  rule carries an empty `suggestions` list.
- **Excluded Bash calls** (critic CR-52). The Bash calls that C001-REQ-0749 excludes carry an empty
  `suggestions` list:
  - a command that cannot be parsed (§4.1), or that has no subcommand (§4.2), such as `> out.txt`
    alone (§4.4 "Empty matching text") (as built,
    `crates/oxigent-core/src/permission/engine.rs` › `Inner::suggestions`);
  - a command with a redirection or `tee` target that §4.6 cannot resolve, such as `make > $OUT`,
    `make >&"$LOG"`, `make > ~u/x` (§8 "`~` in Bash words"), `echo x > /dev/tcp/h/80`, zsh's
    `echo x >! f`, a `tee` run by `xargs`, or a relative target after a directory change whose
    target cannot be resolved (§5 "Directory changes") (the target reaches the ask outcome
    whatever the rules, in every mode but `bypassPermissions`, §4.6 "In every mode but
    `bypassPermissions`"), or whose own check an ask
    rule or a protected path sent to the ask outcome, such as `make > .git/config` (§6,
    C001-REQ-0741), whatever the other parts of the command and whatever the decision reason of
    the request names ("Ask rules and protected paths" above);
  - a command one of whose rules cannot be written ("Rules that cannot be written" below).

  The empty lists are correct: no update of this section would approve the first two kinds of
  call, and the CLI app then withholds "allow always" (C001-TS-1235).

  A subcommand with a leading assignment is no longer excluded (defect D-013; Q-bashassignrule-01,
  answered by P-01 in Round 30 of the 10-spec questions log, replacing the as-built list recorded
  after Q-bashassignsuggest-01 in Round 24): it gets the exact rule of item 1 of "Bash
  suggestions" above. Code change for C001-T-133 (defect D-013): as built
  (`crates/oxigent-core/src/permission/bash/model.rs` › `SubCommand::stripped`,
  `SubCommand::matching_text`; `bash/matcher.rs` › `approved_by_rules`), such a subcommand has no
  matching text for allow rules, so no allow rule matches it and the suggestion names no rule for
  it: `FOO=bar make` carries an empty list and `FOO=bar make && cargo build` carries
  `[Bash(cargo build)]`, which does not approve the call. The change gives it its whole matching
  text for allow rules (§4.3, §4.4), built from its assignments and words, each as written and
  separated by one space, so that no redirection and no run of white space is part of it,
  compared with an allow rule's specifier by equality alone and never matched by a bare `Bash`
  rule, keeps it out of the read-only set, and leaves deny and ask matching unchanged.
- **Rules that cannot be written** (Q-parenpath-01, answered by P-01 in Round 30 of the 10-spec
  questions log, and Q-parenpath-02, answered in Round 31, "Drop it, check in T-133"; widened for
  critic CR-82). The text form of a rule is `Tool(specifier)`, or `Tool` alone. A rule of the
  update **cannot be written** when its text form does not parse back, under §2, to the same rule:
  same tool name, same specifier. That is the case for a specifier whose `(` and `)` do not
  balance (§2 has no escape for them): `Read(//data/a(b.txt)` and `Bash(make ")")` do not parse;
  and for an empty specifier, `Bash()`, which §2 rejects and which no rule of this section can
  have, since a subcommand never has the empty text for allow rules (§4.4 "Empty matching
  text"). Any other rule whose text fails that test is treated the same way. When a rule of the
  update cannot be written, the whole update is dropped and the request carries an empty
  `suggestions` list, whatever the other rules of the update and whatever the tool. This holds
  for the path of a Read, Write, Edit, Glob or Grep call and of a Bash redirection or `tee`
  target, in either of its forms ("Both forms" above), and for the matching text of a Bash
  subcommand. Examples: a Read of `/data/a(b.txt`
  outside the working directories, `make > '/tmp/a(b'` and `make ")"` carry an empty list; the
  CLI app then withholds "allow always" (C001-TS-1235). Balanced parentheses are written as they
  are: a Read of `/data/a(1).txt` outside the working directories gets
  `AddRules { Allow, [Read(//data/a(1).txt)] }`.

  Code change for C001-T-133 (no defect; Q-parenpath-02, answered by P-01 in Round 31 of the
  10-spec questions log, correcting the premise of Q-parenpath-01): as built
  (`crates/oxigent-core/src/permission/suggest.rs` › `add_rules`), the update is not dropped:
  `oxigent_protocol::PermissionRule::new` checks the tool name and an empty specifier, not the
  parentheses, so the request carries the rule. Applied in the session, that rule approves the
  call; saved as text by the CLI app's "allow always" (C001-REQ-1216), it is skipped with a
  warning at every later load of the file (C001-REQ-0817), so the call is asked again from the
  next turn. The change makes `add_rules` return no update when a rule's text form does not parse
  back to the same rule under §2, with a test for each example above.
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

## §11 Open defects of this interface and their tasks
Each open defect of the Bash analysis and the suggestions (`change.md`), the sections whose code
notes describe its change, and the task that makes it. Who assigned each task:

- **P-01:** C001-T-133 keeps D-012, D-013, D-020 and the parenthesis drop, and C001-T-134 is split
  from it for D-019, D-021, D-022 and D-023 (Q-t133split-01, Round 33); D-024 and D-025 go with
  D-023 (Q-analysisgaps-01, Round 34); D-026 goes to a new task, C001-T-135 (Q-readonlypaths-01,
  Round 34); D-028 to D-034 are split by code area (Q-bashgapsfix-01, Round 35); D-037 goes to
  C001-T-134 (Q-dupredirect-01, Round 37).
- **The architect**, confirmed by the planner (`20-plan/handoff.md`): D-027 to C001-T-134, with
  the D-023 constructs it replaces; D-035 to C001-T-135, with the start directories of D-026;
  D-036 to C001-T-134, with the wrappers and texts of D-019. P-01's answers to Q-evalallow-01,
  Q-gitconfig-01 and Q-denyrewrite-01 name no task. Critic CR-77 needs no task: P-01 kept the
  built behaviour in `bypassPermissions` (Q-bypassunresolved-01, Round 38; §4.6 "In every mode
  but `bypassPermissions`").
- **No new assignment:** D-038, D-039 and D-040, which C001-T-134 raised against sections it
  changes, stay with it; P-01's answers in Round 39 (Q-mountparse-01, Q-casenesting-01) name no
  task, and D-039 changes wording only.

The fixes for the critic findings CR-79 to CR-84 and CR-86 belong to the defect whose sections
they change and go to its task. Both C001-T-134 and C001-T-135 come before C001-M-06 and write
their tests first. The Requirement column names the requirement that states the behaviour the
defect breaks, which can differ from the `ref` of the defect in `change.md`: D-021 and D-022 name
C001-REQ-0774 and C001-REQ-0773, the requirements split from C001-REQ-0738 for them (critic CR-96).

| Defect | Requirement | Sections | Task |
|---|---|---|---|
| D-012 | C001-REQ-0749 | §9 "Bash suggestions" | C001-T-133 |
| D-013 | C001-REQ-0749 | §4.3 item 1, §9 "Excluded Bash calls" | C001-T-133 |
| D-019 | C001-REQ-0728 | §4.4 "Redirections are not part of the matching text", "Empty matching text" (redirections only, CR-82), §3 "Bash rules that name a redirection" (CR-83) | C001-T-134 |
| D-020 | C001-REQ-0749 | §9 "Paths in suggested rules" | C001-T-133 |
| D-021 | C001-REQ-0774 | §8 "Git Bash paths without a drive" | C001-T-134 |
| D-022 | C001-REQ-0773 | §8 "`~` in Bash words" | C001-T-134 |
| D-023 | C001-REQ-0733 | §5 "Words the shell evaluates" | C001-T-134 |
| D-024 | C001-REQ-0728 | §4.2 (substitutions inside expansions, arithmetic `for` headers, `case` patterns) | C001-T-134 |
| D-025 | C001-REQ-0734 | §5 "Literal words" | C001-T-134 |
| D-026 | C001-REQ-0740 | §4.3 item 2 "`xargs`", §5 table (third and fourth columns), "Implicit operand", "File tests of `[[ … ]]`", "Inputs the analysis does not see", "Directory changes", §8 first bullet | C001-T-135 |
| D-027 | C001-REQ-0727 | §4.2 "Evaluating constructs", "Evaluating subcommands" (Q-evalwords-01; item 3 limited to builtins that take a name, Q-subscripttest-01, CR-79), §4.4 "Matching text of an evaluating construct", §5 items 3 and 4, §9 "Bash suggestions" item 1 | C001-T-134 |
| D-028 | C001-REQ-0736 | §4.6 "Redirections of compound commands and functions" | C001-T-134 |
| D-029 | C001-REQ-0734 | §4.3 "Spellings of wrapper options", §5 "Spellings of options", fourth column of the §5 table, `rg --files` operands | C001-T-135 |
| D-030 | C001-REQ-0728 | §2 (bare rules), §4.4 "Empty matching text" | C001-T-134 |
| D-031 | C001-REQ-0729 | §4.1 "Nesting bound" (counted over the whole analysis, CR-80; exact kinds, CR-81) | C001-T-134 |
| D-032 | C001-REQ-0736 | §4.6 "Targets the shell does not open as files", §7 | C001-T-134 |
| D-033 | C001-REQ-0738 | §8 "Text of the forms" (name normalisation), §6 | C001-T-135 |
| D-034 | C001-REQ-0742 | §6 | C001-T-135 |
| D-035 | C001-REQ-0735 | §5 "Repository check" (items 3 and 5: `HEAD` in a `.git` directory, CR-84; includes, CR-86), §7 | C001-T-135 |
| D-036 | C001-REQ-0730 | §4.3 item 2, §4.4 "Texts for deny and ask rules" | C001-T-134 |
| D-037 | C001-REQ-0736 | §4.6 "`>&WORD` and duplications", §9 "Bash suggestions" item 2 | C001-T-134, test first |
| D-038 | C001-REQ-0774 | §8 "Git Bash paths without a drive" items 3, 4 and 6 (mount lines read from the right, Q-mountparse-01; `/tmp` from `usertemp`; no `/cygdrive` drive form) | C001-T-134 |
| D-039 | C001-REQ-0727 | §4.2 "Evaluating subcommands" item 3 (a builtin may evaluate the subscript; wording only, no rule change) | C001-T-134 |
| D-040 | C001-REQ-0729 | §4.1 "Nesting bound" (a `case` counts 8 levels, Q-casenesting-01; exact kinds) | C001-T-134 |
| none (parenthesis drop) | C001-REQ-0749 | §9 "Rules that cannot be written" (any rule whose text does not parse back to itself, CR-82) | C001-T-133 |

**Shared code** (for the order of the tasks; paths below `crates/oxigent-core/src/`):

- `permission/bash/model.rs` › `SubCommand::matching_text`: D-013 (C001-T-133) adds the whole text
  of a subcommand that keeps its leading assignments, built from its words; D-019 (C001-T-134)
  builds every other text from the words and leaves a simple command of redirections only out
  for allow rules, keeping D-013's text; D-036 (C001-T-134) adds the unquoted text beside it.
- `permission/bash/model.rs` › `wrapper_len`: D-026 and D-029 (C001-T-135), D-036 (C001-T-134).
- `permission/bash/matcher.rs` › `approved_by_rules`: D-013 (C001-T-133) matches a subcommand that
  keeps its assignments by equality; D-027 (C001-T-134) matches evaluating constructs and
  subcommands by the same equality, one mechanism for both. `restriction_matches`: D-030 and
  D-036 (both C001-T-134).
- `permission/bash/readonly.rs` › `read_only_operands`: D-023 (C001-T-134), D-026 and D-029
  (C001-T-135).
- `permission/bash/redirect.rs` › `file_accesses`, `access_of`: D-022, D-028, D-032 and D-037
  (C001-T-134), D-026 (`tee` run by `xargs`, relative targets; C001-T-135).
- `permission/engine.rs` › `Inner::operand_path`: D-021, D-022 (C001-T-134) and D-026
  (C001-T-135). `Inner::suggestions`: D-012 (C001-T-133) and D-027 (C001-T-134).
- `permission/rules.rs` › `never_matches`: D-019 (C001-T-134, CR-83).
- The adapter (`permission/bash/adapter.rs`, C001-ADR-002) changes in C001-T-134 only, except the
  loop and function-body marks of D-026 and the file-test operands of `[[ … ]]`, which C001-T-135
  adds.

**Order of the tasks.** C001-T-133, then C001-T-134, then C001-T-135, which starts from the commit
of C001-T-134 (`20-plan/handoff.md`). Two scenario dependencies cross the first two tasks:

- C001-T-133's scenarios need matching texts without redirections or runs of white space. For a
  subcommand that keeps its assignments, C001-T-133 builds that text itself, because D-013 creates
  it and §4.3 and §4.4 define it from the words (C001-TS-07509 row 2). For every other subcommand
  the text is D-019's change: C001-T-133 builds its suggestion from the decision, so the `Bash`
  rule follows whichever text the matcher uses. The following rows therefore run in C001-T-134,
  where every part exists (C001-TC-112, `20-plan/60-test-plan.md`):
  - rows 1, 6 and 7 of each Examples table of C001-TS-07511, in which a command that gets a `Bash`
    rule carries a redirection (`make > /tmp/x`, `FOO=bar make > /tmp/x`, `make >&/tmp/x`;
    `/c/tmp/x` on Windows), row 7 also needing the `>&WORD` write of D-037. Row 6 runs there
    although C001-T-133 builds its text, so that one test case holds every such row;
  - rows 4 and 5 of the every-platform table of C001-TS-07512: `make >&"$LOG"` (D-037) and
    `> out.txt` (the redirections-only rule of §4.4, critic CR-82).
- C001-T-134's scenarios for D-021, D-022 and D-037 expect the target rules of D-012, which
  C001-T-133 builds; reversing the order would only move the problem.

Recommended over the two other ways: having C001-T-133 build every text without redirections
would move the code of D-019 out of C001-T-134, against P-01's split (Q-t133split-01), and
changing the order does not remove the dependency.
