---
id: "C001-CAP-12"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "CLI app"
---
# C001-CAP-12 — Requirements

The CLI app is the binary `oxigent` (Q-names-01, Q-names-02), component C001-COMP-015, with the
command-line contract C001-IF-004. It is thin, non-TUI and built only on the SDK's public API
(C001-DEC-004; measured by C001-NFR-013). Its own files live under `~/.oxigent/`
(`%USERPROFILE%\.oxigent\` on Windows) per C001-DEC-009; a project-level `.oxigent/` folder holds
no file in CHG-001, the name is reserved (Q-ownfiles-01).

Conventions of this file:

- Flags are named by function (prompt argument, output-format flag, model flag, permission-mode
  flag, bypass opt-in flag, allowed-tools and disallowed-tools flags, max-turns flag,
  working-directory flag, continue flag, resume flag, interactive flag, list-sessions flag). Their
  exact names are in C001-IF-004 (C001-DEC-010); the interactive flag, the bypass opt-in flag and
  the list-sessions flag (Q-clilist-01, questions-log Round 48) are the further flags that
  C001-DEC-010 allows.
- Output formats: `text`, `json` and JSON-lines (C001-DEC-010). The JSON-lines format is the
  app's own documented format and is not compatible with Claude Code's `stream-json`
  (C001-CON-09, C001-NG-02).
- A **terminal is attached** when standard input and standard error are both terminals.
- A **single-turn run** is a run started with a prompt argument and without the interactive flag;
  a **line-based conversation** is the multi-turn mode of C001-REQ-1209 and C001-REQ-1210.
- The **input prompt** is the state in which a line-based conversation waits for the next line
  (C001-REQ-1211); a **typed-ahead line** is a line the user enters while a turn runs
  (C001-REQ-1243).
- Exit status values other than 0 and 143 are listed in C001-IF-004, section "Exit codes"
  (C001-US-1208).
- A **session listing** is a start with the list-sessions flag (C001-REQ-1258); it is neither a
  single-turn run nor a line-based conversation and starts no query.
- An **exchange** of a session is a user prompt recorded in its transcript (a message record of
  origin `prompt`, C001-IF-009) together with the tool calls and the final reply text recorded
  after it and before the next user prompt; the **final reply text** is the text of the last model
  response among those records. The number of turns of a session listing counts the exchanges.
  The CLI app reads both through the SDK, which forms the exchanges (C001-REQ-0932, C001-REQ-0936,
  C001-REQ-0937).
- A **resume display** is the output of C001-REQ-1254 to C001-REQ-1256; the **session line** is
  the line `session <session ID>` of C001-REQ-1268.
- A start that meets a usage-error condition (C001-REQ-1223, C001-REQ-1235, C001-REQ-1262) ends
  with that usage error, whatever other requirement its flags would trigger (C001-IF-004: the
  usage checks run before any SDK call).

These terms go into `40-domain/glossary-delta.md`.

## One-shot prompt (C001-US-1201)

### C001-REQ-1201 — Run a prompt argument as a single-turn run
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started with a prompt argument and without the interactive flag, THE CLI app SHALL run the prompt as a single-turn run and exit after the run's result.
- **Rationale:** RC-41 headless mode; C001-DEC-004 (one-shot prompt). An empty prompt argument, or one of white space only, is a usage error (C001-REQ-1235), because the Messages API rejects an empty user message (RC-01).
- **Stories:** C001-US-1201
- **Priority:** Must
- **Acceptance:** C001-AC-1201.1

### C001-REQ-1202 — Print the result text in the text format
- **Pattern:** optional-feature
- **Statement:** WHERE the output format is `text`, which applies when the user selects no output format, THE CLI app SHALL write the result text of each turn whose result has `is_error` false to standard output, followed by a newline.
- **Rationale:** C001-DEC-010 (`text` is the default); RC-41. A result with `is_error` true writes nothing to standard output in this format; it is reported on standard error with its errors (C001-REQ-1232), so a script that reads standard output never takes an error description for an answer (C001-IF-004, section "Output").
- **Stories:** C001-US-1201
- **Priority:** Must
- **Acceptance:** C001-AC-1202.1

### C001-REQ-1203 — Run with the preset system prompt
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL run its queries with the runtime's preset system prompt.
- **Rationale:** F-10: Claude Code's headless mode uses the full prompt, unlike the SDK default (C001-REQ-1104). The preset ends with the environment block (C001-REQ-1106).
- **Stories:** C001-US-1201
- **Priority:** Must
- **Acceptance:** C001-AC-1203.1

### C001-REQ-1204 — Load the app's settings layers
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL run its queries with the user, project and local settings sources and the saved-permissions layer enabled.
- **Rationale:** Q-settingsdefault-01 and Q-policyfiles-01 (questions-log Round 1): the CLI app loads its own user layer under `~/.oxigent/`, the project layer subject to workspace trust (C001-US-0805), the local layer and the saved-permissions layer (C001-US-0707); it reads no Claude Code user-level or managed-policy file. Source selection is C001-REQ-0810; the saved-permission layer loads with the `local` source (C001-REQ-0806). The same sources decide CLAUDE.md loading (C001-REQ-1107).
- **Stories:** C001-US-1201
- **Priority:** Must
- **Acceptance:** C001-AC-1204.1

### C001-REQ-1205 — Fail clearly when no credential is available
- **Pattern:** unwanted-behaviour
- **Statement:** IF no credential source is available when a run starts, THEN THE CLI app SHALL end before any model request with an error that names the accepted credential sources.
- **Rationale:** Credential sources of C001-CAP-02 (C001-US-0201, C001-US-0202); API-key family only (C001-CON-06). Exit status per C001-REQ-1231; message on standard error per C001-REQ-1232.
- **Stories:** C001-US-1201
- **Priority:** Must
- **Acceptance:** C001-AC-1205.1

## Machine-readable output (C001-US-1202)

### C001-REQ-1206 — Write one JSON result per turn in the json format
- **Pattern:** complex
- **Statement:** WHERE the output format is `json`, WHEN a turn ends, THE CLI app SHALL write to standard output one JSON object on one line that holds the turn's result subtype, error flag, terminal reason, result text for a `success` subtype or errors list for an error subtype, session ID, usage, per-model usage and total estimated cost in USD.
- **Rationale:** C001-DEC-010 (`json`: one final result with text, session ID, usage and cost); RC-41; fields from the result message (C001-REQ-0128, C001-US-0106, C001-US-0207); record schema C001-IF-005. An error result is written here too, with its errors, and also reported on standard error (C001-REQ-1232). A single-turn run therefore writes exactly one object.
- **Stories:** C001-US-1202
- **Priority:** Must
- **Acceptance:** C001-AC-1206.1

### C001-REQ-1207 — Stream the run's messages in the JSON-lines format
- **Pattern:** optional-feature
- **Statement:** WHERE the output format is JSON-lines, THE CLI app SHALL write each message that the SDK produces for the run to standard output as one JSON object per line, in the order in which the SDK produces the messages.
- **Rationale:** C001-DEC-010 (JSON-lines stream of the Rust protocol types, the app's own documented format); C001-CON-09; F-06 message kinds (C001-US-0104). Records validate against the documented schema (C001-NFR-011). No streamed JSON input (C001-DEC-010).
- **Stories:** C001-US-1202
- **Priority:** Must
- **Acceptance:** C001-AC-1207.1

### C001-REQ-1208 — Keep standard output free of non-JSON text in JSON formats
- **Pattern:** state-driven
- **Statement:** WHILE the output format is `json` or JSON-lines, THE CLI app SHALL write nothing to standard output except the JSON records of C001-REQ-1206, C001-REQ-1207 or C001-REQ-1260.
- **Rationale:** Scripts parse standard output (C001-US-1202); prompts, warnings and errors go to standard error (C001-REQ-1214, C001-REQ-1232). Revised for Q-clilist-01 (questions-log Round 48): a session listing writes its session records (C001-REQ-1260). The resume display and the session line go to standard error (C001-REQ-1254, C001-REQ-1268).
- **Stories:** C001-US-1202
- **Priority:** Must
- **Acceptance:** C001-AC-1208.1

## Line-based multi-turn conversation (C001-US-1203)

### C001-REQ-1209 — Start a line-based conversation without a prompt argument
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started without a prompt argument and without the list-sessions flag while standard input is a terminal, THE CLI app SHALL start a line-based conversation in which each line the user enters at the input prompt is sent as the next user message of one session.
- **Rationale:** C001-DEC-004 (line-based multi-turn); built on the SDK `Client` (C001-US-0103). Lines entered while a turn runs are C001-REQ-1243; input around approval and trust prompts is C001-REQ-1244 and C001-REQ-1245 (Q-typeahead-02, questions-log Round 8). Revised for Q-clilist-01 (questions-log Round 48): a start with the list-sessions flag is a session listing (C001-REQ-1258), not a conversation.
- **Stories:** C001-US-1203
- **Priority:** Must
- **Acceptance:** C001-AC-1209.1

### C001-REQ-1210 — Continue after a prompt argument with the interactive flag
- **Pattern:** optional-feature
- **Statement:** WHERE the interactive flag is given together with a prompt argument, THE CLI app SHALL run the prompt as the first turn and then continue as a line-based conversation in the same session.
- **Rationale:** C001-US-1203 ("keep it open after one"); C001-DEC-010 allows further flags. The interactive flag while standard input is not a terminal is a usage error (C001-REQ-1235).
- **Stories:** C001-US-1203
- **Priority:** Must
- **Acceptance:** C001-AC-1210.1

### C001-REQ-1211 — End a line-based conversation
- **Pattern:** complex
- **Statement:** WHILE the CLI app waits for input in a line-based conversation, WHEN the user ends standard input, enters a line that consists only of the word `exit`, or sends an interrupt signal, THE CLI app SHALL close the session and exit with status 0.
- **Rationale:** C001-US-1203 leaves the end of a conversation to the requirements. End of input and an interrupt at the input prompt match terminal habits (RC-42 lists Ctrl+D and Ctrl+C); the word `exit` is not a slash command, so C001-NG-05 holds. An interrupt while a turn runs is C001-REQ-1239.
- **Stories:** C001-US-1203
- **Priority:** Must
- **Acceptance:** C001-AC-1211.1

### C001-REQ-1212 — Ignore empty lines
- **Pattern:** unwanted-behaviour
- **Statement:** IF the user enters an empty line or a line of white space only in a line-based conversation, THEN THE CLI app SHALL wait for the next line without sending a message.
- **Rationale:** Avoids empty user messages, which the Messages API rejects (RC-01).
- **Stories:** C001-US-1203
- **Priority:** Must
- **Acceptance:** C001-AC-1212.1

### C001-REQ-1213 — Keep the conversation open after a failed turn
- **Pattern:** unwanted-behaviour
- **Statement:** IF a turn of a line-based conversation ends with an error result, THEN THE CLI app SHALL report the error and wait for the next line with the session kept open.
- **Rationale:** A failed turn does not end the session (F-07 per-turn results, C001-US-0106); report on standard error per C001-REQ-1232.
- **Stories:** C001-US-1203
- **Priority:** Must
- **Acceptance:** C001-AC-1213.1

### C001-REQ-1243 — Send lines typed during a turn as later turns
- **Pattern:** complex
- **Statement:** WHILE a turn of a line-based conversation runs and no approval or trust prompt is shown, WHEN the user enters a line, THE CLI app SHALL send that line, in entry order, as the user message of a later turn after the running turn has ended, unless the CLI app shows an approval or trust prompt before that line is sent, in which case the line is discarded (C001-REQ-1244).
- **Rationale:** Q-typeahead-02 (questions-log Round 8, "Discard at prompts"): typed-ahead lines still become later turns, except input buffered when a prompt appears, which is discarded; this confirms the type-ahead first set under Q-typeahead-01. Each typed-ahead line becomes its own later turn; blank lines and the word `exit` keep their meaning (C001-REQ-1211, C001-REQ-1212); the line does not join the running turn through C001-REQ-0112. The exception clause and C001-REQ-1244 state the same rule from both sides, so a line can never be both sent and discarded (critic CR-20); routing table in C001-IF-004, terminal input.
- **Stories:** C001-US-1203
- **Priority:** Must
- **Acceptance:** C001-AC-1243.1

## Terminal permission prompt (C001-US-1204)

### C001-REQ-1214 — Ask for approval at the terminal
- **Pattern:** complex
- **Statement:** WHILE a terminal is attached, WHEN the permission engine asks for approval of a tool call, THE CLI app SHALL, once no earlier approval or trust prompt waits for an answer, show on standard error the tool name and its input and ask the user to choose allow once, deny, or allow always, the last choice offered only when the permission engine suggests permission updates for the call.
- **Rationale:** C001-DEC-004 (terminal permission prompt), built on the permission callback (C001-REQ-0748) and its suggested permission updates (C001-REQ-0749, F-12 suggestions). Read-only calls run concurrently (C001-REQ-0318, C001-REQ-0319; custom tools per C001-REQ-0320), so several approval requests can arrive together; showing one prompt at a time keeps each answer tied to the call on screen (C001-IF-004, permission handler). Control characters in the shown text are escaped (C001-REQ-1242); the updates that allow always would save are shown (C001-REQ-1246); input typed before the prompt appears never answers it (C001-REQ-1244, C001-REQ-1245). Web calls reach this prompt unless a rule the user configured or the `bypassPermissions` mode approves them (C001-DEC-006, C001-REQ-0603, C001-REQ-0704, Q-acceptedits-01). Allow always is withheld without a suggestion so that the app never invents a broad rule.
- **Stories:** C001-US-1204
- **Priority:** Must
- **Acceptance:** C001-AC-1214.1

### C001-REQ-1215 — Allow a tool call once
- **Pattern:** event-driven
- **Statement:** WHEN the user chooses allow once, THE CLI app SHALL answer the permission request with an allow decision that carries no permission update.
- **Rationale:** F-12 allow result (C001-US-0706).
- **Stories:** C001-US-1204
- **Priority:** Must
- **Acceptance:** C001-AC-1215.1

### C001-REQ-1216 — Allow a tool call and do not ask again
- **Pattern:** event-driven
- **Statement:** WHEN the user chooses allow always, THE CLI app SHALL answer the permission request with an allow decision that carries the permission updates suggested for the call (C001-REQ-0749), each with the `local` destination (C001-REQ-0757).
- **Rationale:** C001-DEC-009 refinement (Q-permpersist-01): the runtime saves updates with the `local` destination to the app's own per-project saved-permission file under `~/.oxigent/` (C001-REQ-0759), never to `.claude/settings.local.json` (C001-REQ-0819, C001-NG-07) and never to a project-level `.oxigent/` folder (Q-ownfiles-01). The saved updates apply to every later session in the project, so the prompt shows them before the user chooses (C001-REQ-1246), and the suggestion for a file read is a rule for that path, not a new working directory (C001-REQ-0768; critic CR-3).
- **Stories:** C001-US-1204
- **Priority:** Must
- **Acceptance:** C001-AC-1216.1

### C001-REQ-1246 — Show what allow always saves
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app offers allow always in an approval prompt, THE CLI app SHALL show in that prompt each permission update that allow always would save, with its kind and the rules, permission mode or directories it carries.
- **Rationale:** Critic CR-3: the consent "allow and not be asked again" (C001-US-1204) covers only what the user sees, and the updates stay in effect for every later session in the project (C001-REQ-1216, C001-REQ-0759). The suggestions are updates that approve the call on screen (C001-REQ-0749, C001-REQ-0768). The shown text is escaped (C001-REQ-1242); layout in C001-IF-004, permission handler.
- **Stories:** C001-US-1204
- **Priority:** Must
- **Acceptance:** C001-AC-1246.1

### C001-REQ-1217 — Deny a tool call
- **Pattern:** event-driven
- **Statement:** WHEN the user chooses deny, THE CLI app SHALL answer the permission request with a deny decision whose message states that the user denied the call.
- **Rationale:** F-12 deny result; the denial is reported in the run (C001-US-0708).
- **Stories:** C001-US-1204
- **Priority:** Must
- **Acceptance:** C001-AC-1217.1

## Terminal trust prompt (C001-US-1205)

### C001-REQ-1218 — Ask whether to trust a folder
- **Pattern:** complex
- **Statement:** WHILE a terminal is attached, WHEN the runtime calls the CLI app's trust handler, THE CLI app SHALL show the folder path and the names of the sensitive keys found and ask the user whether to trust the folder.
- **Rationale:** C001-DEC-009 refinement (Q-trust-01); both files count (Q-trustlocal-01, questions-log Round 7). The runtime calls the handler (C001-REQ-0829) before the first model request, and only when a loaded `.claude/settings.json` or `.claude/settings.local.json` holds a sensitive key and neither a trust option nor the trust record decides the folder (C001-REQ-0825, C001-REQ-0830); the CLI app loads every source (C001-REQ-0810) and never reads the trust record itself (C001-DEC-004, C001-NFR-013). Sensitive keys (C001-REQ-0823) and trust semantics are C001-US-0805; the SDK side is C001-US-0806. The question is asked at most once per run; a folder the user declined is asked about again at the next run (C001-REQ-1219). Prompt layout: C001-IF-004, trust handler.
- **Stories:** C001-US-1205
- **Priority:** Must
- **Acceptance:** C001-AC-1218.1

### C001-REQ-1219 — Remember a trust answer, never a refusal
- **Pattern:** event-driven
- **Statement:** WHEN the user answers the trust question, THE CLI app SHALL return from its trust handler (C001-REQ-0829) the decision trust and remember for the answer trust, and the decision do not trust, which is not recorded, for any other answer.
- **Rationale:** Q-trustno-01 (questions-log Round 6, "ask again next run"). Trust and remember makes the runtime add the folder to the trust record under `~/.oxigent/` (C001-REQ-0826), so the question is not asked again for that folder. Do not trust leaves the trust record unchanged, keeps the sensitive keys withheld for the run (C001-REQ-0823) and lets the next run in that folder ask again; the record holds trusted folders only (C001-REQ-0825, C001-REQ-0826). C001-DEC-009 (trust record kept in the app's own directory); C001-DEC-004 (the app uses only the SDK's public API, so the runtime writes the record); handler shape in C001-IF-001 §9, record format C001-IF-008.
- **Stories:** C001-US-1205
- **Priority:** Must
- **Acceptance:** C001-AC-1219.1

### C001-REQ-1220 — Answer do not trust when no terminal is attached
- **Pattern:** unwanted-behaviour
- **Statement:** IF no terminal is attached when the runtime calls the CLI app's trust handler, THEN THE CLI app SHALL answer do not trust.
- **Rationale:** Q-trustcli-01, confirmed by P-01 in questions-log Round 8 ("Handler answers no"); C001-US-1205 leaves the no-terminal case to the requirements, and withholding is the safe default (C001-CON-05, C001-DEC-006). Do not trust is never recorded (C001-REQ-0826), so a later run with a terminal asks. The runtime consults the trust record before it calls the handler (C001-REQ-0825, C001-REQ-0830), so a folder the user trusted earlier stays trusted in scripts and pipes; a trust option would decide before the record (C001-REQ-0829) and is therefore not used for this case (C001-IF-004, trust handler). The withheld keys are reported by the SDK (C001-REQ-0833) and printed as a warning (C001-REQ-1232).
- **Stories:** C001-US-1205
- **Priority:** Must
- **Acceptance:** C001-AC-1220.1

## Prompt display and typed input (C001-US-1204, C001-US-1205)

### C001-REQ-1242 — Escape control characters in standard-error output
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL write every control character (U+0000 to U+001F and U+007F to U+009F) and every Unicode bidirectional formatting character (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) that occurs in a value it writes to standard error — a tool name, tool input, folder path or permission update in a prompt, the text of a diagnostic, informational message or error, the result text or errors of a turn result, or a user prompt, tool call or final reply text of a resume display — as a visible escape sequence instead of the character itself, except a line feed at which the layout of C001-IF-004 starts a new line.
- **Rationale:** Prompt spoofing (architecture.md §6.1, asset "The user's approval decision"). The tool input comes from the model, which file or web content can steer; a folder name comes from the file system; key names and rule texts of an untrusted, cloned `.claude/settings.json` reach standard error as warnings (C001-REQ-0817, C001-REQ-0720, C001-REQ-0723) just before the trust prompt (critic CR-4). Raw terminal control sequences or reordering characters in any of these could redraw or disguise a prompt, so that the user approves something other than what is shown. Escaping keeps the shown text equal to the data the runtime acts on. In the CLI app only built-in tool names reach the approval prompt, because a call to an unavailable tool ends before the permission engine (C001-REQ-0316); the tool-name clause guards custom tools of later releases. Standard output is not escaped, so scripts receive result text unchanged (C001-REQ-1202). Applies to the approval prompt (C001-REQ-1214, C001-REQ-1246), the trust prompt (C001-REQ-1218), the reports of C001-REQ-1232 and the resume display (C001-REQ-1255, C001-REQ-1256); escape form and layout in C001-IF-004. Revised for Q-clireplay-01 (questions-log Round 48, "escaped"): the prompts, tool inputs and reply texts of a resumed session come from its transcript, and through the model from file or web content, and are shown just before the conversation goes on. The only escaped text on standard output is the prompt start of a text-format session list, which C001-REQ-1259 escapes in this form.
- **Stories:** C001-US-1204, C001-US-1205, C001-US-1211
- **Priority:** Must
- **Acceptance:** C001-AC-1242.1

### C001-REQ-1244 — Discard typed-ahead input when a prompt appears
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app shows an approval or trust prompt, THE CLI app SHALL discard all terminal input entered before the prompt was shown, including typed-ahead lines that wait to be sent.
- **Rationale:** Q-typeahead-02 (questions-log Round 8, "Discard at prompts"). Typed-ahead lines and prompt answers read the same terminal (C001-IF-004), so without this a queued line such as `a` or `y`, or a line typed just before the prompt appeared, would answer the prompt, possibly with allow always, and a line meant as a message would become a denial (critic CR-2). Only a line entered after the prompt is shown answers it (C001-REQ-1214, C001-REQ-1218). Discarded lines are not sent later; this is the exception that C001-REQ-1243 names, so the two statements agree (critic CR-20).
- **Stories:** C001-US-1204, C001-US-1205
- **Priority:** Must
- **Acceptance:** C001-AC-1244.1

### C001-REQ-1245 — Never send a prompt answer as a message
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL NOT send a line read as the answer to an approval or trust prompt as a user message.
- **Rationale:** Q-typeahead-02 (questions-log Round 8: prompt answers are never queued). Keeps an answer such as `y` out of the conversation.
- **Stories:** C001-US-1204, C001-US-1205
- **Priority:** Must
- **Acceptance:** C001-AC-1245.1

### C001-REQ-1248 — Restore terminal state before prompts and at exit
- **Pattern:** complex
- **Statement:** WHILE standard error is a terminal that interprets control sequences (on Windows, while virtual terminal processing is on, C001-IF-004), WHEN the CLI app has written to standard output a control character (U+0000 to U+001F or U+007F to U+009F) other than line feed and horizontal tab, THE CLI app SHALL write the restore sequence of C001-IF-004, section "Terminal state", to standard error before the first line of each later approval or trust prompt, each time a line-based conversation then returns to the input prompt, and before the CLI app exits, whatever its exit status.
- **Rationale:** Closes residual risk 2 of the critic re-review (90-critic-report.md, "Residual risks for gate G2"; architecture.md §6.1, asset "The user's approval decision"). Result text reaches standard output unescaped (C001-REQ-1242), because it is data for scripts (C001-REQ-1202, C001-REQ-1208); model-steered control sequences in it could leave terminal state that hides or distorts a later prompt (C001-REQ-1214, C001-REQ-1218). The critic left the fix to the architect without P-01; standard output stays unchanged. A run whose standard output holds no such character writes no restore sequence. The bytes and their order, the placement relative to the typed-ahead discard (C001-REQ-1244), the Windows condition (C001-CON-16) and the state left unreset are in C001-IF-004, "Terminal state".
- **Stories:** C001-US-1204, C001-US-1205
- **Priority:** Must
- **Acceptance:** C001-AC-1248.1

## Run option flags (C001-US-1206)

### C001-REQ-1221 — Select the model with a flag
- **Pattern:** optional-feature
- **Statement:** WHERE the model flag is given, THE CLI app SHALL run its queries with the model that the flag names.
- **Rationale:** C001-DEC-010 basic flags; model by alias or full ID (C001-US-0203).
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1221.1

### C001-REQ-1222 — Select the permission mode with a flag
- **Pattern:** optional-feature
- **Statement:** WHERE the permission-mode flag is given, THE CLI app SHALL start its queries in the permission mode that the flag names.
- **Rationale:** C001-DEC-010; modes of C001-US-0701. A mode the user selects counts as approval only for the calls it approves: `acceptEdits` approves file edits only, and of the modes only `bypassPermissions` approves web calls without a rule (C001-DEC-006, C001-REQ-0704, C001-REQ-0706, Q-acceptedits-01).
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1222.1

### C001-REQ-1223 — Require the opt-in flag for bypassPermissions
- **Pattern:** unwanted-behaviour
- **Statement:** IF the permission-mode flag selects `bypassPermissions` without the bypass opt-in flag, THEN THE CLI app SHALL end with a usage error before any model request.
- **Rationale:** `bypassPermissions` needs an explicit opt-in (C001-US-0701, F-12); the bypass opt-in flag passes that opt-in to the SDK.
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1223.1

### C001-REQ-1224 — Add tool rules with flags
- **Pattern:** optional-feature
- **Statement:** WHERE allowed-tools or disallowed-tools flags are given, THE CLI app SHALL pass their values as the allow rules of the allowed-tools query option and the deny rules of the disallowed-tools query option (C001-REQ-0714).
- **Rationale:** C001-DEC-010; rule syntax and evaluation per C001-US-0703. The options take the place of RC-29's command-line layer: their rules merge with the rules of every applied settings layer (C001-REQ-0813).
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1224.1

### C001-REQ-1225 — Limit the number of turns with a flag
- **Pattern:** optional-feature
- **Statement:** WHERE the max-turns flag is given, THE CLI app SHALL run its queries with the maximum number of turns that the flag gives.
- **Rationale:** C001-DEC-010; turn limit semantics per C001-US-0107.
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1225.1

### C001-REQ-1226 — Set the working directory with a flag
- **Pattern:** optional-feature
- **Statement:** WHERE the working-directory flag is given, THE CLI app SHALL use the directory that the flag names as the working directory of the session.
- **Rationale:** C001-DEC-010. The working directory decides the project settings files, the project context, the trust record and the session lookup of the continue flag (C001-US-0802, C001-REQ-1107, C001-REQ-1218, C001-REQ-1227).
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1226.1

### C001-REQ-1241 — Take the Git Bash path from the environment
- **Pattern:** optional-feature
- **Statement:** WHERE the environment variable `OXIGENT_GIT_BASH_PATH` is set to a non-empty value, THE CLI app SHALL pass that value as the Git Bash path option of its queries.
- **Rationale:** C001-IF-004 (Environment and "Options set on every run"): the architect chose an environment variable over a flag or a settings key, so the flag set stays that of C001-DEC-010. The option selects the `bash.exe` of the Bash tool on Windows (C001-REQ-0520) and has no effect on other platforms (C001-IF-001 §11); the start-up warning and the shell-not-found error name it (C001-REQ-0524, C001-REQ-0523).
- **Stories:** C001-US-1206
- **Priority:** Must
- **Acceptance:** C001-AC-1241.1

### C001-REQ-1247 — Take the WebFetch proxy opt-in from the environment
- **Pattern:** optional-feature
- **Statement:** WHERE the environment variable `OXIGENT_WEBFETCH_PROXY` is set to a non-empty value, THE CLI app SHALL run its queries with the WebFetch proxy opt-in.
- **Rationale:** Q-proxycli-01 (questions-log Round 9, "Environment variable"): like C001-REQ-1241, an environment variable gives the opt-in, so the flag set stays that of C001-DEC-010. The opt-in is the SDK option `web_fetch_via_proxy` (C001-IF-001 §7); with it, WebFetch page requests use the proxy variables with the literal-host check only (C001-REQ-0629, Q-proxy-01). Any non-empty value gives the opt-in; an unset or empty variable leaves page requests on the direct connection with the full check (C001-REQ-0628). No settings key sets the opt-in (C001-IF-001 §7), so a project settings file cannot weaken the check. Listed in C001-IF-004, Environment.
- **Stories:** C001-US-1206
- **Priority:** Should
- **Acceptance:** C001-AC-1247.1

## Continue and resume (C001-US-1207)

### C001-REQ-1227 — Continue the most recent session with a flag
- **Pattern:** optional-feature
- **Statement:** WHERE the continue flag is given, THE CLI app SHALL continue the most recent session of the working directory.
- **Rationale:** C001-DEC-010; SDK continue per C001-US-0902; the app's own sessions only (C001-DEC-009).
- **Stories:** C001-US-1207
- **Priority:** Must
- **Acceptance:** C001-AC-1227.1

### C001-REQ-1228 — Resume a session by ID with a flag
- **Pattern:** optional-feature
- **Statement:** WHERE the resume flag is given with a session ID, THE CLI app SHALL resume the session with that ID.
- **Rationale:** C001-DEC-010; SDK resume per C001-US-0903. A session found under another working directory continues in its recorded working directory, with a warning when the working-directory flag or the current directory names another one (C001-REQ-0929, C001-REQ-0930).
- **Stories:** C001-US-1207
- **Priority:** Must
- **Acceptance:** C001-AC-1228.1

### C001-REQ-1229 — Fail when there is no session to continue or resume
- **Pattern:** unwanted-behaviour
- **Statement:** IF the continue flag finds no session for the working directory, or the resume flag names a session ID that does not exist, THEN THE CLI app SHALL end with an error before any model request.
- **Rationale:** Explicit failure instead of a silent new session (constitution Principle 5). The continue flag sets the SDK's continue option together with the require-existing-session option (C001-REQ-0928), which overrides the SDK default of C001-REQ-0909; an unknown resume ID fails in the SDK (C001-REQ-0918). Exit status and message per C001-IF-004 (ERR-SES-001).
- **Stories:** C001-US-1207
- **Priority:** Must
- **Acceptance:** C001-AC-1229.1

## Scripts and unattended runs (C001-US-1208)

### C001-REQ-1230 — Exit with status 0 on success
- **Pattern:** event-driven
- **Statement:** WHEN a single-turn run ends with a result that is not an error, THE CLI app SHALL exit with status 0.
- **Rationale:** RC-41 (exit code 0 on success); a `success` subtype with the error flag set counts as an error (F-07).
- **Stories:** C001-US-1208
- **Priority:** Must
- **Acceptance:** C001-AC-1230.1

### C001-REQ-1231 — Exit with a non-zero status on failure
- **Pattern:** unwanted-behaviour
- **Statement:** IF a single-turn run ends with an error result, or the CLI app ends because of an error, THEN THE CLI app SHALL exit with a non-zero status.
- **Rationale:** RC-41 (non-zero on failure). Status values are listed in C001-IF-004, section "Exit codes" (C001-US-1208).
- **Stories:** C001-US-1208
- **Priority:** Must
- **Acceptance:** C001-AC-1231.1

### C001-REQ-1232 — Write errors and warnings to standard error
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL write to standard error its error messages, its warnings, and for each turn result with `is_error` true a report that names the terminal reason, or the subtype when the result has no terminal reason, followed by the result's errors list for an error subtype or its result text for a `success` subtype.
- **Rationale:** C001-US-1208 (error text on standard error); keeps standard output for results (C001-REQ-1208, C001-REQ-1202). Warnings include the runtime's diagnostics warnings (C001-US-0111) and withheld-key notices (C001-US-0806). The error result's fields come from C001-REQ-0128: an error subtype carries an errors list, a `success`-shaped `api_error` result carries its result text (C001-REQ-0225). Line formats per C001-IF-004, section "Output"; control and bidirectional characters in the reported values are escaped (C001-REQ-1242).
- **Stories:** C001-US-1208
- **Priority:** Must
- **Acceptance:** C001-AC-1232.1

### C001-REQ-1233 — Deny approval requests when no terminal is attached
- **Pattern:** complex
- **Statement:** WHILE no terminal is attached, WHEN the permission engine asks for approval of a tool call, THE CLI app SHALL answer with a deny decision whose message states that no terminal is available for approval.
- **Rationale:** F-12 (in `default` mode with no way to ask, a call that needs approval is denied); RC-41 unattended runs. The denial appears in the result's permission denials (C001-US-0708).
- **Stories:** C001-US-1208
- **Priority:** Must
- **Acceptance:** C001-AC-1233.1

### C001-REQ-1234 — Exit with status 143 on a termination signal
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app receives SIGTERM on Linux or macOS, or a Ctrl+Break event on Windows, THE CLI app SHALL exit with status 143 after cancelling the running query.
- **Rationale:** RC-41 (exit code 143 on SIGTERM) and RC-09 (the turn is left unfinished and unrecorded; process trees of running commands are terminated, C001-US-0504). Cancellation per C001-US-0108; latency per C001-NFR-002.
- **Stories:** C001-US-1208
- **Priority:** Must
- **Acceptance:** C001-AC-1234.1

### C001-REQ-1235 — Reject unknown flags and invalid flag values
- **Pattern:** unwanted-behaviour
- **Statement:** IF a command-line flag is unknown or has an invalid value, the prompt argument is empty or consists of white space only, the interactive flag is given while standard input is not a terminal, or neither a prompt argument nor the list-sessions flag is given while standard input is not a terminal and holds no text other than white space, THEN THE CLI app SHALL end with a usage error before any model request, with an exit status that differs from the status of a failed run.
- **Rationale:** Scripts can tell a usage mistake from a failed run (C001-US-1208); status values and messages in C001-IF-004 and errors.md §4 (ERR-CLI-001, ERR-CLI-005). The empty-prompt cases give the Messages API no empty user message (RC-01) and cover a script whose prompt variable is empty (C001-REQ-1201, C001-REQ-1236); a line-based conversation needs a terminal on standard input (C001-REQ-1210). Revised for Q-clilist-01 (questions-log Round 48): the empty-input case excludes a session listing, which does not read standard input (C001-REQ-1236); the flags that a session listing refuses are C001-REQ-1262.
- **Stories:** C001-US-1208
- **Priority:** Must
- **Acceptance:** C001-AC-1235.1

## Piped standard input (C001-US-1209)

### C001-REQ-1236 — Use piped input as the prompt
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started without a prompt argument and without the list-sessions flag while standard input is not a terminal, THE CLI app SHALL read standard input to its end and run the text as the prompt of a single-turn run.
- **Rationale:** RC-41 (piped standard input). C001-DEC-010 does not name piped input; P-01 kept C001-US-1209 in CHG-001 with priority Could (Q-pipedinput-01, questions-log Round 8, "Keep as Could"). Standard input that holds no text other than white space is a usage error (C001-REQ-1235). Revised for Q-clilist-01 (questions-log Round 48): a session listing does not read standard input, so a script or CI job can list sessions whatever its standard input holds (C001-REQ-1258).
- **Stories:** C001-US-1209
- **Priority:** Could
- **Acceptance:** C001-AC-1236.1

### C001-REQ-1237 — Combine piped input with a prompt argument
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started with a prompt argument while standard input is not a terminal and holds text, THE CLI app SHALL send as the user message the text read from standard input, followed by a blank line and the prompt argument.
- **Rationale:** RC-41 (piped input as context for the prompt). An empty standard input, as in CI jobs with no input, leaves the prompt argument alone.
- **Stories:** C001-US-1209
- **Priority:** Could
- **Acceptance:** C001-AC-1237.1

### C001-REQ-1238 — Reject piped input above 10 MiB
- **Pattern:** unwanted-behaviour
- **Statement:** IF the text on standard input exceeds 10 485 760 bytes, THEN THE CLI app SHALL end with an error before any model request.
- **Rationale:** RC-41 (piped input capped at 10 MB). An explicit error instead of a silent cut keeps the prompt the user sent (constitution Principle 5); recorded in the parity notes.
- **Stories:** C001-US-1209
- **Priority:** Could
- **Acceptance:** C001-AC-1238.1

## Interrupt with Ctrl+C (C001-US-1210)

### C001-REQ-1239 — Interrupt the running turn on Ctrl+C
- **Pattern:** complex
- **Statement:** WHILE a turn runs, WHEN the user sends an interrupt signal (Ctrl+C), THE CLI app SHALL interrupt the turn through the SDK so that the turn ends with its result recorded in the session.
- **Rationale:** RC-09 (an interrupt signal ends a turn properly); SDK interrupt C001-US-0108; process trees of running commands stop (C001-US-0504); latency per C001-NFR-002. A single-turn run then exits with a non-zero status (C001-REQ-1231). On Windows the requirement is not met when the parent process started the CLI app with Ctrl+C ignored; P-01 accepted that residual risk (Q-ctrlcinherit-01, 10-spec questions-log Round 14; C001-ADR-011 rule 8), recorded in the parity notes below.
- **Stories:** C001-US-1210
- **Priority:** Should
- **Acceptance:** C001-AC-1239.1

### C001-REQ-1240 — Return to input after an interrupted turn
- **Pattern:** event-driven
- **Statement:** WHEN an interrupted turn of a line-based conversation has ended, THE CLI app SHALL wait for the next line with the session kept open.
- **Rationale:** C001-US-1210 (stop a wrong direction without losing the conversation).
- **Stories:** C001-US-1210
- **Priority:** Should
- **Acceptance:** C001-AC-1240.1

## Resume display (C001-US-1211)

### C001-REQ-1254 — Show the resumed session and its last exchanges
- **Pattern:** complex
- **Statement:** WHILE the output format is `text` and a terminal is attached, WHEN the CLI app has opened a session through the continue flag or the resume flag, THE CLI app SHALL write to standard error, before the first new turn starts and before it reads the first line at the input prompt, the line `resumed session <session ID>` followed by the resume display of the session's last three exchanges, or of all its exchanges when the session has fewer than three.
- **Rationale:** Q-clireplay-01 (questions-log Round 48, "ID + last 3 exchanges"): the user sees which session goes on and where it stopped. It applies to every start that continues or resumes a session at a terminal, a single-turn run with a prompt argument included, because that run also continues the session. "At a terminal only … piped runs show nothing extra" is read with the term of this file: a terminal is attached when standard input and standard error are both terminals, so a run with piped input (C001-REQ-1236, C001-REQ-1237) or with standard error redirected shows nothing (C001-REQ-1257). A session with no exchange shows the `resumed session` line only. The exchanges are those that the SDK returns for a limit of 3 (C001-REQ-0935), counted over the whole transcript, the records before a compaction included (C001-REQ-0936). A continue or resume that fails (C001-REQ-1229, C001-REQ-0919) opens no session and shows nothing. A continued or resumed session always has a transcript, because the session lookup finds only transcripts (C001-IF-010 §4), so persistence settings do not change this requirement. Exchange content: C001-REQ-1255, C001-REQ-1256; layout, and the place of the display among start-up warnings such as C001-REQ-0930, in C001-IF-004.
- **Stories:** C001-US-1211
- **Priority:** Must
- **Acceptance:** C001-AC-1254.1

### C001-REQ-1255 — Show each exchange as its prompt, tool calls and reply
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL show each exchange of a resume display, oldest first, as its user prompt, then one line for each tool call of the exchange in call order, then its final reply text, with the user prompt and the final reply text in full.
- **Rationale:** Q-clireplay-01 (questions-log Round 48: "the last 3 user prompts and final reply texts, escaped … tool calls one line each"). Oldest first, the order in which the SDK returns them (C001-REQ-0935), puts the most recent exchange right above the input prompt. The prompt, the tool calls and the final reply text are those of C001-REQ-0937, so tool results, context messages and the synthetic results of interrupted calls (C001-REQ-0917) are not shown, and an exchange whose last model response holds no text, for example a turn interrupted during a tool call, shows no reply text. The values are escaped as C001-REQ-1242 requires; a line feed in a prompt or a reply text starts a new line of the layout (C001-IF-004). Prompts and reply texts are shown in full, also a piped prompt of up to 10 MiB (C001-REQ-1238): P-01's answer "Show in full" to Q-clireplay-02 (questions-log Round 50).
- **Stories:** C001-US-1211
- **Priority:** Must
- **Acceptance:** C001-AC-1255.1

### C001-REQ-1256 — Show each tool call of a resume display on one line
- **Pattern:** ubiquitous
- **Statement:** THE CLI app SHALL show each tool call of a resume display as one line that holds the tool name and the first 80 characters of the tool input serialised as JSON on one line, followed by `...` when the serialised input is longer than 80 characters.
- **Rationale:** Q-clireplay-01 (questions-log Round 48, "tool calls one line each"). The tool name and the whole tool input come from the SDK (C001-REQ-0937). A tool input can hold a whole file (Write), so the line shows only its start; the length of 80 characters is the one C001-IF-004 sets for this line. Characters are Unicode scalar values, as in C001-IF-012; the cut comes before the escape of C001-REQ-1242, and the JSON serialisation already writes every line feed of the input as an escape. Layout in C001-IF-004.
- **Stories:** C001-US-1211
- **Priority:** Must
- **Acceptance:** C001-AC-1256.1

### C001-REQ-1257 — No resume display in JSON formats or without a terminal
- **Pattern:** state-driven
- **Statement:** WHILE the output format is `json` or JSON-lines, or no terminal is attached, THE CLI app SHALL NOT write the `resumed session` line or a resume display.
- **Rationale:** Q-clireplay-01 (questions-log Round 48: "JSON and piped runs show nothing extra"). Scripts and logs keep the standard-error content of C001-REQ-1232; a JSON consumer finds the session ID in the records (C001-REQ-1206, C001-REQ-1207).
- **Stories:** C001-US-1211
- **Priority:** Must
- **Acceptance:** C001-AC-1257.1

### C001-REQ-1270 — Warn when the last exchanges cannot be shown
- **Pattern:** unwanted-behaviour
- **Statement:** IF the CLI app cannot read the exchanges of the session it has continued or resumed for a resume display, THEN THE CLI app SHALL write a warning after the `resumed session` line and go on with the run without a change of its exit status.
- **Rationale:** Q-clireplay-01 (questions-log Round 48) leaves this case open. The session itself is open, so the display is no reason to end the run; the warning keeps the missing exchanges visible (constitution Principle 5). The cases are the errors of the SDK's exchange reading (C001-REQ-0938, C001-REQ-0939, C001-REQ-0943, C001-REQ-0944). Warning text ERR-CLI-010 (errors.md §4), escaped (C001-REQ-1242); C001-IF-004, "Resume display".
- **Stories:** C001-US-1211
- **Priority:** Must
- **Acceptance:** C001-AC-1270.1

## Session list (C001-US-1212)

### C001-REQ-1258 — List the sessions of the working directory
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started with the list-sessions flag, THE CLI app SHALL write to standard output one entry for each session of the working directory, from the most recently modified transcript to the least recently modified one, each entry holding the session ID, the time the transcript was last modified, the number of turns and the start of the first user prompt, and exit with status 0.
- **Rationale:** Q-clilist-01 (questions-log Round 48, "--list-sessions flag"). The working directory is the working-directory flag's directory when that flag is given (C001-REQ-1226). The entries, their order and their values are those that the SDK's session listing returns (C001-REQ-0931, C001-REQ-0932), so the first entry is the session that the continue flag picks (C001-REQ-1227), unless that transcript cannot be read (C001-REQ-1266). A transcript without a user prompt shows 0 turns and an empty prompt start. The list goes to standard output in every format because it is the result of the start; standard input is not read (C001-REQ-1236). Sessions of SDK queries with persistence off have no transcript (C001-REQ-0925) and are not listed; the CLI app itself has no way to switch persistence off (C001-IF-004, "Options set on every run"). Time format and entry layout in C001-IF-004.
- **Stories:** C001-US-1212
- **Priority:** Must
- **Acceptance:** C001-AC-1258.1

### C001-REQ-1259 — One line per session in the text format
- **Pattern:** optional-feature
- **Statement:** WHERE the output format is `text`, THE CLI app SHALL write each entry of a session list as one line whose prompt start is the first user prompt with white space removed at both ends and each inner run of white space replaced by one space, cut to its first 50 characters and followed by `...` when it is longer, with every control character and bidirectional formatting character of C001-REQ-1242 left in it written as its visible escape sequence.
- **Rationale:** Q-clilist-01 (questions-log Round 48). The first user prompt is the whole prompt that the SDK returns (C001-REQ-0932). The spec has no display-length convention for the CLI app, so the length is set here: 50 characters keep an entry within a 120-column terminal next to the 36-character session ID, the time and the turn count. Characters are Unicode scalar values (C001-IF-012); the white-space step removes line feeds and tabs, so each session stays on one line, and the cut comes before the escape. The first prompt can hold control characters (piped text, C001-REQ-1236, or a session of another SDK application), so the prompt start is escaped although it is on standard output, unlike result text (C001-REQ-1242). The white-space step comes before the cut, so leading white space does not count towards the 50 characters. Field order and separators in C001-IF-004, "Session list".
- **Stories:** C001-US-1212
- **Priority:** Must
- **Acceptance:** C001-AC-1259.1

### C001-REQ-1260 — One JSON record per session in the JSON formats
- **Pattern:** optional-feature
- **Statement:** WHERE the output format is `json` or JSON-lines, THE CLI app SHALL write each entry of a session list to standard output as one JSON object on one line, whose prompt start is the prompt start of C001-REQ-1259, with the same white-space step, the same cut to 50 characters and the same `...` marker, without visible escape sequences.
- **Rationale:** Q-clilist-01 (questions-log Round 48: "one record per line with json/jsonl"). The prompt start is cut as in the text format: P-01's answer "Cut, same as text" to Q-clilistjson-01 (questions-log Round 51), one rule for both outputs, so a record stays short also for a piped first prompt of up to 10 MiB (C001-REQ-1238). Both formats give the same records, since a session listing has neither turn results nor a message stream (C001-REQ-1206, C001-REQ-1207). The JSON serialiser escapes the text as data (C001-REQ-1208). Field names (the prompt start is `first_prompt`) and the time format: C001-IF-004, "Session list"; record schema C001-IF-016.
- **Stories:** C001-US-1212
- **Priority:** Must
- **Acceptance:** C001-AC-1260.1

### C001-REQ-1261 — Empty list when the working directory has no session
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started with the list-sessions flag and session storage holds no session of the working directory, THE CLI app SHALL write nothing to standard output and exit with status 0.
- **Rationale:** Q-clilist-01 (questions-log Round 48). An empty list is a result, not an error, so a script needs no special case. The SDK returns an empty list in this case, a storage directory that does not exist yet included (C001-REQ-0934), and the listing creates none (C001-REQ-1264).
- **Stories:** C001-US-1212
- **Priority:** Must
- **Acceptance:** C001-AC-1261.1

### C001-REQ-1262 — Reject the list-sessions flag with a prompt or a session flag
- **Pattern:** unwanted-behaviour
- **Statement:** IF the list-sessions flag is given together with a prompt argument, the continue flag, the resume flag or the interactive flag, THEN THE CLI app SHALL end with a usage error with exit status 2 before it reads session storage.
- **Rationale:** Q-clilist-01 (questions-log Round 48). A session listing runs no turn, so these flags have no meaning with it. The output-format and working-directory flags apply to the listing (C001-REQ-1259, C001-REQ-1260, C001-REQ-1226); the other run option flags keep their value checks (C001-REQ-1223, C001-REQ-1235) and do not change the list. Message per C001-IF-004 and errors.md §4.
- **Stories:** C001-US-1212
- **Priority:** Must
- **Acceptance:** C001-AC-1262.1

## Session list without side effects (C001-US-1213)

### C001-REQ-1263 — List sessions without a model request or a credential
- **Pattern:** event-driven
- **Statement:** WHEN the CLI app is started with the list-sessions flag, THE CLI app SHALL produce the session list without sending a model request and without showing an approval or trust prompt, also when no credential source is available.
- **Rationale:** Q-clilist-01 (questions-log Round 48: "no model call"). A session listing starts no query, so the credential check of C001-REQ-1205, which applies when a run starts, the settings layers of C001-REQ-1204 and the trust question of C001-REQ-1218 do not apply to it; the SDK's listing sends no model request and needs no credential (C001-REQ-0942).
- **Stories:** C001-US-1213
- **Priority:** Must
- **Acceptance:** C001-AC-1263.1

### C001-REQ-1264 — Leave every file unchanged while listing
- **Pattern:** state-driven
- **Statement:** WHILE the CLI app produces a session list, THE CLI app SHALL NOT create, modify or delete a file or directory.
- **Rationale:** Q-clilist-01 (questions-log Round 48): the listing reads session storage through the SDK, which changes no file while it reads (C001-REQ-0940), so a listing on a fresh installation leaves no storage directory behind.
- **Stories:** C001-US-1213
- **Priority:** Must
- **Acceptance:** C001-AC-1264.1

### C001-REQ-1265 — List sessions without taking a session lock
- **Pattern:** state-driven
- **Statement:** WHILE the CLI app produces a session list, THE CLI app SHALL NOT take or wait for a session lock.
- **Rationale:** Q-clilist-01 (questions-log Round 48: no session lock that blocks a running session). The session lock marks a session open and makes a resume fail with session-in-use (C001-REQ-0919; C001-IF-010 §5); a listing that took or waited for it could hold up a session open in another process, or make a resume started at the same moment fail. The SDK's listing takes no session lock (C001-REQ-0941).
- **Stories:** C001-US-1213
- **Priority:** Must
- **Acceptance:** C001-AC-1265.1

### C001-REQ-1266 — Leave out a transcript that cannot be read, with a warning
- **Pattern:** unwanted-behaviour
- **Statement:** IF a transcript of the working directory cannot be read while the CLI app produces a session list, THEN THE CLI app SHALL leave that session out of the list and write to standard error a warning that names the transcript file.
- **Rationale:** Q-clilist-01 (questions-log Round 48) leaves this case open. The SDK's listing leaves the transcript out and emits the warning diagnostic ERR-DIAG-016 (C001-REQ-0933), which the CLI app writes as a `warning:` line (C001-IF-004, "Session list"); a file that is no transcript is no session and is left out without a warning (C001-REQ-0931). The other sessions are listed and the exit status stays 0 (C001-REQ-1258). The warning is escaped (C001-REQ-1242).
- **Stories:** C001-US-1213
- **Priority:** Must
- **Acceptance:** C001-AC-1266.1

### C001-REQ-1267 — Fail the listing when the working or storage directory is unavailable
- **Pattern:** unwanted-behaviour
- **Statement:** IF the working directory does not exist or is not a directory, or the storage directory cannot be resolved, when the CLI app is started with the list-sessions flag, THEN THE CLI app SHALL end with nothing written to standard output and with the error and exit status that a run gets in that case: the usage error with exit status 2 when the working-directory flag names a path that does not exist or is not a directory, and exit status 3 in the other cases.
- **Rationale:** The same outcome as a run, so a mistyped working-directory flag is not reported as a folder without sessions (C001-REQ-1261). A run whose working-directory flag names a path that does not exist or is not a directory ends with the usage error of C001-REQ-1235 (an invalid flag value, ERR-CLI-001) before any SDK call (C001-TS-1264); as every usage error, it comes before session storage is read (conventions of this file; C001-REQ-1262). A current directory that no longer exists, when the flag is not given, and a storage directory that cannot be resolved are SDK errors (ERR-CFG-004, ERR-STO-001) that end a run with exit status 3 (ERR-CLI-003); the SDK's listing fails with these errors (C001-REQ-0943, C001-REQ-0944). A storage directory that does not exist yet is no error (C001-REQ-1261). Status values and messages: C001-IF-004, "Exit codes", and errors.md §4.
- **Stories:** C001-US-1213
- **Priority:** Must
- **Acceptance:** C001-AC-1267.1

## Session line at the end of a conversation (C001-US-1214)

### C001-REQ-1268 — Write the session ID when a conversation of a session that can be resumed ends
- **Pattern:** complex
- **Statement:** WHILE the session of a line-based conversation is a continued or resumed session, or a new session whose transcript can be read back, WHEN the conversation ends through end of input, the word `exit` or an interrupt signal at the input prompt, through a termination signal, or through an SDK error that ends the CLI app after the session has opened, THE CLI app SHALL write the line `session <session ID>` to standard error before it exits.
- **Rationale:** Q-cliexitid-01 (questions-log Round 48, "Conversations only": "at every end of a terminal conversation"): the user can resume the session just left (C001-REQ-1228). Narrowed by P-01's answers "Leave it out" to Q-cliexitid-02 (questions-log Round 51) and "Follow exactly" to Q-cliexitid-03 (questions-log Round 52): the line names only a session that the resume flag can open. A continued or resumed session always qualifies, because the session lookup finds only transcripts (C001-IF-010 §4). A new session qualifies only when its transcript can be read back when the conversation ends; the transcript is created during the setup of the session's first turn (C001-IF-010 §1), since the CLI app has no way to switch persistence off (C001-IF-004, "Options set on every run"). There is no exception for a new session: when its transcript cannot be read back, no line is written (C001-REQ-1269). The five ends are those of C001-REQ-1211 (end of input, `exit`, interrupt at the input prompt; exit status 0), of C001-REQ-1234 (termination signal, at the input prompt or while a turn runs; exit status 143) and of C001-REQ-1231 (an SDK error after the session has opened; exit status 3, C001-IF-004, "Exit codes"). The line is written in every output format and whether or not standard error is a terminal; standard output keeps its content (C001-REQ-1208). The exit status stays that of the end. A start that fails before the session opens (C001-REQ-1229, C001-REQ-1235) holds no conversation and writes no line. The read-back check, the other conditions under which the CLI app writes the line, and its place relative to the terminal restore sequence (C001-REQ-1248) are in C001-IF-004, "Session line".
- **Stories:** C001-US-1214
- **Priority:** Must
- **Acceptance:** C001-AC-1268.1

### C001-REQ-1269 — No session line after other runs or for a new session that cannot be resumed
- **Pattern:** event-driven
- **Statement:** WHEN a single-turn run or a session listing ends, or a line-based conversation started without the continue flag and without the resume flag ends while the transcript of its session cannot be read back, THE CLI app SHALL NOT write a `session <session ID>` line.
- **Rationale:** Q-cliexitid-01 (questions-log Round 48: "single-turn runs unchanged"); a single-turn run keeps the standard error of C001-REQ-1232, also when it is interrupted (C001-REQ-1239) or terminated (C001-REQ-1234), and its JSON formats carry the session ID (C001-REQ-1206). A session listing opens no session (C001-REQ-1263). The conversation case is P-01's answers "Leave it out" to Q-cliexitid-02 (questions-log Round 51) and "Follow exactly" to Q-cliexitid-03 (questions-log Round 52), with no exception: a resume of the ID of a session whose transcript cannot be read back would fail (C001-REQ-0918, ERR-SES-001). A new session's transcript is created during the setup of its first turn (C001-IF-010 §1), so this holds for a new conversation that ends before a user message was sent in it, and also for one in which a user message was sent but no turn passed its setup: the first turn failed its setup (a storage failure) or was ended by an interrupt or a termination signal before its setup finished, and no later turn passed it. The read-back check is in C001-IF-004, "Session line".
- **Stories:** C001-US-1214
- **Priority:** Must
- **Acceptance:** C001-AC-1269.1

## Parity notes (input to DOD-G-07)

Reference: Claude Code 2.1.332 headless and interactive modes (C001-DEC-007; RC-41, RC-44).

| Requirement | Reference behaviour | Rust behaviour | Parity |
|---|---|---|---|
| C001-REQ-1201, C001-REQ-1210 | `claude -p "query"` is one-shot; `claude "query"` opens the interactive UI with that prompt | A prompt argument runs one-shot; the interactive flag keeps a line-based conversation open | Difference in flag shape; capability holds without a TUI (C001-NG-05) |
| C001-REQ-1206 | `json` holds the result of the run | One object per turn; a single-turn run writes exactly one | Holds for single-turn runs |
| C001-REQ-1207 | `stream-json` needs `--verbose`, offers partial messages and streamed JSON input | Own JSON-lines format of the Rust protocol types; no partial-message flag, no JSON input | Difference by decision (C001-DEC-010, C001-NG-02) |
| C001-REQ-1211 | Ctrl+D exits; Ctrl+C clears input and a second press exits (RC-42) | End of input, the word `exit`, or one interrupt at the input prompt | Difference: no input editing in a non-TUI app |
| C001-REQ-1214, C001-REQ-1233 | `-p` runs do not prompt; unattended runs use `--permission-prompts none` or a prompt tool (RC-41) | Terminal prompt whenever a terminal is attached; deny otherwise | Difference: the thin app prompts in one-shot runs (C001-DEC-004) |
| C001-REQ-1216 | "Don't ask again" writes `.claude/settings.local.json` (RC-29) | Saved to the app's per-project file under `~/.oxigent/` | Difference by decision (C001-DEC-009, C001-NG-07) |
| C001-REQ-1230, C001-REQ-1231, C001-REQ-1234 | 0 on success, non-zero on failure, 143 on SIGTERM (RC-41) | Same | Holds |
| C001-REQ-1238 | Piped input capped at 10 MB (RC-41) | Error above 10 485 760 bytes | Difference: error instead of a cap |
| C001-REQ-1239 | An interrupt signal (Ctrl+C) ends the running turn properly (RC-09) | Same, except on Windows when the parent process started the CLI app with Ctrl+C ignored: the CLI app inherits that setting, Ctrl+C does not interrupt the turn, and Ctrl+Break still cancels the query and ends the run with status 143 (C001-REQ-1234). Restoring Ctrl+C would need an `unsafe` console call (C001-CON-16) | Difference: accepted residual risk (Q-ctrlcinherit-01, 10-spec questions-log Round 14; C001-ADR-011 rule 8) |
| C001-REQ-1254, C001-REQ-1258 | `--continue` and `--resume` reopen a session in the interactive UI; sessions are chosen in a picker (RC-30) | A list-sessions flag prints the sessions of a folder; a continue or resume at a terminal shows the resumed session and its last 3 exchanges on standard error | Difference: no TUI (C001-NG-05); Q-clilist-01, Q-clireplay-01 |
| C001-REQ-1268 | Not documented in C001-R-003 | `session <id>` on standard error at the end of a line-based conversation of a continued or resumed session, or of a new session whose transcript can be read back | Rust-specific (Q-cliexitid-01, Q-cliexitid-02, Q-cliexitid-03) |
| — | `--bare`, `--json-schema`, `--input-format`, the rest of RC-44 | Not in CHG-001 | Later (C001-DEC-010) |
