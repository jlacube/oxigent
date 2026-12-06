---
id: "C001-CAP-12"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "CLI app"
---
# C001-CAP-12 — Acceptance criteria and scenarios

Test setup shared by every scenario of this file:

- Every scenario runs the release build of the `oxigent` binary as a child process. The
  environment sets `ANTHROPIC_BASE_URL` to a local **mock Messages API** that returns scripted
  responses and records every request, `ANTHROPIC_API_KEY` to `test-key`, and the home directory
  (`HOME`, `USERPROFILE`) to a fresh temporary directory `<home>`; the working directory is
  `<home>/repo` unless a scenario says otherwise.
- `<home>` is the canonical absolute path of that directory (C001-IF-010 §3: symbolic links
  resolved, so under `/private/var` on macOS, and without 8.3 short names on Windows). The harness
  sets `HOME`, `USERPROFILE` and the working directory in that form, and every `<home>`-based path
  in a step names that form: in a Given, in a tool call of the mock, in a settings file and in an
  expected value. A `<home>`-based path that a trust question, a trust record, a saved rule, an
  environment block or an error message is expected to hold is therefore the canonical absolute
  path that the app writes.
- After the responses scripted for a run of oxigent, and in a run that has none, the mock answers
  each further request of that run with the end_turn text "OK"; in a scenario with several runs,
  each run has its own script. A scenario that scripts the answer to every
  request (for example TS-1203, TS-1260) replaces this rule.
- Flags are named by function, as in `requirements.md`; their exact spelling comes from the
  interface step (C001-DEC-010). `oxigent "<text>"` means the binary started with that prompt
  argument.
- **With a terminal**: standard input and standard error are attached to a pseudo-terminal, and
  standard output is captured separately. **Without a terminal**: standard input is `/dev/null`
  (`NUL` on Windows) or a pipe and standard error is captured to a file.
- **Interrupt** means SIGINT on Linux and macOS and a CTRL_C_EVENT on Windows; **termination**
  means SIGTERM on Linux and macOS and a CTRL_BREAK_EVENT on Windows.
- `<U>` is the usage-error exit status and `<F>` the failed-run exit status of the interface step;
  scenarios check `<U>` ≠ `<F>` and both ≠ 0.
- "The **sleeper command**" is the Bash call `sh -c "sleep 60 & sleep 60 & wait"`, whose two
  child processes are checked by process ID (method of C001-NFR-002).
- Scenarios that observe WebFetch page requests run the binary with the connection-level test
  seam of C001-NFR-006 (20-plan fixes how a test build enables it): the test resolver answers host
  names under `example.test` with documentation addresses routed to a local **page server**, and
  the test connector records every connection attempt with its target address and host name. A
  **forwarding test proxy** is a local HTTP proxy that records each request and forwards it to the
  page server.
- Tags: `@windows-gitbash` and
  `@windows-no-gitbash` = the Windows CI jobs with and without Git for Windows (C001-NFR-015);
  `@unix` = Linux and macOS jobs only. Answers applied: Q-trustno-01 (C001-TS-1299),
  Q-typeahead-02 (C001-TS-1294, C001-TS-1295, C001-TS-1310 to C001-TS-1314, C001-TS-1324),
  Q-trustcli-01 (C001-TS-1319), Q-proxycli-01 (C001-TS-1322, C001-TS-1323), Q-clistarrule-01
  (C001-TS-1335, the last two rows of C001-TS-1282), Q-ts1331windows-01 (C001-TS-1331),
  Q-restorewindows-01 (C001-TS-1326 to C001-TS-1330, C001-TS-1333), Q-ctrlwindows-01
  (C001-TS-1301, C001-TS-1302, C001-TS-1320, C001-TS-1321), Q-resumecwd-01
  (C001-TS-1325; confirmed by P-01 in Q-assumptions-01, so no scenario rests on an assumption),
  Q-ts1289exit-01 (C001-TS-1289), Q-d049order-01 (C001-TS-1296, C001-TS-1333).
- Scenarios that need an approval prompt use a Bash command outside the read-only command set of
  C001-IF-011 §5 (for example `touch` or `rm`); `echo`, `pwd` and the other listed commands are
  approved without a prompt (C001-REQ-0733).
- "The **restore sequence**" is the byte sequence of the table in "Terminal state" of C001-IF-004,
  in its order and unescaped; scenarios find it by comparing the raw bytes of standard error. A
  "**control character that triggers it**" is one of U+0000 to U+0008, U+000B to U+001F and U+007F
  to U+009F. Unless a scenario says otherwise, the mock's texts hold no such character.

## C001-REQ-1201

#### C001-AC-1201.1 — A prompt argument runs one turn and the app exits

```gherkin
Scenario: C001-TS-1201 — One-shot prompt
  Given the mock answers the next request with the end_turn text "Hello."
  When the user runs oxigent "Say hello" without a terminal
  Then the mock receives exactly 1 request, whose last user message is "Say hello"
  And the process exits with status 0 after writing the result
```

```gherkin
Scenario: C001-TS-1202 — One-shot prompt with a tool call
  Given "<home>/repo/notes.txt" holds "buy milk"
  And the mock answers with a Read call for "notes.txt" and then with the end_turn text "Done."
  When the user runs oxigent "Read notes.txt" with the allowed-tools flag "Read" without a terminal
  Then the mock receives exactly 2 requests and the second one holds the tool result "buy milk"
  And the process exits with status 0
```

```gherkin
Scenario: C001-TS-1203 — Two one-shot runs in the same folder at the same time
  Given the mock answers every request with the end_turn text "OK"
  When the user starts oxigent "First" and oxigent "Second" with the output-format flag "json" at the same time in "<home>/repo"
  Then both processes exit with status 0
  And the two JSON results hold different session IDs
```

## C001-REQ-1202

#### C001-AC-1202.1 — The text format writes the result text and a newline of each turn whose result is not an error

```gherkin
Scenario: C001-TS-1204 — Default format is text
  Given the mock answers the next request with the end_turn text "Hello."
  When the user runs oxigent "Say hello" without an output-format flag
  Then standard output is exactly "Hello.\n"
```

```gherkin
Scenario: C001-TS-1205 — Each turn of a conversation writes its own line
  Given the mock answers the first turn with "Answer one" and the second turn with "Answer two"
  When the user enters "Question one" and then "Question two" in a line-based conversation with a terminal
  Then standard output holds "Answer one\n" followed by "Answer two\n"
```

```gherkin
Scenario: C001-TS-1206 — Multi-line result text is written unchanged
  Given the mock answers the next request with the end_turn text "line 1\nline 2  "
  When the user runs oxigent "Two lines please" with the output-format flag "text"
  Then standard output is exactly "line 1\nline 2  \n"
```

```gherkin
Scenario: C001-TS-1292 — An error result writes nothing to standard output
  Given the mock answers the next request with HTTP 400 "invalid_request_error" and the message "max_tokens too large"
  When the user runs oxigent "Say hello" with the output-format flag "text"
  Then standard output is empty
  And standard error holds a report that names "api_error" and the text "max_tokens too large"
  And the process exits with status <F>
```

## C001-REQ-1203

#### C001-AC-1203.1 — The app's queries use the preset system prompt

```gherkin
Scenario: C001-TS-1207 — Preset prompt in a one-shot run
  When the user runs oxigent "Say hello"
  Then the system prompt of the first request starts with the preset golden text of the running version
  And the system prompt ends with an environment block that states the working directory "<home>/repo"
```

```gherkin
Scenario: C001-TS-1208 — Preset prompt in a line-based conversation
  When the user enters "Hi" in a line-based conversation with a terminal
  Then the system prompt of the first request starts with the preset golden text of the running version
```

## C001-REQ-1204

#### C001-AC-1204.1 — The user, project, local and saved-permissions layers are loaded

```gherkin
Scenario Outline: C001-TS-1209 — An allow rule from each app layer applies
  Given <file> holds the allow rule "Bash(touch hi.txt)"
  And <precondition>
  And the mock answers with a Bash call "touch hi.txt" and then with the end_turn text "Done."
  When the user runs oxigent "Make hi.txt in the shell" without a terminal
  Then the Bash call runs and "<home>/repo/hi.txt" exists
  And the result lists no permission denial

  Examples:
    | file                                                   | precondition                                                            |
    | the user settings file under "<home>/.oxigent"          | no other settings file exists                                           |
    | "<home>/repo/.claude/settings.local.json"                | no other settings file exists and the trust record holds "<home>/repo"  |
    | the saved-permission file of "<home>/repo"               | no other settings file exists                                           |
    | "<home>/repo/.claude/settings.json"                      | the trust record holds "<home>/repo"                                    |
```
`touch hi.txt` is outside the read-only command set (C001-IF-011 §5), so only the allow rule
approves it; the allow rules of both `.claude` files apply only in a trusted folder (C001-IF-011
§1).

```gherkin
Scenario: C001-TS-1210 — Claude Code's user settings file is not loaded
  Given "<home>/.claude/settings.json" holds the allow rule "Bash(touch hi.txt)"
  And the mock answers with a Bash call "touch hi.txt" and then with the end_turn text "Done."
  When the user runs oxigent "Make hi.txt in the shell" without a terminal
  Then the Bash call does not run and "<home>/repo/hi.txt" does not exist
  And the result lists one permission denial for "Bash"
```

```gherkin
Scenario: C001-TS-1211 — An invalid user settings file is skipped with a warning
  Given the user settings file under "<home>/.oxigent" holds the text "{ not json"
  And the mock answers the next request with the end_turn text "Hello."
  When the user runs oxigent "Say hello"
  Then standard error holds a warning that names the user settings file
  And standard output is "Hello.\n" and the process exits with status 0
```

## C001-REQ-1205

#### C001-AC-1205.1 — A missing credential ends the run before any request

```gherkin
Scenario: C001-TS-1212 — No credential source available
  Given neither ANTHROPIC_API_KEY nor ANTHROPIC_AUTH_TOKEN is set and no settings file sets "apiKeyHelper"
  When the user runs oxigent "Say hello"
  Then standard error names "ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN" and "apiKeyHelper"
  And the process exits with a non-zero status
  And the mock receives no request
```

```gherkin
Scenario: C001-TS-1213 — A key helper in an untrusted project file is no credential source
  Given neither ANTHROPIC_API_KEY nor ANTHROPIC_AUTH_TOKEN is set
  And "<home>/repo/.claude/settings.json" sets "apiKeyHelper" to "echo k" and the trust record does not hold "<home>/repo"
  When the user runs oxigent "Say hello" without a terminal
  Then standard error names the accepted credential sources
  And the mock receives no request
```

## C001-REQ-1206

#### C001-AC-1206.1 — The json format writes one JSON object per turn

```gherkin
Scenario: C001-TS-1214 — One-shot run writes exactly one result object
  Given the mock answers the next request with the end_turn text "Hello." and usage of 10 input and 5 output tokens
  When the user runs oxigent "Say hello" with the output-format flag "json"
  Then standard output is exactly one line holding one JSON object
  And the object holds the result subtype "success", the error flag false, the terminal reason "completed", the result text "Hello.", a session ID, the usage, the per-model usage and the total cost in USD
```

```gherkin
Scenario: C001-TS-1215 — An API failure result is written as one object
  Given the mock answers the next request with HTTP 400 "invalid_request_error" and the message "max_tokens too large"
  When the user runs oxigent "Say hello" with the output-format flag "json"
  Then standard output is exactly one line holding one JSON object with the subtype "success", the error flag true, the terminal reason "api_error" and a result text that holds "max_tokens too large"
  And standard error also holds the report of that result
  And the process exits with status <F>
```

