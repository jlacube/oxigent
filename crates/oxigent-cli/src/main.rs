//! The `oxigent` command-line app (C001-COMP-015), built on the `oxigent` facade (C001-IF-004).

mod args;
mod conversation;
mod diagnostics;
mod escape;
mod exit;
mod help;
mod input;
mod output;
mod prompts;
mod resume;
mod run;
mod sessions;
mod signals;
mod stdin;
mod terminal;

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use args::{CliArgs, Command, Detail, UsageError};
use conversation::Session as _;
use escape::StderrText;
use exit::{SDK_ERROR, USAGE_ERROR, finish, sdk_error};
use output::control_tracker::ControlTracker;

fn write_out(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

/// The app's standard-output path: the control-character tracker sees the text, then it is
/// written and flushed (C001-REQ-1207, C001-REQ-1248).
fn emit(text: &str, tracker: &mut ControlTracker, out: &mut impl Write) {
    tracker.observe(text);
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

/// The only writer of standard error: it takes fixed texts and escaped values, never a raw
/// value (C001-REQ-1242, C001-T-082).
fn write_err(text: &StderrText) {
    write_err_to(&mut std::io::stderr().lock(), text);
}

/// [`write_err`] on `err`, standard error or a test's capture.
fn write_err_to(err: &mut impl Write, text: &StderrText) {
    let _ = err.write_all(text.as_str().as_bytes());
    let _ = err.flush();
}

fn usage_error(error: &UsageError) -> ExitCode {
    write_err(&error.text());
    ExitCode::from(USAGE_ERROR)
}

/// The `-C` check (C001-REQ-1226, C001-REQ-1267): a path that does not exist or is not a
/// directory is a usage error, for a run and for `--list-sessions` alike.
fn check_cwd(args: &CliArgs) -> Result<(), UsageError> {
    match &args.cwd {
        Some(dir) if !dir.is_dir() => Err(UsageError::InvalidValue {
            flag: args::CWD,
            value: dir.display().to_string(),
            detail: Detail::Reason("no such directory".to_owned()),
        }),
        _ => Ok(()),
    }
}

/// `--list-sessions` (C001-T-142): after the parse step and the `-C` check, before standard
/// input is touched and before any run routing; no `Client` is created.
fn list_sessions(args: &CliArgs) -> ExitCode {
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(code) => return code,
    };
    let code = runtime.block_on(async {
        let mut signals = signals::Signals::install();
        sessions::listing(
            sessions::options(args.cwd.as_deref()),
            args.output_format,
            oxigent::list_sessions,
            &mut signals,
            &mut std::io::stdout(),
            &mut std::io::stderr(),
        )
        .await
    });
    ExitCode::from(code)
}

/// The usage checks that need I/O, run right after the parse step and before any SDK call
/// (C001-ADR-007 rule 2): the working directory exists; `--interactive` and a missing prompt
/// need a terminal, or text, on standard input (ERR-CLI-005). Returns what a non-terminal
/// standard input held (C001-T-080), `None` for a terminal.
fn check_environment(args: &CliArgs) -> Result<Option<stdin::Piped>, UsageError> {
    check_cwd(args)?;
    let stdin = std::io::stdin();
    let terminal = stdin.is_terminal();
    if args.interactive && !terminal {
        return Err(UsageError::InteractiveNeedsTerminal);
    }
    if terminal {
        return Ok(None);
    }
    // A read error counts as no text.
    let piped = stdin::read(stdin.lock()).unwrap_or(stdin::Piped::Blank);
    if args.prompt.is_none() && piped == stdin::Piped::Blank {
        return Err(UsageError::NoPromptOnStdin);
    }
    Ok(Some(piped))
}

/// `error: standard input exceeds 10 MiB` (ERR-CLI-004), exit 3 before any model request.
fn too_large() -> ExitCode {
    write_err(&StderrText::fixed("error: standard input exceeds 10 MiB\n"));
    ExitCode::from(SDK_ERROR)
}

fn main() -> ExitCode {
    let args = match args::parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => {
            write_out(help::HELP);
            return ExitCode::SUCCESS;
        }
        Ok(Command::Version) => {
            write_out(&help::version());
            return ExitCode::SUCCESS;
        }
        Ok(Command::Run(args)) => args,
        Err(error) => return usage_error(&error),
    };
    // C001-IF-004 "Session list" item 3: standard input is never read for a listing.
    if args.list_sessions {
        if let Err(error) = check_cwd(&args) {
            return usage_error(&error);
        }
        return list_sessions(&args);
    }
    let (piped, terminal) = match check_environment(&args) {
        Ok(Some(stdin::Piped::TooLarge)) => return too_large(),
        Ok(Some(stdin::Piped::Text(text))) => (Some(text), false),
        Ok(Some(stdin::Piped::Blank)) => (None, false),
        Ok(None) => (None, true),
        Err(error) => return usage_error(&error),
    };
    // A terminal on standard input without a prompt argument, or with `--interactive`: the
    // line-based conversation (C001-REQ-1209, C001-REQ-1210).
    if terminal && (args.prompt.is_none() || args.interactive) {
        return line_based(&args);
    }
    let Some(prompt) = stdin::prompt(piped, args.prompt.clone()) else {
        return ExitCode::SUCCESS;
    };
    single_turn(&args, prompt, terminal)
}

