---
id: C001-R-002
artifact: ideation/research
change: CHG-001
phase: 00-ideation
status: draft
---
# R-002 — Rust prior art, runtime protocol and building blocks

## Question

Brief (verbatim task): "Inform the Rust design of a port of the TypeScript Claude Agent SDK
(`@anthropic-ai/claude-agent-sdk`), which P-01 wants at 'parity of capability' (same capabilities
and wire protocol where one exists, Rust-native API). Research: (1) how the TS/Python Agent SDKs
talk to the Claude Code runtime — process spawning, CLI discovery/bundling, the stream-JSON
input/output format, the bidirectional control protocol (initialize, permission requests, hook
callbacks, SDK MCP server messages, interrupt), versioning/compatibility guarantees between SDK
and CLI; (2) existing Rust prior art: community crates porting the Claude Agent SDK or Claude Code
SDK, official/community Rust Anthropic API clients, Rust MCP SDK (`rmcp`) — maturity, licence,
maintenance, design choices worth copying or avoiding; (3) Rust building blocks for the likely
design: tokio process + async stdio, `futures::Stream`, serde for tagged JSON enums, `thiserror`,
typed builders, cancellation (CancellationToken) — only where a choice is non-obvious; (4) whether
a native path (calling the Messages API directly with an in-process agent loop, no Claude Code
runtime) is feasible and what capability it would lose. Check every crate against the
constitution's forbidden list (copyleft, OpenSSL/native-tls, unmaintained, telemetry, nightly)."

Why asked: it feeds the specification of CHG-001 and confirms the two open assumptions of
C001-DEC-001 (CLI network traffic can be disabled; crate size limits rule out embedding the
binary). C001-R-001 covers the TS feature inventory and is not repeated here.

## Method

Routes used in the order of the research protocol:

1. Repository knowledge base (DeepWiki) for `anthropics/claude-agent-sdk-python`,
   `anthropics/claude-agent-sdk-typescript` and `modelcontextprotocol/rust-sdk`. DeepWiki said
   itself that its context lacked the transport source, so the Python SDK source files were then
   fetched raw from GitHub (`subprocess_cli.py`, `query.py`, `message_parser.py`).
2. Library documentation (Context7) for `rmcp` (`/websites/rs_rmcp_rmcp`), tokio
   (`/websites/rs_tokio_tokio`, `/tokio-rs/tokio`) and serde (`/websites/serde_rs`).
3. Web search and fetch for the community Rust crates (crates.io API, docs.rs, GitHub), the
   official Anthropic documentation pages (Agent SDK overview, headless mode, TypeScript reference,
   environment variables, SDK list, tool runner), the npm registry (package metadata of the TS SDK
   and its platform package), the Cargo book and RustSec.

No degraded mode: Context7 and DeepWiki both answered. WebFetch summarises pages with a small
model, so every figure below comes from that summary of the page, not from the raw bytes; the
confidence ratings account for this. The TS SDK source is not public (see Findings), so the
protocol is described from the Python SDK source, the TS changelog and the official docs.

## Findings

### A. How the official SDKs talk to the runtime

- Both SDKs are thin hosts around a Claude Code subprocess: the Python SDK builds a command line,
  spawns the CLI with piped stdin/stdout and always uses `--input-format stream-json`,
  `--output-format stream-json` and `--verbose`. The official docs say the Agent SDK "runs the
  Claude Code binary" and, for other languages, recommend running the CLI as a subprocess with
  `-p`. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/transport/subprocess_cli.py (2026-11-28), https://code.claude.com/docs/en/agent-sdk/overview (2026-11-28) — confidence: high (primary source code and official docs agree)
- The TS SDK is closed source: the `anthropics/claude-agent-sdk-typescript` repository lists only
  `.claude/commands`, `.github`, `examples`, `scripts`, `CHANGELOG.md`, `CLAUDE.md`, `LICENSE.md`
  and `README.md`, with no `src/`. The npm package ships `sdk.mjs` and `sdk.d.ts` and declares the
  licence "SEE LICENSE IN README.md"; the README says use is governed by Anthropic's Commercial
  Terms. The readable reference for the wire protocol is therefore the Python SDK. — sources: https://github.com/anthropics/claude-agent-sdk-typescript (2026-11-28), https://registry.npmjs.org/@anthropic-ai/claude-agent-sdk/latest (2026-11-28) — confidence: medium (repository page summarised by a small model; the absence of `src/` was read from a listing)
- Licence signals for the Python SDK conflict: the README refers to Anthropic's Commercial Terms
  while the GitHub sidebar labels the repository "MIT license". See Conflicting evidence. —
  source: https://github.com/anthropics/claude-agent-sdk-python (2026-11-28) — confidence: medium (two statements on one page, summarised by a small model)