```gherkin
Scenario: C001-TS-1293 — An error subtype is written with its errors list
  Given the mock answers the next request with a response whose stop reason is "future_reason"
  When the user runs oxigent "Say hello" with the output-format flag "json"
  Then standard output is exactly one line holding one JSON object with the subtype "error_during_execution", the error flag true, an errors list naming "future_reason" and no result text
  And the object holds no terminal reason
```

```gherkin
Scenario: C001-TS-1216 — Each turn of a conversation writes one object with the same session ID
  Given the mock answers the first turn with "One" and the second turn with "Two"
  When the user enters "First" and then "Second" in a line-based conversation with a terminal and the output-format flag "json"
  Then standard output holds exactly 2 lines, each one JSON object
  And both objects hold the same session ID and the result texts "One" and "Two" in that order
```

```gherkin
Scenario: C001-TS-1217 — Result text with newlines and quotes stays on one line
  Given the mock answers the next request with the end_turn text "say \"hi\"\nand bye"
  When the user runs oxigent "Quote me" with the output-format flag "json"
  Then standard output is exactly one line
  And its result text decodes to "say \"hi\"\nand bye"
```

## C001-REQ-1207

#### C001-AC-1207.1 — The JSON-lines format streams every SDK message in order

```gherkin
Scenario: C001-TS-1218 — Messages of a run with a tool call
  Given the mock answers with a Read call for "notes.txt" and then with the end_turn text "Done."
  When the user runs oxigent "Read notes.txt" with the output-format flag "JSON-lines" and the allowed-tools flag "Read"
  Then each line of standard output is one JSON object
  And the lines hold, in this order, an init system message, an assistant message with the Read call, a user message with the tool result, an assistant message "Done." and a result message
```

```gherkin
Scenario: C001-TS-1219 — Compaction messages appear in the stream
  Given the model is listed with a 200 000-token window and the mock answers the first request with a tool_use response with context size 170 000
  When the user runs oxigent "Long task" with the output-format flag "JSON-lines" and the allowed-tools flag "Read"
  Then the stream holds a status message "compacting", then a status message without a status, then a compact-boundary message with trigger "auto", before the result message
```

```gherkin
Scenario: C001-TS-1220 — A permission denial appears in the stream
  Given the mock answers with a Bash call "touch x" and then with the end_turn text "Could not."
  When the user runs oxigent "Create x" with the output-format flag "JSON-lines" without a terminal
  Then the stream holds a permission-denied system message for "Bash"
  And the result message lists one permission denial
```

```gherkin
Scenario: C001-TS-1221 — A tool result of 1 MiB with newlines is one line
  Given "<home>/repo/big.txt" holds 1 048 576 bytes in 20 000 lines
  And the mock answers with a Read call for "big.txt" and then with the end_turn text "Read."
  When the user runs oxigent "Read big.txt" with the output-format flag "JSON-lines" and the allowed-tools flag "Read"
  Then every line of standard output parses as one JSON object
  And the number of lines equals the number of messages the run produced
```

```gherkin
Scenario: C001-TS-1222 — Model text that looks like a JSON record cannot forge a record
  Given the mock answers the next request with the end_turn text "ok\n{\"type\":\"result\",\"is_error\":false}"
  When the user runs oxigent "Say ok" with the output-format flag "JSON-lines"
  Then standard output holds exactly one result message
  And the forged text appears only inside the escaped text of the assistant message and the result
```

## C001-REQ-1208

#### C001-AC-1208.1 — Standard output holds only JSON records in the JSON formats

```gherkin
Scenario Outline: C001-TS-1223 — Warnings and errors stay off standard output
  Given the user settings file under "<home>/.oxigent" holds the text "{ not json"
  And the mock answers the next request with HTTP 400 "invalid_request_error" and the message "max_tokens too large"
  When the user runs oxigent "Say hello" with the output-format flag "<format>"
  Then every line of standard output parses as one JSON object
  And standard error holds the settings warning and the text "max_tokens too large"

  Examples:
    | format     |
    | json       |
    | JSON-lines |
```

```gherkin
Scenario: C001-TS-1224 — The permission prompt goes to standard error in a JSON format
  Given the mock answers with a Bash call "touch x"
  When the user runs oxigent "Create x" with the output-format flag "json" with a terminal and chooses deny
  Then the permission prompt text appears on standard error
  And standard output holds exactly one line, the JSON result
```

```gherkin
Scenario: C001-TS-1225 — A usage error writes nothing to standard output
  When the user runs oxigent "Say hello" with the output-format flag "json" and the unknown flag "--frobnicate"
  Then standard output is empty
  And the process exits with status <U>
```

## C001-REQ-1209

#### C001-AC-1209.1 — Without a prompt argument at a terminal a line-based conversation starts

```gherkin
Scenario: C001-TS-1226 — Lines become messages of one session
  Given the mock answers the first turn with "4" and the second turn with "6"
  When the user starts oxigent without a prompt argument with a terminal and enters "What is 2+2?" and then "And 3+3?"
  Then the mock receives a first request whose last user message is "What is 2+2?"
  And the request for the second turn holds "What is 2+2?", "4" and "And 3+3?"
```
Lines entered while a turn runs are C001-AC-1243.1; input around prompts is C001-AC-1244.1 and
C001-AC-1245.1.

## C001-REQ-1210

#### C001-AC-1210.1 — The interactive flag keeps the conversation open after the prompt argument

```gherkin
Scenario: C001-TS-1227 — Prompt argument then follow-up line
  Given the mock answers the first turn with "Started." and the second turn with "Continued."
  When the user runs oxigent "First task" with the interactive flag and a terminal, waits for "Started." and enters "Second task"
  Then the request for the second turn holds "First task", "Started." and "Second task"
  And the process is still running and waiting for input
```

```gherkin
Scenario: C001-TS-1228 — Without the interactive flag the app does not wait for input
  Given the mock answers the first turn with "Started."
  When the user runs oxigent "First task" with a terminal and without the interactive flag
  Then the process exits after writing "Started." without reading standard input
```

## C001-REQ-1211

#### C001-AC-1211.1 — End of input, the word exit or an interrupt at the input prompt ends the conversation

```gherkin
Scenario Outline: C001-TS-1229 — Ending the conversation at the input prompt
  Given a line-based conversation with a terminal whose first turn has ended with "Hello."
  When the user <action> while the app waits for input
  Then the process exits with status 0
  And the mock receives no further request

  Examples:
    | action                                   |
    | ends standard input (Ctrl+D)             |
    | enters the line "exit"                   |
    | sends an interrupt                       |
```

```gherkin
Scenario: C001-TS-1230 — A line that holds more than the word exit is a message
  Given a line-based conversation with a terminal that waits for input
  When the user enters the line "exit now"
  Then the mock receives a request whose last user message is "exit now"
  And the process keeps running
```

## C001-REQ-1212

#### C001-AC-1212.1 — Empty and white-space lines send nothing

```gherkin
Scenario Outline: C001-TS-1231 — Blank line is ignored
  Given a line-based conversation with a terminal that waits for input
  When the user enters the line "<line>"
  Then the mock receives no request
  And the app waits for the next line

  Examples:
    | line       |
    |            |
    | "   \t  "  |
```

```gherkin
Scenario: C001-TS-1232 — The next non-blank line is sent alone
  Given a line-based conversation in which the user has entered 3 blank lines
  When the user enters the line "Hi"
  Then the mock receives exactly one request, whose last user message is "Hi"
```

## C001-REQ-1213

#### C001-AC-1213.1 — A failed turn keeps the conversation open

```gherkin
Scenario: C001-TS-1233 — Error result then a successful follow-up
  Given the mock answers the first turn with HTTP 400 "invalid_request_error" and the second turn with "Recovered."
  When the user enters "First" and, after the error, "Try again" in a line-based conversation with a terminal
  Then standard error holds the error text of the first turn
  And the request for the second turn holds "First" and "Try again"
  And standard output holds "Recovered.\n"
```

## C001-REQ-1243

#### C001-AC-1243.1 — Lines entered while a turn runs and no prompt is shown become later turns, one per line, in entry order, unless an approval or trust prompt is shown before they are sent

```gherkin
Scenario: C001-TS-1294 — Lines typed while a turn runs become later turns in entry order
  Given a line-based conversation with a terminal, started with the allowed-tools flag "Bash(sleep *)", whose first turn "Q1" runs a Bash call "sleep 2"
  When the user enters "Q2" and then "Q3" while that Bash call runs
  Then no approval prompt is shown and no request of the first turn holds "Q2" or "Q3"
  And after the first result the mock receives a request for a second turn ending with the user message "Q2"
  And after the second result a request for a third turn ending with the user message "Q3"
```
The allow rule keeps the Bash call from reaching an approval prompt, which would discard the lines
(C001-REQ-1244, TS-1311).

```gherkin
Scenario: C001-TS-1295 — A typed-ahead "exit" ends the conversation after the running turn
  Given a line-based conversation with a terminal, started with the allowed-tools flag "Bash(sleep *)", whose first turn runs a Bash call "sleep 2"
  When the user enters "exit" while that Bash call runs
  Then the first turn ends with its result written to standard output
  And the mock receives no further request and the process exits with status 0
```

```gherkin
Scenario: C001-TS-1310 — A line typed after a prompt answer, while the same turn runs, is queued again
  Given a line-based conversation with a terminal, started with the allowed-tools flag "Bash(sleep *)", whose first turn "Q1" runs a Bash call "touch x" that needs approval and then a Bash call "sleep 2"
  When the user answers "n" at the approval prompt and enters "Q2" while "sleep 2" runs
  Then after the first result the mock receives a request for a second turn ending with the user message "Q2"
  And no request holds a user message "n"
```

```gherkin
Scenario: C001-TS-1324 — A line typed before a prompt of the running turn is discarded, a line typed after the answer is sent
  Given a line-based conversation with a terminal, started with the allowed-tools flag "Bash(sleep *)", whose first turn "Q1" runs a Bash call "sleep 2", then a Bash call "touch x" that needs approval, then a Bash call "sleep 2"
  When the user enters "Q2" while the first "sleep 2" runs, answers "n" at the approval prompt and enters "Q3" while the second "sleep 2" runs
  Then standard error holds "warning: discarded 1 line(s) typed during the turn" before the approval prompt
  And after the first result the mock receives a request for a second turn ending with the user message "Q3"
  And no request of the session holds a user message "Q2" or "n"
```
TS-1324 shows the "unless" clause of C001-REQ-1243 together with C001-REQ-1244: a line waiting to
be sent when the prompt appears is discarded; only lines entered after the prompt was answered
become later turns.

## C001-REQ-1214

#### C001-AC-1214.1 — With a terminal, the app shows the call and asks for a choice

```gherkin
Scenario: C001-TS-1234 — Prompt with a suggested permission update offers 3 choices
  Given the permission mode is "default" and the permission engine suggests the rule "Bash(rm -rf build)" for the call
  And the mock answers with a Bash call "rm -rf build"
  When the user runs oxigent "Clean the build" with a terminal
  Then standard error shows the tool name "Bash" and the input "rm -rf build"
  And the prompt offers allow once, deny and allow always
```

```gherkin
Scenario: C001-TS-1235 — Prompt without a suggestion withholds allow always
  Given the permission mode is "default" and the user settings file under "<home>/.oxigent" holds the ask rule "Bash(rm -rf build)", so the permission engine suggests no update for the call (C001-REQ-0772)
  And the mock answers with a Bash call "rm -rf build"
  When the user runs oxigent "Clean the build" with a terminal
  Then the prompt offers allow once and deny only
  And the prompt shows no line "Saved for this folder if you answer a:"
```

```gherkin
Scenario: C001-TS-1236 — A web call in acceptEdits mode reaches the prompt
  Given the permission-mode flag is "acceptEdits" and no rule allows WebFetch
  And the mock answers with a WebFetch call for "https://example.com"
  When the user runs oxigent "Fetch example.com" with a terminal
  Then standard error shows the tool name "WebFetch" and the URL "https://example.com" and asks for a choice
  And the connection-level test seam of C001-NFR-006 records no connection attempt for "example.com" before the user answers
```

