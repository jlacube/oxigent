---
capability: bash-tool
inventory_only: false
updated: 2026-12-09
---
# CAP-bash-tool — Living specification

## Requirements

### C001-REQ-0501 — Run a command and return its output and exit code
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a Bash call, THE Bash tool SHALL run the call's `command` in a new non-interactive shell process and return the command's standard output, standard error and exit code in the tool result.
- **Rationale:** RC-16 (one process per command, non-interactive shell); F-13 `BashInput`.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0501.1

#### C001-AC-0501.1 — An allowed command runs in a new shell process and returns stdout, stderr and the exit code
```gherkin
Scenario: C001-TS-0501 — Run a command that succeeds
  When the model calls Bash with command "printf hello"
  Then the tool result holds the standard output "hello" and the exit code 0
  And the tool result is not an error result
```

```gherkin
Scenario: C001-TS-0502 — Return standard output and standard error together
  When the model calls Bash with command "echo out; echo err 1>&2"
  Then the tool result holds the standard output "out", the standard error "err" and the exit code 0
```

```gherkin
Scenario: C001-TS-0503 — Each command runs in its own shell process
  When the model calls Bash with command "echo $$" in two consecutive turns
  Then the two tool results hold two different process IDs
```

```gherkin
Scenario: C001-TS-0504 — A command the permission engine does not allow does not run
  Given the query options hold no Bash rule, the permission mode is default and no permission callback is registered
  When the model calls Bash with command "touch made.txt"
  Then the tool result is an error result that reports a permission denial
  And no file "W/made.txt" exists
```

### C001-REQ-0502 — Give commands an empty standard input
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE Bash tool SHALL connect the standard input of each command to an empty input that reports end-of-file on the first read.
- **Rationale:** RC-16 (non-interactive shell); a command that waits for keyboard input ends instead of blocking the turn until the timeout.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0502.1

#### C001-AC-0502.1 — Standard input is empty and reports end-of-file
```gherkin
Scenario Outline: C001-TS-0505 — A command that reads standard input does not wait
  When the model calls Bash with command "<command>" and timeout 10000
  Then the tool result arrives within 3 seconds of the call
  And the tool result holds the standard output "<output>"

  Examples:
    | command                                 | output        |
    | read line; echo "rc=$? got=[$line]"     | rc=1 got=[]   |
    | cat; echo done                          | done          |
```

### C001-REQ-0503 — Apply the default timeout
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Bash call gives no `timeout`, THE Bash tool SHALL apply a timeout of 120 000 ms to the command.
- **Rationale:** RC-16 (default 2 minutes).
- **Parity:** Claude Code's `BASH_DEFAULT_TIMEOUT_MS` environment override is not read in CHG-001.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0503.1

#### C001-AC-0503.1 — No timeout in the call means 120 000 ms
```gherkin
@slow
Scenario: C001-TS-0506 — Default timeout
  When the model calls Bash with command "sleep 125" and no timeout
  Then the tool result is an error result that states the timeout 120000 ms
  And the tool result arrives between 120 and 124 seconds after the call
```

### C001-REQ-0504 — Apply the requested timeout up to the maximum
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Bash call gives a `timeout` in milliseconds, THE Bash tool SHALL apply the smaller of that value and 600 000 ms to the command.
- **Rationale:** RC-16 (the model passes `timeout`; maximum 10 minutes).
- **Parity:** Claude Code's `BASH_MAX_TIMEOUT_MS` environment override is not read in CHG-001. RC-16 does not state how Claude Code treats a value above the maximum; the opt-in differential oracle (C001-DEC-003) checks it.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0504.1

#### C001-AC-0504.1 — A requested timeout applies, capped at 600 000 ms
```gherkin
Scenario Outline: C001-TS-0507 — Requested timeouts below the maximum
  When the model calls Bash with command "<command>" and timeout <timeout>
  Then <outcome>

  Examples:
    | command            | timeout | outcome                                                                                  |
    | sleep 5            | 1000    | the tool result is an error result that states 1000 ms and arrives within 4 seconds      |
    | sleep 1; echo ok   | 5000    | the tool result holds the standard output "ok" and is not an error result                |
```

```gherkin
@slow
Scenario: C001-TS-0508 — A timeout above the maximum is capped
  When the model calls Bash with command "sleep 610; echo late" and timeout 900000
  Then the tool result is an error result that states the timeout 600000 ms
  And the tool result arrives between 600 and 604 seconds after the call
  And the tool result does not contain "late"
```

```gherkin
@oracle @slow
Scenario: C001-TS-0509 — Compare the handling of a timeout above the maximum with Claude Code
  When the runtime and Claude Code 2.1.332 each run the Bash call "sleep 610; echo late" with timeout 900000
  Then the parity notes record both results and the time each took
```

### C001-REQ-0505 — End a timed-out command with an error result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the timeout of a running command elapses, THE Bash tool SHALL return an error result that states the timeout in milliseconds and contains the output the command produced before it was terminated.
- **Rationale:** RC-16 (timeouts); background shells are later (RC-17), so this slice ends the command; the process tree is terminated per C001-REQ-0518.
- **Parity:** Claude Code 2.1.332 moves a timed-out foreground command to the background instead of killing it, unless the command starts with `sleep` (RC-16). CHG-001 terminates it. Moving it to the background is additive once background shells (RC-17) are delivered (constitution Principle 6).
- **Stories:** C001-US-0501, C001-US-0504
- **Priority:** Must
- **Acceptance:** C001-AC-0505.1

#### C001-AC-0505.1 — A timed-out command gives an error result with the timeout and the output so far
```gherkin
Scenario: C001-TS-0510 — Timeout after partial output
  When the model calls Bash with command "echo started; sleep 30" and timeout 2000
  Then the tool result is an error result that states the timeout 2000 ms
  And the tool result contains "started"
  And no process of the command's process tree exists when the tool result arrives
```

### C001-REQ-0506 — Mark a failing command as an error
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a command exits with a non-zero exit code, THEN THE Bash tool SHALL mark the tool result as an error, except when the exit code is 1 and the first command word of the command, after leading variable assignments and wrapper commands are removed per C001-IF-011 §4.3 and a leading `env` without options is removed together with its `NAME=value` assignments, is `grep`, `rg`, `egrep`, `fgrep`, `find`, `diff`, `test` or `[`, or is `git` followed by the argument `diff` or `grep`.
- **Rationale:** RC-16 (exit code 1 counts as a valid result only for the listed commands). "Starts with" is decided on the first subcommand (C001-IF-011 §4.2) as C001-IF-012 §9 states, so `cat f | grep x` is decided on `cat` and `timeout 5 grep x f` on `grep`. Error kind `command_failed` (ERR-TOOL-019). The `env` removal: Q-envexit-01 (10-spec questions-log Round 18, defect D-010), so `env FOO=1 diff a b` is decided on `diff`, while `env -i diff a b` keeps `env` as its command word. It applies to this exit-code rule only; the permission analysis keeps `env` as the command name (C001-IF-011 §4.3 unchanged; procedure in C001-IF-012 §9).
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0506.1

#### C001-AC-0506.1 — A non-zero exit marks the result as an error, except exit code 1 of the listed commands
```gherkin
Scenario Outline: C001-TS-0511 — Non-zero exit codes that mark an error
  Given the file "W/file.txt" contains "alpha\n" and the file "W/other.txt" contains "gamma\n"
  When the model calls Bash with command "<command>"
  Then the tool result is an error result of kind command_failed that holds the exit code <code>

  Examples:
    | command                            | code |
    | exit 2                             | 2    |
    | false                              | 1    |
    | grep zzz missing.txt               | 2    |
    | true; grep zzz file.txt            | 1    |
    | cat file.txt \| grep zzz           | 1    |
    | env -u FOO diff file.txt other.txt | 1    |
```
The row `env -u FOO diff file.txt other.txt` is a leading `env` followed by an option: it is not
stripped for the exit-code rule (C001-IF-012 §9, Q-envexit-01), so the command name stays `env`.
The option `-u` stands for any `env` option; it is used instead of `-i` because it keeps `PATH`,
so `diff` is found and exits with 1 on every CI platform.

```gherkin
Scenario Outline: C001-TS-0512 — Exit code 1 of a listed command is a valid result
  Given W is a git repository with one commit holding "file.txt" with "alpha\n", then changed to "beta\n" in the working tree
  And the file "W/other.txt" contains "gamma\n"
  When the model calls Bash with command "<command>"
  Then the tool result holds the exit code 1
  And the tool result is not an error result

  Examples:
    | command                          |
    | grep zzz file.txt                |
    | rg zzz file.txt                  |
    | egrep zzz file.txt               |
    | fgrep zzz file.txt               |
    | diff file.txt other.txt          |
    | test -f missing.txt              |
    | [ -f missing.txt ]               |
    | git diff --exit-code             |
    | git grep zzz                     |
    | find missing-dir -name x         |
    | LC_ALL=C grep zzz file.txt       |
    | timeout 5 grep zzz file.txt      |
    | env FOO=1 diff file.txt other.txt |
    | env FOO=1 BAR=2 diff file.txt other.txt |
```
The `env` rows hold because a leading `env` without options is stripped together with its
`NAME=value` operands for the exit-code rule only (C001-IF-012 §9, Q-envexit-01); an `env` with
an option keeps `env` as the command name (C001-TS-0511). The `rg` row runs where `rg` is installed on the CI image; the `find` row needs a `find` that
exits with 1 for a missing start directory (GNU find and BSD find both do).

