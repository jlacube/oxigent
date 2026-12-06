---
id: "C001-IF-004"
artifact: spec/interface
change: "CHG-001"
phase: 10-spec
status: draft
kind: CLI
---
# C001-IF-004 — `oxigent` CLI contract

Binary `oxigent` of the cli crate (C001-COMP-015), built only on C001-IF-001 and C001-IF-002
(C001-NFR-013). Flag set: C001-DEC-010 basic flags plus the interactive flag and the bypass opt-in
flag. Every other RC-44 flag is later.

## Synopsis
```text
oxigent [OPTIONS] [PROMPT]

  -o, --output-format <FORMAT>        text (default) | json | jsonl
  -m, --model <MODEL>                 model alias or ID
      --permission-mode <MODE>        default | acceptEdits | dontAsk | bypassPermissions
      --allow-bypass-permissions      bypass opt-in; required with --permission-mode bypassPermissions
      --allowed-tools <RULE>          allow rule; repeatable, one rule per occurrence
      --disallowed-tools <RULE>       deny rule; repeatable, one rule per occurrence
      --max-turns <N>                 model requests per turn, N >= 1
  -C, --cwd <DIR>                     working directory of the session
  -c, --continue                      continue the most recent session of the working directory
  -r, --resume <SESSION_ID>           resume the session with this ID
  -i, --interactive                   keep a line-based conversation open after PROMPT
  -h, --help                          print help and exit 0
  -V, --version                       print "oxigent <version>" and exit 0

Environment:
  ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, ANTHROPIC_BASE_URL   read by the SDK (C001-REQ-0203, C001-REQ-0204)
  HTTPS_PROXY, HTTP_PROXY, NO_PROXY                             read by the SDK: model requests always, WebFetch page requests only with the opt-in (C001-IF-014 §2, C001-IF-012 §10)
  OXIGENT_GIT_BASH_PATH                                         Git Bash path on Windows, when non-empty (C001-REQ-1241)
  OXIGENT_WEBFETCH_PROXY                                        WebFetch proxy opt-in, when non-empty (C001-REQ-1247)
```

Flag values are case-sensitive. `--continue` and `--resume` exclude each other (usage error).
`<SESSION_ID>` is passed to the SDK unchanged; a value that is not a UUID or names no session gives
exit code 3 (C001-REQ-1229). `PROMPT` that is empty or white space only is a usage error
(C001-REQ-1235). The usage checks of "Exit codes" code 2 all run before any SDK call.

**Rule values** follow C001-IF-011 §2. The app checks each one before any SDK call and passes it
unchanged to the option of its flag (C001-REQ-1224, C001-REQ-1235; Q-clistarrule-01, answered by
P-01 in Round 21 of the 10-spec questions log):

| Flag | Value | Outcome |
|---|---|---|
| `--allowed-tools` | the tool-name part (the text before the first `(`, or the whole value without one) contains `*` | not parsed; passed to `allowed_tools`, where the SDK ignores the allow rule and emits warning ERR-DIAG-005 (C001-REQ-0720, C001-IF-011 §2 "Star check before the grammar"); the app writes it as `warning: <message>` and the run goes on; the warning does not change the exit code. So `*`, `Web*` and `Web*(x` give that warning, never a usage error |
| `--allowed-tools` | any other value | parsed with `PermissionRule::from_str`; a value that does not parse is a usage error (ERR-CLI-001) |
| `--disallowed-tools` | every value | parsed with `PermissionRule::from_str`, because deny rules have no star check; a value that does not parse is a usage error (ERR-CLI-001). `*` parses and denies every tool (C001-REQ-0719); `Web*` is a usage error |

The app's star test is the test of C001-IF-011 §2 applied to the same text, and every other value
meets the same grammar before the SDK sees it, so the SDK never refuses a rule flag's value with
ERR-CFG-011 (exit code 3).

