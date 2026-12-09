---
id: "C001-IF-001"
artifact: spec/interface
change: "CHG-001"
phase: 10-spec
status: draft
kind: conventions
---
# C001-IF-001 — `oxigent` facade public Rust API (signature sheet)

## §1 Form and rules
- **Form.** A Rust signature sheet, as in C001-IF-002 §1: each fenced `rust` block holds
  syntactically valid Rust items with `unimplemented!()` bodies, parseable by `syn` in CI and
  mapped one to one to rustdoc. Rust has no IDL; OpenAPI or JSON Schema cannot express traits,
  closures, async functions or ownership, and a hand-written Markdown table would not parse. The
  serialisable values are additionally specified in JSON Schema (C001-IF-003, C001-IF-007).
- **Semver.** The facade carries the semver promise (C001-CON-02, C001-CON-12). Public enums and
  read-only structs are `#[non_exhaustive]` (C001-REQ-0122).
- **Re-exports.** The facade re-exports every public item of `oxigent-protocol` (C001-IF-002) at
  its root (`oxigent::Message`, `oxigent::PermissionMode`, …). Nothing from `oxigent-model`,
  `oxigent-core` or `oxigent-tools` is visible except through the items below.
- **Third-party types in the API:** `futures_core::Stream`, `serde_json::Value`, `std` types
  (C001-CON-12). Futures returned by the SDK and accepted from the application are `Send`.
- **Runtime.** The SDK runs on the caller's tokio runtime (C001-CON-15). Work starts on the first
  poll of a `Query` or in `Client::connect`.

## §2 Entry points
```rust
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::task::{Context, Poll};

/// One-shot query: one session, one turn (C001-REQ-0101, C001-REQ-0103).
pub fn query(prompt: impl Into<UserInput>, options: Options) -> Query { unimplemented!() }

/// Message stream of a one-shot query. Start failures (C001-IF-001 §3) are its first and only
/// item.
#[must_use = "a Query does nothing unless polled"]
pub struct Query { inner: Private }

impl futures_core::Stream for Query {
    type Item = Result<Message, Error>;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> { unimplemented!() }
}

impl Query {
    /// Cancel (C001-REQ-0140): the stream ends with `Err(Error::Cancelled)`.
    pub fn cancel(&self) { unimplemented!() }
    pub fn cancel_handle(&self) -> CancelHandle { unimplemented!() }
    /// Known once the init message was produced.
    pub fn session_id(&self) -> Option<SessionId> { unimplemented!() }
}

/// Cancels from any task or thread.
#[derive(Clone, Debug)]
pub struct CancelHandle { inner: Private }

impl CancelHandle {
    pub fn cancel(&self) { unimplemented!() }
    pub fn is_cancelled(&self) -> bool { unimplemented!() }
}

/// Multi-turn session handle (C001-REQ-0111). Cloning shares the session; dropping every
/// clone, or the `MessageStream`, stops the session's work (C001-REQ-0141).
#[derive(Clone)]
pub struct Client { inner: Private }

impl Client {
    /// Opens the session; the init message is the stream's first item (C001-REQ-0119).
    pub async fn connect(options: Options) -> Result<(Client, MessageStream), Error> { unimplemented!() }
    /// Starts a turn when idle, or joins the running turn after its current tool calls
    /// (C001-REQ-0111, C001-REQ-0112). Returns the message ID listed in the result (C001-REQ-0114).
    /// Image data that is empty or not valid base64 gives `Error::InvalidInput`; the message is
    /// not added to the session and the session stays as it was (C001-REQ-0153).
    pub async fn send(&self, input: impl Into<UserInput>) -> Result<MessageId, Error> { unimplemented!() }
    /// C001-REQ-0137, C001-REQ-0139. Completes when the interrupted turn has ended.
    pub async fn interrupt(&self) -> Result<(), Error> { unimplemented!() }
    /// C001-REQ-0710, C001-REQ-0711, C001-REQ-0713. Returns the mode now in effect.
    pub async fn set_permission_mode(&self, mode: PermissionMode) -> Result<PermissionMode, Error> { unimplemented!() }
    /// C001-REQ-0142. Completes when the stream has produced its last message. On a session
    /// that is already closing, closed or cancelled it returns `Ok(())` once the stream has
    /// ended, with no further message (C001-REQ-0154).
    pub async fn close(&self) -> Result<(), Error> { unimplemented!() }
    /// C001-REQ-0140.
    pub fn cancel(&self) { unimplemented!() }
    pub fn session_id(&self) -> SessionId { unimplemented!() }
}

/// The single consumer of a `Client` session's messages (C001-REQ-0101).
#[must_use = "messages are delivered only through this stream"]
pub struct MessageStream { inner: Private }

impl futures_core::Stream for MessageStream {
    type Item = Result<Message, Error>;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> { unimplemented!() }
}

/// A user message: text and base64 images (C001-REQ-0115). Image data is checked when the
/// message is given to `query()` or `Client::send`, not here: it must be non-empty, standard
/// base64 alphabet with `=` padding and no white space (RFC 4648 §4), else
/// `Error::InvalidInput` (C001-REQ-0153).
#[derive(Clone, Debug)]
pub struct UserInput { inner: Private }

impl UserInput {
    pub fn text(text: impl Into<String>) -> Self { unimplemented!() }
    pub fn with_text(self, text: impl Into<String>) -> Self { unimplemented!() }
    pub fn with_image(self, media_type: ImageMediaType, base64_data: impl Into<String>) -> Self { unimplemented!() }
    /// Assigned at creation; listed in `ResultMessage::user_message_uuids`.
    pub fn id(&self) -> MessageId { unimplemented!() }
}
impl From<&str> for UserInput { fn from(s: &str) -> Self { unimplemented!() } }
impl From<String> for UserInput { fn from(s: String) -> Self { unimplemented!() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImageMediaType { Png, Jpeg, Gif, Webp }
```

