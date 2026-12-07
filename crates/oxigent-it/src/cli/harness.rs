//! The run builder and the running process of the CLI harness (C001-T-077).

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use oxigent_core::store::key::canonical_path;
use portable_pty::CommandBuilder;

use super::pty::{Collector, PtyProcess};
use super::signals;

/// How the child's standard input is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdinMode {
    /// Pipes for standard input, standard output and standard error (no terminal).
    Pipe,
    /// A pseudo terminal for all three streams: a Unix pty, ConPTY on Windows.
    Pty,
    /// The `pty` capture mode (C001-T-083): standard input and standard error on the pseudo
    /// terminal, standard output captured apart. Set with [`CliRun::pty_capture`], which names
    /// the wrapper that redirects standard output.
    PtyCapture,
    /// Standard input closed (the null device); standard output and standard error piped.
    Closed,
}

/// How a child ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    /// The exit status, `None` when a signal ended the process.
    pub code: Option<i32>,
    /// The signal that ended the process (Unix), as the platform describes it.
    pub signal: Option<String>,
}

impl Exit {
    /// True for exit status 0.
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    fn from_std(status: std::process::ExitStatus) -> Self {
        #[cfg(unix)]
        let signal = {
            use std::os::unix::process::ExitStatusExt;
            status.signal().map(|s| format!("signal {s}"))
        };
        #[cfg(not(unix))]
        let signal = None;
        Self {
            code: status.code(),
            signal,
        }
    }

    pub(crate) fn from_pty(status: &portable_pty::ExitStatus) -> Self {
        match status.signal() {
            Some(signal) => Self {
                code: None,
                signal: Some(signal.to_owned()),
            },
            // Windows exit codes are u32; NTSTATUS values keep their bits.
            None => Self {
                code: Some(status.exit_code() as i32),
                signal: None,
            },
        }
    }
}

/// A temporary directory removed on drop, named `oxigent-cli-<pid>-<n>-<nanos>` under the
/// system temporary directory.
#[derive(Debug)]
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let name = format!(
            "oxigent-cli-{}-{}-{nanos}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let created = std::env::temp_dir().join(name);
        std::fs::create_dir(&created)?;
        // `<home>` is the canonical form the app writes (C001-IF-010 §3; C001-T-137): links
        // resolved, no 8.3 short names, no verbatim prefix.
        let path = match canonical_path(&created) {
            Ok(canonical) => PathBuf::from(canonical),
            Err(e) => {
                let _ = std::fs::remove_dir_all(&created);
                return Err(e);
            }
        };
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Variables of the developer's environment that the harness never passes to a child: the
/// credentials and endpoints of the Messages API, the proxy variables, the app's own variables
/// (C001-IF-004 "Environment") and the test seams of the binary. A test sets any of them with
/// [`CliRun::env`].
const REMOVED: [&str; 15] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
    "OXIGENT_GIT_BASH_PATH",
    "OXIGENT_WEBFETCH_PROXY",
    "OXIGENT_TEST_CONNECTOR",
    "OXIGENT_CWD_FILE",
];

/// The API key a run gets with [`CliRun::base_url`]; the mock server accepts any key.
pub const TEST_API_KEY: &str = "sk-ant-test-cli-harness";

/// Builder of one run of a CLI binary.
///
/// By default the child gets a new temporary home (`HOME` and `USERPROFILE`), removed when the
/// last of the builder, the process and its output is dropped, and the working directory
/// `<home>/repo`, created empty. The credentials and endpoints of the developer's environment are
/// removed; [`CliRun::base_url`] points the child at a mock server.
#[derive(Debug)]
pub struct CliRun {
    program: PathBuf,
    args: Vec<OsString>,
    env: Vec<(OsString, Option<OsString>)>,
    cwd: PathBuf,
    stdin: StdinMode,
    size: (u16, u16),
    home: Arc<TempDir>,
    wrapper: Option<PathBuf>,
    /// The test that built the run (its thread name), for the hang report's file name.
    test: String,
    /// Mixed mode 1 (C001-T-143): standard error captured to a file, input on the terminal.
    stderr_file: bool,
    /// Mixed mode 2 (C001-T-143): standard input a pipe holding this text, standard error on the
    /// terminal.
    stdin_text: Option<String>,
}

