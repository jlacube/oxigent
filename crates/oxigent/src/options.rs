//! Options and the options builder (C001-IF-001 §3, §15; C001-T-027).
//!
//! `build()` validates every option in one place and returns the first problem as a typed
//! error; checks that need the input, the environment, files or the session store run when the
//! session starts. Setters of options whose behaviour later tasks add store their value until
//! then.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxigent_model::table::ModelTable;
use oxigent_protocol::{DiagnosticLevel, PermissionMode, RuleBehavior};

use crate::client::{Client, MessageStream};
use crate::diagnostics::DiagnosticSink;
use crate::error::{ConfigError, ConfigErrorKind, Error};
use crate::permission::PermissionHandler;
use crate::settings::{Programmatic, SettingSource, Settings, validate_programmatic};
use crate::tool::{BuiltinTool, Tool};
use crate::trust::TrustHandler;
use crate::values::{Effort, RetryPolicy, Secret, SystemPrompt, Thinking};

/// Validated options. `Debug` redacts secrets and `env` values (C001-INV-13).
///
/// # Examples
///
/// ```
/// use oxigent::Options;
///
/// let options = Options::builder().api_key("sk-test").max_turns(3).build()?;
/// assert!(!format!("{options:?}").contains("sk-test"));
/// # Ok::<(), oxigent::Error>(())
/// ```
#[derive(Clone)]
pub struct Options {
    pub(crate) inner: Arc<Inner>,
}

/// The option values. Some are read only by later tasks (sessions, settings, trust, Bash
/// environment, compaction); they are stored now so the builder is complete.
#[allow(dead_code)]
#[derive(Clone)]
pub(crate) struct Inner {
    pub cwd: PathBuf,
    pub additional_directories: Vec<PathBuf>,
    pub max_turns: Option<u32>,
    pub max_budget_usd: Option<f64>,
    pub include_partial_messages: bool,
    pub model: Option<String>,
    pub fallback_models: Vec<String>,
    pub thinking: Option<Thinking>,
    pub effort: Option<Effort>,
    pub retry_policy: RetryPolicy,
    pub api_key: Option<Secret>,
    pub bearer_token: Option<Secret>,
    pub key_helper: Option<String>,
    pub base_url: Option<String>,
    pub system_prompt: Option<SystemPrompt>,
    pub tools: Option<Vec<BuiltinTool>>,
    pub custom_tools: Vec<Arc<dyn Tool>>,
    pub web_fetch_via_proxy: bool,
    pub permission_mode: Option<PermissionMode>,
    pub allow_bypass_permissions: bool,
    pub allowed_tools: Vec<String>,
    pub disallowed_tools: Vec<String>,
    pub can_use_tool: Option<Arc<dyn PermissionHandler>>,
    pub storage_dir: Option<PathBuf>,
    pub setting_sources: Vec<SettingSource>,
    /// The programmatic settings layer, validated (C001-REQ-0820, C001-REQ-0821).
    pub programmatic: Option<oxigent_core::settings::validate::LayerSettings>,
    pub trust_decision: Option<bool>,
    pub trust_handler: Option<Arc<dyn TrustHandler>>,
    pub continue_session: bool,
    pub require_existing_session: bool,
    pub resume: Option<String>,
    pub fork_session: bool,
    pub persist_session: bool,
    pub env: BTreeMap<String, Secret>,
    pub env_unset: Vec<String>,
    pub empty_base_env: bool,
    pub git_bash_path: Option<PathBuf>,
    pub compaction_threshold: Option<u64>,
    pub diagnostics: Option<Arc<dyn DiagnosticSink>>,
    pub diagnostics_level: DiagnosticLevel,
}

impl Inner {
    /// These options with `cwd` as the primary working directory: a resumed session runs in its
    /// recorded directory (C001-REQ-0929).
    pub(crate) fn with_cwd(&self, cwd: PathBuf) -> Self {
        Self {
            cwd,
            ..self.clone()
        }
    }
}

