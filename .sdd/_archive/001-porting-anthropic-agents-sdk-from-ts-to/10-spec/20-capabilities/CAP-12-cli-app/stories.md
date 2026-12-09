---
id: "C001-CAP-12"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "CLI app"
---
# C001-CAP-12 — CLI app: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-12.
The app is thin and non-TUI (C001-DEC-004) and uses only the SDK's public API, so it exercises
the SDK end to end (C001-DEC-004, Consequences). Binary name: `oxigent`; the app's own directory
is `~/.oxigent/` (Q-names-01, Q-names-02, questions-log Rounds 1–2).

### C001-US-1201 — Run a one-shot prompt from the command line
- **As a** P-03 CLI app user
- **I want** to pass a prompt as an argument and get the agent's final answer printed as text
- **So that** I can use the agent from my shell and from scripts
- **Value / outcome:** the headless mode of a coding agent in Rust
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** RC-41 headless mode; `text` is the default output format (C001-DEC-010). Credentials come from the environment or the key helper (C001-CAP-02). In the `text` format an error result goes to standard error, not standard output (C001-REQ-1202, C001-REQ-1232); an empty prompt argument is a usage error (C001-REQ-1235). Command-line contract: C001-IF-004.
- **Requirements:** C001-REQ-1201, C001-REQ-1202, C001-REQ-1203, C001-REQ-1204, C001-REQ-1205
- **Traces to:** C001-GOAL-04; RC-41; C001-DEC-004, C001-DEC-010

### C001-US-1202 — Get machine-readable output
- **As a** P-03 CLI app user
- **I want** to choose `json` output, one final result with the text, session ID, usage and cost, or a JSON-lines stream of the run's events
- **So that** scripts and other programs can consume the agent's work
- **Value / outcome:** scriptable agent runs
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** C001-DEC-010: the JSON-lines stream serialises the Rust protocol types, is documented as the app's own format and is not compatible with Claude Code's `stream-json` (C001-NG-02, C001-CON-09). No streamed JSON input (C001-DEC-010). Flag names and record schemas: C001-IF-004, C001-IF-005, C001-IF-006.
- **Requirements:** C001-REQ-1206, C001-REQ-1207, C001-REQ-1208
- **Traces to:** C001-GOAL-04; F-06; RC-41; C001-DEC-010; C001-NG-02

### C001-US-1203 — Hold a line-based multi-turn conversation
- **As a** P-03 CLI app user
- **I want** to start the app without a prompt, or keep it open after one, and type follow-up messages line by line, seeing each answer
- **So that** I can work with the agent interactively without a full terminal UI
- **Value / outcome:** conversational use in any terminal
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** C001-DEC-004 (line-based multi-turn). Built on the SDK `Client` (C001-US-0103). How a conversation ends (end of input, exit word) is set in requirements. A line typed while a turn runs becomes a later turn (C001-REQ-1243); when an approval or trust prompt appears, input typed before it is discarded (C001-REQ-1244; Q-typeahead-02, questions-log Round 8). The session ID is printed when a conversation ends (C001-US-1214).
- **Out of scope:** full terminal UI, slash commands and key bindings (C001-NG-05; RC-42, RC-43, later).
- **Requirements:** C001-REQ-1209, C001-REQ-1210, C001-REQ-1211, C001-REQ-1212, C001-REQ-1213, C001-REQ-1243
- **Traces to:** C001-GOAL-04; RC-41; C001-DEC-004; C001-NG-05; Q-typeahead-02