## §3 Options and builder
```rust
/// Validated options. `Debug` redacts secrets and `env` values and shows `base_url` with its
/// user info as `***@` (errors.md "URLs in texts"; C001-INV-13).
#[derive(Clone)]
pub struct Options { inner: Private }

impl Options {
    pub fn builder() -> OptionsBuilder { unimplemented!() }
}
impl std::fmt::Debug for Options {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}

#[derive(Default)]
pub struct OptionsBuilder { inner: Private }

impl OptionsBuilder {
    // Core options (C001-REQ-0150)
    pub fn cwd(self, dir: impl Into<PathBuf>) -> Self { unimplemented!() }
    pub fn add_dir(self, dir: impl Into<PathBuf>) -> Self { unimplemented!() }
    pub fn additional_directories<I, P>(self, dirs: I) -> Self where I: IntoIterator<Item = P>, P: Into<PathBuf> { unimplemented!() }
    pub fn max_turns(self, limit: u32) -> Self { unimplemented!() }
    pub fn max_budget_usd(self, budget: f64) -> Self { unimplemented!() }
    pub fn include_partial_messages(self, on: bool) -> Self { unimplemented!() }

    // Model (§4)
    pub fn model(self, model: impl Into<String>) -> Self { unimplemented!() }
    pub fn fallback_models<I, S>(self, models: I) -> Self where I: IntoIterator<Item = S>, S: Into<String> { unimplemented!() }
    pub fn thinking(self, thinking: Thinking) -> Self { unimplemented!() }
    pub fn effort(self, effort: Effort) -> Self { unimplemented!() }
    pub fn retry_policy(self, policy: RetryPolicy) -> Self { unimplemented!() }

    // Credentials (§5)
    pub fn api_key(self, key: impl Into<Secret>) -> Self { unimplemented!() }
    pub fn bearer_token(self, token: impl Into<Secret>) -> Self { unimplemented!() }
    pub fn key_helper(self, command: impl Into<String>) -> Self { unimplemented!() }
    pub fn base_url(self, url: impl Into<String>) -> Self { unimplemented!() }

    // System prompt (§6)
    pub fn system_prompt(self, prompt: SystemPrompt) -> Self { unimplemented!() }

    // Tools (§7)
    pub fn tools<I, S>(self, builtin_names: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str> { unimplemented!() }
    pub fn custom_tool(self, tool: impl Tool) -> Self { unimplemented!() }
    pub fn web_fetch_via_proxy(self, opt_in: bool) -> Self { unimplemented!() }

    // Permissions (§8)
    pub fn permission_mode(self, mode: PermissionMode) -> Self { unimplemented!() }
    pub fn allow_bypass_permissions(self, opt_in: bool) -> Self { unimplemented!() }
    pub fn allowed_tools<I, S>(self, rules: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str> { unimplemented!() }
    pub fn disallowed_tools<I, S>(self, rules: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str> { unimplemented!() }
    pub fn can_use_tool(self, handler: impl PermissionHandler) -> Self { unimplemented!() }

    // Settings and trust (§9)
    pub fn setting_sources<I>(self, sources: I) -> Self where I: IntoIterator<Item = SettingSource> { unimplemented!() }
    pub fn settings(self, settings: Settings) -> Self { unimplemented!() }
    pub fn settings_json(self, json: impl Into<String>) -> Self { unimplemented!() }
    pub fn storage_dir(self, dir: impl Into<PathBuf>) -> Self { unimplemented!() }
    pub fn trust_decision(self, trusted: bool) -> Self { unimplemented!() }
    pub fn trust_handler(self, handler: impl TrustHandler) -> Self { unimplemented!() }

    // Sessions (§10)
    pub fn continue_session(self, on: bool) -> Self { unimplemented!() }
    pub fn require_existing_session(self, on: bool) -> Self { unimplemented!() }
    pub fn resume(self, session_id: impl Into<String>) -> Self { unimplemented!() }
    pub fn fork_session(self, on: bool) -> Self { unimplemented!() }
    pub fn persist_session(self, on: bool) -> Self { unimplemented!() }

    // Environment of tool subprocesses (§11)
    pub fn env(self, name: impl Into<String>, value: impl Into<String>) -> Self { unimplemented!() }
    pub fn env_unset(self, name: impl Into<String>) -> Self { unimplemented!() }
    pub fn empty_base_env(self, on: bool) -> Self { unimplemented!() }
    pub fn git_bash_path(self, path: impl Into<PathBuf>) -> Self { unimplemented!() }

    // Compaction (C001-REQ-1016)
    pub fn compaction_threshold(self, tokens: u64) -> Self { unimplemented!() }

    // Diagnostics (§12)
    pub fn diagnostics(self, sink: impl DiagnosticSink) -> Self { unimplemented!() }
    pub fn diagnostics_level(self, level: DiagnosticLevel) -> Self { unimplemented!() }

    /// Validates every option; captures the current directory when `cwd` is unset (C001-REQ-0148).
    pub fn build(self) -> Result<Options, Error> { unimplemented!() }
    /// `build()` followed by `Client::connect`.
    pub async fn connect(self) -> Result<(Client, MessageStream), Error> { unimplemented!() }
}
```

`build()` checks, each failing with `Error::Config` (codes in [errors.md](errors.md) §1):

| Check | Code | Requirement |
|---|---|---|
| `max_turns(0)` | ERR-CFG-001 | C001-REQ-0135 |
| budget not finite or ≤ 0 | ERR-CFG-002 | C001-REQ-0135 |
| budget set and no price for the model or a fallback model | ERR-CFG-003 | C001-REQ-0136 |
| `cwd` or an added directory missing or not a directory; relative added directories resolved against `cwd` first | ERR-CFG-004 | C001-REQ-0147, C001-REQ-0149 |
| `cwd` unset and the process's current directory cannot be read (`std::env::current_dir` fails, for example after the directory was removed on Linux): `option` `"cwd"`, `DirectoryNotFound` with `path` `.`, so the message is `cwd: . does not exist or is not a directory`; a current directory that can be read but names no directory gives the row above with the path read | ERR-CFG-004 | C001-REQ-0147, C001-REQ-0148 |
| fallback equals the model or another fallback after alias resolution | ERR-CFG-005 | C001-REQ-0213 |
| custom tool name not matching `^[a-zA-Z0-9_-]{1,64}$`, duplicate, or a built-in name | ERR-CFG-006 to ERR-CFG-008 | C001-REQ-0302 |
| custom tool input schema invalid (C001-IF-012 §2) | ERR-CFG-009 | C001-REQ-0303 |
| tool selection names an unknown tool | ERR-CFG-010 | C001-REQ-0314 |
| an allowed, disallowed or programmatic-settings rule does not parse | ERR-CFG-011 | C001-REQ-0725 |
| `settings_json` does not parse, or a key has the wrong type | ERR-CFG-012 | C001-REQ-0821 |
| `continue_session(true)` together with `resume` | ERR-CFG-013 | C001-REQ-0910 |
| `fork_session(true)` without `continue_session` or `resume` | ERR-CFG-014 | C001-REQ-0923 |
| `compaction_threshold` below 100 000 | ERR-CFG-015 | C001-REQ-1017 |
| `base_url` set to a non-empty value that is not an absolute `http` or `https` URL (an empty value counts as not set) | ERR-CFG-016 | C001-REQ-0236, C001-REQ-0204 |
| permission mode `Other(_)` | ERR-CFG-017 | C001-REQ-0701 |
| retry policy whose maximum backoff is shorter than its initial backoff, or whose header timeout is 0 (`max_retries` 0 is valid and turns retries off) | ERR-CFG-018 | C001-REQ-0235, C001-REQ-0223 |
| `Thinking::Enabled` with `budget_tokens` below 1024, whatever the model | ERR-CFG-019 | C001-REQ-0238 |
| `env` or `env_unset` name empty or containing `=` or NUL, or an `env` value containing NUL; the error names the variable, never the value | ERR-CFG-020 | C001-REQ-0526 |
| `bypassPermissions` requested by the option or programmatic settings without the opt-in | ERR-PERM-001 (`Error::BypassNotAllowed`) | C001-REQ-0707 |

