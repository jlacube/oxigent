---
id: C001-R-004
artifact: ideation/research
change: CHG-001
phase: 00-ideation
status: draft
---
# R-004 — Competitive analysis: four Rust Claude Agent SDK ports, codex-rs and rig

## Question

P-01's question (verbatim): "read the ports' code, check their current releases, and add codex-rs
and rig."

Brief: produce a competitive analysis of oxigent (a native Rust agent runtime over the Anthropic
Messages API, no Claude Code binary, C001-DEC-003) against the four community Rust ports
`claude-agent-sdk-rs` (tyrchen), `anthropic-agent-sdk` (bartolli), `claude-code-agent-sdk`
(soddygo) and `claude-code-sdk-rust` (PandelisZ), plus `codex-rs` (the Rust runtime of `openai/codex`)
and `rig` (`rig-core`, 0xPlaygrounds). Per project: current release and date, licence, maintenance
signals, architecture, feature coverage, source code read, test approach, dependency hygiene against
the constitution's forbidden list. Then a feature matrix against C001-CAP-01 to C001-CAP-12 and later
items, positioning, what to copy or avoid, and a 1 to 5 rating per criterion that says whether it
rests on code read or on a README.

Why asked: C001-R-002 section C and D scanned the same prior art on 2026-11-28 from READMEs and
registry pages, with code unread. P-01 wants to know where oxigent stands and what the code shows.
This note builds on C001-R-002 and C001-R-003 and reports what changed since.

## Method

Routes in the order of the research protocol (repository questions first through the repository
knowledge base, then source files on the web).

