//! The `oxigent` command-line app (C001-COMP-015), built on the `oxigent` facade (C001-IF-004).

mod args;
mod help;

use std::io::{IsTerminal, Read, Write};
use std::process::ExitCode;

use args::{CliArgs, Command, Detail, UsageError};

/// Exit status of a usage error (C001-IF-004 "Exit codes").
const USAGE_ERROR: u8 = 2;

/// Piped input limit (C001-REQ-1238); one byte more is read to tell "more" from "exactly".
const STDIN_LIMIT: u64 = 10_485_760;

fn write_out(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

fn write_err(text: &str) {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(text.as_bytes());
    let _ = err.flush();
}

fn usage_error(error: &UsageError) -> ExitCode {
    write_err(&error.message());
    ExitCode::from(USAGE_ERROR)
}

/// The usage checks that need I/O, run right after the parse step and before any SDK call
/// (C001-ADR-007 rule 2): the working directory exists; `--interactive` and a missing prompt
/// need a terminal, or text, on standard input (ERR-CLI-005). Returns the piped prompt, if any.
fn check_environment(args: &CliArgs) -> Result<Option<Vec<u8>>, UsageError> {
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
    if args.prompt.is_some() || terminal {
        return Ok(None);
    }
    let mut piped = Vec::new();
    // A read error counts as no text: the run cannot get a prompt either way.
    let _ = stdin.lock().take(STDIN_LIMIT + 1).read_to_end(&mut piped);
    if String::from_utf8_lossy(&piped).trim().is_empty() {
        return Err(UsageError::NoPromptOnStdin);
    }
    Ok(Some(piped))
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
    let _piped = match check_environment(&args) {
        Ok(piped) => piped,
        Err(error) => return usage_error(&error),
    };
    // The single-turn run and the line-based conversation come with C001-T-079 and C001-T-080.
    ExitCode::SUCCESS
}