/// Sets the handlers of a run and builds its options: the diagnostics sink on standard error
/// (C001-T-087, C001-REQ-1232), the trust handler (C001-T-086) and the permission handler
/// (C001-T-085). When standard input and standard error are terminals they prompt, reading from
/// `lines`; otherwise trust is refused (C001-REQ-1220) and calls are denied (C001-REQ-1233).
/// `lines` is `None` when standard input is no terminal.
fn with_handlers(
    builder: oxigent::OptionsBuilder,
    args: &CliArgs,
    lines: Option<conversation::SharedLines<input::LineReader>>,
    state: terminal::StderrState,
    tracker: &ControlTracker,
) -> Result<oxigent::Options, oxigent::Error> {
    let io = lines.filter(|_| state.is_terminal).map(|lines| {
        std::sync::Arc::new(prompts::PromptIo::new(
            lines,
            std::io::stderr(),
            state,
            tracker.clone(),
        ))
    });
    let places = prompts::permission::Places {
        cwd: args
            .cwd
            .clone()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default(),
        home: std::env::home_dir(),
    };
    // One prompt at a time, approval and trust alike: both handlers share `io`.
    builder
        .diagnostics(diagnostics::Diagnostics::new(std::io::stderr()))
        .trust_handler(prompts::trust::handler(io.clone()))
        .can_use_tool(prompts::permission::handler(io, places))
        .build()
}

/// The app's own multi-thread runtime; on failure the exit status of the error.
fn runtime() -> Result<tokio::runtime::Runtime, ExitCode> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| {
            let mut text = StderrText::fixed("error: cannot start the runtime: ");
            text.push_value(&e.to_string());
            text.push_fixed("\n");
            write_err(&text);
            ExitCode::from(SDK_ERROR)
        })
}