1. **Repository knowledge base (DeepWiki).** `ask_wiki_question` on `tyrchen/claude-agent-sdk-rs`,
   `openai/codex` and `0xPlaygrounds/rig` answered (shallowly: it said repeatedly that the snippets
   it held did not show function bodies). `bartolli/anthropic-agent-sdk`,
   `soddygo/claude-code-agent-sdk` and `PandelisZ/claude-agent-sdk-rust` returned "Repository not
   found" (not indexed). For those three: `DeepWiki unavailable (Repository not found: not indexed);
   substitute: WebFetch of raw GitHub files`.
2. **Library documentation (Context7).** Not used: the question concerns repository internals and
   registry facts, not the API of a named library.
3. **Web.** crates.io API (version, dates, licence, MSRV, downloads), GitHub REST API (repository
   metadata, commits since 2026-09-04, contributors, releases, trees, directory listings), raw
   GitHub source files (transport, control protocol, message types, hooks, permissions, errors,
   `Cargo.toml`, `build.rs`, `deny.toml`, changelogs, READMEs), RustSec advisory pages, one OpenAI
   documentation page.
4. **Local artifacts (read only).** C001-R-002, C001-R-003, C001-DEC-003, `scope.md`, the
   constitution, the workspace `Cargo.toml` and the work breakdown, for oxigent's own state.

Limits that the ratings account for:

- **WebFetch passes every page through a small summarising model.** "Code read" below means the
  raw source file was fetched and summarised against a targeted question, not that every line was
  read by a human or by me. Where two summaries or two sources disagree the finding says so.
- **Basis tags** used in the rating tables: **[code]** a source file was fetched and read for this
  criterion; **[docs]** README, changelog, documentation page or DeepWiki; **[meta]** registry or
  GitHub metadata; **[spec]** oxigent's own specification and manifests, not a shipped release;
  **[inf]** inference.
- `codex-rs` (175 workspace members) and `rig` (33 crates and 11 plugins) are too large to read in
  full; about a dozen files each were read, chosen for the brief's key modules. Directory listings
  stand in for unread test files.
- No crate was installed or run; no `cargo tree`, `cargo deny` or `cargo audit` was executed.
  Dependency hygiene rests on manifests, `deny.toml` files and RustSec pages. Transitive trees are
  unverified for every project.
- No instruction embedded in any fetched page or repository file was found. One documentation URL
  (`developers.openai.com/codex/config-advanced`) redirected to `learn.chatgpt.com`, a different
  host; the redirect target was fetched as a documentation page only.

Dates: every source was opened on 2026-12-04, which is the access date throughout.

## Findings

### A. Release and maintenance snapshot (as of 2026-12-04)

- `claude-agent-sdk-rs` (tyrchen): latest release 0.6.4 on 2026-02-09 (MIT, Rust 1.90, edition
  2024); no release for about 10 months; the last commit on the default branch is also 2026-02-09,
  and no commit falls inside the last three months (the GitHub `pushed_at` of 2026-10-04 is a pull
  request branch); 79 stars, 27 forks, 14 open issues and pull requests (at least six pull requests
  visible, the oldest from 2026-03-06, among them a fix for a stream-death bug and one that
  "aligns with latest official Claude Agent SDK features"); 5 contributors, 49 commits by the
  author. Unchanged since C001-R-002. — sources:
  https://crates.io/api/v1/crates/claude-agent-sdk-rs (2026-12-04),
  https://api.github.com/repos/tyrchen/claude-agent-sdk-rs (2026-12-04),
  https://api.github.com/repos/tyrchen/claude-agent-sdk-rs/commits?per_page=5 (2026-12-04),
  https://api.github.com/repos/tyrchen/claude-agent-sdk-rs/pulls?state=open&per_page=30 (2026-12-04),
  https://api.github.com/repos/tyrchen/claude-agent-sdk-rs/contributors (2026-12-04) — confidence:
  high (registry and GitHub API values; the pull-request list was truncated, so the count of open
  pull requests is a lower bound)
- `anthropic-agent-sdk` (bartolli): latest release 0.2.75 on 2025-12-23 (3 releases in 16 days,
  MIT, Rust 1.85); last push 2026-04-05; no commits in the last three months; 10 stars, 4 forks,
  0 open issues; 2 contributors (7 commits by the author). Unchanged since C001-R-002. — sources:
  https://crates.io/api/v1/crates/anthropic-agent-sdk (2026-12-04),
  https://api.github.com/repos/bartolli/anthropic-agent-sdk (2026-12-04),
  https://api.github.com/repos/bartolli/anthropic-agent-sdk/commits?since=2026-09-04T00:00:00Z&per_page=100 (2026-12-04),
  https://api.github.com/repos/bartolli/anthropic-agent-sdk/contributors (2026-12-04) — confidence:
  high (registry and GitHub API values)
- `claude-code-agent-sdk` (soddygo): latest release 0.1.39 on 2026-02-13 (MIT, Rust 1.90, 11,284
  downloads of which 2,091 recent); last push 2026-04-28; no commits in the last three months; 0
  stars, 1 fork; 3 contributors (soddygo 42 commits, tyrchen 32), which shows it is derived from
  tyrchen's code base. Unchanged since C001-R-002. — sources:
  https://crates.io/api/v1/crates/claude-code-agent-sdk (2026-12-04),
  https://api.github.com/repos/soddygo/claude-code-agent-sdk (2026-12-04),
  https://api.github.com/repos/soddygo/claude-code-agent-sdk/commits?since=2026-09-04T00:00:00Z&per_page=100 (2026-12-04),
  https://api.github.com/repos/soddygo/claude-code-agent-sdk/contributors (2026-12-04) — confidence:
  high (registry and GitHub API values; "derived from" is an inference from the contributor list and
  the identical file layout)
- `claude-code-sdk-rust` (PandelisZ): latest release 0.5.1 on 2026-11-27 (MIT, edition 2021, no MSRV
  declared); 8 releases between 2026-06-04 and 2026-11-27; maintenance comes in bursts: no commit
  between 2026-09-04 and 2026-11-26, then at least 17 commits on 2026-11-27 alone (0.5.0 and 0.5.1,
  the latter after a parity pass against Python SDK 0.2.189, "verified against Claude Code CLI
  2.1.332"); 1 star, 1 fork, 1 open issue; 1 contributor (54 commits). Unchanged since C001-R-002
  as to version. — sources: https://crates.io/api/v1/crates/claude-code-sdk-rust (2026-12-04),
  https://api.github.com/repos/PandelisZ/claude-agent-sdk-rust (2026-12-04),
  https://api.github.com/repos/PandelisZ/claude-agent-sdk-rust/commits?since=2026-09-04T00:00:00Z&per_page=100 (2026-12-04),
  https://api.github.com/repos/PandelisZ/claude-agent-sdk-rust/commits?since=2026-09-04T00:00:00Z&until=2026-11-26T00:00:00Z&per_page=100 (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/CHANGELOG.md (2026-12-04),
  https://api.github.com/repos/PandelisZ/claude-agent-sdk-rust/contributors (2026-12-04) — confidence:
  high (registry, GitHub API and changelog agree; the 17-commit figure is a lower bound because the
  response was truncated)
- `codex-rs` (workspace in `openai/codex`): latest stable tag `rust-v0.173.0` on 2026-12-02, with
  alpha tags almost daily (`rust-v0.175.0-alpha.27` on 2026-12-03); Apache-2.0; created 2025-04-13;
  137,257 stars, 21,735 forks, 29,434 open issues (the API figure includes pull requests); last push
  2026-12-04; 100 or more contributors (top: 2,192, 1,206, 1,057 commits). The Rust workspace is
  not published on crates.io (`codex-core` returns 404; workspace package version is `0.0.0`), so
  it cannot be consumed as a dependency. — sources: https://api.github.com/repos/openai/codex (2026-12-04),
  https://api.github.com/repos/openai/codex/releases/latest (2026-12-04),
  https://api.github.com/repos/openai/codex/releases?per_page=6 (2026-12-04),
  https://api.github.com/repos/openai/codex/contributors?per_page=100 (2026-12-04),
  https://crates.io/api/v1/crates/codex-core (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/Cargo.toml (2026-12-04) — confidence:
  high (GitHub API, registry 404 and manifest agree)
- `rig-core` (repository `0xPlaygrounds/rig`): latest release 0.47.2 on 2026-12-02 (C001-R-002 had
  0.47.1); cadence 0.45 on 2026-10-19, 0.46 on 2026-10-31, 0.47.0 on 2026-11-20, 0.47.1 on
  2026-11-25, 0.47.2 on 2026-12-02; MIT; Rust 1.97.1 (edition 2024); about 5.0 M downloads (2.4 M
  recent); 9,377 stars, 1,045 forks, 84 open issues and pull requests; last push 2026-12-03; 100
  or more contributors but concentrated (top: 872, 249, 160 commits). Pre-1.0: the migration guide
  calls 0.40, 0.41, 0.43 to 0.47 disruptive and says 0.47 had 95 breaking pull requests out of 280.
  — sources: https://crates.io/api/v1/crates/rig-core (2026-12-04),
  https://api.github.com/repos/0xPlaygrounds/rig (2026-12-04),
  https://api.github.com/repos/0xPlaygrounds/rig/releases?per_page=6 (2026-12-04),
  https://api.github.com/repos/0xPlaygrounds/rig/contributors?per_page=100 (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/MIGRATING.md (2026-12-04) — confidence:
  high (registry, GitHub API and the project's own migration guide)

### B. What changed since C001-R-002 (2026-11-28)

- `rig` is no longer only an agent framework. Since the 0.47.0 reorganisation (2026-11-20) the
  repository ships `rig`, a terminal coding agent built on `rig-harness` (a Bevy plugin app) with
  tools, commands, sessions, sign-in and terminal UI as plugins, MCP (`rig-rmcp`, rmcp 3.9), and a
  split into `rig-core` (messages, models, tools, providers), `rig-agent` (agents and state) and a
  facade. This puts rig in the same product space as C001-CAP-12 and is the main change. — sources:
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-harness/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/CHANGELOG.md (2026-12-04) — confidence:
  high (README, crate README and changelog agree)
- `chrono` is now flagged by RustSec as unmaintained (advisory RUSTSEC-2026-0543, issued
  2026-11-17, all versions, no patched version, alternatives `jiff` or `time`). C001-R-002 did not
  record it. It is a direct dependency of `claude-code-agent-sdk` (soddygo) and of
  `claude-code-sdk-rust` (PandelisZ), and is on the `cargo deny` ignore list of codex-rs. The older
  `paste` advisory (RUSTSEC-2024-0436) still stands and is a direct dependency of tyrchen's and
  soddygo's crates. — sources: https://rustsec.org/advisories/RUSTSEC-2026-0543.html (2026-12-04),
  https://rustsec.org/advisories/RUSTSEC-2024-0436.html (2026-12-04),
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/Cargo.toml (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/Cargo.toml (2026-12-04),
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/Cargo.toml (2026-12-04) —
  confidence: high (RustSec pages and manifests)
- tyrchen's current manifest has 16 direct dependencies, among them `flume`, `dashmap`, `paste` and
  `anyhow` (C001-R-002 listed 14 from a docs.rs page for 0.3.2). `rmcp` is at 3.12.1
  (2026-12-02; C001-R-002 had 3.12.0). The four ports, their versions and star counts are otherwise
  unchanged, and no new Rust port with meaningful downloads appeared in the first page of a
  crates.io search sorted by recent downloads. — sources:
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/Cargo.toml (2026-12-04),
  https://crates.io/api/v1/crates?q=claude+agent&per_page=12&sort=recent-downloads (2026-12-04) —
  confidence: medium (manifest is primary; "no new port" rests on one page of a search that
  returned many unrelated crates)

### C. The four CLI-wrapping ports: architecture and code read

All four spawn the `claude` CLI with `--output-format stream-json --verbose` and speak the CLI's
control protocol on its stdin and stdout. None contains a Messages API client, an agent loop, a
built-in tool or a permission engine: those run inside the CLI.

- **tyrchen (`claude-agent-sdk-rs`), transport.** Discovery order: `claude --version` on `PATH`,
  `which` or `where`, fixed directories, then `CLAUDE_CLI_PATH`. It builds about 30 flags, sets
  `CLAUDE_CODE_ENTRYPOINT` and `CLAUDE_AGENT_SDK_VERSION`, warns (never fails) below a minimum CLI
  version, makes no network call, contains no `unsafe`, hides the console window on Windows. Three
  defects follow from the code: the stdout buffer cap (default 10 MB) is a cumulative byte counter
  that is never reset per line, so a long session ends with a buffer error (an open pull request,
  #28, proposes the fix); `close()` waits on the child with no timeout and does not kill it; the
  `--add-dir` loop is written twice, so directories are passed twice. — sources:
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/internal/transport/subprocess.rs (2026-12-04),
  https://api.github.com/repos/tyrchen/claude-agent-sdk-rs/pulls?state=open&per_page=30 (2026-12-04)
  — confidence: medium (source file summarised by a small model; the open pull request title
  corroborates the buffer defect, the other two defects are single-source)
- **tyrchen, control protocol.** Outgoing subtypes: `initialize`, `interrupt`, `set_permission_mode`,
  `set_model`, `rewind_files`. Incoming: `hook_callback` and `mcp_message` only; `can_use_tool`
  has no handler in `query_full.rs` or `client.rs`, and any other subtype yields an error without a
  reply, so the CLI may wait. No timeout on outgoing requests. `ClaudeAgentOptions` still exposes a
  `can_use_tool` callback, which the code read does not dispatch. DeepWiki could not show the
  dispatch either. This is a stronger weakness than C001-R-002 recorded (README claim of "100%
  feature parity with Python SDK"). — sources:
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/internal/query_full.rs (2026-12-04),
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/client.rs (2026-12-04),
  https://deepwiki.com/search/84cf8319-09f3-43eb-a754-e4ec56802c6e (2026-12-04) — confidence: medium
  (two files read plus DeepWiki; a negative finding from a summary, so a handler in another file
  cannot be fully excluded)
- **tyrchen, types.** `Message` is internally tagged with `Assistant`, `System`, `Result`,
  `StreamEvent`, `User` and `ControlCancelRequest`; `ContentBlock` has text, thinking, tool use, tool
  result and image. No catch-all variant and no `#[non_exhaustive]`: an unknown top-level `type`
  fails deserialisation (the official Python parser skips unknown types, see C001-R-002).
  `SystemMessage.subtype` is a free string. Hook events: six (PreToolUse, PostToolUse,
  UserPromptSubmit, Stop, SubagentStop, PreCompact), matchers only on the two tool events. Error
  enum `ClaudeError` has 11 variants including `Other(anyhow::Error)`, not `#[non_exhaustive]`. —
  sources: https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/types/messages.rs (2026-12-04),
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/types/hooks.rs (2026-12-04),
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/errors.rs (2026-12-04) —
  confidence: medium (files summarised by a small model; absence of an attribute is a negative
  finding)