impl Options {
    /// A builder with the defaults of C001-IF-001 §15.
    #[must_use]
    pub fn builder() -> OptionsBuilder {
        OptionsBuilder::default()
    }

    /// The working directory captured or set at `build()` (C001-REQ-0148). Not part of the
    /// stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn cwd(&self) -> &Path {
        &self.inner.cwd
    }

    /// The additional directories, resolved (C001-REQ-0149). Not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn additional_directories(&self) -> &[PathBuf] {
        &self.inner.additional_directories
    }

    /// The max-turns limit. Not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn max_turns(&self) -> Option<u32> {
        self.inner.max_turns
    }

    /// The budget. Not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn max_budget_usd(&self) -> Option<f64> {
        self.inner.max_budget_usd
    }

    /// Whether partial messages are on. Not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn include_partial_messages(&self) -> bool {
        self.inner.include_partial_messages
    }
}

impl fmt::Debug for Options {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let o = &self.inner;
        f.debug_struct("Options")
            .field("cwd", &o.cwd)
            .field("additional_directories", &o.additional_directories)
            .field("max_turns", &o.max_turns)
            .field("max_budget_usd", &o.max_budget_usd)
            .field("include_partial_messages", &o.include_partial_messages)
            .field("model", &o.model)
            .field("fallback_models", &o.fallback_models)
            .field("api_key", &o.api_key.as_ref().map(|_| "[redacted]"))
            .field(
                "bearer_token",
                &o.bearer_token.as_ref().map(|_| "[redacted]"),
            )
            // User info shown as `***@` (C001-NFR-003; errors.md "URLs in texts", rule 2).
            .field(
                "base_url",
                &o.base_url
                    .as_deref()
                    .map(oxigent_model::url_mask::mask_urls),
            )
            .field(
                "custom_tools",
                &o.custom_tools
                    .iter()
                    .map(|t| t.name().to_owned())
                    .collect::<Vec<_>>(),
            )
            .field("permission_mode", &o.permission_mode)
            .field("env", &o.env.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

/// Builds [`Options`].
///
/// # Examples
///
/// ```
/// use oxigent::{Options, Thinking};
///
/// let options = Options::builder()
///     .model("sonnet")
///     .thinking(Thinking::Enabled { budget_tokens: 2048 })
///     .include_partial_messages(true)
///     .build()?;
/// assert!(options.include_partial_messages());
/// # Ok::<(), oxigent::Error>(())
/// ```
#[derive(Default)]
pub struct OptionsBuilder {
    cwd: Option<PathBuf>,
    additional_directories: Vec<PathBuf>,
    max_turns: Option<u32>,
    max_budget_usd: Option<f64>,
    include_partial_messages: bool,
    model: Option<String>,
    fallback_models: Vec<String>,
    thinking: Option<Thinking>,
    effort: Option<Effort>,
    retry_policy: Option<RetryPolicy>,
    api_key: Option<Secret>,
    bearer_token: Option<Secret>,
    key_helper: Option<String>,
    base_url: Option<String>,
    system_prompt: Option<SystemPrompt>,
    tools: Option<Vec<String>>,
    custom_tools: Vec<Arc<dyn Tool>>,
    web_fetch_via_proxy: bool,
    permission_mode: Option<PermissionMode>,
    allow_bypass_permissions: bool,
    allowed_tools: Vec<String>,
    disallowed_tools: Vec<String>,
    can_use_tool: Option<Arc<dyn PermissionHandler>>,
    storage_dir: Option<PathBuf>,
    setting_sources: Vec<SettingSource>,
    programmatic: Option<Programmatic>,
    trust_decision: Option<bool>,
    trust_handler: Option<Arc<dyn TrustHandler>>,
    continue_session: bool,
    require_existing_session: bool,
    resume: Option<String>,
    fork_session: bool,
    persist_session: Option<bool>,
    env: Vec<(String, String)>,
    env_unset: Vec<String>,
    empty_base_env: bool,
    git_bash_path: Option<PathBuf>,
    compaction_threshold: Option<u64>,
    diagnostics: Option<Arc<dyn DiagnosticSink>>,
    diagnostics_level: Option<DiagnosticLevel>,
}

impl fmt::Debug for OptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OptionsBuilder")
            .field("cwd", &self.cwd)
            .field("model", &self.model)
            .finish_non_exhaustive()
    }
}