### C001-US-1204 — Approve tool calls at a terminal prompt
- **As a** P-03 CLI app user
- **I want** the app to ask me in the terminal before a tool call that needs approval, showing the tool and its input, and to let me allow once, allow and not be asked again, or deny
- **So that** I stay in control of what the agent does on my machine
- **Value / outcome:** human-in-the-loop safety for file, shell and web actions
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** C001-DEC-004 (terminal permission prompt), built on the permission callback (C001-US-0706). "Don't ask again" saves the suggested rule with the `local` destination to the app's per-project file under `~/.oxigent/`, never to `.claude/settings.local.json` (C001-DEC-009, C001-US-0707, C001-REQ-0759, C001-NG-07). Web calls prompt here unless a rule the user configured or the `bypassPermissions` mode approves them (C001-DEC-006, C001-US-0603, Q-acceptedits-01). Prompts appear one at a time, and control characters in the shown text and in other standard-error output are escaped so that a prompt cannot be spoofed (C001-REQ-1214, C001-REQ-1242). Before the user chooses "don't ask again", the prompt shows each update that choice would save (C001-REQ-1246). Input typed before a prompt appears never answers it, and an answer is never sent as a message (C001-REQ-1244, C001-REQ-1245; Q-typeahead-02). Terminal state that result text on standard output can leave is reset before each prompt (C001-REQ-1248).
- **Requirements:** C001-REQ-1214, C001-REQ-1215, C001-REQ-1216, C001-REQ-1217, C001-REQ-1242, C001-REQ-1244, C001-REQ-1245, C001-REQ-1246, C001-REQ-1248
- **Traces to:** C001-GOAL-04; F-12; RC-24; C001-DEC-004, C001-DEC-006, C001-DEC-009; Q-typeahead-02