### C001-REQ-0507 — Select the shell on Linux and macOS
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Linux or macOS, THE Bash tool SHALL run commands with the shell named by the runtime process's `SHELL` environment variable when that shell is bash or zsh, and with the bash found on `PATH` otherwise.
- **Rationale:** RC-16 (the non-interactive shell sources `~/.bashrc` or `~/.zshrc`, so it is bash or zsh). Windows is C001-REQ-0519 to C001-REQ-0522.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0507.1

#### C001-AC-0507.1 — On Linux and macOS the shell is SHELL when it is bash or zsh, else the bash on PATH
```gherkin
@unix
Scenario Outline: C001-TS-0513 — Shell selection from SHELL
  Given the runtime process's SHELL is <shell> and bash and zsh are installed
  When the model calls Bash with command "ps -p $$ -o comm="
  Then the standard output in the tool result ends with "<name>"

  Examples:
    | shell     | name |
    | /bin/bash | bash |
    | /bin/zsh  | zsh  |
    | /bin/sh   | bash |
    | (unset)   | bash |
```

### C001-REQ-0508 — Make start-up file definitions available
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE Bash tool SHALL make the aliases, functions and shell options defined in the user's `~/.bashrc` (bash) or `~/.zshrc` (zsh) available to each command.
- **Rationale:** RC-16 (sources `~/.bashrc` or `~/.zshrc` for aliases, functions and options).
- **Stories:** C001-US-0501
- **Priority:** Should
- **Acceptance:** C001-AC-0508.1

#### C001-AC-0508.1 — Aliases, functions and options from the start-up file are available
```gherkin
Scenario Outline: C001-TS-0514 — Definitions from ~/.bashrc
  Given the shell is bash and HOME is a directory H
  And "H/.bashrc" holds "alias hi='echo hi-from-alias'", "greet() { echo hello-$1; }" and "shopt -s extglob"
  When the model calls Bash with command "<command>"
  Then the tool result holds the standard output "<output>"

  Examples:
    | command                         | output         |
    | hi                              | hi-from-alias  |
    | greet bob                       | hello-bob      |
    | shopt -q extglob && echo on     | on             |
```

```gherkin
@unix
Scenario Outline: C001-TS-0515 — Definitions from ~/.zshrc
  Given the runtime process's SHELL is /bin/zsh and HOME is a directory H
  And "H/.zshrc" holds "alias hi='echo hi-from-alias'", "greet() { echo hello-$1; }" and "setopt extendedglob"
  When the model calls Bash with command "<command>"
  Then the tool result holds the standard output "<output>"

  Examples:
    | command                                     | output         |
    | hi                                          | hi-from-alias  |
    | greet bob                                   | hello-bob      |
    | [[ -o extendedglob ]] && echo on            | on             |
```

### C001-REQ-0509 — Start in the working directory of the query
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the first Bash command of a query or of a `Client` session runs, THE Bash tool SHALL start it in the working directory of the query.
- **Rationale:** RC-16; the working directory is the `cwd` option (F-09, C001-US-0110).
- **Stories:** C001-US-0501, C001-US-0502
- **Priority:** Must
- **Acceptance:** C001-AC-0509.1

#### C001-AC-0509.1 — The first command starts in the working directory of the query
```gherkin
Scenario Outline: C001-TS-0516 — First command of a query or a Client session
  Given the runtime process's own current directory is not W
  When the first Bash call of <run> has command "pwd"
  Then the standard output in the tool result is W

  Examples:
    | run                   |
    | a one-shot query      |
    | a Client session      |
```

### C001-REQ-0510 — Carry a directory change over after success
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a command exits with code 0 and its final directory is inside the working directory or an added directory, THE Bash tool SHALL start the next command of the session in that final directory, where the final directory is the directory that the command's report file (C001-IF-012 §9) names when the command's process has exited, taken as its physical path with symbolic links resolved, and "inside" is decided against the physical paths of the working directories with the letter-case sensitivity of the file system.
- **Rationale:** RC-16 (the working directory carries over only from a command that exits 0 and ends inside the project or an added directory). Added directories come from the options (C001-US-0110) and settings (RC-26). The report file is a per-command temporary file whose path the command receives in the environment variable of C001-IF-001 §11; it is read after the process has exited (C001-IF-012 §9). It replaces file descriptor 3, which needed `unsafe` code on Unix (C001-CON-16) and was unreliable with Git Bash (Q-bashcwd-01, 20-plan questions-log Round 4; C001-ADR-003). Comparing physical paths on both sides keeps a working directory reached through a link (for example `/tmp` on macOS) from resetting every command and stops a command from leaving the workspace through a link. Path rules: C001-REQ-0738 with Q-pathnorm-01 and Q-pathnorm-02 (questions-log Round 7); C001-IF-011 §8. No directory report (nothing at the path of the report file, a regular file of zero bytes, or a terminated command): C001-REQ-0527; anything else at that path that names no existing directory by an absolute path: C001-REQ-0512 (Q-bashcwdbad-01); a start directory that no longer exists: C001-REQ-0531; clean-up, variable and simultaneous commands: C001-REQ-0528 to C001-REQ-0530.
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0510.1

#### C001-AC-0510.1 — After exit code 0 inside the workspace, the next command starts in the final directory
```gherkin
Scenario: C001-TS-0517 — Carry a cd into a subdirectory over
  Given the session's previous Bash command was "cd sub", started in W, with exit code 0
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W/sub
```

```gherkin
Scenario: C001-TS-0518 — Carry a cd into an added directory over
  Given the query options add the directory A, outside W
  And the session's previous Bash command was "cd A", started in W, with exit code 0
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is A
```

```gherkin
@unix
Scenario: C001-TS-0548 — A working directory given through a symbolic link keeps carry-over
  Given the physical directory P holds the directory "sub", the symbolic link L points to P, and the query's working directory is given as L
  And the session's previous Bash command was "cd sub", started in the working directory, with exit code 0
  When the model calls Bash with command "pwd -P"
  Then the standard output in the tool result is P/sub
  And the previous tool result does not contain "Shell cwd was reset"
```

```gherkin
@case-insensitive-fs
Scenario: C001-TS-0549 — A final directory that differs from the workspace only in letter case is inside
  Given W holds the directory "sub"
  And the session's previous Bash command was "cd SUB", started in W, with exit code 0
  When the model calls Bash with command "pwd -P"
  Then the standard output in the tool result names the directory "sub" of W
  And the previous tool result does not contain "Shell cwd was reset"
```

### C001-REQ-0511 — Do not carry a directory change over after failure
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a command exits with a non-zero code and its final directory, taken from its report file and decided as in C001-REQ-0510, is inside the working directory or an added directory, THE Bash tool SHALL start the next command of the session in the directory in which the failed command started.
- **Rationale:** RC-16 (carry-over only after exit code 0). Report file of C001-IF-012 §9 (Q-bashcwd-01).
- **Open items:** RC-16 states the carry-over rule, not the directory used after a failure; the opt-in differential oracle (C001-DEC-003) checks this reading and the parity notes record any difference.
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0511.1

#### C001-AC-0511.1 — After a non-zero exit, the next command starts where the failed one started
```gherkin
Scenario Outline: C001-TS-0519 — A failed command, or one that ends the shell, does not move the directory
  Given the session's previous Bash command was "<command>", started in <start>, with exit code <code>
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is <start>
  And the previous tool result does not contain "Shell cwd was reset"

  Examples:
    | command                 | start | code |
    | cd sub && exit 4        | W     | 4    |
    | cd ../other && false    | W/sub | 1    |
    | cd sub && exit 0        | W     | 0    |
```
Rows 1 and 3 end the shell before the epilogue, so they leave no directory report and the
directory stays where the command started, whatever the exit code (C001-REQ-0527; open sub-case
O-1, decided by P-01 in Q-bashcwdnone-01, questions-log Round 11, "Unchanged, no notice").

```gherkin
@oracle
Scenario: C001-TS-0520 — Compare the directory after a failed command with Claude Code
  When the runtime and Claude Code 2.1.332 each run "cd sub && exit 4" in W and then "pwd"
  Then the parity notes record both printed directories
```

