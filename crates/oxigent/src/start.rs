//! Session start of the facade (C001-IF-001 §3 start checks; C001-T-027).
//!
//! Turns validated [`Options`] into a runtime session: reads the host environment once, merges
//! the `env` option over it, selects the credential (C001-REQ-0203), checks
//! `ANTHROPIC_BASE_URL` and the proxy values (C001-REQ-0237, C001-REQ-0239), builds the HTTPS
//! model client, adapts the custom tools and the permission callback, and assembles the session
//! spec.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::sync::{Arc, Mutex};

use oxigent_core::credential::helper::KeyHelper;
use oxigent_core::credential::{self, Credential, CredentialInputs};
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::case_rule::case_rule_at;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{AskReason, CallbackDecision, CallbackRequest, GateCallback};
use oxigent_core::permission::gitbash::SessionQuery;
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::process::shell::{HostEnv, SessionShell};
use oxigent_core::prompt::context::{ContextLoader, Sources};
use oxigent_core::prompt::environment::Environment;
use oxigent_core::prompt::system::PromptConfig;
use oxigent_core::secret::Secret as RuntimeSecret;
use oxigent_core::session::SessionSpec;
use oxigent_core::session::TurnStart;
use oxigent_core::session::init::InitFacts;
use oxigent_core::settings::env as settings_env;
use oxigent_core::settings::load::{Content, Loaded, load_blocking};
use oxigent_core::settings::merge::{EffectiveSettings, merge};
use oxigent_core::settings::reload::{Reloader, is_proxy_variable};
use oxigent_core::settings::sources::files;
use oxigent_core::settings::validate::{LayerSettings, file_layer};
use oxigent_core::store;
use oxigent_core::store::spill::SpillDir;
use oxigent_core::store::transcript::Transcript;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, DispatchTool, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_model::auth::Credential as ModelCredential;
use oxigent_model::http::{BuildError, HttpModelClient, HttpSettings};
use oxigent_model::seam::{BoxFuture, ModelClient};
use oxigent_model::table::ModelTable;
use oxigent_protocol::{
    Diagnostic, DiagnosticCode, DiagnosticLevel, ImageSource, PermissionMode, RuleBehavior,
    SessionId, ToolResultContent,
};
use serde_json::{Value, json};

use crate::diagnostics::into_runtime_sink;
use crate::error::{ConfigError, ConfigErrorKind, Error};
use crate::options::{Inner, Options};
use crate::permission::{PermissionDecision, PermissionHandler, PermissionRequest};
use crate::settings::SettingSource;
use crate::tool::{Tool, ToolContent, ToolContext};
use crate::trust::{TrustAnswer, TrustRequest};
use crate::values::SystemPrompt;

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

/// The environment the runtime reads for its own configuration (C001-REQ-0815; C001-IF-001 §11):
/// the host environment read at session start, overlaid by the merged `env` settings key. The
/// `env` option does not reach it: the credential, base-URL and proxy variables come from the
/// host and the settings key only. The host process environment is never modified.
fn runtime_env(effective: &EffectiveSettings) -> Vec<(String, RuntimeSecret)> {
    let mut env = settings_env::host();
    settings_env::overlay(&mut env, &effective.env);
    env
}

/// The environment of tool subprocesses and the key helper (C001-REQ-0514 to C001-REQ-0517;
/// C001-IF-001 §11): the host environment (none with `empty_base_env`), overlaid by the merged
/// `env` settings key, then by the `env` option; `env_unset` names are removed.
fn tool_env(options: &Inner, effective: &EffectiveSettings) -> Vec<(OsString, OsString)> {
    let mut env = if options.empty_base_env {
        Vec::new()
    } else {
        settings_env::host()
    };
    settings_env::overlay(&mut env, &effective.env);
    let option: BTreeMap<String, String> = options
        .env
        .iter()
        .map(|(k, v)| (k.clone(), v.runtime().expose().to_owned()))
        .collect();
    settings_env::overlay(&mut env, &option);
    for name in &options.env_unset {
        let unset = BTreeMap::from([(name.clone(), String::new())]);
        settings_env::overlay(&mut env, &unset);
        env.retain(|(k, _)| k != name);
    }
    env.into_iter()
        .map(|(k, v)| (OsString::from(k), OsString::from(v.expose())))
        .collect()
}

/// The `HOME` of the Bash tool's shell session, for a leading `~` of a Bash path word
/// (C001-IF-011 §8 "`~` in Bash words" item 3; defect D-022). Linux and macOS: the value in the
/// environment of tool subprocesses, taken once at session start, because bash and zsh take it
/// as it is. Windows: the `HOME` record of the Git Bash session query (C001-IF-011 §8 "Git Bash
/// paths without a drive" item 3; defect D-021); until that query runs, the session has no query
/// output and a `~` cannot be resolved ("`~` in Bash words" item 4).
fn shell_home(options: &Inner, effective: &EffectiveSettings) -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    tool_env(options, effective)
        .into_iter()
        .find(|(name, _)| name == "HOME")
        .map(|(_, value)| value.to_string_lossy().into_owned())
}

/// A diagnostics dispatcher that keeps every record, to replay once the session's own exists.
fn buffered_diagnostics() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let kept: Arc<Mutex<Vec<Diagnostic>>> = Arc::default();
    let sink = Arc::clone(&kept);
    let buffer = Diagnostics::new(
        Arc::new(move |d: &Diagnostic| {
            sink.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(d.clone());
        }),
        DiagnosticLevel::Trace,
    );
    (buffer, kept)
}

/// Whether the query start reads files (the settings layers of C001-T-032): such starts run on a
/// blocking thread, the others inline.
pub(crate) fn reads_files(options: &Options) -> bool {
    !options.inner.setting_sources.is_empty()
}

/// The start of a query or client on the caller's runtime: the OS-version lookup first, awaited
/// there and only when the preset prompt needs it (C001-REQ-1106, C001-REQ-1113; C001-CON-15, no
/// runtime of its own), then [`prepare`], on a blocking thread when it reads files.
pub(crate) async fn prepare_async(options: Options) -> Result<Prepared, Error> {
    let os_version = if matches!(
        options.inner.system_prompt,
        Some(SystemPrompt::Preset { .. })
    ) {
        Some(oxigent_core::prompt::environment::os_version().await)
    } else {
        None
    };
    if reads_files(&options) {
        tokio::task::spawn_blocking(move || prepare(&options, os_version))
            .await
            .map_err(|_| Error::Cancelled)?
    } else {
        prepare(&options, os_version)
    }
}

/// The start checks and the session spec. `os_version` is the result of the OS-version lookup,
/// `Some` when the preset prompt is used.
pub(crate) fn prepare(options: &Options, os_version: Option<String>) -> Result<Prepared, Error> {
    prepare_with(options, std::env::home_dir, os_version)
}

/// The storage directory of a persisted session, new, resumed, continued or forked, resolved
/// before the settings load and any session lookup (C001-IF-010 §1; ERR-STO-001); `None` with
/// persistence off, which needs none. `home` resolves the home directory (a seam for
/// C001-TS-0948).
fn persisted_storage(
    o: &Inner,
    home: impl FnOnce() -> Option<std::path::PathBuf>,
) -> Result<Option<std::path::PathBuf>, Error> {
    if !o.persist_session {
        return Ok(None);
    }
    store::dir::resolve_with(o.storage_dir.as_deref(), home)
        .map(Some)
        .map_err(|source| Error::Storage {
            path: o
                .storage_dir
                .clone()
                .unwrap_or_else(|| std::path::PathBuf::from("~/.oxigent")),
            source,
        })
}