/// The line-based conversation (C001-T-084), its exit status and, before the app exits, the
/// restore sequence once standard output has received a control character (C001-IF-004
/// "Terminal state", item 3).
fn line_based(args: &CliArgs) -> ExitCode {
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(code) => return code,
    };
    let env = run::AppEnv::from_process();
    let state = terminal::StderrState::of_process();
    let mut tracker = ControlTracker::default();
    let end = runtime.block_on(async {
        let mut lines = conversation::SharedLines::new(input::LineReader::stdin());
        let options = with_handlers(
            run::builder(args, &env),
            args,
            Some(lines.clone()),
            state,
            &tracker,
        )?;
        // The resume display (C001-T-143): after the connect, before the first turn or input
        // line; standard input is a terminal on this route.
        let resumed = args.continue_session || args.resume.is_some();
        let show_display = resume::wanted(
            resumed,
            args.output_format == args::OutputFormat::Text,
            true,
            state.is_terminal,
        );
        // The options the conversation was started with: the resume display and the read-back
        // check of the session line (C001-T-144) use them after the connect.
        let started_with = options.clone();
        let mut session = conversation::ClientSession::connect(options).await?;
        let id = session.session_id();
        if show_display {
            resume::display(&started_with, &id, &mut std::io::stderr()).await;
        }
        let mut signals = signals::Signals::install();
        let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
        let mut writers = conversation::Writers {
            format: args.output_format,
            out: &mut out,
            err: &mut err,
            state,
            tracker: &mut tracker,
        };
        let end = conversation::converse(
            &mut session,
            &mut lines,
            &mut signals,
            args.prompt.clone(),
            &mut writers,
        )
        .await;
        // Every end of the conversation goes to the end routine: error line, read-back check,
        // restore sequence, session line (C001-IF-004 "Session line", "Order at the end").
        let ending = conversation::Ending {
            id,
            resumed,
            options: &started_with,
        };
        let code = conversation::end_conversation(
            end,
            &ending,
            tracker.armed(),
            state,
            &mut std::io::stderr().lock(),
        )
        .await;
        Ok::<_, oxigent::Error>(code)
    });
    match end {
        Ok(code) => ExitCode::from(code),
        // A failed start (C001-TS-1376): its error line, exit 3 and the restore when due; no
        // read-back check and no session line.
        Err(error) => {
            let err = &mut std::io::stderr().lock();
            write_err_to(err, &sdk_error(&error));
            let _ = terminal::write_restore(tracker.armed(), state, err);
            ExitCode::from(SDK_ERROR)
        }
    }
}

/// The single-turn run on the app's own multi-thread runtime (C001-T-079). With a terminal on
/// standard input, the line reader serves the answers of the approval prompts.
fn single_turn(args: &CliArgs, prompt: String, stdin_terminal: bool) -> ExitCode {
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(code) => return code,
    };
    let env = run::AppEnv::from_process();
    let format = args.output_format;
    let state = terminal::StderrState::of_process();
    let mut tracker = ControlTracker::default();
    let outcome = runtime.block_on(async {
        let lines =
            stdin_terminal.then(|| conversation::SharedLines::new(input::LineReader::stdin()));
        let options = with_handlers(run::builder(args, &env), args, lines, state, &tracker)?;
        // Each line is written and flushed as its message arrives (C001-REQ-1207); an
        // informational message is also a warning on standard error (C001-REQ-1232).
        let mut signals = signals::Signals::install();
        let show = resume::wanted(
            args.continue_session || args.resume.is_some(),
            format == args::OutputFormat::Text,
            stdin_terminal,
            state.is_terminal,
        );
        run::single_turn(options, prompt, &mut signals, show, |message| {
            if let Some(text) = output::render(format, message) {
                emit(&text, &mut tracker, &mut std::io::stdout().lock());
            }
            if let Some(notice) = diagnostics::notice(message) {
                write_err(&notice);
            }
        })
        .await
    });
    finish(outcome, &tracker, state, &mut std::io::stderr().lock())
}