## Commands
| Command | Arguments / options | Effect | Requirements |
|---|---|---|---|
| `oxigent PROMPT` | any option except `-i` | Single-turn run: `Client::connect`, one `send`, `close` after the result, exit; a `Client` rather than `query()` so that Ctrl+C can interrupt the turn | C001-REQ-1201 |
| `oxigent` (stdin is a terminal) | any option | Line-based conversation on a `Client`: each non-blank line is the next user message; a line typed while a turn runs is queued as a later turn (see "Terminal input") | C001-REQ-1209, C001-REQ-1212, C001-REQ-1243 |
| `oxigent -i PROMPT` | any option | PROMPT is the first turn, then a line-based conversation in the same session | C001-REQ-1210 |
| `oxigent` (stdin not a terminal) | any option except `-i` | Reads stdin to its end; the text is the prompt of a single-turn run; text of white space only, or none, is a usage error | C001-REQ-1236, C001-REQ-1235 |
| `oxigent PROMPT` (stdin not a terminal, non-empty) | any option except `-i` | User message = stdin text, a blank line, PROMPT | C001-REQ-1237 |
| `oxigent PROMPT` (stdin not a terminal, empty) | any option except `-i` | PROMPT alone | C001-REQ-1237 |
| any form with `-i` while stdin is not a terminal | — | Usage error | C001-REQ-1235 |
| any form | `-m` | `OptionsBuilder::model` | C001-REQ-1221 |
| any form | `--permission-mode`, `--allow-bypass-permissions` | `permission_mode`, `allow_bypass_permissions`; `bypassPermissions` without the opt-in flag is a usage error | C001-REQ-1222, C001-REQ-1223 |
| any form | `--allowed-tools`, `--disallowed-tools` | `allowed_tools`, `disallowed_tools`; value checks under "Rule values" (Synopsis) | C001-REQ-1224, C001-REQ-0720 |
| any form | `--max-turns` | `max_turns` | C001-REQ-1225 |
| any form | `-C` | `cwd` | C001-REQ-1226 |
| any form | `-c` | `continue_session(true)` and `require_existing_session(true)` | C001-REQ-1227, C001-REQ-1229 |
| any form | `-r` | `resume(id)`; the session runs in the working directory recorded in its transcript, and a different `-C` directory or current directory only produces a warning (C001-IF-001 §10) | C001-REQ-1228, C001-REQ-1229, C001-REQ-0929, C001-REQ-0930 |

Options set on every run (C001-REQ-1203, C001-REQ-1204, C001-REQ-0810): `system_prompt(SystemPrompt::preset())`,
`setting_sources([User, Project, Local])` (the saved-permission layer comes with `Local`),
`git_bash_path` from `OXIGENT_GIT_BASH_PATH` when that variable is set to a non-empty value, used
as given with no fallback to discovery (C001-REQ-1241, C001-REQ-0520), `web_fetch_via_proxy(true)`
when `OXIGENT_WEBFETCH_PROXY` is set to a non-empty value (C001-REQ-1247, C001-REQ-0629;
Q-proxycli-01, answered by P-01 in Round 9), a diagnostic sink that writes warnings to standard
error, a permission handler (below) and a trust handler (below). Both environment variables were
chosen over a flag or a settings key so that the flag set stays that of C001-DEC-010.

**WebFetch proxy opt-in** (C001-REQ-1247). Any non-empty value of `OXIGENT_WEBFETCH_PROXY` gives
the opt-in; the app does not interpret the value, and the value names no proxy. The proxy comes
from `HTTPS_PROXY` or `HTTP_PROXY`, `NO_PROXY` excludes hosts, and a page request through a proxy
keeps only the literal-host checks (C001-IF-001 §7, C001-IF-012 §10). Unset or empty: the app does
not set the option, so page requests connect directly and keep the resolved-address check
(C001-REQ-0628). The SDK itself reads no environment variable for the opt-in.

**Terminal is attached:** `std::io::stdin().is_terminal() && std::io::stderr().is_terminal()`.

**Terminal input** (C001-REQ-1209, C001-REQ-1243 to C001-REQ-1245; Q-typeahead-02, answered by
P-01 in Round 8). One reader owns standard input and routes each complete line by the app's state
at the moment the line is read:

| App state | The line becomes |
|---|---|
| waiting at the input prompt of a line-based conversation | the next user message; a blank line is ignored (C001-REQ-1212), `exit` closes (C001-REQ-1211) |
| a turn runs and no approval or trust prompt is shown | an entry of the type-ahead queue, in entry order; after the turn has ended, each entry is handled as if entered at the input prompt, one turn per line (C001-REQ-1243) |
| an approval or trust prompt is shown | the answer to that prompt; it is never queued and never sent as a message (C001-REQ-1245) |

Before an approval or trust prompt is written, in every mode with a terminal attached, the app
discards every queued typed-ahead line and every byte already waiting in the terminal's input
buffer (a partial line included; flushed through a safe API, C001-CON-16; C001-REQ-1244). The
prompt therefore reads only a line typed after it appeared, and a line typed ahead can never
approve, deny or trust.
When at least one queued line was discarded, the app writes
`warning: discarded <n> line(s) typed during the turn` (ERR-CLI-009) before the prompt. Lines typed
after the answer, while the same turn still runs, are queued again.

Mechanism of the discard (C001-ADR-010; Q-mintty-01, answered by P-01 in Round 5 of the 20-plan
questions log):

- **Linux and macOS:** the reader's queued lines and buffered bytes are dropped, then the
  terminal's input queue is flushed (`tcflush` with `TCIFLUSH` on standard input), which also
  removes a partial line held by the line discipline.
- **Windows console:** while a turn runs, the stdin reader keeps no cooked console read pending,
  so a line typed during the turn stays in the console input buffer; when the turn ends without a
  prompt, those lines are read one by one and handled as queued entries (C001-REQ-1243). Before a
  prompt, the buffer is drained at event level: console input records are read from `CONIN$`
  until none is pending, and each Enter key-down among them counts as one discarded line for
  ERR-CLI-009. The drain also removes a partial line typed while no read was pending (C001-T-003
  probe under a pseudo console, `docs/dependencies.md`).
- **Best effort:** the terminal flush or drain can fail, for example under Git Bash's mintty
  without a pseudo console, where standard input is an MSYS pseudo terminal and every console call
  fails. The app then still drops its own queued lines and buffered bytes, writes the ERR-CLI-009
  notice for them, and shows the prompt: a failed flush neither fails nor skips the prompt. A
  partial line held by the pseudo-terminal layer can survive into the prompt's answer (residual
  risk, architecture.md §6.1).

**Permission handler** (C001-REQ-1214 to C001-REQ-1217, C001-REQ-1233, C001-REQ-1246). With a
terminal attached, it discards typed-ahead input (above) and writes to standard error, in this
layout:

```text
Tool: <tool name>
Input:
<tool input as indented JSON>
Saved for this folder if you answer a:
  <one line per entry of the updates that allow always saves>
Allow? [y] once, [n] deny, [a] always:
```

The two "Saved" parts and the `[a]` choice appear only when `[a]` is offered: `suggestions` is not
empty and the app can show every one of them. Each entry is written as one line: `AddRules` →
`add <allow|ask|deny> rule <rule>` per rule, with the directory suffix below where it applies;
`ReplaceRules` → one line `replace saved <behavior> rules with <rule>, <rule>, …`, or
`… with nothing`; `RemoveRules` → `remove <behavior> rule <rule>` per rule; `SetMode` →
`set mode <mode>`; `AddDirectories` → `add working directory <absolute path>` per directory;
`RemoveDirectories` → `remove working directory <absolute path>` per directory.

**Directory suffix** (C001-REQ-0737, C001-REQ-1246; critic CR-22). A Read or Edit rule that names a
directory also matches every path below it (C001-IF-011 §3), so an `add … rule` line whose rule is
a Read or Edit rule naming a directory that exists at the time of the prompt ends with
` (this directory and everything in it)`, for example
`add allow rule Read(//home/u/src) (this directory and everything in it)`. The app finds the path
by removing the `\` escapes of C001-IF-011 §9 and resolving the prefix: the path after `//`; the
session's working directory (init message `cwd`) joined with the path after `/`; the home
directory joined with the path after `~/`. A pattern of another form, or with an unescaped
wildcard, gets no suffix; the SDK never suggests one (C001-IF-011 §9).