/// The session a start opens: a found transcript with its lock, or none for a new session.
#[derive(Default)]
struct Opening {
    found: Option<store::lookup::FoundSession>,
    lock: Option<store::lock::SessionLock>,
}

/// The lookup of a resumed or continued session (C001-IF-010 §4) and its start lock
/// (C001-IF-010 §1, §5): after the storage directory, before any model request. `persisted` is
/// the storage directory of a persisted session; with persistence off the lookup uses the
/// storage directory when it resolves.
fn open_session(o: &Inner, persisted: Option<&std::path::Path>) -> Result<Opening, Error> {
    use store::lookup::{self, Found};
    if o.resume.is_none() && !o.continue_session {
        return Ok(Opening::default());
    }
    let storage = persisted
        .map(std::path::Path::to_path_buf)
        .or_else(|| store::dir::resolve(o.storage_dir.as_deref()).ok());
    let canonical = store::key::canonical_path(&o.cwd).unwrap_or_default();
    let found = match &o.resume {
        Some(id) => {
            let not_found = || Error::SessionNotFound {
                session_id: id.clone(),
            };
            let session_id: SessionId = id.parse().map_err(|_| not_found())?;
            storage
                .and_then(|s| lookup::by_id_blocking(&s, &canonical, session_id))
                .ok_or_else(not_found)?
        }
        None => match storage.and_then(|s| lookup::latest_blocking(&s, &canonical)) {
            Some(found) => found,
            // C001-REQ-0928: none with the continue-only option; else a new session (C001-REQ-0909).
            None if o.require_existing_session => {
                return Err(Error::SessionNotFound {
                    session_id: String::new(),
                });
            }
            None => return Ok(Opening::default()),
        },
    };
    let found = match found {
        Found::Transcript(found) => found,
        Found::Unreadable { path, source } => {
            return Err(Error::TranscriptUnreadable {
                path,
                reason: source.to_string(),
            });
        }
    };
    if o.fork_session {
        // C001-REQ-0924: a fork source is read without its lock (C001-IF-010 §4, §5).
        return Ok(Opening {
            found: Some(found),
            lock: None,
        });
    }
    let lock_path = found.lock_path();
    let lock = store::lock::SessionLock::try_acquire(&lock_path).map_err(|e| match e {
        store::lock::LockError::InUse => Error::SessionInUse {
            session_id: found.session_id,
        },
        store::lock::LockError::Io(source) => Error::Storage {
            path: lock_path.clone(),
            source,
        },
    })?;
    Ok(Opening {
        found: Some(found),
        lock: Some(lock),
    })
}

/// The state of a found transcript (C001-T-069): read back (ERR-SES-004 when it cannot be), its
/// recorded working directory checked (ERR-CFG-004 when it is gone or no directory,
/// C001-REQ-0929), and a warning naming both directories when the query's own differs
/// (C001-REQ-0930).
fn restore(
    o: &Inner,
    found: Option<&store::lookup::FoundSession>,
    diagnostics: &Diagnostics,
) -> Result<Option<(store::restore::Restored, Option<store::fork::ForkSource>)>, Error> {
    let Some(found) = found else {
        return Ok(None);
    };
    let unreadable = |e: std::io::Error| Error::TranscriptUnreadable {
        path: found.path.clone(),
        reason: e.to_string(),
    };
    // C001-T-070: a fork reads the original once, read-only: its state and the records to copy.
    let (restored, fork) = if o.fork_session {
        let (restored, fork) =
            store::fork::read_blocking(&found.path, found.session_id).map_err(unreadable)?;
        (restored, Some(fork))
    } else {
        (
            store::restore::read_blocking(&found.path).map_err(unreadable)?,
            None,
        )
    };
    let option = if o.resume.is_some() {
        "resume"
    } else {
        "continue_session"
    };
    let recorded = std::path::PathBuf::from(&restored.cwd);
    if !recorded.is_dir() {
        return Err(config(
            option,
            ConfigErrorKind::DirectoryNotFound { path: recorded },
        ));
    }
    let own = store::key::canonical_path(&o.cwd).unwrap_or_else(|_| o.cwd.display().to_string());
    if own != restored.cwd {
        diagnostics.emit(
            DiagnosticLevel::Warning,
            Some(DiagnosticCode::SessionCwdRestored),
            format!(
                "session {} continues in its recorded directory {}, not {}",
                found.session_id,
                restored.cwd,
                o.cwd.display()
            ),
        );
    }
    Ok(Some((restored, fork)))
}

/// The history a resumed session starts from (C001-REQ-0912): the restored one, and for the calls
/// a killed process left without results an interrupted result (C001-REQ-0917), with its
/// transcript record for the caller to write (none with persistence off, C001-REQ-0925).
fn resumed_state(
    restored: store::restore::Restored,
    session_id: SessionId,
) -> (oxigent_core::session::Resumed, Option<Value>) {
    use oxigent_core::session::turn;
    let calls = restored.dangling();
    let mut history = restored.history;
    let mut record = None;
    if !calls.is_empty() {
        let content: Vec<Value> = turn::unanswered(&calls)
            .iter()
            .map(turn::tool_result_json)
            .collect();
        record = Some(store::record::message(
            session_id,
            oxigent_protocol::MessageId::new_random(),
            store::record::Origin::Interrupted,
            &content,
            None,
        ));
        history.push(json!({"role": "user", "content": content}));
    }
    (
        oxigent_core::session::Resumed {
            history,
            model_usage: restored.model_usage,
            system_prompt_saved: restored.system_prompt.is_some(),
        },
        record,
    )
}

