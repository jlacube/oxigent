//! The standard-output wrapper of the `pty` capture mode of the CLI harness (C001-T-083,
//! C001-TC-085; CAP-12 acceptance preamble, "with a terminal").
//!
//! Usage: `cli-capture [--stderr <file>] [--stdin-text <file>] <stdout-file> <program>
//! [arguments…]`. It starts `program` with its standard output redirected to `stdout-file`;
//! standard input and standard error stay on the wrapper's own, the pseudo terminal, unless the
//! mixed-mode options of C001-T-143 move them: `--stderr` sends standard error to a file,
//! `--stdin-text` makes standard input a pipe holding a file's text. It quotes nothing, so any
//! argument reaches the program unchanged.
//!
//! - Linux and macOS: the wrapper replaces itself with the program (`exec`), so the interrupt and
//!   the termination reach the program directly and the exit status is the program's.
//! - Windows: the wrapper waits for the program and exits with its exit code. A console control
//!   event goes to every process of the console, so the wrapper listens for CTRL_C and CTRL_BREAK
//!   and ignores them, and the program alone decides what they do. Its handler is a routine, not
//!   the "ignore" flag, so the program does not inherit the flag (C001-ADR-011 rule 5). No
//!   wrapper shell exists, so no shell prompt such as "Terminate batch job" can appear.
//!
//! It exits 125 when its arguments are missing or the program cannot start.

// Test infrastructure (C001-T-018).
#![allow(clippy::expect_used)]

use std::ffi::OsString;
use std::fs::File;
use std::process::Command;

fn fail(message: &str) -> ! {
    eprintln!("cli-capture: {message}");
    std::process::exit(125)
}

fn main() {
    let mut args = std::env::args_os().skip(1).peekable();
    // The mixed modes of C001-T-143, before the stdout file:
    // `--stderr <file>`: standard error to that file (standard input stays on the terminal);
    // `--stdin-text <file>`: standard input a pipe that holds the file's text and then ends.
    let mut stderr_file = None;
    let mut stdin_text = None;
    while let Some(flag) = args.next_if(|a| a == "--stderr" || a == "--stdin-text") {
        let Some(value) = args.next() else {
            fail("a value is required after --stderr and --stdin-text")
        };
        if flag == "--stderr" {
            stderr_file = Some(value);
        } else {
            stdin_text = Some(value);
        }
    }
    let (Some(file), Some(program)) = (args.next(), args.next()) else {
        fail(
            "usage: cli-capture [--stderr <file>] [--stdin-text <file>] <stdout-file> <program> [arguments...]",
        )
    };
    let rest: Vec<OsString> = args.collect();
    let stdout = File::create(&file).unwrap_or_else(|e| fail(&format!("create the file: {e}")));
    let mut command = Command::new(&program);
    command.args(&rest).stdout(stdout);
    if let Some(path) = stderr_file {
        let stderr = File::create(&path).unwrap_or_else(|e| fail(&format!("create the file: {e}")));
        command.stderr(stderr);
    }
    if let Some(path) = stdin_text {
        let text = std::fs::read(&path).unwrap_or_else(|e| fail(&format!("read the input: {e}")));
        // A real pipe: the text is written and the write end closed before the program starts,
        // so the program reads the text and then the end of its input. The texts are short,
        // well inside a pipe's buffer.
        let (reader, mut writer) =
            std::io::pipe().unwrap_or_else(|e| fail(&format!("create the pipe: {e}")));
        std::io::Write::write_all(&mut writer, &text)
            .unwrap_or_else(|e| fail(&format!("write the input: {e}")));
        drop(writer);
        command.stdin(reader);
    }
    run(command)
}

#[cfg(unix)]
fn run(mut command: Command) -> ! {
    use std::os::unix::process::CommandExt;
    let error = command.exec();
    fail(&format!("start the program: {error}"))
}

#[cfg(windows)]
fn run(mut command: Command) -> ! {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the wrapper's runtime");
    let code = runtime.block_on(async move {
        use tokio::signal::windows::{ctrl_break, ctrl_c};
        // Installed before the program starts, so no event can end the wrapper first.
        let mut interrupt = ctrl_c().expect("CTRL_C handler");
        let mut termination = ctrl_break().expect("CTRL_BREAK handler");
        let mut child = command
            .spawn()
            .unwrap_or_else(|e| fail(&format!("start the program: {e}")));
        let mut waiter = tokio::task::spawn_blocking(move || child.wait());
        loop {
            tokio::select! {
                status = &mut waiter => {
                    let status = status
                        .expect("the wait task")
                        .unwrap_or_else(|e| fail(&format!("wait for the program: {e}")));
                    break status.code().unwrap_or(125);
                }
                _ = interrupt.recv() => {}
                _ = termination.recv() => {}
            }
        }
    });
    std::process::exit(code)
}
