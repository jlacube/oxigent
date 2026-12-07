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
| C001-REQ-0107 (C001-TS-01015, `@oracle`) | Oracle run 47821321013 (2026-12-07, Claude Code 2.1.332, operator platform Linux x86_64 on `ubuntu-latest`, model `claude-haiku-5-5`; the gateway set `max_tokens` 16 and removed `thinking` in every model request of both sides, D-054): the prompt request ends with stop reason `max_tokens`; Claude Code then sends three continuation requests ("Output token limit hit. Resume directly…"), each again ending at `max_tokens`, and ends the run with a synthetic assistant message (`model` `<synthetic>`, stop reason `stop_sequence`): result subtype `success`, terminal reason `api_error`, stop reason `stop_sequence` | The prompt request ends with stop reason `max_tokens` and the turn ends there, with no continuation: result subtype `success`, terminal reason `completed`, stop reason `max_tokens` | parity note | C001-T-096 operator run; report `oracle-20261207-123515.json` (artifact `oracle-run`); differences: terminal reason, stop reason. The first dispatch (47808460005) ended "precondition not reached" from a runner matching fault, fixed in e96e203, and recorded no outcome |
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
| C001-ADR-006 (Grep golden run, SW-C-11) | `rg` 14.1.1 with the stated command lines of `oracle/grep_golden/cases.json` on `search-tree` | Grep tool through the `oxigent` CLI and a canned gateway: the same sets in all five cases (files with matches, content, count, case-insensitive content with a glob, files with matches of type `rust`) after path normalisation | match | Oracle run 47807710256 (2026-12-07, operator platform Linux x86_64 on `ubuntu-latest`; no API call); report `grep-golden.json` |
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
| C001-REQ-0732 | "Known-safe" assignments stripped for allow rules; list not documented, nor how allow rules match a subcommand with another assignment (RC-25) | Documented safe-variable list of C001-IF-011 §4.5, without `PATH`, `IFS` or loader variables; only literal values before a command name are ignored; a subcommand with any other leading assignment, a non-literal value or no command name matches only an allow rule equal to its whole matching text | parity note | CAP-07 requirements: Possible difference in the list; exact-text match Rust-specific; not checked against the oracle in CHG-001 (Q-bashassignrule-01, 0.1.0-alpha.5) |
| C001-REQ-0726, C001-REQ-0727 | Every subcommand must be allowed (RC-25); whether `[[ … ]]`, `(( … ))`, loop, `case` and coprocess headers count as subcommands, and how wildcard allow rules treat a command that makes the shell evaluate hidden code, not stated | Evaluating constructs count as subcommands; they and evaluating subcommands match only an allow rule equal to their matching text; a command without a subcommand reaches the ask outcome | parity note | CAP-07 requirements: Rust-specific, stricter; not checked against the oracle in CHG-001 (Q-evalallow-01, Q-evalwords-01, 0.1.0-alpha.5) |
| C001-REQ-0728, C001-REQ-0730 | Fixed wrappers and bare `xargs` stripped; deny rules are no security boundary (`/bin/rm`, `sh -c`, RC-25); quoting, `exec`, `env`, wrapper option spellings, bare rules on commands without a subcommand, and whether a deny or ask specifier sees the redirections of a command, not stated | Deny and ask rules also match the unquoted matching text, which strips `exec` and `env`; wrapper options in every spelling; a bare `Bash` or `*` deny or ask rule matches every Bash call; a Bash deny or ask specifier no longer sees redirections, so one that names a redirection, such as `Bash(curl * > *)`, does not match by it (warning, C001-IF-011 §4.4): rules for redirection targets are written as Edit and Read rules | parity note | CAP-07 requirements: Possibly stricter, except for deny and ask specifiers that name a redirection, which may match less than in the reference; not checked against the oracle in CHG-001 (Q-denyrewrite-01, Q-bashgapsfix-01, Q-redirmatchtext-01, 0.1.0-alpha.5) |
| C001-REQ-0729 | An unparseable command prompts (RC-25); nesting limit not stated | A command nested deeper than the bound of C001-IF-011 §4.1 (a `case` counts 8 levels) is unparseable | parity note | CAP-07 requirements: Rust-specific (C001-NFR-009, D-040, 0.1.0-alpha.5) |
| C001-REQ-0734, C001-REQ-0735 | Read-only `git` subcommands (RC-25); option spellings, lists of further files, followed links, `xargs` inputs, directory changes inside a command, repository configuration and partial clones not stated | Exclusions of C001-IF-011 §5; a relative path operand checked against each directory the shell can be in, starting from the Bash tool's current directory; a `git` subcommand is read-only only after the repository check, and never in a partial clone | parity note | CAP-07 requirements: Possibly stricter; not checked against the oracle in CHG-001 (Q-readonlypaths-01, Q-gitconfig-01, 0.1.0-alpha.5) |
| C001-REQ-0736 | Redirection and `tee` targets checked (RC-25); redirections of compound commands and function bodies, `/dev/tcp/`, `/dev/udp/` and zsh's `>!` not stated | Redirections of compound commands and function bodies checked; relative targets against each directory the shell can be in; `/dev/tcp/`, `/dev/udp/` and `>!` targets cannot be resolved | parity note | CAP-07 requirements: Possibly stricter; not checked against the oracle in CHG-001 (Q-bashgapsfix-01, 0.1.0-alpha.5) |
| C001-REQ-0734, C001-REQ-0737, C001-REQ-0738, C001-REQ-0742 | Path operands of read-only commands, `..`, symbolic links, letter case and Windows name forms (trailing dots and spaces, stream suffixes): handling not stated in C001-R-003 | Path operands must be inside the working directories; normalised and link-resolved paths (deepest existing ancestor for a new path), stricter outcome; case-insensitive comparison on a case-insensitive file system; on Windows each component as Windows opens it | parity note | CAP-07 requirements: Possibly stricter than the reference (Q-pathnorm-01, Q-pathnorm-02, Q-bashgapsfix-01; Windows name forms 0.1.0-alpha.5) |
| C001-REQ-0773, C001-REQ-0774 | Which file a Bash word starting with `~`, or on Windows a Git Bash path without a drive, names for the permission check: not stated in C001-R-003 | The file the shell opens: `~` from the shell session's `HOME`; on Windows a path without a drive through the session's Git Bash mount table; a word whose file cannot be determined asks (target) or is not read-only (operand) | parity note | CAP-07 requirements: Rust-specific; not checked against the oracle in CHG-001 (Q-tildehome-01, Q-gitbashmap-01, 0.1.0-alpha.5) |
| C001-REQ-0741, C001-REQ-0742 | Protected-path list with exceptions under `.claude`; its shell and git configuration files are listed only in part (`.bashrc`, `.zshrc`, `.gitconfig`, …); interplay with allow rules not stated (RC-26) | `.oxigent` added; `.bash_aliases` and `.bashrc.d` listed; no `.claude` exceptions; allow rules do not approve protected writes | parity note | CAP-07 requirements: Stricter than or equal to the reference; the full reference list not checked against the oracle in CHG-001 (Q-bashgapsfix-01, 0.1.0-alpha.5) |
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
| C001-REQ-0901, C001-REQ-0905, C001-REQ-0906 | JSONL under `~/.claude/projects/<encoded-cwd>/<session-id>.jsonl`, internal format that changes between versions (F-20, RC-30) | Own documented JSON Lines format in session storage under `~/.oxigent` | parity note | CAP-09 requirements: Difference by C001-DEC-009: sessions not shared with Claude Code |
| C001-REQ-0901 | Retention of 30 days (`cleanupPeriodDays`); `sessionId` option for a caller-chosen ID; `resumeSessionAt`, `title` (F-20, RC-30) | No automatic deletion; IDs always generated | parity note | CAP-09 requirements: Difference: later with the session helpers (C001-DEC-005 F-20 row) |
| C001-REQ-0908 | SDK and `-p` sessions hidden from `--continue` unless `-p --continue` (RC-30) | Every session in session storage counts | parity note | CAP-09 requirements: Difference: one storage for SDK and CLI app |
| C001-REQ-0909, C001-REQ-0928 | Outcome of continue with no session not documented in C001-R-001 or C001-R-003 | New session; typed session-not-found error when the require-existing-session option is set | parity note | CAP-09 requirements: The option is Rust-specific; the default is compared with the oracle's `-p --continue` by a differential test (C001-AS-01), not yet run |
| C001-REQ-0911, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930 | Lookup spans project directories (F-20); the working directory and the storage place of a session resumed from another directory are not documented | The session continues in its recorded working directory, appended where it was created, with a warning when the query names another directory | parity note | CAP-09 requirements: Possible difference (Q-resumecwd-01); not checked against the oracle in CHG-001 |
| C001-REQ-0914 | Mode restored "with listed exceptions" (RC-30) | `bypassPermissions` restored only with the opt-in | match | CAP-09 requirements: Holds in spirit; exception list not documented |
| C001-REQ-0919 | Two writers can lose messages (RC-30) | Typed session-in-use error | parity note | CAP-09 requirements: Difference: safer, by choice in this step |
| C001-REQ-0926, C001-REQ-0927 | Spill location with persistence off not documented | Per-query temporary directory (`oxigent-spill-<16 hex>` under the system temporary directory), deleted at the end | parity note | CAP-09 requirements: Rust-specific |
| — | Session helpers (`listSessions`, `getSessionMessages`, rename, tag, delete, archive), `SessionStore` (F-20, F-21) | Not in CHG-001 | parity note | CAP-09 requirements: Later (C001-DEC-005) |