### C001-REQ-0512 — Reset the directory when a command leaves the workspace or reports no valid directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the path of the report file (C001-IF-012 §9) of a command that C001-REQ-0527 does not cover holds a regular file whose content names a final directory outside the working directory and outside every added directory, compared as in C001-REQ-0510 (physical paths, letter-case sensitivity of the file system), or holds anything other than a readable regular file whose content names an existing directory by an absolute path, a symbolic link, a directory and a FIFO included, THEN THE Bash tool SHALL start the next command of the session in the working directory of the query.
- **Rationale:** RC-16 (otherwise the directory resets); C001-US-0502 (stay inside the workspace). A directory reached through a symbolic link that points outside the working directories counts as outside (Q-pathnorm-01, C001-REQ-0738). The rule applies to whatever directory the report file names, also one that the command wrote into the file itself (Q-bashcwd-01; C001-IF-012 §9). Content that is not an absolute path of an existing directory in the form of C001-IF-012 §9 step 3 is handled like a directory outside the working directories, whatever the exit code (Q-bashcwdbad-01, 10-spec questions-log Round 13, "Reset with notice"). The path is judged as C001-IF-012 §9 step 3 judges it, without following a symbolic link: a link (also one to an empty file or to a file that names a directory), a directory, a FIFO or another file that is not a regular file, and a regular file that cannot be read, are bad reports. A command that puts such an object in place of the file therefore can neither block the read nor point it at another file (critic CR-27). C001-REQ-0527 decides first, so nothing at the path, a regular file of zero bytes or a terminated command never causes a reset.
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0512.1

#### C001-AC-0512.1 — A command whose report names a directory outside every workspace directory, names no existing directory by an absolute path, or is not a readable regular file, resets the next start to the working directory
```gherkin
Scenario Outline: C001-TS-0521 — Leave the workspace
  Given the query adds no directory
  And the session's previous Bash command was "<command>", started in W, with exit code <code>
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W

  Examples:
    | command          | code |
    | cd /             | 0    |
    | cd ..            | 0    |
    | cd / && false    | 1    |
```

```gherkin
Scenario: C001-TS-0522 — A sibling directory whose path starts with the working directory's path is outside
  Given W is "<T>/proj" and the directory "<T>/proj-evil" exists
  And the session's previous Bash command was "cd ../proj-evil", started in W, with exit code 0
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W
```

```gherkin
@unix
Scenario: C001-TS-0550 — A symbolic link inside the workspace that points outside it leads outside
  Given the query adds no directory and "W/escape" is a symbolic link to the directory "<T>/outside", outside W
  And the session's previous Bash command was "cd escape", started in W, with exit code 0
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W
  And the previous tool result ends with "Shell cwd was reset to " followed by W
```

```gherkin
Scenario Outline: C001-TS-0559 — A report that names no existing directory by an absolute path resets with the notice
  Given the query adds no directory and W holds the directory "sub" and the regular file "file.txt"
  And the session's current directory is W/sub
  And the session's previous Bash command, started in W/sub, wrote <content> into the report file and then ended the shell with "exit 0"
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W
  And the previous tool result ends with "Shell cwd was reset to " followed by W

  Examples:
    | content                                                                  |
    | the relative path "sub"                                                  |
    | the absolute path of the missing directory W/gone                        |
    | the absolute path of the regular file W/file.txt                         |
    | the absolute path of W/sub followed by two line feeds                    |
    | "/" followed by 131 072 characters "a", 131 073 bytes in all             |

  @windows-gitbash
  Examples: bytes that are not UTF-8
    | content                                                                  |
    | the bytes 0x2F 0x63 0x2F 0xFF                                            |
```
A report counts only when the file holds an absolute path of at most 131 072 bytes, optionally
followed by one line feed, that names an existing directory (C001-IF-012 §9 step 3). Any other
non-empty content resets like a directory outside the workspace, with the notice of
C001-REQ-0513 (Q-bashcwdbad-01, questions-log Round 13, "Reset with notice"); a missing or empty
report keeps the directory without a notice instead (C001-REQ-0527, TS-0557).

```gherkin
Scenario Outline: C001-TS-0560 — A report that the command writes itself is decided like any report
  Given the query adds no directory and the session's current directory is W
  And the session's previous Bash command, started in W, wrote <content> into the report file and then ended the shell with "exit 0"
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is <next>
  And the previous tool result <notice>

  Examples:
    | content                                          | next  | notice                                                  |
    | the absolute path of W/sub followed by one line feed | W/sub | does not contain "Shell cwd was reset"              |
    | the absolute path of the root directory "/"      | W     | ends with "Shell cwd was reset to " followed by W       |
```
The report is data the command controls; it only selects the next start directory, and the
workspace rule of C001-REQ-0512 still decides it (C001-IF-012 §9).

```gherkin
Scenario Outline: C001-TS-0565 — A report path that holds <object> is a bad report, and the session does not hang
  Given the query adds no directory and W holds the directory "sub"
  And the session's current directory is W/sub
  And the model called Bash with timeout 10000 and command "<command>", which replaces the report file with <object> and then ends the shell with "exit 0"
  When the model calls Bash with command "pwd" in the next turn
  Then the first call ended within 10 000 ms with exit code 0 and its tool result is not a timeout error
  And the standard output in the tool result of "pwd" is W
  And the first call's tool result ends with "Shell cwd was reset to " followed by W

  Examples:
    | object        | command                                                    |
    | a directory   | rm -f "$OXIGENT_CWD_FILE" && mkdir "$OXIGENT_CWD_FILE" && exit 0 |

  @unix
  Examples: links and FIFOs
    | object                                                       | command                                                                                              |
    | a symbolic link to a regular file that holds the path of W/sub | printf '%s' "$PWD" > ../target.txt && rm -f "$OXIGENT_CWD_FILE" && ln -s "$PWD/../target.txt" "$OXIGENT_CWD_FILE" && exit 0 |
    | a symbolic link to an empty regular file                     | : > ../empty.txt && rm -f "$OXIGENT_CWD_FILE" && ln -s "$PWD/../empty.txt" "$OXIGENT_CWD_FILE" && exit 0 |
    | a dangling symbolic link                                     | rm -f "$OXIGENT_CWD_FILE" && ln -s "$PWD/../nothing-here" "$OXIGENT_CWD_FILE" && exit 0             |
    | a FIFO that no process writes to                             | rm -f "$OXIGENT_CWD_FILE" && mkfifo "$OXIGENT_CWD_FILE" && exit 0                                    |
```
The runtime inspects the report path without following a symbolic link and reads only a regular
file, opened without blocking (C001-IF-012 §9 step 3; C001-REQ-0512, C001-REQ-0527; critic CR-27).
A link is never an empty report, even when it points at an empty file or at nothing, so each row
resets with the notice instead of keeping W/sub. The FIFO row shows that the read does not block:
the first call ends, and the second call runs. The link and FIFO rows run on Linux and macOS only,
because Git Bash creates a copy instead of a symbolic link by default and has no FIFO that a
Windows process can open.

### C001-REQ-0513 — Report a directory reset
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the Bash tool resets the directory per C001-REQ-0512 or C001-REQ-0531, THE Bash tool SHALL append the notice `Shell cwd was reset to <dir>`, with `<dir>` the working directory of the query, to the tool result of the command whose report file caused the reset under C001-REQ-0512, or of the command that it started in the working directory under C001-REQ-0531.
- **Rationale:** RC-16 (`Shell cwd was reset to <dir>` note). The notice also follows a report file whose content names no existing directory by an absolute path (Q-bashcwdbad-01, 10-spec questions-log Round 13, "Reset with notice") and a start directory that no longer exists (Q-bashcwdgone-01, 10-spec questions-log Round 15, "Reset with notice"). A tool result carries the notice once, also when both causes apply to one command (C001-IF-012 §9, start-directory check). A command that leaves no directory report gets no notice, because its directory is kept, not reset (C001-REQ-0527; Q-bashcwdnone-01, 10-spec questions-log Round 11).
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0513.1

#### C001-AC-0513.1 — A reset adds the notice to the result of the command that left
```gherkin
Scenario: C001-TS-0523 — Notice after leaving the workspace
  When the model calls Bash with command "cd .." in W
  Then the tool result ends with "Shell cwd was reset to " followed by W
```

```gherkin
Scenario: C001-TS-0524 — No notice when the command stays inside
  When the model calls Bash with command "cd sub" in W
  Then the tool result does not contain "Shell cwd was reset"
```

```gherkin
Scenario: C001-TS-0567 — A start-directory reset and a report reset in one command give one notice
  Given the query adds no directory and the session's current directory is W/sub
  And the test removed the directory W/sub after the previous Bash call ended
  When the model calls Bash with command "cd /"
  Then the tool result contains "Shell cwd was reset to " exactly once, followed by W
  And a following Bash call "pwd" prints W
```
The command starts in W because its start directory is gone (C001-REQ-0531), and its report names
"/", outside the workspace (C001-REQ-0512); C001-REQ-0513 appends the notice once per tool result
(C001-IF-012 §9, start-directory check).

### C001-REQ-0514 — Do not keep environment changes between commands
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a command sets, exports or unsets an environment variable, THE Bash tool SHALL start the next command of the session without that change.
- **Rationale:** RC-16 (environment variables do not persist).
- **Parity:** Claude Code's persistence through `CLAUDE_ENV_FILE` or a SessionStart hook is not ported (hooks are RC-36, later).
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0514.1

#### C001-AC-0514.1 — Environment changes do not reach the next command
```gherkin
Scenario Outline: C001-TS-0525 — Export and unset do not persist
  Given the runtime process's environment holds KEEP=1 and no FOO
  And the session's previous Bash command was "<change>", with exit code 0
  When the model calls Bash with command "echo \"[${FOO-unset}] [${KEEP-unset}]\""
  Then the tool result holds the standard output "[unset] [1]"

  Examples:
    | change           |
    | export FOO=bar   |
    | unset KEEP       |
```