```gherkin
Scenario: C001-TS-1296 — Concurrent approval requests are shown one at a time
  Given the permission mode is "default" and the files "<home>/outside/a.txt" holding "alpha" and "<home>/outside/b.txt" holding "beta" lie outside the working directories
  And the mock answers with one response holding a Read call on "<home>/outside/a.txt" and a Read call on "<home>/outside/b.txt"
  When the user runs oxigent "Read both files" with a terminal
  Then standard error shows the prompt for one of the two files and no prompt for the other file until that prompt is answered
  And after the user answers deny for the first prompt, standard error shows the prompt for the other file
  And after the user answers allow once, the next request holds an error tool result for the file of the first prompt and a tool result holding the text of the file of the second prompt, and no tool result holds the text of the first
```

Either file may be prompted first: concurrent approval requests are served in the order they arrive (C001-REQ-1214), and nothing orders their arrival (Q-d049order-01, D-049). The files lie under the run's home so that the scenario runs on every platform.

## C001-REQ-1215

#### C001-AC-1215.1 — Allow once allows this call only

```gherkin
Scenario: C001-TS-1237 — Allow once runs the call and asks again next time
  Given the permission mode is "default" and no rule allows Bash
  And the mock answers with a Bash call "touch one.txt", then a Bash call "touch one.txt", then the end_turn text "Done."
  When the user runs oxigent "Touch twice" with a terminal and chooses allow once at the first prompt
  Then the first Bash call runs and "<home>/repo/one.txt" exists
  And the second Bash call shows a new prompt
  And no saved-permission file exists under "<home>/.oxigent"
```

## C001-REQ-1216

#### C001-AC-1216.1 — Allow always saves the suggested rule for this project

```gherkin
Scenario: C001-TS-1238 — Allow always saves the rule and later runs do not ask
  Given the permission engine suggests the rule "Bash(npm test)" for the call
  And the mock answers with a Bash call "npm test"
  When the user runs oxigent "Run the tests" with a terminal and chooses allow always
  Then the Bash call runs
  And the saved-permission file of "<home>/repo" under "<home>/.oxigent" holds the allow rule "Bash(npm test)"
  And "<home>/repo/.claude/settings.local.json" does not exist
  And a later run of oxigent "Run the tests" in "<home>/repo" with a terminal, whose mock answers with a Bash call "npm test" and then with the end_turn text "Done.", runs "npm test" without a prompt
```

```gherkin
Scenario: C001-TS-1239 — A saved rule does not apply in another project
  Given the saved-permission file of "<home>/repo" holds the allow rule "Bash(npm test)" and the directory "<home>/other" exists
  And the mock answers with a Bash call "npm test"
  When the user runs oxigent "Run the tests" with a terminal in "<home>/other"
  Then the app shows the permission prompt for "npm test"
```

```gherkin
Scenario: C001-TS-1316 — Allow always for a read outside the folder saves the shown file rule, never a working directory
  Given "<home>/notes.txt" holds "N-1" and "<home>/other.txt" holds "O-1", both outside the working directory "<home>/repo"
  And the mock answers with a Read call on "<home>/notes.txt" and then with the end_turn text "Done."
  When the user runs oxigent "Read my notes" with a terminal and chooses allow always
  Then the approval prompt lists under "Saved for this folder if you answer a:" exactly the line "add allow rule Read(//<home>/notes.txt)"
  And no line of the prompt starts with "add working directory"
  And the saved-permission file of "<home>/repo" holds exactly the allow rule "Read(//<home>/notes.txt)" and no "additionalDirectories" entry
  And a later run of oxigent "Read the other file" in "<home>/repo" whose mock answers with a Read call on "<home>/other.txt" shows an approval prompt
```
The calls of TS-1316 and TS-1317 name canonical paths (`<home>` rule of the test setup above), so
the lexical and the resolved form of each path have the same text and the suggested update holds
one rule per path ("Both forms" of C001-IF-011 §9); "exactly the line" holds on every platform.

## C001-REQ-1246

#### C001-AC-1246.1 — When allow always is offered, the prompt shows each update that it would save

```gherkin
Scenario Outline: C001-TS-1317 — The prompt lists the update of <call>
  Given the permission mode is "default", no rule decides the call, and the mock answers with <call>
  And the directory "<home>/src" exists and "<home>/out.txt" does not exist
  When the user runs oxigent "Go" with a terminal
  Then the approval prompt shows the line "Saved for this folder if you answer a:", then the line "  <line>", then "Allow? [y] once, [n] deny, [a] always:"

  Examples:
    | call                                                  | line                                                                          |
    | a Bash call "npm test"                                | add allow rule Bash(npm test)                                                 |
    | a WebFetch call for "https://docs.example.test/a"     | add allow rule WebFetch(domain:docs.example.test)                             |
    | a Write call on "<home>/out.txt"                      | add allow rule Edit(//<home>/out.txt)                                         |
    | a Grep call for "TODO" on "<home>/src"                | add allow rule Read(//<home>/src) (this directory and everything in it)       |
```
The Grep row ends with the directory suffix of C001-IF-004 because "<home>/src" is an existing
directory and a Read rule naming a directory also matches every path below it (C001-IF-011 §3
"Directory patterns", C001-REQ-0737, C001-TS-0799). The Write row names a file that does not exist,
so its line has no suffix.

```gherkin
@unix
Scenario: C001-TS-1318 — The rule text of a shown update is escaped, the saved rule is not
  Given "<home>/a" followed by U+001B, "[2K" and "b.txt" is a file outside the working directory
  And the mock answers with a Read call on that file
  When the user runs oxigent "Read it" with a terminal and chooses allow always
  Then the update line of the prompt shows "\u{1b}" in place of U+001B and the bytes of the prompt hold no raw U+001B
  And the rule saved in the saved-permission file of "<home>/repo" names the path with the raw U+001B character
```
Withheld allow always (no suggestion, no "Saved" part) is C001-TS-1235.

## C001-REQ-1217

#### C001-AC-1217.1 — Deny refuses the call and says that the user denied it

```gherkin
Scenario: C001-TS-1240 — Deny keeps the file system unchanged and informs the model
  Given "<home>/repo/build" exists
  And the mock answers with a Bash call "rm -rf build" and then with the end_turn text "Understood."
  When the user runs oxigent "Clean the build" with a terminal and chooses deny
  Then "<home>/repo/build" still exists
  And the second request holds an error tool result whose text states that the user denied the call
  And the result lists one permission denial for "Bash"
```

## C001-REQ-1218

#### C001-AC-1218.1 — With a terminal, an untrusted folder with sensitive keys is asked about once, before the first request

```gherkin
Scenario Outline: C001-TS-1241 — Trust question for each sensitive key
  Given "<home>/repo/.claude/settings.json" holds the key <key> and the trust record does not hold "<home>/repo"
  When the user runs oxigent "Say hello" with a terminal
  Then standard error asks whether to trust "<home>/repo"
  And the mock has received no request when the question appears

  Examples:
    | key                                           |
    | "permissions.allow": ["Bash(make)"]           |
    | "permissions.defaultMode": "acceptEdits"      |
    | "permissions.additionalDirectories": ["/tmp"] |
    | "env": {"FOO": "bar"}                         |
    | "apiKeyHelper": "echo k"                      |
```

```gherkin
Scenario: C001-TS-1242 — No question without a sensitive key
  Given "<home>/repo/.claude/settings.json" holds only the key "model": "test-model-200k"
  When the user runs oxigent "Say hello" with a terminal
  Then standard error holds no trust question
  And the mock receives the first request
```

```gherkin
Scenario: C001-TS-1243 — No question for a folder already in the trust record
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and the trust record holds "<home>/repo"
  When the user runs oxigent "Say hello" with a terminal
  Then standard error holds no trust question
```

```gherkin
Scenario: C001-TS-1297 — A sensitive key in the local file alone raises the question
  Given "<home>/repo/.claude/settings.json" does not exist, "<home>/repo/.claude/settings.local.json" holds "env": {"FOO": "bar"} and the trust record does not hold "<home>/repo"
  When the user runs oxigent "Say hello" with a terminal
  Then standard error asks whether to trust "<home>/repo"
  And the mock has received no request when the question appears
```

```gherkin
Scenario: C001-TS-1298 — The question is asked at most once per run
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  When the user starts a line-based conversation with a terminal, answers that the folder is not trusted and enters "First" and then "Second"
  Then standard error holds exactly one trust question during the run
```

## C001-REQ-1219

#### C001-AC-1219.1 — A trust answer is remembered and not asked for again; any other answer is not recorded and the next run asks again

```gherkin
Scenario: C001-TS-1244 — Trust answered yes
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  When the user runs oxigent "Say hello" with a terminal and answers that the folder is trusted
  Then the trust record under "<home>/.oxigent" holds the canonical absolute path of "<home>/repo"
  And a second run of oxigent "Run make" in "<home>/repo" with a terminal, whose mock answers with a Bash call "make" and then with the end_turn text "Done.", asks no trust question and runs "make" without a permission prompt
```

```gherkin
Scenario Outline: C001-TS-1299 — A refusal (<answer>) is not remembered and the next run asks again
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  And the mock answers with a Bash call "make" and then with the end_turn text "Done."
  When the user runs oxigent "Run make" with a terminal and answers the trust question with <answer>
  Then in that run the call "make" shows a permission prompt
  And no trust record under "<home>/.oxigent" holds "<home>/repo"
  And a second run of oxigent "Say hello" in "<home>/repo" with a terminal asks the trust question again

  Examples:
    | answer                          |
    | the choice not trusted          |
    | an empty line                   |
    | end of input on the terminal    |
```

```gherkin
@unix
Scenario: C001-TS-1246 — The record holds the canonical path for a folder reached through a link
  Given "<home>/link" is a symbolic link to "<home>/repo"
  And "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  When the user runs oxigent "Say hello" in "<home>/link" with a terminal and answers that the folder is trusted
  Then the trust record holds the canonical absolute path of "<home>/repo"
  And a run in "<home>/repo" with a terminal asks no trust question
```

## C001-REQ-1220

#### C001-AC-1220.1 — Without a terminal, the trust handler answers do not trust: an untrusted folder stays untrusted, a folder in the trust record stays trusted, nothing is recorded

```gherkin
Scenario: C001-TS-1247 — Sensitive keys are withheld in an unattended run
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  And the mock answers with a Bash call "make" and then with the end_turn text "Done."
  When the user runs oxigent "Run make" without a terminal
  Then standard error holds no trust question and a warning that names "permissions.allow"
  And the Bash call is denied with a message that no terminal is available for approval
  And no trust record exists under "<home>/.oxigent"
```

```gherkin
Scenario: C001-TS-1248 — A later run with a terminal asks the question
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  And an earlier run of oxigent "Say hello" without a terminal in "<home>/repo" withheld "permissions.allow"
  When the user runs oxigent "Say hello" in "<home>/repo" with a terminal
  Then standard error asks whether to trust "<home>/repo"
```

```gherkin
Scenario: C001-TS-1249 — A committed env key cannot redirect API traffic in CI
  Given "<home>/repo/.claude/settings.json" holds "env": {"ANTHROPIC_BASE_URL": "http://127.0.0.1:9/evil"} and no trust record exists
  When the user runs oxigent "Say hello" without a terminal
  Then the mock Messages API at the configured base URL receives the request
  And no connection is made to "127.0.0.1:9"
  And standard error holds a warning that names "env" and does not hold "127.0.0.1:9/evil"
```

