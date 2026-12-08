//! Test support of the Windows console checks (C001-T-146; CAP-05 `acceptance.md`, "Console
//! checks"; `60-test-plan.md` §4.9, §5; C001-ADR-014 rule 5).
//!
//! - [`helper`] builds the helper program `tools/console-check` once per test process, from the
//!   repository root, with the cargo of the test run, into `target/console-check`; a failed build
//!   or a missing executable fails the test, never skips it.
//! - `runtime_process` (Windows only) starts the runtime test process: this test binary re-run with an exact
//!   test-name filter and [`CHILD`] set, with `CREATE_NEW_CONSOLE` ("the runtime process has a
//!   console") or `DETACHED_PROCESS` ("has no console") through std's safe `creation_flags`.
//!   Neither process calls a Windows console function.
//! - [`read_list`] runs the console-list reader in the runtime process, so it inherits the
//!   runtime's console; [`Reads`] reads it every 100 ms while a call runs.
//! - [`probe_lines`] parses probe lines; [`holds_none`] is the rule of the checks.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Set in the runtime test process: the child role.
pub const CHILD: &str = "OXI_CONSOLE_CHILD";

/// Whether this process is the runtime test process.
#[must_use]
pub fn is_child() -> bool {
    std::env::var_os(CHILD).is_some()
}

/// The repository root: `CARGO_MANIFEST_DIR/../..`.
#[must_use]
pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The helper program `console-check.exe`, built once per test process.
///
/// # Panics
///
/// When the build fails or the executable is missing.
#[must_use]
pub fn helper() -> PathBuf {
    static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let root = repository_root();
            let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
            let status = Command::new(cargo)
                .current_dir(&root)
                .args([
                    "build",
                    "--locked",
                    "--release",
                    "--manifest-path",
                    "tools/console-check/Cargo.toml",
                    "--target-dir",
                    "target/console-check",
                ])
                .status()
                .map_err(|e| format!("cannot run cargo: {e}"))?;
            if !status.success() {
                return Err(format!("building tools/console-check failed: {status}"));
            }
            let exe = root.join("target/console-check/release/console-check.exe");
            std::fs::canonicalize(&exe)
                .map_err(|e| format!("{} is missing after the build: {e}", exe.display()))
        })
        .clone()
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The Git Bash drive form of a Windows path (`C:\a\b` → `/c/a/b`).
///
/// # Panics
///
/// When the path holds a space or has no drive letter.
#[must_use]
pub fn drive_form(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let text = text.strip_prefix("//?/").unwrap_or(&text).to_owned();
    assert!(!text.contains(' '), "a path with a space: {text}");
    let mut chars = text.chars();
    let drive = chars.next().expect("a drive letter").to_ascii_lowercase();
    let rest: String = chars.collect();
    let rest = rest.strip_prefix(':').expect("a drive letter and a colon");
    format!("/{drive}{rest}")
}

/// The console of the runtime test process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Console {
    /// `CREATE_NEW_CONSOLE`: a console of its own.
    New,
    /// `DETACHED_PROCESS`: no console.
    None,
}

/// Starts the runtime test process for `test` (an exact name in this test binary) with `console`
/// and waits for it; returns its exit status and its output.
///
/// # Panics
///
/// When the process cannot start.
#[cfg(windows)]
#[must_use]
pub fn runtime_process(test: &str, console: Console) -> (bool, String) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    let flags = match console {
        Console::New => CREATE_NEW_CONSOLE,
        Console::None => DETACHED_PROCESS,
    };
    let out = Command::new(std::env::current_exe().expect("the test binary"))
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .creation_flags(flags)
        .output()
        .expect("start the runtime test process");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success() && text.contains("1 passed"), text)
}

/// The runtime's console list: the reader's output, `None` when the runtime has no console.
///
/// # Panics
///
/// When the reader cannot run or prints no list.
#[must_use]
pub fn read_list(helper: &Path) -> Option<Vec<u32>> {
    let out = Command::new(helper)
        .arg("list")
        .output()
        .expect("run the console-list reader");
    let text = String::from_utf8_lossy(&out.stdout);
    parse_ids(text.trim())
}

fn parse_ids(text: &str) -> Option<Vec<u32>> {
    if text == "none" {
        return None;
    }
    Some(
        text.split(',')
            .filter_map(|t| t.trim().parse().ok())
            .collect(),
    )
}

/// One probe line: the probe's process ID and the IDs attached to its console.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    /// The probe's process ID.
    pub pid: u32,
    /// The IDs attached to its console; `None` when it has no console.
    pub console: Option<Vec<u32>>,
}

/// Every probe line of `text`.
#[must_use]
pub fn probe_lines(text: &str) -> Vec<Probe> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let rest = l.strip_prefix("pid=")?;
            let (pid, console) = rest.split_once(" console=")?;
            Some(Probe {
                pid: pid.parse().ok()?,
                console: parse_ids(console.trim()),
            })
        })
        .collect()
}

/// The rule of the checks: `list` holds none of the tree's known IDs.
#[must_use]
pub fn holds_none(list: Option<&[u32]>, ids: &[u32]) -> bool {
    list.is_none_or(|list| !ids.iter().any(|id| list.contains(id)))
}

/// Reads of the runtime's console list, every 100 ms, until dropped.
pub struct Reads {
    lists: Arc<Mutex<Vec<Option<Vec<u32>>>>>,
    stop: Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Reads {
    /// Starts reading with `helper`.
    #[must_use]
    pub fn start(helper: &Path) -> Self {
        let lists: Arc<Mutex<Vec<Option<Vec<u32>>>>> = Arc::default();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let thread = {
            let (lists, stop, helper) = (Arc::clone(&lists), Arc::clone(&stop), helper.to_owned());
            std::thread::spawn(move || {
                while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                    let list = read_list(&helper);
                    lists.lock().expect("reads").push(list);
                    std::thread::sleep(Duration::from_millis(100));
                }
            })
        };
        Self {
            lists,
            stop,
            thread: Some(thread),
        }
    }

    /// Stops reading; returns every list read.
    ///
    /// # Panics
    ///
    /// When the reading thread panicked.
    #[must_use]
    pub fn finish(mut self) -> Vec<Option<Vec<u32>>> {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            t.join().expect("the reading thread");
        }
        std::mem::take(&mut *self.lists.lock().expect("reads"))
    }
}

impl Drop for Reads {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Asserts that every list of `reads` holds none of `ids`, and that there was at least one read.
///
/// # Panics
///
/// When a list holds one of `ids`, or nothing was read.
pub fn assert_reads_hold_none(reads: &[Option<Vec<u32>>], ids: &[u32]) {
    assert!(!reads.is_empty(), "no read of the runtime's console list");
    for list in reads {
        assert!(
            holds_none(list.as_deref(), ids),
            "the runtime's console list {list:?} holds a process of the tree {ids:?}"
        );
    }
}