/// The name of the current test: the test thread's name, set by the test harness. A run built on
/// a runtime thread (`spawn_blocking` in most CLI tests) has no test name there; it gets
/// `<thread>-<process id>-<n>`, so two hang reports of one job never share a file (d052-repro
/// 47854825460: `tokio-rt-worker.txt`). The test's panic message, printed under the test's own
/// name, names the report file.
fn current_test() -> String {
    static UNNAMED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let thread = std::thread::current();
    match thread.name() {
        Some(name) if !name.starts_with("tokio-") && name != "main" => name.to_owned(),
        other => format!(
            "{}-{}-{}",
            other.unwrap_or("unnamed"),
            std::process::id(),
            UNNAMED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ),
    }
}

/// The file of the run's home that receives standard output in the `pty` capture mode.
const CAPTURED_STDOUT: &str = "captured-stdout.txt";

/// The file of the run's home that receives standard error in mixed mode 1 (C001-T-143).
const CAPTURED_STDERR: &str = "captured-stderr.txt";

impl CliRun {
    /// A run of `program` with a new temporary home.
    ///
    /// # Panics
    ///
    /// When the temporary home cannot be created.
    pub fn new(program: impl Into<PathBuf>) -> Self {
        let home = TempDir::new().expect("create the temporary home of a CLI run");
        let cwd = home.0.join("repo");
        std::fs::create_dir(&cwd).expect("create <home>/repo");
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            cwd,
            stdin: StdinMode::Pipe,
            size: (24, 80),
            home: Arc::new(home),
            wrapper: None,
            test: current_test(),
            stderr_file: false,
            stdin_text: None,
        }
    }

    /// A later run of `program` in the home of `earlier` (C001-T-087: sessions that earlier runs
    /// saved), with the working directory `<home>/repo`. The home is kept until the last run and
    /// output sharing it is dropped.
    pub fn in_home_of(program: impl Into<PathBuf>, earlier: &CliOutput) -> Self {
        let home = Arc::clone(&earlier.home);
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            cwd: home.0.join("repo"),
            stdin: StdinMode::Pipe,
            size: (24, 80),
            home,
            wrapper: None,
            test: current_test(),
            stderr_file: false,
            stdin_text: None,
        }
    }

    /// Selects the `pty` capture mode (C001-T-083; CAP-12 acceptance preamble, "with a
    /// terminal"): standard input and standard error stay on the pseudo terminal and standard
    /// output is captured apart, on Linux, macOS and Windows. `wrapper` is the `cli-capture`
    /// binary of this crate (`env!("CARGO_BIN_EXE_cli-capture")` in its tests); it starts the
    /// program with standard output redirected to a file of the run's home, and the run's exit
    /// status is the program's. [`CliOutput::stdout`] is then the captured standard output and
    /// [`CliOutput::terminal`] the terminal transcript.
    pub fn pty_capture(mut self, wrapper: impl Into<PathBuf>) -> Self {
        self.stdin = StdinMode::PtyCapture;
        self.wrapper = Some(wrapper.into());
        self
    }

    /// Mixed mode 1 of the `pty` row (C001-T-143; `60-test-plan.md` §11 item 83), on top of the
    /// `pty` capture mode: standard input stays on the pseudo terminal, standard error goes to a
    /// file of the run's home and becomes [`CliOutput::stderr`], standard output is captured apart.
    pub fn capture_stderr(mut self) -> Self {
        self.stderr_file = true;
        self
    }

    /// Mixed mode 2 of the `pty` row (C001-T-143), on top of the `pty` capture mode: standard input
    /// is a pipe that holds `text` and then ends, standard error stays on the pseudo terminal
    /// ([`CliOutput::terminal`]), standard output is captured apart.
    pub fn piped_input(mut self, text: &str) -> Self {
        self.stdin_text = Some(text.to_owned());
        self
    }

    /// The temporary home of the run.
    pub fn home(&self) -> &Path {
        &self.home.0
    }

    /// Appends one argument.
    pub fn arg(mut self, arg: impl AsRef<OsStr>) -> Self {
        self.args.push(arg.as_ref().to_owned());
        self
    }

    /// Appends arguments.
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args
            .extend(args.into_iter().map(|a| a.as_ref().to_owned()));
        self
    }

    /// Sets an environment variable of the child (applied after the harness defaults).
    pub fn env(mut self, name: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Self {
        self.env
            .push((name.as_ref().to_owned(), Some(value.as_ref().to_owned())));
        self
    }

    /// Removes an environment variable from the child.
    pub fn env_remove(mut self, name: impl AsRef<OsStr>) -> Self {
        self.env.push((name.as_ref().to_owned(), None));
        self
    }

    /// Sets the working directory (default `<home>/repo`).
    pub fn current_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = dir.into();
        self
    }

    /// Sets how standard input is connected (default [`StdinMode::Pipe`]).
    pub fn stdin(mut self, mode: StdinMode) -> Self {
        self.stdin = mode;
        self
    }

    /// Sets the pseudo-terminal size (default 24 rows × 80 columns).
    pub fn terminal_size(mut self, rows: u16, cols: u16) -> Self {
        self.size = (rows, cols);
        self
    }

    /// Points the child at the Messages API at `url` (the mock server of C001-T-012):
    /// `ANTHROPIC_BASE_URL`, the test API key, and `NO_PROXY` for the loopback addresses.
    pub fn base_url(self, url: &str) -> Self {
        self.env("ANTHROPIC_BASE_URL", url)
            .env("ANTHROPIC_API_KEY", TEST_API_KEY)
            .env("NO_PROXY", "127.0.0.1,localhost,::1")
    }

    /// Writes the JSON `table` of the test connector to `<home>/test-connector.json` and names
    /// that file in `OXIGENT_TEST_CONNECTOR` (C001-ADR-009 point 6; read once by a test build of
    /// the binary only).
    ///
    /// # Panics
    ///
    /// When the file cannot be written.
    pub fn test_connector(self, table: &str) -> Self {
        let path = self.home.0.join("test-connector.json");
        std::fs::write(&path, table).expect("write the test connector table");
        self.env("OXIGENT_TEST_CONNECTOR", path)
    }

    fn environment(&self) -> Vec<(OsString, Option<OsString>)> {
        let mut env: Vec<(OsString, Option<OsString>)> =
            REMOVED.iter().map(|n| (OsString::from(n), None)).collect();
        let home = self.home.0.as_os_str().to_owned();
        env.push(("HOME".into(), Some(home.clone())));
        env.push(("USERPROFILE".into(), Some(home)));
        if matches!(self.stdin, StdinMode::Pty | StdinMode::PtyCapture)
            && cfg!(unix)
            && std::env::var_os("TERM").is_none()
        {
            env.push(("TERM".into(), Some("xterm-256color".into())));
        }
        for (name, value) in &self.env {
            // A Windows child gets the case of the first entry of a name, which matches others
            // ignoring case: an earlier entry of the name is dropped, so the child gets the name
            // as the test set it ("http_proxy", not the scrubbed "HTTP_PROXY").
            env.retain(|(earlier, _)| {
                if cfg!(windows) {
                    !earlier.eq_ignore_ascii_case(name)
                } else {
                    earlier != name
                }
            });
            env.push((name.clone(), value.clone()));
        }
        env
    }

    /// Starts the child.
    pub fn spawn(self) -> io::Result<CliProcess> {
        let env = self.environment();
        let mut captured = None;
        let mut stderr_file = None;
        if (self.stderr_file || self.stdin_text.is_some()) && self.stdin != StdinMode::PtyCapture {
            return Err(io::Error::other(
                "the mixed modes build on the pty capture mode (CliRun::pty_capture)",
            ));
        }
        let inner = match self.stdin {
            StdinMode::Pty | StdinMode::PtyCapture => {
                let mut command = match (&self.stdin, &self.wrapper) {
                    (StdinMode::PtyCapture, Some(wrapper)) => {
                        let file = self.home.0.join(CAPTURED_STDOUT);
                        // Created before the start, so the tail reader can open it at once.
                        std::fs::File::create(&file)?;
                        captured = Some(CapturedStdout::open(&file)?);
                        let mut command = CommandBuilder::new(wrapper);
                        if self.stderr_file {
                            let err_file = self.home.0.join(CAPTURED_STDERR);
                            std::fs::File::create(&err_file)?;
                            command.arg("--stderr");
                            command.arg(&err_file);
                            stderr_file = Some(err_file);
                        }
                        if let Some(text) = &self.stdin_text {
                            let input = self.home.0.join("stdin-text.txt");
                            std::fs::write(&input, text)?;
                            command.arg("--stdin-text");
                            command.arg(&input);
                        }
                        command.arg(&file);
                        command.arg(&self.program);
                        command
                    }
                    (StdinMode::PtyCapture, None) => {
                        return Err(io::Error::other(
                            "the pty capture mode needs its wrapper (CliRun::pty_capture)",
                        ));
                    }
                    _ => CommandBuilder::new(&self.program),
                };
                command.args(&self.args);
                command.cwd(&self.cwd);
                for (name, value) in &env {
                    match value {
                        Some(value) => command.env(name, value),
                        None => command.env_remove(name),
                    }
                }
                Inner::Pty(PtyProcess::spawn(command, self.size.0, self.size.1)?)
            }
            StdinMode::Pipe | StdinMode::Closed => {
                let mut command = Command::new(&self.program);
                command
                    .args(&self.args)
                    .current_dir(&self.cwd)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .stdin(if self.stdin == StdinMode::Pipe {
                        Stdio::piped()
                    } else {
                        Stdio::null()
                    });
                for (name, value) in &env {
                    match value {
                        Some(value) => command.env(name, value),
                        None => command.env_remove(name),
                    };
                }
                let mut child = command.spawn().map_err(|e| {
                    io::Error::new(e.kind(), format!("start {}: {e}", self.program.display()))
                })?;
                let stdin = child.stdin.take();
                let stdout = child
                    .stdout
                    .take()
                    .ok_or_else(|| io::Error::other("no stdout pipe"))?;
                let stderr = child
                    .stderr
                    .take()
                    .ok_or_else(|| io::Error::other("no stderr pipe"))?;
                Inner::Pipe {
                    child,
                    stdin,
                    stdout: Collector::spawn(Box::new(stdout), None),
                    stderr: Collector::spawn(Box::new(stderr), None),
                    exit: None,
                }
            }
        };
        let base_url = self
            .env
            .iter()
            .rev()
            .find(|(name, _)| name == "ANTHROPIC_BASE_URL")
            .and_then(|(_, value)| value.as_ref())
            .map(|v| v.to_string_lossy().into_owned());
        let spawn_line = format!(
            "spawn {} {:?} ({:?}, cwd {})",
            self.program.display(),
            self.args,
            self.stdin,
            self.cwd.display()
        );
        Ok(CliProcess {
            inner,
            home: self.home,
            captured,
            stderr_file,
            test: self.test,
            base_url,
            spawned: Instant::now(),
            actions: vec![(Duration::ZERO, spawn_line)],
        })
    }

    /// Starts the child, closes its input (pipe mode), and waits up to `timeout` for its exit.
    pub fn run(self, timeout: Duration) -> Result<CliOutput, String> {
        let mut process = self.spawn().map_err(|e| e.to_string())?;
        process.close_stdin().map_err(|e| e.to_string())?;
        process.wait(timeout)
    }
}