/// Windows checks (4) and (5) of the note under C001-TS-1332 for the write before exit with
/// status 0 (C001-T-083; D-044, Q-ts1331windows-01, Q-restorewindows-01; C001-DOD-037): each a
/// fresh run of the app's standard-output path and its exit write point, with the terminal check
/// of standard error and the console-mode query result injected and standard error captured.
#[cfg(all(test, windows))]
mod win_restore_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use super::*;
    use args::OutputFormat;
    use terminal::{ModeQuery, RESTORE, StderrState};
    use test_support::result;

    /// One fresh single-turn run ending with status 0: the result written through the app's
    /// standard-output path in `text` format, then the exit write point. Returns the exit status,
    /// standard output and the captured standard error.
    fn run(text: &str, mode: ModeQuery) -> (ExitCode, String, String) {
        let message = result(text);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut tracker = ControlTracker::default();
        if let Some(rendered) = output::render(OutputFormat::Text, &message) {
            emit(&rendered, &mut tracker, &mut out);
        }
        let oxigent::Message::Result(result) = message else {
            panic!("not a result")
        };
        let state = StderrState {
            is_terminal: true,
            mode,
        };
        let turn = run::Turn {
            result: Some(result),
            signal: None,
        };
        let code = finish(Ok(turn), &tracker, state, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    /// The rows of C001-TS-1331: the character and whether it triggers the restore sequence.
    const ROWS: [(char, usize); 10] = [
        ('\u{a}', 0),
        ('\u{9}', 0),
        ('\u{8}', 1),
        ('\u{b}', 1),
        ('\u{d}', 1),
        ('\u{1f}', 1),
        ('\u{7f}', 1),
        ('\u{9f}', 1),
        ('\u{a0}', 0),
        ('\u{202e}', 0),
    ];

    fn check_4(mode: ModeQuery, interprets: bool) {
        let mut failed = Vec::new();
        for (c, count) in ROWS {
            let text = format!("A{c}B");
            let (code, out, err) = run(&text, mode);
            let expected = if interprets { count } else { 0 };
            let seen = err.matches(RESTORE).count();
            if code != ExitCode::SUCCESS || out != format!("{text}\n") || seen != expected {
                failed.push(format!(
                    "{c:?}: exit {code:?}, stdout {out:?}, restore {seen} time(s), expected {expected}: {err:?}"
                ));
            }
        }
        assert!(failed.is_empty(), "{mode:?}:\n{}", failed.join("\n"));
    }

    #[test]
    fn win_restore_check_4_query_failed_on_a_terminal_handle() {
        check_4(ModeQuery::Failed, true);
    }

    #[test]
    fn win_restore_check_4_virtual_terminal_processing_on() {
        check_4(ModeQuery::VirtualTerminal, true);
    }

    #[test]
    fn win_restore_check_4_virtual_terminal_processing_off() {
        check_4(ModeQuery::NoVirtualTerminal, false);
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_0() {
        let (code, out, err) = run("A\u{1b}[8mB", ModeQuery::VirtualTerminal);
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(out, "A\u{1b}[8mB\n");
        assert_eq!(
            err, RESTORE,
            "exactly once, and nothing else on standard error"
        );
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_0_plain() {
        let (code, out, err) = run("Plain.", ModeQuery::VirtualTerminal);
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(out, "Plain.\n");
        assert_eq!(err, "", "no restore sequence");
    }
}

/// Messages shared by the unit tests.
#[cfg(test)]
mod test_support {
    #![allow(clippy::unwrap_used)] // test code (C001-T-018)

    /// A success result message with `text`.
    pub(crate) fn result(text: &str) -> oxigent::Message {
        oxigent::Message::from_json(serde_json::json!({
            "type": "result", "subtype": "success",
            "uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
            "session_id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            "is_error": false, "terminal_reason": "completed", "result": text,
            "duration_ms": 1, "duration_api_ms": 1, "num_turns": 1,
            "usage": {"input_tokens": 1, "output_tokens": 1, "cache_read_input_tokens": 0,
                      "cache_creation_input_tokens": 0, "web_search_requests": 0},
            "model_usage": {}, "total_cost_usd": 0.0,
            "permission_denials": [], "user_message_uuids": []
        }))
        .unwrap()
    }

    /// The `success`-shaped `api_error` result of a failed request, holding `text`
    /// (C001-REQ-0225). Used by the Windows checks.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(crate) fn error_result(text: &str) -> oxigent::Message {
        oxigent::Message::from_json(serde_json::json!({
            "type": "result", "subtype": "success",
            "uuid": "1f8fad5b-d9cb-469f-a165-70867728950e",
            "session_id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            "is_error": true, "terminal_reason": "api_error", "result": text,
            "duration_ms": 1, "duration_api_ms": 1, "num_turns": 1,
            "usage": {"input_tokens": 1, "output_tokens": 1, "cache_read_input_tokens": 0,
                      "cache_creation_input_tokens": 0, "web_search_requests": 0},
            "model_usage": {}, "total_cost_usd": 0.0,
            "permission_denials": [], "user_message_uuids": []
        }))
        .unwrap()
    }
}
