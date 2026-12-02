# Parity notes

Differences between oxigent and the reference implementations it ports (constitution
Principle 1, DOD-G-07, C001-CON-03).

| Reference | Version |
|---|---|
| TypeScript Claude Agent SDK (`@anthropic-ai/claude-agent-sdk`) | 0.3.332 |
| Claude Code CLI (oracle for `@oracle` scenarios, C001-DOD-013) | 2.1.332 |

Each section lists, for one capability, the behaviour that differs from the reference or the
outcome of an `@oracle` run. Status is `match` or `parity note`.

## C001-CAP-01 — Query API and agent loop

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0103 | An error result is followed by a thrown error carrying the failure text | The stream ends normally after the result; the consumer reads the subtype and `is_error` | parity note | CAP-01 requirements, F-04 |
| C001-REQ-0119 | The init message lists MCP servers, slash commands, skills, plugins, agents, output style, betas, capabilities and `claude_code_version` | Only the facts of this slice; the SDK version takes the place of `claude_code_version` | parity note | CAP-01 requirements |
| C001-REQ-0135 | `maxTurns: 0` means unlimited; `maxBudgetUsd: 0` is rejected | A max-turns limit of 0 is rejected too (ERR-CFG-001) | parity note | F-07 |
| C001-REQ-0136 | Prices only for its own models; no check | A budget with an unpriced model (such as a gateway model) is rejected at build (ERR-CFG-003) | parity note | CAP-01 requirements |
| C001-REQ-0142 | `close()` ends the CLI process at once | The running turn is interrupted and still yields its result; queued messages are discarded | parity note | F-04 |
| C001-REQ-0143, C001-REQ-0144 | One `AbortError` class; other failures are plain errors ("ProcessTransport is not ready for writing") | Typed `Error` variants with stable codes (`SessionClosed`, ERR-SES-003, and the rest of C001-IF-001 §13) | parity note | F-14 |
| C001-REQ-0150, C001-REQ-0151 | CLI-process options; `stderr` and `debug` callbacks forward the child's output | No process options; the in-process runtime delivers diagnostic records to a `DiagnosticSink` (optional `tracing` forwarding) | parity note | F-09 |

## C001-CAP-02 — Model client and authentication

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0203 | No credential options; environment and settings only; Claude Code OAuth and credential store accepted | Options set in code come first; `CLAUDE_CODE_OAUTH_TOKEN` and Claude Code's credential store are not sources | parity note | F-03 |
| C001-REQ-0206 | Starts with `apiKeySource: none` and reports the authentication failure in band | The start fails with `Error::MissingCredential` (ERR-AUTH-001) before any request | parity note | F-03, F-07 |
| C001-REQ-0213, C001-REQ-0214 | Fallback chain in one comma-separated string; a `model_refusal_fallback` message reports the switch | An ordered list; the switch shows in the per-model usage | parity note | F-09, F-32 |
| C001-REQ-0216 | Thinking `display` (`summarized`, `omitted`) | Not carried in this release; adding it later is additive | parity note | F-32 |
| C001-REQ-0241 | — | Redirects from the Messages API are never followed; a 3xx answer is a non-retried API error naming the status | parity note | Q-apiredirect-01 |

## C001-CAP-03 — Tool framework and custom tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0302 | Custom tools exposed as `mcp__<server>__<tool>` through an in-process MCP server | A custom tool keeps its bare name | parity note | F-11 |
| C001-REQ-0303, C001-REQ-0326 | A tool whose schema cannot be converted is dropped with a warning; ECMA-262 patterns with look-around and backreferences work | Options with such a schema are rejected (ERR-CFG-009), look-around and backreferences included; patterns run in linear time | parity note | F-11 |
| C001-REQ-0314 | Names of later built-in tools (NotebookEdit, Agent, Skill, …) accepted | Rejected until those tools exist (ERR-CFG-010) | parity note | F-13 |