enum Inner {
    Pipe {
        child: Child,
        stdin: Option<ChildStdin>,
        stdout: Collector,
        stderr: Collector,
        exit: Option<Exit>,
    },
    Pty(PtyProcess),
}

/// Standard output of the `pty` capture mode: a reader that follows the capture file as the
/// child writes it, until the child has exited.
struct CapturedStdout {
    collector: Collector,
    exited: Arc<AtomicBool>,
}

impl CapturedStdout {
    fn open(path: &Path) -> io::Result<Self> {
        let exited = Arc::new(AtomicBool::new(false));
        let reader = TailReader {
            file: std::fs::File::open(path)?,
            exited: exited.clone(),
        };
        Ok(Self {
            collector: Collector::spawn(Box::new(reader), None),
            exited,
        })
    }

    /// Called once the child has exited: the reader reads what is left and ends.
    fn finish(&mut self) -> String {
        self.exited.store(true, Ordering::SeqCst);
        self.collector.wait_closed(Duration::from_secs(5));
        self.collector.text()
    }
}

/// Reads a file that another process is still writing: at its end it waits and reads again,
/// and it ends once `exited` is set and nothing is left.
struct TailReader {
    file: std::fs::File,
    exited: Arc<AtomicBool>,
}

impl io::Read for TailReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            // Read the flag first, so bytes written before the exit are never missed.
            let exited = self.exited.load(Ordering::SeqCst);
            let n = io::Read::read(&mut self.file, buf)?;
            if n > 0 || exited {
                return Ok(n);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// A running child of [`CliRun::spawn`]. Dropping it kills the child.
pub struct CliProcess {
    inner: Inner,
    home: Arc<TempDir>,
    captured: Option<CapturedStdout>,
    /// The standard-error file of mixed mode 1, read when the child has exited.
    stderr_file: Option<PathBuf>,
    /// The test that started the run, for the hang report's file name (C001-T-139).
    test: String,
    /// The mock Messages API of the run (`ANTHROPIC_BASE_URL`), whose request log the hang
    /// report reads.
    base_url: Option<String>,
    spawned: Instant,
    /// Every harness action of the run (spawn, writes with their bytes, markers seen), with its
    /// time after the spawn.
    actions: Vec<(Duration, String)>,
}

/// The folder of the hang reports: `target/cli-hang/` of the workspace (C001-T-139).
fn hang_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
            PathBuf::from,
        )
        .join("cli-hang")
}

