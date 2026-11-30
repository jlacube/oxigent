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
use oxigent_core::permission::case_rule::case_rule_at;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{AskReason, CallbackDecision, CallbackRequest, GateCallback};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::secret::Secret as RuntimeSecret;
use oxigent_core::session::SessionSpec;
use oxigent_core::session::init::InitFacts;
use oxigent_core::settings::load::{Content, Loaded, load_blocking};
use oxigent_core::settings::sources::files;
use oxigent_core::settings::validate::{LayerSettings, file_layer};
use oxigent_core::store;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, DispatchTool, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_model::auth::Credential as ModelCredential;
use oxigent_model::http::{BuildError, HttpModelClient, HttpSettings};
use oxigent_model::seam::{BoxFuture, ModelClient};
use oxigent_model::table::ModelTable;
use oxigent_protocol::{
    DiagnosticLevel, ImageSource, PermissionMode, RuleBehavior, SessionId, ToolResultContent,
};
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
    // C001-REQ-0717, C001-REQ-0718: a bare deny rule removes its tool from the definitions; the
    // dispatcher keeps it, so a call of it anyway is denied by the engine (C001-TS-0726).
    let rules = option_rules(o, &diagnostics);
    let gate_diagnostics = diagnostics.clone();
    // C001-T-032: the layers of the selected settings sources, read here (the query start runs
    // on a blocking thread); validation, merge and trust apply them (C001-T-033 to C001-T-036).
    // C001-T-033: each file layer is validated entry by entry, with the warnings of
    // C001-REQ-0817 and C001-REQ-0818; the merge of C001-T-034 applies the typed layers.
    let file_layers: Vec<(Layer, LayerSettings)> = settings_layers(o)
        .iter()
        .map(|layer| {
            diagnostics.emit(
                DiagnosticLevel::Debug,
                None,
                format!(
                    "settings layer {:?} from {}: {}",
                    layer.layer,
                    layer.path.display(),
                    match &layer.content {
                        Content::Missing => "missing, empty",
                        Content::Json(_) => "loaded",
                        Content::Invalid(_) => "not valid JSON",
                    }
                ),
            );
            (layer.layer, file_layer(layer, &diagnostics))
        })
        .collect();
    let _ = (&file_layers, &o.programmatic);
    definitions.retain(|d| {
        !d["name"]
            .as_str()
            .is_some_and(|name| rules.removes_tool(name))
    });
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
            tools: o
                .custom_tools
                .iter()
                .map(|t| t.name().to_owned())
                .filter(|name| !rules.removes_tool(name))
                .collect(),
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
        gate: Arc::new(engine(
            o,
            rules.clone(),
            Arc::clone(&mode),
            gate_diagnostics,
        )),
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

/// The rules of the options, per layer (C001-IF-011 §1).
fn option_rules(options: &Inner, diagnostics: &Diagnostics) -> RuleSet {
    let mut rules = RuleSet::new();
    for (behavior, texts) in [
        (RuleBehavior::Allow, &options.allowed_tools),
        (RuleBehavior::Deny, &options.disallowed_tools),
    ] {
        for text in texts {
            // `build()` refused every rule that does not parse (C001-REQ-0725).
            let _ = rules.add_text(Layer::Options, behavior, text, diagnostics);
        }
    }
    rules
}

/// The permission engine of a session (C001-T-043): the rules of the options (C001-IF-011 §1;
/// settings layers arrive with C001-T-032 to C001-T-034), the primary working directory and the
/// additional directories, the mode state and the permission callback.
fn engine(
    options: &Inner,
    rules: RuleSet,
    mode: Arc<ModeState>,
    diagnostics: Diagnostics,
) -> PermissionEngine {
    let cwd = options.cwd.clone();
    let mut dirs = WorkingDirs::new(DirForms::of(&cwd, &cwd));
    for dir in &options.additional_directories {
        let forms = DirForms::of(dir, &cwd);
        dirs.add(Layer::Options, forms, case_rule_at(dir));
    }
    let callback = options.can_use_tool.as_ref().map(|handler| {
        let handler: Arc<dyn PermissionHandler> = Arc::clone(handler);
        let callback: GateCallback = Arc::new(move |asked: CallbackRequest| {
            let CallbackRequest { call, context } = asked;
            let decision = handler.decide(PermissionRequest {
                tool_name: call.tool_name,
                input: call.input,
                tool_use_id: call.tool_use_id,
                suggestions: context.suggestions,
                blocked_path: context.blocked_path,
                decision_reason: decision_reason(context.reason),
                session_id: call.session_id,
            });
            Box::pin(async move {
                match decision.await {
                    Ok(PermissionDecision::Allow {
                        updated_input,
                        updates,
                    }) => Ok(CallbackDecision::Allow {
                        updated_input,
                        updates,
                    }),
                    Ok(PermissionDecision::Deny { message, interrupt }) => {
                        Ok(CallbackDecision::Deny { message, interrupt })
                    }
                    Err(error) => Err(error.to_string()),
                }
            })
        });
        callback
    });
    PermissionEngine::new(EngineConfig {
        rules,
        dirs,
        diagnostics,
        blocks: OutsideBlocks::default(),
        mode,
        cwd,
        home: std::env::home_dir(),
        callback,
    })
}

/// The public decision reason of the engine's ask reason.
fn decision_reason(reason: AskReason) -> crate::permission::DecisionReason {
    use crate::permission::DecisionReason as D;
    match reason {
        AskReason::AskRule { rule } => D::AskRule { rule },
        AskReason::ProtectedPath { path } => D::ProtectedPath { path },
        AskReason::OutsideWorkingDirectories { path } => D::OutsideWorkingDirectories { path },
        AskReason::UnparseableCommand => D::UnparseableCommand,
        AskReason::NetworkCall => D::NetworkCall,
        AskReason::NoMatchingRule => D::NoMatchingRule,
    }
}

/// The layers of the selected settings sources (C001-REQ-0801 to C001-REQ-0809): the storage
/// directory of the option or `~/.oxigent`, the saved-permission file of the primary working
/// directory when its project directory exists, nothing created.
fn settings_layers(options: &Inner) -> Vec<Loaded> {
    if options.setting_sources.is_empty() {
        return Vec::new();
    }
    let Ok(storage) = store::dir::resolve(options.storage_dir.as_deref()) else {
        return Vec::new();
    };
    let saved = store::key::canonical_path(&options.cwd)
        .ok()
        .and_then(|canonical| {
            store::key::find_project_dir(&storage, &canonical)
                .ok()
                .flatten()
        })
        .map(|dir| dir.join("permissions.json"));
    let sources: Vec<_> = options
        .setting_sources
        .iter()
        .map(|s| s.runtime())
        .collect();
    load_blocking(&files(&sources, &storage, &options.cwd, saved))
}