## C001-CAP-04 — File and search tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0401 | Tool descriptions ask for absolute paths (F-13) | Relative paths accepted too, resolved against the working directory | parity note | CAP-04 requirements: a superset |
| C001-REQ-0404 | Token count with Claude Code's tokenizer (RC-11) | Estimated count; the 25 000-token boundary can fall at another line | parity note | CAP-04 requirements; C001-T-056 |
| C001-REQ-0411 | Read returns images and PDFs (RC-20) | Refused until RC-20; `.ipynb` read as plain JSON text | parity note | CAP-04 requirements |
| C001-REQ-0435 | `CLAUDE_CODE_GLOB_NO_IGNORE` switch | Not read | parity note | CAP-04 requirements |
| C001-REQ-0449 | ripgrep applies `.gitignore` only inside a git repository | Applied outside a git repository too | parity note | C001-ADR-006; C001-T-060 |
| C001-REQ-0452 | Claude Code 2.1.332 leaves Glob and Grep out of the default set on macOS, Linux and WSL; the TypeScript SDK lists both (F-13) | Offered on every platform | parity note | CAP-04 requirements; C001-T-066 |
| C001-REQ-0425, C001-REQ-0453 | Empty `old_string` handling and the outcome of C001-REQ-0453 not stated (RC-13) | As specified | parity note | Oracle pending (C001-DEC-003, C001-T-096) |

## C001-CAP-05 — Bash tool

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0503, C001-REQ-0504 | `BASH_DEFAULT_TIMEOUT_MS` and `BASH_MAX_TIMEOUT_MS` overrides | Not read; a timeout above the maximum is checked by the oracle | parity note | CAP-05 requirements |
| C001-REQ-0505 | A timed-out foreground command moves to the background unless it starts with `sleep` (RC-16) | The command is terminated (process tree) | parity note | CAP-05 requirements; additive once RC-17 lands |
| C001-REQ-0514 | Persistence through `CLAUDE_ENV_FILE` or a SessionStart hook | Not ported (hooks are RC-36) | parity note | CAP-05 requirements |
| C001-REQ-0515 | The TypeScript SDK replaces the child environment with `env` (F-09) | Merged, as the Python SDK does; replacement through `empty_base_env` (C001-REQ-0517); `env` reaches tool subprocesses and the key helper, not the runtime's own configuration | parity note | CAP-05 requirements; C001-IF-001 §11 |
| C001-REQ-0519 | A PowerShell tool, automatic on Windows without Git Bash (RC-16) | No PowerShell tool; a warning names the missing Git Bash | parity note | Q-winshell-01; later change |

## C001-CAP-06 — Web tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0603 | WebFetch reaches a preapproved documentation-domain list without a prompt (RC-18) | No such list | parity note | CAP-06 requirements |
| C001-REQ-0607 | Haiku by default for the WebFetch secondary request (RC-18) | The model table's `haiku` alias; no option to choose another model | parity note | C001-IF-012 §10; additive later |
| C001-REQ-0611 | `User-Agent` starts with `Claude-User` (RC-18) | `oxigent/<version>` | parity note | CAP-06 requirements |
| C001-REQ-0612 | Refuses `localhost` and dotless hosts (RC-18) | Also refuses loopback, unspecified, link-local and cloud metadata addresses in every spelling and, on a direct connection, names resolving to them | parity note | CAP-06 requirements; C001-T-062 |
| C001-REQ-0628 | Proxy use of WebFetch not stated (RC-18) | Direct unless the application opts in | parity note | Not checked against the oracle in CHG-001 |
| C001-REQ-0632 | Decoding not stated (RC-18); browsers read `<meta charset>` | Byte-order mark, header label or UTF-8; `<meta>` not read | parity note | Q-webfetchcharset-02; C001-T-123 |
| C001-REQ-0635 | Accepts and decodes gzip, deflate and brotli | A coded body is refused before it is read | parity note | C001-IF-012 §10; additive later |
| C001-REQ-0624 | Interactive per-session search cap with hourly refill (RC-19) | 200 search calls per turn | parity note | CAP-06 requirements |
| C001-REQ-0620 | Server-side web search tool version not stated for the SDK | `web_search_20250305`, which every model with web search accepts; `web_search_20260209` (dynamic filtering) only some models | parity note | C001-IF-014 §6 verify item, checked 2026-12-01; C001-T-065 |