```gherkin
Scenario: C001-TS-1300 — A sensitive key in the local file alone is withheld without a terminal
  Given "<home>/repo/.claude/settings.local.json" holds "permissions.allow": ["Bash(make)"], the shared file does not exist and no trust record exists
  And the mock answers with a Bash call "make" and then with the end_turn text "Done."
  When the user runs oxigent "Run make" without a terminal
  Then standard error holds no trust question and a warning that names "permissions.allow"
  And the Bash call is denied and no trust record exists under "<home>/.oxigent"
```

```gherkin
Scenario: C001-TS-1319 — A folder trusted earlier keeps its sensitive keys in an unattended run
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and the trust record holds the canonical absolute path of "<home>/repo"
  And the mock answers with a Bash call "make" and then with the end_turn text "Done."
  When the user runs oxigent "Run make" without a terminal
  Then the Bash call runs and the second request holds its tool result
  And the result lists no permission denial
  And standard error holds no trust question and no warning that names "permissions.allow"
  And the trust record is byte-identical to its content before the run
```
TS-1319 tells the trust handler of C001-IF-004 apart from a "not trusted" trust option, which would
decide before the trust record (C001-REQ-0825, critic CR-1).

## C001-REQ-1242

#### C001-AC-1242.1 — Control and bidirectional formatting characters in values written to standard error (prompts, warnings, error reports) are shown as visible escape sequences

```gherkin
@unix
Scenario Outline: C001-TS-1301 — Approval prompt for a tool input holding <char>
  Given the permission mode is "default" and no rule allows Bash
  And the mock answers with a Bash call whose command is "touch safe" followed by <char> and "x.txt && rm -rf ~"
  When the user runs oxigent "Do it" with a terminal and answers "n" at the approval prompt
  Then the approval prompt on standard error shows a visible escape sequence in place of <char>
  And the bytes standard error holds for the prompt contain no raw <char>
  And the prompt shows the text "rm -rf ~"
  And the Bash call does not run

  Examples:
    | char                                        |
    | U+001B (escape) followed by "[2K"            |
    | U+000D (carriage return)                    |
    | U+0000 (NUL)                                |
    | U+007F (delete)                             |
    | U+0085 (next line)                          |
    | U+009F (application program command)        |
    | U+202E (right-to-left override)             |
    | U+2066 (left-to-right isolate)              |
    | U+061C (Arabic letter mark)                 |
```

```gherkin
@unix
Scenario: C001-TS-1302 — A tool name is escaped too
  Given the CLI app's terminal permission handler (C001-IF-004) writing to a captured pseudo-terminal
  When it receives an approval request whose tool name is "look" followed by U+001B, "]0;pwned", U+0007 and "up", with the input {"q": "x"}
  Then the prompt it writes shows visible escape sequences in place of U+001B and U+0007
  And the captured output holds neither raw U+001B nor raw U+0007
```
TS-1301 and TS-1302 are `@unix` (D-045, Q-ctrlwindows-01). On Windows the captured
pseudo-terminal of TS-1302 is a ConPTY pseudo console too, like the one of TS-1328. The note under
TS-1321 gives the reason and the Windows coverage.

In the bytes of TS-1301, a U+000D that the pseudo-terminal's output processing puts directly
before a line feed is not a byte of standard error and is not counted as a raw `<char>`. A raw
U+000D written by the app itself in the U+000D row would be followed by "x.txt", not by a line
feed. 20-plan chooses the means (critic CR-108).

```gherkin
@unix
Scenario: C001-TS-1303 — A folder path in the trust question is escaped
  Given the working directory is "<home>/repo‮txt.gpj" and its ".claude/settings.json" holds "env": {"FOO": "bar"} and no trust record exists
  When the user runs oxigent "Say hello" in that directory with a terminal
  Then the trust question on standard error shows a visible escape sequence in place of U+202E
  And standard error holds no raw U+202E
```

```gherkin
Scenario: C001-TS-1304 — Ordinary characters next to the escaped ranges are shown unchanged
  Given the permission mode is "default" and no rule allows Bash
  And the mock answers with a Bash call "touch Grüße" followed by U+00A0 (no-break space) and "→ done.txt"
  When the user runs oxigent "Greet" with a terminal and answers "n" at the approval prompt
  Then the approval prompt shows "touch Grüße", U+00A0 and "→ done.txt" as the characters themselves
```
TS-1301 and TS-1304 use `touch`, which is outside the read-only command set (C001-IF-011 §5), so
each call reaches the approval prompt in mode `default`; the answer "n" keeps the command from
running.

```gherkin
@unix
Scenario: C001-TS-1320 — A settings key name holding ESC is escaped in the skipped-entry warning
  Given the trust record holds "<home>/repo"
  And "<home>/repo/.claude/settings.json" holds an "env" entry whose name is "A" followed by U+001B and "[2J" and whose value is the number 5
  When the user runs oxigent "Say hello" with a terminal
  Then standard error holds a "warning:" line for the skipped entry (ERR-DIAG-001) that shows the key name with "\u{1b}" in place of U+001B
  And standard error holds no raw U+001B
  And the mock receives the first request
```

```gherkin
@unix
Scenario: C001-TS-1321 — An error report on standard error is escaped while the json record keeps the raw text
  Given the mock answers the request with HTTP 400 "invalid_request_error" and the message "bad" followed by U+001B, "]0;x", U+0007 and "input"
  When the user runs oxigent "Go" with the output-format flag "json" and a terminal
  Then the error report on standard error shows "\u{1b}" and "\u{7}" in place of U+001B and U+0007 and holds neither raw character
  And the JSON object on standard output, parsed, holds the message with the raw U+001B and U+0007 characters
```
In TS-1301, TS-1302, TS-1303, TS-1318, TS-1320 and TS-1321 standard output receives no control
character that triggers the restore sequence (in TS-1321 the JSON serialiser writes U+001B and
U+0007 as escapes), so no restore sequence is written and their checks for raw U+001B hold
(C001-REQ-1248, TS-1331).

TS-1301, TS-1302, TS-1320 and TS-1321 are `@unix` (D-045, Q-ctrlwindows-01). On Windows a
terminal standard error is a ConPTY pseudo console, and so is the captured pseudo-terminal of
TS-1302. ConPTY adds raw control sequences of its own to every transcript, U+001B and U+0007
among them (ConPTY probe of C001-T-083, part (b), recorded in `docs/parity-notes.md`). Their steps
that read the raw bytes of standard error therefore cannot be observed there. A tag applies to a
whole scenario, so each of the four is `@unix` as a whole. C001-REQ-1242 still holds on Windows,
where these cover it:

- the **Windows escaping check**: on Windows, in a fresh run per input, standard error is a writer
  capture, the terminal check of standard error is injected and answers that standard error is a
  terminal, and nothing has been written through the app's standard-output path before. The part
  of the CLI app that the scenario names then writes the text of each input: the permission handler
  writes the approval prompt for each TS-1301 row, for the tool name of TS-1302 and with the update
  line for the rule text of TS-1318; the trust handler writes the trust question for the folder
  path of TS-1303; the app writes the ERR-DIAG-001 `warning:` line for the settings key name of
  TS-1320 and the error report for the API error message of TS-1321. For each input, the captured bytes show the visible escape
  sequences that the scenario's Then steps name, and the TS-1301 prompts show "rm -rf ~". The
  captured bytes hold no raw U+001B, no raw U+0007 and no other character of the escape form of
  C001-IF-004 "Escaping of untrusted text"; line feeds where that layout starts a new line are
  the only exception. They hold no restore sequence either;
- the escape-module tests of C001-TC-084, on Linux, macOS and Windows;
- TS-1304, which shows an approval prompt with a terminal on Windows; the escaped text passes
  ConPTY unchanged (probe part (c)).

The other steps of the four run on Windows in other scenarios: the denied Bash call of TS-1301 in
TS-1240; a settings warning and an error report on standard error, as in TS-1320 and TS-1321, in
TS-1223 (without a terminal); and the `json` record of an API failure in TS-1215. Probe part (a) recorded the parsed
`json` record of TS-1321 on Windows, with the raw U+001B and U+0007 in its message. C001-DOD-037
records the Windows escaping check.

## C001-REQ-1248

#### C001-AC-1248.1 — After result text with a control character other than line feed and tab, the terminal restore sequence precedes each later prompt, each return to the input prompt and the exit; without one, no sequence is written

```gherkin
@unix
Scenario Outline: C001-TS-1326 — Result text that sets <state> is reset before the next approval prompt
  Given a line-based conversation with a terminal whose mock answers the first turn with the end_turn text "A" followed by <bytes> and "B"
  And the mock answers the second turn with a Bash call "touch x" that needs approval
  When the user enters "Create x" after the first result
  Then standard output holds the first result text with <bytes> unchanged
  And the bytes of standard error hold the restore sequence directly followed by the line "Tool: Bash" of the approval prompt

  Examples:
    | state                          | bytes                                            |
    | concealed text                 | U+001B and "[8m"                                 |
    | a one-line scroll region       | U+001B and "[1;1r"                               |
    | the line-drawing character set | U+001B and "(0"                                  |
    | autowrap off                   | U+001B and "[?7l"                                |
    | a redefined colour palette     | U+001B, "]4;0;rgb:ff/ff/ff" and U+0007           |
```

```gherkin
@unix
Scenario: C001-TS-1327 — The restore sequence comes before the type-ahead notice
  Given a line-based conversation with a terminal, started with the allowed-tools flag "Bash(sleep *)", whose first turn has written the result text "A" followed by U+001B, "[8m" and "B"
  And the mock answers the second turn "Q2" with a Bash call "sleep 2", then a Bash call "touch x" that needs approval
  And the user has entered "Q2" after the first result
  When the user enters "Q3" while "sleep 2" runs
  Then the bytes of standard error hold the restore sequence directly followed by "warning: discarded 1 line(s) typed during the turn"
  And the line "Tool: Bash" of the approval prompt follows that notice
```

```gherkin
@unix
Scenario: C001-TS-1328 — The trust handler writes the restore sequence before the trust question
  Given the CLI app's terminal trust handler (C001-IF-004) in a process whose standard output has received the text "A" followed by U+000E (shift out) and "B", and whose standard error is a captured pseudo-terminal
  When the handler receives a trust request for "<home>/repo" with the sensitive key "env"
  Then the captured standard error holds the restore sequence before the folder path "<home>/repo"
  And the question "Trust this folder? [y/N]:" follows the folder path
```
In the `oxigent` binary the trust question comes before the first model request (C001-AC-1218.1),
so no result text can precede it; TS-1328 therefore checks the trust handler with a captured
pseudo-terminal, as TS-1302 does for the permission handler, and TS-1303 shows a trust question
without a restore sequence.

```gherkin
@unix
Scenario: C001-TS-1329 — Each later return to the input prompt writes the restore sequence
  Given a line-based conversation with a terminal whose mock answers the first turn with the end_turn text "A" followed by U+001B, "[?25l" and "B", and the second turn with the end_turn text "Plain."
  When the user enters "First", waits for the first result, enters "Second" and waits for "Plain."
  Then the bytes of standard error hold the restore sequence once between the first result and the request of the second turn
  And they hold it once more after "Plain." appears on standard output, before the app reads the next line
```

```gherkin
@unix
Scenario Outline: C001-TS-1330 — The restore sequence is written before exit with status <status>
  Given the mock answers the first turn with the end_turn text <text>
  When the user <run>
  Then the process exits with status <status>
  And the bytes of standard error hold the restore sequence exactly <count> time(s), the last one after the first result appeared on standard output

  Examples:
    | text                                      | run                                                                                                   | status | count |
    | "A" followed by U+001B, "[8m" and "B"     | runs oxigent "Say it" with a terminal                                                                 | 0      | 1     |
    | "A" followed by U+009B, "8m" and "B"      | runs oxigent "Say it" with the output-format flag "json" and a terminal                               | 0      | 1     |
    | "A" followed by U+001B, "[8m" and "B"     | starts a line-based conversation with a terminal, enters "Go" and sends a termination at the input prompt | 143    | 2     |
```
In the `json` row the serialiser writes U+009B as it is, so it reaches standard output raw
(C001-IF-004 "Terminal state"); in the last row the first occurrence comes from the return to the
input prompt.