Checks that need the input, the environment, files or the session store run when the session
starts (for `Client::send`, when the message is sent) and surface as `Err` from `Client::connect`
or `Client::send`, or as the first and only item of a `Query`, before any model request:

| Check | Error, code | Requirement |
|---|---|---|
| image data of the prompt or sent message empty or not valid base64 (§2 `UserInput`) | `Error::InvalidInput`, ERR-INP-001 | C001-REQ-0153 |
| no `base_url` option and `ANTHROPIC_BASE_URL` (host environment merged with the applied `env` key) non-empty and not an absolute `http` or `https` URL; no fallback to the default URL | `Error::Config` with `option` `"ANTHROPIC_BASE_URL"`, ERR-CFG-016 | C001-REQ-0237 |
| a non-empty `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` or `http_proxy` value of the merged environment not an absolute `http` or `https` URL with a host, whatever the base URL's scheme and the WebFetch opt-in (C001-IF-014 §2 "Proxy value check") | `Error::Config` with `option` the first rejected variable's name as set, `UnsupportedProxyValue`, ERR-CFG-021; the value is never shown | C001-REQ-0239 |
| no credential source set to a non-empty value | `Error::MissingCredential`, ERR-AUTH-001 | C001-REQ-0206 |
| resume ID unknown; continue with `require_existing_session(true)` and no session of the primary working directory | `Error::SessionNotFound`, ERR-SES-001 | C001-REQ-0918, C001-REQ-0928 |
| working directory recorded in the transcript of the session to resume or continue no longer exists or is not a directory (§10) | `Error::Config` with `option` `"resume"` or `"continue_session"`, `DirectoryNotFound`, ERR-CFG-004 | C001-REQ-0929, C001-REQ-0147 |
| session held by another query or process | `Error::SessionInUse`, ERR-SES-002 | C001-REQ-0919 |
| transcript of the session to resume, continue or fork cannot be read, or holds an invalid line other than a cut last line or a record of an unknown kind (C001-IF-009) | `Error::TranscriptUnreadable`, ERR-SES-004 | C001-REQ-0911, C001-NFR-009 |
| persisted session, new, resumed, continued or forked, with no `storage_dir` option and no home directory, checked before the session lookup, so a resume or a continue gets this error and not `Error::SessionNotFound` (C001-IF-010 §1); resumed session, or continued session that found its transcript, neither forked, persistence on or off, whose session lock file cannot be opened, created when missing, or locked, for a reason other than a lock held elsewhere, or whose interrupted-call result cannot be appended to its transcript (C001-IF-010 §1, §5; Q-resumestorage-01); a new session's files are created at the first turn's setup, not here (C001-IF-010 §1) | `Error::Storage`, ERR-STO-001 | C001-REQ-0808, C001-REQ-0901, C001-REQ-0917, C001-REQ-0919 |
| `bypassPermissions` with effective user ID 0 | `Error::BypassNotAllowed`, ERR-PERM-002 | C001-REQ-0708 |

## §4 Model, thinking, effort and retry
```rust
/// C001-REQ-0216. Unset: adaptive where the model table offers it (C001-REQ-0217).
/// `Enabled` needs `budget_tokens` ≥ 1024, else ERR-CFG-019 (C001-REQ-0238).
/// The thinking display setting is not carried in CHG-001.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Thinking { Adaptive, Enabled { budget_tokens: u32 }, Disabled }

/// C001-REQ-0218.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Effort { Low, Medium, High, XHigh, Max }

/// C001-REQ-0223. `Default` holds the Q-retry-01 values. `build()` rejects
/// `max_backoff < initial_backoff` and a zero `header_timeout` (ERR-CFG-018, C001-REQ-0235).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_backoff: std::time::Duration,
    pub max_backoff: std::time::Duration,
    pub header_timeout: std::time::Duration,
}

impl Default for RetryPolicy {
    /// 10 retries; backoff 1 s doubling to at most 32 s; header timeout 60 s.
    fn default() -> Self { unimplemented!() }
}
impl RetryPolicy {
    pub fn with_max_retries(self, n: u32) -> Self { unimplemented!() }
    pub fn with_backoff(self, initial: std::time::Duration, max: std::time::Duration) -> Self { unimplemented!() }
    pub fn with_header_timeout(self, timeout: std::time::Duration) -> Self { unimplemented!() }
}
```
Backoff before retry *n* (1-based): `min(max_backoff, initial_backoff × 2^(n−1) × (1 + j))`, with
`j` drawn uniformly from [0, 0.25] for each retry. The jitter adds up to 25 % to the doubled delay
and stays within the cap: the computed backoff is never above `max_backoff` (default 32 s,
C001-REQ-0223). When the response's `retry-after` header holds a number of seconds or an HTTP date,
the delay is at least `min(retry-after, 60 s)`, which can exceed `max_backoff`; a value in another
form is ignored, and a value above 60 s counts as 60 s (C001-REQ-0221, Q-retryafter-01). The delay
reported in the API retry message is the delay actually waited (C001-REQ-0222).

