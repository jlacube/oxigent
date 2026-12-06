//! The single-turn run (C001-T-079; C001-IF-004 "Commands"): the options from the command line
//! and the app's environment variables, one turn on a [`Client`], and its result.

use std::ffi::OsString;

use futures_util::StreamExt;
use oxigent::{
    Client, Error, Message, Options, OptionsBuilder, ResultMessage, SettingSource, SystemPrompt,
};

use crate::args::CliArgs;

/// The app's own environment variables (C001-IF-004 "Environment").
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppEnv {
    /// `OXIGENT_GIT_BASH_PATH` when non-empty, on Windows only (C001-REQ-1241).
    pub git_bash_path: Option<OsString>,
    /// `OXIGENT_WEBFETCH_PROXY` is non-empty (C001-REQ-1247).
    pub webfetch_proxy: bool,
}

impl AppEnv {
    /// Reads the variables from the process environment. Only the app's environment counts: a
    /// settings file's `env` key never gives the proxy opt-in (C001-TS-1323).
    pub fn from_process() -> Self {
        let non_empty = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
        Self {
            git_bash_path: if cfg!(windows) {
                non_empty("OXIGENT_GIT_BASH_PATH")
            } else {
                None
            },
            webfetch_proxy: non_empty("OXIGENT_WEBFETCH_PROXY").is_some(),
        }
    }
}

/// The SDK options builder of a run: the preset system prompt (C001-REQ-1203), the user, project
/// and local settings sources (C001-REQ-1204, C001-REQ-0810), the app's variables, and every
/// flag value unchanged. The app adds its permission handler (C001-T-085) and builds it, which
/// runs the option checks of C001-IF-001 §3.
pub fn builder(args: &CliArgs, env: &AppEnv) -> OptionsBuilder {
    let mut builder = Options::builder()
        .system_prompt(SystemPrompt::preset())
        .setting_sources([
            SettingSource::User,
            SettingSource::Project,
            SettingSource::Local,
        ])
        .web_fetch_via_proxy(env.webfetch_proxy)
        .allow_bypass_permissions(args.allow_bypass_permissions)
        .allowed_tools(args.allowed_tools.iter().cloned())
        .disallowed_tools(args.disallowed_tools.iter().cloned());
    if let Some(model) = &args.model {
        builder = builder.model(model);
    }
    if let Some(mode) = &args.permission_mode {
        builder = builder.permission_mode(mode.clone());
    }
    if let Some(turns) = args.max_turns {
        builder = builder.max_turns(turns);
    }
    if let Some(dir) = &args.cwd {
        builder = builder.cwd(dir);
    }
    if let Some(path) = &env.git_bash_path {
        builder = builder.git_bash_path(path);
    }
    builder
}

/// Runs `prompt` as one turn, hands every message to `on_message` in production order, and
/// returns the result message; `None` when the stream ended without one.
///
/// # Errors
///
/// An SDK error at the start (missing credential, configuration, storage) or in the stream.
pub async fn single_turn(
    options: Options,
    prompt: String,
    mut on_message: impl FnMut(&Message),
) -> Result<Option<ResultMessage>, Error> {
    let (client, mut stream) = Client::connect(options).await?;
    client.send(prompt).await?;
    let mut result = None;
    while let Some(item) = stream.next().await {
        let message = item?;
        on_message(&message);
        if let Message::Result(message) = message {
            result = Some(message);
            break;
        }
    }
    // The turn is over; a failure to close changes nothing the user sees.
    let _ = client.close().await;
    Ok(result)
}
