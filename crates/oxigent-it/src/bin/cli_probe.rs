//! Echo probe of the CLI harness self-test (C001-T-077, C001-TC-078), from the C001-T-103 spike.
//!
//! On start it prints `READY stdin_is_terminal=<bool> stdout_is_terminal=<bool>
//! stderr_is_terminal=<bool>` (one line) on standard output and `STDERR:READY` on standard error. Then, for each input line:
//!
//! - `cwd` prints `CWD:<current directory>`;
//! - `env <NAME>` prints `ENV:<NAME>=<value>`, or `ENV:<NAME> unset`;
//! - `stderr <text>` prints `ERR:<text>` on standard error;
//! - `exit <code>` exits with that status;
//! - any other line prints `GOT:<line>`.
//!
//! Every interrupt and termination it receives is reported as `EVENT:<name>` (SIGINT and SIGTERM
//! on Unix, CTRL_C and CTRL_BREAK on Windows) without exiting. It prints `EOF` and exits 0 at the
//! end of its input, and prints `TIMEOUT` and exits 3 after 60 s.

// Test infrastructure: a probe that cannot install its handlers may panic (C001-T-018).
#![allow(clippy::expect_used)]

use std::io::{IsTerminal, Write};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

fn say_err(line: &str) {
    let mut err = std::io::stderr().lock();
    let _ = writeln!(err, "{line}");
    let _ = err.flush();
}

fn answer(line: &str) {
    if line == "cwd" {
        let cwd = std::env::current_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|e| format!("<error: {e}>"));
        say(&format!("CWD:{cwd}"));
    } else if let Some(name) = line.strip_prefix("env ") {
        match std::env::var_os(name) {
            Some(value) => say(&format!("ENV:{name}={}", value.to_string_lossy())),
            None => say(&format!("ENV:{name} unset")),
        }
    } else if let Some(text) = line.strip_prefix("stderr ") {
        say_err(&format!("ERR:{text}"));
    } else if let Some(code) = line.strip_prefix("exit ") {
        std::process::exit(code.trim().parse().unwrap_or(1));
    } else {
        say(&format!("GOT:{line}"));
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    #[cfg(unix)]
    let (mut first, mut second) = {
        use tokio::signal::unix::{SignalKind, signal};
        (
            signal(SignalKind::interrupt()).expect("SIGINT handler"),
            signal(SignalKind::terminate()).expect("SIGTERM handler"),
        )
    };
    #[cfg(windows)]
    let (mut first, mut second) = {
        use tokio::signal::windows::{ctrl_break, ctrl_c};
        (
            ctrl_c().expect("CTRL_C handler"),
            ctrl_break().expect("CTRL_BREAK handler"),
        )
    };
    let (first_name, second_name) = if cfg!(windows) {
        ("CTRL_C", "CTRL_BREAK")
    } else {
        ("SIGINT", "SIGTERM")
    };

    // The handlers are installed before READY, so an event sent after READY is never lost.
    say(&format!(
        "READY stdin_is_terminal={} stdout_is_terminal={} stderr_is_terminal={}",
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
        std::io::stderr().is_terminal()
    ));
    say_err("STDERR:READY");

    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let deadline = tokio::time::sleep(Duration::from_secs(60));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            line = lines.next_line() => match line {
                Ok(Some(l)) => answer(l.trim_end()),
                Ok(None) => { say("EOF"); break; }
                Err(e) => { say(&format!("READ_ERROR:{e}")); break; }
            },
            _ = first.recv() => say(&format!("EVENT:{first_name}")),
            _ = second.recv() => say(&format!("EVENT:{second_name}")),
            _ = &mut deadline => { say("TIMEOUT"); std::process::exit(3); }
        }
    }
}