## C001-CAP-07 — Permissions

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0757 | Permission values in camelCase: `toolName`/`ruleContent`, `addRules`, `replaceRules`, `removeRules`, `setMode`, `addDirectories`, `removeDirectories`, destinations `projectSettings`, `localSettings`, `userSettings` and `cliArg` | snake_case: `tool_name`/`specifier`, `add_rules` … `remove_directories`, `project_settings`, `local_settings`, `user_settings`; no `cliArg`; the camelCase spellings are rejected. `mode` keeps `acceptEdits` | parity note | C001-IF-002 §6, Q-permjson-01 (D-001), C001-T-007 |
| C001-REQ-0701 | Modes `default`, `acceptEdits`, `bypassPermissions`, `plan`, `dontAsk`, `auto` (F-12) | Four modes | parity note | CAP-07 requirements: Difference: `plan` and `auto` later (C001-DEC-005; RC-23, RC-27) |
| C001-REQ-0708 | Bypass refused as root (F-12) | Refused for effective user ID 0 on Linux and macOS | match | CAP-07 requirements: Holds; no Windows check documented in the reference |
| C001-REQ-0715 | Order hooks, deny, ask, mode, allow, `canUseTool` (F-12) | Same order without hooks; built-in approvals before the callback | parity note | CAP-07 requirements: Difference: hooks later (RC-36) |
| C001-REQ-0720, C001-REQ-0723 | Allow globs after `mcp__<server>__`; Write, Glob and Grep path rules silently never match (F-12, RC-24) | Ignored with a diagnostics warning | parity note | CAP-07 requirements: Rust adds a warning; MCP later (RC-37) |
| C001-REQ-0725 | Response to an unparseable rule in options not documented | Typed error before the first request | parity note | CAP-07 requirements: Rust-specific (Principle 5) |
| C001-REQ-0704 | Whether `acceptEdits` also approves shell file-system commands is not stated in C001-R-003 | Write and Edit calls only | parity note | CAP-07 requirements: Equal or stricter; not checked against the oracle in CHG-001 |
| C001-REQ-0715 | Read of the session's own spill file not documented | Approved after deny rules and before ask rules (step 1a) | parity note | CAP-07 requirements: Rust-specific |
| C001-REQ-0732 | "Known-safe" assignments stripped for allow rules; list not documented (RC-25) | Documented safe-variable list of C001-IF-011 §4.5, without `PATH`, `IFS` or loader variables | parity note | CAP-07 requirements: Possible difference in the list; not checked against the oracle in CHG-001 |
| C001-REQ-0734, C001-REQ-0737, C001-REQ-0738, C001-REQ-0742 | Path operands of read-only commands, `..`, symbolic links and letter case: handling not stated in C001-R-003 | Path operands must be inside the working directories; normalised and link-resolved paths (deepest existing ancestor for a new path), stricter outcome; case-insensitive comparison on a case-insensitive file system | parity note | CAP-07 requirements: Possibly stricter than the reference (Q-pathnorm-01, Q-pathnorm-02) |
| C001-REQ-0741, C001-REQ-0742 | Protected-path list with exceptions under `.claude`; interplay with allow rules not stated (RC-26) | `.oxigent` added; no `.claude` exceptions; allow rules do not approve protected writes | parity note | CAP-07 requirements: Stricter than or equal to the reference |
| C001-REQ-0748 | Context also carries `signal`, `mcpServer`, `agentID`, `requestId`, `defaultToNo`, `suppressAlwaysAllowRule`; a `null` result is valid when the app answered the control request itself (F-12) | MCP and subagent fields absent (later); cancellation by interrupt or cancel (C001-REQ-0755); no `null` result (no control protocol) | match | CAP-07 requirements: Capability holds; fields of later features absent |
| C001-REQ-0753 | `interrupt` flag on deny (F-12) | Same | match | CAP-07 requirements: Holds |
| C001-REQ-0767 | Whether an `updatedInput` is checked again against deny rules is not documented (F-12) | Deny rules and block-outside settings checked again; nothing else | parity note | CAP-07 requirements: Possibly stricter than the reference (Q-updatedinput-01) |
| C001-REQ-0756 | Behaviour of a rejected `canUseTool` promise not documented | Deny with the error text | parity note | CAP-07 requirements: Rust-specific (Principle 5) |
| C001-REQ-0757 | Destinations also include `cliArg` (F-12) | `session`, `project`, `local`, `user` | parity note | CAP-07 requirements: Difference: no `cliArg` (no CLI child process) |
| C001-REQ-0768 | Suggestion contents not documented (F-12) | A path rule for file reads (one per path form where the two rules differ under the case rule of C001-IF-011 §6), never a directory | parity note | CAP-07 requirements: Rust-specific; not checked against the oracle in CHG-001 (D-008, 0.1.0-alpha.4.1) |
| C001-REQ-0772 | Suggestions for a call sent to the callback by an ask rule or a protected path not documented (F-12) | No suggestion | parity note | CAP-07 requirements: Rust-specific; not checked against the oracle in CHG-001 (Q-askrulesuggest-01, 0.1.0-alpha.4.1) |
| C001-REQ-0769, C001-REQ-0770, C001-REQ-0771 | `localSettings` and `projectSettings` updates edit the `.claude` files, so a remove update can drop their rules (F-12, RC-24); the rule set a `session` update acts on is not documented | Each update acts on its destination's own layer; rules of the options and the `.claude` files are never removed; session changes survive the turn-start reload | parity note | CAP-07 requirements: Difference by C001-DEC-009 (Q-permupdate-01) |
| C001-REQ-0759 | `project` updates go to the shared `.claude/settings.json`, `local` updates to `.claude/settings.local.json` (F-12, RC-24) | Both saved to the own per-project file under `~/.oxigent` | parity note | CAP-07 requirements: Difference by C001-DEC-009: saved rules are not shared with teammates or with Claude Code |
| C001-REQ-0760 | `user` updates go to `~/.claude/settings.json` | Saved to the user settings file under `~/.oxigent` | parity note | CAP-07 requirements: Difference by C001-DEC-009 |
| C001-REQ-0766 | `permission_denials` items carry tool name, tool-use ID and input (F-07) | Same plus the denial reason | parity note | CAP-07 requirements: Rust adds the reason |
| — | Subagent mode inheritance; `permissionPrompts: 'none'`; `AskUserQuestion` through `canUseTool` (F-12) | Not in CHG-001 | parity note | CAP-07 requirements: Later (F-22, RC-23) |