### C001-REQ-0527 — Keep the start directory when a command leaves no directory report
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a command leaves no directory report, nothing existing at the path of its report file (C001-IF-012 §9), inspected without following a symbolic link, or a regular file of zero bytes existing there when the command's process has exited, or the Bash tool having terminated the command's process tree (C001-REQ-0518), THEN THE Bash tool SHALL start the next command of the session in the directory in which that command started, without appending a notice to the command's tool result.
- **Rationale:** Open sub-case O-1 of `20-plan/10-strategy.md` §4.2, decided by P-01 in Q-bashcwdnone-01 (10-spec questions-log Round 11, "Unchanged, no notice"): the reference keeps the last known directory for `cd sub && exit 0`. The three cases are the "no report" cases 1 and 2 of C001-IF-012 §9 step 3: nothing at the path, a regular file of zero bytes, and a command that ended before the shell wrote the report. The last is observed as a process tree that the Bash tool terminated on a timeout, an interrupt or a cancellation; the file is then ignored whatever it holds. A shell that ends before writing the report in another way (`exit`, `exec`, a crash) leaves the file empty, unless the command wrote to the file itself, in which case C001-REQ-0510 to C001-REQ-0512 decide on what it wrote. The path is judged as in C001-IF-012 §9 step 3, without following a symbolic link: a link at the path is never "empty", even when it points at an empty file or at nothing, and like a directory, a FIFO or an unreadable file it is a bad report under C001-REQ-0512 (critic CR-27). Any other content of the file is a report: a valid one (C001-REQ-0510, C001-REQ-0511) or one that resets with the notice (C001-REQ-0512, C001-REQ-0513; Q-bashcwdbad-01, 10-spec questions-log Round 13), so the two cases do not overlap. The rule holds whatever the exit code. When the kept directory no longer exists at the next command's start, C001-REQ-0531 decides. Report file per Q-bashcwd-01.
- **Stories:** C001-US-0506
- **Priority:** Should
- **Acceptance:** C001-AC-0527.1

#### C001-AC-0527.1 — A command that leaves its report file missing or empty keeps its start directory for the next command, without a notice
```gherkin
Scenario Outline: C001-TS-0557 — A command that <how> leaves no report
  Given the session's current directory is W
  And the session's previous Bash command was "<command>", started in W, with exit code <code>
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W
  And the previous tool result does not contain "Shell cwd was reset"

  Examples:
    | how                                         | command                                              | code |
    | ends the shell with exit 0                  | cd sub && exit 0                                     | 0    |
    | ends the shell with exit 3                  | cd sub && exit 3                                     | 3    |
    | replaces the shell with exec                | cd sub && exec true                                  | 0    |
    | deletes the report file and kills its shell | cd sub && rm -f "$OXIGENT_CWD_FILE" && kill -KILL $$ | 137  |
    | unsets the report variable                  | cd sub && unset OXIGENT_CWD_FILE                     | 0    |
    | points the report variable elsewhere        | cd sub && OXIGENT_CWD_FILE="$PWD/decoy"              | 0    |
```
In the last two rows the epilogue cannot write the runtime's file, which stays empty; the runtime
reads only the file it created, at the path it created (C001-IF-012 §9 steps 3 and 4), so
`W/sub/decoy` does not count. On Windows the exit code of the fourth row is the one Git Bash
reports for a killed shell; the scenario checks the directory, not the code.

```gherkin
Scenario Outline: C001-TS-0558 — A command stopped by <stop> before the epilogue keeps the start directory
  Given the session's current directory is W
  And the model called Bash with command "cd sub && sleep 60" and timeout <timeout>
  And <stop> ended that call with an error result
  When the model calls Bash with command "pwd" in the next turn
  Then the standard output in the tool result is W
  And the tool result of the stopped call does not contain "Shell cwd was reset"

  Examples:
    | stop                                                     | timeout |
    | the timeout                                              | 2000    |
    | the developer's interrupt of the turn (C001-REQ-0137)    | 120000  |
```

### C001-REQ-0531 — Start in the working directory when the start directory no longer exists, or return an error when that is gone too
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the directory in which a Bash command of a session is to start, selected per C001-REQ-0509 to C001-REQ-0512 or C001-REQ-0527, is not an existing directory when that command starts, THEN THE Bash tool SHALL start that command in the working directory of the query when that working directory is an existing directory at that moment, and otherwise return, without running the command, an error result that carries the not-found error kind and names the working directory of the query.
- **Rationale:** Q-bashcwdgone-01 (10-spec questions-log Round 15, "Reset with notice"; critic CR-26). A command can delete the directory it runs in (`rm -rf "$PWD"`, or `make distclean` run from a build directory). It then leaves no directory report, so C001-REQ-0527 keeps the deleted directory; another process can delete it too. Without this rule every later Bash call of the session would fail to start, and the model could not leave the directory, because no command would run. The outcome matches a bad report (Q-bashcwdbad-01): the command runs in the working directory and its tool result carries the notice of C001-REQ-0513. The check runs when the command starts (C001-IF-012 §9). When the working directory of the query is not an existing directory either, the call returns the error and the command is not run (Q-bashwdgone-01, 10-spec questions-log Round 16, "Error, command not run"); error kind `not_found` (ERR-TOOL-009). That error result carries no notice, because no command started in the working directory (C001-REQ-0513). No command ran, so the start directory stays as selected, and every later Bash call fails the same way until the working directory exists again. The query does not end and the other tools stay usable; C001-REQ-0147 checks the directories only when the options are built. The working directory is checked only after the start directory is found missing, the scope of Q-bashwdgone-01. The list of selecting requirements includes C001-REQ-0509 and C001-REQ-0512, whose start directory is the working directory itself, so a working directory deleted before any command of the session gives the same error.
- **Stories:** C001-US-0506
- **Priority:** Should
- **Acceptance:** C001-AC-0531.1

#### C001-AC-0531.1 — A command whose start directory no longer exists starts in the working directory with the notice; when the working directory is gone too, the call is an error result of kind not_found naming it and the command does not run
```gherkin
Scenario Outline: C001-TS-0566 — The start directory W/sub <how>, so the next command starts in W
  Given the query adds no directory, W holds the directory "sub" and the session's current directory is W/sub
  And <step>
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is W and the exit code is 0
  And the tool result ends with "Shell cwd was reset to " followed by W
  And a following Bash call "pwd" prints W and its tool result does not contain "Shell cwd was reset"

  Examples:
    | how                                  | step                                                                                  |
    | was removed by another process       | the test removed the directory W/sub after the previous Bash call ended               |
    | was replaced by a regular file       | the test replaced the directory W/sub by a regular file named "sub" after the previous Bash call ended |

  @unix
  Examples: the command deleted its own directory
    | how                                  | step                                                                                  |
    | was deleted by the previous command  | the previous Bash command, started in W/sub, was "rm -rf \"$PWD\"" and exited with code 0, so it left no directory report (C001-REQ-0527) |
```
Q-bashcwdgone-01 (questions-log Round 15, "Reset with notice"): the start-directory check runs when
the command starts (C001-IF-012 §9). The last row runs on Linux and macOS only, because Windows
refuses to delete the current directory of a running process.

```gherkin
Scenario Outline: C001-TS-0568 — The working directory itself is gone: <case>
  Given the file "<T>/ran.txt" does not exist
  And the session's current directory is <current>
  And the test removed the directory W, with everything in it, after the previous Bash call ended
  When the model calls Bash with command "touch \"<T>/ran.txt\""
  Then the tool result is an error result of kind not_found (ERR-TOOL-009) whose text names W
  And the tool result does not contain "Shell cwd was reset"
  And "<T>/ran.txt" does not exist
  And the query goes on: the next model request carries that tool result, and the query ends with a result message of subtype "success"

  Examples:
    | case                                       | current |
    | the session's current directory is W       | W       |
    | the session's current directory was W/sub  | W/sub   |
```
Q-bashwdgone-01 (questions-log Round 16, "Error, command not run"): the command runs in no other
directory, and the session stays usable for its other tools.

### C001-REQ-0528 — Remove the report file of every call
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Bash call ends, whether its command exited, timed out, was interrupted or cancelled, or failed to start, THE Bash tool SHALL remove the report file (C001-IF-012 §9) that it created for that call before it reports the call as ended.
- **Rationale:** Q-bashcwd-01 (one temporary file per command); without clean-up the files would pile up in the temporary directory over long sessions. The process tree is terminated first (C001-REQ-0518), so no process of the command can still write to the file. When the runtime process itself is killed, no clean-up runs; C001-RISK-023 records that residual case. A start directory that no longer exists no longer makes a command fail to start (C001-REQ-0531).
- **Stories:** C001-US-0506, C001-US-0504
- **Priority:** Should
- **Acceptance:** C001-AC-0528.1