/// The result of a finished run.
pub struct CliOutput {
    /// How the child ended.
    pub exit: Exit,
    /// Standard output; in pseudo-terminal mode the whole terminal transcript; in the `pty`
    /// capture mode the captured standard output only.
    pub stdout: String,
    /// The terminal transcript in both pseudo-terminal modes (in the `pty` capture mode it holds
    /// standard error and the echo of the input, not standard output); empty with pipes.
    pub terminal: String,
    /// Standard error; empty in pseudo-terminal mode, where the terminal merges both streams.
    pub stderr: String,
    home: Arc<TempDir>,
}

impl CliOutput {
    /// The temporary home of the run, kept until this output is dropped.
    pub fn home(&self) -> &Path {
        &self.home.0
    }
}

impl std::fmt::Debug for CliOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "exit {:?}\n--- stdout ---\n{}\n--- stderr ---\n{}\n--- terminal ---\n{:?}",
            self.exit, self.stdout, self.stderr, self.terminal
        )
    }
}

impl CliProcess {
    /// The temporary home of the run.
    pub fn home(&self) -> &Path {
        &self.home.0
    }

    /// The child's process ID.
    pub fn process_id(&self) -> Option<u32> {
        match &self.inner {
            Inner::Pipe { child, .. } => Some(child.id()),
            Inner::Pty(pty) => pty.process_id(),
        }
    }