- **tyrchen, tests.** `tests/` holds five files (client, error handling, integration with a mock
  transport, mock framework, real fixtures); `fixtures/raw_messages/` holds 97 JSON messages; a
  `testing` feature exposes a mock transport, scenario, snapshot and builder modules; dev
  dependencies `mockall` and `tokio-test`. — sources:
  https://api.github.com/repos/tyrchen/claude-agent-sdk-rs/git/trees/master?recursive=1 (2026-12-04),
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/Cargo.toml (2026-12-04) —
  confidence: medium (file listing and manifest; test contents not read)
- **bartolli (`anthropic-agent-sdk`), design.** Spawns the CLI with `--print`; discovery by
  `which` plus five fixed directories (defaults `HOME` to `/root`, no Windows directories); it
  filters dangerous environment variables (`LD_PRELOAD`, `PATH`, `NODE_OPTIONS`) and allowlists
  `extra_args` (4 names), which no other port does; close sequence cancels, closes stdin, waits up
  to 5 s, then kills; 1 MB buffer; 20-variant `ClaudeError` without `#[non_exhaustive]`. — sources:
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/transport/subprocess.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/error.rs (2026-12-04) —
  confidence: medium (source files summarised by a small model)
- **bartolli, protocol and hooks.** The `control` module defines its own `method`-tagged envelope
  with a "protocol version 1.0" handshake that is not the CLI's `control_request` envelope; the
  client builds the real `control_request` frames inline and the file comments that the CLI "doesn't
  use a separate control protocol initialization". The CLI's `can_use_tool`, `hook_callback` and
  `mcp_message` subtypes do not appear in the files read. Hook and permission replies are built and
  then discarded (`let _request = ...`; the hook task notes that sending is not implemented), so
  in-process hooks (12 events, simple pipe matchers, 60 s default timeout) and permission callbacks
  cannot influence the CLI as shipped, although the README claims parity for 12 hook events. Runtime
  setters such as `set_model` are "stored locally only". — sources:
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/client.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/control/protocol.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/hooks.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/README.md (2026-12-04) —
  confidence: medium (negative findings from small-model summaries of three files; they agree with
  each other)
