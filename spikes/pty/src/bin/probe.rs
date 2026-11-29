//! Probe child: echoes each input line as `GOT:<line>` and reports every interrupt and
//! termination it receives as `EVENT:<name>`, without exiting on them. Exits on end of input or
//! after 30 s.

use std::io::{IsTerminal, Write};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    say(&format!(
        "READY stdin_is_terminal={} stdout_is_terminal={}",
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal()
    ));
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let deadline = tokio::time::sleep(Duration::from_secs(30));
    tokio::pin!(deadline);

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

    loop {
        tokio::select! {
            line = lines.next_line() => match line {
                Ok(Some(l)) => say(&format!("GOT:{}", l.trim_end())),
                Ok(None) => { say("EOF"); break; }
                Err(e) => { say(&format!("READ_ERROR:{e}")); break; }
            },
            _ = first.recv() => say(&format!("EVENT:{first_name}")),
            _ = second.recv() => say(&format!("EVENT:{second_name}")),
            _ = &mut deadline => { say("TIMEOUT"); break; }
        }
    }
}
