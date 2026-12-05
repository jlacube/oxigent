//! The recording Git Bash wrapper of C001-TC-113 (C001-T-134; `60-test-plan.md`, row C001-TC-113):
//! named by the Git Bash path option, it appends each start with its arguments to a log file and
//! runs the real Git Bash, or, in its other modes, fails or answers the session query
//! (C001-IF-011 §8 "Git Bash paths without a drive" item 3).
//!
//! Environment (the session passes the `env` option to the shells it starts):
//! - `OXI_GBR_BASH`: the real Git Bash (required);
//! - `OXI_GBR_LOG`: a file each start is appended to, its arguments separated by U+001F;
//! - `OXI_GBR_QUERY`: `fail` exits with status 1 for the session query; `answer:<file>` writes the
//!   bytes of `<file>` to standard output for it and exits with status 0.
//!
//! The session query is the start whose `-c` script reads `/proc/mounts`.

use std::io::Write;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(log) = std::env::var("OXI_GBR_LOG")
        && let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
    {
        let _ = writeln!(file, "{}", args.join("\u{1f}"));
    }
    let query =
        args.iter().any(|a| a == "--noprofile") && args.iter().any(|a| a.contains("/proc/mounts"));
    if query {
        match std::env::var("OXI_GBR_QUERY").ok().as_deref() {
            Some("fail") => return ExitCode::from(1),
            Some(mode) if mode.starts_with("answer:") => {
                let Ok(bytes) = std::fs::read(&mode["answer:".len()..]) else {
                    return ExitCode::from(2);
                };
                let mut out = std::io::stdout();
                return if out.write_all(&bytes).and_then(|()| out.flush()).is_ok() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(2)
                };
            }
            _ => {}
        }
    }
    let Ok(bash) = std::env::var("OXI_GBR_BASH") else {
        return ExitCode::from(2);
    };
    match Command::new(bash).args(&args).status() {
        Ok(status) => status
            .code()
            .and_then(|c| u8::try_from(c).ok())
            .map_or(ExitCode::from(1), ExitCode::from),
        Err(_) => ExitCode::from(2),
    }
}