/// [`prepare`] with the home directory resolved by `home`.
fn prepare_with(
    options: &Options,
    home: impl FnOnce() -> Option<std::path::PathBuf>,
    os_version: Option<String>,
) -> Result<Prepared, Error> {
    let o = &options.inner;
    // C001-T-067: the first storage step of every persisted start (C001-IF-010 §1).
    let storage = persisted_storage(o, home)?;
    // C001-T-068: the lookup and the start lock of a resumed or continued session.
    let opening = open_session(o, storage.as_deref())?;
    let table = ModelTable::release().map_err(|e| {
        config(
            "model",
            ConfigErrorKind::InvalidSettings {
                reason: e.to_string(),
            },
        )
    })?;
    // C001-T-032 to C001-T-034: the settings layers, validated and merged. Their warnings wait
    // in a buffer until the session's diagnostics exist, which scrub the session's secrets.
    let (buffer, buffered) = buffered_diagnostics();
    // C001-T-069: a found transcript is read back; the session runs in its recorded directory.
    let (restored, fork) = match restore(o, opening.found.as_ref(), &buffer)? {
        Some((restored, fork)) => (Some(restored), fork),
        None => (None, None),
    };
    let recorded;
    let o: &Inner = match &restored {
        Some(r) => {
            recorded = o.with_cwd(std::path::PathBuf::from(&r.cwd));
            &recorded
        }
        None => o,
    };
    // C001-REQ-0524: on Windows, a missing Git Bash is reported before the first request when the
    // Bash tool is offered.
    if cfg!(windows)
        && o.tools
            .as_ref()
            .is_none_or(|tools| tools.contains(&crate::tool::BuiltinTool::Bash))
        && let Err(missing) = oxigent_core::process::shell::locate(
            o.git_bash_path.as_deref(),
            &oxigent_core::process::shell::HostEnv::from_process(),
        )
    {
        buffer.emit(
            DiagnosticLevel::Warning,
            Some(DiagnosticCode::BashGitBashMissing),
            missing.warning(),
        );
    }
    let mut layers: Vec<(Layer, LayerSettings)> = settings_layers(o)
        .iter()
        .map(|layer| {
            buffer.emit(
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
            (layer.layer, file_layer(layer, &buffer))
        })
        .collect();
    if let Some(programmatic) = &o.programmatic {
        layers.push((Layer::Programmatic, programmatic.clone()));
    }
    // Workspace trust (C001-T-035): an untrusted folder's project files keep only their deny and
    // ask rules, model, blocks and window; their sensitive keys are withheld (C001-REQ-0823).
    let trusted = decide_trust(o, &layers, &buffer);
    let effective = merge(&layers, trusted, o.allow_bypass_permissions, &buffer);
    let env = runtime_env(&effective);
    let subprocess_env = tool_env(o, &effective);
    // The shell of the Bash tool and the key helper, discovered once per session (C001-T-048).
    let shell = Arc::new(SessionShell::new(
        o.git_bash_path.clone(),
        HostEnv::from_process(),
    ));
    let resolved = credential::resolve(&CredentialInputs {
        bearer_token: o.bearer_token.as_ref().map(|s| s.runtime()),
        api_key: o.api_key.as_ref().map(|s| s.runtime()),
        key_helper: o.key_helper.as_deref(),
        env: &env,
        settings_api_key_helper: effective.api_key_helper.as_deref(),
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
        // C001-T-050: the helper runs before the first turn's first request (turn-start hook);
        // until then the client holds no key.
        Credential::KeyHelper(_) => (
            ModelCredential::ApiKey(String::new()),
            RuntimeSecret::from(String::new()),
        ),
    };
    let helper_command = match &resolved.credential {
        Credential::KeyHelper(command) => Some(command.clone()),
        _ => None,
    };
    let start_pairs: Vec<(String, String)> = env
        .iter()
        .map(|(k, v)| (k.clone(), v.expose().to_owned()))
        .collect();
    // Swappable: a turn-start reload that changes the proxy variables (C001-T-047) and a key
    // helper run (C001-T-050) rebuild it.
    let client = Arc::new(
        SwappableClient::new(ClientInputs {
            base_url: o.base_url.clone(),
            pairs: start_pairs.clone(),
            credential: model_credential,
            header_timeout: o.retry_policy.header_timeout,
        })
        .map_err(build_error)?,
    );

    // C001-REQ-0921: a fork runs as a new session with a new ID.
    let session_id = match (&opening.found, &fork) {
        (Some(found), None) => found.session_id,
        _ => SessionId::new_random(),
    };
    // C001-T-054: the session's spill directory, created on the first spill; with persistence
    // off a per-query directory under the system temporary directory (C001-T-071,
    // C001-REQ-0926).
    let spill = if o.persist_session {
        store::dir::resolve(o.storage_dir.as_deref())
            .ok()
            .map(|storage| Arc::new(SpillDir::persistent(&storage, &o.cwd, session_id)))
    } else {
        Some(Arc::new(SpillDir::temporary()))
    };
    // C001-REQ-0812: the model option wins over the `model` settings key.
    let settings_model = effective
        .model
        .as_deref()
        .map(|m| table.resolve(m).to_owned());
    // C001-REQ-0913: a resumed session keeps its recorded model unless the option sets one.
    let recorded_model = restored.as_ref().and_then(|r| r.model.clone());
    let model = table
        .model_or_default(
            o.model
                .as_deref()
                .or(recorded_model.as_deref())
                .or(settings_model.as_deref()),
        )
        .to_owned();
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
    .with_secrets(if secret.is_empty() {
        Vec::new()
    } else {
        vec![secret]
    });
    let kept: Vec<Diagnostic> = std::mem::take(
        &mut *buffered
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    for diagnostic in kept {
        diagnostics.record(diagnostic);
    }
    // C001-T-073: the project context of the start, from the files of the enabled sources
    // (C001-REQ-1107); the loader adds subdirectory context on demand (C001-REQ-1110).
    let context_loader = Arc::new(ContextLoader::new(
        &o.cwd,
        std::env::home_dir().as_deref(),
        store::dir::resolve(o.storage_dir.as_deref())
            .ok()
            .as_deref(),
        Sources {
            user: o.setting_sources.contains(&SettingSource::User),
            project: o.setting_sources.contains(&SettingSource::Project),
            local: o.setting_sources.contains(&SettingSource::Local),
        },
        diagnostics.clone(),
    ));
    let project_context = context_loader.at_start();
    // C001-REQ-0717, C001-REQ-0718: a bare deny rule removes its tool from the definitions; the
    // dispatcher keeps it, so a call of it anyway is denied by the engine (C001-TS-0726).
    let mut rules = option_rules(o, &diagnostics);
    // The rules of the settings layers, each with its layer (C001-REQ-0813, C001-REQ-0822).
    for (layer, behavior, text) in &effective.rules {
        let _ = rules.add_text(*layer, *behavior, text, &diagnostics);
    }
    let gate_diagnostics = diagnostics.clone();
    definitions.retain(|d| {
        !d["name"]
            .as_str()
            .is_some_and(|name| rules.removes_tool(name))
    });
    // C001-T-072: the system prompt of the option (C001-REQ-1101 to C001-REQ-1104, C001-REQ-1106).
    let prompt_config = match &o.system_prompt {
        Some(SystemPrompt::Custom(text)) => PromptConfig::Custom(text.clone()),
        Some(SystemPrompt::Preset { append }) => PromptConfig::Preset {
            append: append.clone(),
        },
        None => PromptConfig::Base,
    };
    let system_prompt_digest = prompt_config.digest();
    // C001-REQ-1105: a resumed session whose configuration is unchanged sends its recorded
    // prompt; a changed configuration builds a new one, recorded at the next request.
    let recorded_prompt = restored.as_ref().and_then(|r| {
        r.system_prompt
            .clone()
            .filter(|_| r.system_prompt_digest.as_deref() == Some(system_prompt_digest.as_str()))
    });
    let system_prompt_saved = recorded_prompt.is_some();
    // C001-REQ-1006: the same builder rebuilds the prompt after each compaction.
    let prompt_rebuild: oxigent_core::session::PromptRebuild = {
        let (config, cwd, shell) = (
            prompt_config.clone(),
            o.cwd.display().to_string(),
            Arc::clone(&shell),
        );
        // C001-REQ-1113: the version was looked up before the start, on the caller's runtime.
        let os_version = os_version.unwrap_or_else(|| "unknown".to_owned());
        Arc::new(move || {
            config.build(|| {
                Environment::detect(
                    cwd.clone(),
                    shell.get().ok().map(|s| s.path.clone()),
                    os_version.clone(),
                )
            })
        })
    };
    let system_prompt = recorded_prompt.unwrap_or_else(|| prompt_rebuild());
    // C001-REQ-0913, C001-REQ-0914: the recorded mode unless the option sets one; a recorded
    // bypass needs the opt-in of the resuming query, else the session starts in `default`.
    let recorded_mode = restored
        .as_ref()
        .and_then(|r| r.permission_mode.clone())
        .map(|mode| {
            if mode == PermissionMode::BypassPermissions && !o.allow_bypass_permissions {
                diagnostics.emit(
                    DiagnosticLevel::Warning,
                    Some(DiagnosticCode::SessionBypassNotRestored),
                    "the recorded permission mode bypassPermissions is not restored without \
                     allow_bypass_permissions; the session starts in default"
                        .to_owned(),
                );
                PermissionMode::Default
            } else {
                mode
            }
        });
    // C001-REQ-0702, C001-REQ-0812: the mode option, else `permissions.defaultMode`, else
    // `default`.
    let initial_mode = o
        .permission_mode
        .clone()
        .or(recorded_mode)
        .or_else(|| effective.default_mode.as_ref().map(|(_, m)| m.clone()))
        .unwrap_or(PermissionMode::Default);
    // C001-REQ-0708: a mode from a settings file is checked too (the options and the
    // programmatic layer were checked at build), so bypass as root fails whatever its source.
    oxigent_core::permission::mode::check_mode(
        &initial_mode,
        o.allow_bypass_permissions,
        oxigent_core::permission::root::running_as_root(),
    )
    .map_err(crate::client::mode_error)?;
    let mode = Arc::new(ModeState::new(
        initial_mode.clone(),
        o.allow_bypass_permissions,
    ));
    let gate_engine = engine(
        o,
        &effective,
        rules.clone(),
        Arc::clone(&mode),
        gate_diagnostics,
    );
    // The environment of the Bash tool's commands, for `CDPATH` and the repository check
    // (C001-IF-011 §5; defects D-026, D-035).
    let gate_engine = gate_engine.with_tool_env(subprocess_env.clone());
    // Windows: the Git Bash session query gives `HOME` and the mount table (C001-IF-011 §8;
    // defects D-021, D-022, D-038); it runs at the first Bash check that needs it.
    let gate_engine = if cfg!(windows) {
        gate_engine.with_session_query(Arc::new(SessionQuery::new(
            Arc::clone(&shell),
            subprocess_env.clone(),
            o.cwd.clone(),
            diagnostics.clone(),
        )))
    } else {
        gate_engine
    };
    // C001-T-066: the eight built-in tools by default, or those the tool selection names
    // (C001-REQ-0312, C001-REQ-0313); the file tools share one read state per session.
    let read_state = Arc::new(oxigent_tools::read_state::ReadState::default());
    // D-060: the remaining context of allow_large reads, published by the session.
    let context_remaining = Arc::new(std::sync::atomic::AtomicU64::new(
        oxigent_core::context::account::ContextAccount::new(table, &model, None).threshold(),
    ));
    let selected =
        |tool: crate::tool::BuiltinTool| o.tools.as_ref().is_none_or(|t| t.contains(&tool));
    if selected(crate::tool::BuiltinTool::Read) {
        let schema = oxigent_tools::read::input_schema();
        tools.push(DispatchTool {
            // allow_large reads are sized against the context space the session publishes: the
            // effective compaction threshold minus the context already used (C001-REQ-0453,
            // C001-IF-012 §3; D-060). The session sets the gauge before its first turn.
            handler: Arc::new(
                oxigent_tools::read::ReadTool::new(Arc::clone(&read_state)).with_remaining({
                    let gauge = Arc::clone(&context_remaining);
                    Arc::new(move || gauge.load(std::sync::atomic::Ordering::SeqCst))
                }),
            ),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "Read".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "Read",
            "description": oxigent_tools::read::description(),
            "input_schema": schema,
        }));
    }
    if selected(crate::tool::BuiltinTool::Write) {
        // C001-REQ-0418, C001-REQ-0419: the table's rule for the session's model; the relaxed
        // rule's dry run is the engine's decision on a Read call, without the callback.
        let dry = gate_engine.clone();
        let prior = oxigent_tools::write::PriorReadRule {
            rule: table.prior_read(&model),
            read_approved: Some(Arc::new(move |p: &std::path::Path| {
                dry.decide("Read", &json!({"file_path": p.to_string_lossy()}))
                    == oxigent_core::permission::engine::Outcome::Allow
            })),
        };
        let schema = oxigent_tools::write::input_schema();
        tools.push(DispatchTool {
            handler: Arc::new(oxigent_tools::write::WriteTool::new(
                Arc::clone(&read_state),
                prior,
            )),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "Write".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "Write",
            "description": oxigent_tools::write::description(),
            "input_schema": schema,
        }));
    }
    if selected(crate::tool::BuiltinTool::Edit) {
        // C001-REQ-0429, C001-REQ-0430: the Write tool's rule.
        let dry = gate_engine.clone();
        let prior = oxigent_tools::write::PriorReadRule {
            rule: table.prior_read(&model),
            read_approved: Some(Arc::new(move |p: &std::path::Path| {
                dry.decide("Read", &json!({"file_path": p.to_string_lossy()}))
                    == oxigent_core::permission::engine::Outcome::Allow
            })),
        };
        let schema = oxigent_tools::edit::input_schema();
        tools.push(DispatchTool {
            handler: Arc::new(oxigent_tools::edit::EditTool::new(
                Arc::clone(&read_state),
                prior,
            )),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "Edit".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "Edit",
            "description": oxigent_tools::edit::description(),
            "input_schema": schema,
        }));
    }
    // C001-REQ-0747: Glob and Grep leave out files a Read deny rule matches.
    let read_denied: oxigent_tools::glob::ReadDenied = {
        let engine = gate_engine.clone();
        Arc::new(move |p: &std::path::Path| {
            engine
                .deny_reason("Read", &json!({"file_path": p.to_string_lossy()}))
                .is_some()
        })
    };
    if selected(crate::tool::BuiltinTool::Glob) {
        let schema = oxigent_tools::glob::input_schema();
        tools.push(DispatchTool {
            handler: Arc::new(oxigent_tools::glob::GlobTool::new(Some(Arc::clone(
                &read_denied,
            )))),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "Glob".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "Glob",
            "description": oxigent_tools::glob::description(),
            "input_schema": schema,
        }));
    }
    if selected(crate::tool::BuiltinTool::Grep) {
        let schema = oxigent_tools::grep::input_schema();
        tools.push(DispatchTool {
            handler: Arc::new(oxigent_tools::grep::GrepTool::new(Some(Arc::clone(
                &read_denied,
            )))),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "Grep".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "Grep",
            "description": oxigent_tools::grep::description(),
            "input_schema": schema,
        }));
    }
    // C001-REQ-0627: the usage of WebFetch and WebSearch secondary requests counts in the run.
    let ledger = Arc::new(oxigent_core::session::ledger::SecondaryLedger::new());
    if selected(crate::tool::BuiltinTool::WebFetch) {
        // C001-T-064: page requests through the connection seam with the shared TLS roots; the
        // proxy variables only with the opt-in (C001-REQ-0628); the secondary request through
        // the session's model client with the `haiku` alias (C001-REQ-0607).
        let tls = oxigent_model::tls::client_config(oxigent_model::http::test_roots())
            .map_err(|e| build_error(BuildError::Tls(e)))?;
        let mut fetch = oxigent_tools::web_fetch::fetch::FetchConfig::direct(
            oxigent_model::net::connector(),
            tls,
            &format!("oxigent/{}", env!("CARGO_PKG_VERSION")),
        );
        if o.web_fetch_via_proxy {
            fetch = fetch
                .with_proxy_env(start_pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
                .map_err(|e| build_error(BuildError::Proxy(e)))?;
        }
        let secondary: Arc<dyn ModelClient> = client.clone();
        let schema = oxigent_tools::web_fetch::tool::input_schema();
        tools.push(DispatchTool {
            handler: Arc::new(
                oxigent_tools::web_fetch::tool::WebFetchTool::new(
                    fetch,
                    secondary,
                    table.resolve("haiku").to_owned(),
                )
                .with_ledger(Arc::clone(&ledger)),
            ),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "WebFetch".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "WebFetch",
            "description": oxigent_tools::web_fetch::tool::description(),
            "input_schema": schema,
        }));
    }
    if selected(crate::tool::BuiltinTool::WebSearch) {
        // C001-T-065: one secondary request per call to the query's current model, declaring the
        // server-side web search tool; its usage counts in the run through the ledger.
        let schema = oxigent_tools::web_search::input_schema();
        tools.push(DispatchTool {
            handler: Arc::new(oxigent_tools::web_search::WebSearchTool::new(
                client.clone(),
                Arc::clone(&ledger),
                table.model_or_default(o.model.as_deref()).to_owned(),
            )),
            schema: Arc::new(compile(&schema).map_err(|e| {
                config(
                    "tools",
                    ConfigErrorKind::InvalidInputSchema {
                        tool: "WebSearch".to_owned(),
                        reason: e.reason,
                    },
                )
            })?),
        });
        definitions.push(json!({
            "name": "WebSearch",
            "description": oxigent_tools::web_search::description(),
            "input_schema": schema,
        }));
    }
    // C001-REQ-0324: the engine grants Read on the spill directory once it exists.
    if let Some(spill) = &spill {
        let engine = gate_engine.clone();
        spill.on_create(Box::new(move |dir| engine.set_spill_dir(dir)));
    }
    // The Bash tool (C001-T-051, C001-T-053), offered like the other built-ins.
    if selected(crate::tool::BuiltinTool::Bash) {
        let schema = oxigent_tools::bash::input_schema();
        let compiled = compile(&schema).map_err(|e| {
            config(
                "tools",
                ConfigErrorKind::InvalidInputSchema {
                    tool: "Bash".to_owned(),
                    reason: e.reason,
                },
            )
        })?;
        tools.push(DispatchTool {
            handler: Arc::new(
                oxigent_tools::bash::BashTool::new(Arc::clone(&shell))
                    .with_env(subprocess_env.clone())
                    .with_spill(spill.clone())
                    .with_read_state(Arc::clone(&read_state))
                    .with_working_dirs({
                        let engine = gate_engine.clone();
                        Arc::new(move |dir: &std::path::Path| engine.inside_working_dirs(dir))
                    }),
            ),
            schema: Arc::new(compiled),
        });
        definitions.push(json!({
            "name": "Bash",
            "description": oxigent_tools::bash::description(),
            "input_schema": schema,
        }));
    }
    // C001-REQ-0717: a bare deny rule removes a built-in from the definitions as it does a custom
    // tool; the dispatcher keeps it, so a call of it is denied by the engine. The definitions go
    // in the reference order of the built-ins, then the custom tools in their given order.
    definitions.retain(|d| {
        !d["name"]
            .as_str()
            .is_some_and(|name| rules.removes_tool(name))
    });
    let rank = |d: &Value| {
        let name = d["name"].as_str().unwrap_or_default();
        oxigent_tools::descriptions::all()
            .iter()
            .position(|b| b.tool == name)
            .unwrap_or(usize::MAX)
    };
    definitions.sort_by_key(rank);
    let offered: Vec<String> = definitions
        .iter()
        .filter_map(|d| d["name"].as_str().map(str::to_owned))
        .collect();
    // C001-T-050: the key helper, run with the environment of the Bash tool's commands.
    let helper = helper_command.map(|command| {
        let helper = Arc::new(KeyHelper::new(
            command,
            match resolved.source {
                oxigent_protocol::CredentialSource::SettingsApiKeyHelper => "settings:apiKeyHelper",
                _ => "option:key_helper",
            },
            Arc::clone(&shell),
            Some(subprocess_env.clone()),
            o.cwd.clone(),
            diagnostics.clone(),
        ));
        client.set_helper(Arc::clone(&helper));
        HelperHook {
            helper,
            client: Arc::clone(&client),
            obtained: std::sync::atomic::AtomicBool::new(false),
        }
    });
    // C001-T-047: the turn-start reload, when settings files are read.
    let reload = if o.setting_sources.is_empty() {
        None
    } else {
        let start_env = start_pairs.clone();
        let host_proxy = proxy_vars(
            settings_env::host()
                .iter()
                .map(|(k, v)| (k.as_str(), v.expose())),
        );
        // The `env` option does not reach the runtime's proxy variables (C001-IF-001 §11).
        let option_proxy = BTreeMap::new();
        let file_proxy = proxy_vars(effective.env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let option_rules = [
            (RuleBehavior::Allow, &o.allowed_tools),
            (RuleBehavior::Deny, &o.disallowed_tools),
        ]
        .into_iter()
        .flat_map(|(b, texts)| texts.iter().map(move |t| (b, t.clone())))
        .collect();
        Some(ReloadHook(Arc::new(Reload {
            reloader: Reloader::new(
                settings_files(o),
                trusted,
                o.programmatic.clone(),
                option_rules,
                o.additional_directories.clone(),
                o.cwd.clone(),
                diagnostics.clone(),
            ),
            engine: gate_engine.clone(),
            client: Arc::clone(&client),
            last: Mutex::new(overlay_proxy(&[&host_proxy, &file_proxy, &option_proxy])),
            host_proxy,
            option_proxy,
            start_env,
        })))
    };
    // C001-T-067: the transcript of a persisted session, created at the first turn's setup
    // (D-017); its storage directory was resolved first, at the top of the start.
    // A resumed or continued session appends to its transcript where it was found (C001-T-068).
    let (resumed, interrupted) = match restored {
        Some(restored) => {
            let (mut resumed, interrupted) = resumed_state(restored, session_id);
            // C001-REQ-1105: a changed configuration records its new prompt.
            resumed.system_prompt_saved = system_prompt_saved;
            (Some(resumed), interrupted)
        }
        None => (None, None),
    };
    // C001-T-070: a fork's transcript is new, in the project of the recorded directory (`o.cwd`
    // here); its setup writes the copy, then the interrupted result, and the original is never
    // written (C001-REQ-0922).
    let mut fork = fork;
    let mut interrupted = interrupted;
    if let Some(fork) = fork.as_mut() {
        fork.extra.extend(interrupted.take());
    }
    let transcript = storage.map(|storage| {
        let transcript = match (&opening.found, fork) {
            (_, Some(fork)) => Transcript::new(&storage, &o.cwd, session_id).with_fork(fork),
            (Some(found), None) => Transcript::found(&storage, found),
            (None, None) => Transcript::new(&storage, &o.cwd, session_id),
        };
        Arc::new(transcript.with_mode(Arc::clone(&mode)))
    });
    // C001-REQ-0917: the interrupted result goes to a resumed session's transcript at start; a
    // failed append fails the start with `Error::Storage` naming the transcript (C001-IF-010 §1).
    if let (Some(transcript), Some(record)) = (transcript.as_deref(), interrupted) {
        transcript
            .append_now(&[record])
            .map_err(|e| Error::Storage {
                path: e.path,
                source: e.source,
            })?;
    }
    let turn_start: Option<Arc<dyn TurnStart>> = if helper.is_none() && reload.is_none() {
        None
    } else {
        Some(Arc::new(TurnHooks {
            helper: helper.map(Arc::new),
            reload,
        }))
    };
    let spec = SessionSpec {
        session_id,
        init: InitFacts {
            cwd: o.cwd.clone(),
            model,
            permission_mode: initial_mode,
            tools: offered,
            credential_source: resolved.source,
            withheld_keys: withheld_keys(&effective),
        },
        system_prompt,
        system_prompt_digest,
        project_context,
        context_loader: Some(context_loader),
        // C001-REQ-1016: the option, else the `autoCompactWindow` settings key.
        compaction_threshold: o.compaction_threshold.or(effective.auto_compact_window),
        context_remaining: Some(context_remaining),
        prompt_rebuild: Some(prompt_rebuild),
        thinking: o.thinking.map(crate::values::Thinking::runtime),
        effort: o.effort.map(crate::values::Effort::runtime),
        retry: o.retry_policy.runtime(),
        diagnostics,
        table,
        tool_definitions: definitions,
        tools,
        gate: Arc::new(gate_engine.clone()),
        partial_messages: o.include_partial_messages,
        fallback_models: o.fallback_models.clone(),
        limits: oxigent_core::session::limits::Limits {
            max_turns: o.max_turns,
            max_budget_usd: o.max_budget_usd,
        },
        turn_start,
        spill: spill.clone(),
        secondary: Some(Arc::clone(&ledger)),
        transcript,
        session_lock: opening.lock.map(Arc::new),
        resumed,
    };
    Ok(Prepared { spec, client, mode })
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
                error_kind: None,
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
    effective: &EffectiveSettings,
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
    // `permissions.additionalDirectories` of the applied layers; relative ones against the
    // primary working directory (C001-IF-007).
    for (layer, dir) in &effective.additional_directories {
        let path = cwd.join(dir);
        dirs.add(*layer, DirForms::of(&path, &cwd), case_rule_at(&path));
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
    let engine = PermissionEngine::new(EngineConfig {
        rules,
        dirs,
        diagnostics,
        blocks: OutsideBlocks {
            reads: effective.block_reads.unwrap_or(false),
            writes: effective.block_writes.unwrap_or(false),
        },
        mode,
        cwd,
        home: std::env::home_dir(),
        shell_home: shell_home(options, effective),
        callback,
    });
    // File-destination permission updates are saved under the storage directory (C001-T-046).
    match store::dir::resolve(options.storage_dir.as_deref()) {
        Ok(storage) => engine.with_storage(storage),
        Err(_) => engine,
    }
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
    load_blocking(&settings_files(options))
}

/// The files of the selected settings sources.
fn settings_files(options: &Inner) -> Vec<oxigent_core::settings::sources::SourceFile> {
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
    files(&sources, &storage, &options.cwd, saved)
}

/// The trust of the primary working directory (C001-REQ-0825 to C001-REQ-0832): decided only when
/// the `project` or `local` source is selected, in the order trust option, trust record, trust
/// handler. The handler runs on its own task, waited for here: the query start of a query that
/// reads settings files runs on a blocking thread.
fn decide_trust(
    options: &Inner,
    layers: &[(Layer, LayerSettings)],
    diagnostics: &Diagnostics,
) -> bool {
    use oxigent_core::trust::{self, HandlerAnswer, RecordRead};
    let project_files: Vec<&LayerSettings> = layers
        .iter()
        .filter(|(l, _)| matches!(l, Layer::ProjectSettings | Layer::LocalSettings))
        .map(|(_, s)| s)
        .collect();
    let selected = options
        .setting_sources
        .iter()
        .any(|s| matches!(s, SettingSource::Project | SettingSource::Local));
    if !selected {
        return false;
    }
    if let Some(trusted) = options.trust_decision {
        return trusted;
    }
    let Ok(canonical) = store::key::canonical_path(&options.cwd) else {
        return false;
    };
    let storage = store::dir::resolve(options.storage_dir.as_deref()).ok();
    let recorded = match storage.as_deref().map(trust::read_record) {
        Some(RecordRead::Paths(paths)) => paths.contains(&canonical),
        Some(RecordRead::Invalid) => {
            diagnostics.emit(
                DiagnosticLevel::Warning,
                None,
                "trust.json does not follow the trust-record format; treated as empty",
            );
            false
        }
        None => false,
    };
    let keys = trust::sensitive_keys(&project_files);
    let mut ask = |keys: &[&'static str]| -> HandlerAnswer {
        let Some(handler) = &options.trust_handler else {
            return HandlerAnswer::DoNotTrust;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return HandlerAnswer::Failed("no tokio runtime to run the trust handler".to_owned());
        };
        let request = TrustRequest::new(
            std::path::PathBuf::from(&canonical),
            keys.iter().map(|k| (*k).to_owned()).collect(),
        );
        let decision = handler.decide(request);
        match runtime.block_on(tokio::spawn(decision)) {
            Ok(Ok(TrustAnswer::TrustOnce)) => HandlerAnswer::TrustOnce,
            Ok(Ok(TrustAnswer::TrustAndRemember)) => HandlerAnswer::TrustAndRemember,
            Ok(Ok(_)) => HandlerAnswer::DoNotTrust,
            Ok(Err(error)) => HandlerAnswer::Failed(error.to_string()),
            Err(join) => HandlerAnswer::Failed(match join.try_into_panic() {
                Ok(payload) => payload
                    .downcast_ref::<&str>()
                    .map(|s| (*s).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "the trust handler panicked".to_owned()),
                Err(_) => "the trust handler was cancelled".to_owned(),
            }),
        }
    };
    let handler: Option<trust::AskHandler<'_>> = if options.trust_handler.is_some() {
        Some(&mut ask)
    } else {
        None
    };
    let decision = trust::decide(None, recorded, &keys, handler);
    match &decision.by {
        trust::Decided::Handler(HandlerAnswer::Failed(error)) => diagnostics.emit(
            DiagnosticLevel::Warning,
            Some(DiagnosticCode::TrustHandlerFailed),
            format!("trust handler failed; folder treated as not trusted: {error}"),
        ),
        trust::Decided::Handler(HandlerAnswer::TrustAndRemember) => {
            let saved = storage
                .as_deref()
                .map_or(Err(std::io::Error::other("no storage directory")), |s| {
                    trust::remember(s, &canonical)
                });
            if let Err(error) = saved {
                // A failed save only warns; the folder stays trusted for this query.
                diagnostics.emit(
                    DiagnosticLevel::Warning,
                    None,
                    format!("could not save the trust decision to trust.json: {error}"),
                );
            }
        }
        _ => {}
    }
    decision.trusted
}