## §5 Credentials
```rust
/// Secret string: `Debug` and `Display` print "[redacted]" (C001-NFR-003).
#[derive(Clone)]
pub struct Secret { inner: Private }

impl From<String> for Secret { fn from(s: String) -> Self { unimplemented!() } }
impl From<&str> for Secret { fn from(s: &str) -> Self { unimplemented!() } }
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}
impl std::fmt::Display for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}
```
Precedence and headers: C001-REQ-0203; C001-IF-014 §2. A credential source, the `base_url` option
or `ANTHROPIC_BASE_URL` set to the empty string counts as not set (C001-REQ-0203, C001-REQ-0204).
`base_url` takes precedence over `ANTHROPIC_BASE_URL` (C001-REQ-0204); an invalid value fails per §3
(C001-REQ-0236, C001-REQ-0237). Environment variables are read from the host process merged with
the applied `env` settings key (C001-REQ-0815), never written (C001-REQ-0816).

## §6 System prompt
```rust
/// Unset: the base prompt (C001-REQ-1104).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SystemPrompt {
    /// Sent unchanged (C001-REQ-1101).
    Custom(String),
    /// Preset prompt, optional appended text, environment block last (C001-REQ-1102, C001-REQ-1103).
    Preset { append: Option<String> },
}

impl SystemPrompt {
    pub fn preset() -> Self { unimplemented!() }
    pub fn preset_with_append(text: impl Into<String>) -> Self { unimplemented!() }
}
```

## §7 Tools
```rust
pub type BoxFuture<'a, T> = Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// Custom tool (C001-REQ-0301). Name rule and schema dialect: C001-IF-012 §2.
pub trait Tool: Send + Sync + 'static {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> &serde_json::Value;
    /// Scheduled concurrently with neighbouring read-only calls (C001-REQ-0320).
    fn read_only(&self) -> bool { false }
    /// Runs on its own tokio task; a panic becomes an error result (C001-REQ-0308).
    fn call(&self, input: serde_json::Value, ctx: ToolContext) -> BoxFuture<'_, Result<ToolOutput, ToolError>>;
}

/// Closure-based custom tool; relies only on stable `Fn -> impl Future + Send` (C001-AS-03).
pub fn tool<F, Fut>(name: impl Into<String>, description: impl Into<String>, input_schema: serde_json::Value, handler: F) -> FnTool
where
    F: Fn(serde_json::Value, ToolContext) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<ToolOutput, ToolError>> + Send + 'static,
{ unimplemented!() }

pub struct FnTool { inner: Private }

impl FnTool {
    pub fn read_only(self, read_only: bool) -> Self { unimplemented!() }
}
impl Tool for FnTool {
    fn name(&self) -> &str { unimplemented!() }
    fn description(&self) -> &str { unimplemented!() }
    fn input_schema(&self) -> &serde_json::Value { unimplemented!() }
    fn read_only(&self) -> bool { unimplemented!() }
    fn call(&self, input: serde_json::Value, ctx: ToolContext) -> BoxFuture<'_, Result<ToolOutput, ToolError>> { unimplemented!() }
}

/// Handler result (C001-REQ-0306).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ToolOutput { pub content: Vec<ToolContent>, pub is_error: bool }

impl ToolOutput {
    pub fn text(text: impl Into<String>) -> Self { unimplemented!() }
    pub fn error(text: impl Into<String>) -> Self { unimplemented!() }
    pub fn with_text(self, text: impl Into<String>) -> Self { unimplemented!() }
    pub fn with_image(self, media_type: impl Into<String>, base64_data: impl Into<String>) -> Self { unimplemented!() }
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ToolContent { Text(String), Image { media_type: String, base64_data: String } }

/// Handler error; its `Display` text becomes the error result (C001-REQ-0307).
/// Does not implement `std::error::Error`, so that any error converts with `?`.
#[derive(Debug)]
pub struct ToolError { inner: Private }

impl ToolError {
    pub fn new(message: impl Into<String>) -> Self { unimplemented!() }
}
impl<E: std::error::Error + Send + Sync + 'static> From<E> for ToolError {
    fn from(e: E) -> Self { unimplemented!() }
}
impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}

/// Per-call context; carries the cancellation signal (C001-REQ-0311).
#[derive(Clone)]
pub struct ToolContext { inner: Private }

impl ToolContext {
    pub fn tool_use_id(&self) -> &str { unimplemented!() }
    pub fn session_id(&self) -> SessionId { unimplemented!() }
    pub fn cwd(&self) -> &Path { unimplemented!() }
    pub fn is_cancelled(&self) -> bool { unimplemented!() }
    /// Completes when the call is interrupted, cancelled or its session dropped.
    pub fn cancelled(&self) -> impl std::future::Future<Output = ()> + Send + '_ { async { unimplemented!() } }
}

/// The built-in tools (C001-REQ-0317).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BuiltinTool { Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch }

impl BuiltinTool {
    pub const ALL: [BuiltinTool; 8] = [
        BuiltinTool::Read, BuiltinTool::Write, BuiltinTool::Edit, BuiltinTool::Glob,
        BuiltinTool::Grep, BuiltinTool::Bash, BuiltinTool::WebFetch, BuiltinTool::WebSearch,
    ];
    pub fn name(self) -> &'static str { unimplemented!() }
}
```
Cancellation of a handler: the runtime completes `ToolContext::cancelled()`, then drops the
handler's future; the call's result is an error result with kind `Interrupted`.

**WebFetch proxy opt-in** (C001-REQ-0629; Q-proxy-01, answered by P-01 in Round 8).
`web_fetch_via_proxy(true)` lets WebFetch page requests use the proxy variables `HTTPS_PROXY`,
`HTTP_PROXY` and `NO_PROXY`; such requests are protected by the literal-host checks only, a weaker
check than the default (C001-IF-012 §10). Unset or `false` (the default): page requests ignore the
proxy variables and connect directly to the resolved addresses that passed the check
(C001-REQ-0628, C001-REQ-0612). Only this option
sets the opt-in: no settings key and no environment variable read by the SDK does, so no settings
file can weaken the check. The CLI app sets it from its own environment variable
`OXIGENT_WEBFETCH_PROXY` (C001-REQ-1247; C001-IF-004). Model requests,
the secondary requests of the web tools included, always honour the proxy variables
(C001-IF-014 §2).