## C001-CAP-10 — Context compaction

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-1002 | 1 000 000-token models compact at about 967 000 tokens; 200 000-token models at their window (RC-08) | Window minus 33 000 tokens for every listed model; 200 000-token window for unlisted models | parity note | CAP-10 requirements: Holds for 1 000 000-token windows; possible difference for 200 000-token windows; not checked against the oracle in CHG-001 |
| C001-REQ-1003 | Client-side summary with Claude Code's unpublished prompt (RC-08) | Client-side summary with a prompt written from scratch (`prompts/compaction.md`, `compaction/1`); server-side beta compaction not used (RK-12) | parity note | CAP-10 requirements: Capability holds; summary wording differs |
| C001-REQ-1004, C001-REQ-1005 | Status `compacting`; boundary with trigger `manual` or `auto` and `pre_tokens` (F-33) | Same fields as Rust types; only `auto` is produced | match | CAP-10 requirements: Holds for automatic compaction; `manual` comes with the later manual command |
| C001-REQ-1007 | Also re-injects output style, unscoped rules, auto memory and skill bodies (RC-08) | Project context only | parity note | CAP-10 requirements: Difference: those features are later (RC-32, RC-38) |
| C001-REQ-1008 | Up to 5 files; a file over 5 000 tokens as a path reference (RC-08) | Up to 5 files; a file over 20 000 bytes as its path | parity note | CAP-10 requirements: Approximation: bytes instead of tokens |
| C001-REQ-1013, C001-REQ-1014 | Terminal reasons `prompt_too_long` and `rapid_refill_breaker` (F-07); the subtype paired with them is not stated in C001-R-001 | Subtype `error_during_execution`, so that `is_error` follows C001-REQ-0131 | parity note | CAP-10 requirements: Possible difference in the subtype; not checked against the oracle in CHG-001 |
| C001-REQ-1014 | Stops "after a few attempts" (RC-08) | Stops after 3 consecutive refilling compactions | parity note | CAP-10 requirements: Exact reference count not public |
| C001-REQ-1017 | Minimum window 100 000 tokens (RC-08); response to a lower value not documented | Typed error for the option and for programmatic settings (C001-REQ-0821); a settings-file value is skipped with a warning (C001-REQ-0817) | parity note | CAP-10 requirements: Rust-specific error behaviour |
| — | Manual `/compact`, `PreCompact` and `PostCompact` hooks (F-33) | Not in CHG-001 | parity note | CAP-10 requirements: Later (C001-DEC-005; RC-36, RC-38) |

