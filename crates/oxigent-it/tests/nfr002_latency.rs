//! C001-TC-092 (C001-T-090): the C001-NFR-002 interrupt and cancel latency, through the SDK and
//! through the `oxigent` binary, against the mock Messages API server.
//!
//! Each run: the mock answers the prompt with a Bash call of the sleeper command, a shell that
//! starts two children sleeping 60 s and writes their process IDs to the file `pids` of the
//! working directory. Once both children run, the test sends the interrupt or the cancel and
//! measures the time from it to the later of
//! - the last message: the result message of the interrupted turn (SDK interrupt), the end of the
//!   stream (SDK cancel), the `json` result on standard output (CLI Ctrl+C), or the exit of the
//!   process (CLI termination signal);
//! - the exit of the last child, checked by process ID: `kill(pid, 0)` on Linux and macOS; on
//!   Windows a `tasklist` poll, whose end, when it no longer lists the process ID, is the exit
//!   time (an upper bound; each poll's duration is the resolution, SW-B-05).
//!
//! On Windows `$!` of Git Bash is an MSYS process ID, so the sleeper writes each child's Windows
//! process ID from `/proc/<pid>/winpid`, read until two reads agree; before the interrupt the test
//! checks that each one names a running `sleep.exe` (critic note 3). The CLI variants run in the
//! `pty` capture mode (ConPTY on Windows), with the Ctrl+C preflight of C001-T-077 before each
//! run (C001-ADR-011 rules 3 and 5).
//!
//! - **Smoke run** (`nfr002_smoke_one_run_per_variant`): one run per variant; checks that the
//!   stream ends and that both children exit, without the threshold. It runs in the default test
//!   jobs.
//! - **The loop** (`nfr002_nfr_loop_50_runs_per_variant`, `#[ignore = "nfr"]`): 50 runs per
//!   variant, each judged by the decision rule of the task (plan critic CR-75): a run measured at
//!   or under 1 000 ms passes; a run above 1 000 ms whose time minus its last poll's duration is at
//!   most 1 000 ms is repeated once, and the repeat passes at or under 1 000 ms; any other run
//!   fails. It writes its report to `target/nfr-reports/latency-report/` (C001-DOD-015).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use oxigent::{Client, Error, Message, PermissionMode, query};
use oxigent_it::cli::{CliProcess, CliRun, oxigent_binary, signals};
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{against, temp_dir, text_response, tool_call};

/// The threshold of C001-NFR-002.
const LIMIT: Duration = Duration::from_secs(1);

/// The bound of every wait that is not a measurement.
const WAIT: Duration = Duration::from_secs(90);

/// Runs per variant of the loop.
const RUNS: usize = 50;

const BYPASS: [&str; 3] = [
    "--permission-mode",
    "bypassPermissions",
    "--allow-bypass-permissions",
];

/// The four variants of C001-NFR-002's method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variant {
    SdkInterrupt,
    SdkCancel,
    CliCtrlC,
    CliTerminate,
}

impl Variant {
    const ALL: [Self; 4] = [
        Self::SdkInterrupt,
        Self::SdkCancel,
        Self::CliCtrlC,
        Self::CliTerminate,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::SdkInterrupt => "sdk_interrupt",
            Self::SdkCancel => "sdk_cancel",
            Self::CliCtrlC => "cli_ctrl_c",
            Self::CliTerminate => "cli_terminate",
        }
    }
}

// --- The sleeper and its children --------------------------------------------------------------

/// The sleeper command: two children sleeping 60 s, their process IDs in `pids` (on Windows the
/// Windows process IDs, each read from `/proc/<pid>/winpid` until two reads agree).
fn sleeper() -> String {
    if cfg!(windows) {
        r#"sh -c 'w() { a=$(cat /proc/$1/winpid); while :; do sleep 0.05; b=$(cat /proc/$1/winpid); [ "$a" = "$b" ] && break; a=$b; done; echo $a >> pids; }; sleep 60 & w $!; sleep 60 & w $!; wait'"#
            .to_owned()
    } else {
        "sh -c 'sleep 60 & echo $! >> pids; sleep 60 & echo $! >> pids; wait'".to_owned()
    }
}