## §8 Permissions
```rust
/// Permission callback (C001-REQ-0748). Called only at the ask outcome, never in `dontAsk`.
pub trait PermissionHandler: Send + Sync + 'static {
    fn decide(&self, request: PermissionRequest) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>>;
}

impl<F, Fut> PermissionHandler for F
where
    F: Fn(PermissionRequest) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<PermissionDecision, HandlerError>> + Send + 'static,
{
    fn decide(&self, request: PermissionRequest) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>> { unimplemented!() }
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PermissionRequest {
    pub tool_name: String,
    pub input: serde_json::Value,
    pub tool_use_id: String,
    /// At least one update that would approve the same call if applied (C001-REQ-0749, C001-IF-011 §9), except for
    /// the calls that requirement excludes: empty when `decision_reason` is `AskRule` or `ProtectedPath`
    /// (C001-REQ-0772), when a rule of the update has no text form that parses back to the same rule, for example
    /// because a path or Bash matching text it names holds unbalanced parentheses (C001-IF-011 §9 "Rules that
    /// cannot be written"), and for the excluded Bash calls as C001-IF-011 §9 "Excluded Bash calls" states. For a
    /// Bash call the update holds a `Bash` rule for each subcommand not yet approved, which for a subcommand that
    /// keeps its leading assignments is its whole text, matched exactly (C001-IF-011 §4.3), and for an evaluating
    /// construct or subcommand (C001-IF-011 §4.2) its matching text, matched exactly; then a `Read` or `Edit` rule
    /// for each redirection or `tee` target that asked, a relative target getting one rule per directory the shell
    /// can be in (C001-IF-011 §5 "Directory changes", §9 "Bash suggestions"), so one update can name rules of
    /// several tools.
    pub suggestions: Vec<PermissionUpdate>,
    pub blocked_path: Option<PathBuf>,
    pub decision_reason: DecisionReason,
    pub session_id: SessionId,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DecisionReason {
    AskRule { rule: PermissionRule },
    ProtectedPath { path: PathBuf },
    OutsideWorkingDirectories { path: PathBuf },
    UnparseableCommand,
    NetworkCall,
    NoMatchingRule,
}

/// C001-REQ-0750 to C001-REQ-0753. An `updated_input` is validated against the tool's schema
/// (C001-REQ-0751) and then checked against step 1 of C001-REQ-0715 only: deny rules and the
/// block-outside settings; a match denies the call (C001-REQ-0767). It is not sent to the
/// handler again (C001-SPEC-STATES §3). Each entry of `updates` acts only on the layer of its
/// destination (C001-REQ-0769, C001-IF-011 §10): the session layer, the saved-permission file or
/// the user settings file; no update changes the rules of the options, the programmatic settings,
/// `.claude/settings.json` or `.claude/settings.local.json` (C001-REQ-0770).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PermissionDecision {
    Allow { updated_input: Option<serde_json::Value>, updates: Vec<PermissionUpdate> },
    Deny { message: String, interrupt: bool },
}

impl PermissionDecision {
    pub fn allow() -> Self { unimplemented!() }
    pub fn allow_with_updates(updates: Vec<PermissionUpdate>) -> Self { unimplemented!() }
    pub fn deny(message: impl Into<String>) -> Self { unimplemented!() }
    pub fn deny_and_interrupt(message: impl Into<String>) -> Self { unimplemented!() }
}

/// Error of a permission or trust handler; never approves or trusts (C001-REQ-0756, C001-REQ-0832).
#[derive(Debug)]
pub struct HandlerError { inner: Private }

impl HandlerError {
    pub fn new(message: impl Into<String>) -> Self { unimplemented!() }
}
impl<E: std::error::Error + Send + Sync + 'static> From<E> for HandlerError {
    fn from(e: E) -> Self { unimplemented!() }
}
impl std::fmt::Display for HandlerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}
```
The handler is awaited without a time limit (C001-REQ-0754) on its own task; interrupt and cancel
abandon the call (C001-REQ-0755).

## §9 Settings and trust
```rust
/// C001-REQ-0801. Unset or empty: no settings file is loaded (C001-REQ-0802).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SettingSource { User, Project, Local }

/// Programmatic settings layer (C001-REQ-0820); keys of C001-IF-007.
/// `Debug` redacts `env` values and `api_key_helper`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Settings {
    pub permissions: PermissionSettings,
    pub env: std::collections::BTreeMap<String, String>,
    pub api_key_helper: Option<String>,
    pub model: Option<String>,
    pub auto_compact_window: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PermissionSettings {
    pub allow: Vec<PermissionRule>,
    pub ask: Vec<PermissionRule>,
    pub deny: Vec<PermissionRule>,
    pub default_mode: Option<PermissionMode>,
    pub additional_directories: Vec<PathBuf>,
    pub block_reads_outside_working_directories: Option<bool>,
    pub block_writes_outside_working_directories: Option<bool>,
}

/// Trust handler (C001-REQ-0829, C001-REQ-0830). Called at most once per query, when no trust
/// option is set, the trust record does not hold the folder and a loaded project file holds a
/// sensitive key: `.claude/settings.json` when the `project` source is selected,
/// `.claude/settings.local.json` when the `local` source is selected. A sensitive key in a file
/// whose source is not selected never causes a call.
pub trait TrustHandler: Send + Sync + 'static {
    fn decide(&self, request: TrustRequest) -> BoxFuture<'static, Result<TrustAnswer, HandlerError>>;
}

impl<F, Fut> TrustHandler for F
where
    F: Fn(TrustRequest) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<TrustAnswer, HandlerError>> + Send + 'static,
{
    fn decide(&self, request: TrustRequest) -> BoxFuture<'static, Result<TrustAnswer, HandlerError>> { unimplemented!() }
}

/// `directory`: the primary working directory, canonical. `sensitive_keys`: the names of the
/// sensitive keys (C001-REQ-0823) present in the loaded project files, each once, in the order of
/// C001-REQ-0823.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TrustRequest { pub directory: PathBuf, pub sensitive_keys: Vec<String> }

/// `TrustAndRemember` adds the folder to the trust record (C001-REQ-0826). `TrustOnce` and
/// `DoNotTrust` decide for this query only and write nothing: a "do not trust" answer is never
/// remembered, so the handler is asked again at the next query in that folder (Q-trustno-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrustAnswer { TrustOnce, TrustAndRemember, DoNotTrust }
```
`trust_decision(bool)` and `trust_handler` replace each other; the last call wins. A trust
decision set with `trust_decision` decides before the trust record and is never written to it
(C001-REQ-0825, C001-REQ-0829). Trust governs the sensitive keys of `.claude/settings.json` and
`.claude/settings.local.json` alike (C001-REQ-0822 to C001-REQ-0824, Q-trustlocal-01).