- **bartolli, OAuth.** `auth/oauth.rs` runs an OAuth 2.0 PKCE login for Claude Max and Pro
  subscribers with "Claude Code's client ID", authorising at `claude.ai/oauth/authorize` and
  exchanging tokens at `console.anthropic.com/v1/oauth/token`, scopes `user:profile user:inference`.
  C001-R-002 section A records that Anthropic does not allow third-party products to offer claude.ai
  login; C001-CON-06 and C001-NG-03 keep oxigent in the API-key family. — sources:
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/auth/oauth.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/CHANGELOG.md (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/README.md (2026-12-04),
  file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/.sdd/001-porting-anthropic-agents-sdk-from-ts-to/00-ideation/research/R-002-rust-prior-art-and-runtime-protocol.md (2026-12-04) — confidence: high
  (module, changelog and README agree; the terms point is from C001-R-002, itself rated high)
- **soddygo (`claude-code-agent-sdk`), design.** Same layout as tyrchen's crate plus: a
  `session_store` module (disk, memory, batcher, resume, mutations) with transcript mirroring; 10
  hook events; a 60 s default control-request timeout that can be disabled; `can_use_tool` handled
  with a default deny when no callback exists; every inbound request answered; `mcp_status`,
  `context_usage`, `stop_task`, `mcp_reconnect`, `mcp_toggle` requests; 13-variant `ClaudeError`
  without `#[non_exhaustive]`. The 0.4.0 changelog claims parity with Python SDK 0.4.0. — sources:
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/src/internal/query_full.rs (2026-12-04),
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/src/types/hooks.rs (2026-12-04),
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/src/errors.rs (2026-12-04),
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/CHANGELOG.md (2026-12-04),
  https://api.github.com/repos/soddygo/claude-code-agent-sdk/git/trees/master?recursive=1 (2026-12-04)
  — confidence: medium (files summarised by a small model; session store seen in the file listing
  only)
- **soddygo, `bundled-cli` build script.** With the `bundled-cli` feature, `build.rs` downloads the
  CLI at build time with `curl -fsSL https://claude.ai/install.sh | bash` (or PowerShell
  `irm .../install.ps1 | iex` on Windows), with no checksum or signature check, stores it under
  `~/.claude/sdk/bundled/<version>/`, and temporarily moves any existing `~/.local/bin/claude`
  aside because the installer writes there. Offline and uncached, the build panics. For oxigent's
  constitution this is a network call that the user did not initiate, in a build script; it confirms
  why C001-R-002 recommended discovery only. — sources:
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/build.rs (2026-12-04) —
  confidence: medium (single file summarised by a small model; behaviour of the downloaded
  installer scripts is outside the file)
- **PandelisZ (`claude-code-sdk-rust`), runtime.** The most complete port by file count (the
  listing shows 21 test files). A background router with supervised tasks (handlers tracked in an
  in-flight map and aborted on `control_cancel_request` or close), a `tokio::time::timeout` on every
  control request, panics caught in frame routing and in control handlers, a dedicated stdin writer
  task so stdout keeps draining, transcript mirroring to a `SessionStore`, and typed messages for
  `rate_limit_event`, `conversation_reset`, task and hook system subtypes. Parse failures are
  yielded as items and the stream continues, except for a malformed `result` (ends the turn) and
  malformed JSON (fatal). Closing follows stdin EOF, 5 s, SIGTERM, 5 s, SIGKILL, with
  `kill_on_drop(true)`; no process group is created (the child pid only). Three `unsafe` blocks,
  Unix only (`libc::kill`, `getpwnam_r`, `mem::zeroed`), each with a safety comment. — sources:
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/internal/runtime.rs (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/internal/transport.rs (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/types/messages.rs (2026-12-04)
  — confidence: medium (three files summarised by a small model)
- **PandelisZ, discovery, hooks, errors, tests.** Discovery: explicit path, bundled `_bundled/claude`,
  `PATH` plus six fallbacks on Unix; on Windows native `claude.exe` only, and `.cmd` or `.bat` shims
  are refused (same rule as the official Python SDK, see C001-R-002); the CLI version is read once
  from `system/init` (minimum 2.0.0), never from `claude -v`; no network access. Hooks: 10 typed
  events plus any string key, with a long list of `hookSpecificOutput` variants (includes
  `PermissionDenied`, `PreModelSwitch`, `Elicitation`, `MessageDisplay`); callbacks are
  `Arc<dyn Fn(...) -> Future>` closures, not an async trait. Errors: 12-variant `ClaudeSDKError`
  with `is_connection_error`, `is_process_error`, `exit_code` helpers, not `#[non_exhaustive]`.
  Tests: normal suite never calls the paid API; e2e tests are `#[ignore]`d; README compiled as
  doctests; a `wire_parity` test file; a parity-audit script and a synced baseline file
  (`UPSTREAM_BASELINE.md`, `parity_known.tsv`) under `.agents/skills/sync-upstream-python-sdk`. The
  upstream is the Python SDK (v0.2.189), not the TypeScript SDK; the CLI used for verification
  (2.1.332) is the same version that C001-CON-03's TypeScript reference (0.3.332) tracks. — sources:
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/internal/cli_discovery.rs (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/types/hooks.rs (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/error.rs (2026-12-04),
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/README.md (2026-12-04),
  https://api.github.com/repos/PandelisZ/claude-agent-sdk-rust/git/trees/main?recursive=1 (2026-12-04),
  file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/.sdd/001-porting-anthropic-agents-sdk-from-ts-to/10-spec/10-context/scope.md (2026-12-04) — confidence: medium (small-model
  summaries; test contents not read, only names and README claims)

### D. Dependency hygiene against the constitution's forbidden list

Checked from manifests and RustSec pages only; transitive trees were not examined for any project.

| Project | Direct deps | Copyleft | OpenSSL / native-tls | Unmaintained (RustSec) | Telemetry or unrequested network | Nightly |
|---|---|---|---|---|---|---|
| tyrchen 0.6.4 | 16 (tokio, async-trait, futures, flume, dashmap, serde, thiserror, anyhow, paste, uuid, typed-builder, tracing, ...) | none seen | no TLS crate | `paste` direct (RUSTSEC-2024-0436) | none | no |
| bartolli 0.2.75 | 17 (+ optional rmcp 0.12, schemars) | none seen | `reqwest` with `rustls-tls`, default features off | none seen at direct level | OAuth to claude.ai and console.anthropic.com when the user logs in | no |
| soddygo 0.1.39 | 19 + libc | none seen | no TLS crate | `paste`, `chrono` direct | `bundled-cli` build script downloads the CLI, unverified | no |
| PandelisZ 0.5.1 | 17 (+ optional opentelemetry) | none seen | no TLS crate | `chrono` direct (RUSTSEC-2026-0543) | none (otel opt-in feature, trace context only) | no |
| codex-rs | 175 workspace members | none seen (licence allowlist includes MPL-2.0) | `reqwest` 0.12 with default features on and `openssl-sys` in workspace deps (so native-tls and OpenSSL are probably in the tree, an inference); `rustls` with `aws-lc-rs` also used | 20 or more RustSec ignores in `deny.toml`, among them `paste`, `chrono`, `fxhash`, `derivative`, `bincode`, `unsafe-libyaml` | analytics sent to OpenAI by default (opt-out `[analytics] enabled = false`) | pinned stable 1.99.1; git-patched crates |
| rig-core 0.47.2 | about 29 (+ optional) | none seen | `rustls` is the default feature; `native-tls` is an alternative feature; `reqwest` 0.13 with default features off | none seen at direct level | none seen (OpenTelemetry GenAI conventions are a module; export default not read) | no (MSRV 1.97.1) |
| oxigent (workspace manifest) | see Cargo.toml | none declared | `reqwest` default features off, `rustls` with `ring` | none declared; transitive check is the C001-T-003 gate | none by design (C001-CON-05) | no; `unsafe_code = forbid` |

— sources: https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/Cargo.toml (2026-12-04),
https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/Cargo.toml (2026-12-04),
https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/Cargo.toml (2026-12-04),
https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/Cargo.toml (2026-12-04),
https://raw.githubusercontent.com/openai/codex/main/codex-rs/Cargo.toml (2026-12-04),
https://raw.githubusercontent.com/openai/codex/main/codex-rs/deny.toml (2026-12-04),
https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-core/Cargo.toml (2026-12-04),
https://raw.githubusercontent.com/0xPlaygrounds/rig/main/Cargo.toml (2026-12-04),
file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/Cargo.toml (2026-12-04),
file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/.sdd/_constitution/constitution.md (2026-12-04)

- Hygiene table above — sources: https://rustsec.org/advisories/RUSTSEC-2026-0543.html (2026-12-04),
  https://rustsec.org/advisories/RUSTSEC-2024-0436.html (2026-12-04), and the manifests listed
  above (2026-12-04) — confidence: medium (manifests and `deny.toml` are primary, but they were
  summarised by a small model, transitive trees were not examined, and the codex-rs native-tls
  statement is an inference from reqwest's default features, which the manifest does not disable).
  The oxigent row reflects the manifest, not a verified tree.

### E. codex-rs: architecture and code read

- **Architecture.** A native in-process agent runtime: `codex-core` holds `ModelClient`, session,
  thread and turn handling, tools, exec policy, sandboxing, hooks, MCP, rollout, memory, plugins,
  and multi-agent control, around about 175 crates (protocol, app-server, tui, exec, sandbox crates
  per platform, `rmcp-client`, `skills`, `otel`, `analytics`, `statsig`). The model client targets
  OpenAI's Responses API. The documented built-in provider ids are `openai`, `ollama`, `lmstudio`,
  `amazon-bedrock`, `amazon-bedrock-runtime` and `gcp`, and custom providers are configured with
  `base_url`, `env_key` and `wire_api`; the pages read do not mention Anthropic. — sources:
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/lib.rs (2026-12-04),
  https://api.github.com/repos/openai/codex/contents/codex-rs (2026-12-04),
  https://learn.chatgpt.com/docs/config-file/config-advanced (2026-12-04),
  https://deepwiki.com/search/e8958962-6248-4cfc-9a6e-da2ec58b244d (2026-12-04) — confidence:
  medium (module list and configuration page are primary; "no Anthropic support" is the absence of a
  mention on one page and in the provider list)
- **Agent loop.** `run_turn` repeats sampling requests until the turn finishes, errors or is
  interrupted; tool calls go through a `ToolCallRuntime` with `parallel_tool_calls: true` in the
  prompt; a `CancellationToken` with child tokens for sampling and tools, plus a preempt token for
  steered input; retries by provider setting; hooks at input acceptance, session start, stop and
  after the agent; auto-compaction before the turn, mid-turn, after the turn and on a
  context-window-exceeded error (local inline, remote V2, or token-budget reset). — sources:
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/session/turn.rs (2026-12-04)
  — confidence: medium (first 100,000 of 167,875 characters of one file, summarised)
- **Permissions and sandbox.** Rules are `.rules` files in each configuration layer (Starlark-based
  parser `PolicyParser`), with `Allow`, `Prompt`, `Forbidden` outcomes; unmatched commands fall back
  to a danger heuristic combined with the approval policy (`Never`, `UnlessTrusted`, `OnRequest`,
  `Granular`) and the sandbox kind; shell wrappers (`bash -c`) are split and each part checked;
  approving a prompt can append an `allow` prefix rule to `default.rules`, with a banned list
  (`bash`, `python`, `sudo`, `rm`) to avoid over-broad suggestions. The Linux sandbox is bubblewrap
  (read-only root, writable roots bind-mounted, `.git` and `.codex` protected) plus seccomp
  (network and `io_uring` blocked), with legacy Landlock; macOS Seatbelt and a Windows sandbox crate
  exist (names only). — sources:
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/exec_policy.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/linux-sandbox/README.md (2026-12-04),
  https://api.github.com/repos/openai/codex/contents/codex-rs (2026-12-04) — confidence: medium
  (two files read; macOS and Windows sandbox known from crate names only)
- **Hooks, tools, sessions.** The hooks crate lists 14 events (PreModelRequest, PostModelRequest,
  PreToolUse, PermissionRequest, PostToolUse, PreCompact, PostCompact, SessionStart, SessionEnd,
  UserPromptSubmit, SubagentStart, SubagentStop, Stop, Interrupt), run through MCP calls or an
  environment executor. The tools crate defines tool specs, Responses API conversion, MCP, dynamic
  and discoverable tools (tool search) and a tool executor. Sessions are JSONL rollouts (with
  per-item ordinals for fork points and a background compression worker) indexed by a SQLite state
  database, with resume and fork. — sources:
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/hooks/src/lib.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/tools/src/lib.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/rollout/src/lib.rs (2026-12-04) —
  confidence: medium (crate root files summarised; module bodies not read)
- **Telemetry and quality gates.** Per the OpenAI documentation page, Codex "periodically sends
  anonymous usage and health data to OpenAI" by default and a `[analytics] enabled = false` setting
  turns it off; OpenTelemetry export is off by default. The workspace denies `unwrap_used` and
  `expect_used` in clippy (the same rule as oxigent's workspace), pins a stable toolchain, bans new
  direct `reqwest` and first-party `async-trait` dependencies in `deny.toml`, and treats git
  sources as denied unless pinned. — sources: https://learn.chatgpt.com/docs/config-file/config-advanced (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/Cargo.toml (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/deny.toml (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/otel_init.rs (2026-12-04) —
  confidence: high (documentation sentence and manifests agree; the default value itself is not
  visible in `otel_init.rs`, which says it is set in `codex_config`)

### F. rig: architecture and code read

- **Architecture.** `rig-core` holds portable contracts (messages, models, tools, providers, errors,
  `wire`, `redact`, `telemetry`, `structured_output`); `rig-agent` holds the agent loop as a
  serialisable state machine `AgentRun` that performs no I/O and returns `CallModel`, `CallTools` or
  `Done` to a driver; hooks implement `AgentHook` and run in registration order; the facade crate
  `rig` re-exports them. A run can be saved and resumed in another process, but only with the same
  Rig version. Dropping a prompt future cancels its dispatch. — sources:
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-agent/README.md (2026-12-04),
  https://api.github.com/repos/0xPlaygrounds/rig/contents/crates/rig-core/src (2026-12-04),
  https://deepwiki.com/search/35c65405-4345-427a-899d-22288adf4ac5 (2026-12-04) — confidence:
  medium (crate README and DeepWiki agree; loop code not read)
- **Anthropic provider.** About 190 KB of source (completion, streaming, wire, options, extension).
  Sends `anthropic-version: 2023-06-01`; two beta headers; models listed up to Fable 5.2, Opus 5.5,
  Sonnet 5.5 and Haiku 4.5; `cache_control` on tools, system and message blocks with at most four
  markers and 1-hour markers before 5-minute ones; adaptive thinking by default with signed
  thinking replay; strict tool schemas rewritten to closed objects; `max_tokens` required, taken from
  a model catalogue. The base URL and the authentication header (key versus bearer) were not
  visible in the file read; web search as a provider-hosted tool is offered through `provider_tool`
  at the agent level. — sources:
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-core/src/providers/anthropic/completion.rs (2026-12-04),
  https://api.github.com/repos/0xPlaygrounds/rig/contents/crates/rig-core/src/providers/anthropic (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-agent/README.md (2026-12-04)
  — confidence: medium (one provider file summarised; streaming and retry code not read)
- **Tools and the coding agent.** `rig-tools` provides `read` (line ranges and images), `write`
  (whole file, atomic, refused unless the file was read and is unchanged), `edit` (several
  replacements, all or nothing, returns a unified diff), `search` (regex with git-ignore rules),
  `list`, `shell` (`sh -c` in its own process group, timeouts, output limits) and `delete`; its
  README describes safeguards but no approval prompts; the harness has an approvals service and
  tool-call preview whose behaviour the source read does not explain; MCP is a plugin; no sandbox
  is mentioned. The `rig` launcher generates a Cargo project under `RIG_HOME` from enabled plugins,
  needs Rust 1.97.1 or newer, and runs on Linux and macOS (Windows is not listed). Compaction was
  reworked in 0.47.0 (about 20k tokens of recent messages kept, no undo). — sources:
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-tools/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-harness/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/CHANGELOG.md (2026-12-04) — confidence:
  medium (READMEs and changelog; tool source and approval code not read)
- **Errors and API discipline.** `ProviderError` (14 variants) and `EncodeError` are
  `#[non_exhaustive]`; `ErrorKind` has 15 variants and a stable snake_case `code()`; `thiserror` is
  used once and the other errors implement `Display` by hand; an `ErrorReport` is the serialisable
  wire form. Against this, the migration guide records near-constant breaking change, including
  silent behaviour changes and a run-persistence format that refuses runs from earlier versions. —
  sources: https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-core/src/error.rs (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/MIGRATING.md (2026-12-04) — confidence:
  medium (one error file and the migration guide, both summarised, the guide's first 100,000
  characters only)

### G. Ratings

Scale: 5 best, 1 worst. The basis tag says what the rating rests on. A rating based on [docs] or
[meta] alone is weaker than one based on [code]. The oxigent column is a self-assessment on
[spec] and manifests: it describes the designed and partly built system, not a released one
(`publish = false`, version `0.1.0-alpha.4.1`).

| Criterion | oxigent | tyrchen | bartolli | soddygo | PandelisZ | codex-rs | rig |
|---|---|---|---|---|---|---|---|
| 1. Fit with C001-DEC-003 (native, in-process, Anthropic) | 5 [spec] | 1 [code] | 1 [code] | 1 [code] | 1 [code] | 3 [code][docs] | 4 [code][docs] |
| 2. Release currency and maintenance | n/a (pre-release) | 2 [meta] | 1 [meta] | 1 [meta] | 3 [meta] | 5 [meta] | 5 [meta] |
| 3. Constitution hygiene (forbidden list) | 5 [spec] | 3 [code] | 4 [code] | 2 [code] | 3 [code] | 2 [code] | 4 [code][inf] |
| 4. Own-code capability against CAP-01 to CAP-12 | 4 [spec] | 1 [code] | 1 [code] | 2 [code][docs] | 2 [code][docs] | 4 [code][docs] | 3 [code][docs] |
| 5. Public API quality and forward compatibility | 4 [spec] | 2 [code] | 2 [code] | 2 [code] | 3 [code] | 3 [docs] | 3 [code][docs] |
| 6. Test approach | 4 [spec] | 4 [code][meta] | 2 [meta] | 3 [meta] | 5 [code][docs] | 4 [meta] | 4 [meta] |
| 7. Safety and permissions | 4 [spec] | 2 [code] | 2 [code] | 3 [code] | 3 [code] | 5 [code][docs] | 3 [docs] |
| 8. Platform portability (Linux, macOS, Windows) | 4 [spec] | 4 [code] | 2 [code] | 4 [docs] | 5 [code] | 5 [docs] | 3 [docs] |

Reasons, one line each:

1. The four ports cannot run without an installed Claude Code CLI and own no model client or loop
   (code read in all four); codex-rs is native but speaks the OpenAI Responses API and documents no
   Anthropic provider; rig is native with an Anthropic provider but is a general framework with a
   different message model.
2. tyrchen and soddygo: no release since February 2026 and no commits in three months; bartolli:
   last release December 2025; PandelisZ: current but bursty and single-maintainer; codex-rs: daily
   alphas and a stable tag two days old; rig: five releases in six weeks.
3. paste and chrono are RustSec-flagged and direct in three ports (tyrchen, soddygo, PandelisZ);
   soddygo's build script downloads unverified code; bartolli's OAuth targets claude.ai
   subscriptions; codex-rs ships default-on analytics, 20 or more advisory ignores and probably
   native-tls; rig's direct manifests are clean and rustls is the default, but no tree was checked.
4. Own-code capability counts what the project's code does without the CLI (section H): ports score
   1 or 2 because only the client API, interrupt and, for two of them, session handling are theirs.
5. No port uses `#[non_exhaustive]` or an unknown-type fallback on the message enums read (tyrchen,
   bartolli); PandelisZ parses leniently and drops unknown content blocks; rig marks provider errors
   `#[non_exhaustive]` and has stable error codes but breaks its API almost every release.
6. PandelisZ has parity audit, wire-parity, concurrency-regression and ignored real-CLI tests;
   tyrchen has a mock transport and 97 real fixtures; bartolli has three test files; codex-rs and
   rig have many test files by listing (contents unread).
7. codex-rs has an OS sandbox on three platforms and a rule engine with amendments; the ports hand
   all permission work to the CLI and tyrchen and bartolli fail to answer `can_use_tool` or hook
   requests; rig has read-before-write and process groups but no sandbox or verified prompts.
8. PandelisZ and codex-rs treat Windows explicitly; bartolli has no Windows discovery; the `rig`
   launcher is Linux and macOS only.

### H. Feature matrix against C001-CAP-01 to C001-CAP-12 and later items

Legend: **Y** implemented in the project's own code; **D** delegated to the Claude Code CLI (the
port passes flags or frames, the work happens in the CLI); **P** partial; **N** absent; **?** not
verified. The oxigent column is the scope of CHG-001 (C001-CAP list), not a statement of what is
finished. The codex-rs and rig columns compare capabilities, not API shape; neither follows the
TypeScript SDK's types.

| Capability | oxigent | tyrchen | bartolli | soddygo | PandelisZ | codex-rs | rig |
|---|---|---|---|---|---|---|---|
| C001-CAP-01 query, message stream, loop, Client, interrupt, typed errors | Y | P (API, interrupt; loop D) | P (same) | P | P | Y (own API) | Y |
| C001-CAP-02 Messages API client, retry, caching, usage and cost, auth | Y | D | D (plus OAuth) | D | D | P (Responses API, OpenAI) | Y (Anthropic provider; retry ?) |
| C001-CAP-03 tool framework, custom tools, concurrency | Y | P (in-process MCP tools) | P | P | P | Y | Y |
| C001-CAP-04 Read, Write, Edit, Glob, Grep | Y | D | D | D | D | P (apply_patch, shell, file search) | Y (no Glob; `search`, `list`) |
| C001-CAP-05 Bash tool | Y | D | D | D | D | Y | Y |
| C001-CAP-06 WebFetch, WebSearch | Y | D | D | D | D | P (`web_search`) | P (provider-hosted search) |
| C001-CAP-07 permissions: modes, rules, callback, path rules | Y | P (mode setter; callback not answered) | P (replies discarded) | P (callback answered) | P | Y | P (?) |
| C001-CAP-08 settings sources, precedence, trust | Y | D | D | D | D | Y (own layers) | Y (own settings.toml) |
| C001-CAP-09 sessions: persist, continue, resume, fork | Y | D | D | P (session store) | P (local sessions, fork, store) | Y | P (same-version resume) |
| C001-CAP-10 automatic compaction | Y | D | D | D | D | Y | Y |
| C001-CAP-11 system prompt, CLAUDE.md loading | Y | D | D | D | D | Y (AGENTS.md) | ? |
| C001-CAP-12 thin CLI app | Y | N | N (demo TUI in changelog) | N | N | Y | Y (Linux, macOS) |
| Later: hooks | later | P (6 events) | P (12; replies discarded) | P (10) | P (10 typed) | Y (14) | P (`AgentHook`) |
| Later: MCP client | later | D (+ in-process) | D (+ in-process, optional rmcp) | D (+ in-process) | D (+ in-process) | Y (`rmcp-client`) | Y (`rig-rmcp`) |
| Later: subagents | later | D | D | D | D | Y | P (forks, off by default) |
| Later: OS sandbox | later | N | N | N | N | Y | N |
| Later: structured output | later | D (flag) | D | D | D | ? | Y |
| Later: cloud providers | later | D | D | D | D | P (Bedrock, GCP) | Y |

— sources: the per-project findings in sections C, E and F; the oxigent column from
file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/.sdd/001-porting-anthropic-agents-sdk-from-ts-to/10-spec/10-context/scope.md (2026-12-04) and
https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/CHANGELOG.md (2026-12-04)

- Matrix summary. The four ports cover CAP-01 (client side only) and pass the rest to the CLI, so
  without an installed and authenticated Claude Code CLI they offer nothing for CAP-02 to CAP-11
  and CAP-12 is outside their scope. codex-rs covers every capability family with its own code but
  for OpenAI models; rig covers the core loop, provider, tools and a terminal agent, with gaps in
  Windows, permission prompts (unverified) and web fetch — sources:
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/internal/query_full.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/lib.rs (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/README.md (2026-12-04) — confidence: medium (cells marked D follow
  from the transport and control-protocol code read; cells for codex-rs and rig rest on crate
  roots, READMEs and listings, and those marked "?" were not found in what was read).

### I. Positioning

- **Ports (all four).** Target user: a Rust developer who already has Claude Code installed and
  authenticated and wants to drive it from Rust (automation, wrappers, desktop tools). Differentiator
  among them: tyrchen testing module and fixtures; bartolli security hardening and OAuth; soddygo
  session store and optional bundled CLI; PandelisZ parity discipline and robustness. Common limit:
  inherit the CLI's version drift, install and terms exposure; parity is claimed against the Python
  SDK or a CLI version, never the TypeScript SDK — sources:
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/README.md (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/README.md (2026-12-04),
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/CHANGELOG.md (2026-12-04) — confidence: medium (README claims checked against
  code in section C).
- **codex-rs.** Target user: a developer who wants OpenAI's terminal coding agent; an internal
  runtime rather than an SDK for Rust embedders (not on crates.io, version `0.0.0`, app-server
  protocol for clients). Strongest reference for sandboxing, rule-based approval, rollout storage
  and compaction at scale — sources: https://crates.io/api/v1/crates/codex-core (2026-12-04),
  https://api.github.com/repos/openai/codex/contents/codex-rs (2026-12-04) — confidence: medium (inference from crate layout and publication status).
- **rig.** Target user: a Rust developer building LLM applications with many providers and vector
  stores, and since 0.47 a terminal-agent user who wants a plugin-based coding agent. It is the only
  consumable crate in the set that has a native Anthropic provider with caching and thinking, so it
  is the nearest competitor to a native Rust path for Anthropic; its model is its own, not the
  TypeScript SDK's — sources: https://raw.githubusercontent.com/0xPlaygrounds/rig/main/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-core/src/providers/anthropic/completion.rs (2026-12-04) — confidence: medium (README and crate READMEs; loop and provider streaming code
  not read).
- **oxigent.** Target user (from the constitution and C001-DEC-003): a Rust developer who wants the
  TypeScript SDK's capability and message model natively, with no Node or CLI, on the Anthropic API,
  permissive licence, rustls, no telemetry, Windows first-class. No project read combines
  TypeScript-SDK parity, a native Anthropic runtime and these constraints — sources:
  file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/.sdd/001-porting-anthropic-agents-sdk-from-ts-to/00-ideation/decisions/DEC-003-native-runtime-architecture.md (2026-12-04),
  https://crates.io/api/v1/crates?q=claude+agent&per_page=12&sort=recent-downloads (2026-12-04) — confidence: medium
  (the combination claim is an absence-of-evidence result over the seven projects read and the
  first page of one crates.io search).

### J. What to copy and what to avoid

- **Copy (code read).** From PandelisZ: the upstream-sync discipline with a parity-audit script and
  a known-gaps file (fits DOD-G-07 parity notes); supervised task ownership with abort on close;
  a dedicated writer so reads keep draining; timeouts on every control exchange; compiling README
  examples as doctests; retrying spawn on ETXTBSY if oxigent ever spawns helper binaries. From
  tyrchen: a `testing` module with recorded raw fixtures and builders. From bartolli: an allowlist
  for environment variables that tool subprocesses may inherit (relevant to C001-CAP-05) — sources:
  https://raw.githubusercontent.com/PandelisZ/claude-agent-sdk-rust/main/src/internal/runtime.rs (2026-12-04),
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/Cargo.toml (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/transport/subprocess.rs (2026-12-04)
  — confidence: medium (practices read in code; applicability to a native runtime is inference).
- **Copy (code and documentation read).** From codex-rs: rule files with allow, prompt and forbidden
  outcomes plus a prefix-rule amendment on approval and a banned list of over-broad prefixes
  (C001-CAP-07); per-item ordinals in the transcript so a fork point is exact (C001-CAP-09);
  child cancellation tokens per sampling request and per tool group (C001-CAP-01); compaction
  triggered before, during and after a turn and on a context-exceeded error (C001-CAP-10);
  `deny.toml` that bans direct `reqwest` outside one wrapper and forbids unpinned git sources
  (a model for C001-T-003); bubblewrap plus seccomp as the design for the later OS sandbox (RC-28).
  From rig: an agent loop written as an I/O-free state machine that a driver feeds (testable with
  recorded responses, resumable); hook composition rules stated per event; Anthropic request rules
  (at most four cache markers, 1-hour before 5-minute, strict schema rewriting); stable
  snake_case error codes; `#[non_exhaustive]` on provider errors; read-before-write, atomic write
  and all-or-nothing multi-edit semantics (C001-CAP-04); a record-and-replay crate (`rig-cassette`)
  for provider tests — sources: https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/exec_policy.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/rollout/src/lib.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/src/session/turn.rs (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/deny.toml (2026-12-04),
  https://raw.githubusercontent.com/openai/codex/main/codex-rs/linux-sandbox/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-agent/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-tools/README.md (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/crates/rig-core/src/providers/anthropic/completion.rs (2026-12-04)
  — confidence: medium (each practice read in a summary of one file or README; not
  every one checked against oxigent's current design).
- **Avoid (code read).** Unanswered control requests and discarded hook or permission replies
  (tyrchen, bartolli); a cumulative stdout cap that kills long sessions (tyrchen); `close()` that
  can hang (tyrchen); enums without an unknown fallback or `#[non_exhaustive]` (tyrchen, bartolli,
  soddygo); `anyhow` inside a public error (tyrchen, soddygo); `paste` and `chrono` as direct
  dependencies; a build script that downloads and executes an installer (soddygo); OAuth against
  claude.ai with another product's client id (bartolli); parity claims with no reference version
  (tyrchen, bartolli). From codex-rs: default-on analytics, a very large crate graph, git-patched
  dependencies. From rig: near-continuous breaking change in a library meant to be embedded, and a
  persistence format tied to one version — sources:
  https://raw.githubusercontent.com/tyrchen/claude-agent-sdk-rs/master/src/internal/query_full.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/client.rs (2026-12-04),
  https://raw.githubusercontent.com/soddygo/claude-code-agent-sdk/master/build.rs (2026-12-04),
  https://raw.githubusercontent.com/bartolli/anthropic-agent-sdk/main/src/auth/oauth.rs (2026-12-04),
  https://learn.chatgpt.com/docs/config-file/config-advanced (2026-12-04),
  https://raw.githubusercontent.com/0xPlaygrounds/rig/main/MIGRATING.md (2026-12-04) — confidence: medium (each item read in code; the tyrchen
  `can_use_tool` and the bartolli discarded replies are negative findings from small-model
  summaries).

## Confidence

Overall: high for releases, licences, dates, star and contributor counts (registry and GitHub API);
medium for architecture and feature claims about the four ports (source files fetched but only
summarised by a small model, negative findings such as an unhandled `can_use_tool` cannot be fully
excluded); medium to low for codex-rs and rig internals (about a dozen files each out of very large
workspaces; test contents and approval code unread); low for the codex-rs native-tls statement and
for rig's transitive hygiene (inference, no `cargo tree` run).

What would raise it: (1) `cargo tree -i openssl-sys native-tls paste chrono` and `cargo deny check`
on the shortlisted crates, in a scratch directory (not run here); (2) reading `anthropic/streaming.rs`,
the retry layer and the approvals plugin of rig, and the Anthropic wire handling (if any) of codex-rs;
(3) a differential check of one port (PandelisZ) against CLI 2.1.332 with the golden-transcript spike
that C001-R-002 proposed; (4) human reading of the three negative findings (tyrchen `can_use_tool`,
bartolli discarded replies, tyrchen cumulative buffer).

## Implications

- **C001-DEC-003 is reinforced by the evidence, not weakened.** The four CLI ports own none of
  CAP-02 to CAP-11 and share the CLI's version drift and terms exposure; two have correctness
  defects in the control path (tyrchen, bartolli) and one has a download-and-execute build script
  (soddygo). A native runtime is the only route to C001-CON-01 and to the constitution's network
  rule. No change to the architecture decision is indicated.
- **rig is the competitor to track, not to adopt.** It is native, MIT, rustls by default and has an
  Anthropic provider with caching and thinking. It does not match the TypeScript SDK's message model
  or permission semantics, it is pre-1.0 with heavy churn (95 breaking pull requests in 0.47), and
  its terminal agent excludes Windows. Using it as a dependency would conflict with C001-CON-03
  (parity) and Principle 3 (small, stable API). Its design ideas (section J) can be used without it.
- **codex-rs is the reference for the later hard parts** (OS sandbox, rule engine with amendments,
  transcript ordinals, compaction triggers) and cannot be a dependency (not published, default-on
  analytics, RustSec ignores, probable native-tls). Its OpenAI-only wire protocol means it is not a
  direct competitor for Anthropic users, but it sets the user expectation for a Rust coding agent.
- **Hygiene input for C001-T-003 and the CI gates (NFR-D-04, NFR-D-05, DOD-G-04).** `chrono` became
  RustSec-unmaintained on 2026-11-17, `paste` since 2025; neither is a direct dependency in the
  oxigent workspace manifest, but both can arrive transitively (the lock file was not checked in this
  note). The check belongs in the existing `cargo deny` and `cargo audit` jobs.
- **Differentiators to state in the parity notes (DOD-G-07) and any later README:** TypeScript-SDK
  parity against a named version (0.3.332), no CLI or Node requirement, API-key authentication
  only (C001-CON-06), no telemetry (C001-CON-05), Windows as a first-class target (NFR-D-07). The
  ports and rig each miss at least two of these; codex-rs misses three.
- **Risks the analysis surfaces.** (1) The scope of CHG-001 is wide (12 capabilities) while rig and
  codex-rs already ship terminal agents with sandboxes and plugin systems: the later items
  (sandbox, MCP client, hooks, subagents) are where oxigent is behind both. (2) Anthropic features
  that rig tracks closely (a `thinking-binding-controls` beta header, adaptive thinking, 1-hour cache
  markers) show the Messages API surface moves between releases; C001-CAP-02 needs a model-table and
  header policy that survives that (relates to the existing beta-with-fallback rule). (3) A
  maintenance bus-factor of one is common to the ports and to rig's core (872 commits by one author).
- **No question for P-01 is raised by the findings.** Scope, architecture, authentication and
  telemetry are already decided (C001-DEC-003, C001-CON-05, C001-CON-06).

## Conflicting evidence

- **tyrchen `can_use_tool`.** The README claims parity with the Python SDK, whose `can_use_tool` is
  the central permission callback; the control-protocol file read has no handler for it while the
  options struct exposes the callback. Weighed: the code read over the README claim; kept as medium
  confidence because it is a negative finding. soddygo, derived from the same code base, does handle
  it, which shows the gap was closed downstream and not upstream.
- **bartolli hooks.** The README tables claim support for 12 hook events; the client code read
  discards hook and permission replies. Weighed: code over README; the control module's own
  protocol and the client's inline frames disagree, so either could be dead code (the `control`
  module's wire format is not the CLI's, as the client's comment states).
- **Downloads versus use.** bartolli has 88,497 downloads with 10 stars and no commit since April;
  C001-R-002 already noted that downloads are a weak signal. Not resolved.
- **DeepWiki versus code.** DeepWiki for `openai/codex` and rig said repeatedly that the snippets it
  held were not enough; it contradicted nothing, but added nothing the source files did not show.
  Its statement that rig's repository "does have a coding-agent product" was confirmed by the README
  and the crate listing.
- **rig-core MSRV.** crates.io reports `rust_version` 1.97.1 for 0.47.2, the workspace manifest says
  1.97.1, the `rig` README says "Rust 1.97.1 or newer"; no conflict. The oxigent workspace pins 1.98
  (file:///C:/Sandbox/ClaudeCode/rust-agents-sdk/Cargo.toml), codex-rs pins 1.99.1: all current
  stable-minus-few, so MSRV does not separate the projects.

## Follow-up questions

- Does the oxigent lock file contain `chrono`, `paste`, `native-tls` or `openssl-sys` transitively?
  (`cargo tree` / `cargo deny` in CI; not run here.)
- What does rig's approvals plugin do (prompts, rules, persistence), and does rig fetch web pages
  (a WebFetch equivalent)? It decides whether rig matches C001-CAP-06 and C001-CAP-07.
- Does codex-rs's `wire_api` allow an Anthropic-compatible endpoint through a custom provider, or is
  it Responses and chat only? (`docs/config.md` in the repository was not read.)
- Does rig's `rig-cassette` record and replay HTTP at the provider boundary, and is its format a
  candidate for oxigent's mock Messages API fixtures?
- Is the `thinking-binding-controls-2026-08-01` beta header documented by Anthropic, and does the
  C001-CAP-02 request builder need it? (Anthropic documentation not read in this note.)
- Which of the later items (hooks, MCP client, subagents, sandbox) should come first if the
  differentiation against rig and codex-rs matters? This is a prioritisation question for the plan
  of a later change, not for this research.