/// The mock's answers: the sleeper call, then a text the interrupted runs never request.
fn script(mock: &MockApi) {
    mock.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_s",
        "Bash",
        &json!({"command": sleeper()}),
    )));
    mock.push(Response::sse(&text_response("msg_2", "Stopped.")));
}

/// Waits until the sleeper has recorded its two children; returns their process IDs. On Windows
/// each must name a running `sleep.exe`.
fn children(dir: &Path) -> Vec<u32> {
    let start = Instant::now();
    loop {
        let ids: Vec<u32> = std::fs::read_to_string(dir.join("pids"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.trim().parse().ok())
            .collect();
        if ids.len() >= 2 {
            check_sleepers(&ids);
            return ids;
        }
        assert!(start.elapsed() < WAIT, "the sleeper recorded {ids:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(unix)]
fn check_sleepers(_ids: &[u32]) {}

/// Fails with a process-ID lookup message unless every ID names a running `sleep.exe`.
#[cfg(windows)]
fn check_sleepers(ids: &[u32]) {
    for &pid in ids {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(
            text.to_ascii_lowercase()
                .starts_with(&format!("\"sleep.exe\",\"{pid}\",")),
            "PID lookup: Windows process ID {pid} from /proc/<pid>/winpid does not name a running \
             sleep.exe; tasklist printed {text:?}"
        );
    }
}

/// One existence check of `ids`: the IDs still running and the check's duration.
#[cfg(unix)]
fn poll(ids: &[u32]) -> (Vec<u32>, Duration) {
    use nix::sys::signal::kill;
    use nix::unistd::Pid;
    let start = Instant::now();
    let running = ids
        .iter()
        .copied()
        .filter(|&pid| {
            !matches!(
                kill(Pid::from_raw(pid.try_into().unwrap()), None),
                Err(nix::errno::Errno::ESRCH)
            )
        })
        .collect();
    (running, start.elapsed())
}

/// One `tasklist` poll of the running `sleep.exe` processes (SW-B-05).
#[cfg(windows)]
fn poll(ids: &[u32]) -> (Vec<u32>, Duration) {
    let start = Instant::now();
    let out = std::process::Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq sleep.exe", "/FO", "CSV", "/NH"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let listed: Vec<u32> = text
        .lines()
        .filter_map(|l| l.split(',').nth(1))
        .filter_map(|f| f.trim_matches('"').parse().ok())
        .collect();
    let running = ids.iter().copied().filter(|p| listed.contains(p)).collect();
    (running, start.elapsed())
}

/// When the children were gone: the time from `since` to the end of the first poll that found
/// none of them, and every poll's duration.
struct Gone {
    after: Duration,
    polls: Vec<Duration>,
}

fn gone_after(ids: &[u32], since: Instant) -> Gone {
    let mut polls = Vec::new();
    loop {
        let (running, took) = poll(ids);
        polls.push(took);
        if running.is_empty() {
            return Gone {
                after: since.elapsed(),
                polls,
            };
        }
        assert!(since.elapsed() < WAIT, "children {running:?} still run");
        std::thread::sleep(Duration::from_millis(5));
    }
}

// --- One run -----------------------------------------------------------------------------------

/// What one run measured.
#[derive(Debug, Clone)]
struct Run {
    /// From the signal to the last message.
    message: Duration,
    /// From the signal to the end of the poll that found the last child gone.
    children: Duration,
    /// Every poll's duration.
    polls: Vec<Duration>,
}

impl Run {
    fn measured(&self) -> Duration {
        self.message.max(self.children)
    }

    fn last_poll(&self) -> Duration {
        self.polls.last().copied().unwrap_or_default()
    }
}

async fn run(variant: Variant) -> Run {
    match variant {
        Variant::SdkInterrupt => sdk_interrupt().await,
        Variant::SdkCancel => sdk_cancel().await,
        Variant::CliCtrlC => cli(variant).await,
        Variant::CliTerminate => cli(variant).await,
    }
}

/// The options of an SDK run in `dir`: the Bash tool, allowed by the bypass mode.
fn sdk_options(mock: &MockApi, dir: &Path) -> oxigent::Options {
    against(&mock.base_url(), "nfr002")
        .cwd(dir)
        .tools(["Bash"])
        .permission_mode(PermissionMode::BypassPermissions)
        .allow_bypass_permissions(true)
        .build()
        .unwrap()
}

/// Polls for the children's exit on a blocking thread from `since`.
fn watch(ids: Vec<u32>, since: Instant) -> tokio::task::JoinHandle<Gone> {
    tokio::task::spawn_blocking(move || gone_after(&ids, since))
}

/// Waits on a blocking thread for the sleeper's children.
async fn children_of(dir: &Path) -> Vec<u32> {
    let dir = dir.to_path_buf();
    tokio::task::spawn_blocking(move || children(&dir))
        .await
        .unwrap()
}

async fn sdk_interrupt() -> Run {
    let mock = MockApi::start().await.unwrap();
    script(&mock);
    let dir = temp_dir("nfr002-interrupt");
    let (client, mut stream) = Client::connect(sdk_options(&mock, &dir)).await.unwrap();
    client.send("Wait a minute").await.unwrap();
    let ids = children_of(&dir).await;
    let since = Instant::now();
    let gone = watch(ids, since);
    let interrupt = tokio::spawn({
        let client = client.clone();
        async move { client.interrupt().await }
    });
    let message = tokio::time::timeout(WAIT, async {
        while let Some(item) = stream.next().await {
            if let Ok(Message::Result(result)) = item {
                assert_eq!(
                    result.terminal_reason,
                    Some(oxigent::TerminalReason::AbortedTools),
                    "{result:?}"
                );
                return since.elapsed();
            }
        }
        panic!("the stream ended without a result");
    })
    .await
    .expect("the interrupted turn's result");
    interrupt.await.unwrap().unwrap();
    let gone = gone.await.unwrap();
    client.close().await.unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    Run {
        message,
        children: gone.after,
        polls: gone.polls,
    }
}

async fn sdk_cancel() -> Run {
    let mock = MockApi::start().await.unwrap();
    script(&mock);
    let dir = temp_dir("nfr002-cancel");
    let mut q = query("Wait a minute", sdk_options(&mock, &dir));
    let handle = q.cancel_handle();
    // The stream is read from the start, so its last item's time is when it arrived.
    let reader = tokio::spawn(async move {
        let mut last: Option<(Instant, bool)> = None;
        while let Some(item) = q.next().await {
            last = Some((Instant::now(), matches!(item, Err(Error::Cancelled))));
        }
        last
    });
    let ids = children_of(&dir).await;
    let since = Instant::now();
    let gone = watch(ids, since);
    handle.cancel();
    let (ended, cancelled) = tokio::time::timeout(WAIT, reader)
        .await
        .expect("the stream ends")
        .unwrap()
        .expect("items");
    assert!(cancelled, "the stream's last item is Error::Cancelled");
    let gone = gone.await.unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    Run {
        message: ended.saturating_duration_since(since),
        children: gone.after,
        polls: gone.polls,
    }
}

/// A CLI run in the `pty` capture mode: Ctrl+C (`--output-format json`, the result on standard
/// output is the last message) or the termination signal (the process exit is the last message).
async fn cli(variant: Variant) -> Run {
    let mock = Arc::new(MockApi::start().await.unwrap());
    script(&mock);
    let url = mock.base_url();
    let run = tokio::task::spawn_blocking(move || {
        if let Err(message) = signals::ctrl_c_preflight(Path::new(env!("CARGO_BIN_EXE_cli-probe")))
        {
            panic!("{message}");
        }
        let mut args = vec!["Wait a minute", "--output-format", "json"];
        args.extend(BYPASS);
        let cli = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(args)
            .terminal_size(50, 200);
        let repo = cli.home().join("repo");
        let mut p = cli.spawn().unwrap();
        let ids = children(&repo);
        let since = Instant::now();
        let (message, gone) = std::thread::scope(|s| {
            let gone = s.spawn(|| gone_after(&ids, since));
            let message = signal_and_wait(&mut p, variant, since);
            (message, gone.join().unwrap())
        });
        let out = p.wait(WAIT).unwrap();
        let code = if variant == Variant::CliCtrlC {
            130
        } else {
            143
        };
        assert_eq!(out.exit.code, Some(code), "{out:?}");
        Run {
            message,
            children: gone.after,
            polls: gone.polls,
        }
    })
    .await
    .unwrap();
    drop(mock);
    run
}

/// Sends the variant's signal; returns the time from `since` to its last message.
fn signal_and_wait(p: &mut CliProcess, variant: Variant, since: Instant) -> Duration {
    if variant == Variant::CliCtrlC {
        p.interrupt().unwrap();
        p.wait_for_stdout("\"terminal_reason\"", WAIT).unwrap();
    } else {
        p.terminate().unwrap();
        while p.try_wait().unwrap().is_none() {
            assert!(since.elapsed() < WAIT, "still running");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    since.elapsed()
}

// --- The decision rule and the report ----------------------------------------------------------

/// A judged run: the run, and its repeat when it had one.
#[derive(Debug)]
struct Judged {
    first: Run,
    repeat: Option<Run>,
    passed: bool,
}

impl Judged {
    /// The passing measurement: the repeat in place of the run it repeats.
    fn kept(&self) -> &Run {
        self.repeat.as_ref().unwrap_or(&self.first)
    }
}

/// The decision rule of the task (plan critic CR-75).
async fn judged(variant: Variant) -> Judged {
    let first = run(variant).await;
    if first.measured() <= LIMIT {
        return Judged {
            first,
            repeat: None,
            passed: true,
        };
    }
    if first.measured().saturating_sub(first.last_poll()) > LIMIT {
        return Judged {
            first,
            repeat: None,
            passed: false,
        };
    }
    let repeat = run(variant).await;
    let passed = repeat.measured() <= LIMIT;
    Judged {
        first,
        repeat: Some(repeat),
        passed,
    }
}

fn ms(d: Duration) -> f64 {
    (d.as_secs_f64() * 1000.0 * 1000.0).round() / 1000.0
}

/// The report of one variant's runs.
fn variant_report(variant: Variant, runs: &[Judged]) -> Value {
    let kept: Vec<&Run> = runs.iter().filter(|j| j.passed).map(Judged::kept).collect();
    let polls: Vec<Duration> = runs
        .iter()
        .flat_map(|j| {
            j.first
                .polls
                .iter()
                .chain(j.repeat.iter().flat_map(|r| &r.polls))
        })
        .copied()
        .collect();
    let max_poll = polls.iter().max().copied().unwrap_or_default();
    let mean_poll = if polls.is_empty() {
        Duration::ZERO
    } else {
        polls.iter().sum::<Duration>() / u32::try_from(polls.len()).unwrap()
    };
    json!({
        "variant": variant.name(),
        "runs": runs.len(),
        "failed": runs.iter().filter(|j| !j.passed).count(),
        "max_ms": kept.iter().map(|r| ms(r.measured())).fold(0.0, f64::max),
        "max_message_ms": kept.iter().map(|r| ms(r.message)).fold(0.0, f64::max),
        "max_children_ms": kept.iter().map(|r| ms(r.children)).fold(0.0, f64::max),
        "poll_resolution_ms": {"max": ms(max_poll), "mean": ms(mean_poll)},
        "repeats": runs.iter().filter(|j| j.repeat.is_some()).map(|j| json!({
            "first_ms": ms(j.first.measured()),
            "first_last_poll_ms": ms(j.first.last_poll()),
            "repeat_ms": ms(j.repeat.as_ref().unwrap().measured()),
            "repeat_last_poll_ms": ms(j.repeat.as_ref().unwrap().last_poll()),
            "passed": j.passed,
        })).collect::<Vec<_>>(),
        "failures": runs.iter().filter(|j| !j.passed).map(|j| json!({
            "measured_ms": ms(j.first.measured()),
            "message_ms": ms(j.first.message),
            "children_ms": ms(j.first.children),
            "last_poll_ms": ms(j.first.last_poll()),
            "repeat_ms": j.repeat.as_ref().map(|r| ms(r.measured())),
        })).collect::<Vec<_>>(),
    })
}

fn report_dir() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
    );
    target.join("nfr-reports").join("latency-report")
}

fn tolerance() -> &'static str {
    if cfg!(windows) {
        "Windows: a child's exit time is the end of the first tasklist poll that no longer lists \
         its process ID, an upper bound; the true exit lies within the duration of that poll \
         (poll_resolution_ms)"
    } else {
        "kill(pid, 0) checks: a child's exit time is the end of the first check that finds it \
         gone; the checks take microseconds (poll_resolution_ms)"
    }
}

// --- Tests -------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr002_smoke_one_run_per_variant() {
    for variant in Variant::ALL {
        // The run's own assertions check the stream end and the children's exit (no threshold).
        let r = run(variant).await;
        println!(
            "C001-NFR-002 smoke {}: {:.1} ms (message {:.1} ms, children {:.1} ms)",
            variant.name(),
            ms(r.measured()),
            ms(r.message),
            ms(r.children)
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "nfr"]
async fn nfr002_nfr_loop_50_runs_per_variant() {
    let mut reports = Vec::new();
    let mut summary = String::new();
    let mut failed = 0;
    for variant in Variant::ALL {
        if variant == Variant::CliCtrlC {
            // The preflight also runs before each CLI run; its pass is logged once here.
            if let Err(message) =
                signals::ctrl_c_preflight(Path::new(env!("CARGO_BIN_EXE_cli-probe")))
            {
                panic!("{message}");
            }
            println!("C001-NFR-002: Ctrl+C preflight passed before the cli_ctrl_c variant");
        }
        let mut runs = Vec::new();
        for _ in 0..RUNS {
            runs.push(judged(variant).await);
        }
        let report = variant_report(variant, &runs);
        failed += report["failed"].as_u64().unwrap();
        writeln!(
            summary,
            "C001-NFR-002 {}: {} runs, max {} ms, {} repeated, {} failed, poll max {} ms",
            variant.name(),
            RUNS,
            report["max_ms"],
            report["repeats"].as_array().unwrap().len(),
            report["failed"],
            report["poll_resolution_ms"]["max"],
        )
        .unwrap();
        reports.push(report);
    }
    let dir = report_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let report = json!({
        "nfr": "C001-NFR-002",
        "threshold_ms": 1000,
        "platform": std::env::consts::OS,
        "runs_per_variant": RUNS,
        "decision_rule": "pass at or under 1000 ms; above 1000 ms with (time - last poll) at or \
                          under 1000 ms: one repeat, which passes at or under 1000 ms; else fail",
        "tolerance": tolerance(),
        "variants": reports,
    });
    let file = dir.join(format!("nfr002_latency-{}.json", std::env::consts::OS));
    std::fs::write(&file, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    print!("{summary}");
    println!("report: {}", file.display());
    assert_eq!(failed, 0, "{summary}");
}
