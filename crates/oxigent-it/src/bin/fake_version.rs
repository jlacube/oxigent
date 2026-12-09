//! A stand-in for the OS-version lookup's program in C001-TC-125 (C001-TS-1139, C001-TS-1141,
//! C001-TS-1142; C001-T-072): run through the lookup seam in place of `cmd` or `sw_vers`.
//!
//! Arguments, all optional: `--log <path>` appends one line per start (and, with
//! `--wait-first-only`, waits only when the file held no line before); `--out <text>` is written to
//! standard output, raw; `--wait-ms <n>` waits after writing; `--code <n>` is the exit status.

use std::io::Write;
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let mut first = true;
    if let Some(log) = value("--log") {
        first = std::fs::read_to_string(&log)
            .map(|t| t.lines().count() == 0)
            .unwrap_or(true);
        let logged = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .and_then(|mut file| writeln!(file, "start"));
        if logged.is_err() {
            // The scenario then fails on the log's line count.
            std::process::exit(90);
        }
    }
    if let Some(out) = value("--out") {
        let out = out
            .replace("\\r", "\r")
            .replace("\\n", "\n")
            .replace("\\t", "\t");
        let mut stdout = std::io::stdout();
        if stdout
            .write_all(out.as_bytes())
            .and_then(|()| stdout.flush())
            .is_err()
        {
            std::process::exit(91);
        }
    }
    let wait_first_only = args.iter().any(|a| a == "--wait-first-only");
    if let Some(ms) = value("--wait-ms").and_then(|m| m.parse::<u64>().ok())
        && (first || !wait_first_only)
    {
        std::thread::sleep(Duration::from_millis(ms));
    }
    let code = value("--code")
        .and_then(|c| c.parse::<i32>().ok())
        .unwrap_or(0);
    std::process::exit(code);
}