### C001-US-1205 — Trust a folder from the terminal
- **As a** P-03 CLI app user
- **I want** the app to ask me whether to trust a folder whose project settings files hold sensitive keys, and to remember my answer when I trust the folder
- **So that** I decide whether a repository's committed settings may widen what the agent can do
- **Value / outcome:** informed consent for repository settings
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-12
- **Context & notes:** C001-DEC-009 refinement (trust step; record under the app's own directory `~/.oxigent/`, Q-names-02). Trust semantics are C001-US-0805; the SDK side is C001-US-0806, whose trust handler the app implements (C001-REQ-0829, C001-REQ-0830). Both `.claude/settings.json` and `.claude/settings.local.json` count (Q-trustlocal-01). A "do not trust" answer is not remembered: the app asks again at the next run in that folder (Q-trustno-01, questions-log Round 6; C001-REQ-1219). With no terminal attached the app answers "do not trust", and a folder trusted earlier stays trusted (C001-REQ-1220; Q-trustcli-01, confirmed in questions-log Round 8). The folder path is shown with control characters escaped (C001-REQ-1242); input typed before the question appears never answers it (C001-REQ-1244, C001-REQ-1245); terminal state left by result text is reset before the question (C001-REQ-1248).
- **Requirements:** C001-REQ-1218, C001-REQ-1219, C001-REQ-1220, C001-REQ-1242, C001-REQ-1244, C001-REQ-1245, C001-REQ-1248
- **Traces to:** C001-GOAL-04; RC-29; C001-DEC-009; Q-trustcli-01

### C001-US-1206 — Set run options with flags
- **As a** P-03 CLI app user
- **I want** flags for the model, the permission mode, allowed and disallowed tools, the maximum number of turns and the working directory
- **So that** I can adjust a run without editing settings files
- **Value / outcome:** per-run control from the command line
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** The basic RC-44 subset of C001-DEC-010; exact names and the further flags are in C001-IF-004 (C001-DEC-010). `bypassPermissions` needs the explicit opt-in of C001-US-0701. Flag values are passed as query options, which win over settings files (RC-29 command-line layer; C001-REQ-0812, C001-REQ-0813). The Git Bash path on Windows is set through the environment variable `OXIGENT_GIT_BASH_PATH`, not a flag (C001-REQ-1241). Likewise, the WebFetch proxy opt-in is given through the environment variable `OXIGENT_WEBFETCH_PROXY`, so WebFetch works where only a proxy reaches the internet (C001-REQ-1247; Q-proxycli-01, questions-log Round 9).
- **Out of scope:** the rest of RC-44 (later).
- **Requirements:** C001-REQ-1221, C001-REQ-1222, C001-REQ-1223, C001-REQ-1224, C001-REQ-1225, C001-REQ-1226, C001-REQ-1241, C001-REQ-1247
- **Traces to:** C001-GOAL-04; F-09; RC-29, RC-44; C001-DEC-010; Q-proxycli-01

### C001-US-1207 — Continue or resume a session from the command line
- **As a** P-03 CLI app user
- **I want** flags to continue the most recent session in the current directory or to resume a session by ID
- **So that** I pick up earlier work
- **Value / outcome:** work that spans terminal sessions
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-12
- **Context & notes:** Continue and resume flags of C001-DEC-010, over C001-US-0902 and C001-US-0903. The continue flag requires an existing session (C001-REQ-0928, C001-REQ-1229). A session resumed from another directory continues in the directory it was recorded in (C001-REQ-0929). Sessions are the app's own, not Claude Code's (C001-DEC-009). At a terminal the app shows the resumed session and its last exchanges (C001-US-1211); the sessions of a folder are listed with the list-sessions flag (C001-US-1212).
- **Requirements:** C001-REQ-1227, C001-REQ-1228, C001-REQ-1229
- **Traces to:** C001-GOAL-04; F-20; RC-30, RC-44; C001-DEC-009, C001-DEC-010

### C001-US-1208 — Use the app in scripts and unattended runs
- **As a** P-03 CLI app user
- **I want** exit status 0 on success and a non-zero status on failure, error text on standard error, and tool calls that need approval denied and reported when no terminal is attached
- **So that** I can run the agent in CI jobs and pipelines safely
- **Value / outcome:** dependable automation
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** RC-41 (exit statuses, including the status on termination signal; unattended runs); F-12 (in `default` mode with no way to ask, a call that needs approval is denied). Status values: C001-IF-004, section "Exit codes".
- **Requirements:** C001-REQ-1230, C001-REQ-1231, C001-REQ-1232, C001-REQ-1233, C001-REQ-1234, C001-REQ-1235
- **Traces to:** C001-GOAL-04; F-12; RC-41; C001-DEC-010

### C001-US-1209 — Pipe input on standard input
- **As a** P-03 CLI app user
- **I want** to pipe text into the app as the prompt, or as context for the prompt argument
- **So that** I can feed files and command output to the agent
- **Value / outcome:** composition with other command-line tools
- **Priority:** Could · **Size hint:** S · **Capability:** C001-CAP-12
- **Context & notes:** RC-41 (piped standard input with a size cap in Claude Code). RC-41 is in the slice; C001-DEC-010 does not name piped input, and P-01 kept this story in CHG-001 with priority Could (Q-pipedinput-01, questions-log Round 8).
- **Requirements:** C001-REQ-1236, C001-REQ-1237, C001-REQ-1238
- **Traces to:** C001-GOAL-04; RC-41; C001-DEC-010; Q-pipedinput-01

### C001-US-1210 — Interrupt a running turn with Ctrl+C
- **As a** P-03 CLI app user
- **I want** Ctrl+C to interrupt the running turn and stop its tool processes while the session stays saved
- **So that** I can stop a wrong direction without losing the conversation
- **Value / outcome:** control during long turns
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-12
- **Context & notes:** RC-09 (an interrupt signal ends the turn properly; a termination signal exits with the turn unrecorded); SDK interrupt (C001-US-0108); process trees (C001-US-0504). Further key bindings are RC-42 (later).
- **Requirements:** C001-REQ-1239, C001-REQ-1240
- **Traces to:** C001-GOAL-04; RC-09, RC-41; C001-DEC-004

### C001-US-1211 — See where a resumed session left off
- **As a** P-03 CLI app user
- **I want** the app to show, when I continue or resume a session at a terminal, which session it resumed and its last three exchanges
- **So that** I know where the work stopped before I type the next message
- **Value / outcome:** context for work that spans terminal sessions
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** Q-clireplay-01 (questions-log Round 48, "ID + last 3 exchanges"): on standard error, only with a terminal attached and in the `text` format; each prompt and final reply text, tool calls one line each, all escaped (C001-REQ-1242). A single-turn run with the continue or resume flag shows it too, since it continues the session; JSON formats and runs with piped input or redirected standard error show nothing extra. Prompts and replies are shown in full (Q-clireplay-02, Round 50). Builds on C001-US-1207.
- **Out of scope:** the full transcript and a flag for the number of exchanges (the other options of Q-clireplay-01); a terminal UI history view (C001-NG-05).
- **Requirements:** C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1270, C001-REQ-1242
- **Traces to:** C001-GOAL-04; RC-30; Q-cliplacement-01, Q-clireplay-01, Q-clireplay-02

### C001-US-1212 — List the sessions of a folder
- **As a** P-03 CLI app user
- **I want** a flag that lists the sessions of the current folder, or of the folder the working-directory flag names, newest first, each with its ID, last-modified time, number of turns and the start of its first prompt
- **So that** I can find the ID of the session I want to resume
- **Value / outcome:** sessions found without opening transcript files
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-12
- **Context & notes:** Q-clilist-01 (questions-log Round 48, "--list-sessions flag"): text, or one JSON record per line in the `json` and JSON-lines formats, on standard output. The exact flag name is in C001-IF-004 (C001-DEC-010 lets the spec fix further flags). The first entry is the session the continue flag picks (C001-REQ-1227). A folder without sessions gives an empty list with exit status 0. Neither a conversation nor piped input starts with the flag (C001-REQ-1209, C001-REQ-1235, C001-REQ-1236); standard output in the JSON formats holds only the session records (C001-REQ-1208).
- **Out of scope:** a picker on a bare resume flag and a `sessions` subcommand (the other options of Q-clilist-01); renaming, tagging or deleting sessions (C001-CAP-09 parity notes, later).
- **Requirements:** C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262
- **Traces to:** C001-GOAL-04; RC-30; C001-DEC-010; Q-cliplacement-01, Q-clilist-01

### C001-US-1213 — List sessions at any time without side effects
- **As a** P-03 CLI app user
- **I want** the session list to work without an API key, without changing any file and while other sessions of the folder run
- **So that** I can look up a session at any moment without disturbing running work
- **Value / outcome:** a safe look-up that needs no network
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-12
- **Context & notes:** Q-clilist-01 (questions-log Round 48): no model call; session storage (C001-IF-010) read only, with no session lock that could block a running session. A transcript that cannot be read is left out with a warning; a missing working directory fails as it does for a run.
- **Requirements:** C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267
- **Traces to:** C001-GOAL-04; C001-DEC-009; Q-clilist-01

### C001-US-1214 — See the session ID when a conversation ends
- **As a** P-03 CLI app user
- **I want** the app to print the ID of the session when I leave a conversation with `exit`, end of input or Ctrl+C at the input prompt, when the app is terminated, or when an SDK error ends the app after the session has opened
- **So that** I can resume that session later with the resume flag
- **Value / outcome:** no search for the ID of the session just left
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-12
- **Context & notes:** Q-cliexitid-01 (questions-log Round 48, "Conversations only"): one `session <id>` line on standard error at every end of a line-based conversation, exit statuses 143 and 3 included, in every output format; single-turn runs and session listings are unchanged. Only for a continued or resumed session, or for a new session that can be resumed, that is whose transcript can be read back (Q-cliexitid-02, questions-log Round 51; Q-cliexitid-03, "Follow exactly", Round 52): a new conversation that ends before a user message was sent, or in which no turn passed its setup, writes no line.
- **Requirements:** C001-REQ-1268, C001-REQ-1269
- **Traces to:** C001-GOAL-04; Q-cliplacement-01, Q-cliexitid-01, Q-cliexitid-02, Q-cliexitid-03
