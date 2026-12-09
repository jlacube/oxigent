---
id: "C001-SPEC-GLOSSARY"
artifact: spec/glossary-delta
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Glossary delta

Every term below is new: `.sdd/_living/glossary.md` does not exist yet
([current-state.md](../10-context/current-state.md)). Archiving this change creates it from this
file. Components are those of [architecture.md](../60-architecture/architecture.md) §2; interfaces
are registered in [50-interfaces/README.md](../50-interfaces/README.md).

## 1. Domain terms
| Term | Definition |
|---|---|
| Added directory | A directory that the additional-directories option, the `permissions.additionalDirectories` settings key or a permission update adds to the working directories. It grants file access only, never settings or CLAUDE.md discovery (C001-REQ-0743). |
| Agent-loop request | A model request of a turn's agent loop, as opposed to a summary request or a secondary request. Server-side web tools are never declared in it (C001-REQ-0601). |
| Agent step | One model request–response cycle plus the SDK-side work it triggers: message production, permission evaluation, tool dispatch, settings and session I/O, compaction bookkeeping (ideation G-6, C001-NFR-001). |
| Allow always | The CLI app's prompt choice that answers allow with the suggested permission updates, saved with the `local` destination; offered only when the prompt shows every update it would save (C001-REQ-1216, C001-REQ-1246; C001-IF-004, "Permission handler"). |
| Ask outcome | The state of a tool call that no rule, mode or built-in approval resolved, or that an ask rule matched (steps 2 and 6 of C001-REQ-0715). Its resolution is the permission callback, or a denial (C001-REQ-0703, C001-REQ-0705). |
| Available tool | A tool whose definition is sent to the model: selected by the tool selection (or default tool set), or registered as a custom tool, and not removed by a bare deny rule. Listed in the init message. |
| Base prompt | The runtime's short, tool-use-only system prompt sent when no system prompt option is set (C001-REQ-1104). Written from scratch and versioned (C001-CON-07). |
| Binary-extension list | The file extensions the Read tool refuses as binary, listed in C001-IF-012 §4 (C001-REQ-0411). |
| Built-in approval | Step 5 of C001-REQ-0715: the read-only command set (C001-REQ-0733) and read-only file tools inside the working directories (C001-REQ-0740). Never applies to a protected path or to a web call. |
| Built-in tool | One of the eight tools of the slice: Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch (C001-REQ-0317). |
| Bypass opt-in | The explicit application consent (`OptionsBuilder::allow_bypass_permissions(true)`; CLI flag `--allow-bypass-permissions`) without which `bypassPermissions` never takes effect (C001-REQ-0707, C001-REQ-0713). |
| Cache breakpoint | A `cache_control` marker on a request block; at most 4 per request, 5-minute lifetime (C001-REQ-0228, C001-REQ-0229; C001-IF-014 §4). |
| Cancellation | Ending a query or `Client` session from the application: work stops and the message stream ends with `Error::Cancelled` as its last item (C001-REQ-0140). Differs from interrupt (the session survives) and close (the running turn ends with its result first). |
| Case-insensitive file system | A file system on which names that differ only in letter case name the same file. There, path patterns of Read and Edit rules, protected-path names and working-directory membership compare without regard to case; assumed on Windows, checked per volume on macOS, assumed absent on Linux (C001-REQ-0737, C001-REQ-0738, C001-REQ-0742; C001-IF-011 §6). |
| Close | Ending a `Client` session gracefully: the running turn is interrupted and ends with its result message, no further turn starts, the stream ends without an error item (C001-REQ-0142). Closing a session that is already closing, closed or cancelled completes without error and without effect (C001-REQ-0154). |
| Cloud metadata address | One of the two single addresses outside the link-local ranges at which a cloud provider's instance metadata service hands out credentials in answer to a GET without headers: `100.100.100.200` (Alibaba Cloud, in 100.64.0.0/10) and `fd00:ec2::254` (AWS, in fc00::/7). Refused as a WebFetch host in every spelling like a link-local address, whatever approved the call (C001-REQ-0612, Q-webfetch-02; C001-IF-012 §10). The metadata endpoint 169.254.169.254 is a link-local address. |
| Compact boundary | The system message of subtype `compact_boundary` emitted when a compaction completes; carries the trigger (`auto` in CHG-001) and the context size before compaction (C001-REQ-1005). Also a transcript record kind (C001-IF-009). |
| Compaction | Replacing the conversation history of a session with a summary returned by a summary request, client-side, without beta API features (C001-REQ-1003). |
| Compaction prompt | The runtime's instruction text sent with a summary request; written from scratch and versioned (C001-CON-07). |
| Compaction threshold | The context size at which the runtime compacts before the next model request; default: the model's context window minus 33 000 tokens (C001-REQ-1002); configurable down to 100 000 tokens (C001-REQ-1016, C001-REQ-1017). |
| Console of the runtime process | On Windows, the console that the runtime process is attached to, for example the terminal window or pseudo-console from which the CLI app reads its input lines. A process attached to it can read the input records typed there. The runtime's four process starts (Bash tool commands, key-helper runs, the session query, the OS-version lookup) keep every process they start off it (C001-REQ-0532, C001-REQ-0242, C001-REQ-0775, C001-REQ-1113; defects D-057 and D-066; Q-winconsole-01, Q-d066-01). A runtime process without a console, such as a service, has none. |
| Context size | Sum of input, cache-read, cache-creation and output token counts in the usage of one model response (C001-CAP-10). |
| Credential | The secret that authenticates Messages API requests: an API key or a bearer token. Never logged or shown (C001-NFR-003). |
| Credential source | Where the selected credential came from, one of six values in fixed precedence: bearer-token option, API-key option, key-helper option, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_API_KEY`, `apiKeyHelper` settings key; a source set to the empty string counts as not set (C001-REQ-0203). Reported in the init message as `credential_source` (C001-IF-003). |
| Custom tool | A tool the developer registers with a name, description, JSON Schema input and an async handler (C001-REQ-0301); implemented through the `Tool` trait (C001-IF-001 §7). |
| Deepest existing ancestor | The longest leading part of a path that does not exist yet which does exist on disk; its symbolic links are resolved to form the resolved path that permission checks evaluate besides the lexical one (C001-REQ-0738; C001-IF-011 §8). |
| Default tool set | The built-in tools available when no tool selection is set: all eight built-in tools on every platform (C001-REQ-0312, C001-REQ-0452). |
| Diagnostic record | A warning or debug trace produced by the runtime, with a level, a message, an optional code and the session ID, delivered only to the diagnostic sink the application registers (C001-REQ-0151, C001-REQ-0152; C001-IF-001 §12). |
| Effective `env` entries | The variables given to tool subprocesses on top of the base environment: entries of the `env` settings key overlaid by entries of the `env` option, the option winning per name (C001-REQ-0515). |
| Empty base environment | The opt-in in which tool subprocesses start with the effective `env` entries only, not the runtime process's environment (C001-REQ-0517). |
| Environment block | The final part of the preset prompt stating working directory, platform, shell and OS version (C001-REQ-1106). |
| Error category | The class of a failed Messages API request carried by an assistant message's `error` field and the API retry message, from the set of C001-IF-003 `AssistantErrorCategory`; mapping in [errors.md](../50-interfaces/errors.md) §3. |
| Evaluating construct | A part of a Bash command that is no simple command and makes the shell evaluate text that the permission analysis does not see, of the kinds listed in C001-IF-011 §4.2 (for example an arithmetic command `(( … ))` or a `[[ … ]]` with `-v`). It counts as a subcommand with its own matching text, is never in the read-only command set, and an allow rule approves it only when the rule's specifier equals that text (C001-REQ-0726, C001-REQ-0727, C001-REQ-0728; defect D-027, Q-evalallow-01). |
| Evaluating subcommand | A subcommand through which the shell can evaluate a word as a variable name or an arithmetic expression, by the tests of C001-IF-011 §4.2 "Evaluating subcommands" (for example `printf -v NAME`, `let`, or a word whose value holds a subscript). An allow rule approves it only when the rule's specifier equals its matching text (C001-REQ-0726, C001-REQ-0727; defect D-027, Q-evalwords-01). |
| Exchange | A user prompt recorded in a session's transcript (a message record of origin `prompt`, C001-IF-009) together with the tool calls and the final reply text recorded after it and before the next user prompt. The final reply text is the text of the last model response among those records. The CLI app shows the last three exchanges in a resume display and counts them as the number of turns of a session listing (C001-REQ-1254, C001-REQ-1258; Q-clireplay-01). |
| Fallback model | A model of the ordered fallback list tried after a refusal or a persistent overload (C001-REQ-0214, C001-REQ-0215). |
| Final directory | The directory that a Bash command's report file names when the command's process has exited, taken as its physical path; decides the start directory of the next command (C001-REQ-0510 to C001-REQ-0512). The report file is a new temporary file per command, whose path the command receives in `OXIGENT_CWD_FILE` (C001-IF-001 §11) and into which the shell writes its current directory after the command (C001-IF-012 §9). Other outcomes: no directory report keeps the start directory without a notice (C001-REQ-0527); a report that names a directory outside the working directories or no existing directory by an absolute path resets to the working directory of the query with a notice (C001-REQ-0512, C001-REQ-0513); a start directory deleted before the next command starts resets to the working directory of the query with a notice, and a working directory of the query that is gone too gives an error result without running the command (C001-REQ-0531; C001-IF-012 §9). |
| Git Bash | The `bash.exe` of a Git for Windows installation, the only shell of the Bash tool on Windows (C001-REQ-0519). |
| Git Bash path option | `OptionsBuilder::git_bash_path`: when set, the Bash tool on Windows uses only that `bash.exe`, with no fallback to discovery; a missing file, the WSL launcher or its app-execution alias under `%LOCALAPPDATA%\Microsoft\WindowsApps` gives the shell-not-found error naming it (C001-REQ-0520, C001-REQ-0522). The CLI app sets it from the `OXIGENT_GIT_BASH_PATH` environment variable when that is non-empty (C001-REQ-1241; C001-IF-004). |
| Informational message | The system message of subtype `informational`, for example the report of withheld sensitive keys with tag `settings_not_in_effect` (C001-REQ-0833). |
| Init message | The first message of every session, system subtype `init` (C001-REQ-0119). |
| Input prompt | The state in which a line-based conversation of the CLI app waits for the next line: a line entered there is the next user message, a blank line is ignored, and `exit`, end of input or Ctrl+C closes the session (C001-REQ-1209, C001-REQ-1211, C001-REQ-1212; C001-IF-004, "Terminal input" and "Signals"). Differs from an approval or trust prompt, whose answer is never sent as a message (C001-REQ-1245). |
| Interrupt | Ending the running turn of a `Client` session from the application; the turn ends with an `error_during_execution` result and the session stays open (C001-REQ-0137). |
| Invalid-input error | `Error::InvalidInput` (ERR-INP-001): the rejection, before any model request, of a user message whose image data is empty or not valid base64 in the standard alphabet of RFC 4648 §4; the message is not added to the session (C001-REQ-0153). |
| JSON-lines format | The CLI app's own documented output format: one message of C001-IF-003 per line on standard output (C001-REQ-1207; C001-IF-006). Not compatible with Claude Code's `stream-json` (C001-CON-09). |
| Key helper | A user-configured shell command whose standard output, trimmed, is the API key (C001-REQ-0207); run through the shell of the Bash tool. |
| Lexical form | The absolute form of a path with its `.` and `..` components resolved textually, without resolving symbolic links; one of the two forms on which permission checks evaluate a path (C001-REQ-0738; C001-IF-011 §8). |
| Library crates | `oxigent`, `oxigent-protocol`, `oxigent-model`, `oxigent-core`, `oxigent-tools` (C001-CON-02). |
| Line-based conversation | The CLI app's multi-turn mode in which each entered line is the next user message of one session (C001-REQ-1209, C001-REQ-1210). |
| Link-local address | 169.254.0.0/16 in any IPv4 notation (dotted, integer, octal, hexadecimal) or an IPv4-mapped IPv6 form of it, or fe80::/10 in any IPv6 textual form; includes cloud metadata endpoints such as 169.254.169.254. Refused as a WebFetch host like a loopback address: written literally always, and as an address the host name resolves to on a direct connection (C001-REQ-0612, C001-REQ-0628, Q-webfetch-01; C001-IF-012 §10). Private-network (RFC 1918), unique-local (fc00::/7) and shared (100.64.0.0/10) addresses are not link-local and stay reachable after approval, except the two cloud metadata addresses. |
| Loopback address | 127.0.0.0/8 in any IPv4 notation (dotted, integer, octal, hexadecimal), `::1`, or an IPv4-mapped IPv6 form of 127.0.0.0/8. Refused as a WebFetch host: written literally always, and as an address the host name resolves to on a direct connection (C001-REQ-0612, C001-REQ-0628; C001-IF-012 §10). |
| Matching text | The text of a Bash subcommand that the specifier of a Bash rule is matched against, one for deny and ask rules and one for allow rules: the words that C001-IF-011 §4.3 leaves for that purpose, as written, joined by one space; redirections, here-documents and here-strings are never part of it (C001-IF-011 §4.4; C001-REQ-0726, C001-REQ-0728). An evaluating construct has its own matching text, the same for every rule kind. For a subcommand whose leading assignments C001-REQ-0732 keeps, an evaluating construct and an evaluating subcommand, an allow rule's specifier must equal it exactly. Deny and ask rules are also matched against the unquoted matching text. |
| Message stream | The single ordered asynchronous stream (`futures_core::Stream`) on which the SDK delivers every message of a session (C001-REQ-0101). |
| Mocked model client | The test implementation of the model-client trait (C001-IF-014 §1) used by unit tests and the C001-NFR-001 benchmark; no network. |
| Model alias | A short model name (`opus`, `sonnet`, `haiku`) that the model table maps to a model ID (C001-REQ-0211). |
| Model request | One Messages API request–response exchange. Kinds: agent-loop request, summary request, secondary request. |
| Model table | Release data compiled into `oxigent-model`: aliases, default model, the date of its last review, and per model ID the context window, thinking and effort support with the rule for disabled thinking (accepted, rejected, or accepted only up to effort level `high`; C001-REQ-0219), prior-read policy and prices, optionally in price tiers (C001-REQ-0232) (C001-CAP-02; C001-IF-015; Q-modeltable-01). Also called the model capability table (C001-CAP-04, C001-CAP-10). |
| Mount table (Git Bash) | The mounts of the session's Git Bash, each naming the Windows directory of a mount point such as `/` or `/tmp`. On Windows it gives the file of an absolute Git Bash path without a drive in a Bash word; it is read once per session from that Git Bash, with its `HOME`, and a session whose reading fails or gives an ambiguous mount line has none, so such paths cannot be resolved (C001-REQ-0774, C001-REQ-0734, C001-REQ-0736; C001-IF-011 §8 "Git Bash paths without a drive", items 3 and 6; defect D-038). |
| Mutating call | A tool call scheduled on its own: Write, Edit, Bash, and custom tools not declared read-only (C001-REQ-0319, C001-REQ-0320). |
| OS-version lookup | The runtime's reading of the operating-system version that the environment block states: on Windows the process `cmd /C ver` and on macOS the process `sw_vers -productVersion`, each started through the process runner of C001-COMP-016; on Linux a read of the version file `/proc/sys/kernel/osrelease`, which starts no process. A lookup that gives no version leaves `unknown` in the block, and the first completed lookup of a process serves every block of that process (C001-REQ-1106, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115; C001-IF-012 §9; defect D-066; Q-d066-01). |
| Page request | The HTTP GET the WebFetch tool sends to the call's URL (C001-REQ-0610 to C001-REQ-0616). |
| Partial view | A Read result that holds only the leading lines of a file because the whole file exceeded 25 000 tokens; it does not count as a read (C001-REQ-0406). |
| Permission callback | The application's `PermissionHandler` (TS `canUseTool`) that resolves the ask outcome (C001-REQ-0748; C001-IF-001 §8). |
| Permission update | A change to permission state carried by an allow decision: add, replace or remove rules, set mode, add or remove directories, each with one destination `session`, `project`, `local` or `user` (C001-REQ-0757). It acts only on the target layer of its destination: the session layer, the saved-permission file or the user settings file (C001-IF-011 §10). |
| Persisted session | A session whose transcript persistence is on (default). |
| Preset prompt | The runtime's full coding-agent system prompt, ending with the environment block; written from scratch and versioned (C001-REQ-1102, C001-CON-07). |
| Price tier | A band of one model's input and output prices in the model table, defined by a threshold in prompt tokens: the input and output tokens of a model request whose prompt tokens exceed the threshold are priced at the tier of the highest threshold it exceeds, and those of a request that exceeds no threshold at the model's base prices. Cache-read, cache-write and web-search prices are always the model's base prices (C001-REQ-0232; C001-IF-015; Q-modeltable-01). |
| Primary working directory | The working directory of the query (the `cwd` option, default the process's current directory at build time, C001-REQ-0148); for a resumed or continued session, the directory recorded in its transcript (C001-REQ-0929; C001-IF-001 §10). Anchors project settings, CLAUDE.md loading, trust and session storage. |
| Process tree | A command's shell process and every process it started; terminated as a unit on interrupt, cancel or timeout (C001-REQ-0518). |
| Programmatic settings | The settings value given in the query options; the highest settings layer, not subject to workspace trust (C001-REQ-0820). |
| Project context | The text assembled from project-context files, delivered as a context block in the conversation ahead of the first user prompt, never in the system prompt (C001-REQ-1107, C001-REQ-1108). |
| Project-context file | A file read into the project context: the user memory file, `CLAUDE.md`, `.claude/CLAUDE.md` and `CLAUDE.local.md` of the directories from the filesystem root to the working directory, and of subdirectories on demand (C001-REQ-1107, C001-REQ-1110). |
| Project key | The directory name under `projects/` in the storage directory derived from the canonical primary working directory (C001-IF-010 §3). |
| Prompt tokens | The input tokens of one model request's usage, its cache-read and cache-creation input tokens included and its output tokens excluded; they select the price tier (C001-REQ-0232). |
| Protected path | A path whose writes always need approval by the user or `bypassPermissions`: listed in C001-IF-011 §6 (C001-REQ-0741, C001-REQ-0742). |
| Read by the session | A file the session read with a Read call whose result was not a partial view; for the Edit tool also a single-file shell read (C001-REQ-0431). |
| Read-only call | A tool call that may run concurrently with neighbouring read-only calls: Read, Glob, Grep, WebFetch, WebSearch, and custom tools declared read-only (C001-REQ-0318 to C001-REQ-0320). |
| Read-only command set | The built-in, non-configurable set of shell commands approved without a prompt when every subcommand belongs to it, listed in C001-IF-011 §5 (C001-REQ-0733 to C001-REQ-0735). |
| Repository check | The test of C001-IF-011 §5 "Repository check" that a `git` subcommand must pass before the read-only command set approves it. It passes only when git, started in any directory the shell can be in, finds no repository or finds it through a `.git` entry whose configuration is a protected path, and the repository is no partial clone (C001-REQ-0734, C001-REQ-0735; defect D-035, Q-gitconfig-01). |
| Require-existing-session option | `OptionsBuilder::require_existing_session(true)`: together with the continue option, a query fails with `Error::SessionNotFound` before the first model request when session storage holds no session of the primary working directory, instead of starting a new session; without the continue option it has no effect. The CLI app's continue flag sets it (C001-REQ-0928, C001-REQ-1229). |
| Resolved form | The form of a path with its symbolic links resolved, for a path that does not exist yet those of its deepest existing ancestor; the second of the two forms on which permission checks evaluate a path, the stricter outcome applying (C001-REQ-0738; C001-IF-011 §8). A suggested Read or Edit update holds a rule for each form where the two rules differ under the case rule of C001-IF-011 §6, and the rule for the lexical form alone otherwise, as for a Windows path whose forms differ only in letter case (C001-REQ-0749, C001-REQ-0768; C001-IF-011 §9). |
| Result message | The message that ends a turn, with subtype, `is_error`, terminal reason, usage and cost (C001-REQ-0127, C001-REQ-0128). |
| Resume display | What the CLI app writes to standard error, in the `text` format and when a terminal is attached, after it has continued or resumed a session: the line `resumed session <session ID>`, then the session's last three exchanges, oldest first, each as its user prompt, one line per tool call and its final reply text, escaped (C001-REQ-1254 to C001-REQ-1257, C001-REQ-1270; Q-clireplay-01). |
| Retry policy | The maximum number of retries, the initial and maximum backoff delays and the header timeout of Messages API retries; defaults 10 retries, 1 s doubling to 32 s, 60 s header timeout; a `retry-after` value counts for at most 60 s; an inconsistent policy is a configuration error (C001-REQ-0221, C001-REQ-0223, C001-REQ-0235; C001-IF-001 §4). |
| Safe-variable list | The variable names whose leading assignments are ignored when matching allow rules and the read-only command set, listed in C001-IF-011 §4 (C001-REQ-0732). |
| Saved-permission file | The per-project file `projects/<key>/permissions.json` in the storage directory holding permission updates with the `project` or `local` destination; loaded as a layer directly above `.claude/settings.local.json` when the `local` source is selected (C001-REQ-0759, C001-REQ-0806; C001-IF-010). |
| Secondary request | A model request the WebFetch or WebSearch tool sends after approval to answer the call; counted in usage (C001-REQ-0606, C001-REQ-0620, C001-REQ-0627). |
| Sensitive keys | `permissions.allow`, `permissions.defaultMode`, `permissions.additionalDirectories`, `env` and `apiKeyHelper` of `.claude/settings.json` and of `.claude/settings.local.json`, withheld while the primary working directory is not trusted; the same keys of the user settings file, the saved-permission file and programmatic settings are never withheld (C001-REQ-0823; Q-trustlocal-01). |
| Server-side web search tool | The Messages API tool that runs web searches on Anthropic's side; used only inside the WebSearch tool's secondary request (C001-REQ-0620). |
| Server-side web fetch tool | The Messages API tool that fetches pages on Anthropic's side; not used in CHG-001 (C001-CAP-06 design note). |
| Session | One conversation identified by a session ID, with its turns, permission state and usage totals; persisted as a transcript unless persistence is off. |
| Session ID | A UUID (version 4, lowercase hyphenated) naming a session (C001-REQ-0901). |
| Session-in-use | The condition in which another query or process holds a session open (the session lock is held); resuming it without forking fails with `Error::SessionInUse` (C001-REQ-0919; [errors.md](../50-interfaces/errors.md) ERR-SES-002). |
| Session layer | The in-memory rule and directory layer of a query that holds the rules and directories set by permission updates with the `session` destination. It starts empty with each query, a resumed session included, is never saved to a file, and is kept across the reload at turn start (C001-REQ-0761, C001-REQ-0769, C001-REQ-0771, C001-REQ-0916; C001-IF-011 §10). |
| Session line | The line `session <session ID>` that the CLI app writes to standard error at every end of a line-based conversation (end of input, `exit`, Ctrl+C at the input prompt, termination signal, an SDK error that ends the app after the session has opened), in every output format, for a continued or resumed session or for a new session whose transcript can be read back; never after a single-turn run or a session listing, nor for a new session whose transcript cannot be read back (C001-REQ-1268, C001-REQ-1269; Q-cliexitid-01, Q-cliexitid-02, Q-cliexitid-03). |
| Session listing | A start of the CLI app with the list-sessions flag: it writes the sessions of the working directory to standard output, newest first, with no model request and no change to any file, and is neither a single-turn run nor a line-based conversation (C001-REQ-1258 to C001-REQ-1267; Q-clilist-01). |
| Session lock | The exclusive OS file lock on `sessions/<session-id>.lock` held while a query holds a session open (C001-IF-010 §5). |
| Session query | On Windows, a run of the session's Git Bash with a fixed script of builtins that prints the shell's `HOME` and its mount table, started at the first Bash permission check that needs either; its output is kept for the session. It runs at most once per session unless an interrupt or cancel ends it first, in which case the next such check runs it again (C001-IF-011 §8 item 5). Linux and macOS have none (C001-IF-011 §8 "Git Bash paths without a drive", items 3, 5 and 8; C001-REQ-0773, C001-REQ-0774, C001-REQ-0775). |
| Session storage | The `projects/<key>/sessions/` directories of the storage directory that hold transcripts (C001-REQ-0906; C001-IF-010). |
| Settings layer | One applied source of settings keys, from highest to lowest: programmatic settings, saved-permission file, `.claude/settings.local.json`, `.claude/settings.json`, user settings file (C001-REQ-0811). |
| Settings source | A value of the settings-sources option: `user`, `project` or `local` (C001-REQ-0801). |
| Shared project settings file | `.claude/settings.json` of the primary working directory (C001-CAP-08). |
| Shell-not-found error kind | `ToolErrorKind::ShellNotFound` (code ERR-TOOL-001) carried by the Bash tool's error result when no shell is found (C001-REQ-0523). |
| Single-turn run | A CLI app run started with a prompt argument (or piped input) and without the interactive flag (C001-REQ-1201). |
| Spill directory | The directory that holds a session's spill files: `projects/<key>/spill/<session-id>/` for a persisted session, a per-query temporary directory otherwise (C001-REQ-0926). |
| Spill file | A file holding the full text of an oversized tool result whose inline excerpt the model receives with the file path (C001-REQ-0321, C001-REQ-0322). |
| Stable prefix | The tool definitions, system prompt and project context at the head of every request, byte-identical while model, tool set, system prompt and effort are unchanged (C001-REQ-0227). |
| Stop reason | The Messages API `stop_reason` of a model response (`end_turn`, `tool_use`, `max_tokens`, `stop_sequence`, `pause_turn`, `refusal`, `model_context_window_exceeded`). |
| Storage directory | The app's own directory, `~/.oxigent` (`%USERPROFILE%\.oxigent` on Windows) or the directory of the storage-directory option (C001-REQ-0808; C001-IF-010). |
| Structured-syntax suffix | The `+json` or `+xml` ending of a media subtype (RFC 6839), for example `application/ld+json`; WebFetch accepts such content as text (C001-REQ-0618). |
| Subcommand | One simple command of a Bash command line after splitting on `&&`, `\|\|`, `;`, `\|`, `\|&`, `&` and newlines, at any nesting depth, including commands inside subshells, loop bodies and command substitutions wherever the shell expands them, also in the operand of a parameter or arithmetic expansion; each evaluating construct counts as one subcommand (C001-IF-011 §4.2; C001-REQ-0727, C001-REQ-0728); for allow rules and the read-only command set, a simple command made of redirections only is no subcommand (C001-IF-011 §4.2, §4.4 "Empty matching text"). |
| Summary request | The model request that compacts a conversation; never itself compacted (C001-REQ-1003, C001-REQ-1013). |
| Terminal is attached | Standard input and standard error of the CLI app are both terminals (C001-CAP-12). |
| Terminal reason | Why a turn ended, one of nine values in CHG-001 (C001-REQ-0130); each comes with a fixed result subtype, `prompt_too_long` and `rapid_refill_breaker` with `error_during_execution` (C001-IF-002 §5; C001-REQ-1013, C001-REQ-1014). |
| Terminal restore sequence | The CLI app's fixed sequence of terminal control sequences that resets graphic rendition, colours, character set, scroll region, autowrap, insert mode, cursor visibility and an open hyperlink. Written to standard error, when it is a terminal, before a prompt and before exit once the app has written a control character other than line feed and tab to standard output, so that terminal state left by result text cannot hide or distort a prompt (C001-IF-004, "Terminal state"). |
| Token estimate | The runtime's local token count for content not yet sent: `ceil(UTF-8 byte length / 4)` (C001-IF-012 §3). Used by the Read limits and the remaining-context check; reported context sizes come from API usage. |
| Tool call | One `tool_use` block of a model response, answered by exactly one tool result (C001-REQ-0105). |
| Tool result | The `tool_result` block answering one tool call, with content, an error flag and, for SDK consumers, an optional error kind (C001-IF-002 §3). |
| Tool selection | The list of built-in tool names the developer makes available; unset means the default tool set (C001-REQ-0312, C001-REQ-0313). |
| Transcript | The JSON Lines file of one persisted session in session storage, in the format of C001-IF-009 (C001-REQ-0905). |
| Transcript persistence | The switch (default on) that makes the runtime write a transcript (C001-REQ-0925). |
| Trust handler | The application's async callback answering whether to trust the primary working directory: trust once, trust and remember, or do not trust, the last never remembered (C001-REQ-0829, C001-REQ-0830; C001-IF-001 §9). |
| Trust option | The query option that decides the trust of the primary working directory for one query, trusted or not trusted, before the trust record is consulted; it is never recorded (`OptionsBuilder::trust_decision`, C001-REQ-0829). |
| Trust record | `trust.json` in the storage directory: the canonical paths of trusted folders only, each with the time trust was given, added by a "trust and remember" answer. A listed folder is trusted for `.claude/settings.json` and `.claude/settings.local.json`; a "do not trust" answer is never recorded, so the question comes again at a later query (C001-REQ-0825, C001-REQ-0826; Q-trustno-01; C001-IF-008). |
| Turn | The processing of one or more user messages from the first model request to exactly one result message (or cancellation); contains one or more model requests (C001-REQ-0127). |
| Typed-ahead line | A line the user enters in a line-based conversation while a turn runs and no approval or trust prompt is shown. The CLI app keeps it in its type-ahead queue and, after the turn ends, handles it as if entered at the input prompt, one turn per line; an approval or trust prompt that appears first discards it (C001-REQ-1243, C001-REQ-1244; C001-IF-004, "Terminal input"; Q-typeahead-02). |
| Unquoted matching text | The second text of a Bash subcommand that deny and ask rules are matched against, besides its matching text: its words with quotes and escapes removed as the shell removes them, after the removal of leading assignments and wrappers for deny and ask rules, which here also removes a leading `exec` or `env` (C001-IF-011 §4.4 "Texts for deny and ask rules"; C001-REQ-0728, C001-REQ-0730; defect D-036, Q-denyrewrite-01). Allow rules and the read-only command set do not use it. |
| Unspecified address | `0.0.0.0` (in any IPv4 notation) or `::`; refused as a WebFetch host like a loopback address: written literally always, and as an address the host name resolves to on a direct connection (C001-REQ-0612, C001-REQ-0628). |
| Usage error | A CLI app failure caused by the command line or its input, reported before any model request with exit status 2: unknown flag, invalid flag value or rule, conflicting flags, `bypassPermissions` without the opt-in flag, an empty or white-space prompt argument, no prompt argument and no list-sessions flag with empty piped input, the interactive flag without a terminal on standard input, or the list-sessions flag with a prompt argument, the continue, resume or interactive flag (C001-REQ-1223, C001-REQ-1235, C001-REQ-1262; C001-IF-004). |
| User info (of a URL) | The part of a URL's authority up to and including its last `@`, such as `user:pass@`, delimited by the rule of [errors.md](../50-interfaces/errors.md) "URLs in texts". The user info is the only secret part of the base URL and of a proxy variable, whatever source sets them (C001-NFR-003); error and diagnostic texts show any URL's user info as `***@` (C001-REQ-0236, C001-REQ-0237; C001-IF-001 §12, §13; Q-dod017obs-01). |
| User memory file | `CLAUDE.md` in the storage directory, loaded first into the project context when the `user` source is selected (C001-REQ-1107). |
| User settings file | `settings.json` in the storage directory, loaded by the `user` source (C001-REQ-0803; C001-IF-007). |
| Visible escape sequence | The text `\u{<hex>}` (lowercase hexadecimal, no leading zeros) the CLI app writes in place of a control character (U+0000 to U+001F, U+007F to U+009F) or a bidirectional formatting character (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) that occurs in any value it writes to standard error: the tool name, tool input, folder path and permission updates of a prompt, the text of a diagnostic, informational message or error, the result text or errors of a turn result, and the user prompts, tool calls and final reply texts of a resume display. Only a line feed at which the layout of C001-IF-004 starts a new line is kept; the app's own fixed texts are written as they are (C001-REQ-1242; C001-IF-004, "Escaping of untrusted text"). On standard output only the prompt start of a text-format session list is escaped, line feeds included (C001-REQ-1259). |
| Web search error | An error that the server-side web search tool reports for one search inside a response with HTTP status 200: a `web_search_tool_result` block whose content holds an `error_code`, for example `max_uses_exceeded` once the 8 searches of C001-REQ-0621 are spent. It is not a rejection of the tool for the account or the model. The WebSearch tool ignores it when the response holds at least one search result, and otherwise returns an error result naming its `error_code` (C001-REQ-0620, C001-REQ-0625; C001-IF-012 §11; Q-websearcherr-01). |
| WebFetch proxy opt-in | `OptionsBuilder::web_fetch_via_proxy(true)`: WebFetch page requests then use the proxy variables `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY`, protected by the literal-host checks only; without it they connect directly to checked, pinned addresses. No settings key and no environment variable read by the SDK sets it. The CLI app gives it when `OXIGENT_WEBFETCH_PROXY` is set to a non-empty value (C001-REQ-0628, C001-REQ-0629, C001-REQ-1247; C001-IF-001 §7, C001-IF-004, C001-IF-012 §10; Q-proxycli-01). |
| Working directories | The primary working directory plus every added directory (C001-REQ-0739). |
| Workspace trust | The state of the primary working directory, trusted or not, that decides whether the sensitive keys of `.claude/settings.json` and `.claude/settings.local.json` apply (C001-REQ-0823, C001-REQ-0824). |

## 2. System names (allowed after `THE` in EARS statements)
| Name | Component |
|---|---|
| SDK | C001-COMP-014 |
| runtime | C001-COMP-003 |
| permission engine | C001-COMP-005 |
| CLI app | C001-COMP-015 |
| Read tool | C001-COMP-011 |
| Write tool | C001-COMP-011 |
| Edit tool | C001-COMP-011 |
| Glob tool | C001-COMP-011 |
| Grep tool | C001-COMP-011 |
| Bash tool | C001-COMP-012 |
| WebFetch tool | C001-COMP-013 |
| WebSearch tool | C001-COMP-013 |
| workspace | C001-COMP-014 |

Notes: requirements write these names with "the" ("THE SDK SHALL"). **SDK** is the facade
`oxigent`, the public entry to the library crates; the behaviour behind it is realized by
C001-COMP-002 to C001-COMP-013 and C001-COMP-016 as listed in their Realizes fields. **runtime**
is the agent runtime of `oxigent-core`, whose responsibilities are allocated to C001-COMP-004 to
C001-COMP-010 and C001-COMP-016. **workspace** (C001-NFR-004, C001-NFR-005, C001-NFR-010,
C001-NFR-012, C001-NFR-014, C001-NFR-015) is the Cargo workspace of all components
C001-COMP-001 to C001-COMP-016; it is mapped to the facade, the published root of the dependency
graph.

## 3. TypeScript SDK terms and Rust names
Constitution, Language & conventions; reference `@anthropic-ai/claude-agent-sdk` 0.3.332
(C001-DEC-007). Rust names follow RFC 430. Signatures: C001-IF-001 and C001-IF-002.

| TypeScript SDK term | Rust name | Note |
|---|---|---|
| `query({prompt, options})` | `oxigent::query(prompt, options)` | Returns `Query`, a `Stream<Item = Result<Message, Error>>` |
| `Query` (AsyncGenerator) | `oxigent::Query` | Plus `cancel()` and `cancel_handle()` |
| Streaming input (`AsyncIterable<SDKUserMessage>`), `streamInput` | `oxigent::Client::send` | `Client::connect` returns `(Client, MessageStream)` |
| `Query.interrupt()` | `Client::interrupt()` | |
| `Query.setPermissionMode()` | `Client::set_permission_mode()` | Returns the mode in effect |
| `Query.close()` | `Client::close()` | |
| `Options` | `oxigent::Options`, built by `OptionsBuilder` | Validated by `build()` |
| `abortController` / `AbortError` | `CancelHandle` / `Error::Cancelled` | |
| `cwd`, `additionalDirectories` | `cwd`, `add_dir` / `additional_directories` | |
| `maxTurns`, `maxBudgetUsd` | `max_turns`, `max_budget_usd` | 0 rejected (C001-REQ-0135) |
| `includePartialMessages` | `include_partial_messages` | |
| `model`, `fallbackModel` | `model`, `fallback_models` | Ordered list instead of a comma string |
| `thinking`, `effort` | `Thinking`, `Effort` | |
| `systemPrompt` | `SystemPrompt` | `Custom`, `Preset { append }`; unset means base prompt |
| `tools`, `allowedTools`, `disallowedTools` | `tools`, `allowed_tools`, `disallowed_tools` | |
| `permissionMode`, `allowDangerouslySkipPermissions` | `PermissionMode`, `allow_bypass_permissions` | |
| `canUseTool` | `PermissionHandler` (any `Fn(PermissionRequest) -> impl Future`) | Settles C001-AS-03 |
| `PermissionResult` (`allow`, `deny`) | `PermissionDecision::{Allow, Deny}` | |
| `PermissionUpdate`, destinations `userSettings`, `projectSettings`, `localSettings`, `session` | `PermissionUpdate`, `UpdateDestination::{User, Project, Local, Session}` | No `cliArg` |
| `settingSources` | `setting_sources`, `SettingSource::{User, Project, Local}` | Default: none (C001-REQ-0802) |
| `settings` | `settings` (typed `Settings`) or `settings_json` (text) | |
| `env` | `env`, `env_unset`, `empty_base_env` | Merges, does not replace (C001-REQ-0515) |
| `continue`, `resume`, `forkSession`, `persistSession` | `continue_session`, `resume`, `fork_session`, `persist_session` | Plus `require_existing_session` |
| `stderr`, `debug` | `diagnostics` (`DiagnosticSink`) | |
| `tool()` | `oxigent::tool()` / `Tool` trait | Bare tool names, no `mcp__` prefix |
| `CallToolResult` | `ToolOutput` | Text and image content |
| `createSdkMcpServer()` | — | Later (RC-37) |
| `SDKMessage` | `oxigent::Message` | `#[non_exhaustive]` enum with `Unknown` |
| `SDKAssistantMessage` | `AssistantMessage` | |
| `SDKUserMessage` | `UserMessage` | |
| `SDKResultMessage` | `ResultMessage` | |
| `SDKSystemMessage` (`init`) | `SystemMessage::Init(InitMessage)` | `apiKeySource` → `credential_source`; `claude_code_version` → `oxigent_version` |
| `SDKStatusMessage` | `SystemMessage::Status(StatusMessage)` | |
| `SDKCompactBoundaryMessage` | `SystemMessage::CompactBoundary(CompactBoundaryMessage)` | |
| `SDKAPIRetryMessage` | `SystemMessage::ApiRetry(ApiRetryMessage)` | |
| `SDKPermissionDeniedMessage` | `SystemMessage::PermissionDenied(PermissionDeniedMessage)` | |
| `SDKInformationalMessage` | `SystemMessage::Informational(InformationalMessage)` | |
| `SDKPartialAssistantMessage` (`stream_event`) | `StreamEventMessage` | |
| `SDKAssistantMessageError` | `AssistantErrorCategory` | |
| `terminal_reason`, `stop_reason` | `TerminalReason`, `StopReason` | Open enums with `Unknown(String)` |
| `modelUsage`, `total_cost_usd`, `permission_denials` | `model_usage`, `total_cost_usd`, `permission_denials` | snake_case throughout |
| `uuid`, `session_id` | `MessageId`, `SessionId` | Newtypes over UUIDs |
| `CLAUDE_CONFIG_DIR` | `storage_dir` option | |
| `~/.claude/settings.json`, `~/.claude/projects/`, `~/.claude.json` (trust) | `~/.oxigent/settings.json`, `~/.oxigent/projects/`, `~/.oxigent/trust.json` | C001-DEC-009 |