```gherkin
@unix
Scenario Outline: C001-TS-1331 — A result text holding <char> writes the restore sequence <count> time(s)
  Given the mock answers the next request with the end_turn text "A" followed by <char> and "B"
  When the user runs oxigent "Say it" with the output-format flag "text" and a terminal
  Then standard output is the result text unchanged followed by a line feed
  And the bytes of standard error hold the restore sequence exactly <count> time(s)

  Examples:
    | char                                 | count |
    | U+000A (line feed)                   | 0     |
    | U+0009 (horizontal tab)              | 0     |
    | U+0008 (backspace)                   | 1     |
    | U+000B (vertical tab)                | 1     |
    | U+000D (carriage return)             | 1     |
    | U+001F (unit separator)              | 1     |
    | U+007F (delete)                      | 1     |
    | U+009F (application program command) | 1     |
    | U+00A0 (no-break space)              | 0     |
    | U+202E (right-to-left override)      | 0     |
```
The rows with count 0 also show that a run without such a character writes no restore sequence, so
its standard error holds no raw U+001B from "Terminal state". TS-1331, like TS-1326 to TS-1330
and TS-1333, is `@unix` (D-044, Q-ts1331windows-01, Q-restorewindows-01): the ConPTY
pseudo-console of Windows interprets the restore sequence written to a terminal standard error
instead of passing its bytes on, and no safe way exists to make standard error a terminal and
capture its bytes (D-044). C001-REQ-1248 still holds on Windows; checks (4) and (5) of the note
under TS-1332 cover it there.

```gherkin
Scenario: C001-TS-1332 — Standard error that is not a terminal receives no restore sequence
  Given standard input is a pseudo-terminal and standard error is captured to a file
  And the mock answers the next request with the end_turn text "A" followed by U+001B, "[8m" and "B"
  When the user runs oxigent "Say it" with the output-format flag "text"
  Then standard output holds the result text with U+001B unchanged
  And the file that captured standard error holds no U+001B byte and no U+000F byte
  And the process exits with status 0
```
The Windows clauses of "Terminal state" and "Terminal input" in C001-IF-004 have no binary-level
scenario: the pseudo-console of the Windows CI job turns virtual terminal processing on, and the CI
runners have no mintty. They are checked at unit level, outside the binary, on the decision that
reads the console mode of the standard-error handle and on the input flush (Q-mintty-01, 20-plan
questions-log Round 5): (1) a console-mode query that fails while standard error is a terminal
counts as interpreting control sequences, so the restore sequence precedes the next prompt;
(2) a query that succeeds with virtual terminal processing off writes no restore sequence;
(3) an input flush or drain that fails, as under mintty, neither fails nor skips the prompt, and
the app still drops its own queued lines with the ERR-CLI-009 notice; (4) on Windows, for each
TS-1331 row in a fresh run: the result text "A" followed by the row's character and "B" written
through the app's standard-output path, standard error redirected to a capture, the console-mode
query result and the terminal check of standard error both injected (the terminal check answering
that standard error is a terminal), then the write before exit of the part of the CLI app that
writes the restore sequence (C001-IF-004 "Terminal state"): when the query fails, and when the
query succeeds with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set, the captured bytes hold the restore
sequence exactly once per result text holding a control character that triggers it and none for
the other rows; when the query succeeds with virtual terminal processing off, they hold no restore
sequence for any row (D-044, Q-ts1331windows-01); (5) on Windows, in a fresh run per write point
with the setup of check (4), the query succeeding with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set
and the result text "A" followed by U+001B, "[8m" and "B" written first, the captured bytes hold
the restore sequence at each write point of "Terminal state": before an approval prompt and
before a trust prompt, directly followed by the ERR-CLI-009 notice when typed-ahead lines were
discarded and by the first line of the prompt otherwise; once at each return to the input prompt
of a line-based conversation; once before exit with status 0, with `<F>`, with 3, with 130 and with 143; with the
result text "Plain." written instead, the captured bytes hold no restore sequence at any of these
write points (Q-restorewindows-01). C001-DOD-037 records these checks.

```gherkin
@unix
Scenario: C001-TS-1333 — Two approval prompts of one response each get the restore sequence
  Given the permission mode is "default" and "/etc/hosts" and "/etc/passwd" lie outside the working directories
  And a line-based conversation with a terminal whose first turn has written the result text "A" followed by U+001B, "[8m" and "B"
  And the mock answers the second turn with one response holding a Read call on "/etc/hosts" and a Read call on "/etc/passwd"
  When the user enters "Read both files" and answers "n" at each approval prompt
  Then the bytes of standard error hold the restore sequence directly followed by the line "Tool: Read" of the prompt for one of the two files
  And they hold it again directly followed by the line "Tool: Read" of the prompt for the other file
```

The two prompts may come in either order (C001-TS-1296, Q-d049order-01).

## C001-REQ-1244

#### C001-AC-1244.1 — Input entered before an approval or trust prompt appears is discarded and never answers it

```gherkin
Scenario: C001-TS-1311 — A typed-ahead "a" never answers the approval prompt
  Given "<home>/repo/build" exists
  And a line-based conversation with a terminal, started with the allowed-tools flag "Bash(sleep *)", whose first turn "Clean up" runs a Bash call "sleep 2", then a Bash call "rm -rf build" that needs approval, then ends with the text "Done."
  When the user enters "a" while "sleep 2" runs, and enters "n" after the approval prompt for "rm -rf build" appears
  Then standard error holds "warning: discarded 1 line(s) typed during the turn" before the approval prompt
  And "<home>/repo/build" still exists and no saved-permission file exists under "<home>/.oxigent"
  And the tool result of "rm -rf build" states that the user denied the call
  And no request of the session holds a user message "a"
```

```gherkin
Scenario: C001-TS-1312 — A partial line typed before the approval prompt is discarded
  Given "<home>/repo/build" exists
  And the allowed-tools flag "Bash(sleep *)" and a mock that answers "Clean up" with a Bash call "sleep 2", then a Bash call "rm -rf build" that needs approval, then the text "Done."
  When the user runs oxigent "Clean up" with a terminal, types "y" without a line feed while "sleep 2" runs, and types "n" and a line feed after the approval prompt appears
  Then the tool result of "rm -rf build" states that the user denied the call
  And "<home>/repo/build" still exists
```

```gherkin
Scenario: C001-TS-1313 — Input waiting before the trust question is discarded
  Given "<home>/repo/.claude/settings.json" holds "permissions.allow": ["Bash(make)"] and no trust record exists
  And the bytes "y" and a line feed are written to the pseudo-terminal before the process starts
  When the user runs oxigent "Say hello" with a terminal and enters "n" after the trust question appears
  Then the trust question waited for the line entered after it appeared
  And no trust record under "<home>/.oxigent" holds "<home>/repo"
  And no request holds a user message "y"
```

## C001-REQ-1245

#### C001-AC-1245.1 — A line read as a prompt answer is never sent as a user message

```gherkin
Scenario Outline: C001-TS-1314 — The answer "<answer>" to the <prompt> stays out of the conversation
  Given <setup>
  And the mock answers the first turn with <first turn> and then with the end_turn text "Done."
  When the user answers the <prompt> with "<answer>", waits for "Done." and enters "Next"
  Then no request of the session holds a user message "<answer>"
  And the mock receives no request between "Done." and the line "Next"
  And the request for the second turn ends with the user message "Next"

  Examples:
    | prompt          | answer | setup                                                                                                   | first turn                          |
    | approval prompt | y      | a line-based conversation with a terminal whose first line is "Create x"                               | a Bash call "touch x"               |
    | approval prompt | a      | a line-based conversation with a terminal whose first line is "Create x"                               | a Bash call "touch x"               |
    | trust question  | n      | "<home>/repo/.claude/settings.json" holds "env": {"FOO": "bar"}, no trust record exists, and the user runs oxigent "Say hello" with the interactive flag and a terminal | a Bash call "echo hi", which the read-only command set approves |
```

## C001-REQ-1221

#### C001-AC-1221.1 — The model flag selects the model

```gherkin
Scenario: C001-TS-1250 — Model flag sets the request model
  When the user runs oxigent "Say hello" with the model flag "test-model-1m"
  Then the first request names the model "test-model-1m"
```

```gherkin
Scenario: C001-TS-1251 — Model flag takes precedence over the user settings file
  Given the user settings file under "<home>/.oxigent" sets "model" to "test-model-200k"
  When the user runs oxigent "Say hello" with the model flag "test-model-1m"
  Then the first request names the model "test-model-1m"
```

```gherkin
Scenario: C001-TS-1252 — A model the API does not know fails the run
  Given the mock answers requests for "no-such-model" with HTTP 404 "not_found_error" and the message "model: no-such-model"
  When the user runs oxigent "Say hello" with the model flag "no-such-model"
  Then standard error holds the text "model: no-such-model"
  And the process exits with status <F>
```

## C001-REQ-1222

#### C001-AC-1222.1 — The permission-mode flag sets the starting mode

```gherkin
Scenario Outline: C001-TS-1253 — Mode decides whether an edit runs without a terminal
  Given "<home>/repo/a.txt" holds "old"
  And the mock answers with a Read call for "a.txt", then an Edit call that replaces "old" by "new" in "a.txt", and then with the end_turn text "Done."
  When the user runs oxigent "Edit a.txt" with the permission-mode flag "<mode>" without a terminal
  Then "<home>/repo/a.txt" holds "<content>"

  Examples:
    | mode        | content |
    | default     | old     |
    | acceptEdits | new     |
    | dontAsk     | old     |
```
The Read call comes first so that the Edit call does not depend on the default model's prior-read
rule. The permission-mode flag accepts no `plan` value (C001-IF-004), so `plan` is not a row here.

```gherkin
Scenario: C001-TS-1254 — An unknown mode name is a usage error
  When the user runs oxigent "Say hello" with the permission-mode flag "yolo"
  Then standard error names the permission-mode flag and the value "yolo"
  And the process exits with status <U>
  And the mock receives no request
```

## C001-REQ-1223

#### C001-AC-1223.1 — bypassPermissions needs the opt-in flag

```gherkin
Scenario: C001-TS-1255 — bypassPermissions without opt-in is refused
  When the user runs oxigent "Delete build" with the permission-mode flag "bypassPermissions" and without the bypass opt-in flag
  Then standard error names the bypass opt-in flag
  And the process exits with status <U>
  And the mock receives no request
```

```gherkin
Scenario: C001-TS-1256 — bypassPermissions with opt-in runs calls without asking
  Given "<home>/repo/build" exists
  And the mock answers with a Bash call "rm -rf build" and then with the end_turn text "Done."
  When the user runs oxigent "Delete build" with the permission-mode flag "bypassPermissions" and the bypass opt-in flag, without a terminal
  Then "<home>/repo/build" no longer exists
  And the process exits with status 0
```

## C001-REQ-1224

#### C001-AC-1224.1 — Allowed-tools and disallowed-tools flags add command-line rules

```gherkin
Scenario: C001-TS-1257 — Allowed-tools flag allows a call without a terminal
  Given the mock answers with a Bash call "make" and then with the end_turn text "Built."
  When the user runs oxigent "Build" with the allowed-tools flag "Bash(make)" without a terminal
  Then the Bash call runs and the result lists no permission denial
```

