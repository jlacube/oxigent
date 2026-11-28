---
id: "C001-CAP-05"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Bash tool"
---
# C001-CAP-05 — Acceptance criteria and scenarios

Requirements: [requirements.md](requirements.md). Test conventions, valid unless a scenario states
otherwise:

- The query runs with the mocked model client, which requests the Bash call named in the When step
  and records the tool result the runtime sends back.
- `W` is a fresh temporary directory and the working directory of the query; `W/sub` and
  `W/other` are directories inside it.
- An allow rule `Bash` in the query options lets the permission engine allow the call.
- Untagged scenarios run on every job of the CI matrix (C001-NFR-015): Linux, macOS, and Windows
  with Git for Windows' Bash. On Windows, directories printed by `pwd` are compared per
  C001-REQ-0525.
- Tags: `@unix` = Linux and macOS jobs only; `@windows-gitbash` = Windows job with Git for Windows
  installed; `@windows-no-gitbash` = the second Windows job without Git for Windows
  (C001-NFR-015); `@slow` = real waits of 2 minutes or more, run in the scheduled CI job, not on
  every pull request; `@oracle` = needs the opt-in Claude Code oracle (C001-DEC-003), not part of
  the default CI run, and the parity notes (DOD-G-07) record any difference from Claude Code
  2.1.332; `@case-insensitive-fs` = jobs whose temporary directory lies on a case-insensitive
  file system (macOS default volume, Windows); `@assumption` = the scenario checks behaviour that
  a requirement marks `[ASSUMPTION: Q-…]`, to revisit when the question is answered.

## C001-REQ-0501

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

## C001-REQ-0502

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

## C001-REQ-0503

#### C001-AC-0503.1 — No timeout in the call means 120 000 ms
```gherkin
@slow
Scenario: C001-TS-0506 — Default timeout
  When the model calls Bash with command "sleep 125" and no timeout
  Then the tool result is an error result that states the timeout 120000 ms
  And the tool result arrives between 120 and 124 seconds after the call
```

## C001-REQ-0504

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

## C001-REQ-0505

#### C001-AC-0505.1 — A timed-out command gives an error result with the timeout and the output so far
```gherkin
Scenario: C001-TS-0510 — Timeout after partial output
  When the model calls Bash with command "echo started; sleep 30" and timeout 2000
  Then the tool result is an error result that states the timeout 2000 ms
  And the tool result contains "started"
  And no process of the command's process tree exists when the tool result arrives
```

## C001-REQ-0506

#### C001-AC-0506.1 — A non-zero exit marks the result as an error, except exit code 1 of the listed commands
```gherkin
Scenario Outline: C001-TS-0511 — Non-zero exit codes that mark an error
  Given the file "W/file.txt" contains "alpha\n"
  When the model calls Bash with command "<command>"
  Then the tool result is an error result of kind command_failed that holds the exit code <code>

  Examples:
    | command                     | code |
    | exit 2                      | 2    |
    | false                       | 1    |
    | grep zzz missing.txt        | 2    |
    | true; grep zzz file.txt     | 1    |
    | cat file.txt \| grep zzz    | 1    |
```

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
```
The `rg` row runs where `rg` is installed on the CI image; the `find` row needs a `find` that
exits with 1 for a missing start directory (GNU find and BSD find both do).

## C001-REQ-0507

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

## C001-REQ-0508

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

## C001-REQ-0509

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

## C001-REQ-0510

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

## C001-REQ-0511

#### C001-AC-0511.1 — After a non-zero exit, the next command starts where the failed one started
```gherkin
Scenario Outline: C001-TS-0519 — A failed command does not move the directory
  Given the session's previous Bash command was "<command>", started in <start>, with exit code <code>
  When the model calls Bash with command "pwd"
  Then the standard output in the tool result is <start>

  Examples:
    | command                 | start | code |
    | cd sub && exit 4        | W     | 4    |
    | cd ../other && false    | W/sub | 1    |
```

```gherkin
@oracle
Scenario: C001-TS-0520 — Compare the directory after a failed command with Claude Code
  When the runtime and Claude Code 2.1.332 each run "cd sub && exit 4" in W and then "pwd"
  Then the parity notes record both printed directories
```

## C001-REQ-0512

#### C001-AC-0512.1 — A command that ends outside every workspace directory resets the next start to the working directory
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

## C001-REQ-0513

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

## C001-REQ-0514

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

## C001-REQ-0515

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

## C001-REQ-0516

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

## C001-REQ-0517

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

## C001-REQ-0526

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
@assumption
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

## C001-REQ-0518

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

## C001-REQ-0519

#### C001-AC-0519.1 — On Windows, commands run with Git for Windows' bash.exe
```gherkin
@windows-gitbash
Scenario: C001-TS-0536 — The shell on Windows is Git Bash
  When the model calls Bash with command "uname -s"
  Then the standard output in the tool result starts with "MINGW" or "MSYS"