## C001-CAP-11 — System prompt and project context

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-1102, C001-REQ-1103 | Preset `claude_code` is Claude Code's unpublished prompt (F-10, RC-07) | Own preset written from scratch (`prompts/preset.md`, `preset/1`; C001-NG-04) | parity note | CAP-11 requirements: Capability holds; wording and agent behaviour differ (RK-9, C001-NFR-016) |
| C001-REQ-1104 | Unset option sends a short tool-calling prompt (F-10) | Base prompt written from scratch, tool use only (`prompts/base.md`, `base/1`) | match | CAP-11 requirements: Holds |
| C001-REQ-1105 | `snapshot: false` turns reuse off; `string[]` with a dynamic boundary and `excludeDynamicSections` (F-10) | Not offered | parity note | CAP-11 requirements: Later (cache-control forms, C001-DEC-005) |
| C001-REQ-1106 | Environment block plus git status snapshot, attribution lines, skill and subagent lists (RC-07, F-25) | Environment block only | parity note | CAP-11 requirements: Difference: git status snapshot not added; the rest belongs to later features |
| C001-REQ-1107 | Also reads managed-policy CLAUDE.md, `~/.claude/CLAUDE.md`, `AGENTS.md` in place of CLAUDE.md, `@path` imports and `.claude/rules/` (RC-31, RC-32) | Reads `~/.oxigent/CLAUDE.md` instead of the Claude Code user file; no managed-policy file; no `AGENTS.md`, imports or rules | parity note | CAP-11 requirements: Difference (Q-policyfiles-01; RC-32 later) |
| C001-REQ-1107 | `CLAUDE.md` and `.claude/CLAUDE.md` in one directory (RC-31) | Both loaded, `CLAUDE.md` first | parity note | CAP-11 requirements: To be compared with the oracle by a differential test (C001-AS-01), not yet run |
| C001-REQ-1109 | "Block-level HTML comments" stripped (RC-31); exact rule not documented | CommonMark-style block comment outside code blocks; inline and unterminated comments kept | parity note | CAP-11 requirements: To be compared with the oracle by a differential test (C001-AS-01), not yet run |
| C001-REQ-1107 | TypeScript SDK loads all settings sources by default, so CLAUDE.md files load by default (F-24) | SDK loads no source by default, so no CLAUDE.md file loads unless the caller lists sources; the CLI app enables user, project and local | parity note | CAP-11 requirements: Difference (Q-settingsdefault-01) |