## §10 Sessions
| Builder call | Effect | Requirement |
|---|---|---|
| none | New session, transcript written; the transcript and the session lock are created at the first turn's setup (C001-IF-010 §1, §5) | C001-REQ-0901 |
| `persist_session(false)` | No transcript; temporary spill directory deleted at the end | C001-REQ-0925 to C001-REQ-0927 |
| `continue_session(true)` | Most recently updated session of the primary working directory; a new session when none | C001-REQ-0908, C001-REQ-0909 |
| `continue_session(true)` + `require_existing_session(true)` | As above, but `Error::SessionNotFound` (ERR-SES-001) before the first model request when none | C001-REQ-0928, C001-REQ-1229 |
| `require_existing_session(true)` without `continue_session(true)` | No effect: `resume` already fails for an unknown ID | C001-REQ-0928, C001-REQ-0918 |
| `resume(id)` | Same session ID, appended; searched in every project; runs in the recorded working directory (below) | C001-REQ-0911, C001-REQ-0920 |
| `fork_session(true)` with `resume` or `continue_session` | New session ID, history copied, original untouched; runs in the recorded working directory (below) | C001-REQ-0921, C001-REQ-0922 |

**Working directory of a resumed session** (C001-REQ-0929, C001-REQ-0930; Q-resumecwd-01,
confirmed by P-01 in Round 12, Q-assumptions-01). A resumed or continued session, forked or not, runs in the primary
working directory recorded in its transcript: the `cwd` of the last `turn_end` record, else of the
`session_start` record (C001-IF-009; C001-REQ-0904).
For that session the recorded directory, not the `cwd` option, decides:

- the permission boundary and the start directory of the Bash tool;
- the project settings files, workspace trust and the project context;
- the project key that receives new records (C001-IF-010 §4).

It also matches the environment block of the recorded system prompt, which is reused after the
resume (C001-REQ-1105, C001-REQ-1106).

- When the `cwd` option, or the process's current directory when the option is unset, differs
  from the recorded directory, the session start emits the warning `session.cwd_restored`
  (ERR-DIAG-015), which names both directories.
- The init message reports the recorded directory.
- A recorded directory that no longer exists, or is not a directory, fails the start before any
  model request (§3, ERR-CFG-004).
- Additional directories come from the resuming query (C001-REQ-0916). Relative ones were resolved
  against the `cwd` option at `build()` and stay as resolved.

**Reading sessions without opening them** (Q-clilist-01 and Q-clireplay-01, answered by P-01 in
Round 48 of the 10-spec questions log; the CLI app's C001-REQ-1254 to C001-REQ-1256,
C001-REQ-1258 to C001-REQ-1261, C001-REQ-1263 to C001-REQ-1267 and C001-REQ-1270 rest on them).
The CLI app
lists sessions and shows the last exchanges of a resumed session through these two functions,
because it is built on this API only (C001-DEC-004, C001-NFR-013) and the transcript format
belongs to the session store (C001-IF-009). The listing and exchange rules are in C001-IF-010 §4.

`list_sessions` and `recent_exchanges` are public SDK functions for every application, not only
for the CLI app (Q-sessionhelpers-01, "Add the two SDK functions", answered by P-01 in Round 50
of the 10-spec questions log). They bring forward part of the session helpers that C001-DEC-005
defers (F-20 row): `list_sessions` stands for `listSessions`, and `recent_exchanges` for the part
of `getSessionMessages` that the resume display needs. The other helpers stay deferred: the full
`getSessionMessages`, rename, tag, delete, archive and `SessionStore` (C001-CAP-09 parity notes).
Their SDK-level requirements are those of C001-CAP-09: `list_sessions` C001-REQ-0931 to
C001-REQ-0934; `recent_exchanges` C001-REQ-0935, C001-REQ-0937 to C001-REQ-0939; both functions
C001-REQ-0936 and C001-REQ-0940 to C001-REQ-0944.

```rust
use std::time::SystemTime;

/// The sessions of the primary working directory, newest first (C001-IF-010 §4 "Listing").
/// Reads only: creates no file or directory, takes or tests no lock, sends no model request and
/// needs no credential. An unreadable transcript is left out with the warning diagnostic
/// `session.transcript_unreadable` (ERR-DIAG-016). Uses the `cwd`, `storage_dir`, `diagnostics`
/// and `diagnostics_level` options; every other option is ignored.
pub async fn list_sessions(options: &Options) -> Result<Vec<SessionSummary>, Error> { unimplemented!() }

/// The last `limit` exchanges of the session's transcript, oldest first; all of them when there
/// are fewer, none when `limit` is 0 (C001-IF-010 §4 "Exchanges"). Reads only, like
/// `list_sessions`; uses the `cwd` option for the search order and the `storage_dir` option.
pub async fn recent_exchanges(options: &Options, session_id: &SessionId, limit: usize) -> Result<Vec<Exchange>, Error> { unimplemented!() }

/// One entry of `list_sessions`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SessionSummary {
    pub session_id: SessionId,
    /// Modification time of the transcript file.
    pub modified: SystemTime,
    /// Number of exchanges.
    pub turns: u64,
    /// Whole prompt of the first exchange; empty when the transcript holds no exchange.
    pub first_prompt: String,
}

/// One exchange of a transcript: a user prompt, the tool calls and the final reply text recorded
/// after it and before the next user prompt.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Exchange {
    /// Text of the prompt record that starts the exchange.
    pub prompt: String,
    /// Each tool call of the exchange's responses, in order.
    pub tool_calls: Vec<RecordedToolCall>,
    /// Text of the exchange's last response; `None` when it has no text or there is no response.
    pub reply: Option<String>,
}

/// A tool call as a transcript records it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RecordedToolCall {
    pub name: String,
    pub input: serde_json::Value,
}
```