/// The names of the withheld sensitive keys, each once, in the order of C001-REQ-0823
/// (C001-REQ-0833).
fn withheld_keys(effective: &EffectiveSettings) -> Vec<String> {
    oxigent_core::trust::SENSITIVE_KEYS
        .iter()
        .filter(|key| effective.withheld.iter().any(|w| w.key == **key))
        .map(|key| (*key).to_owned())
        .collect()
}

/// What the HTTP model client is built from.
#[derive(Clone)]
struct ClientInputs {
    base_url: Option<String>,
    pairs: Vec<(String, String)>,
    credential: ModelCredential,
    header_timeout: std::time::Duration,
}

impl ClientInputs {
    fn build(&self) -> Result<HttpModelClient, BuildError> {
        let pairs: Vec<(&str, &str)> = self
            .pairs
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let mut settings = HttpSettings::from_environment(
            self.base_url.as_deref(),
            &pairs,
            self.credential.clone(),
        )?;
        settings.header_timeout = self.header_timeout;
        HttpModelClient::new(settings)
    }
}

/// A model client that a turn-start reload or a key-helper run replaces (C001-T-047,
/// C001-T-050, C001-ADR-001 point 4). With a key helper, a request answered with HTTP 401 or 403
/// reruns the helper and is resent with the new key, at most twice, without a retry message
/// (C001-REQ-0208); a failed rerun leaves the failure in place.
struct SwappableClient {
    current: std::sync::RwLock<Arc<dyn ModelClient>>,
    inputs: Mutex<ClientInputs>,
    helper: std::sync::OnceLock<Arc<KeyHelper>>,
}