#### C001-AC-0528.1 — No report file of a call remains once the call is reported as ended, whatever ended it
```gherkin
Scenario Outline: C001-TS-0561 — No report file remains after a call that <ends>
  Given the runtime runs in a process whose temporary directory (TMPDIR on Linux and macOS, TEMP and TMP on Windows) is the fresh empty directory D
  And <setup>
  When the model calls Bash with command "<command>" and timeout <timeout>, and <trigger>
  Then D holds no file whose name starts with "oxigent-cwd-" when the call is reported as ended
  And when the command printed a path as its first output line, no file exists at that path

  Examples:
    | ends                          | setup                                            | command                                   | timeout | trigger                                  |
    | exits with code 0             | no other step                                    | echo "$OXIGENT_CWD_FILE"; cd sub           | 120000  | the command exits                        |
    | exits with code 1             | no other step                                    | echo "$OXIGENT_CWD_FILE"; false            | 120000  | the command exits                        |
    | ends the shell with exit      | no other step                                    | echo "$OXIGENT_CWD_FILE"; exit 0           | 120000  | the command exits                        |
    | times out                     | no other step                                    | echo "$OXIGENT_CWD_FILE"; sleep 60         | 2000    | the timeout elapses                      |
    | is interrupted                | no other step                                    | echo "$OXIGENT_CWD_FILE"; sleep 60         | 120000  | the developer interrupts the turn        |
    | is cancelled with the query   | no other step                                    | echo "$OXIGENT_CWD_FILE"; sleep 60         | 120000  | the developer cancels the query          |
    | does not run its command      | the test removed the working directory W after the previous call | true                  | 120000  | the runtime checks the start directory   |

  @unix
  Examples: the shell process fails to start
    | ends                          | setup                                            | command                                   | timeout | trigger                                  |
    | fails to start                | SHELL names a file "<T>/bin/bash" of mode 0644 that is not executable | true                 | 120000  | the runtime tries to start the shell     |

  @windows-gitbash
  Examples: the shell process fails to start
    | ends                          | setup                                            | command                                   | timeout | trigger                                  |
    | fails to start                | the Git Bash path option names the text file "<T>\bin\bash.exe", which is not a Windows executable | true | 120000 | the runtime tries to start the shell |
```
The rows "does not run its command" and "fails to start" print no path; their check is the empty
D. A start directory that no longer exists no longer makes a start fail: the command then starts
in W (C001-REQ-0531, TS-0566), and a missing W is the `not_found` result of TS-0568, which runs no
command. The two "fails to start" rows reach a failed spawn of the selected shell (C001-IF-012 §9:
the configured path or `SHELL` is used as given). A host process killed abruptly runs no clean-up
(C001-RISK-023); no scenario covers that residual case.

### C001-REQ-0529 — Keep the report variable out of reach of env entries
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the Bash tool starts a command, THE Bash tool SHALL give the command the environment variable of C001-IF-001 §11 set to the path of that command's own report file, whatever value or removal the runtime process's environment, the `env` option or the `env` settings key would give that variable.
- **Rationale:** Q-bashcwd-01 (20-plan questions-log Round 4; C001-T-100 Targets: an `env` option or `env` settings entry naming the variable cannot redirect the file). A redirected path would let configuration move the session's directory or make the runtime read a file it did not create. This is the one exception to the environment overlay of C001-REQ-0515 to C001-REQ-0517, the empty base environment included; the variable name is fixed in C001-IF-001 §11.
- **Stories:** C001-US-0506, C001-US-0503
- **Priority:** Should
- **Acceptance:** C001-AC-0529.1

#### C001-AC-0529.1 — Each command receives OXIGENT_CWD_FILE naming its own report file, whatever the env inputs say
```gherkin
Scenario Outline: C001-TS-0562 — <input> cannot redirect the report file
  Given the file "<T>/decoy" holds the absolute path of W/other
  And <input>
  When the model calls Bash with command "echo \"$OXIGENT_CWD_FILE\"; cd sub", followed by a Bash call "pwd"
  Then the first call prints a path that differs from "<T>/decoy" and whose file name starts with "oxigent-cwd-"
  And the second call prints W/sub
  And "<T>/decoy" still holds the absolute path of W/other

  Examples:
    | input                                                                                     |
    | the env option entry OXIGENT_CWD_FILE = "<T>/decoy"                                       |
    | the env key of the user settings file, listed in the setting sources, holding OXIGENT_CWD_FILE = "<T>/decoy" |
    | the runtime process's environment holding OXIGENT_CWD_FILE = "<T>/decoy"                  |
    | the env_unset entry "OXIGENT_CWD_FILE"                                                    |
    | an empty base environment for tool subprocesses with no env entry                         |
```
Building the options accepts an entry named `OXIGENT_CWD_FILE` (it is not ERR-CFG-020,
C001-IF-001 §11), so the query of every row runs.

### C001-REQ-0530 — Keep the reports of simultaneous commands apart
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE Bash commands of two or more sessions of one runtime process run at the same time, THE Bash tool SHALL decide the start directory of each session's next command from the report file of that session's own command only.
- **Rationale:** Q-bashcwd-01 (a per-command file, C001-IF-012 §9). The Bash calls of one session run one at a time (C001-REQ-0319), so simultaneous commands come from different queries or `Client` sessions in one process, which the in-process runtime allows (C001-CON-01).
- **Stories:** C001-US-0506
- **Priority:** Should
- **Acceptance:** C001-AC-0530.1

#### C001-AC-0530.1 — Simultaneous commands of two sessions decide each session's next start directory from that session's own report
```gherkin
Scenario Outline: C001-TS-0563 — Two sessions whose commands run at the same time keep their own directories
  Given two Client sessions S1 and S2 of one runtime process, with the working directories W1 and W2, each holding the directories "a" and "b"
  And the mocked model client made S1 call Bash "<command 1>" and S2 call Bash "<command 2>", and the run times of the two commands overlapped by at least 1 s
  When each session calls Bash "pwd" after both calls have ended
  Then S1's call prints W1/a and S2's call prints <next 2>
  And S1's first tool result does not contain "Shell cwd was reset" and S2's first tool result <notice 2>

  Examples:
    | command 1        | command 2        | next 2 | notice 2                                                |
    | cd a && sleep 2  | cd b && sleep 2  | W2/b   | does not contain "Shell cwd was reset"                  |
    | cd a && sleep 2  | cd / && sleep 2  | W2     | ends with "Shell cwd was reset to " followed by W2      |
```

### C001-REQ-0515 — Overlay the configured environment on the inherited one
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the Bash tool starts a command, THE Bash tool SHALL give it the environment of the runtime process overlaid with the effective `env` entries, where an entry of the `env` option replaces an entry of the `env` settings key with the same name.
- **Rationale:** F-09 (`env` applies to the environment of tool subprocesses, C001-DEC-005). The `env` settings key is loaded per the settings sources (C001-US-0801: the SDK loads no settings file unless the caller lists sources, Q-settingsdefault-01) and, from a shared project file, only after workspace trust (C001-DEC-009, C001-US-0805). Values are never logged (NFR-D-03).
- **Parity:** the TypeScript SDK replaces the child environment with `env`; the Python SDK merges it (F-09). CHG-001 merges, as Python does; the replace semantics stay reachable through C001-REQ-0517. The `env` option does not change the runtime's own authentication or model settings (C001-DEC-005: tool subprocesses only), although the key helper, which runs with this environment, receives it (C001-REQ-0207). The `env` settings key also feeds the runtime's environment-derived configuration, credentials and base URL included (C001-REQ-0815).
- **Stories:** C001-US-0503
- **Priority:** Must
- **Acceptance:** C001-AC-0515.1

#### C001-AC-0515.1 — Commands get the inherited environment overlaid with the effective env entries, the option winning over settings
```gherkin
Scenario: C001-TS-0526 — Overlay an env option entry on the inherited environment
  Given the runtime process's environment holds INHERITED=from-parent
  And the env option holds TOOLCHAIN=/opt/tc
  When the model calls Bash with command "echo \"$INHERITED $TOOLCHAIN\""
  Then the tool result holds the standard output "from-parent /opt/tc"
```

```gherkin
Scenario Outline: C001-TS-0527 — Precedence of the env sources
  Given the runtime process's environment holds <process>
  And the user settings file, listed in the setting sources, has the env key holding <settings>
  And the env option holds <option>
  When the model calls Bash with command "echo \"[${MODE-unset}]\""
  Then the tool result holds the standard output "[<seen>]"

  Examples:
    | process     | settings        | option     | seen     |
    | MODE=proc   | no entry        | MODE=opt   | opt      |
    | MODE=proc   | MODE=settings   | no entry   | settings |
    | no MODE     | MODE=settings   | MODE=opt   | opt      |
```

```gherkin
Scenario: C001-TS-0528 — env from a shared project file of an untrusted workspace does not apply
  Given W is not trusted and the setting sources include the project source
  And "W/.claude/settings.json" has the env key holding INJECTED=x
  When the model calls Bash with command "echo \"[${INJECTED-unset}]\""
  Then the tool result holds the standard output "[unset]"
```

```gherkin
Scenario: C001-TS-0529 — An env entry does not change the runtime's own credential
  Given the query runs against a local mock Messages API server at the base URL with the API key option "key-K"
  And the env option holds ANTHROPIC_API_KEY=key-other
  When the model calls Bash with command "echo $ANTHROPIC_API_KEY"
  Then the tool result holds the standard output "key-other"
  And every Messages API request the mock server recorded carries the x-api-key "key-K"
```