| Condition | Error, code | Function | Spec |
|---|---|---|---|
| the working directory captured at `build()` no longer exists or is not a directory | `Error::Config` with `option` `"cwd"`, `DirectoryNotFound`, ERR-CFG-004 | both | C001-REQ-0944 |
| no `storage_dir` option and no home directory | `Error::Storage`, ERR-STO-001 | both | C001-REQ-0943 |
| `session_id` has no transcript in any project | `Error::SessionNotFound`, ERR-SES-001 | `recent_exchanges` | C001-REQ-0938 |
| the transcript cannot be read, or holds an invalid line other than a cut last line or a record of an unknown kind (C001-IF-009) | `Error::TranscriptUnreadable`, ERR-SES-004 | `recent_exchanges`; `list_sessions` instead leaves such a transcript out and emits the warning diagnostic ERR-DIAG-016 | C001-REQ-0939; C001-REQ-0933 |

Neither function runs the session-start checks of §3 beyond these: no credential, base URL or
proxy value check, no settings load, no trust decision, no root check for `bypassPermissions`
(C001-REQ-0942), and no session lock (C001-REQ-0941). A storage directory, project directory or
`sessions/` directory that does not exist gives an empty list, not an error (C001-REQ-0934).

## §11 Environment of tool subprocesses
Effective `env` entries: `env` settings key overlaid by `env(name, value)` entries;
`env_unset(name)` removes the variable; `empty_base_env(true)` drops the inherited environment
(C001-REQ-0515 to C001-REQ-0517). Names and values that no process can receive are rejected by
`build()` (ERR-CFG-020, C001-REQ-0526). `git_bash_path` selects Git Bash on Windows and is ignored
on other platforms; when it is set, only that `bash.exe` is used, with no discovery fallback: a
path that names no existing file, or a never-used location of C001-IF-012 §9 (the `bash.exe` of
`%SystemRoot%\System32` or the WSL app-execution alias
`%LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe`, Q-wslalias-01), gives the shell-not-found error
result naming that path (C001-REQ-0520, C001-REQ-0522, C001-REQ-0523; C001-IF-012 §9). The overlay applies to the Bash tool and the key helper; the host process
environment is never modified (C001-REQ-0816). The two `env` inputs therefore reach different
consumers:

| Input | Tool subprocesses (Bash tool) | Key helper (its output is the credential, C001-REQ-0207) | Variables the runtime reads for its own configuration (§5: credential and base-URL variables, proxy variables of C001-IF-014 §2) |
|---|---|---|---|
| `env(name, value)` option | yes | yes | no |
| `env` settings key | yes, as applied at query start | yes, as applied at query start | yes (C001-REQ-0815); its proxy variables are re-applied at each turn start (C001-REQ-0836, Q-proxyreload-01; rule in the `env` description of C001-IF-007) |

**Directory report variable** (C001-REQ-0510 to C001-REQ-0513, C001-REQ-0529; Q-bashcwd-01,
answered by P-01 in Round 4 of the 20-plan questions log). Each Bash tool command receives one more variable,
`OXIGENT_CWD_FILE`, holding the path of its directory report file (C001-IF-012 §9). The key helper
does not receive it. The runtime sets it after the overlay above, so it cannot be redirected:

- an `env(name, value)` option, an `env` settings entry or an inherited host variable named
  `OXIGENT_CWD_FILE` is replaced for the command by the runtime's value; `env_unset` and
  `empty_base_env(true)` do not remove it;
- `build()` accepts such an entry (it is not ERR-CFG-020), and the entry still reaches the key
  helper;
- the runtime reads only the file it created, at the path it created, never a path taken from any
  environment, so a value set by the command itself does not redirect the file either (it leaves
  no report, C001-IF-012 §9 step 4).

## §12 Diagnostics
```rust
/// The one diagnostics mechanism (C001-REQ-0151). Without a sink, records go nowhere
/// (C001-REQ-0152). Called synchronously from runtime tasks: must not block.
pub trait DiagnosticSink: Send + Sync + 'static {
    fn record(&self, diagnostic: &Diagnostic);
}

impl<F> DiagnosticSink for F
where
    F: Fn(&Diagnostic) + Send + Sync + 'static,
{
    fn record(&self, diagnostic: &Diagnostic) { unimplemented!() }
}

/// With cargo feature "tracing": forwards records as `tracing` events, target "oxigent",
/// field `session_id`. Not enabled by default.
#[cfg(feature = "tracing")]
pub struct TracingSink;

#[cfg(feature = "tracing")]
impl DiagnosticSink for TracingSink {
    fn record(&self, diagnostic: &Diagnostic) { unimplemented!() }
}
```
Default level: `Warning`. Records hold no secret (C001-INV-13). A URL in a record's message shows
its user info as `***@` ([errors.md](errors.md), "URLs in texts"; Q-dod017obs-01). Codes:
[errors.md](errors.md) §5.

