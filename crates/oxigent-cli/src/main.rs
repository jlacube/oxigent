//! The `oxigent` command-line app (C001-COMP-015), built on the `oxigent` facade (C001-IF-004).

mod args;
mod escape;
mod help;
mod output;
mod run;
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

/// The only writer of standard error: it takes fixed texts and escaped values, never a raw
/// value (C001-REQ-1242, C001-T-082).
fn write_err(text: &StderrText) {
    let mut err = std::io::stderr().lock();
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
    let piped = match check_environment(&args) {
        Ok(Some(stdin::Piped::TooLarge)) => return too_large(),
        Ok(Some(stdin::Piped::Text(text))) => Some(text),
        Ok(Some(stdin::Piped::Blank) | None) => None,
        Err(error) => return usage_error(&error),
    };
    // Without a prompt and with a terminal, the line-based conversation comes with C001-T-084.
    let Some(prompt) = stdin::prompt(piped, args.prompt.clone()) else {
        return ExitCode::SUCCESS;
    };
    single_turn(&args, prompt)
}

/// Exit status of a failed run (C001-IF-004 "Exit codes").
const FAILED_RUN: u8 = 1;

/// Exit status of an SDK error before or during a run (ERR-CLI-003).
const SDK_ERROR: u8 = 3;

/// The single-turn run on the app's own multi-thread runtime (C001-T-079).
fn single_turn(args: &CliArgs, prompt: String) -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            let mut text = StderrText::fixed("error: cannot start the runtime: ");
            text.push_value(&e.to_string());
            text.push_fixed("\n");
            write_err(&text);
            return ExitCode::from(SDK_ERROR);
        }
    };
    let env = run::AppEnv::from_process();
    let format = args.output_format;
    let mut tracker = ControlTracker::default();
    let outcome = runtime.block_on(async {
        let options = run::options(args, &env)?;
        // Each line is written and flushed as its message arrives (C001-REQ-1207).
        run::single_turn(options, prompt, |message| {
            if let Some(text) = output::render(format, message) {
                tracker.observe(&text);
                write_out(&text);
            }
        })
        .await
    });
    let code = exit_of(outcome);
    restore_terminal(&tracker);
    code
}

/// Before the app exits, whatever its exit code: the restore sequence on standard error once
/// standard output has received a control character, while standard error interprets control
/// sequences (C001-IF-004 "Terminal state", item 3; C001-REQ-1248).
fn restore_terminal(tracker: &ControlTracker) {
    if tracker.armed() && terminal::stderr_interprets() {
        write_err(&StderrText::fixed(terminal::RESTORE));
    }
}

/// The exit status of a run's outcome, with its standard-error line.
fn exit_of(outcome: Result<Option<oxigent::ResultMessage>, oxigent::Error>) -> ExitCode {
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
            write_err(&StderrText::fixed(
                "error: the run ended without a result\n",
            ));
            ExitCode::from(FAILED_RUN)
        }
        Err(error) => {
            write_err(&sdk_error(&error));
            ExitCode::from(SDK_ERROR)
        }
    }
}
