---
id: "C001-CAP-05"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Bash tool"
---
# C001-CAP-05 — Requirements

Stories: [stories.md](stories.md). Every command passes the permission engine and its Bash command
analysis before it starts (C001-US-0703, C001-US-0704); Bash rules are not a security boundary
(RK-6, threat model in the architecture step). Inline output limits and spill files for Bash
results belong to C001-US-0305. Parity notes (DOD-G-07) record every **Parity** line below against
`@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007, C001-DEC-008).
Terms used below (Bash tool, Git Bash, Git Bash path option, process tree, final directory,
effective `env` entries, empty base environment, shell-not-found error kind, console of the
runtime process) belong in
`40-domain/glossary-delta.md`; working directory and added directory follow C001-CAP-07.

## Running a command (C001-US-0501)

### C001-REQ-0501 — Run a command and return its output and exit code
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a Bash call, THE Bash tool SHALL run the call's `command` in a new non-interactive shell process and return the command's standard output, standard error and exit code in the tool result.
- **Rationale:** RC-16 (one process per command, non-interactive shell); F-13 `BashInput`.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0501.1

### C001-REQ-0502 — Give commands an empty standard input
- **Pattern:** ubiquitous
- **Statement:** THE Bash tool SHALL connect the standard input of each command to an empty input that reports end-of-file on the first read.
- **Rationale:** RC-16 (non-interactive shell); a command that waits for keyboard input ends instead of blocking the turn until the timeout.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0502.1

### C001-REQ-0503 — Apply the default timeout
- **Pattern:** event-driven
- **Statement:** WHEN a Bash call gives no `timeout`, THE Bash tool SHALL apply a timeout of 120 000 ms to the command.
- **Rationale:** RC-16 (default 2 minutes).
- **Parity:** Claude Code's `BASH_DEFAULT_TIMEOUT_MS` environment override is not read in CHG-001.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0503.1

### C001-REQ-0504 — Apply the requested timeout up to the maximum
- **Pattern:** event-driven
- **Statement:** WHEN a Bash call gives a `timeout` in milliseconds, THE Bash tool SHALL apply the smaller of that value and 600 000 ms to the command.
- **Rationale:** RC-16 (the model passes `timeout`; maximum 10 minutes).
- **Parity:** Claude Code's `BASH_MAX_TIMEOUT_MS` environment override is not read in CHG-001. RC-16 does not state how Claude Code treats a value above the maximum; the opt-in differential oracle (C001-DEC-003) checks it.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0504.1

### C001-REQ-0505 — End a timed-out command with an error result
- **Pattern:** event-driven
- **Statement:** WHEN the timeout of a running command elapses, THE Bash tool SHALL return an error result that states the timeout in milliseconds and contains the output the command produced before it was terminated.
- **Rationale:** RC-16 (timeouts); background shells are later (RC-17), so this slice ends the command; the process tree is terminated per C001-REQ-0518.
- **Parity:** Claude Code 2.1.332 moves a timed-out foreground command to the background instead of killing it, unless the command starts with `sleep` (RC-16). CHG-001 terminates it. Moving it to the background is additive once background shells (RC-17) are delivered (constitution Principle 6).
- **Stories:** C001-US-0501, C001-US-0504
- **Priority:** Must
- **Acceptance:** C001-AC-0505.1

### C001-REQ-0506 — Mark a failing command as an error
- **Pattern:** unwanted-behaviour
- **Statement:** IF a command exits with a non-zero exit code, THEN THE Bash tool SHALL mark the tool result as an error, except when the exit code is 1 and the first command word of the command, after leading variable assignments and wrapper commands are removed per C001-IF-011 §4.3 and a leading `env` without options is removed together with its `NAME=value` assignments, is `grep`, `rg`, `egrep`, `fgrep`, `find`, `diff`, `test` or `[`, or is `git` followed by the argument `diff` or `grep`.
- **Rationale:** RC-16 (exit code 1 counts as a valid result only for the listed commands). "Starts with" is decided on the first subcommand (C001-IF-011 §4.2) as C001-IF-012 §9 states, so `cat f | grep x` is decided on `cat` and `timeout 5 grep x f` on `grep`. Error kind `command_failed` (ERR-TOOL-019). The `env` removal: Q-envexit-01 (10-spec questions-log Round 18, defect D-010), so `env FOO=1 diff a b` is decided on `diff`, while `env -i diff a b` keeps `env` as its command word. It applies to this exit-code rule only; the permission analysis keeps `env` as the command name (C001-IF-011 §4.3 unchanged; procedure in C001-IF-012 §9).
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0506.1

### C001-REQ-0507 — Select the shell on Linux and macOS
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Linux or macOS, THE Bash tool SHALL run commands with the shell named by the runtime process's `SHELL` environment variable when that shell is bash or zsh, and with the bash found on `PATH` otherwise.
- **Rationale:** RC-16 (the non-interactive shell sources `~/.bashrc` or `~/.zshrc`, so it is bash or zsh). Windows is C001-REQ-0519 to C001-REQ-0522.
- **Stories:** C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0507.1

### C001-REQ-0508 — Make start-up file definitions available
- **Pattern:** ubiquitous
- **Statement:** THE Bash tool SHALL make the aliases, functions and shell options defined in the user's `~/.bashrc` (bash) or `~/.zshrc` (zsh) available to each command.
- **Rationale:** RC-16 (sources `~/.bashrc` or `~/.zshrc` for aliases, functions and options).
- **Stories:** C001-US-0501
- **Priority:** Should
- **Acceptance:** C001-AC-0508.1

## Working directory between commands (C001-US-0502)

### C001-REQ-0509 — Start in the working directory of the query
- **Pattern:** event-driven
- **Statement:** WHEN the first Bash command of a query or of a `Client` session runs, THE Bash tool SHALL start it in the working directory of the query.
- **Rationale:** RC-16; the working directory is the `cwd` option (F-09, C001-US-0110).
- **Stories:** C001-US-0501, C001-US-0502
- **Priority:** Must
- **Acceptance:** C001-AC-0509.1

### C001-REQ-0510 — Carry a directory change over after success
- **Pattern:** event-driven
- **Statement:** WHEN a command exits with code 0 and its final directory is inside the working directory or an added directory, THE Bash tool SHALL start the next command of the session in that final directory, where the final directory is the directory that the command's report file (C001-IF-012 §9) names when the command's process has exited, taken as its physical path with symbolic links resolved, and "inside" is decided against the physical paths of the working directories with the letter-case sensitivity of the file system.
- **Rationale:** RC-16 (the working directory carries over only from a command that exits 0 and ends inside the project or an added directory). Added directories come from the options (C001-US-0110) and settings (RC-26). The report file is a per-command temporary file whose path the command receives in the environment variable of C001-IF-001 §11; it is read after the process has exited (C001-IF-012 §9). It replaces file descriptor 3, which needed `unsafe` code on Unix (C001-CON-16) and was unreliable with Git Bash (Q-bashcwd-01, 20-plan questions-log Round 4; C001-ADR-003). Comparing physical paths on both sides keeps a working directory reached through a link (for example `/tmp` on macOS) from resetting every command and stops a command from leaving the workspace through a link. Path rules: C001-REQ-0738 with Q-pathnorm-01 and Q-pathnorm-02 (questions-log Round 7); C001-IF-011 §8. No directory report (nothing at the path of the report file, a regular file of zero bytes, or a terminated command): C001-REQ-0527; anything else at that path that names no existing directory by an absolute path: C001-REQ-0512 (Q-bashcwdbad-01); a start directory that no longer exists: C001-REQ-0531; clean-up, variable and simultaneous commands: C001-REQ-0528 to C001-REQ-0530.
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0510.1

### C001-REQ-0511 — Do not carry a directory change over after failure
- **Pattern:** event-driven
- **Statement:** WHEN a command exits with a non-zero code and its final directory, taken from its report file and decided as in C001-REQ-0510, is inside the working directory or an added directory, THE Bash tool SHALL start the next command of the session in the directory in which the failed command started.
- **Rationale:** RC-16 (carry-over only after exit code 0). Report file of C001-IF-012 §9 (Q-bashcwd-01).
- **Open items:** RC-16 states the carry-over rule, not the directory used after a failure; the opt-in differential oracle (C001-DEC-003) checks this reading and the parity notes record any difference.
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0511.1

### C001-REQ-0512 — Reset the directory when a command leaves the workspace or reports no valid directory
- **Pattern:** unwanted-behaviour
- **Statement:** IF the path of the report file (C001-IF-012 §9) of a command that C001-REQ-0527 does not cover holds a regular file whose content names a final directory outside the working directory and outside every added directory, compared as in C001-REQ-0510 (physical paths, letter-case sensitivity of the file system), or holds anything other than a readable regular file whose content names an existing directory by an absolute path, a symbolic link, a directory and a FIFO included, THEN THE Bash tool SHALL start the next command of the session in the working directory of the query.
- **Rationale:** RC-16 (otherwise the directory resets); C001-US-0502 (stay inside the workspace). A directory reached through a symbolic link that points outside the working directories counts as outside (Q-pathnorm-01, C001-REQ-0738). The rule applies to whatever directory the report file names, also one that the command wrote into the file itself (Q-bashcwd-01; C001-IF-012 §9). Content that is not an absolute path of an existing directory in the form of C001-IF-012 §9 step 3 is handled like a directory outside the working directories, whatever the exit code (Q-bashcwdbad-01, 10-spec questions-log Round 13, "Reset with notice"). The path is judged as C001-IF-012 §9 step 3 judges it, without following a symbolic link: a link (also one to an empty file or to a file that names a directory), a directory, a FIFO or another file that is not a regular file, and a regular file that cannot be read, are bad reports. A command that puts such an object in place of the file therefore can neither block the read nor point it at another file (critic CR-27). C001-REQ-0527 decides first, so nothing at the path, a regular file of zero bytes or a terminated command never causes a reset.
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0512.1

### C001-REQ-0513 — Report a directory reset
- **Pattern:** event-driven
- **Statement:** WHEN the Bash tool resets the directory per C001-REQ-0512 or C001-REQ-0531, THE Bash tool SHALL append the notice `Shell cwd was reset to <dir>`, with `<dir>` the working directory of the query, to the tool result of the command whose report file caused the reset under C001-REQ-0512, or of the command that it started in the working directory under C001-REQ-0531.
- **Rationale:** RC-16 (`Shell cwd was reset to <dir>` note). The notice also follows a report file whose content names no existing directory by an absolute path (Q-bashcwdbad-01, 10-spec questions-log Round 13, "Reset with notice") and a start directory that no longer exists (Q-bashcwdgone-01, 10-spec questions-log Round 15, "Reset with notice"). A tool result carries the notice once, also when both causes apply to one command (C001-IF-012 §9, start-directory check). A command that leaves no directory report gets no notice, because its directory is kept, not reset (C001-REQ-0527; Q-bashcwdnone-01, 10-spec questions-log Round 11).
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0513.1

### C001-REQ-0514 — Do not keep environment changes between commands
- **Pattern:** event-driven
- **Statement:** WHEN a command sets, exports or unsets an environment variable, THE Bash tool SHALL start the next command of the session without that change.
- **Rationale:** RC-16 (environment variables do not persist).
- **Parity:** Claude Code's persistence through `CLAUDE_ENV_FILE` or a SessionStart hook is not ported (hooks are RC-36, later).
- **Stories:** C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0514.1

## Directory reports and abnormal ends (C001-US-0506)

### C001-REQ-0527 — Keep the start directory when a command leaves no directory report
- **Pattern:** unwanted-behaviour
- **Statement:** IF a command leaves no directory report, nothing existing at the path of its report file (C001-IF-012 §9), inspected without following a symbolic link, or a regular file of zero bytes existing there when the command's process has exited, or the Bash tool having terminated the command's process tree (C001-REQ-0518), THEN THE Bash tool SHALL start the next command of the session in the directory in which that command started, without appending a notice to the command's tool result.
- **Rationale:** Open sub-case O-1 of `20-plan/10-strategy.md` §4.2, decided by P-01 in Q-bashcwdnone-01 (10-spec questions-log Round 11, "Unchanged, no notice"): the reference keeps the last known directory for `cd sub && exit 0`. The three cases are the "no report" cases 1 and 2 of C001-IF-012 §9 step 3: nothing at the path, a regular file of zero bytes, and a command that ended before the shell wrote the report. The last is observed as a process tree that the Bash tool terminated on a timeout, an interrupt or a cancellation; the file is then ignored whatever it holds. A shell that ends before writing the report in another way (`exit`, `exec`, a crash) leaves the file empty, unless the command wrote to the file itself, in which case C001-REQ-0510 to C001-REQ-0512 decide on what it wrote. The path is judged as in C001-IF-012 §9 step 3, without following a symbolic link: a link at the path is never "empty", even when it points at an empty file or at nothing, and like a directory, a FIFO or an unreadable file it is a bad report under C001-REQ-0512 (critic CR-27). Any other content of the file is a report: a valid one (C001-REQ-0510, C001-REQ-0511) or one that resets with the notice (C001-REQ-0512, C001-REQ-0513; Q-bashcwdbad-01, 10-spec questions-log Round 13), so the two cases do not overlap. The rule holds whatever the exit code. When the kept directory no longer exists at the next command's start, C001-REQ-0531 decides. Report file per Q-bashcwd-01.
- **Stories:** C001-US-0506
- **Priority:** Should
- **Acceptance:** C001-AC-0527.1

### C001-REQ-0531 — Start in the working directory when the start directory no longer exists, or return an error when that is gone too
- **Pattern:** unwanted-behaviour
- **Statement:** IF the directory in which a Bash command of a session is to start, selected per C001-REQ-0509 to C001-REQ-0512 or C001-REQ-0527, is not an existing directory when that command starts, THEN THE Bash tool SHALL start that command in the working directory of the query when that working directory is an existing directory at that moment, and otherwise return, without running the command, an error result that carries the not-found error kind and names the working directory of the query.
- **Rationale:** Q-bashcwdgone-01 (10-spec questions-log Round 15, "Reset with notice"; critic CR-26). A command can delete the directory it runs in (`rm -rf "$PWD"`, or `make distclean` run from a build directory). It then leaves no directory report, so C001-REQ-0527 keeps the deleted directory; another process can delete it too. Without this rule every later Bash call of the session would fail to start, and the model could not leave the directory, because no command would run. The outcome matches a bad report (Q-bashcwdbad-01): the command runs in the working directory and its tool result carries the notice of C001-REQ-0513. The check runs when the command starts (C001-IF-012 §9). When the working directory of the query is not an existing directory either, the call returns the error and the command is not run (Q-bashwdgone-01, 10-spec questions-log Round 16, "Error, command not run"); error kind `not_found` (ERR-TOOL-009). That error result carries no notice, because no command started in the working directory (C001-REQ-0513). No command ran, so the start directory stays as selected, and every later Bash call fails the same way until the working directory exists again. The query does not end and the other tools stay usable; C001-REQ-0147 checks the directories only when the options are built. The working directory is checked only after the start directory is found missing, the scope of Q-bashwdgone-01. The list of selecting requirements includes C001-REQ-0509 and C001-REQ-0512, whose start directory is the working directory itself, so a working directory deleted before any command of the session gives the same error.
- **Stories:** C001-US-0506
- **Priority:** Should
- **Acceptance:** C001-AC-0531.1

### C001-REQ-0528 — Remove the report file of every call
- **Pattern:** event-driven
- **Statement:** WHEN a Bash call ends, whether its command exited, timed out, was interrupted or cancelled, or failed to start, THE Bash tool SHALL remove the report file (C001-IF-012 §9) that it created for that call before it reports the call as ended.
- **Rationale:** Q-bashcwd-01 (one temporary file per command); without clean-up the files would pile up in the temporary directory over long sessions. The process tree is terminated first (C001-REQ-0518), so no process of the command can still write to the file. When the runtime process itself is killed, no clean-up runs; C001-RISK-023 records that residual case. A start directory that no longer exists no longer makes a command fail to start (C001-REQ-0531).
- **Stories:** C001-US-0506, C001-US-0504
- **Priority:** Should
- **Acceptance:** C001-AC-0528.1

### C001-REQ-0529 — Keep the report variable out of reach of env entries
- **Pattern:** event-driven
- **Statement:** WHEN the Bash tool starts a command, THE Bash tool SHALL give the command the environment variable of C001-IF-001 §11 set to the path of that command's own report file, whatever value or removal the runtime process's environment, the `env` option or the `env` settings key would give that variable.
- **Rationale:** Q-bashcwd-01 (20-plan questions-log Round 4; C001-T-100 Targets: an `env` option or `env` settings entry naming the variable cannot redirect the file). A redirected path would let configuration move the session's directory or make the runtime read a file it did not create. This is the one exception to the environment overlay of C001-REQ-0515 to C001-REQ-0517, the empty base environment included; the variable name is fixed in C001-IF-001 §11.
- **Stories:** C001-US-0506, C001-US-0503
- **Priority:** Should
- **Acceptance:** C001-AC-0529.1

### C001-REQ-0530 — Keep the reports of simultaneous commands apart
- **Pattern:** state-driven
- **Statement:** WHILE Bash commands of two or more sessions of one runtime process run at the same time, THE Bash tool SHALL decide the start directory of each session's next command from the report file of that session's own command only.
- **Rationale:** Q-bashcwd-01 (a per-command file, C001-IF-012 §9). The Bash calls of one session run one at a time (C001-REQ-0319), so simultaneous commands come from different queries or `Client` sessions in one process, which the in-process runtime allows (C001-CON-01).
- **Stories:** C001-US-0506
- **Priority:** Should
- **Acceptance:** C001-AC-0530.1

## Environment of tool subprocesses (C001-US-0503)

### C001-REQ-0515 — Overlay the configured environment on the inherited one
- **Pattern:** event-driven
- **Statement:** WHEN the Bash tool starts a command, THE Bash tool SHALL give it the environment of the runtime process overlaid with the effective `env` entries, where an entry of the `env` option replaces an entry of the `env` settings key with the same name.
- **Rationale:** F-09 (`env` applies to the environment of tool subprocesses, C001-DEC-005). The `env` settings key is loaded per the settings sources (C001-US-0801: the SDK loads no settings file unless the caller lists sources, Q-settingsdefault-01) and, from a shared project file, only after workspace trust (C001-DEC-009, C001-US-0805). Values are never logged (NFR-D-03).
- **Parity:** the TypeScript SDK replaces the child environment with `env`; the Python SDK merges it (F-09). CHG-001 merges, as Python does; the replace semantics stay reachable through C001-REQ-0517. The `env` option does not change the runtime's own authentication or model settings (C001-DEC-005: tool subprocesses only), although the key helper, which runs with this environment, receives it (C001-REQ-0207). The `env` settings key also feeds the runtime's environment-derived configuration, credentials and base URL included (C001-REQ-0815).
- **Stories:** C001-US-0503
- **Priority:** Must
- **Acceptance:** C001-AC-0515.1

### C001-REQ-0516 — Remove a variable through an empty entry
- **Pattern:** event-driven
- **Statement:** WHEN an entry of the `env` option names a variable without a value, THE Bash tool SHALL start commands without that variable.
- **Rationale:** F-09 (`Record<string, string | undefined>` in TypeScript: an undefined value removes the variable).
- **Stories:** C001-US-0503
- **Priority:** Should
- **Acceptance:** C001-AC-0516.1

### C001-REQ-0517 — Start from an empty environment on request
- **Pattern:** optional-feature
- **Statement:** WHERE the developer selects an empty base environment for tool subprocesses, THE Bash tool SHALL start commands with the effective `env` entries only.
- **Rationale:** F-09 (TypeScript replace semantics, kept as an opt-in capability under C001-DEC-008).
- **Stories:** C001-US-0503
- **Priority:** Could
- **Acceptance:** C001-AC-0517.1

### C001-REQ-0526 — Reject an env entry that no process can receive
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets an entry of the `env` option, with or without a value, whose variable name is empty or contains the character `=` or the NUL character, or whose value contains the NUL character, THEN THE SDK SHALL reject the options with a typed configuration error that names the variable without its value.
- **Rationale:** A process environment holds `name=value` strings that split at the first `=` and end at NUL, so such an entry cannot reach a command; checking the option moves the failure before the first model request instead of into every Bash call (constitution Principle 5; story C001-US-0110). Q-envname-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-020 ([errors.md](../../50-interfaces/errors.md) §1); the entries are those of `env` and `env_unset` (C001-IF-001 §11). Values are never logged (NFR-D-03). Entries of the `env` settings key follow the settings rules (C001-REQ-0817).
- **Stories:** C001-US-0503
- **Priority:** Must
- **Acceptance:** C001-AC-0526.1

## Stopping commands (C001-US-0504)

### C001-REQ-0518 — Terminate the whole process tree
- **Pattern:** event-driven
- **Statement:** WHEN the turn running a command is interrupted, the query running it is cancelled or the command's timeout elapses, THE Bash tool SHALL terminate every process of the command's process tree before it reports the call as ended.
- **Rationale:** RC-09 (process tree terminated on stop); RC-16 (timeouts). Process group with SIGTERM, 500 ms grace and SIGKILL on Unix, Job Object on Windows (C001-IF-012 §9, C001-COMP-016); the crate is chosen in 20-plan (C001-CON-16, C001-R-003 §G).
- **Open items:** a resumed session does not rerun a call that was running when the process died (RC-09); that rule belongs to C001-CAP-09.
- **Stories:** C001-US-0504
- **Priority:** Must
- **Acceptance:** C001-AC-0518.1

## Windows (C001-US-0505)

### C001-REQ-0519 — Run commands with Git Bash on Windows
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL run commands with the `bash.exe` of a Git for Windows installation.
- **Rationale:** Q-winshell-01 (Git Bash required on Windows); RC-16 (Claude Code uses Git Bash on Windows); NFR-D-07; RK-5.
- **Parity:** Claude Code 2.1.332 offers a PowerShell tool, automatic on Windows without Git Bash (RC-16). CHG-001 has no PowerShell tool; it is a later change (Q-winshell-01).
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0519.1

### C001-REQ-0532 — Keep commands off the console of the runtime process on Windows
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL start each command so that no process of the command's process tree is attached to the console of the runtime process.
- **Rationale:** Defect D-057, the outside cause found for defect D-052: Git Bash runs on the MSYS2 runtime, whose console thread reads the input records of the console it is attached to. Started attached to the console of the runtime process, it can take a key typed right after a Bash call, so the CLI app's next line read never ends (D-052). P-01 ruled on 2026-12-07 "Fix in repo: revise spec". The cause is inferred from the hang reports of D-057, not caught directly; a clean count of Windows runs after the change confirms it (D-057; the count is a 20-plan closing condition, Q-winconsole-02). Scope: Q-winconsole-01 (10-spec questions-log Round 53, "All three"): the runtime's other Git Bash starts follow the same rule, the key helper (C001-REQ-0242) and the session query (C001-REQ-0775); Q-d066-01 (Round 57, defect D-066) adds a fourth start, the OS-version lookup of the environment block (C001-REQ-1113). The rule covers the shell process and every process it starts, since a process inherits its parent's console. Unchanged: the empty standard input of C001-REQ-0502, the standard output, standard error and exit code returned per C001-REQ-0501, and the Job Object through which C001-REQ-0518 terminates the process tree (C001-IF-012 §9 "Process tree", C001-COMP-016). A runtime process without a console, such as a service, meets the rule as it is. A process of the command that attaches itself to that console through the Windows console API is outside the rule. The expected mechanism is the process creation flag `CREATE_NO_WINDOW`, which gives the shell a console of its own without a window; 20-plan fixes it (C001-IF-012 §9, C001-COMP-016).
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0532.1

### C001-REQ-0520 — Use a configured Git Bash path
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHERE a Git Bash path is set in the query options, THE Bash tool SHALL run commands only with the `bash.exe` at that path, without searching the locations of C001-REQ-0521.
- **Rationale:** Q-winshell-01; RC-16. Option `OptionsBuilder::git_bash_path` (C001-IF-001 §3, §11); the CLI app sets it from the `OXIGENT_GIT_BASH_PATH` environment variable (C001-REQ-1241; C001-IF-004). An explicit path is never replaced by another shell: a path that names no existing file, or names a `bash.exe` that C001-REQ-0522 excludes, gives the shell-not-found result of C001-REQ-0523 naming that path. Q-gitbashpath-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0520.1

### C001-REQ-0521 — Locate Git Bash when no path is configured
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHERE no Git Bash path is set, THE Bash tool SHALL use the `bash.exe` of the Git for Windows installation that contains the first `git.exe` on `PATH`, and otherwise `Git\bin\bash.exe` under the Program Files directory.
- **Rationale:** Q-winshell-01; RC-16. These are the locations of a standard Git for Windows installation.
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0521.1

### C001-REQ-0522 — Never use the WSL launcher or its app-execution alias
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL NOT run commands with the `bash.exe` of the Windows system directory or the `bash.exe` under `%LOCALAPPDATA%\Microsoft\WindowsApps`.
- **Rationale:** Q-winshell-01 (WSL rejected as a heavy dependency). Both start WSL, not Git Bash: the `bash.exe` in the Windows system directory is the WSL launcher, and the one under `%LOCALAPPDATA%\Microsoft\WindowsApps` is its app-execution alias, which the Windows CI image ships (found by C001-T-002; Q-wslalias-01, 10-spec questions-log Round 12, "Ban the alias too"). This holds for a configured Git Bash path too (C001-REQ-0520), which then gives the shell-not-found result of C001-REQ-0523. Discovery (C001-REQ-0521) does not reach the alias, which lies outside every Git installation. C001-IF-012 §9 names the directories `%SystemRoot%\System32` and `%LOCALAPPDATA%\Microsoft\WindowsApps`.
- **Stories:** C001-US-0505
- **Priority:** Must
- **Acceptance:** C001-AC-0522.1

### C001-REQ-0523 — Report a missing shell as a typed error
- **Pattern:** unwanted-behaviour
- **Statement:** IF the Bash tool finds no shell for a Bash call, including when the configured Git Bash path names no existing file or names a `bash.exe` that C001-REQ-0522 excludes, THEN THE Bash tool SHALL return an error result that carries the shell-not-found error kind and names the locations searched.
- **Rationale:** Q-winshell-01 (typed "shell not found" error on Windows without Git Bash); constitution Principle 5 (typed errors). Tool failures do not fail the query (F-14, C001-US-0109). Kind `shell_not_found`, code ERR-TOOL-001 ([errors.md](../../50-interfaces/errors.md) §2; `ToolErrorKind`, C001-IF-002); text in C001-IF-012 §9. With a configured path, the location searched is that path (C001-REQ-0520). C001-REQ-0522 excludes the WSL launcher and, since Q-wslalias-01 (10-spec questions-log Round 12), its app-execution alias.
- **Stories:** C001-US-0505, C001-US-0501
- **Priority:** Must
- **Acceptance:** C001-AC-0523.1

### C001-REQ-0524 — Warn at start when Git Bash is missing
- **Pattern:** complex
- **Statement:** WHILE the runtime runs on Windows, WHEN a query starts with the Bash tool available and no Git Bash found per C001-REQ-0520 and C001-REQ-0521, THE runtime SHALL emit a warning diagnostic that names the missing Git Bash and the Git Bash path option.
- **Rationale:** Q-winshell-01; diagnostics channel C001-US-0111. The developer learns of the gap before the model calls the tool.
- **Stories:** C001-US-0505
- **Priority:** Should
- **Acceptance:** C001-AC-0524.1

### C001-REQ-0525 — Treat Windows and Git Bash path forms as one directory
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE Bash tool SHALL treat a directory written in Windows form (`C:\dir`), the same directory written in the Git Bash drive form (`/c/dir`), and the same directory shown by Git Bash under one of its own mount points (for example `/tmp/dir`) while it is the shell's current directory at the end of a command, as one directory when it applies C001-REQ-0510 to C001-REQ-0513.
- **Rationale:** NFR-D-07 (the working-directory rules of C001-US-0502 hold on Windows); Git Bash shows directories in its own path forms. A directory under one of Git Bash's mount points is shown in that mount form, not in drive form: Git for Windows mounts `/tmp` by default on the user's temporary directory, and its installation directories appear as `/`, `/usr` and `/mingw64`. C001-IF-012 §9 has the directory report give the shell's final directory in its Windows form, so such a directory is judged as the directory it denotes, inside or outside the working directories, and not as a bad report (critic CR-25). A working directory under `%TEMP%` therefore keeps its carry-over. Report content that a command writes into the file itself is mapped only from the drive form: a mount form such as `/tmp/dir` or `/usr/bin` written there names no Windows directory and stays a bad report (C001-REQ-0512; C001-IF-012 §9 step 3).
- **Stories:** C001-US-0505, C001-US-0502
- **Priority:** Should
- **Acceptance:** C001-AC-0525.1