- CLI discovery in Python: (1) bundled `_bundled/claude` (`claude.exe` on Windows) beside the
  package; (2) on Windows, a native `claude.exe` on `PATH` then `~/.local/bin/claude.exe`; on other
  platforms `which claude` then `~/.npm-global/bin`, `/usr/local/bin`, `~/.local/bin`,
  `~/node_modules/.bin`, `~/.yarn/bin`, `~/.claude/local/claude`; (3) otherwise `CLINotFoundError`.
  Windows `.bat`/`.cmd` shims (npm's `claude.cmd`) are refused because `cmd.exe` cannot receive
  arbitrary arguments safely. `cli_path` overrides discovery. — source: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/transport/subprocess_cli.py (2026-11-28) — confidence: high (primary source file of the Python SDK)
- CLI discovery in TS: since 0.2.113 the SDK spawns a native binary delivered as a per-platform
  optional dependency (8 targets: linux/darwin/win32 x64 and arm64, plus linux musl x64 and arm64);
  `pathToClaudeCodeExecutable` overrides it; `spawnClaudeCodeProcess` lets the host spawn the
  process in a VM or container; `executable` selects node, bun or deno for the SDK itself. The
  Linux x64 platform package is about 402 MB unpacked. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-typescript/main/CHANGELOG.md (2026-11-28), https://registry.npmjs.org/@anthropic-ai/claude-agent-sdk/latest (2026-11-28), https://registry.npmjs.org/@anthropic-ai/claude-agent-sdk-linux-x64/latest (2026-11-28), https://code.claude.com/docs/en/agent-sdk/typescript.md (2026-11-28) — confidence: high (registry metadata and changelog)
- Command line built by the Python SDK (always present first): `--output-format stream-json
  --verbose --input-format stream-json`. Options map to flags, among them `--system-prompt`,
  `--append-system-prompt`, `--tools`, `--allowedTools`, `--disallowedTools`, `--max-turns`,
  `--max-budget-usd`, `--model`, `--fallback-model`, `--permission-mode`,
  `--permission-prompt-tool`, `--continue`, `--resume=`, `--session-id=`, `--settings`,
  `--add-dir`, `--mcp-config` (SDK server instances stripped, JSON `{"mcpServers": …}`),
  `--include-partial-messages`, `--setting-sources=`, `--plugin-dir`, `--thinking`, `--effort`,
  `--json-schema`, and a pass-through `extra_args`. Environment: `CLAUDE_CODE_ENTRYPOINT=sdk-py`,
  `CLAUDE_AGENT_SDK_VERSION`, `CLAUDECODE` removed, `CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING`
  when checkpointing is on. The flag list grows with each CLI release, which is why flag parity is a
  moving target. — source: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/transport/subprocess_cli.py (2026-11-28) — confidence: high (primary source file; list is partial, flag names as summarised)
- Process lifecycle in Python: stdout is read as newline-delimited JSON with a 1 MB default
  per-message buffer (a larger message raises a decode error); non-JSON lines are skipped, lines
  starting with `{` that fail to parse are errors; stderr is piped only when a callback is given;
  non-zero exit raises `ProcessError`; close sequence is stdin EOF, wait 5 s, terminate, wait 5 s,
  kill. — source: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/transport/subprocess_cli.py (2026-11-28) — confidence: high (primary source file of the Python SDK)
- Stdout message types parsed: `user`, `assistant`, `system` (subtypes `hook_started`,
  `hook_response`, `task_started`, `task_progress`, `task_notification`, `task_updated`, others
  passed through as a generic system message), `result`, `stream_event`, `rate_limit_event`,
  `conversation_reset`. Unknown top-level types are skipped (debug log), not errors. Control
  frames (`control_request`, `control_response`, `control_cancel_request`) are consumed by the
  protocol layer, not exposed. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/message_parser.py (2026-11-28), https://deepwiki.com/search/14a54e1b-cbfb-46cb-af79-e4dc65200c3e (2026-11-28) — confidence: high (parser source and DeepWiki agree)
- The first `system/init` message carries session metadata (model, tools, MCP servers, plugins,
  `claude_code_version`) and an optional `capabilities` array of protocol behaviours
  (`interrupt_receipt_v1`, `interrupt_cancel_queued_v1`, `mcp_read_resource_v1`). The docs tell
  clients to feature-detect with it and to ignore unknown values. — sources: https://code.claude.com/docs/en/headless.md (2026-11-28), https://code.claude.com/docs/en/agent-sdk/typescript.md (2026-11-28) — confidence: high (official docs)
- Control protocol envelope (newline-delimited JSON on the same stdin/stdout pipes):
  request `{"type":"control_request","request_id":"req_<n>_<hex>","request":{"subtype":…}}`;
  reply `{"type":"control_response","response":{"subtype":"success"|"error","request_id":…,
  "response":{…}|"error":"…"}}`; the CLI may send `control_cancel_request` to cancel an in-flight
  handler (no reply is then written). Requests flow both ways. Default control-request timeout
  60 s; if the reader dies every pending request fails at once. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/query.py (2026-11-28), https://deepwiki.com/search/c0e20cf5-d8af-4890-a92f-5b2100644cbc (2026-11-28) — confidence: high (primary source file and DeepWiki agree)
- SDK to CLI request subtypes: `initialize` (carries `hooks` with `hookCallbackIds` as `hook_<n>`,
  optional `timeout` and `onFailure`; plus `agents`, `skills`, `excludeDynamicSections`,
  `systemPromptSnapshot`, `forwardSubagentText`; timeout 60 s), `interrupt`,
  `set_permission_mode` (`mode`), `set_model` (`model`), `rewind_files` (`user_message_id`),
  `mcp_status`, `get_context_usage`, `mcp_reconnect`, `mcp_toggle`, `stop_task`. The TS SDK adds
  at least `set_max_thinking_tokens`, `mcp_set_servers`, `rewind_conversation`,
  `cancel_async_message`, `seed_read_state`, and `interrupt` with `cancel_queued`. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/query.py (2026-11-28), https://raw.githubusercontent.com/anthropics/claude-agent-sdk-typescript/main/CHANGELOG.md (2026-11-28) — confidence: medium (Python subtypes are read from source, but the TS-only list rests on changelog names without a schema)
- CLI to SDK request subtypes: `can_use_tool` (fields `tool_name`, `input`, `permission_suggestions`,
  `blocked_path`, `tool_use_id`, `agent_id`, `decision_reason`, `title`, `display_name`,
  `description`; answer `{"behavior":"allow","updatedInput":…,"updatedPermissions"?}` or
  `{"behavior":"deny","message":…,"interrupt"?}`); `hook_callback` (`callback_id`, `input`,
  `tool_use_id`; output keys `async_` and `continue_` are renamed `async` and `continue` on the
  wire); `mcp_message` (`server_name`, JSON-RPC `message`; answer `{"mcp_response":…}`; unknown
  server gives JSON-RPC error -32601, bridge failure -32603, a notification is acknowledged with
  `{"jsonrpc":"2.0","result":{}}`). Any other subtype is an error response. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/query.py (2026-11-28), https://deepwiki.com/search/14a54e1b-cbfb-46cb-af79-e4dc65200c3e (2026-11-28) — confidence: high (primary source file and DeepWiki agree)
- SDK MCP servers need bidirectional traffic: the CLI receives their tool list through
  `mcp_message` JSON-RPC calls (tests exercise `initialize`, `notifications/initialized`,
  `tools/list`, `tools/call`; results carry `content`, `structuredContent`, `isError`). Stdin is
  closed after the prompts only when no SDK MCP server, hook or `can_use_tool` is present; otherwise
  the SDK waits for the `result` message first. Newer TS releases can deliver `mcpServers` inside
  `initialize` instead of argv (`mcpServersDelivery`, 0.3.326; argv default to be deprecated) and
  JSON-RPC request ids toggled between string and number across 0.3.326 and 0.3.327. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/query.py (2026-11-28), https://deepwiki.com/search/14a54e1b-cbfb-46cb-af79-e4dc65200c3e (2026-11-28), https://raw.githubusercontent.com/anthropics/claude-agent-sdk-typescript/main/CHANGELOG.md (2026-11-28) — confidence: medium (method list inferred from tests via DeepWiki; the TS changelog is a summary)
- A `result` message ends the turn; the run can stay open for background work (default ceiling 10
  minutes, `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS`, 0 means no limit) and a message such as a task
  notification can follow a `result` and start another turn, so consumers must not assume one
  `result` is the end of the stream. SIGTERM exits with code 143 and leaves the turn unfinished;
  `interrupt` or SIGINT ends the turn properly. — sources: https://code.claude.com/docs/en/headless.md (2026-11-28), https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/query.py (2026-11-28) — confidence: high (official docs and primary source file agree)
- Versioning and compatibility: no formal protocol specification or stability promise was found.
  TS SDK versions are released "to parity with Claude Code v2.1.N" with the same patch number
  (SDK 0.3.332 declares `claudeCodeVersion` 2.1.332, which is also the installed CLI of this
  repository per the toolchain record). Python declares `MINIMUM_CLAUDE_CODE_VERSION = "2.0.0"`,
  checks it once on the first `system/init` (field `claude_code_version`), only warns, and can be
  silenced with `CLAUDE_AGENT_SDK_SKIP_VERSION_CHECK`. Python bundles a CLI in each wheel and
  tracks package and CLI versions separately. The Python README states no protocol stability. TS
  changelog entries show wire-level changes inside the 0.3.x line, two of them breaking (hook
  options must be arrays, 0.3.327; v2 session API removed, 0.3.142). — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-typescript/main/CHANGELOG.md (2026-11-28), https://registry.npmjs.org/@anthropic-ai/claude-agent-sdk/latest (2026-11-28), https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/transport/subprocess_cli.py (2026-11-28), https://github.com/anthropics/claude-agent-sdk-python (2026-11-28), file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/.sdd/_constitution/toolchain.md (2026-11-28) — confidence: medium (the version facts are primary, but "no stability promise" is an absence of evidence)
- Headless-mode documentation covers the stdout events (`system/init`, `system/api_retry`,
  `stream_event`, `result`) and says `--bare` is the recommended mode for scripted and SDK calls
  and "will become the default for `-p` in a future release". The stdin `stream-json` input format
  and the control protocol are not documented on that page. — source: https://code.claude.com/docs/en/headless.md (2026-11-28) — confidence: medium (one page of the documentation set; other pages were not read)
- Terms: Anthropic does not allow third-party developers to offer claude.ai login or its rate
  limits in products built on the Agent SDK (API-key, Bedrock, Vertex or Foundry authentication
  instead); branding rules forbid "Claude Code" or "Claude Code Agent" names and look-alike
  visuals; use is governed by the Commercial Terms of Service. — source: https://code.claude.com/docs/en/agent-sdk/overview (2026-11-28) — confidence: high (official docs)

### B. CLI network traffic and bundling (the two open assumptions of C001-DEC-001)

- Assumption "crate size limits rule out embedding the binary" holds: crates.io has a 10 MB limit
  on the `.crate` file; the Linux x64 Claude Code binary package is about 402 MB unpacked. —
  sources: https://doc.rust-lang.org/cargo/reference/publishing.html (2026-11-28), https://registry.npmjs.org/@anthropic-ai/claude-agent-sdk-linux-x64/latest (2026-11-28) — confidence: high (Cargo book and npm registry metadata)
- Assumption "CLI non-essential network traffic can be disabled" holds in part:
  `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` disables auto-updates, telemetry, error reporting,
  feedback, release notes and availability checks, and also feature-flag fetching; `DISABLE_TELEMETRY`
  disables telemetry. The page does not say how they behave with the Agent SDK, Bedrock or Vertex,
  and part of the page was not read. The model API call itself is the user-configured endpoint. —
  source: https://code.claude.com/docs/en/env-vars.md (2026-11-28) — confidence: medium (summary of the first half of a long page; SDK-specific behaviour not stated)
Reading of the constitution (internal document, not a finding): it forbids "any network call not
initiated by the user". An SDK that downloaded or updated the CLI by itself, in `build.rs` or at
runtime, would be such a call; a pure discovery approach (PATH, explicit path, environment
variable) is not. The interpretation of "initiated by the user" is for P-01 (question Q-cli-01).

### C. Rust prior art: Claude Agent SDK ports (all community, all MIT, all drive the CLI)

- No official Anthropic Rust SDK exists: the official client SDKs are Python, TypeScript, C#, Go,
  Java, PHP and Ruby; the Agent SDK is documented for Python and TypeScript only. — sources: https://platform.claude.com/docs/en/api/client-sdks (2026-11-28), https://code.claude.com/docs/en/agent-sdk/overview (2026-11-28) — confidence: high (two official pages agree)
- crates.io search "claude agent sdk" returns many community ports (table below, by downloads and
  recency; others seen and not assessed: `cc-agent-sdk`, `claude-agent-sdk-rust` 1.0.0,
  `claude-agents-sdk`, `claude-code-client-sdk`, `starpod-agent-sdk`, `claude-agent-rust-sdk`
  0.3.0 of 2026-11-21). — sources: https://crates.io/api/v1/crates?q=claude+agent+sdk&per_page=20&sort=relevance (2026-11-28), https://crates.io/api/v1/crates/claude-agent-sdk-rs (2026-11-28), https://crates.io/api/v1/crates/anthropic-agent-sdk (2026-11-28), https://crates.io/api/v1/crates/claude-code-sdk-rust (2026-11-28), https://crates.io/api/v1/crates/claude-agent-sdk (2026-11-28) — confidence: medium (figures read from the crates.io API through a small-model summary, and downloads are a weak quality signal because bots and transitive use inflate them)

  | Crate | Version (updated) | Downloads (recent) | Licence | Note |
  |---|---|---|---|---|
  | `claude-agent-sdk-rs` (tyrchen) | 0.6.4 (2026-02-09) | 37,758 (13,394) | MIT | most mature layered design; no release for about 9.5 months |
  | `anthropic-agent-sdk` (bartolli) | 0.2.75 (2025-12-23) | 88,492 (74,681) | MIT | 3 versions; almost all downloads on the last release |
  | `claude-code-agent-sdk` (soddygo) | 0.1.39 (2026-02-13) | 11,253 (2,447) | MIT | optional `bundled-cli` feature, build script, Rust 1.90 |
  | `claude-code-sdk-rust` (PandelisZ) | 0.5.1 (2026-11-27) | 6,952 (6,052) | MIT | actively maintained; tracks Python SDK 0.2.189 |
  | `seher-claude-agent-sdk` | 0.0.59 (2026-08-25) | 2,296 | not read | part of an application repo |
  | `claude-agent-sdk` | 0.1.1 (2025-09-30) | 4,430 | MIT | repository URL points to `anthropics/claude-agent-sdk-rust`, which returns 404; publisher is an individual account; see warning below |
- Name-confusion warning: a crate named exactly `claude-agent-sdk` exists (0.1.1) and its metadata
  names an `anthropics` GitHub repository that returned HTTP 404 when fetched; nothing found shows
  it is official. The name `claude-agent-sdk` is taken on crates.io, so the project's crate names
  need a different prefix or an agreed name. — sources: https://crates.io/api/v1/crates/claude-agent-sdk (2026-11-28), https://github.com/anthropics/claude-agent-sdk-rust (2026-11-28) — confidence: medium (a 404 can also mean a private repository)
- `claude-agent-sdk-rs` design (the best-documented prior art): three layers (public API, control
  protocol `Query`, `SubprocessTransport` with custom transports allowed); entry points `query`,
  `query_stream` and `ClaudeClient`; six hook events only (PreToolUse, PostToolUse,
  UserPromptSubmit, Stop, SubagentStop, PreCompact); in-process MCP servers through a `tool!` macro
  and `create_sdk_mcp_server`; 14 normal dependencies (anyhow, async-stream, async-trait, futures,
  paste, path-absolutize, pin-project, serde, serde_json, thiserror, tokio, tracing,
  typed-builder, uuid); no TLS crate; does not bundle the CLI; claims "100% feature parity with
  Python SDK" without naming a version; 79 stars, 2 open issues, 12 open pull requests. Worth
  copying: the layering and the transport seam. Worth avoiding: `anyhow` and `async-trait` in a
  library API, `paste`, hand-written JSON schemas, and a hook list that has already fallen behind
  the CLI (the TS docs list `SessionStart`, `Setup`, `Notification`, `SessionEnd`, `PostCompact`
  and more). — sources: https://github.com/tyrchen/claude-agent-sdk-rs (2026-11-28), https://docs.rs/crate/claude-agent-sdk-rs/0.3.2 (2026-11-28), https://code.claude.com/docs/en/agent-sdk/typescript.md (2026-11-28) — confidence: medium (README and docs.rs summaries; code not read)
- Forbidden-list check on `claude-agent-sdk-rs`: its direct dependency `paste` is flagged by
  RustSec as unmaintained (RUSTSEC-2024-0436, informational, no patched version; `pastey` is the
  fork `rmcp` uses). Used as a dependency it would conflict with the constitution's "unmaintained
  crates flagged by RustSec"; no copyleft or TLS crate is among its direct dependencies; its
  transitive tree and licences were not checked (no `cargo deny` run). — sources: https://rustsec.org/advisories/RUSTSEC-2024-0436.html (2026-11-28), https://docs.rs/crate/claude-agent-sdk-rs/0.3.2 (2026-11-28), https://crates.io/api/v1/crates/rmcp/3.12.0/dependencies (2026-11-28) — confidence: medium (the advisory is primary, but the dependency list comes from a docs.rs page for 0.3.2 that also lists releases to 0.6.4, so the 0.6.4 list may differ)
- `claude-code-sdk-rust` (PandelisZ): Tokio, `SubprocessCLITransport` plus a `Transport` trait,
  hooks with `HookOnFailure`, `can_use_tool`, in-process MCP servers with arguments validated
  against the input schema, session helpers reading `~/.claude/projects`, a `SessionStore` trait;
  tests: doctests, no paid-API calls in the default suite, real-CLI tests `#[ignore]`d; 1 star;
  the repository contains an agent skill that syncs from the upstream Python SDK, so the port
  follows Python releases, not TS. Worth copying: ignored real-CLI end-to-end tests and mock
  transport tests; upstream-sync discipline. — source: https://github.com/PandelisZ/claude-agent-sdk-rust (2026-11-28) — confidence: medium (README summary; single maintainer, 1 star)
- Common weaknesses across the ports (from the pages read): single maintainers, parity claims
  without a stated reference version, and none states a TS SDK version. They all inherit the same
  CLI-compatibility exposure as the official SDKs. — sources: https://github.com/tyrchen/claude-agent-sdk-rs (2026-11-28), https://github.com/PandelisZ/claude-agent-sdk-rust (2026-11-28), https://lib.rs/crates/claude-code-agent-sdk (2026-11-28) — confidence: medium (inference from three READMEs)

### D. Rust prior art: Anthropic API clients and agent frameworks (relevant to the native path)

- Community Messages API clients: `genai` 0.7.6 (multi-provider, MIT OR Apache-2.0, updated
  2026-11-28, 674,009 downloads), `claudius` 0.33.0 (Anthropic-specific with an agent layer,
  Apache-2.0, updated 2026-06-10, 25,368 downloads), `rig-core` 0.47.1 (agent framework, 4.8 M
  downloads, updated 2026-11-25), `anthropic-ai-sdk`, `anthropic-sdk-rust`, `langchain-rust`.
  TLS backends of these crates were not checked. — sources: https://crates.io/api/v1/crates?q=anthropic&per_page=15&sort=downloads (2026-11-28), https://crates.io/api/v1/crates/genai (2026-11-28), https://crates.io/api/v1/crates/claudius (2026-11-28), https://docs.rs/crate/anthropic-ai-sdk (2026-11-28) — confidence: medium (metadata only; licence for `rig-core` and the TLS stacks not read)
- Anthropic's own "tool runner" (agent loop helper) is a beta feature of seven official SDKs and
  it does not provide human-in-the-loop approval; the docs say to use the manual loop for that. —
  source: https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-runner (2026-11-28) — confidence: high (official documentation page, read directly)

### E. `rmcp` (official Rust MCP SDK)

- `rmcp` 3.12.0 (repository `modelcontextprotocol/rust-sdk`), created 2025-03-16, updated
  2026-11-26, about 56 M downloads (33 M recent), all recent versions Apache-2.0, none yanked;
  DeepWiki reports a stable post-1.0 line, SemVer, MSRV 1.88 treated as a breaking change when
  raised, and Tier 1 status in the roadmap (its wiki quoted 3.0.1 and 3.1.0, so it lags crates.io). —
  sources: https://crates.io/api/v1/crates/rmcp (2026-11-28), https://deepwiki.com/search/6308d3a7-2650-448e-a412-53a68c21ad6f (2026-11-28) — confidence: medium (version, licence and downloads are primary registry data, but Tier 1 status and MSRV come from DeepWiki, which is several versions behind)
- Default features are `base64`, `macros`, `server`. The HTTP client is opt-in
  (`transport-streamable-http-client-reqwest`) and TLS is a separate choice: the `reqwest`
  feature uses rustls, `reqwest-native-tls` uses the platform stack (OpenSSL on Linux) and is
  forbidden by the constitution. Its optional `reqwest` dependency has default features off. —
  sources: https://deepwiki.com/search/6308d3a7-2650-448e-a412-53a68c21ad6f (2026-11-28), https://docs.rs/rmcp/latest/rmcp/ (via Context7, 2026-11-28), https://crates.io/api/v1/crates/rmcp/3.12.0/dependencies (2026-11-28) — confidence: high (documentation, DeepWiki and dependency list agree)
- Transports are pluggable: any `Transport` implementation, a `futures` `Sink`+`Stream` pair, a
  `tokio` `AsyncRead`+`AsyncWrite` pair or a `Worker` can serve a server, which suggests an
  in-process `mcp_message` bridge could feed an `rmcp` server without a socket. Nobody in the
  pages read has built that bridge; it is an inference. — sources: https://docs.rs/rmcp/latest/rmcp/transport/index.html (via Context7, 2026-11-28), https://deepwiki.com/search/6308d3a7-2650-448e-a412-53a68c21ad6f (2026-11-28) — confidence: low (inference; needs a spike)
- Fit for CHG-001: the Claude Code CLI itself connects stdio, SSE and HTTP MCP servers named in
  `--mcp-config`, so the SDK does not need an MCP client for those. `rmcp` matters only for
  in-process SDK servers (which can also be hand-written, as the Python and Rust ports do, as a
  small JSON-RPC router over `initialize`, `tools/list`, `tools/call`) and is deferred with MCP
  by Q-scope-01. — sources: https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/transport/subprocess_cli.py (2026-11-28), https://github.com/tyrchen/claude-agent-sdk-rs (2026-11-28) — confidence: medium (inference from two implementations)

### F. Rust building blocks (only the non-obvious choices)

- tokio `Command` does not kill the child when the `Child` handle is dropped unless
  `kill_on_drop(true)` is set, and on Unix a dropped child is reaped only best-effort in the
  background; the docs advise `child.wait().await` or `child.kill().await` for guarantees. For a
  CLI that holds a model session, a leaked process is the main failure mode, so `kill_on_drop` plus
  an explicit async `close()` that mirrors Python's sequence (stdin EOF, grace period, kill) is the
  pattern the docs point to. `Child::kill` waits; `start_kill` does not. — sources: https://docs.rs/tokio/latest/tokio/process/struct.Command.html (via Context7, 2026-11-28), https://docs.rs/tokio/latest/tokio/process/struct.Child.html (via Context7, 2026-11-28) — confidence: high (tokio documentation)
- Process-tree termination is not offered by tokio itself: `rmcp` pulls `process-wrap` for it.
  The Claude Code CLI terminates the process tree of its Bash children on SIGTERM, so a graceful
  stdin-EOF-then-SIGTERM close protects the tree better than an immediate kill. The Windows
  behaviour of `kill` on a tree was not verified. — sources: https://crates.io/api/v1/crates/rmcp/3.12.0/dependencies (2026-11-28), https://code.claude.com/docs/en/headless.md (2026-11-28) — confidence: low (dependency list plus an inference; Windows not tested)
- serde: `#[serde(tag = "type")]` (internally tagged) works for struct, newtype and unit variants
  but not tuple variants; `#[serde(other)]` can absorb unknown tags but only on a unit variant,
  so the payload of an unknown message is lost. The CLI adds message types and fields between
  releases and the official parser skips unknown types, so a forward-compatible design needs an
  explicit `Unknown(serde_json::Value)` fallback (hand-written `Deserialize` or a two-step parse of
  the `type` field) and `#[non_exhaustive]` enums, rather than relying on `serde(other)`. Mixing
  `flatten` with internally tagged enums has limitations that must be tested; this was not
  verified in the documentation read. — sources: https://serde.rs/enum-representations.html (via Context7, 2026-11-28), https://serde.rs/variant-attrs.html (via Context7, 2026-11-28), https://raw.githubusercontent.com/anthropics/claude-agent-sdk-python/main/src/claude_agent_sdk/_internal/message_parser.py (2026-11-28) — confidence: medium (serde documentation for the limits; the fallback design is an inference)
- `tokio_util::sync::CancellationToken` offers child tokens, `cancelled()` futures and a
  `DropGuard`; it needs `tokio-util`, which `rmcp` also depends on. The TS option is an
  `abortController`; Python and the Rust ports use `interrupt` plus drop. Which of token, `Future`
  or drop semantics to expose is a spec decision already framed in C001-OA-002. — sources: https://github.com/tokio-rs/tokio (via Context7, 2026-11-28), https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html (via Context7 library docs of tokio, 2026-11-28) — confidence: high (API signatures from the tokio documentation; the choice itself is open and framed in C001-OA-002)
- Licences of the building blocks checked: `rmcp` Apache-2.0; `genai` MIT OR Apache-2.0;
  `claudius` Apache-2.0; community SDKs MIT. tokio, serde, `tokio-util` licences were not opened in
  this session; a `cargo deny` run at spec time must confirm tokio, serde, `thiserror`,
  `tokio-util`, `futures` and any builder crate. — sources: https://crates.io/api/v1/crates/rmcp (2026-11-28), https://crates.io/api/v1/crates/genai (2026-11-28), https://crates.io/api/v1/crates/claudius (2026-11-28) — confidence: medium (checked crates only)

### G. Native path (Messages API plus an in-process agent loop)

- Feasible without the CLI: the official docs describe the "Client SDK" route in which "you write
  the tool loop yourself, or let the client SDK's beta tool runner drive it", and Rust Messages API
  clients and agent frameworks exist (section D). No official Rust client exists, so the HTTP,
  streaming, retry and TLS layers would be community code or written here. — sources: https://code.claude.com/docs/en/agent-sdk/overview (2026-11-28), https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-runner (2026-11-28), https://crates.io/api/v1/crates?q=anthropic&per_page=15&sort=downloads (2026-11-28) — confidence: medium (feasibility is documented, but the state of the Rust client libraries is read from metadata only)
- Capabilities of the Agent SDK that live in the Claude Code runtime, not in the SDK, and that a
  native loop would have to re-implement or drop: the built-in tools (read, write, edit files, run
  commands, search the web), the permission system and modes, sessions with resume and fork,
  hooks, subagents, MCP connections, skills, commands and memory loading from `.claude/` and
  `~/.claude/`, plugins, cost tracking, context management, file checkpointing and rewind. The
  system prompt and the model-specific behaviour of Claude Code are also part of the runtime. —
  sources: https://code.claude.com/docs/en/agent-sdk/overview (2026-11-28), https://code.claude.com/docs/en/agent-sdk/typescript.md (2026-11-28) — confidence: high (official capability table; the size of each re-implementation is an estimate and is not given by a source)
- Parity consequence: wire-protocol parity ("same wire protocol where one exists") cannot apply
  to a native loop, since there is no peer to talk to; only API-level parity could. Authentication
  differs little: both routes need API-key style credentials under the terms in section A. —
  sources: https://code.claude.com/docs/en/agent-sdk/overview (2026-11-28), https://code.claude.com/docs/en/headless.md (2026-11-28) — confidence: medium (inference from the docs and the C001-DEC-001 transport decision)
- Prior art for the native direction shows what "lightweight" looks like: crates such as `claudius`
  provide an Anthropic client with an agent layer (message management, tools, budgeting) but none of
  the Claude Code built-ins. — sources: https://crates.io/api/v1/crates/claudius (2026-11-28), https://docs.rs/crate/claudius/0.23.0/source/README.md (2026-11-28) — confidence: low (the README itself was only seen as a search-result title, not opened; the crates.io description is "SDK for the Anthropic API")

## Confidence

Overall: high for the protocol (the Python SDK source, TS changelog and official docs agree on
envelope, subtypes and discovery), medium for prior-art maturity (page summaries, crate code not
read), medium for the telemetry assumption, low for the in-process `rmcp` bridge and the Windows
process-tree behaviour. What would raise it: (1) reading `SdkMcpBridge.handle` and the TS `sdk.d.ts`
types for the exact control-request and message schemas; (2) running `cargo deny` / `cargo tree`
on the shortlisted crates; (3) a spike that spawns the installed CLI (2.1.332) with
`--input-format stream-json` and records a golden transcript of `initialize`, `can_use_tool`,
`hook_callback`, `mcp_message` and `interrupt`; (4) reading the rest of the env-vars page and the
CLI-reference page for flags and for telemetry behaviour under SDK use.

## Implications

- (Superseded 2026-11-28: C001-DEC-001 was replaced by C001-DEC-003, native runtime; the protocol findings remain reference material.) C001-DEC-001 stands: the evidence supports a transport trait with the CLI subprocess first, and
  closes one of its two open assumptions (embedding the binary is impossible: 402 MB against the
  10 MB limit). The second is only partly confirmed: nonessential traffic can be switched off by
  environment variable, but the SDK would need to document it and decide whether to set it by
  default. Anything that fetches the CLI automatically conflicts with the constitution's network rule.
- The wire protocol has no published specification and no stability promise; compatibility rests
  on version tracking (TS: same patch number as Claude Code 2.1.N; Python: minimum 2.0.0 with a
  warning) and on `capabilities` feature detection. The protocol crate should therefore carry its
  own reference version (constitution Principle 1 already asks each change to cite the TS version
  ported) and tolerate unknown message types, subtypes and fields.
- The TS SDK cannot be read; the specification will rest on the official documentation, the
  published `sdk.d.ts` types, the changelog and the Python SDK source. Which of these may be
  consulted, and under which licence the Rust crates are released, is for P-01 (questions below).
- Reuse versus rewrite: the community crates are all MIT and could be studied, but the most
  mature has an unmaintained direct dependency (`paste`) and a stale release cadence; the most
  active has one star and tracks Python, not TS. Adopting one as a dependency would tie the public
  API to a single maintainer (Principles 3 and 7); the choice is for the spec, with the
  forbidden-list findings above as input.
- The crate name `claude-agent-sdk` is taken by a crate of unverified origin, and Anthropic's
  branding rules forbid "Claude Code" in product names; the name prefix (glossary, spec) needs a
  crates.io availability check.
- `rmcp` is a sound candidate for the deferred MCP change (Apache-2.0, official, rustls by
  feature, custom transports), but is not needed for the foundation slice.
- The native path is feasible but loses most of what the Agent SDK offers (built-in tools,
  permissions, sessions, hooks, subagents, skills); it is a later transport at best, as DEC-001
  already allows.
- Risks for later IDs: R-risk of CLI flag and protocol drift between releases (needs a version
  matrix and golden-transcript tests with an `#[ignore]`d real-CLI suite); leaked child processes
  (needs `kill_on_drop` and a tested `close()`); NFR-D-02 benchmark needs a mock transport that
  replays recorded frames.

## Conflicting evidence

- Python SDK licence: README says use is governed by Anthropic's Commercial Terms (and the TS
  README says the same); the GitHub sidebar labels the Python repository "MIT license". Both were
  read through page summaries. Not resolved here; the LICENSE files were not opened.