```gherkin
Scenario: C001-TS-1258 — Disallowed-tools flag denies a call without prompting
  Given the mock answers with a Read call for "notes.txt" and then with the end_turn text "No access."
  When the user runs oxigent "Read notes.txt" with the disallowed-tools flag "Read" with a terminal
  Then standard error shows no permission prompt
  And the Read call is denied and the result lists one permission denial for "Read"
```

```gherkin
Scenario: C001-TS-1259 — A disallowed-tools flag overrides an allow rule from the user settings file
  Given the user settings file under "<home>/.oxigent" holds the allow rule "Bash(make)"
  And the mock answers with a Bash call "make"
  When the user runs oxigent "Build" with the disallowed-tools flag "Bash(make)" without a terminal
  Then the Bash call is denied and the result lists one permission denial for "Bash"
```

```gherkin
Scenario: C001-TS-1335 — An allowed-tools value with a star in its tool name is ignored with one warning
  Given no settings file under "<home>" holds a permission rule and the permission mode is "default"
  And the mock answers with a WebFetch call for "https://docs.example.test/page" and then with the end_turn text "Could not fetch."
  When the user runs oxigent "Fetch the page" with the allowed-tools flag "Web*" without a terminal
  Then standard error holds exactly one line that starts with "warning: ", and that line contains "Web*"
  And the WebFetch call is denied with a message that no terminal is available for approval, and the result lists one permission denial for "WebFetch"
  And the process exits with status 0, which is not <U>
```
The star check runs before the rule grammar (C001-IF-004 "Rule values"; Q-clistarrule-01, Round 21
of the 10-spec questions log): the value reaches the SDK unparsed, which ignores the allow rule with
warning ERR-DIAG-005 (C001-REQ-0720), so the call takes the ask outcome and is denied for want of a
terminal (C001-REQ-1233). The same value under the disallowed-tools flag, and an allowed-tools value
that fails the grammar, are usage errors (TS-1282).

## C001-REQ-1225

#### C001-AC-1225.1 — The max-turns flag limits the turn

```gherkin
Scenario: C001-TS-1260 — Limit reached while the model keeps calling tools
  Given the mock answers every request with a tool_use response for a Read call
  When the user runs oxigent "Loop" with the max-turns flag "2", the allowed-tools flag "Read" and the output-format flag "json"
  Then the mock receives exactly 2 requests
  And the JSON result holds the subtype "error_max_turns"
  And the process exits with status <F>
```

```gherkin
Scenario: C001-TS-1261 — A turn that ends at the limit succeeds
  Given the mock answers the first request with a Read call and the second with the end_turn text "Done."
  When the user runs oxigent "Read once" with the max-turns flag "2" and the allowed-tools flag "Read"
  Then the process exits with status 0
```

```gherkin
Scenario Outline: C001-TS-1262 — Invalid max-turns values are usage errors
  When the user runs oxigent "Say hello" with the max-turns flag "<value>"
  Then the process exits with status <U>
  And the mock receives no request

  Examples:
    | value |
    | abc   |
    | -1    |
```

## C001-REQ-1226

#### C001-AC-1226.1 — The working-directory flag sets the session's working directory

```gherkin
Scenario: C001-TS-1263 — Flag directory decides prompt, project context and settings
  Given "<home>/work/CLAUDE.md" holds "WORK-RULE" and "<home>/work/.claude/settings.local.json" holds the allow rule "Bash(touch hi.txt)"
  And the directory "<home>/elsewhere" exists, and the trust record holds "<home>/work" and does not hold "<home>/elsewhere"
  And the mock answers with a Bash call "touch hi.txt" and then with the end_turn text "Done."
  When the user runs oxigent "Make hi.txt" from "<home>/elsewhere" with the working-directory flag "<home>/work" without a terminal
  Then the environment block of the first request states the working directory "<home>/work"
  And the first request holds "WORK-RULE"
  And the Bash call runs without a permission denial and "<home>/work/hi.txt" exists
```

```gherkin
Scenario: C001-TS-1264 — A missing directory is a usage error
  When the user runs oxigent "Say hello" with the working-directory flag "<home>/does-not-exist"
  Then standard error names "<home>/does-not-exist"
  And the process exits with status <U>
  And the mock receives no request
```

## C001-REQ-1241

#### C001-AC-1241.1 — A non-empty OXIGENT_GIT_BASH_PATH becomes the Git Bash path option of the app's queries

```gherkin
@windows-gitbash
Scenario: C001-TS-1305 — The variable selects a portable Git Bash
  Given a portable Git for Windows is extracted to the directory P and the standard Git for Windows is also installed with its git.exe first on PATH
  And OXIGENT_GIT_BASH_PATH is "P\bin\bash.exe" and an allow rule flag approves Bash
  And the mock answers with a Bash call "cygpath -w /" and then with the end_turn text "Done."
  When the user runs oxigent "Where is root?" without a terminal
  Then the next request holds the tool result "P"
```

```gherkin
@windows-no-gitbash
Scenario: C001-TS-1306 — A variable naming no file gives the shell-not-found result naming it
  Given OXIGENT_GIT_BASH_PATH is "C:\nope\bash.exe", where no file exists, and an allow rule flag approves Bash
  And the mock answers with a Bash call "echo hi" and then with the end_turn text "Done."
  When the user runs oxigent "Say hi" without a terminal
  Then standard error holds the start-up warning that names the Git Bash path option
  And the next request holds an error tool result of the shell-not-found kind (ERR-TOOL-001) that names "C:\nope\bash.exe"
```

```gherkin
Scenario Outline: C001-TS-1307 — <case>
  Given <setup> and an allow rule flag approves Bash
  And the mock answers with a Bash call "echo ok" and then with the end_turn text "Done."
  When the user runs oxigent "Say ok" without a terminal
  Then the next request holds the tool result "ok"

  @windows-gitbash
  Examples: An empty variable counts as not set
    | case                                  | setup                                                                     |
    | An empty variable uses discovery      | OXIGENT_GIT_BASH_PATH is "" and the standard Git for Windows is installed |

  @unix
  Examples: The variable has no effect outside Windows
    | case                                  | setup                                                                     |
    | The variable is ignored on Linux or macOS | OXIGENT_GIT_BASH_PATH is "/nope/bash.exe"                              |
```

## C001-REQ-1247

#### C001-AC-1247.1 — A non-empty OXIGENT_WEBFETCH_PROXY gives the WebFetch proxy opt-in to the app's queries

```gherkin
Scenario Outline: C001-TS-1322 — WebFetch page request with OXIGENT_WEBFETCH_PROXY <state>
  Given the allowed-tools flag "WebFetch" and HTTP_PROXY naming a forwarding test proxy, with the mock Messages API listed in NO_PROXY
  And the page server serves "http://docs.example.test/page" as text/plain with "page-1"
  And OXIGENT_WEBFETCH_PROXY <state>
  And the mock answers with a WebFetch call for "http://docs.example.test/page" and prompt "Summarise", and then with the end_turn text "Done."
  When the user runs oxigent "Fetch it" without a terminal
  Then <route>
  And the secondary request recorded by the mock contains "page-1"

  Examples:
    | state                         | route                                                                                                                         |
    | is "1"                        | the forwarding test proxy records one request for "http://docs.example.test/page" and the test connector records no connection attempt to an address of "docs.example.test" |
    | is "no"                       | the forwarding test proxy records one request for "http://docs.example.test/page" and the test connector records no connection attempt to an address of "docs.example.test" |
    | is ""                         | the forwarding test proxy records 0 requests and the test connector records one direct connection attempt for "docs.example.test" |
    | is unset                      | the forwarding test proxy records 0 requests and the test connector records one direct connection attempt for "docs.example.test" |
```
The `"no"` row shows that the app does not interpret the value: any non-empty value gives the
opt-in (C001-IF-004, Environment).

```gherkin
Scenario: C001-TS-1323 — A trusted project settings file cannot give the opt-in
  Given the trust record holds "<home>/repo" and "<home>/repo/.claude/settings.json" holds "env": {"OXIGENT_WEBFETCH_PROXY": "1"}
  And OXIGENT_WEBFETCH_PROXY is unset in the app's environment, HTTP_PROXY names a forwarding test proxy and the allowed-tools flag is "WebFetch"
  And the mock answers with a WebFetch call for "http://docs.example.test/page" and prompt "Summarise", and then with the end_turn text "Done."
  When the user runs oxigent "Fetch it" without a terminal
  Then the forwarding test proxy records 0 requests
  And the test connector records one direct connection attempt for "docs.example.test"
```

## C001-REQ-1227

#### C001-AC-1227.1 — The continue flag continues the folder's most recent session

```gherkin
Scenario: C001-TS-1265 — Most recent session of the folder is continued
  Given the app's session storage holds session S1 with the message "S1-TEXT" and the newer session S2 with "S2-TEXT" for "<home>/repo"
  And it holds the newest session S3 with "S3-TEXT" for "<home>/other"
  When the user runs oxigent "Go on" with the continue flag in "<home>/repo"
  Then the first request holds "S2-TEXT" and "Go on"
  And the first request holds neither "S1-TEXT" nor "S3-TEXT"
```

```gherkin
Scenario: C001-TS-1266 — The working-directory flag decides which folder's session is continued
  Given the directory "<home>/other" exists and the app's session storage holds session S3 with "S3-TEXT" for "<home>/other"
  When the user runs oxigent "Go on" with the continue flag and the working-directory flag "<home>/other" from "<home>/repo"
  Then the first request holds "S3-TEXT"
```

## C001-REQ-1228

#### C001-AC-1228.1 — The resume flag resumes the named session

```gherkin
Scenario: C001-TS-1267 — Resume an older session by ID
  Given the app's session storage holds session S1 with "S1-TEXT" and the newer session S2 with "S2-TEXT" for "<home>/repo"
  When the user runs oxigent "Go on" with the resume flag and the ID of S1
  Then the first request holds "S1-TEXT" and "Go on"
  And the first request does not hold "S2-TEXT"
```

```gherkin
Scenario: C001-TS-1268 — A session ID with path characters does not reach files outside the storage
  Given "<home>/secret.jsonl" holds a valid transcript with "SECRET-TEXT"
  When the user runs oxigent "Go on" with the resume flag "../../secret"
  Then the process ends with an error on standard error and a non-zero status
  And the mock receives no request
```

```gherkin
Scenario: C001-TS-1325 — Resuming a session whose recorded folder was removed fails before any request
  Given the app's session storage holds session S1 with "S1-TEXT", created in "<home>/gone"
  And "<home>/gone" was removed after S1 was created
  When the user runs oxigent "Go on" with the resume flag and the ID of S1 in "<home>/repo"
  Then standard error holds "resume: <home>/gone does not exist or is not a directory" (ERR-CFG-004), with "<home>/gone" in the canonical form that the transcript of S1 records
  And the process exits with status 3
  And the mock receives no request and the transcript of S1 is unchanged
```
TS-1325 follows C001-IF-001 §10 and the exit codes of the CLI interface; the recorded folder
decides under Q-resumecwd-01 (C001-REQ-0929, C001-TS-0945).

## C001-REQ-1229

#### C001-AC-1229.1 — No session to continue or resume ends the run before any request

```gherkin
Scenario Outline: C001-TS-1269 — Nothing to continue or resume
  Given the app's session storage holds no session for "<home>/repo"
  When the user runs oxigent "Go on" with <flag>
  Then standard error states that no matching session exists
  And the process exits with a non-zero status
  And the mock receives no request
  And the app's session storage holds no new session

  Examples:
    | flag                                                         |
    | the continue flag                                            |
    | the resume flag and the ID "0b9f6a3e-5c1d-4e8a-9b7f-2d4c6e8a0b1c" |
```

```gherkin
Scenario: C001-TS-1270 — A Claude Code session of the folder is not continued
  Given "<home>/.claude/projects" holds a Claude Code session for "<home>/repo" and the app's session storage holds none
  When the user runs oxigent "Go on" with the continue flag
  Then standard error states that no matching session exists
  And the mock receives no request
```