```

## C001-REQ-0520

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
@windows-gitbash @assumption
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

## C001-REQ-0521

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

## C001-REQ-0522

#### C001-AC-0522.1 — The bash.exe of the Windows system directory is never used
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

## C001-REQ-0523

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

## C001-REQ-0524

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

## C001-REQ-0525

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

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-0501 | TS-0501 | TS-0502 | n/a: no limit in the rule; output limits are C001-REQ-0322 | TS-0511 | TS-0504 | TS-0503 | n/a |
| C001-REQ-0502 | TS-0505 | TS-0505 | n/a: end-of-file on the first read has no boundary | n/a: the empty input cannot fail | n/a | n/a | TS-0505 |
| C001-REQ-0503 | TS-0506 | n/a: one default | TS-0506 | TS-0506 | n/a | n/a | n/a: the timeout itself bounds misuse |
| C001-REQ-0504 | TS-0507 | TS-0509 | TS-0508 | TS-0507 | n/a | n/a | TS-0508 |
| C001-REQ-0505 | TS-0510 | n/a: one outcome | n/a: timeout values are C001-REQ-0503 and C001-REQ-0504 | TS-0510 | n/a | n/a | n/a: termination is C001-REQ-0518 |
| C001-REQ-0506 | TS-0512 | TS-0512 | TS-0511 | TS-0511 | n/a | n/a | TS-0511 |
| C001-REQ-0507 | TS-0513 | TS-0513 | n/a: no limit | TS-0544 | n/a | n/a | n/a: SHELL is the user's own environment |
| C001-REQ-0508 | TS-0514 | TS-0515 | n/a: no limit | n/a: the requirement states no behaviour for a failing start-up file | n/a | n/a | n/a: start-up files are the user's own configuration |
| C001-REQ-0509 | TS-0516 | TS-0516 | n/a: no limit | n/a: a missing working directory fails the query start (C001-REQ-0147) | n/a | n/a | n/a: no input |
| C001-REQ-0510 | TS-0517 | TS-0518, TS-0548 | TS-0547, TS-0549 | n/a: failure cases are C001-REQ-0511 and C001-REQ-0512 | n/a | n/a | TS-0522, TS-0550 |
| C001-REQ-0511 | TS-0519 | TS-0520 | TS-0519 | TS-0519 | n/a | n/a | n/a: the start directory was already inside the workspace |
| C001-REQ-0512 | TS-0521 | TS-0521 | TS-0547 | TS-0521 | n/a | n/a | TS-0522, TS-0550 |
| C001-REQ-0513 | TS-0523 | TS-0547 | TS-0524 | n/a: the notice cannot fail | n/a | n/a | TS-0522 |
| C001-REQ-0514 | TS-0525 | TS-0525 | n/a: no limit | n/a: the rule cannot fail | n/a | n/a | n/a: changes are discarded |
| C001-REQ-0515 | TS-0526 | TS-0527, TS-0556 | TS-0527 | n/a: the overlay cannot fail | TS-0528 | n/a | TS-0529, TS-0530, TS-0556 |
| C001-REQ-0516 | TS-0531 | TS-0531 | n/a: no limit | n/a: removing an absent variable has no effect | n/a | n/a | n/a: removal only narrows the environment |
| C001-REQ-0517 | TS-0532 | n/a: one option | TS-0533 | n/a: the requirement states no failure | n/a | n/a | n/a: the option only narrows the environment |
| C001-REQ-0526 | TS-0553 | TS-0553 | TS-0555 | TS-0553, TS-0554 | n/a | n/a | TS-0554 |
| C001-REQ-0518 | TS-0534 | TS-0534 | TS-0551 | n/a: the requirement states no failure | n/a | n/a | TS-0535, TS-0551 |
| C001-REQ-0519 | TS-0536 | n/a: one shell | n/a: no limit | TS-0543 | n/a | n/a | TS-0542 |
| C001-REQ-0520 | TS-0537 | n/a: one option | TS-0552 | TS-0538, TS-0552 | n/a | n/a | TS-0552 |
| C001-REQ-0521 | TS-0539 | TS-0540 | TS-0540 | TS-0543 | n/a | n/a | n/a: PATH is the user's own environment |
| C001-REQ-0522 | TS-0541 | TS-0542 | TS-0552 | TS-0541, TS-0552 | n/a | n/a | TS-0541, TS-0552 |
| C001-REQ-0523 | TS-0543 | TS-0544 | TS-0552 | TS-0543, TS-0538, TS-0552 | n/a | n/a | n/a: no shell runs |
| C001-REQ-0524 | TS-0545 | TS-0546 | n/a: no limit | n/a: the warning is the failure report | n/a | n/a | n/a: no input |
| C001-REQ-0525 | TS-0547 | TS-0547 | TS-0547 | n/a: the rule cannot fail | n/a | n/a | TS-0522 |

Column notes:

- **authorization** `n/a`: the requirement acts after the permission engine and its Bash command
  analysis have allowed the call (C001-US-0703, C001-US-0704, tested in C001-CAP-07); TS-0504
  shows the gate and TS-0528 the trust gate of shared settings.
- **concurrency/idempotency** `n/a`: Bash calls are mutating and run one at a time
  (C001-REQ-0319); each command runs in a new process (TS-0503).
- **abuse** `n/a` in the C001-REQ-0501 row: Bash rules are not a security boundary (RK-6); misuse
  through compound commands, wrappers, assignments and redirections is C001-REQ-0727 to
  C001-REQ-0736.