A suggestion of a kind the app cannot show (a later variant of the `#[non_exhaustive]` enum)
withdraws the `[a]` choice, so allow always never saves an update the user has not seen. The SDK suggests only `AddRules` naming the call's
own target (C001-IF-011 §9), never a parent directory. The handler then reads one line: `y` →
`PermissionDecision::allow()`; `a` (only when offered) → `allow_with_updates` with exactly the
shown suggestions, each destination set to `Local`; `n`, end of input or any other answer →
`deny("denied by the user")`. Without a terminal: `deny("no terminal is available for approval")`.
Prompts, approval and trust alike, are serialised: one at a time.

**Trust handler** (C001-REQ-1218 to C001-REQ-1220). The SDK calls it only when no trust option is
set, the trust record does not hold the folder and a loaded project file holds a sensitive key
(C001-REQ-0830, C001-IF-001 §9); the app loads both `.claude/settings.json` and
`.claude/settings.local.json`, so either counts. It asks at most once per run. With a terminal
attached, it discards typed-ahead input (above) and writes to standard error the folder path, the
sensitive keys found and the prompt `Trust this folder? [y/N]:`, then reads one line: `y` →
`TrustAnswer::TrustAndRemember` (the SDK adds the folder to the trust record, C001-REQ-0826);
anything else, end of input included → `TrustAnswer::DoNotTrust`, which is never recorded, so the
next run in that folder asks again (C001-REQ-1219, Q-trustno-01). Without a terminal:
`TrustAnswer::DoNotTrust`, not recorded (C001-REQ-1220; Q-trustcli-01, confirmed by P-01 in
Round 8). The handler, rather than `trust_decision(false)`, carries the no-terminal decision
because a trust option decides before the trust record (C001-REQ-0825): a folder the user trusted
earlier stays trusted in unattended runs, and the app never reads the trust record itself
(C001-DEC-004, C001-NFR-013).

**Escaping of untrusted text** (C001-REQ-1242). Every value the app writes to standard error is
escaped before it is written; only the app's own fixed texts (below) are not. The values are:

| Where | Escaped values |
|---|---|
| Approval prompt | the tool name, the tool input, the rule texts and directories of the shown updates |
| Trust prompt | the folder path, the sensitive key names |
| `warning:` lines | the whole diagnostic message (it inserts file paths, settings key names, rule texts, model names and error texts, for example ERR-DIAG-001 and ERR-DIAG-006) and the whole content of an informational message |
| `error:` lines of an error result | the terminal reason or subtype, each entry of `errors`, each line of `result` (the text is split at its line breaks first) |
| `error:` lines of an SDK error | the `Display` text (it holds paths, rule texts and session IDs) |

