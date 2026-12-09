//! `console-check.exe`, the helper program of the Windows console checks (C001-ADR-014 rule 4;
//! CAP-05 `acceptance.md`, "Console checks"). One executable, three roles:
//!
//! - **probe** (`console-check <ms>`): prints `pid=<its ID> console=<IDs attached to its console,
//!   comma-separated, or none>`, waits `<ms>` milliseconds, exits with status 0;
//! - **reader** (`console-check list`): prints the IDs attached to its console without its own,
//!   comma-separated, or `none`;
//! - **Git Bash wrapper** (the file name is `bash.exe`; C001-TS-07546): for the start that runs the
//!   session query's fixed script, it appends `wrapper=<its ID>` to the log `OXI_WRAP_LOG`, starts
//!   the probe `OXI_WRAP_PROBE` with the argument `OXI_WRAP_WAIT_MS`, its probe line appended to
//!   the log, and waits for it; then, for every start, it runs the real Git Bash
//!   `OXI_WRAP_REAL_BASH` with the same arguments, environment and standard streams and exits
//!   with its status.
//!
//! On other systems the program prints that it is Windows-only and exits with status 2.

#[cfg(windows)]
mod console;

use std::process::ExitCode;

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("console-check is a Windows-only program");
    ExitCode::from(2)
}

#[cfg(windows)]
fn main() -> ExitCode {
    roles::main()
}

#[cfg(windows)]
mod roles {
    use std::ffi::OsString;
    use std::io::Write;
    use std::process::{Command, ExitCode, Stdio};
    use std::time::Duration;

    use crate::console;

    /// The fixed script of the session query (C001-IF-011 §8, item 3), as
    /// `crates/oxigent-core/src/permission/gitbash.rs` › `QUERY` holds it.
    const QUERY: &str = r#"if [ "${HOME+set}" = set ]; then printf 'H%s\0' "$HOME"; else printf 'U\0'; fi; while IFS= read -r l || [ -n "$l" ]; do printf '%s\n' "$l"; done < /proc/mounts"#;

    /// `a,b,c`, or `none` for no console or an empty list.
    fn list_text(ids: Option<&[u32]>) -> String {
        match ids {
            Some(ids) if !ids.is_empty() => {
                ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
            }
            _ => "none".to_owned(),
        }
    }

    pub fn main() -> ExitCode {
        let args: Vec<OsString> = std::env::args_os().skip(1).collect();
        let name = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
        if name.as_deref() == Some("bash.exe") {
            return wrapper(&args);
        }
        match args.as_slice() {
            [one] if one == "list" => reader(),
            [one] => match one.to_str().and_then(|s| s.parse::<u64>().ok()) {
                Some(ms) => probe(ms),
                None => usage(),
            },
            _ => usage(),
        }
    }

    fn usage() -> ExitCode {
        eprintln!("usage: console-check <ms> | console-check list");
        ExitCode::from(2)
    }

    fn probe(ms: u64) -> ExitCode {
        let ids = console::attached();
        let line = format!(
            "pid={} console={}\n",
            std::process::id(),
            list_text(ids.as_deref())
        );
        let mut out = std::io::stdout().lock();
        if out
            .write_all(line.as_bytes())
            .and_then(|()| out.flush())
            .is_err()
        {
            return ExitCode::from(1);
        }
        drop(out);
        std::thread::sleep(Duration::from_millis(ms));
        ExitCode::SUCCESS
    }

    fn reader() -> ExitCode {
        let own = std::process::id();
        let ids: Option<Vec<u32>> =
            console::attached().map(|all| all.into_iter().filter(|id| *id != own).collect());
        println!("{}", list_text(ids.as_deref()));
        ExitCode::SUCCESS
    }

    fn env(name: &str) -> Option<OsString> {
        std::env::var_os(name).filter(|v| !v.is_empty())
    }

    fn wrapper(args: &[OsString]) -> ExitCode {
        let Some(real) = env("OXI_WRAP_REAL_BASH") else {
            eprintln!("console-check wrapper: OXI_WRAP_REAL_BASH is not set");
            return ExitCode::from(127);
        };
        if args.last().is_some_and(|a| a == QUERY)
            && let Err(e) = probe_into_log()
        {
            eprintln!("console-check wrapper: {e}");
            return ExitCode::from(127);
        }
        match Command::new(real).args(args).status() {
            Ok(status) => {
                let code = status.code().unwrap_or(1);
                ExitCode::from(u8::try_from(code & 0xff).unwrap_or(1))
            }
            Err(e) => {
                eprintln!("console-check wrapper: cannot start Git Bash: {e}");
                ExitCode::from(127)
            }
        }
    }

    /// Appends `wrapper=<ID>` to the log, then runs the probe with its line appended to the log.
    fn probe_into_log() -> std::io::Result<()> {
        let missing = |name: &str| std::io::Error::other(format!("{name} is not set"));
        let log = env("OXI_WRAP_LOG").ok_or_else(|| missing("OXI_WRAP_LOG"))?;
        let probe = env("OXI_WRAP_PROBE").ok_or_else(|| missing("OXI_WRAP_PROBE"))?;
        let wait = env("OXI_WRAP_WAIT_MS").ok_or_else(|| missing("OXI_WRAP_WAIT_MS"))?;
        let open = || {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log)
        };
        writeln!(open()?, "wrapper={}", std::process::id())?;
        Command::new(probe)
            .arg(wait)
            .stdin(Stdio::null())
            .stdout(open()?)
            .status()?;
        Ok(())
    }
}
