//! Session start of the facade (C001-IF-001 §3 start checks; C001-T-027).
//!
//! Turns validated [`Options`] into a runtime session: reads the host environment once, merges
//! the `env` option over it, selects the credential (C001-REQ-0203), checks
//! `ANTHROPIC_BASE_URL` and the proxy values (C001-REQ-0237, C001-REQ-0239), builds the HTTPS
//! model client, adapts the custom tools and the permission callback, and assembles the session
//! spec.

use std::sync::Arc;

use oxigent_core::credential::{self, Credential, CredentialInputs};
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::gate::{
    GateCallback, GateDecision, GateRequest, InterimGate, PermissionGate,
};
use oxigent_core::permission::mode::{ModeCall, ModeState, mode_approves};
use oxigent_core::secret::Secret as RuntimeSecret;
use oxigent_core::session::SessionSpec;
use oxigent_core::session::init::InitFacts;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, DispatchTool, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_model::auth::Credential as ModelCredential;
use oxigent_model::http::{BuildError, HttpModelClient, HttpSettings};
use oxigent_model::seam::{BoxFuture, ModelClient};
use oxigent_model::table::ModelTable;
use oxigent_protocol::{ImageSource, PermissionMode, SessionId, ToolResultContent};
use serde_json::{Value, json};

use crate::diagnostics::into_runtime_sink;
use crate::error::{ConfigError, ConfigErrorKind, Error};
use crate::options::{Inner, Options};
use crate::permission::{PermissionDecision, PermissionHandler, PermissionRequest};
use crate::tool::{Tool, ToolContent, ToolContext};
use crate::values::SystemPrompt;

/// The base system prompt until the prompt assembler (C001-T-072) replaces it.
const BASE_PROMPT: &str = "You are oxigent, an agent that helps the user with software tasks.";

/// A runtime session ready to start.
pub(crate) struct Prepared {
    pub spec: SessionSpec,
    pub client: Arc<dyn ModelClient>,
    /// The mode in effect, shared by the gate and `Client::set_permission_mode` (C001-REQ-0710).
    pub mode: Arc<ModeState>,
}

fn config(option: &str, kind: ConfigErrorKind) -> Error {
    Error::Config(ConfigError::new(option, kind))
}

/// The host environment read at session start, then the `env` option over it (C001-REQ-0815).
fn merged_env(options: &Inner) -> Vec<(String, RuntimeSecret)> {
    let mut env: Vec<(String, RuntimeSecret)> = std::env::vars_os()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                RuntimeSecret::from(v.to_string_lossy().into_owned()),
            )
        })
        .collect();
    env.extend(
        options
            .env
            .iter()
            .map(|(k, v)| (k.clone(), v.runtime().clone())),
    );
    env
}

pub(crate) fn prepare(options: &Options) -> Result<Prepared, Error> {
    let o = &options.inner;
    let table = ModelTable::release().map_err(|e| {
        config(
            "model",
            ConfigErrorKind::InvalidSettings {
                reason: e.to_string(),
            },
        )
    })?;
    let env = merged_env(o);
    let resolved = credential::resolve(&CredentialInputs {
        bearer_token: o.bearer_token.as_ref().map(|s| s.runtime()),
        api_key: o.api_key.as_ref().map(|s| s.runtime()),
        key_helper: o.key_helper.as_deref(),
        env: &env,
        settings_api_key_helper: None,
    })
    .map_err(|_| Error::MissingCredential)?;
    let (model_credential, secret) = match &resolved.credential {
        Credential::ApiKey(key) => (
            ModelCredential::ApiKey(key.expose().to_owned()),
            key.clone(),
        ),
        Credential::BearerToken(token) => (
            ModelCredential::BearerToken(token.expose().to_owned()),
            token.clone(),
        ),
        // Running a key helper arrives with C001-T-050.
        Credential::KeyHelper(_) => {
            return Err(config(
                "key_helper",
                ConfigErrorKind::InvalidSettings {
                    reason: "key helper credentials are not available in this version".to_owned(),
                },
            ));
        }
    };
    let pairs: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.expose())).collect();
    let mut settings =
        HttpSettings::from_environment(o.base_url.as_deref(), &pairs, model_credential)
            .map_err(build_error)?;
    settings.header_timeout = o.retry_policy.header_timeout;
    let client = HttpModelClient::new(settings).map_err(build_error)?;

    let session_id = SessionId::new_random();
    let model = table.model_or_default(o.model.as_deref()).to_owned();
    let mut tools = Vec::with_capacity(o.custom_tools.len());
    let mut definitions = Vec::with_capacity(o.custom_tools.len());
    for tool in &o.custom_tools {
        let schema = compile(tool.input_schema()).map_err(|e| {
            config(
                "custom_tool",
                ConfigErrorKind::InvalidInputSchema {
                    tool: tool.name().to_owned(),
                    reason: e.reason,
                },
            )
        })?;
        tools.push(DispatchTool {
            handler: Arc::new(ToolAdapter(Arc::clone(tool))),
            schema: Arc::new(schema),
        });
        definitions.push(json!({
            "name": tool.name(),
            "description": tool.description(),
            "input_schema": tool.input_schema(),
        }));
    }
    let diagnostics = match &o.diagnostics {
        Some(sink) => Diagnostics::new(into_runtime_sink(Arc::clone(sink)), o.diagnostics_level),
        None => Diagnostics::disabled(),
    }
    .for_session(session_id)
    .with_secrets(vec![secret]);
    let system_prompt = match &o.system_prompt {
        Some(SystemPrompt::Custom(text)) => text.clone(),
        Some(SystemPrompt::Preset { append: Some(text) }) => format!("{BASE_PROMPT}\n\n{text}"),
        _ => BASE_PROMPT.to_owned(),
    };
    // C001-REQ-0702: `default` unless the options set a mode (settings layers: C001-T-034).
    let initial_mode = o.permission_mode.clone().unwrap_or(PermissionMode::Default);
    let mode = Arc::new(ModeState::new(
        initial_mode.clone(),
        o.allow_bypass_permissions,
    ));
    let spec = SessionSpec {
        session_id,
        init: InitFacts {
            cwd: o.cwd.clone(),
            model,
            permission_mode: initial_mode,
            tools: o.custom_tools.iter().map(|t| t.name().to_owned()).collect(),
            credential_source: resolved.source,
        },
        system_prompt,
        thinking: o.thinking.map(crate::values::Thinking::runtime),
        effort: o.effort.map(crate::values::Effort::runtime),
        retry: o.retry_policy.runtime(),
        diagnostics,
        table,
        tool_definitions: definitions,
        tools,
        gate: Arc::new(FacadeGate::new(o, Arc::clone(&mode))),
        partial_messages: o.include_partial_messages,
        fallback_models: o.fallback_models.clone(),
        limits: oxigent_core::session::limits::Limits {
            max_turns: o.max_turns,
            max_budget_usd: o.max_budget_usd,
        },
    };
    Ok(Prepared {
        spec,
        client: Arc::new(client),
        mode,
    })
}