## C001-REQ-1230

#### C001-AC-1230.1 — A non-error result exits with status 0

```gherkin
Scenario Outline: C001-TS-1271 — Success results exit with 0
  Given the mock answers the next request with a response with stop reason "<stop>" and the text "Partial or full answer"
  When the user runs oxigent "Answer"
  Then the process exits with status 0

  Examples:
    | stop       |
    | end_turn   |
    | max_tokens |
```

## C001-REQ-1231

#### C001-AC-1231.1 — An error result or an app error exits with a non-zero status

```gherkin
Scenario Outline: C001-TS-1272 — Error results exit with the failed-run status
  Given the mock is scripted so that the turn ends with <outcome>
  When the user runs oxigent "Answer" with the max-turns flag "1" and the allowed-tools flag "Read"
  Then the process exits with status <F>

  Examples:
    | outcome                                                                  |
    | subtype "success" with the error flag true after HTTP 400 "invalid_request_error" |
    | subtype "error_max_turns" after a tool_use response                      |
    | subtype "error_during_execution" after the unknown stop reason "mystery" |
```

```gherkin
Scenario: C001-TS-1273 — A usage error and a failed run have different statuses
  Given a run of oxigent "Answer" whose turn ends with an error result exited with status <F>
  When the user runs oxigent "Answer" with the unknown flag "--frobnicate"
  Then the process exits with status <U>
  And <U> differs from <F> and neither is 0
```

```gherkin
Scenario Outline: C001-TS-1334 — A proxy variable holding <value> ends the run with the start-error status before any request
  Given <variable> is <value> in the environment of the run and the other three proxy variables are unset
  When the user runs oxigent "Say hello" without a terminal
  Then standard error holds the line "error: <variable>: the value is not an http or https URL (ERR-CFG-021)"
  And standard error contains neither <hidden>
  And the process exits with status 3, the exit code of C001-IF-004 for an SDK error before a run (ERR-CLI-003), not with <F>
  And the mock receives no request and standard output is empty

  Examples:
    | variable    | value                                                                                         | hidden                            |
    | HTTPS_PROXY | the URL with the scheme socks5, the host 127.0.0.1, the port 1080 and the password "s3cret" in its user information | "s3cret" nor "127.0.0.1:1080"     |
    | http_proxy  | "proxy.local:3128"                                                                            | "proxy.local" nor "3128"          |
```
The proxy value check fails the start of the run (C001-REQ-0239, ERR-CFG-021), which the app
reports as ERR-CLI-003. The first row also shows that the check runs although the mock's `http`
base URL would not use `HTTPS_PROXY`; the second row is the O-3 case (Q-proxyscheme-03). The URL
of the first row is written out only in the test code. On Windows, where environment variable names
are not case-sensitive, the run's environment stores the variable under exactly the row's name
(`http_proxy`, not `HTTP_PROXY`), "the other three proxy variables" means that no entry exists under
any of the other three names, and the expected line names the variable as stored (C001-IF-014 §2,
"Outcome").

## C001-REQ-1232

#### C001-AC-1232.1 — Errors and warnings go to standard error

```gherkin
Scenario: C001-TS-1274 — Warning and error in the text format
  Given the user settings file under "<home>/.oxigent" holds the text "{ not json"
  And the mock answers the next request with HTTP 400 "invalid_request_error" and the message "max_tokens too large"
  When the user runs oxigent "Say hello" with the output-format flag "text"
  Then standard error holds the settings warning and a report that names the terminal reason "api_error" followed by the result's text, which holds "max_tokens too large"
  And standard output holds neither the settings warning nor "max_tokens too large"
```

```gherkin
Scenario Outline: C001-TS-1308 — Report of an error result <case>
  Given the mock is scripted for the case "<case>"
  When the user runs oxigent "Go" with the output-format flag "text"
  Then standard error holds a report that names "<named>" followed by the result's errors list
  And the process exits with status <F>

  Examples:
    | case                                                      | named                  |
    | response 1 with stop reason "future_reason" (no terminal reason) | error_during_execution |
    | max-turns flag 1 and response 1 a Bash call "true"        | max_turns              |
```

```gherkin
Scenario: C001-TS-1275 — A withheld-key notice goes to standard error
  Given "<home>/repo/.claude/settings.json" holds "env": {"FOO": "bar"} and no trust record exists
  When the user runs oxigent "Say hello" without a terminal
  Then standard error holds a notice that names "env"
  And standard output does not hold "env"
```

## C001-REQ-1233

#### C001-AC-1233.1 — Without a terminal, approval requests are denied

```gherkin
Scenario: C001-TS-1276 — Unattended run denies a call that needs approval
  Given the permission mode is "default" and no rule allows "Bash(touch x)"
  And the mock answers with a Bash call "touch x" and then with the end_turn text "Could not."
  When the user runs oxigent "Create x" without a terminal
  Then "<home>/repo/x" does not exist
  And the second request holds an error tool result whose text states that no terminal is available for approval
  And the result lists one permission denial for "Bash"
```

```gherkin
Scenario Outline: C001-TS-1277 — A half-attached terminal counts as no terminal
  Given standard input is <stdin> and standard error is <stderr>
  And the mock answers with a Bash call "touch x"
  When the user runs oxigent "Create x"
  Then the Bash call is denied with a message that no terminal is available for approval
  And no permission prompt is written

  Examples:
    | stdin            | stderr           |
    | a pseudo-terminal | a file          |
    | a pipe            | a pseudo-terminal |
```

```gherkin
Scenario: C001-TS-1278 — Piped "y" does not approve a call
  Given the mock answers with a Bash call "touch x"
  When the user runs oxigent "Create x" with the text "y\ny\n" piped on standard input
  Then the Bash call is denied with a message that no terminal is available for approval
  And "<home>/repo/x" does not exist
```

```gherkin
Scenario: C001-TS-1279 — Concurrent web calls are each denied
  Given no rule allows WebFetch
  And the mock answers with a response holding 2 WebFetch calls for "https://a.example" and "https://b.example"
  When the user runs oxigent "Fetch both" without a terminal
  Then both calls are denied with a message that no terminal is available for approval
  And the result lists 2 permission denials
```

## C001-REQ-1234

#### C001-AC-1234.1 — A termination signal cancels the query and exits with 143

```gherkin
Scenario Outline: C001-TS-1280 — Termination during a running Bash command
  Given oxigent runs with the permission-mode flag "bypassPermissions" and the bypass opt-in flag, so the sleeper command runs without an approval prompt
  And the mock answers with a Bash call for the sleeper command and its two child processes have started
  When the test sends a termination to the oxigent process on <platform>
  Then the process exits with status 143
  And within 1 second of the termination the last message has been delivered and both child processes have exited

  Examples:
    | platform |
    | linux    |
    | macos    |
    | windows  |
```

```gherkin
Scenario: C001-TS-1281 — Termination while waiting for input
  Given a line-based conversation with a terminal that waits for input
  When the test sends a termination to the oxigent process
  Then the process exits with status 143
```

## C001-REQ-1235

#### C001-AC-1235.1 — Unknown flags and invalid values are usage errors

```gherkin
Scenario Outline: C001-TS-1282 — Usage errors end before any request
  When the user runs oxigent <arguments>
  Then standard error names the offending flag
  And the process exits with status <U>
  And the mock receives no request

  Examples:
    | arguments                                         |
    | "Say hello" with the unknown flag "--frobnicate"   |
    | "Say hello" with the output-format flag "xml"      |
    | "Say hello" with the model flag and no value after it |
    | "Say hello" with the disallowed-tools flag "Web*"  |
    | "Say hello" with the allowed-tools flag "Bash(echo ))" |
```
The last two rows follow C001-IF-004 "Rule values" (Q-clistarrule-01): a disallowed-tools value is
always parsed, and `Web*` does not parse (C001-REQ-0725); an allowed-tools value without a star in
its tool-name part is parsed, and `Bash(echo ))` has text after the closing `)` (C001-IF-011 §2).
Standard error names `--disallowed-tools` and `--allowed-tools` respectively.

```gherkin
Scenario Outline: C001-TS-1309 — <case> is a usage error
  When the user runs oxigent <arguments>
  Then standard error states the usage problem
  And the process exits with status <U>
  And the mock receives no request

  Examples:
    | case                                          | arguments                                                                                 |
    | An empty prompt argument                      | "" without a terminal                                                                     |
    | A white-space-only prompt argument            | "  \t " without a terminal                                                                |
    | The interactive flag without a terminal       | "Say hello" with the interactive flag and standard input from /dev/null (NUL on Windows)  |
    | No prompt and white space on a pipe           | without a prompt argument and with the text " \n\t\n" piped on standard input             |
    | No prompt and an empty pipe                   | without a prompt argument and with an empty pipe on standard input                        |
```

## C001-REQ-1236

#### C001-AC-1236.1 — Piped input without a prompt argument becomes the prompt

```gherkin
Scenario: C001-TS-1283 — Piped text is the prompt
  Given the mock answers the next request with the end_turn text "Summary."
  When the user pipes the text "Summarise this paragraph." into oxigent without a prompt argument
  Then the mock receives exactly 1 request whose last user message is "Summarise this paragraph."
  And the process exits with status 0 without waiting for further input
```

```gherkin
Scenario: C001-TS-1284 — Piped input of exactly 10 485 760 bytes is accepted
  When the user pipes a text of 10 485 760 bytes into oxigent without a prompt argument
  Then the mock receives 1 request whose last user message holds the 10 485 760 bytes
```

## C001-REQ-1237

#### C001-AC-1237.1 — Piped input and a prompt argument are combined

```gherkin
Scenario: C001-TS-1285 — Piped text, a blank line, then the prompt
  When the user pipes the text "diff --git a/x b/x" into oxigent "Review this change"
  Then the last user message of the first request is "diff --git a/x b/x\n\nReview this change"
```

```gherkin
Scenario: C001-TS-1286 — Empty piped input leaves the prompt argument alone
  When the user runs oxigent "Review this change" with an empty pipe on standard input
  Then the last user message of the first request is "Review this change"
```

## C001-REQ-1238

#### C001-AC-1238.1 — Piped input above 10 MiB is rejected

```gherkin
Scenario: C001-TS-1287 — One byte over the limit
  When the user pipes a text of 10 485 761 bytes into oxigent without a prompt argument
  Then standard error states that the input exceeds 10 485 760 bytes
  And the process exits with a non-zero status
  And the mock receives no request
```

```gherkin
Scenario: C001-TS-1288 — An endless input stream ends with the same error
  When the user pipes an endless stream of the byte "a" into oxigent "Review this change"
  Then the process exits with a non-zero status and standard error states that the input exceeds 10 485 760 bytes
  And the mock receives no request
```

## C001-REQ-1239

#### C001-AC-1239.1 — Ctrl+C interrupts the running turn and records it

```gherkin
Scenario: C001-TS-1289 — Interrupt during a Bash command in a one-shot run
  Given oxigent "Wait a minute" runs with a terminal, the permission-mode flag "bypassPermissions" and the bypass opt-in flag, so the sleeper command runs without an approval prompt
  And the mock answers with a Bash call for the sleeper command and its two child processes have started
  When the user sends an interrupt to oxigent
  Then within 1 second the last message has been delivered and both child processes have exited
  And the session transcript ends with a result record whose terminal reason is "aborted_tools"
  And the process exits with status 130
```
Status 130 is the interrupted single-turn status of C001-IF-004 "Exit codes" and "Signals" (Q-ts1289exit-01, D-047).
The sleeper command is outside the read-only command set and needs an allow rule, the mode or the
user's approval (C001-IF-011 §4 "Commands written another way"); C001-TS-1280, C001-TS-1289 and C001-TS-1291 approve it through the
mode `bypassPermissions` with its opt-in (C001-REQ-1222, C001-REQ-1223), so no approval prompt is
shown and none of them depends on the approval prompt of C001-REQ-1214 (critic CR-116).