The app's own fixed texts (labels, prompt questions, `warning: `, `error: `, the directory suffix of
the permission handler and the restore sequence of "Terminal state") are written as they are. In
CHG-001 only built-in tool names reach the approval prompt, because a call of an unavailable
tool ends before the permission engine (C001-REQ-0316); the tool-name entry guards custom tools of
later versions. Escape form: every control character (U+0000 to U+001F, U+007F to U+009F) and every
bidirectional formatting character (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) is
replaced by the visible escape `\u{<hex>}` (lowercase hexadecimal, no leading zeros, the form of
Rust's `char::escape_unicode`, for example `\u{1b}`, `\u{202e}`). A line feed is kept only where
this layout starts a new line: between the lines of a `result` text in an error report (the text
is split at each line feed, and a carriage return right before it is dropped) and in the
indentation of the serialised tool input. Every other line feed, for example one inside a
diagnostic message or an `errors` entry, is escaped as `\u{a}`, so each value stays on its line.
The tool input is first serialised as indented JSON; the escape then applies to the characters of
its strings and keys, where the serialiser already writes U+0000 to U+001F as `\n`, `\t` or
`\u00XX`, so the line breaks and indentation of the layout stay. The escape changes only
the displayed text: the permission engine, the handler answer, the saved updates and the trust
record use the original values. Standard output is never escaped: it carries data for scripts
(C001-REQ-1208); the terminal state it can leave is reset before prompts (next section).

**Terminal state** (architecture.md §6.1, asset "The user's approval decision"; C001-REQ-1248,
C001-REQ-1214, C001-REQ-1218). Result text comes from the model, which file or web content can steer, and reaches
standard output unescaped (C001-REQ-1202, C001-REQ-1242). Its control sequences could leave the
terminal in a state that hides or distorts a later prompt: concealed or same-colour text, a
redefined colour palette, a line-drawing character set, a one-line scroll region in which the
prompt lines overwrite each other, or autowrap turned off so that a long command is cut at the
right margin. The app therefore records, for the run, whether any character it has written to
standard output is a control character other than line feed (U+000A) and horizontal tab
(U+0009), that is one of U+0000 to U+0008, U+000B to U+001F and U+007F to U+009F. In the `json`
and `jsonl` formats only U+007F to U+009F can occur, because the JSON serialiser writes the others
as escapes. Once that holds, and while standard error is a terminal, the app writes the restore
sequence below to standard error:

1. before each later approval or trust prompt: after the typed-ahead input is discarded and
   before the first line of the prompt, the ERR-CLI-009 notice included;
2. each time a line-based conversation then returns to the input prompt;
3. before the app exits, whatever its exit code.

Restore sequence, written in this order (ESC is U+001B, SI is U+000F, ST is ESC followed by `\`;
the spaces in the table only separate the bytes and are not written):

| Bytes | Effect |
|---|---|
| `ESC 7`, `ESC [ r`, `ESC 8` | scroll region set to the whole screen (DECSTBM); the cursor position is saved before and restored after (DECSC, DECRC), because DECSTBM moves the cursor |
| `ESC [ 0 m` | graphic rendition reset: colours, concealed, reverse video and every other attribute (SGR 0) |
| `ESC ( B`, SI | character set G0 set to US-ASCII and selected |
| `ESC [ 4 l` | replace mode (IRM reset) |
| `ESC [ ? 7 h` | autowrap on (DECAWM) |
| `ESC [ ? 25 h` | cursor visible (DECTCEM) |
| `ESC ] 8 ; ; ST` | an open hyperlink closed (OSC 8) |
| `ESC ] 104 ST`, `ESC ] 110 ST`, `ESC ] 111 ST` | colour palette, default foreground colour and default background colour reset (OSC 104, OSC 110, OSC 111) |

- The sequence is one of the app's fixed texts and is not escaped. A run whose standard output
  holds no such control character writes no restore sequence, so its standard error holds no
  raw ESC from this section. 20-plan may add sequences to the list but not remove any.
- A terminal ignores a sequence it does not support. On Windows the console interprets control
  sequences only while virtual terminal processing is on for its screen buffer, which standard
  output and standard error share; the app writes the sequence only while that mode is on, read
  through a safe API (C001-CON-16), because with the mode off the result text cannot set terminal
  state either. The mode is read from the standard-error handle (C001-ADR-010):
  - query succeeds, `ENABLE_VIRTUAL_TERMINAL_PROCESSING` (0x0004) set: the terminal interprets
    control sequences;
  - query succeeds, the flag clear: it does not, and no restore sequence is written;
  - query fails while standard error is a terminal (`is_terminal()` true), for example under Git
    Bash's mintty without a pseudo console, where the handle is an MSYS pseudo terminal: the
    terminal counts as interpreting control sequences, and the restore sequence is written
    (Q-mintty-01, answered by P-01 in Round 5 of the 20-plan questions log).

  The app never changes the console mode.
- Standard output is unchanged: the result text stays the data scripts receive.
- Not reset (residual risk, architecture.md §6.1): a window title, a clipboard write (OSC 52), a
  cleared or scrolled screen, and terminal-specific sequences outside the list. Replies that a terminal sends to queries in the result text land in the
  terminal's input buffer: a prompt never reads them, because the app discards that buffer before
  each prompt (C001-REQ-1244), but at the input prompt they can become part of the next line.

**Signals.** SIGINT (Ctrl+C): while a turn runs, `Client::interrupt`; a single-turn run then
exits 130, a line-based conversation waits for the next line; at the input prompt of a
line-based conversation, `Client::close` and exit 0 (C001-REQ-1211, C001-REQ-1239, C001-REQ-1240).
SIGTERM on Linux and macOS, Ctrl+Break on Windows: cancel the running query, then exit 143
(C001-REQ-1234). End of input or a line `exit` at the input prompt: close and exit 0
(C001-REQ-1211).

**Piped input** is read as UTF-8 up to 10 485 760 bytes; more is an error before any model request
(C001-REQ-1238).

## Exit codes
| Code | Meaning |
|---|---|
| 0 | Success: single-turn run ended with a result whose `is_error` is false; line-based conversation ended by end of input, `exit` or Ctrl+C at the prompt; `--help`, `--version` |
| 1 | Failed run: the single-turn run ended with a result whose `is_error` is true (C001-REQ-1231), except a run interrupted with Ctrl+C (130) or ended by a termination signal (143) |
| 2 | Usage error, before any model request: unknown flag, invalid flag value, a rule value that does not parse (an `--allowed-tools` value with `*` in its tool-name part is passed on instead, see "Rule values"), `--continue` with `--resume`, `bypassPermissions` without `--allow-bypass-permissions` (ERR-CLI-001, ERR-CLI-002); `PROMPT` empty or white space only; no `PROMPT` while standard input is not a terminal and holds only white space or nothing; `-i` while standard input is not a terminal (ERR-CLI-005) (C001-REQ-1223, C001-REQ-1235) |
| 3 | The app ended because of an SDK error before or during a run: missing credential, no session to continue or resume, session in use, invalid configuration, storage failure, piped input above 10 MiB (C001-REQ-1205, C001-REQ-1229, C001-REQ-1238) |
| 130 | Single-turn run interrupted with Ctrl+C; the interrupted turn's result is recorded (C001-REQ-1239) |
| 143 | Termination signal: SIGTERM, or Ctrl+Break on Windows (C001-REQ-1234) |

## Output
- **Standard output** carries only results (C001-REQ-1208):
  - `text` (default): for each turn whose result has `is_error` false, the `result` text followed
    by a newline (C001-REQ-1202). A result with `is_error` true writes nothing to standard output;
    it is reported on standard error only.
  - `json`: for each turn, error results included, one line holding the turn's result message as
    one JSON object, schema C001-IF-005: `result` for subtype `success`, `errors` for an error
    subtype (C001-REQ-1206). A single-turn run writes exactly one line.
  - `jsonl`: every message of the run, one JSON object per line in production order, schema
    C001-IF-006 (C001-REQ-1207). Lines end with `\n`; output is flushed after each line.
- **Standard error** carries prompts, warnings and errors in every output format (C001-REQ-1232):
  - diagnostics at level `Warning` and above: `warning: <message>`;
  - informational messages (for example withheld keys, C001-REQ-0833): `warning: <content>`;
  - a turn result with `is_error` true (ERR-CLI-006; C001-REQ-1213, C001-REQ-1232): the line
    `error: <terminal_reason>`, or `error: <subtype>` when the result has no terminal reason, then
    each entry of `errors` (error subtype) or each line of `result` (subtype `success`, terminal
    reason `api_error`, C001-REQ-0225) on its own line, indented by two spaces;
  - an SDK error: `error: <Display text> (<code>)` with the code of [errors.md](errors.md); for
    `ERR-AUTH-001` the text names the accepted credential sources (C001-REQ-1205);
  - a usage error: the message of ERR-CLI-001, ERR-CLI-002 or ERR-CLI-005;
  - the type-ahead notice of ERR-CLI-009 (see "Terminal input").
- Every value on a standard error line, prompts included, is escaped; only the app's own fixed
  texts are written as they are (see "Escaping of untrusted text").
- The app writes no colour codes or other control sequences of its own to standard error; the
  restore sequence of "Terminal state" is the only one. It is written only to a terminal, and only
  after standard output has received a control character other than line feed and tab.