## §13 Errors
```rust
/// Every error of the public API (C001-REQ-0144). Send + Sync + 'static.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Config(ConfigError),
    /// A user message rejected before any model request; it is not added to the session
    /// (C001-REQ-0153).
    InvalidInput { message_id: MessageId, kind: InvalidInputKind },
    MissingCredential,
    BypassNotAllowed { reason: BypassRefusal },
    SessionNotFound { session_id: String },
    SessionInUse { session_id: SessionId },
    SessionClosed,
    TranscriptUnreadable { path: PathBuf, reason: String },
    Storage { path: PathBuf, source: std::io::Error },
    Cancelled,
    RuntimeUnavailable,
    /// A `ProtocolError` converted with `From` (ERR-INP-002); no function of `oxigent`
    /// returns it itself.
    Protocol(ProtocolError),
}

impl Error {
    /// Code of errors.md, e.g. "ERR-SES-002".
    pub fn code(&self) -> &'static str { unimplemented!() }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}
impl std::error::Error for Error {}

/// `Error::Protocol` (ERR-INP-002).
impl From<ProtocolError> for Error {
    fn from(e: ProtocolError) -> Self { unimplemented!() }
}
/// `Error::Config` with `option` "permission_rule" and `ConfigErrorKind::InvalidRule`
/// holding the error's `rule` and `reason` (ERR-CFG-011).
impl From<RuleParseError> for Error {
    fn from(e: RuleParseError) -> Self { unimplemented!() }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ConfigError { pub option: String, pub kind: ConfigErrorKind }

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    InvalidMaxTurns,
    InvalidBudget { value: f64 },
    MissingPrice { model: String },
    DirectoryNotFound { path: PathBuf },
    DuplicateFallback { model: String },
    InvalidToolName { name: String },
    DuplicateToolName { name: String },
    ReservedToolName { name: String },
    InvalidInputSchema { tool: String, reason: String },
    UnknownTool { name: String },
    InvalidRule { rule: String, reason: String },
    InvalidSettings { reason: String },
    ConflictingSessionOptions,
    ForkWithoutSession,
    CompactionThresholdTooLow { value: u64 },
    /// ERR-CFG-016: `url` holds the rejected value masked value-wide, its user info shown as
    /// `***@` (errors.md "URLs in texts", rule 1; Q-dod017obs-01); the value as set is never stored.
    InvalidBaseUrl { url: String },
    UnsupportedPermissionMode { mode: String },
    InvalidRetryPolicy { reason: String },
    InvalidThinkingBudget { value: u32 },
    InvalidEnvName { name: String },
    /// ERR-CFG-021, C001-IF-014 §2: `ConfigError::option` holds the proxy variable's name as set
    /// (for example `https_proxy`); the value is never stored, because it can hold credentials.
    UnsupportedProxyValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BypassRefusal { NoOptIn, RunningAsRoot }

/// Why a user message was rejected (C001-REQ-0153). `block` is the 0-based index of the image
/// among the message's content blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidInputKind {
    EmptyImageData { block: usize },
    InvalidImageBase64 { block: usize },
}
```
Error text names options, models, tools, paths and session IDs, never secret values
(C001-NFR-003). A URL in it, inserted by the runtime or carried by a library error text that the
runtime inserts, shows its user info as `***@` ([errors.md](errors.md), "URLs in texts";
Q-dod017obs-01).

**Scope of the one error enum** (C001-REQ-0144; Q-errscope-01, answered by P-01 in Round 17 of
the 10-spec questions log; defect D-003). Every public function and method defined in the
`oxigent` crate that returns `Result` returns `Result<_, oxigent::Error>`, and every public stream
of it yields `Result<Message, oxigent::Error>`. The items `oxigent` re-exports from
`oxigent-protocol` (§1) keep the error types that crate defines (C001-IF-002 §1 "Errors"):
`ProtocolError` (`Message::from_json`), `RuleParseError` (`FromStr for PermissionRule`) and
`IdParseError` (`FromStr for SessionId` and `MessageId`), because `oxigent-protocol` cannot depend
on `oxigent` (C001-CON-13, C001-CON-12). `ProtocolError` and `RuleParseError` convert into
`oxigent::Error` with the `From` implementations above, so `?` carries them in an application
function that returns `oxigent::Error`. `IdParseError` has no conversion: the facade takes session
IDs as text (`resume`, §3), and an ID that is not a UUID is `Error::SessionNotFound` (ERR-SES-001).

## §14 Interrupt, cancel, close and drop
| Action | Running request and tools | Result message | Stream end | Session after |
|---|---|---|---|---|
| `Client::interrupt` | stopped; process trees killed, the tree of a key-helper run in progress included (C001-REQ-0243); handlers signalled | yes, `error_during_execution`, `aborted_streaming` or `aborted_tools` (C001-REQ-0137); `turn_setup_failed` when it ends a key-helper run started before the turn's first model request, which then sends no request and keeps the turn's user message out of the history and the transcript (C001-REQ-0145), and `aborted_streaming` when it ends a key-helper rerun after HTTP 401 or 403 (C001-REQ-0208, C001-REQ-0243) | continues | open; queued messages start a new turn (C001-REQ-0113) |
| `Client::close` | running turn interrupted | yes, for the running turn | after the last message, no error item | closed |
| `Client::close` again, or after cancel or drop of the stream | — | no further message | unchanged | unchanged; `Ok(())` once the stream has ended (C001-REQ-0154) |
| `cancel()` (`Query`, `Client`, `CancelHandle`) | stopped; a key-helper run in progress stopped too, its process tree terminated (C001-REQ-0243) | no | `Err(Error::Cancelled)` as last item (C001-REQ-0140) | closed |
| drop of `MessageStream`, `Query`, or of every `Client` clone | stopped | no | — | closed |
| `send` or `interrupt` after close or cancel | — | — | — | `Err(Error::SessionClosed)` (C001-REQ-0143) |

Latency bound: C001-NFR-002 (threshold per Q-nfr-01), for Bash commands; a key-helper run has
none (C001-REQ-0243).

## §15 Defaults
| Option | Default | Source |
|---|---|---|
| `cwd` | process current directory at `build()`; a resumed or continued session runs in its recorded directory instead (§10) | C001-REQ-0148, C001-REQ-0929 |
| `max_turns`, `max_budget_usd` | no limit | C001-REQ-0132, C001-REQ-0133 |
| `include_partial_messages` | false | C001-REQ-0126 |
| `model` | model table default | C001-REQ-0212 |
| `thinking` | adaptive where offered, else none | C001-REQ-0217 |
| `retry_policy` | 10 retries, 1 s to 32 s, 60 s header timeout | C001-REQ-0223, Q-retry-01 |
| `base_url` | `ANTHROPIC_BASE_URL`, else `https://api.anthropic.com` | C001-REQ-0204 |
| `system_prompt` | base prompt | C001-REQ-1104 |
| `tools` | the eight built-in tools | C001-REQ-0312 |
| `web_fetch_via_proxy` | false: page requests connect directly, proxy variables ignored | C001-REQ-0628, C001-REQ-0629 |
| `permission_mode` | settings `permissions.defaultMode`, else `default` | C001-REQ-0702 |
| `setting_sources` | none | C001-REQ-0802 |
| `storage_dir` | `~/.oxigent` | C001-REQ-0808 |
| trust | trust record, then handler, else not trusted; only "trust and remember" is recorded | C001-REQ-0825, C001-REQ-0826, C001-REQ-0831 |
| `persist_session` | true | C001-REQ-0901 |
| `require_existing_session` | false: continue starts a new session when none exists | C001-REQ-0909, C001-REQ-0928 |
| `git_bash_path` | unset: discovery of C001-IF-012 §9 | C001-REQ-0521 |
| `compaction_threshold` | settings `autoCompactWindow`, else window − 33 000 | C001-REQ-1002, C001-REQ-1016 |
| diagnostics | no sink; level `Warning` | C001-REQ-0152 |