fn config(option: &str, kind: ConfigErrorKind) -> Error {
    Error::Config(ConfigError::new(option, kind))
}

impl OptionsBuilder {
    // Core options (C001-REQ-0150)

    /// The primary working directory.
    #[must_use]
    pub fn cwd(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }

    /// Adds an additional working directory.
    #[must_use]
    pub fn add_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.additional_directories.push(dir.into());
        self
    }

    /// Adds additional working directories.
    #[must_use]
    pub fn additional_directories<I, P>(mut self, dirs: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: Into<PathBuf>,
    {
        self.additional_directories
            .extend(dirs.into_iter().map(Into::into));
        self
    }

    /// The most model requests per turn (C001-REQ-0132).
    #[must_use]
    pub fn max_turns(mut self, limit: u32) -> Self {
        self.max_turns = Some(limit);
        self
    }

    /// The session budget in USD (C001-REQ-0133).
    #[must_use]
    pub fn max_budget_usd(mut self, budget: f64) -> Self {
        self.max_budget_usd = Some(budget);
        self
    }

    /// Forwards raw stream events as stream-event messages (C001-REQ-0123).
    #[must_use]
    pub fn include_partial_messages(mut self, on: bool) -> Self {
        self.include_partial_messages = on;
        self
    }

    // Model (§4)

    /// The model, an alias or a full ID (C001-REQ-0211).
    #[must_use]
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// The fallback models, in order (C001-REQ-0213).
    #[must_use]
    pub fn fallback_models<I, S>(mut self, models: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.fallback_models = models.into_iter().map(Into::into).collect();
        self
    }

    /// The thinking mode (C001-REQ-0216).
    #[must_use]
    pub fn thinking(mut self, thinking: Thinking) -> Self {
        self.thinking = Some(thinking);
        self
    }

    /// The effort level (C001-REQ-0218).
    #[must_use]
    pub fn effort(mut self, effort: Effort) -> Self {
        self.effort = Some(effort);
        self
    }

    /// The retry policy (C001-REQ-0223).
    #[must_use]
    pub fn retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = Some(policy);
        self
    }

    // Credentials (§5)

    /// The API key, sent as `x-api-key` (C001-REQ-0201).
    #[must_use]
    pub fn api_key(mut self, key: impl Into<Secret>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// The bearer token, sent as `Authorization: Bearer` (C001-REQ-0202).
    #[must_use]
    pub fn bearer_token(mut self, token: impl Into<Secret>) -> Self {
        self.bearer_token = Some(token.into());
        self
    }

    /// A command whose output is the key (C001-REQ-0207).
    #[must_use]
    pub fn key_helper(mut self, command: impl Into<String>) -> Self {
        self.key_helper = Some(command.into());
        self
    }

    /// The Messages API base URL (C001-REQ-0204).
    #[must_use]
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    // System prompt (§6)

    /// The system prompt (C001-REQ-1101 to C001-REQ-1104).
    #[must_use]
    pub fn system_prompt(mut self, prompt: SystemPrompt) -> Self {
        self.system_prompt = Some(prompt);
        self
    }

    // Tools (§7)

    /// The built-in tools available, by name (C001-REQ-0314).
    #[must_use]
    pub fn tools<I, S>(mut self, builtin_names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.tools = Some(
            builtin_names
                .into_iter()
                .map(|s| s.as_ref().to_owned())
                .collect(),
        );
        self
    }

    /// Registers a custom tool (C001-REQ-0301).
    #[must_use]
    pub fn custom_tool(mut self, tool: impl Tool) -> Self {
        self.custom_tools.push(Arc::new(tool));
        self
    }

    /// Lets WebFetch page requests use the proxy variables (C001-REQ-0629).
    #[must_use]
    pub fn web_fetch_via_proxy(mut self, opt_in: bool) -> Self {
        self.web_fetch_via_proxy = opt_in;
        self
    }

    // Permissions (§8)

    /// The permission mode (C001-REQ-0701).
    #[must_use]
    pub fn permission_mode(mut self, mode: PermissionMode) -> Self {
        self.permission_mode = Some(mode);
        self
    }

    /// The explicit opt-in that `bypassPermissions` needs (C001-REQ-0707).
    #[must_use]
    pub fn allow_bypass_permissions(mut self, opt_in: bool) -> Self {
        self.allow_bypass_permissions = opt_in;
        self
    }

    /// Allow rules (C001-REQ-0720).
    #[must_use]
    pub fn allowed_tools<I, S>(mut self, rules: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.allowed_tools
            .extend(rules.into_iter().map(|s| s.as_ref().to_owned()));
        self
    }

    /// Deny rules (C001-REQ-0720).
    #[must_use]
    pub fn disallowed_tools<I, S>(mut self, rules: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.disallowed_tools
            .extend(rules.into_iter().map(|s| s.as_ref().to_owned()));
        self
    }

    /// The permission callback (C001-REQ-0748).
    #[must_use]
    pub fn can_use_tool(mut self, handler: impl PermissionHandler) -> Self {
        self.can_use_tool = Some(Arc::new(handler));
        self
    }

    // Settings and trust (§9)

    /// The storage directory (C001-REQ-0808).
    #[must_use]
    pub fn storage_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.storage_dir = Some(dir.into());
        self
    }

    /// The programmatic settings layer (C001-REQ-0820); replaces an earlier `settings_json`.
    #[must_use]
    pub fn settings(mut self, settings: Settings) -> Self {
        self.programmatic = Some(Programmatic::Typed(Box::new(settings)));
        self
    }

    /// The programmatic settings layer as JSON text in the format of the settings files
    /// (C001-IF-007); replaces an earlier `settings`. Invalid text fails `build()`
    /// (C001-REQ-0821).
    #[must_use]
    pub fn settings_json(mut self, json: impl Into<String>) -> Self {
        self.programmatic = Some(Programmatic::Json(json.into()));
        self
    }

    /// The settings sources to load (C001-REQ-0801); none by default (C001-REQ-0802).
    #[must_use]
    pub fn setting_sources<I>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = SettingSource>,
    {
        self.setting_sources = sources.into_iter().collect();
        self
    }

    /// Decides workspace trust for this query (C001-REQ-0829): before the trust record, and never
    /// written to it. Replaces a trust handler; the last call wins.
    #[must_use]
    pub fn trust_decision(mut self, trusted: bool) -> Self {
        self.trust_decision = Some(trusted);
        self.trust_handler = None;
        self
    }

    /// The trust handler (C001-REQ-0830), asked when a loaded project file holds a sensitive key
    /// and the trust record does not hold the folder. Replaces a trust decision; the last call
    /// wins.
    #[must_use]
    pub fn trust_handler(mut self, handler: impl TrustHandler) -> Self {
        self.trust_handler = Some(Arc::new(handler));
        self.trust_decision = None;
        self
    }

    // Sessions (§10)

    /// Continues the latest session of the working directory (C001-REQ-0909).
    #[must_use]
    pub fn continue_session(mut self, on: bool) -> Self {
        self.continue_session = on;
        self
    }

    /// Fails instead of starting a new session when there is none to continue (C001-REQ-0928).
    #[must_use]
    pub fn require_existing_session(mut self, on: bool) -> Self {
        self.require_existing_session = on;
        self
    }

    /// Resumes a session by ID (C001-REQ-0910).
    #[must_use]
    pub fn resume(mut self, session_id: impl Into<String>) -> Self {
        self.resume = Some(session_id.into());
        self
    }

    /// Forks the continued or resumed session (C001-REQ-0923).
    #[must_use]
    pub fn fork_session(mut self, on: bool) -> Self {
        self.fork_session = on;
        self
    }

    /// Whether the session is saved (C001-REQ-0901).
    #[must_use]
    pub fn persist_session(mut self, on: bool) -> Self {
        self.persist_session = Some(on);
        self
    }

    // Environment of tool subprocesses (§11)

    /// Sets an environment variable for tool subprocesses.
    #[must_use]
    pub fn env(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((name.into(), value.into()));
        self
    }

    /// Removes an environment variable from tool subprocesses.
    #[must_use]
    pub fn env_unset(mut self, name: impl Into<String>) -> Self {
        self.env_unset.push(name.into());
        self
    }

    /// Starts tool subprocesses from an empty environment.
    #[must_use]
    pub fn empty_base_env(mut self, on: bool) -> Self {
        self.empty_base_env = on;
        self
    }

    /// The Git Bash `bash.exe` on Windows (C001-REQ-0521).
    #[must_use]
    pub fn git_bash_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.git_bash_path = Some(path.into());
        self
    }

    // Compaction (C001-REQ-1016)

    /// The compaction threshold in tokens; at least 100 000.
    #[must_use]
    pub fn compaction_threshold(mut self, tokens: u64) -> Self {
        self.compaction_threshold = Some(tokens);
        self
    }

    // Diagnostics (§12)

    /// The diagnostics sink (C001-REQ-0151).
    #[must_use]
    pub fn diagnostics(mut self, sink: impl DiagnosticSink) -> Self {
        self.diagnostics = Some(Arc::new(sink));
        self
    }

    /// The most detailed level delivered; default `Warning`.
    #[must_use]
    pub fn diagnostics_level(mut self, level: DiagnosticLevel) -> Self {
        self.diagnostics_level = Some(level);
        self
    }

    /// Validates every option; captures the current directory when `cwd` is unset
    /// (C001-REQ-0148).
    ///
    /// # Errors
    ///
    /// The first failed check of C001-IF-001 §3 as `Error::Config`, or
    /// `Error::BypassNotAllowed` for `bypassPermissions` without the opt-in.
    pub fn build(self) -> Result<Options, Error> {
        let table = ModelTable::release().map_err(|e| {
            config(
                "model",
                ConfigErrorKind::InvalidSettings {
                    reason: e.to_string(),
                },
            )
        })?;
        if self.max_turns == Some(0) {
            return Err(config("max_turns", ConfigErrorKind::InvalidMaxTurns));
        }
        if let Some(budget) = self.max_budget_usd
            && (!budget.is_finite() || budget <= 0.0)
        {
            return Err(config(
                "max_budget_usd",
                ConfigErrorKind::InvalidBudget { value: budget },
            ));
        }
        // C001-REQ-0725: option rules that do not parse fail the build (ERR-CFG-011); rules that
        // are ignored with a warning (C001-IF-011 §2, §3) are left to the permission engine.
        for (option, behavior, texts) in [
            ("allowed_tools", RuleBehavior::Allow, &self.allowed_tools),
            (
                "disallowed_tools",
                RuleBehavior::Deny,
                &self.disallowed_tools,
            ),
        ] {
            for text in texts {
                oxigent_core::permission::rules::parse_rule(behavior, text).map_err(|e| {
                    config(
                        option,
                        ConfigErrorKind::InvalidRule {
                            rule: e.rule,
                            reason: e.reason,
                        },
                    )
                })?;
            }
        }
        let cwd = match self.cwd {
            Some(dir) => dir,
            None => std::env::current_dir().map_err(|_| {
                config(
                    "cwd",
                    ConfigErrorKind::DirectoryNotFound {
                        path: PathBuf::from("."),
                    },
                )
            })?,
        };
        if !cwd.is_dir() {
            return Err(config(
                "cwd",
                ConfigErrorKind::DirectoryNotFound { path: cwd },
            ));
        }
        let mut additional = Vec::with_capacity(self.additional_directories.len());
        for dir in self.additional_directories {
            let resolved = normalise(&if dir.is_absolute() {
                dir
            } else {
                cwd.join(dir)
            });
            if !resolved.is_dir() {
                return Err(config(
                    "add_dir",
                    ConfigErrorKind::DirectoryNotFound { path: resolved },
                ));
            }
            additional.push(resolved);
        }
        let model = self.model.clone().map(|m| table.resolve(&m).to_owned());
        let resolved_model = table.model_or_default(model.as_deref()).to_owned();
        let fallback_models = oxigent_core::session::fallback::validate(
            table,
            &resolved_model,
            &self.fallback_models,
        )
        .map_err(|e| {
            config(
                "fallback_models",
                ConfigErrorKind::DuplicateFallback { model: e.model },
            )
        })?;
        if self.max_budget_usd.is_some() {
            for priced in std::iter::once(&resolved_model).chain(&fallback_models) {
                if table.prices(priced).is_none() {
                    return Err(config(
                        "max_budget_usd",
                        ConfigErrorKind::MissingPrice {
                            model: priced.clone(),
                        },
                    ));
                }
            }
        }
        let mut registry = oxigent_core::tools::registry::Registry::new();
        for tool in &self.custom_tools {
            use oxigent_core::tools::registry::RegistryError as R;
            registry
                .add(
                    tool.name(),
                    tool.description(),
                    tool.input_schema().clone(),
                    tool.read_only(),
                )
                .map_err(|e| match e {
                    R::InvalidToolName(name) => {
                        config("custom_tool", ConfigErrorKind::InvalidToolName { name })
                    }
                    R::DuplicateToolName(name) => {
                        config("custom_tool", ConfigErrorKind::DuplicateToolName { name })
                    }
                    R::ReservedToolName(name) => {
                        config("custom_tool", ConfigErrorKind::ReservedToolName { name })
                    }
                    R::InvalidInputSchema { tool, reason } => config(
                        "custom_tool",
                        ConfigErrorKind::InvalidInputSchema { tool, reason },
                    ),
                })?;
        }
        let tools = match self.tools {
            None => None,
            Some(names) => Some(
                names
                    .iter()
                    .map(|name| {
                        BuiltinTool::ALL
                            .into_iter()
                            .find(|t| t.name() == name)
                            .ok_or_else(|| {
                                config("tools", ConfigErrorKind::UnknownTool { name: name.clone() })
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        };
        if self.continue_session && self.resume.is_some() {
            return Err(config(
                "continue_session",
                ConfigErrorKind::ConflictingSessionOptions,
            ));
        }
        if self.fork_session && !self.continue_session && self.resume.is_none() {
            return Err(config("fork_session", ConfigErrorKind::ForkWithoutSession));
        }
        if let Some(threshold) = self.compaction_threshold {
            oxigent_core::context::account::check_threshold(threshold).map_err(|e| {
                config(
                    "compaction_threshold",
                    ConfigErrorKind::CompactionThresholdTooLow { value: e.value },
                )
            })?;
        }
        if let Some(url) = self.base_url.as_deref().filter(|u| !u.is_empty()) {
            oxigent_model::base_url::validate("base_url", url)
                .map_err(|e| config("base_url", ConfigErrorKind::InvalidBaseUrl { url: e.url }))?;
        }
        if let Some(PermissionMode::Other(mode)) = &self.permission_mode {
            return Err(config(
                "permission_mode",
                ConfigErrorKind::UnsupportedPermissionMode { mode: mode.clone() },
            ));
        }
        let retry_policy = self.retry_policy.unwrap_or_default();
        retry_policy.runtime().validate().map_err(|e| {
            config(
                "retry_policy",
                ConfigErrorKind::InvalidRetryPolicy { reason: e.reason },
            )
        })?;
        if let Some(thinking) = self.thinking {
            oxigent_model::request::check_thinking(thinking.runtime()).map_err(|e| {
                config(
                    "thinking",
                    ConfigErrorKind::InvalidThinkingBudget {
                        value: e.budget_tokens,
                    },
                )
            })?;
        }
        let mut env = BTreeMap::new();
        for (name, value) in self.env {
            if !valid_env_name(&name) || value.contains('\0') {
                return Err(config("env", ConfigErrorKind::InvalidEnvName { name }));
            }
            env.insert(name, Secret::from(value));
        }
        for name in &self.env_unset {
            if !valid_env_name(name) {
                return Err(config(
                    "env_unset",
                    ConfigErrorKind::InvalidEnvName { name: name.clone() },
                ));
            }
        }
        // C001-REQ-0707, C001-REQ-0708: bypass needs the opt-in and is refused as root.
        if let Some(mode) = &self.permission_mode
            && let Err(refusal) = oxigent_core::permission::mode::check_mode(
                mode,
                self.allow_bypass_permissions,
                oxigent_core::permission::root::running_as_root(),
            )
        {
            return Err(crate::client::mode_error(refusal));
        }
        let programmatic = self
            .programmatic
            .as_ref()
            .map(|given| validate_programmatic(given, self.allow_bypass_permissions))
            .transpose()?;
        Ok(Options {
            inner: Arc::new(Inner {
                cwd,
                additional_directories: additional,
                max_turns: self.max_turns,
                max_budget_usd: self.max_budget_usd,
                include_partial_messages: self.include_partial_messages,
                model,
                fallback_models,
                thinking: self.thinking,
                effort: self.effort,
                retry_policy,
                api_key: self.api_key,
                bearer_token: self.bearer_token,
                key_helper: self.key_helper,
                base_url: self.base_url,
                system_prompt: self.system_prompt,
                tools,
                custom_tools: self.custom_tools,
                web_fetch_via_proxy: self.web_fetch_via_proxy,
                permission_mode: self.permission_mode,
                allow_bypass_permissions: self.allow_bypass_permissions,
                allowed_tools: self.allowed_tools,
                disallowed_tools: self.disallowed_tools,
                can_use_tool: self.can_use_tool,
                storage_dir: self.storage_dir,
                setting_sources: self.setting_sources,
                programmatic,
                trust_decision: self.trust_decision,
                trust_handler: self.trust_handler,
                continue_session: self.continue_session,
                require_existing_session: self.require_existing_session,
                resume: self.resume,
                fork_session: self.fork_session,
                persist_session: self.persist_session.unwrap_or(true),
                env,
                env_unset: self.env_unset,
                empty_base_env: self.empty_base_env,
                git_bash_path: self.git_bash_path,
                compaction_threshold: self.compaction_threshold,
                diagnostics: self.diagnostics,
                diagnostics_level: self.diagnostics_level.unwrap_or(DiagnosticLevel::Warning),
            }),
        })
    }

    /// `build()` followed by `Client::connect`.
    ///
    /// # Errors
    ///
    /// As [`OptionsBuilder::build`] and [`Client::connect`].
    pub async fn connect(self) -> Result<(Client, MessageStream), Error> {
        Client::connect(self.build()?).await
    }
}

/// An `env` or `env_unset` name: not empty, no `=`, no NUL (C001-REQ-0526).
fn valid_env_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('=') && !name.contains('\0')
}

/// Removes `.` and resolves `..` lexically, so `<cwd>/../shared` reads as the sibling directory.
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