```gherkin
Scenario: C001-TS-0530 — env values stay out of diagnostics and transcripts
  Given the env option holds DEPLOY_TOKEN set to a random 32-character canary value
  And diagnostics are at the most detailed level and session persistence is on
  When the model calls Bash with command "true"
  Then neither the diagnostics sink, nor the Debug output of the options, nor the session transcript contains any 8-character substring of the canary value
```

```gherkin
Scenario Outline: C001-TS-0556 — An ANTHROPIC_API_KEY entry in <source> and the runtime's own credential
  Given the query runs against a local mock Messages API server at the base URL with no API-key option and no key helper
  And the runtime process's environment holds ANTHROPIC_API_KEY=key-proc
  And <source> holds ANTHROPIC_API_KEY=<value>
  When the model calls Bash with command "echo $ANTHROPIC_API_KEY"
  Then the tool result holds the standard output "<value>"
  And every Messages API request the mock server recorded carries the x-api-key "<sent>"

  Examples:
    | source                                                                  | value     | sent      |
    | the env option                                                          | key-opt   | key-proc  |
    | the env key of the user settings file, listed in the setting sources    | key-set   | key-set   |
```
The `env` option reaches tool subprocesses and the key helper only (C001-TS-02084); the `env`
settings key also feeds the environment-derived configuration (C001-REQ-0815).

### C001-REQ-0516 — Remove a variable through an empty entry
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN an entry of the `env` option names a variable without a value, THE Bash tool SHALL start commands without that variable.
- **Rationale:** F-09 (`Record<string, string | undefined>` in TypeScript: an undefined value removes the variable).
- **Stories:** C001-US-0503
- **Priority:** Should
- **Acceptance:** C001-AC-0516.1

#### C001-AC-0516.1 — An env option entry without a value removes the variable
```gherkin
Scenario Outline: C001-TS-0531 — Remove a variable
  Given REMOVE_ME is set in <source>
  And the env option holds REMOVE_ME without a value
  When the model calls Bash with command "echo \"[${REMOVE_ME-unset}]\""
  Then the tool result holds the standard output "[unset]"

  Examples:
    | source                                                                          |
    | the runtime process's environment (REMOVE_ME=1)                                  |
    | the env key of the user settings file listed in the setting sources (REMOVE_ME=s) |
```

### C001-REQ-0517 — Start from an empty environment on request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer selects an empty base environment for tool subprocesses, THE Bash tool SHALL start commands with the effective `env` entries only.
- **Rationale:** F-09 (TypeScript replace semantics, kept as an opt-in capability under C001-DEC-008).
- **Stories:** C001-US-0503
- **Priority:** Could
- **Acceptance:** C001-AC-0517.1

#### C001-AC-0517.1 — With an empty base environment, commands get the effective env entries only
```gherkin
Scenario: C001-TS-0532 — Empty base environment with two entries
  Given the developer selects an empty base environment for tool subprocesses
  And the runtime process's environment holds INHERITED=1
  And the env option holds ONLY=1 and PATH set to the system's command directories
  When the model calls Bash with command "echo \"[${INHERITED-unset}] [$ONLY]\""
  Then the tool result holds the standard output "[unset] [1]"
```

```gherkin
Scenario: C001-TS-0533 — Empty base environment with no entries
  Given the developer selects an empty base environment for tool subprocesses and no env entry exists
  And the runtime process's environment holds INHERITED=1
  When the model calls Bash with command "echo \"[${INHERITED-unset}]\""
  Then the tool result holds the standard output "[unset]" and the exit code 0
```

### C001-REQ-0526 — Reject an env entry that no process can receive
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets an entry of the `env` option, with or without a value, whose variable name is empty or contains the character `=` or the NUL character, or whose value contains the NUL character, THEN THE SDK SHALL reject the options with a typed configuration error that names the variable without its value.
- **Rationale:** A process environment holds `name=value` strings that split at the first `=` and end at NUL, so such an entry cannot reach a command; checking the option moves the failure before the first model request instead of into every Bash call (constitution Principle 5; story C001-US-0110). Q-envname-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-020 ([errors.md](../../50-interfaces/errors.md) §1); the entries are those of `env` and `env_unset` (C001-IF-001 §11). Values are never logged (NFR-D-03). Entries of the `env` settings key follow the settings rules (C001-REQ-0817).
- **Stories:** C001-US-0503
- **Priority:** Must
- **Acceptance:** C001-AC-0526.1

#### C001-AC-0526.1 — An env entry with an empty name, a name holding "=" or NUL, or a value holding NUL is a typed configuration error naming the variable without its value
```gherkin
Scenario Outline: C001-TS-0553 — env entry <entry> is rejected
  Given an options builder with valid settings otherwise
  When the developer builds the options with <entry>
  Then building returns the typed configuration error (code ERR-CFG-020) naming <named>
  And no Messages API request is sent

  Examples:
    | entry                                                      | named                    |
    | the env option entry "" = "x"                              | the empty variable name  |
    | the env option entry "A=B" = "x"                           | "A=B"                    |
    | the env option entry "A\0B" = "x"                          | the name "A\0B"          |
    | the env_unset entry "A=B"                                  | "A=B"                    |
    | the env_unset entry ""                                     | the empty variable name  |
```
```gherkin
Scenario: C001-TS-0554 — A value holding NUL is rejected without showing the value
  Given an options builder with valid settings otherwise
  When the developer builds the options with the env option entry "DEPLOY_TOKEN" = "canary-7f3a9c2e\0tail"
  Then building returns the typed configuration error (code ERR-CFG-020) naming "DEPLOY_TOKEN"
  And neither the error's display text nor its Debug output contains "canary-7f3a9c2e" or "tail"
```
```gherkin
Scenario Outline: C001-TS-0555 — env entry <entry> is accepted
  Given an options builder with valid settings otherwise
  When the developer builds the options with <entry>
  Then building succeeds

  Examples:
    | entry                                         |
    | the env option entry "A_1" = ""               |
    | the env option entry "OPTS" = "a=b=c"         |
    | the env option entry "LANG" = "Grüße"         |
    | the env_unset entry "OLD_VAR"                 |
```

### C001-REQ-0518 — Terminate the whole process tree
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the turn running a command is interrupted, the query running it is cancelled or the command's timeout elapses, THE Bash tool SHALL terminate every process of the command's process tree before it reports the call as ended.
- **Rationale:** RC-09 (process tree terminated on stop); RC-16 (timeouts). Process group with SIGTERM, 500 ms grace and SIGKILL on Unix, Job Object on Windows (C001-IF-012 §9, C001-COMP-016); the crate is chosen in 20-plan (C001-CON-16, C001-R-003 §G).
- **Open items:** a resumed session does not rerun a call that was running when the process died (RC-09); that rule belongs to C001-CAP-09.
- **Stories:** C001-US-0504
- **Priority:** Must
- **Acceptance:** C001-AC-0518.1

#### C001-AC-0518.1 — Interrupt, cancel and timeout terminate the whole process tree before the call is reported as ended
```gherkin
Scenario Outline: C001-TS-0534 — Terminate a command with two child processes
  Given the model calls Bash with command "sleep 60 & sleep 60 & wait" and timeout <timeout>
  And the test has recorded the operating-system process IDs of the shell and its two children
  When <trigger>
  Then none of the three recorded processes exists when the call is reported as ended

  Examples:
    | trigger                                           | timeout |
    | the developer interrupts the turn (C001-REQ-0137) | 120000  |
    | the developer cancels the query (C001-REQ-0140)   | 120000  |
    | the timeout elapses                               | 3000    |
```

```gherkin
Scenario: C001-TS-0535 — Children that ignore termination requests are terminated too
  Given the model calls Bash with command "trap '' TERM HUP; nohup sleep 60 & sleep 60" and timeout 120000
  And the test has recorded the operating-system process IDs of the shell and its children
  When the developer interrupts the turn
  Then none of the recorded processes exists when the call is reported as ended
```

```gherkin
@unix
Scenario: C001-TS-0551 — Termination asks first, then forces after the grace period
  Given the model calls Bash with command "trap 'echo got-term >> term.log' TERM; while true; do sleep 0.1; done" and timeout 120000
  And the test has recorded the operating-system process ID of the shell
  When the developer interrupts the turn
  Then "W/term.log" contains "got-term"
  And the recorded process no longer exists at least 500 ms and at most 1 s after the interrupt
```

### C001-REQ-0519 — Run commands with Git Bash on Windows
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL run commands with the `bash.exe` of a Git for Windows installation.
- **Rationale:** Q-winshell-01 (Git Bash required on Windows); RC-16 (Claude Code uses Git Bash on Windows); NFR-D-07; RK-5.
- **Parity:** Claude Code 2.1.332 offers a PowerShell tool, automatic on Windows without Git Bash (RC-16). CHG-001 has no PowerShell tool; it is a later change (Q-winshell-01).
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0519.1