    /// True when the child runs in a pseudo terminal.
    pub fn is_pty(&self) -> bool {
        matches!(self.inner, Inner::Pty(_))
    }

    fn note(&mut self, action: String) {
        self.actions.push((self.spawned.elapsed(), action));
    }

    /// Records a marker seen (or the error of a wait that failed otherwise) and, on a timeout,
    /// writes the hang report (C001-T-139). `wait` names the wait and its marker.
    fn after_wait<T>(&mut self, wait: String, result: Result<T, String>) -> Result<T, String> {
        match result {
            Ok(value) => {
                self.note(format!("{wait}: seen"));
                Ok(value)
            }
            Err(error) => Err(self.hang_report(&wait, &error)),
        }
    }

    /// Writes the hang report of a timed-out wait to `target/cli-hang/<test>.txt` and returns the
    /// error with the report (C001-T-139): the output so far of every stream (raw and without
    /// terminal sequences), whether each ended, the child's process ID and state from a
    /// non-blocking wait, the captured standard output, the harness actions with their times, and
    /// the request log of the run's mock Messages API.
    fn hang_report(&mut self, wait: &str, error: &str) -> String {
        let waited = self.spawned.elapsed();
        let mut report = format!(
            "=== CLI hang report (C001-T-139) ===\ntest: {}\nwait: {wait}\n\
             time since spawn: {:.3}s\n",
            self.test,
            waited.as_secs_f64()
        );
        match &mut self.inner {
            Inner::Pty(pty) => {
                report.push_str(&format!("{}\n", pty.state_line()));
                report.push_str("--- terminal ---\n");
                report.push_str(&pty.output.hang_report());
            }
            Inner::Pipe {
                child,
                exit,
                stdout,
                stderr,
                ..
            } => {
                let state = match exit.clone().map(Ok).unwrap_or_else(|| {
                    child
                        .try_wait()
                        .map(|s| s.map(Exit::from_std).ok_or(()))
                        .unwrap_or(Err(()))
                }) {
                    Ok(exit) => format!("exited ({exit:?})"),
                    Err(()) => "running".to_owned(),
                };
                report.push_str(&format!("child process {}: {state}\n", child.id()));
                report.push_str("--- stdout pipe ---\n");
                report.push_str(&stdout.hang_report());
                report.push_str("--- stderr pipe ---\n");
                report.push_str(&stderr.hang_report());
            }
        }
        if let Some(captured) = &mut self.captured {
            report.push_str("--- captured standard output (pty capture mode) ---\n");
            report.push_str(&captured.collector.hang_report());
        }
        report.push_str("--- harness actions (time after spawn) ---\n");
        for (at, action) in &self.actions {
            report.push_str(&format!("+{:.3}s {action}\n", at.as_secs_f64()));
        }
        report.push_str("--- mock Messages API requests ---\n");
        match self.base_url.as_deref() {
            Some(url) => report.push_str(
                &crate::mock_api::request_log_for(url)
                    .unwrap_or_else(|| format!("no running in-process mock at {url}\n")),
            ),
            None => report.push_str("the run has no ANTHROPIC_BASE_URL\n"),
        }
        let dir = hang_dir();
        let name: String = self
            .test
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let file = dir.join(format!("{name}.txt"));
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&file, format!("{error}\n\n{report}")));
        let place = match written {
            Ok(()) => format!("hang report written to {}", file.display()),
            Err(e) => format!("hang report not written to {}: {e}", file.display()),
        };
        format!("{error}\n{place}\n\n{report}")
    }

    /// Writes raw bytes to the child's input.
    pub fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.note(format!("write {:?}", bytes.escape_ascii().to_string()));
        match &mut self.inner {
            Inner::Pipe { stdin, .. } => {
                let stdin = stdin
                    .as_mut()
                    .ok_or_else(|| io::Error::other("standard input is closed"))?;
                stdin.write_all(bytes)?;
                stdin.flush()
            }
            Inner::Pty(pty) => pty.send(bytes),
        }
    }

    /// Types a line and ends it as a terminal does (`\r`) or as a pipe does (`\n`).
    pub fn type_line(&mut self, line: &str) -> io::Result<()> {
        let end: &[u8] = if self.is_pty() { b"\r" } else { b"\n" };
        let mut bytes = line.as_bytes().to_vec();
        bytes.extend_from_slice(end);
        self.write(&bytes)
    }

    /// Types `text` one character at a time with `delay` between characters (pseudo terminal),
    /// or writes it at once (pipe).
    pub fn type_slowly(&mut self, text: &str, delay: Duration) -> io::Result<()> {
        if self.is_pty() {
            self.note(format!("type {text:?} one character every {delay:?}"));
        }
        match &mut self.inner {
            Inner::Pty(pty) => pty.type_text(text, delay),
            Inner::Pipe { .. } => self.write(text.as_bytes()),
        }
    }

    /// Ends the input: closes the pipe; in a pseudo terminal sends the end-of-file character
    /// (Ctrl+D on Unix, Ctrl+Z and Enter on Windows). No-op for a closed input.
    pub fn close_stdin(&mut self) -> io::Result<()> {
        self.note("end the input".to_owned());
        match &mut self.inner {
            Inner::Pipe { stdin, .. } => {
                stdin.take();
                Ok(())
            }
            Inner::Pty(pty) => {
                if cfg!(windows) {
                    pty.send(b"\x1a\r")
                } else {
                    pty.send(b"\x04")
                }
            }
        }
    }

    /// Waits until `marker` appears on standard output (the terminal in pseudo-terminal mode,
    /// the captured standard output in the `pty` capture mode) after the previous match.
    pub fn wait_for_stdout(&mut self, marker: &str, timeout: Duration) -> Result<Duration, String> {
        let result = if let Some(captured) = &mut self.captured {
            captured.collector.wait_for(marker, timeout)
        } else {
            match &mut self.inner {
                Inner::Pipe { stdout, .. } => stdout.wait_for(marker, timeout),
                Inner::Pty(pty) => pty.output.wait_for(marker, timeout),
            }
        };
        self.after_wait(format!("wait_for_stdout({marker:?}, {timeout:?})"), result)
    }

    /// Waits for `marker` on standard output and returns its line from the marker on.
    pub fn wait_for_line(&mut self, marker: &str, timeout: Duration) -> Result<String, String> {
        let result = if let Some(captured) = &mut self.captured {
            captured.collector.wait_for_line(marker, timeout)
        } else {
            match &mut self.inner {
                Inner::Pipe { stdout, .. } => stdout.wait_for_line(marker, timeout),
                Inner::Pty(pty) => pty.output.wait_for_line(marker, timeout),
            }
        };
        self.after_wait(format!("wait_for_line({marker:?}, {timeout:?})"), result)
    }

    /// Waits until `marker` appears on standard error. In both pseudo-terminal modes standard
    /// error goes to the terminal, so this waits on the terminal output.
    pub fn wait_for_stderr(&mut self, marker: &str, timeout: Duration) -> Result<Duration, String> {
        let result = match &mut self.inner {
            Inner::Pipe { stderr, .. } => stderr.wait_for(marker, timeout),
            Inner::Pty(pty) => pty.output.wait_for(marker, timeout),
        };
        self.after_wait(format!("wait_for_stderr({marker:?}, {timeout:?})"), result)
    }

    /// Delivers the interrupt: byte `0x03` in a pseudo terminal (SIGINT on Unix, CTRL_C_EVENT on
    /// Windows), SIGINT with pipes on Unix. A Windows child with pipes cannot receive it
    /// (C001-ADR-011 rule 3), so that is an error.
    pub fn interrupt(&mut self) -> io::Result<()> {
        self.note("interrupt".to_owned());
        match &mut self.inner {
            Inner::Pty(pty) => pty.send(signals::CTRL_C),
            #[cfg(unix)]
            Inner::Pipe { child, .. } => {
                signals::send_signal(child.id(), signals::UnixSignal::Interrupt)
            }
            #[cfg(not(unix))]
            Inner::Pipe { .. } => Err(signals::needs_conpty()),
        }
    }

    /// Delivers the termination: SIGTERM on Unix in both modes; the win32-input-mode Ctrl+Break
    /// sequence in ConPTY on Windows (CTRL_BREAK_EVENT). A Windows child with pipes cannot
    /// receive it (C001-ADR-011 rule 3), so that is an error.
    pub fn terminate(&mut self) -> io::Result<()> {
        self.note("terminate".to_owned());
        #[cfg(unix)]
        {
            let pid = self
                .process_id()
                .ok_or_else(|| io::Error::other("the child has no process ID"))?;
            signals::send_signal(pid, signals::UnixSignal::Termination)
        }
        #[cfg(not(unix))]
        match &mut self.inner {
            Inner::Pty(pty) => pty.send(&signals::win32_ctrl_break()),
            Inner::Pipe { .. } => Err(signals::needs_conpty()),
        }
    }

    /// The exit of the child if it has exited.
    pub fn try_wait(&mut self) -> io::Result<Option<Exit>> {
        match &mut self.inner {
            Inner::Pipe { child, exit, .. } => {
                if exit.is_none()
                    && let Some(status) = child.try_wait()?
                {
                    *exit = Some(Exit::from_std(status));
                }
                Ok(exit.clone())
            }
            Inner::Pty(pty) => pty.try_wait(),
        }
    }

    /// Waits up to `timeout` for the child to exit and collects its output. On timeout the
    /// child is killed and the error carries the output so far.
    pub fn wait(mut self, timeout: Duration) -> Result<CliOutput, String> {
        let exit = match &mut self.inner {
            Inner::Pipe { .. } => {
                let deadline = Instant::now() + timeout;
                loop {
                    match self.try_wait() {
                        Ok(Some(exit)) => break Some(exit),
                        Ok(None) if Instant::now() < deadline => {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Ok(None) => break None,
                        Err(e) => return Err(format!("wait for the child: {e}")),
                    }
                }
            }
            Inner::Pty(pty) => pty
                .wait_timeout(timeout)
                .map_err(|e| format!("wait for the child: {e}"))?,
        };
        let timed_out = exit.is_none();
        // The hang report reads the child's state from a non-blocking wait before the kill.
        let report = timed_out.then(|| {
            self.hang_report(
                &format!("wait({timeout:?})"),
                &format!("the child did not exit within {timeout:?} and was killed"),
            )
        });
        if timed_out {
            let _ = self.kill();
        }
        let (mut stdout, mut stderr, terminal) = match &mut self.inner {
            Inner::Pipe { stdout, stderr, .. } => {
                // The pipes end when the child and every process holding them have exited.
                stdout.wait_closed(Duration::from_secs(5));
                stderr.wait_closed(Duration::from_secs(5));
                (stdout.text(), stderr.text(), String::new())
            }
            Inner::Pty(pty) => {
                let terminal = pty.output.text();
                (terminal.clone(), String::new(), terminal)
            }
        };
        if let Some(captured) = &mut self.captured {
            stdout = captured.finish();
        }
        if let Some(file) = &self.stderr_file {
            stderr = std::fs::read_to_string(file).unwrap_or_default();
        }
        match exit {
            Some(exit) => Ok(CliOutput {
                exit,
                stdout,
                stderr,
                terminal,
                home: self.home.clone(),
            }),
            None => Err(format!(
                "{}\n--- stdout after the kill ---\n{stdout}\n--- stderr after the kill ---\n{stderr}",
                report.unwrap_or_default()
            )),
        }
    }

    /// Kills the child (no-op once it has exited).
    pub fn kill(&mut self) -> io::Result<()> {
        match &mut self.inner {
            Inner::Pipe { child, exit, .. } => {
                if exit.is_none() && child.try_wait()?.is_none() {
                    child.kill()?;
                    let _ = child.wait();
                }
                Ok(())
            }
            Inner::Pty(pty) => pty.kill(),
        }
    }
}