- Python SDK parity claims versus the TS SDK: the Python SDK is not a superset of the TS SDK
  (Python has `ClaudeSDKClient`, TS has `startup()`/`prewarm()` and other methods); prior-art crates
  that claim "100% parity with the Python SDK" therefore do not equal TS parity, and none names a
  version. Weighed: treated the Python source as the protocol reference and the TS docs and
  changelog as the capability reference.
- DeepWiki versus crates.io for `rmcp`: DeepWiki quotes 3.0.1 and 3.1.0, crates.io lists 3.12.0.
  crates.io was preferred; DeepWiki was used only for features and policy.
- docs.rs page for `claude-agent-sdk-rs` 0.3.2 lists releases up to 0.6.4: the dependency list read
  may belong to an older version than the latest.

## Follow-up questions

- What are the exact JSON schemas of the stdin user message (`type: "user"` with `message`,
  `parent_tool_use_id`, `session_id`?), the `result` message and the `system/init` message? Read
  `sdk.d.ts` from the npm package and the TS reference's `SDKMessage` section (the page read was truncated).
- What do the `hook_callback` input shapes look like per hook event, and which events exist at
  CLI 2.1.332 (the TS reference page was truncated before `HookEvent`)?
- How does the CLI behave with `--bare` and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` under an
  SDK-launched run, and should the SDK default to either?
- Does Anthropic permit redistributing the Claude Code binary in a third-party package (relevant
  to a later bundled transport)? Not found in the pages read.
- Which tokio, serde and builder crates meet the licence check (`cargo deny`) at the pinned MSRV?
- Windows specifics: `.cmd` shim refusal, `claude.exe` discovery, process-tree termination.