#### C001-AC-0519.1 — On Windows, commands run with Git for Windows' bash.exe
```gherkin
@windows-gitbash
Scenario: C001-TS-0536 — The shell on Windows is Git Bash
  When the model calls Bash with command "uname -s"
  Then the standard output in the tool result starts with "MINGW" or "MSYS"
```

### C001-REQ-0532 — Keep commands off the console of the runtime process on Windows
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL start each command so that no process of the command's process tree is attached to the console of the runtime process.
- **Rationale:** Defect D-057, the outside cause found for defect D-052: Git Bash runs on the MSYS2 runtime, whose console thread reads the input records of the console it is attached to. Started attached to the console of the runtime process, it can take a key typed right after a Bash call, so the CLI app's next line read never ends (D-052). P-01 ruled on 2026-12-07 "Fix in repo: revise spec". The cause is inferred from the hang reports of D-057, not caught directly; a clean count of Windows runs after the change confirms it (D-057; the count is a 20-plan closing condition, Q-winconsole-02). Scope: Q-winconsole-01 (10-spec questions-log Round 53, "All three"): the runtime's other Git Bash starts follow the same rule, the key helper (C001-REQ-0242) and the session query (C001-REQ-0775); Q-d066-01 (Round 57, defect D-066) adds a fourth start, the OS-version lookup of the environment block (C001-REQ-1113). The rule covers the shell process and every process it starts, since a process inherits its parent's console. Unchanged: the empty standard input of C001-REQ-0502, the standard output, standard error and exit code returned per C001-REQ-0501, and the Job Object through which C001-REQ-0518 terminates the process tree (C001-IF-012 §9 "Process tree", C001-COMP-016). A runtime process without a console, such as a service, meets the rule as it is. A process of the command that attaches itself to that console through the Windows console API is outside the rule. The expected mechanism is the process creation flag `CREATE_NO_WINDOW`, which gives the shell a console of its own without a window; 20-plan fixes it (C001-IF-012 §9, C001-COMP-016).
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0532.1

#### C001-AC-0532.1 — On Windows, no process of a command's process tree is attached to the console of the runtime process, and output, exit code and termination are unchanged
```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0570 — No process of the command's tree joins the runtime's console: <case>
  Given the runtime process has a console
  When the model calls Bash with command "<command>" and timeout 30000
  Then the runtime's console list, read while the probe waits, holds no process of the tree
  And the standard output in the tool result holds exactly one probe line, whose console list does not hold the runtime process's ID
  And the tool result holds the exit code 0

  Examples:
    | case                                      | command                          |
    | the probe is the shell's direct child     | $OXI_PROBE 2000                  |
    | the probe is started by a nested bash     | bash -c '$OXI_PROBE 2000'        |
    | the probe runs in the background          | $OXI_PROBE 2000 & wait           |
```
Every process of the tree (the shell, a nested bash and the probe) is alive when the list is read,
so any of them attached to the runtime's console would show. A process inherits its parent's
console, so the probe line shows the console that the tree has (C001-REQ-0532 Rationale).

```gherkin
@windows-gitbash
Scenario: C001-TS-0571 — Output, the empty standard input and the exit code are unchanged off the console
  Given the runtime process has a console
  When the model calls Bash with command "echo out; echo err 1>&2; read line; echo rc=$?; exit 3" and timeout 10000
  Then the tool result arrives within 3 seconds of the call
  And the tool result holds the standard output "out" and "rc=1" on two lines, the standard error "err" and the exit code 3
```

```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0572 — The process tree is still terminated as a unit off the console: <trigger>
  Given the runtime process has a console
  And the model calls Bash with command "$OXI_PROBE 60000 & $OXI_PROBE 60000 & wait" and timeout <timeout>
  And the test has recorded the operating-system process IDs of the shell and its two probes
  When <trigger>
  Then none of the three recorded processes exists when the call is reported as ended
  And the runtime's console list, read between the recording and the trigger, held no process of the tree

  Examples:
    | trigger                                           | timeout |
    | the developer interrupts the turn (C001-REQ-0137) | 120000  |
    | the timeout elapses                               | 3000    |
```

```gherkin
@windows-gitbash
Scenario: C001-TS-0573 — A runtime process without a console runs commands as before
  Given the runtime process has no console
  When the model calls Bash with command "$OXI_PROBE 0; echo done" and timeout 10000
  Then the tool result holds the exit code 0 and its standard output ends with "done"
  And the probe line in the standard output does not hold the runtime process's ID in its console list
```
The race that D-057 names, a key typed at the runtime's console while a command runs, is not
scripted: it is inferred, not caught, and its evidence is the count of Windows runs under CPU load
that closes D-057 and D-052 in 20-plan (Q-winconsole-02, questions-log Round 53). The mechanism
(C001-IF-012 §9, C001-COMP-016) is not checked: a process with a console of its own and a process
with no console both meet the rule.

### C001-REQ-0520 — Use a configured Git Bash path
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHERE a Git Bash path is set in the query options, THE Bash tool SHALL run commands only with the `bash.exe` at that path, without searching the locations of C001-REQ-0521.
- **Rationale:** Q-winshell-01; RC-16. Option `OptionsBuilder::git_bash_path` (C001-IF-001 §3, §11); the CLI app sets it from the `OXIGENT_GIT_BASH_PATH` environment variable (C001-REQ-1241; C001-IF-004). An explicit path is never replaced by another shell: a path that names no existing file, or names a `bash.exe` that C001-REQ-0522 excludes, gives the shell-not-found result of C001-REQ-0523 naming that path. Q-gitbashpath-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0520.1

#### C001-AC-0520.1 — A configured Git Bash path is used
```gherkin
@windows-gitbash
Scenario: C001-TS-0537 — Use a portable Git named in the options
  Given a portable Git for Windows is extracted to the directory P
  And the standard Git for Windows is also installed and its git.exe is first on PATH
  And the Git Bash path option is "P\bin\bash.exe"
  When the model calls Bash with command "cygpath -w /"
  Then the standard output in the tool result is P
```

```gherkin
@windows-no-gitbash
Scenario: C001-TS-0538 — A configured path with no bash.exe gives the shell-not-found error
  Given the Git Bash path option is "C:\nope\bash.exe" and no file exists there
  When the model calls Bash with command "echo hi"
  Then the tool result is an error result of the shell-not-found error kind (ERR-TOOL-001)
  And the error result names "C:\nope\bash.exe" as the location searched
```

```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0552 — A configured path that names <case> gets no fallback
  Given the standard Git for Windows is installed and its git.exe is first on PATH
  And the Git Bash path option is "<path>"
  When the model calls Bash with command "echo hi"
  Then the tool result is an error result of the shell-not-found error kind (ERR-TOOL-001)
  And the error result names "<path>" as the only location searched
  And no process of "C:\Program Files\Git\bin\bash.exe", "C:\Windows\System32\bash.exe" or "wsl.exe" was started during the call

  Examples:
    | case                                   | path                              |
    | no existing file                       | C:\nope\bash.exe                  |
    | the WSL launcher of the system directory | C:\Windows\System32\bash.exe    |
```

### C001-REQ-0521 — Locate Git Bash when no path is configured
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHERE no Git Bash path is set, THE Bash tool SHALL use the `bash.exe` of the Git for Windows installation that contains the first `git.exe` on `PATH`, and otherwise `Git\bin\bash.exe` under the Program Files directory.
- **Rationale:** Q-winshell-01; RC-16. These are the locations of a standard Git for Windows installation.
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0521.1

#### C001-AC-0521.1 — Without a configured path, Git Bash is located from git.exe on PATH, then under Program Files
```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0539 — Locate Git Bash from the first git.exe on PATH
  Given no Git Bash path option is set
  And <installations> installed and the first git.exe on PATH is "<git>"
  When the model calls Bash with command "cygpath -w /"
  Then the standard output in the tool result is "<root>"

  Examples:
    | installations                                         | git                                 | root                 |
    | the standard Git for Windows is                       | C:\Program Files\Git\cmd\git.exe    | C:\Program Files\Git |
    | the standard Git and a portable Git in P are both     | P\cmd\git.exe                       | P                    |
```

```gherkin
@windows-gitbash
Scenario: C001-TS-0540 — Fall back to Program Files when git.exe is not on PATH
  Given no Git Bash path option is set and no git.exe is on PATH
  And the standard Git for Windows is installed in "C:\Program Files\Git"
  When the model calls Bash with command "cygpath -w /"
  Then the standard output in the tool result is "C:\Program Files\Git"
```

### C001-REQ-0522 — Never use the WSL launcher or its app-execution alias
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL NOT run commands with the `bash.exe` of the Windows system directory or the `bash.exe` under `%LOCALAPPDATA%\Microsoft\WindowsApps`.
- **Rationale:** Q-winshell-01 (WSL rejected as a heavy dependency). Both start WSL, not Git Bash: the `bash.exe` in the Windows system directory is the WSL launcher, and the one under `%LOCALAPPDATA%\Microsoft\WindowsApps` is its app-execution alias, which the Windows CI image ships (found by C001-T-002; Q-wslalias-01, 10-spec questions-log Round 12, "Ban the alias too"). This holds for a configured Git Bash path too (C001-REQ-0520), which then gives the shell-not-found result of C001-REQ-0523. Discovery (C001-REQ-0521) does not reach the alias, which lies outside every Git installation. C001-IF-012 §9 names the directories `%SystemRoot%\System32` and `%LOCALAPPDATA%\Microsoft\WindowsApps`.
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0522.1

