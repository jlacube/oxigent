//! The `oxigent` command-line app (C001-COMP-015), built on the `oxigent` facade (C001-IF-004).

mod args;
mod conversation;
mod escape;
mod help;
mod input;
mod output;
mod prompts;
mod run;
mod signals;
mod stdin;
mod terminal;

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use args::{CliArgs, Command, Detail, UsageError};
use escape::StderrText;
use output::control_tracker::ControlTracker;

/// Exit status of a usage error (C001-IF-004 "Exit codes").
const USAGE_ERROR: u8 = 2;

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

/// `error: <Display text> (<code>)` of an SDK error (ERR-CLI-003), the text escaped.
fn sdk_error(error: &oxigent::Error) -> StderrText {
    let mut text = StderrText::fixed("error: ");
    text.push_value(&error.to_string());
    text.push_fixed(" (");
    text.push_fixed(error.code());
    text.push_fixed(")\n");
    text
}

/// The usage checks that need I/O, run right after the parse step and before any SDK call
/// (C001-ADR-007 rule 2): the working directory exists; `--interactive` and a missing prompt
/// need a terminal, or text, on standard input (ERR-CLI-005). Returns what a non-terminal
/// standard input held (C001-T-080), `None` for a terminal.
fn check_environment(args: &CliArgs) -> Result<Option<stdin::Piped>, UsageError> {
    if let Some(dir) = &args.cwd
        && !dir.is_dir()
    {
        return Err(UsageError::InvalidValue {
            flag: args::CWD,
            value: dir.display().to_string(),
            detail: Detail::Reason("no such directory".to_owned()),
        });
    }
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

/// Sets the permission handler of a run (C001-T-085): the approval prompt reading from `lines`
/// when standard input and standard error are terminals, otherwise the denial
/// (C001-REQ-1233). `lines` is `None` when standard input is no terminal.
fn with_permission_handler(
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
    builder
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
        let options = with_permission_handler(
            run::builder(args, &env),
            args,
            Some(lines.clone()),
            state,
            &tracker,
        )?;
        let mut session = conversation::ClientSession::connect(options).await?;
        let mut signals = signals::Signals::install();
        let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
        let mut writers = conversation::Writers {
            format: args.output_format,
            out: &mut out,
            err: &mut err,
            state,
            tracker: &mut tracker,
        };
        Ok::<_, oxigent::Error>(
            conversation::converse(
                &mut session,
                &mut lines,
                &mut signals,
                args.prompt.clone(),
                &mut writers,
            )
            .await,
        )
    });
    let err = &mut std::io::stderr().lock();
    let code = match end {
        Ok(conversation::End::Closed) => ExitCode::SUCCESS,
        Ok(conversation::End::Failed(error)) | Err(error) => {
            write_err_to(err, &sdk_error(&error));
            ExitCode::from(SDK_ERROR)
        }
        Ok(conversation::End::NoResult) => {
            write_err_to(
                err,
                &StderrText::fixed("error: the run ended without a result\n"),
            );
            ExitCode::from(FAILED_RUN)
        }
        Ok(conversation::End::Terminated) => ExitCode::from(TERMINATED),
    };
    let _ = terminal::write_restore(tracker.armed(), state, err);
    code
}

/// Exit status of a failed run (C001-IF-004 "Exit codes").
const FAILED_RUN: u8 = 1;

/// Exit status of a single-turn run interrupted with Ctrl+C (C001-REQ-1239).
const INTERRUPTED: u8 = 130;

/// Exit status after a termination signal (C001-REQ-1234).
const TERMINATED: u8 = 143;

/// Exit status of an SDK error before or during a run (ERR-CLI-003).
const SDK_ERROR: u8 = 3;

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
        let options =
            with_permission_handler(run::builder(args, &env), args, lines, state, &tracker)?;
        // Each line is written and flushed as its message arrives (C001-REQ-1207).
        let mut signals = signals::Signals::install();
        run::single_turn(options, prompt, &mut signals, |message| {
            if let Some(text) = output::render(format, message) {
                emit(&text, &mut tracker, &mut std::io::stdout().lock());
            }
        })
        .await
    });
    finish(outcome, &tracker, state, &mut std::io::stderr().lock())
}

/// The exit write point of a single-turn run: the outcome's standard-error line, then, before
/// the app exits whatever its exit code, the restore sequence once standard output has received
/// a control character, while standard error interprets control sequences (C001-IF-004
/// "Terminal state", item 3; C001-REQ-1248).
fn finish(
    outcome: Result<run::Turn, oxigent::Error>,
    tracker: &ControlTracker,
    state: terminal::StderrState,
    err: &mut impl Write,
) -> ExitCode {
    let code = exit_of(outcome, err);
    let _ = terminal::write_restore(tracker.armed(), state, err);
    code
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

/// The exit status of a run's outcome, with its standard-error line.
fn exit_of(outcome: Result<run::Turn, oxigent::Error>, err: &mut impl Write) -> ExitCode {
    let outcome = match outcome {
        // A termination exits 143 and an interrupt 130, whatever the result (C001-IF-004
        // "Exit codes").
        Ok(run::Turn {
            signal: Some(signals::Signal::Termination),
            ..
        }) => return ExitCode::from(TERMINATED),
        Ok(run::Turn {
            signal: Some(signals::Signal::Interrupt),
            ..
        }) => return ExitCode::from(INTERRUPTED),
        Ok(turn) => Ok(turn.result),
        Err(error) => Err(error),
    };
    match outcome {
        Ok(Some(result)) => {
            // The error report of an error result comes with C001-T-087.
            if result.is_error {
                ExitCode::from(FAILED_RUN)
            } else {
                ExitCode::SUCCESS
            }
        }
        Ok(None) => {
            write_err_to(
                err,
                &StderrText::fixed("error: the run ended without a result\n"),
            );
            ExitCode::from(FAILED_RUN)
        }
        Err(error) => {
            write_err_to(err, &sdk_error(&error));
            ExitCode::from(SDK_ERROR)
        }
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
}