impl SwappableClient {
    fn new(inputs: ClientInputs) -> Result<Self, BuildError> {
        let client = inputs.build()?;
        Ok(Self {
            current: std::sync::RwLock::new(Arc::new(client)),
            inputs: Mutex::new(inputs),
            helper: std::sync::OnceLock::new(),
        })
    }

    fn set_helper(&self, helper: Arc<KeyHelper>) {
        let _ = self.helper.set(helper);
    }

    fn get(&self) -> Arc<dyn ModelClient> {
        Arc::clone(
            &self
                .current
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Rebuilds the client from its inputs changed by `change`; on an error nothing changes.
    fn rebuild(&self, change: impl FnOnce(&mut ClientInputs)) -> Result<(), BuildError> {
        let mut inputs = self
            .inputs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut next = inputs.clone();
        change(&mut next);
        let client = next.build()?;
        *inputs = next;
        *self
            .current
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(client);
        Ok(())
    }

    fn use_key(&self, key: &RuntimeSecret) -> Result<(), String> {
        self.rebuild(|inputs| inputs.credential = ModelCredential::ApiKey(key.expose().to_owned()))
            .map_err(|e| e.to_string())
    }
}

impl ModelClient for SwappableClient {
    fn send(
        &self,
        request: oxigent_model::seam::ModelRequest,
        cancel: tokio_util::sync::CancellationToken,
    ) -> BoxFuture<'_, Result<oxigent_model::seam::EventStream, oxigent_model::seam::ModelFailure>>
    {
        Box::pin(async move {
            let mut refreshes = 0;
            loop {
                let result = self.get().send(request.clone(), cancel.clone()).await;
                let rejected = matches!(
                    &result,
                    Err(failure) if failure.class() == oxigent_model::seam::FailureClass::CredentialRejected
                );
                let Some(helper) = self.helper.get() else {
                    return result;
                };
                if !rejected || refreshes >= oxigent_core::credential::helper::REFRESHES {
                    return result;
                }
                refreshes += 1;
                match helper.run_once(&cancel).await {
                    Ok(key) if self.use_key(&key).is_ok() => {}
                    _ => return result,
                }
            }
        })
    }
}

/// The key helper at a turn's start: run until it gives a key, [`ATTEMPTS`] tries per turn
/// (C001-REQ-0207, C001-REQ-0210).
///
/// [`ATTEMPTS`]: oxigent_core::credential::helper::ATTEMPTS
struct HelperHook {
    helper: Arc<KeyHelper>,
    client: Arc<SwappableClient>,
    obtained: std::sync::atomic::AtomicBool,
}

impl HelperHook {
    /// Obtains the key under a child of the turn's token `cancel`, so that an interrupt of the
    /// turn or a cancel of the query or session stops the run (C001-REQ-0243; C001-T-145).
    async fn run(&self, cancel: &tokio_util::sync::CancellationToken) -> Result<(), String> {
        if self.obtained.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        let key = self.helper.obtain(&cancel.child_token()).await?;
        self.client.use_key(&key)?;
        self.obtained
            .store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}

/// The turn-start work of a session: the key helper, then the settings reload.
struct TurnHooks {
    helper: Option<Arc<HelperHook>>,
    reload: Option<ReloadHook>,
}

impl TurnStart for TurnHooks {
    fn turn_start(
        &self,
        first: bool,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> BoxFuture<'static, Result<(), String>> {
        let helper = self.helper.clone();
        let reload = self.reload.as_ref().map(|r| r.turn_start(first, cancel));
        let cancel = cancel.clone();
        Box::pin(async move {
            if let Some(helper) = helper {
                helper.run(&cancel).await?;
            }
            match reload {
                Some(reload) => reload.await,
                None => Ok(()),
            }
        })
    }
}

/// The six proxy variables among `vars`, names compared by the session-environment rule
/// (C001-T-136).
fn proxy_vars<'a>(vars: impl Iterator<Item = (&'a str, &'a str)>) -> BTreeMap<String, String> {
    vars.filter(|(k, _)| is_proxy_variable(k))
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}

/// `pairs` without the proxy variables, every case variant on Windows included.
fn without_proxy(pairs: &[(String, String)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .filter(|(k, _)| !is_proxy_variable(k))
        .cloned()
        .collect()
}

/// `layers` overlaid in order, later ones winning per variable: a later entry removes every
/// earlier entry of the same variable under `settings_env::same` before it is added.
fn overlay_proxy(layers: &[&BTreeMap<String, String>]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for layer in layers {
        for (k, v) in *layer {
            out.retain(|existing: &String, _| !settings_env::same(existing, k));
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// The turn-start reload of a query that reads settings files (C001-REQ-0834 to C001-REQ-0836,
/// C001-REQ-0240): the rules and directories go to the engine; the proxy variables, merged over
/// the host values read at query start (and under the `env` option), are checked and the model
/// client rebuilt when they changed. A rejected proxy value fails that turn, naming the variable.
struct Reload {
    reloader: Reloader,
    engine: PermissionEngine,
    client: Arc<SwappableClient>,
    host_proxy: BTreeMap<String, String>,
    option_proxy: BTreeMap<String, String>,
    last: Mutex<BTreeMap<String, String>>,
    start_env: Vec<(String, String)>,
}

impl Reload {
    fn run(&self) -> Result<(), String> {
        let reloaded = self.reloader.reload();
        self.engine.reload(reloaded.rules, reloaded.dirs);
        let merged = overlay_proxy(&[&self.host_proxy, &reloaded.proxy, &self.option_proxy]);
        let mut last = self
            .last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *last == merged {
            return Ok(());
        }
        let mut pairs = without_proxy(&self.start_env);
        pairs.extend(merged.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.client
            .rebuild(|inputs| inputs.pairs = pairs)
            .map_err(|e| match e {
                BuildError::Proxy(proxy) => proxy.to_string(),
                other => other.to_string(),
            })?;
        *last = merged;
        Ok(())
    }
}

/// The session's handle on the reload.
struct ReloadHook(Arc<Reload>);

impl TurnStart for ReloadHook {
    fn turn_start(
        &self,
        first: bool,
        _cancel: &tokio_util::sync::CancellationToken,
    ) -> BoxFuture<'static, Result<(), String>> {
        if first {
            // The query start read the files just now.
            return Box::pin(std::future::ready(Ok(())));
        }
        let reload = Arc::clone(&self.0);
        // The reload reads files: on a blocking thread.
        Box::pin(async move {
            tokio::task::spawn_blocking(move || reload.run())
                .await
                .unwrap_or_else(|_| Err("the settings reload failed".to_owned()))
        })
    }
}

#[cfg(test)]
mod tests {
    //! C001-TS-0948 (`@unit`): no home directory and no storage-directory option at start.
    //! `prepare_with` is the Resolving step of the session start (state-machines.md §5); it sends
    //! no model request, so the mocked model client of the scenario receives none.

    use super::*;

    fn options(persistence: bool, resume: Option<&str>) -> Options {
        let mut builder = Options::builder()
            .cwd(std::env::temp_dir())
            .api_key("sk-ant-test")
            .base_url("http://127.0.0.1:9")
            .env("ANTHROPIC_AUTH_TOKEN", "")
            .persist_session(persistence);
        if let Some(id) = resume {
            builder = builder.resume(id);
        }
        builder.build().expect("options")
    }

    fn assert_no_home_error(result: Result<Prepared, Error>) {
        let Err(error) = result else {
            panic!("the start did not fail");
        };
        assert_eq!(error.code(), "ERR-STO-001");
        assert_eq!(
            error.to_string(),
            "cannot use ~/.oxigent: no home directory"
        );
        let Error::Storage { path, source } = error else {
            panic!("not Error::Storage: {error:?}");
        };
        assert_eq!(path, std::path::PathBuf::from("~/.oxigent"));
        assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    fn ts_0948_new_session_without_a_home_directory_fails_with_error_storage() {
        assert_no_home_error(prepare_with(&options(true, None), || None, None));
    }

    #[test]
    fn ts_0948_resume_of_a_valid_uuid_without_a_home_directory_fails_with_error_storage() {
        assert_no_home_error(prepare_with(
            &options(true, Some("3f2b9c1e-8a4d-4c6b-9e7f-0a1b2c3d4e5f")),
            || None,
            None,
        ));
    }

    #[test]
    fn ts_0948_persistence_off_without_a_home_directory_does_not_fail() {
        assert!(prepare_with(&options(false, None), || None, None).is_ok());
    }

    // C001-T-136: the turn-start proxy merge follows the name rule of the session environment
    // (case-insensitive on Windows, letter for letter elsewhere; C001-IF-014 §2).

    const A: &str = "http://a.example:1";
    const B: &str = "http://b.example:2";
    const C: &str = "http://c.example:3";

    fn layer(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        proxy_vars(pairs.iter().copied())
    }

    fn entries(map: &BTreeMap<String, String>) -> Vec<(&str, &str)> {
        map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
    }

    fn proxy_of(map: &BTreeMap<String, String>, url: &str) -> Option<String> {
        oxigent_model::proxy::ProxyRules::evaluate(map)
            .expect("valid values")
            .proxy_for(&url.parse().expect("url"))
            .map(ToString::to_string)
    }

    /// Host `lower` = A under reloaded `upper` = B, and reloaded `lower` = A under option
    /// `upper` = B: one entry `upper` = B on Windows; both entries elsewhere.
    fn later_upper_case_entry(lower: &str, upper: &str) -> Vec<BTreeMap<String, String>> {
        let empty = BTreeMap::new();
        let merges = [
            overlay_proxy(&[&layer(&[(lower, A)]), &layer(&[(upper, B)]), &empty]),
            overlay_proxy(&[&empty, &layer(&[(lower, A)]), &layer(&[(upper, B)])]),
        ];
        for merged in &merges {
            if cfg!(windows) {
                assert_eq!(entries(merged), [(upper, B)], "{lower}/{upper}");
            } else {
                assert_eq!(entries(merged), [(upper, B), (lower, A)], "{lower}/{upper}");
            }
        }
        merges.into()
    }

    #[test]
    fn proxy_merge_https_proxy_in_both_cases() {
        for merged in later_upper_case_entry("https_proxy", "HTTPS_PROXY") {
            let expected = if cfg!(windows) { B } else { A };
            assert_eq!(
                proxy_of(&merged, "https://api.example/").as_deref(),
                Some(format!("{expected}/").as_str())
            );
        }
    }

    #[test]
    fn proxy_merge_http_proxy_in_both_cases() {
        for merged in later_upper_case_entry("http_proxy", "HTTP_PROXY") {
            let expected = if cfg!(windows) { B } else { A };
            assert_eq!(
                proxy_of(&merged, "http://api.example/").as_deref(),
                Some(format!("{expected}/").as_str())
            );
        }
    }

    #[test]
    fn proxy_merge_no_proxy_in_both_cases() {
        later_upper_case_entry("no_proxy", "NO_PROXY");
    }

    /// Q-mixedcaseproxy-01: a reloaded `Http_Proxy` = C replaces a host `http_proxy` = A on
    /// Windows and is not read; elsewhere both entries stay and A is read.
    #[test]
    fn proxy_merge_mixed_case_name() {
        let reloaded = BTreeMap::from([("Http_Proxy".to_owned(), C.to_owned())]);
        let merged = overlay_proxy(&[&layer(&[("http_proxy", A)]), &reloaded, &BTreeMap::new()]);
        if cfg!(windows) {
            assert_eq!(entries(&merged), [("Http_Proxy", C)]);
            assert_eq!(proxy_of(&merged, "http://api.example/"), None);
        } else {
            assert_eq!(entries(&merged), [("Http_Proxy", C), ("http_proxy", A)]);
            assert_eq!(
                proxy_of(&merged, "http://api.example/").as_deref(),
                Some(format!("{A}/").as_str())
            );
        }
    }

    /// The proxy entries of a layer are selected by the same rule: `Http_Proxy` names the
    /// variable `http_proxy` on Windows only.
    #[test]
    fn proxy_vars_selects_case_variants_on_windows_only() {
        let selected = layer(&[("Http_Proxy", C), ("PATH", "x")]);
        if cfg!(windows) {
            assert_eq!(entries(&selected), [("Http_Proxy", C)]);
        } else {
            assert!(selected.is_empty());
        }
    }

    /// The start-environment filter of the reload drops every case variant of a proxy name.
    #[test]
    fn start_environment_filter_drops_case_variants_on_windows() {
        let start = vec![
            ("Http_Proxy".to_owned(), A.to_owned()),
            ("http_proxy".to_owned(), A.to_owned()),
            ("PATH".to_owned(), "x".to_owned()),
        ];
        let kept: Vec<String> = without_proxy(&start).into_iter().map(|(k, _)| k).collect();
        if cfg!(windows) {
            assert_eq!(kept, ["PATH"]);
        } else {
            assert_eq!(kept, ["Http_Proxy", "PATH"]);
        }
    }
}