## C001-CAP-12 — CLI app

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-1244, C001-REQ-1248 | Terminal state after control characters in model text, and typed-ahead input, under Git Bash's mintty (no pseudo console): not documented | Git Bash mintty run (C001-T-083, 2026-12-05, Windows 11, Git for Windows mintty, `mintty --log`): standard output received `A` U+0008 `B` CR LF unchanged; the console-mode query on standard error failed, so the terminal counted as interpreting control sequences, and the restore sequence was written once before exit. The input flush there is best effort: the reader's queued lines are dropped and a failing console drain is ignored (module tests of C001-TC-085) | parity note | Q-mintty-01, C001-RISK-016; C001-T-083 step 7 |
| C001-REQ-1242, C001-REQ-1248 | Raw control characters on a Windows terminal standard error: not documented | ConPTY probe (C001-T-083 step 9, 2026-12-05, Windows 11, portable-pty 0.9.0, `pty` capture mode; test `cli_terminal_conpty_probe_of_c001_t_083`). Setup of C001-TS-1321 on the binary as built (mock HTTP 400 with "bad" U+001B "]0;x" U+0007 "input", `--output-format json`) and a usage error naming `--fro` U+001B `[31mbnicate`. (a) Passed: standard output was captured apart from the terminal; its one `json` record parsed and its `result` held the raw U+001B and U+0007. (b) ConPTY adds raw controls to every transcript that the binary did not write: `ESC[6n`, `ESC[?9001h`, `ESC[?1004h`, `ESC[m`, the window title `ESC]0;<program path>BEL` (a raw U+0007), `ESC[?25h`, `ESC[?25l`, cursor moves such as `ESC[3;1H` in place of line feeds, `ESC[?9001l`, `ESC[?1004l`. (c) Passed: the escaped text `'--fro\u{1b}[31mbnicate'` reached the transcript unchanged. So "standard error holds no raw U+001B or U+0007" cannot be observed on a Windows terminal transcript as written (D-045, raised on C001-TS-1321 and answered by Q-ctrlwindows-01) | parity note | Q-ctrlwindowsmeasure-01, Q-ctrlmeasureprobe-01; C001-T-083 step 9 |
| C001-REQ-1242 | Untrusted text on standard error is escaped (no raw control characters) | Same on the three platforms. Evidence on Windows (D-045): C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 run on Linux and macOS only (`@unix`), because ConPTY adds raw controls of its own to every transcript (row above, part (b)). On Windows, the escaping check of the note under C001-TS-1321 stands in for them: `#[cfg(windows)]` unit tests named `win_escape_` beside each writer, standard error captured by a writer, run in the job with Git Bash (the nine C001-TS-1301 rows, the C001-TS-1302 tool name and the C001-TS-1318 update line through the permission handler, C001-T-106; the C001-TS-1303 folder path through the trust handler, C001-T-086; the C001-TS-1320 key name and the C001-TS-1321 API error message, C001-T-087), together with the escape-module tests of C001-TC-084 and C001-TS-1304 on the three platforms. C001-TS-1302 and C001-TS-1328 run as handler unit tests on Linux and macOS (D-050) | parity note | Q-ctrlwindows-01 (spec G2 cabdf92), Q-d050-01, C001-DOD-037; C001-T-086, C001-T-087, C001-T-106 |
| C001-REQ-1248 | The restore sequence after control characters in model text, written before a prompt and at exit | Same on the three platforms. Evidence on Windows (D-044): C001-TS-1326 to C001-TS-1331 and C001-TS-1333 run on Linux and macOS only (`@unix`), because ConPTY interprets the restore sequence and it never reaches the transcript. On Windows, the unit-level checks (4) and (5) of the note under C001-TS-1332 stand in for them, with every write point covered: `win_restore_` tests run in the job with Git Bash (C001-T-083, C001-T-084, C001-T-086, C001-T-087 for exit statuses `<F>` and 3, C001-T-088, C001-T-106) | parity note | Q-restorewindows-01 (spec G2 6a38655), C001-DOD-037; C001-T-083 step 9 |
| C001-REQ-1239 | Ctrl+C interrupts the running turn (RC-09) | Same, except on Windows when the parent process started `oxigent` with Ctrl+C ignored: the process inherits that setting and never receives CTRL_C_EVENT, so Ctrl+C does not interrupt the turn; Ctrl+Break still cancels the query and ends the run with status 143 (C001-REQ-1234). Restoring Ctrl+C would need `SetConsoleCtrlHandler`, which has no safe wrapper (C001-CON-16), so the app keeps the setting it inherits | parity note | Accepted residual risk: Q-ctrlcinherit-01, C001-ADR-011 rule 8, C001-RISK-028; C001-T-088 |
