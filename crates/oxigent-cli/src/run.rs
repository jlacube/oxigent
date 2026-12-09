//! The single-turn run (C001-T-079; C001-IF-004 "Commands"): the options from the command line
//! and the app's environment variables, one turn on a [`Client`], and its result.

use std::ffi::OsString;

use futures_util::StreamExt;
use oxigent::{
    Client, Error, Message, Options, OptionsBuilder, ResultMessage, SettingSource, SystemPrompt,
};

use crate::args::CliArgs;
use crate::signals::{Signal, SignalSource};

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
/// and local settings sources (C001-REQ-1204, C001-REQ-0810), the app's variables, the session
/// flags (C001-REQ-1227, C001-REQ-1228), and every flag value unchanged. The app adds its permission handler (C001-T-085) and builds it, which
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
        .disallowed_tools(args.disallowed_tools.iter().cloned())
        // `--continue` fails when the folder has no session (C001-REQ-1229, C001-REQ-0928).
        .continue_session(args.continue_session)
        .require_existing_session(args.continue_session);
    if let Some(id) = &args.resume {
        builder = builder.resume(id);
    }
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

/// How a single-turn run ended.
#[derive(Debug)]
pub struct Turn {
    /// The result message; `None` when the stream ended without one.
    pub result: Option<ResultMessage>,
    /// The signal that ended or interrupted the turn (C001-T-088): an interrupt exits 130, a
    /// termination 143.
    pub signal: Option<Signal>,
}

/// Runs `prompt` as one turn and hands every message to `on_message` in production order. An
/// interrupt interrupts the turn, which still yields its result (C001-REQ-1239); a termination
/// cancels the query and the stream then ends (C001-REQ-1234).
///
/// # Errors
///
/// An SDK error at the start (missing credential, configuration, storage) or in the stream.
pub async fn single_turn(
    options: Options,
    prompt: String,
    signals: &mut impl SignalSource,
    show_resume_display: bool,
    mut on_message: impl FnMut(&Message),
) -> Result<Turn, Error> {
    // The resume display (C001-T-143) reads the session with the run's options, after the
    // connect (its warnings and any trust prompt) and before the turn is sent; a failed connect
    // writes none.
    let display_options = show_resume_display.then(|| options.clone());
    let (client, mut stream) = Client::connect(options).await?;
    if let Some(options) = &display_options {
        crate::resume::display(options, &client.session_id(), &mut std::io::stderr()).await;
    }
    client.send(prompt).await?;
    let mut turn = Turn {
        result: None,
        signal: None,
    };
    loop {
        tokio::select! {
            biased;
            item = stream.next() => {
                let Some(item) = item else { break };
                let message = match item {
                    Ok(message) => message,
                    // After a termination the run exits 143 whatever the stream reports.
                    Err(_) if turn.signal == Some(Signal::Termination) => break,
                    Err(e) => return Err(e),
                };
                on_message(&message);
                if let Message::Result(message) = message {
                    turn.result = Some(message);
                    break;
                }
            }
            signal = signals.next(), if turn.signal != Some(Signal::Termination) => {
                match signal {
                    Signal::Interrupt => {
                        turn.signal.get_or_insert(Signal::Interrupt);
                        // The interrupted turn's result arrives through the stream.
                        let client = client.clone();
                        tokio::spawn(async move {
                            let _ = client.interrupt().await;
                        });
                    }
                    Signal::Termination => {
                        turn.signal = Some(Signal::Termination);
                        client.cancel();
                    }
                }
            }
        }
    }
    if turn.signal != Some(Signal::Termination) {
        // The turn is over; a failure to close changes nothing the user sees.
        let _ = client.close().await;
    }
    Ok(turn)
}