impl Drop for CliProcess {
    fn drop(&mut self) {
        let _ = self.kill();
    }
}

/// The `oxigent` binary built with the `test-connector` feature (C001-ADR-009 point 6).
///
/// `OXIGENT_CLI_BIN`, when set, names a prebuilt binary. Otherwise the first call in a test
/// process runs `cargo build -p oxigent-cli --bin oxigent --features test-connector` into the
/// target directory `target/cli-test`, so the feature never unifies with any other build
/// (`60-test-plan.md`, environment `test-connector`); a release test build builds it with
/// `--release`. Cargo's own lock serialises concurrent test processes.
///
/// # Panics
///
/// When the build fails; the message holds cargo's output.
pub fn oxigent_binary() -> PathBuf {
    static BINARY: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    let built = BINARY.get_or_init(|| {
        if let Some(path) = std::env::var_os("OXIGENT_CLI_BIN") {
            return Ok(PathBuf::from(path));
        }
        build_oxigent()
    });
    match built {
        Ok(path) => path.clone(),
        Err(message) => panic!("{message}"),
    }
}

fn build_oxigent() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("no workspace root above oxigent-it")?
        .to_path_buf();
    let target = root.join("target").join("cli-test");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let release = !cfg!(debug_assertions);
    let mut command = Command::new(cargo);
    command
        .current_dir(&root)
        .args([
            "build",
            "-p",
            "oxigent-cli",
            "--bin",
            "oxigent",
            "--features",
            "test-connector",
        ])
        .arg("--target-dir")
        .arg(&target)
        .env_remove("CARGO_TARGET_DIR");
    if release {
        command.arg("--release");
    }
    let output = command
        .output()
        .map_err(|e| format!("start cargo to build the oxigent test binary: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo build of the oxigent test binary failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let binary = target
        .join(if release { "release" } else { "debug" })
        .join(format!("oxigent{}", std::env::consts::EXE_SUFFIX));
    if binary.is_file() {
        Ok(binary)
    } else {
        Err(format!("cargo built no binary at {}", binary.display()))
    }
}