fn build_error(error: BuildError) -> Error {
    match error {
        BuildError::BaseUrl(e) => config(&e.option, ConfigErrorKind::InvalidBaseUrl { url: e.url }),
        BuildError::Proxy(e) => config(e.variable(), ConfigErrorKind::UnsupportedProxyValue),
        other => config(
            "connection",
            ConfigErrorKind::InvalidSettings {
                reason: other.to_string(),
            },
        ),
    }
}

/// The public `Tool` trait as a runtime tool handler.
struct ToolAdapter(Arc<dyn Tool>);

impl ToolHandler for ToolAdapter {
    fn name(&self) -> &str {
        self.0.name()
    }

    fn read_only(&self) -> bool {
        self.0.read_only()
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let tool = Arc::clone(&self.0);
        Box::pin(async move {
            let context = ToolContext::new(ctx.tool_use_id, ctx.session_id, ctx.cwd, ctx.cancel);
            let output = tool.call(input, context).await.map_err(|e| e.to_string())?;
            let content = output
                .content
                .into_iter()
                .map(|c| match c {
                    ToolContent::Text(text) => ToolResultContent::Text { text },
                    ToolContent::Image {
                        media_type,
                        base64_data,
                    } => ToolResultContent::Image {
                        source: ImageSource::new(media_type, base64_data),
                    },
                })
                .collect();
            Ok(CallOutput {
                content,
                is_error: output.is_error,
            })
        })
    }
}

/// The interim permission gate of the facade until the permission engine (C001-T-043): a bare
/// tool name in the deny rules denies, in the allow rules allows; `bypassPermissions` approves
/// and `dontAsk` denies what is left (C001-REQ-0705, C001-REQ-0706); otherwise the callback
/// decides, and without one the call is denied.
struct FacadeGate {
    allowed: Vec<String>,
    denied: Vec<String>,
    mode: Arc<ModeState>,
    inner: InterimGate,
}

impl FacadeGate {
    fn new(options: &Inner, mode: Arc<ModeState>) -> Self {
        let callback = options.can_use_tool.as_ref().map(|handler| {
            let handler: Arc<dyn PermissionHandler> = Arc::clone(handler);
            let callback: GateCallback = Arc::new(move |request: GateRequest| {
                let decision = handler.decide(PermissionRequest::new(
                    request.tool_name,
                    request.input,
                    request.tool_use_id,
                    request.session_id,
                ));
                Box::pin(async move {
                    match decision.await {
                        Ok(PermissionDecision::Allow { updated_input, .. }) => {
                            Ok(GateDecision::Allow { updated_input })
                        }
                        Ok(PermissionDecision::Deny { message, interrupt }) => {
                            Ok(GateDecision::Deny { message, interrupt })
                        }
                        Err(error) => Err(error.to_string()),
                    }
                })
            });
            callback
        });
        Self {
            allowed: options.allowed_tools.clone(),
            denied: options.disallowed_tools.clone(),
            mode,
            inner: InterimGate::new(callback),
        }
    }
}

impl PermissionGate for FacadeGate {
    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision> {
        if self.denied.contains(&request.tool_name) {
            let message = format!("{} is denied by a rule", request.tool_name);
            return Box::pin(async move {
                GateDecision::Deny {
                    message,
                    interrupt: false,
                }
            });
        }
        // The mode in effect when the check starts (C001-REQ-0710).
        let mode = self.mode.current();
        if self.allowed.contains(&request.tool_name) || mode_approves(&mode, ModeCall::Other) {
            return Box::pin(async {
                GateDecision::Allow {
                    updated_input: None,
                }
            });
        }
        if mode == PermissionMode::DontAsk {
            let message = format!(
                "{} needs approval, and the mode is dontAsk",
                request.tool_name
            );
            return Box::pin(async move {
                GateDecision::Deny {
                    message,
                    interrupt: false,
                }
            });
        }
        self.inner.check(request)
    }
}