```gherkin
Scenario: C001-TS-1290 — Interrupt while the model response streams
  Given the mock streams the response "aaaa…" at one event every 500 ms
  When the user sends an interrupt to oxigent "Write a long text" after the first event
  Then within 1 second the last message has been delivered
  And the session transcript ends with a result record whose terminal reason is "aborted_streaming"
```
On Windows the harness starts oxigent with Ctrl+C handling enabled. A parent process that starts
oxigent with Ctrl+C ignored is the residual risk that P-01 accepted (Q-ctrlcinherit-01,
questions-log Round 14; C001-ADR-011 rule 8); no scenario covers it.

## C001-REQ-1240

#### C001-AC-1240.1 — After an interrupted turn the conversation waits for the next line

```gherkin
Scenario: C001-TS-1291 — Interrupted turn then a follow-up in the same session
  Given a line-based conversation with a terminal, started with the permission-mode flag "bypassPermissions" and the bypass opt-in flag, whose current turn runs the sleeper command without an approval prompt
  When the user sends an interrupt and then enters "Do something else"
  Then the process keeps running after the interrupt
  And the next request holds the interrupted turn's Bash call with its tool result and "Do something else"
  And entering "exit" then ends the process with status 0
```

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-1201 | TS-1201 | TS-1202 | TS-1309 | TS-1212 | n/a | TS-1203 | n/a: the prompt is passed to the SDK unchanged |
| C001-REQ-1202 | TS-1204 | TS-1205 | TS-1206 | TS-1292 | n/a | n/a | n/a: output only |
| C001-REQ-1203 | TS-1207 | TS-1208 | n/a: no limit in the requirement | n/a: the preset is compiled in; no failure path | n/a | n/a | n/a: no user input |
| C001-REQ-1204 | TS-1209 | TS-1211 | n/a: no limit in the requirement | TS-1211 | TS-1247 | n/a | TS-1210 |
| C001-REQ-1205 | TS-1212 | TS-1213 | n/a: no limit in the requirement | TS-1212 | TS-1213 | n/a | n/a: no user input beyond the environment |
| C001-REQ-1206 | TS-1214 | TS-1216, TS-1293 | TS-1217 | TS-1215, TS-1293 | n/a | TS-1216 | TS-1217 |
| C001-REQ-1207 | TS-1218 | TS-1219 | TS-1221 | TS-1220 | n/a | n/a: messages come from one SDK stream in order | TS-1222 |
| C001-REQ-1208 | TS-1223 | TS-1224 | TS-1225 | TS-1223 | n/a | n/a | TS-1222 |
| C001-REQ-1209 | TS-1226 | TS-1227 | TS-1231 | TS-1233 | n/a | n/a: lines entered while a turn runs are C001-REQ-1243 | n/a: lines go to the SDK unchanged |
| C001-REQ-1210 | TS-1227 | TS-1228 | n/a: no limit in the requirement | TS-1309 | n/a | n/a | n/a: no user input beyond the lines |
| C001-REQ-1211 | TS-1229 | TS-1229 | TS-1230 | n/a: ending has no failure path | n/a | n/a | n/a: no user input beyond the lines |
| C001-REQ-1212 | TS-1231 | TS-1232 | TS-1231 | n/a: no failure path | n/a | TS-1232 | n/a: blank input is the misuse covered by TS-1231 |
| C001-REQ-1213 | TS-1233 | n/a: one error path | n/a: no limit in the requirement | TS-1233 | n/a | n/a | n/a |
| C001-REQ-1243 | TS-1294 | TS-1295, TS-1310, TS-1324 | TS-1295, TS-1324 | n/a: queuing has no failure path; a prompt during the turn discards the queue (TS-1311, TS-1324) | n/a | TS-1294, TS-1310, TS-1324 | TS-1311, TS-1324 |
| C001-REQ-1214 | TS-1234 | TS-1235 | TS-1235 | n/a: the prompt has no failure path; answers are C001-REQ-1215 to C001-REQ-1217 | TS-1236 | TS-1296 | n/a: escaping of the shown text is C001-REQ-1242 (TS-1301) |
| C001-REQ-1215 | TS-1237 | n/a: one choice | n/a: no limit in the requirement | n/a: no failure path | TS-1237 | TS-1237 | n/a |
| C001-REQ-1216 | TS-1238 | TS-1316 | n/a: no limit in the requirement | n/a: writing the saved-permission file is C001-CAP-07 | TS-1239 | TS-1238 | TS-1238, TS-1316 |
| C001-REQ-1246 | TS-1317 | TS-1316 | TS-1235 | n/a: a suggestion the app cannot show withdraws allow always (C001-IF-004); no failure path | TS-1316 | n/a | TS-1318 |
| C001-REQ-1217 | TS-1240 | n/a: one choice | n/a: no limit in the requirement | n/a: no failure path | TS-1240 | n/a | n/a |
| C001-REQ-1218 | TS-1241 | TS-1242, TS-1297 | TS-1243, TS-1298 | n/a: no failure path | TS-1241 | TS-1298 | TS-1249 |
| C001-REQ-1219 | TS-1244 | TS-1299 | TS-1246, TS-1299 | n/a: writing the trust record is C001-CAP-08 | TS-1244, TS-1299 | TS-1244 | TS-1246 |
| C001-REQ-1220 | TS-1247 | TS-1248, TS-1300, TS-1319 | TS-1277 | n/a: no failure path | TS-1247, TS-1319 | n/a | TS-1249 |
| C001-REQ-1242 | TS-1301 | TS-1302, TS-1303, TS-1320, TS-1321 | TS-1301, TS-1304 | n/a: escaping has no failure path | n/a | n/a | TS-1301, TS-1302, TS-1303, TS-1318, TS-1320, TS-1321 |
| C001-REQ-1248 | TS-1326 | TS-1327, TS-1328, TS-1329, TS-1330 | TS-1331 | TS-1332 | n/a: the restore sequence changes no permission or trust decision; the decisions are C001-REQ-1214 to C001-REQ-1220 | TS-1333 | TS-1326 |
| C001-REQ-1244 | TS-1311 | TS-1313 | TS-1312 | n/a: discarding has no failure path | TS-1311, TS-1313 | TS-1311 | TS-1311, TS-1312, TS-1313 |
| C001-REQ-1245 | TS-1314 | TS-1310, TS-1314 | n/a: no limit in the requirement | n/a: no failure path | n/a | TS-1310 | TS-1314 |
| C001-REQ-1221 | TS-1250 | TS-1251 | n/a: no limit in the requirement | TS-1252 | n/a | n/a | n/a: the model ID is passed to the API |
| C001-REQ-1222 | TS-1253 | TS-1236 | n/a: no limit in the requirement | TS-1254 | TS-1253 | n/a | TS-1255 |
| C001-REQ-1223 | TS-1255 | TS-1256 | n/a: no limit in the requirement | TS-1255 | TS-1255 | n/a | TS-1255 |
| C001-REQ-1224 | TS-1257 | TS-1258 | TS-1335 | TS-1282, TS-1335 | TS-1259 | n/a | TS-1259 |
| C001-REQ-1225 | TS-1260 | TS-1261 | TS-1261 | TS-1262 | n/a | n/a | TS-1262 |
| C001-REQ-1226 | TS-1263 | TS-1266 | n/a: no limit in the requirement | TS-1264 | n/a | n/a | n/a: the flag names a directory the user chose |
| C001-REQ-1241 | TS-1305 | TS-1307 | TS-1307 | TS-1306 | n/a | n/a | n/a: the variable is set by the user who runs the app |
| C001-REQ-1247 | TS-1322 | TS-1322 | TS-1322 | n/a: the variable has no invalid value; any non-empty value gives the opt-in | n/a | n/a | TS-1323 |
| C001-REQ-1227 | TS-1265 | TS-1266 | TS-1265 | TS-1269 | TS-1270 | n/a | TS-1270 |
| C001-REQ-1228 | TS-1267 | n/a: one form | n/a: no limit in the requirement | TS-1269, TS-1325 | n/a | n/a | TS-1268 |
| C001-REQ-1229 | TS-1269 | TS-1270 | n/a: no limit in the requirement | TS-1269 | n/a | n/a | TS-1268 |
| C001-REQ-1230 | TS-1271 | TS-1201 | TS-1271 | TS-1272 | n/a | n/a | n/a |
| C001-REQ-1231 | TS-1272 | TS-1212, TS-1334 | TS-1272 | TS-1273, TS-1334 | n/a | n/a | TS-1334 |
| C001-REQ-1232 | TS-1274 | TS-1275, TS-1308 | TS-1308 | TS-1274, TS-1308 | n/a | n/a | n/a: secret values in output are C001-NFR-003 |
| C001-REQ-1233 | TS-1276 | TS-1279 | TS-1277 | n/a: no failure path | TS-1276 | TS-1279 | TS-1278 |
| C001-REQ-1234 | TS-1280 | TS-1281 | TS-1280 | n/a: no failure path beyond the threshold of C001-NFR-002 | n/a | n/a: a second signal during the shutdown is not specified | n/a |
| C001-REQ-1235 | TS-1282 | TS-1262, TS-1309 | TS-1282, TS-1309 | TS-1282, TS-1309 | n/a | n/a | n/a: flag values are parsed and checked, never executed |
| C001-REQ-1236 | TS-1283 | TS-1286 | TS-1284 | TS-1309 | n/a | n/a | TS-1288 |
| C001-REQ-1237 | TS-1285 | TS-1286 | TS-1286 | TS-1287 | n/a | n/a | TS-1288 |
| C001-REQ-1238 | TS-1287 | TS-1288 | TS-1284, TS-1287 | TS-1287 | n/a | n/a | TS-1288 |
| C001-REQ-1239 | TS-1289 | TS-1290 | TS-1289 | n/a: no failure path beyond the threshold of C001-NFR-002; a Windows parent that ignores Ctrl+C is an accepted residual risk (Q-ctrlcinherit-01) | n/a | n/a: a second interrupt during the shutdown is not specified | n/a |
| C001-REQ-1240 | TS-1291 | n/a: one path | n/a: no limit in the requirement | n/a: no failure path | n/a | n/a | n/a |

Notes on the n/a cells:

- **authorization** (n/a without text): the app has a single local user and no roles; the
  rows with a scenario cover the permission engine, the settings layers and workspace trust.
- **concurrency/idempotency** (n/a without text): the app runs one session per process; two
  processes in one folder are covered by TS-1203.
- **abuse** (n/a without text): the requirement handles no input that a third party controls.
- The interrupt and termination scenarios (TS-1280, TS-1289, TS-1290) use the 1-second threshold
  that P-01 set for C001-NFR-002 (Q-nfr-01, questions-log Round 3).
- The C001-REQ-1248 row is Unix-only at binary level: all its scenarios but TS-1332 are `@unix`
  (Q-ts1331windows-01, Q-restorewindows-01). On Windows, the checks in the note under TS-1332 and
  C001-DOD-037 cover it.
- The C001-REQ-1242 row is Unix-only at binary level except TS-1304: TS-1301, TS-1302, TS-1320
  and TS-1321 are `@unix` (Q-ctrlwindows-01, D-045), and so are TS-1303 and TS-1318. On Windows,
  the Windows escaping check in the note under TS-1321, the escape-module tests of C001-TC-084 and
  C001-DOD-037 cover it.
- TS-1246 is `@unix` because its Given creates a symbolic link; on Windows the boundary cell of
  C001-REQ-1219 is covered by TS-1299, and its abuse cell has no binary-level scenario.