#### C001-AC-0522.1 — The bash.exe of the Windows system directory and the WSL app-execution alias are never used
```gherkin
@windows-no-gitbash
Scenario: C001-TS-0541 — The WSL launcher first on PATH is not used
  Given no Git Bash path option is set and Git for Windows is not installed
  And "C:\Windows\System32\bash.exe" exists and is the first bash.exe on PATH
  When the model calls Bash with command "echo hi"
  Then the tool result is an error result of the shell-not-found error kind
  And no process of "C:\Windows\System32\bash.exe" or "wsl.exe" was started during the call
```

```gherkin
@windows-gitbash
Scenario: C001-TS-0542 — Git Bash is used when the WSL launcher comes first on PATH
  Given no Git Bash path option is set and "C:\Windows\System32\bash.exe" is the first bash.exe on PATH
  And the standard Git for Windows is installed and its git.exe is on PATH
  When the model calls Bash with command "uname -s"
  Then the standard output in the tool result starts with "MINGW" or "MSYS"
```

```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0564 — A configured path naming the WSL app-execution alias as "<path>" gives the shell-not-found error
  Given the standard Git for Windows is installed and its git.exe is first on PATH
  And a file exists at "%LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe": the alias that the Windows CI image ships, or a stand-in file that the test creates there
  And the Git Bash path option is "<path>" with %LOCALAPPDATA% expanded to the runner's value
  When the model calls Bash with command "echo hi"
  Then the tool result is an error result of the shell-not-found error kind (ERR-TOOL-001)
  And the error result names the expanded "<path>" as the only location searched
  And no process of that bash.exe, of "wsl.exe" or of "C:\Program Files\Git\bin\bash.exe" was started during the call

  Examples:
    | path                                            |
    | %LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe   |
    | %LOCALAPPDATA%\microsoft\windowsapps\BASH.EXE   |
```
The second row differs only in letter case, which the case rule of C001-IF-011 §6 ignores on
Windows (C001-IF-012 §9 "Never-used locations"; Q-wslalias-01, questions-log Round 12, "Ban the
alias too").

### C001-REQ-0523 — Report a missing shell as a typed error
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the Bash tool finds no shell for a Bash call, including when the configured Git Bash path names no existing file or names a `bash.exe` that C001-REQ-0522 excludes, THEN THE Bash tool SHALL return an error result that carries the shell-not-found error kind and names the locations searched.
- **Rationale:** Q-winshell-01 (typed "shell not found" error on Windows without Git Bash); constitution Principle 5 (typed errors). Tool failures do not fail the query (F-14, C001-US-0109). Kind `shell_not_found`, code ERR-TOOL-001 ([errors.md](../../50-interfaces/errors.md) §2; `ToolErrorKind`, C001-IF-002); text in C001-IF-012 §9. With a configured path, the location searched is that path (C001-REQ-0520). C001-REQ-0522 excludes the WSL launcher and, since Q-wslalias-01 (10-spec questions-log Round 12), its app-execution alias.
- **Stories:** C001-US-0505, C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0523.1

#### C001-AC-0523.1 — No shell gives an error result with the shell-not-found kind and the locations searched
```gherkin
@windows-no-gitbash
Scenario: C001-TS-0543 — Windows without Git Bash
  Given no Git Bash path option is set and Git for Windows is not installed
  And the mocked model client ends the turn with a text reply after the tool result
  When the model calls Bash with command "echo hi"
  Then the tool result is an error result of the shell-not-found error kind (ERR-TOOL-001)
  And the error result names the git.exe lookup on PATH and "C:\Program Files\Git\bin\bash.exe" as the locations searched
  And the query ends with a result message of subtype success
```

```gherkin
@unix
Scenario: C001-TS-0544 — Linux or macOS without bash
  Given the runtime process's SHELL is /bin/sh and its PATH names only a directory that holds no bash
  When the model calls Bash with command "echo hi"
  Then the tool result is an error result of the shell-not-found error kind
  And the error result names the SHELL value and the PATH lookup of bash as the locations searched
```

### C001-REQ-0524 — Warn at start when Git Bash is missing
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHEN a query starts with the Bash tool available and no Git Bash found per C001-REQ-0520 and C001-REQ-0521, THE runtime SHALL emit a warning diagnostic that names the missing Git Bash and the Git Bash path option.
- **Rationale:** Q-winshell-01; diagnostics channel C001-US-0111. The developer learns of the gap before the model calls the tool.
- **Stories:** C001-US-0505
- **Priority:** Should
- **Acceptance:** C001-AC-0524.1

#### C001-AC-0524.1 — On Windows, a query that offers Bash without a Git Bash warns at start
```gherkin
@windows-no-gitbash
Scenario: C001-TS-0545 — Warning at query start
  Given no Git Bash path option is set and Git for Windows is not installed
  And the query options select no tools explicitly
  When the query starts
  Then the diagnostics sink receives a warning that names the missing Git Bash and the Git Bash path option
  And the warning arrives before the first Messages API request
```

```gherkin
Scenario Outline: C001-TS-0546 — No warning when Bash is not offered or Git Bash is found
  Given <condition>
  When the query starts
  Then the diagnostics sink receives no warning about Git Bash

  @windows-no-gitbash
  Examples: Bash not offered
    | condition                                                                 |
    | Git for Windows is not installed and the tool selection excludes Bash     |

  @windows-gitbash
  Examples: Git Bash found
    | condition                                                                 |
    | the standard Git for Windows is installed and Bash is in the tool set     |
```

### C001-REQ-0525 — Treat Windows and Git Bash path forms as one directory
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL treat a directory written in Windows form (`C:\dir`), the same directory written in the Git Bash drive form (`/c/dir`), and the same directory shown by Git Bash under one of its own mount points (for example `/tmp/dir`) while it is the shell's current directory at the end of a command, as one directory when it applies C001-REQ-0510 to C001-REQ-0513.
- **Rationale:** NFR-D-07 (the working-directory rules of C001-US-0502 hold on Windows); Git Bash shows directories in its own path forms. A directory under one of Git Bash's mount points is shown in that mount form, not in drive form: Git for Windows mounts `/tmp` by default on the user's temporary directory, and its installation directories appear as `/`, `/usr` and `/mingw64`. C001-IF-012 §9 has the directory report give the shell's final directory in its Windows form, so such a directory is judged as the directory it denotes, inside or outside the working directories, and not as a bad report (critic CR-25). A working directory under `%TEMP%` therefore keeps its carry-over. Report content that a command writes into the file itself is mapped only from the drive form: a mount form such as `/tmp/dir` or `/usr/bin` written there names no Windows directory and stays a bad report (C001-REQ-0512; C001-IF-012 §9 step 3).
- **Stories:** C001-US-0505, C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0525.1

#### C001-AC-0525.1 — Windows and Git Bash forms of one directory count as the same directory
```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0547 — Directory rules with both path forms
  Given W is "C:\work\proj", holding the directory "sub"
  When the model calls Bash with command "<command>" in W, followed by a Bash call "pwd"
  Then the second call prints "<next>"
  And the first tool result <notice>

  Examples:
    | command                  | next              | notice                                                           |
    | cd /c/work/proj/sub      | /c/work/proj/sub  | does not contain "Shell cwd was reset"                           |
    | cd 'C:\work\proj\sub'    | /c/work/proj/sub  | does not contain "Shell cwd was reset"                           |
    | cd /c/work               | /c/work/proj      | ends with "Shell cwd was reset to " followed by the working directory |
```

```gherkin
@windows-gitbash
Scenario Outline: C001-TS-0569 — A working directory under %TEMP%, which Git Bash shows under /tmp: <case>
  Given W is a fresh directory under the user's temporary directory (%TEMP%), holding the directory "sub"
  And Git Bash's "pwd" started in W prints a path that starts with "/tmp/"
  And the session's current directory is W
  When the model calls Bash with command "<command>", followed by a Bash call "pwd -W"
  Then the second call prints the Windows form, with "/" separators, of <next>
  And the first tool result <notice>

  Examples:
    | case                                         | command                                                              | next  | notice                                                  |
    | cd into a subdirectory carries over          | cd sub                                                               | W/sub | does not contain "Shell cwd was reset"                  |
    | pwd alone keeps W                            | pwd                                                                  | W     | does not contain "Shell cwd was reset"                  |
    | a mount-form report written by the command   | printf '/tmp/%s/sub' "${PWD##*/}" > "$OXIGENT_CWD_FILE"; exit 0      | W     | ends with "Shell cwd was reset to " followed by W       |
```
The epilogue writes the final directory in its Windows form (C001-IF-012 §9, `pwd -W`), so a
directory under the `/tmp` mount carries over like any directory inside W and never resets
(C001-REQ-0525; critic CR-25). Report content that the command writes itself is mapped only from
the drive form: the mount form of the last row names no Windows directory and is a bad report
(C001-REQ-0512, C001-REQ-0513). The second Given checks the mount precondition on the runner.

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