## C001-CAP-08 — Settings and workspace trust

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0802 | `settingSources` omitted loads all three sources (F-24) | No settings file loaded | parity note | CAP-08 requirements: Difference by Q-settingsdefault-01 |
| C001-REQ-0803 | `user` is `~/.claude/settings.json` (F-24) | User settings file under `~/.oxigent` | parity note | CAP-08 requirements: Difference by C001-DEC-009 |
| C001-REQ-0806 | No saved-permission layer; approvals go to `.claude/settings.local.json` (RC-24) | Own saved-permission file, a layer above `.claude/settings.local.json` | parity note | CAP-08 requirements: Difference by C001-DEC-009 refinement |
| C001-REQ-0807 | Managed policy, `~/.claude.json` and the user file load regardless of `settingSources` (F-24, RC-29) | None read | parity note | CAP-08 requirements: Difference by Q-policyfiles-01; `managedSettings` option later |
| C001-REQ-0808 | `CLAUDE_CONFIG_DIR` environment variable moves the home-directory files (F-24, RC-29) | Storage-directory option | match | CAP-08 requirements: Capability holds through an option |
| C001-REQ-0811 | Managed, command line, local, shared project, user (RC-29) | Programmatic, saved-permission, local, shared project, user | parity note | CAP-08 requirements: Difference: no managed tier; saved layer added |
| C001-REQ-0814 | Full settings schema (RC-29) | Eleven honoured keys; others ignored | parity note | CAP-08 requirements: Difference: keys of later features ignored |
| C001-REQ-0815, C001-REQ-0816 | Settings `env` applies to the CLI process; the SDK `env` option replaces the child environment (F-09) | Session environment overlay; host environment never modified | parity note | CAP-08 requirements: Rust-specific (in-process runtime) |
| C001-REQ-0823 | Allow rules, `additionalDirectories` and most `env` values wait for trust (RC-29) | Also `defaultMode` and `apiKeyHelper`, and every `env` value, in `.claude/settings.json` and `.claude/settings.local.json` | parity note | CAP-08 requirements: Stricter, by C001-DEC-009 refinement and Q-trustlocal-01 |
| C001-REQ-0826 | Trust decisions stored in `~/.claude.json` (RC-29) | Trust record under `~/.oxigent`, holding trusted folders only; a decision not to trust is not recorded | parity note | CAP-08 requirements: Difference by C001-DEC-009 and Q-trustno-01 |
| C001-REQ-0829 to C001-REQ-0832 | Workspace-trust handling for SDK sessions not documented in C001-R-001 | Trust option or handler; untrusted by default | parity note | CAP-08 requirements: Rust-specific |
| C001-REQ-0833 | Informational message with tag `settings_not_in_effect` (F-06) | Informational message naming the withheld keys | match | CAP-08 requirements: Holds |
| C001-REQ-0834, C001-REQ-0836 | Files watched and reloaded during a session (RC-29) | Permission rules, directories and the proxy variables of `env` re-read at each turn start; the rest of `env` fixed at query start | parity note | CAP-08 requirements: Difference: changes apply from the next turn (Q-proxyreload-01) |
| — | `resolveSettings`, `matchDeniedModels`, `filterEscalatingDefaultMode`, `projectConfigRoot` (F-24) | Not in CHG-001 | parity note | CAP-08 requirements: Later |

## C001-CAP-09 — Sessions

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-10 — Context compaction

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-11 — System prompt and project context

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-12 — CLI app

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
