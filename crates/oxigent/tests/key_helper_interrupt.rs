//! C001-TC-123 (C001-T-145): an interrupt or a cancel during a key-helper run stops the run's
//! process tree before the turn ends (C001-REQ-0243): C001-TS-02101 to C001-TS-02103, on Linux,
//! macOS and Windows (Git Bash).
//!
//! The helper commands record their run count in `runs` and the process IDs of the waiting run's
//! shell and children in `pids` (on Windows the Windows process IDs, from `/proc/<pid>/winpid`,
//! as in `oxigent-core/tests/process_tree.rs`). The 60 s sleep runs in the background and the
//! shell waits for it, so that its ID can be recorded: the test has "seen the sleep process of
//! that run" once `pids` holds it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use oxigent::{Client, Error, Message, MessageStream, Options, query};
use oxigent_it::mock_api::{MockApi, Response, fixtures};
use serde_json::Value;

/// How long a test waits for a recorded run or for the stream.
const WAIT: Duration = Duration::from_secs(60);

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-helperint-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

/// The shell statement that records the ID of process `pid_expr` (`$$`, `$!`) in `pids`.
fn record(pid_expr: &str) -> String {
    if cfg!(windows) {
        format!("cat /proc/{pid_expr}/winpid >> pids")
    } else {
        format!("echo {pid_expr} >> pids")
    }
}

/// "sleep 60; printf <key>", with the shell's and the sleep's IDs recorded.
fn sleep_then(key: &str) -> String {
    format!(
        "{}; sleep 60 & {}; wait $!; printf {key}",
        record("$$"),
        record("$!")
    )
}

/// The helper of row 3 of C001-TS-02101: "trap '' TERM HUP INT; nohup sleep 60 & sleep 60;
/// printf key-a", with the shell's and both sleeps' IDs recorded.
fn ignoring_termination() -> String {
    format!(
        "trap '' TERM HUP INT; {}; nohup sleep 60 >/dev/null 2>&1 & {}; sleep 60 & {}; wait $!; printf key-a",
        record("$$"),
        record("$!"),
        record("$!")
    )
}

/// A helper that counts its runs in `runs`, `$n` being the run number, then runs `body`.
fn numbered(body: &str) -> String {
    format!("n=$(( $(cat runs 2>/dev/null | wc -l) + 1 )); echo x >> runs; {body}")
}

fn runs(cwd: &Path) -> usize {
    std::fs::read_to_string(cwd.join("runs"))
        .map(|s| s.lines().count())
        .unwrap_or(0)
}

/// Waits until `pids` holds `n` IDs; returns them.
async fn recorded(cwd: &Path, n: usize) -> Vec<u32> {
    let deadline = Instant::now() + WAIT;
    loop {
        let ids: Vec<u32> = std::fs::read_to_string(cwd.join("pids"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.trim().parse().ok())
            .collect();
        if ids.len() >= n {
            return ids;
        }
        assert!(Instant::now() < deadline, "the helper recorded {ids:?}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[cfg(unix)]
fn exists(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[cfg(windows)]
fn exists(pid: u32) -> bool {
    let out = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).contains(&format!(",\"{pid}\","))
}

fn assert_gone(ids: &[u32]) {
    let left: Vec<u32> = ids.iter().copied().filter(|id| exists(*id)).collect();
    assert!(left.is_empty(), "still running: {left:?} of {ids:?}");
}

fn options(cwd: &Path, api: &MockApi, helper: String) -> Options {
    Options::builder()
        .cwd(cwd)
        .storage_dir(cwd.join(".store"))
        .base_url(api.base_url())
        .key_helper(helper)
        .build()
        .unwrap()
}

/// Reads the stream up to the turn's result; returns it as JSON.
async fn result_of(stream: &mut MessageStream) -> Value {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let item = tokio::time::timeout(left, stream.next())
            .await
            .expect("a result within the wait")
            .expect("the stream is open")
            .expect("no error");
        if let Message::Result(result) = item {
            return serde_json::to_value(result).unwrap();
        }
    }
}

/// A Client session that sends "Hi" with `helper`; the turn is interrupted once `pids` holds `n`
/// IDs. Returns the result, the recorded IDs (checked gone when the result was read), the helper's
/// run count and the requests the mock received.
async fn interrupted(
    name: &str,
    helper: String,
    answers: Vec<Response>,
    ids: usize,
) -> (Value, usize, usize) {
    let cwd = temp(name);
    let api = MockApi::start().await.unwrap();
    for a in answers {
        api.push(a);
    }
    let (client, mut stream) = Client::connect(options(&cwd, &api, helper)).await.unwrap();
    client.send("Hi").await.unwrap();
    let recorded = recorded(&cwd, ids).await;
    let interrupt = tokio::spawn({
        let client = client.clone();
        async move { client.interrupt().await }
    });
    let result = result_of(&mut stream).await;
    assert_gone(&recorded);
    tokio::time::timeout(WAIT, interrupt)
        .await
        .expect("the interrupt returns")
        .unwrap()
        .unwrap();
    client.close().await.unwrap();
    (result, runs(&cwd), api.requests().len())
}

fn successes(n: usize) -> Vec<Response> {
    (0..n).map(|_| Response::sse(fixtures::TEXT)).collect()
}

fn assert_setup_failed(result: &Value) {
    assert_eq!(result["subtype"], "error_during_execution", "{result}");
    assert_eq!(result["terminal_reason"], "turn_setup_failed", "{result}");
}

// C001-TS-02101: an interrupt before the first request ends the turn's setup.

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02101_the_first_run_waits() {
    let (result, runs, requests) =
        interrupted("02101a", numbered(&sleep_then("key-a")), successes(2), 2).await;
    assert_setup_failed(&result);
    assert_eq!((runs, requests), (1, 0));
}

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02101_the_second_attempt_waits_after_a_failed_first_one() {
    let helper = numbered(&format!(
        "if [ $n -eq 1 ]; then exit 1; fi; {}",
        sleep_then("key-a")
    ));
    let (result, runs, requests) = interrupted("02101b", helper, successes(2), 2).await;
    assert_setup_failed(&result);
    assert_eq!((runs, requests), (2, 0));
}

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02101_the_run_ignores_termination_requests() {
    let (result, runs, requests) =
        interrupted("02101c", numbered(&ignoring_termination()), successes(2), 3).await;
    assert_setup_failed(&result);
    assert_eq!((runs, requests), (1, 0));
}

// C001-TS-02102: an interrupt during the rerun after HTTP 401 or 403.

/// Prints "key-1" on run 1 and runs "sleep 60; printf key-2" on later runs.
fn key_1_then_sleep() -> String {
    numbered(&format!(
        "if [ $n -eq 1 ]; then printf key-1; exit 0; fi; {}",
        sleep_then("key-2")
    ))
}

async fn ts_02102(status: u16, error_type: &str) {
    let mut answers = vec![Response::error(status, error_type, "rejected")];
    answers.extend(successes(2));
    let (result, runs, requests) =
        interrupted(&format!("02102-{status}"), key_1_then_sleep(), answers, 2).await;
    assert_eq!(result["subtype"], "error_during_execution", "{result}");
    assert_eq!(result["terminal_reason"], "aborted_streaming", "{result}");
    assert_eq!((runs, requests), (2, 1), "{status}");
}

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02102_rerun_after_http_401() {
    ts_02102(401, "authentication_error").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02102_rerun_after_http_403() {
    ts_02102(403, "permission_error").await;
}

// C001-TS-02103: a cancel ends the stream with the cancellation error.

/// The items of `stream` until it ends; the recorded IDs are checked gone when the last arrives.
async fn rest<S>(stream: &mut S, ids: &[u32]) -> Vec<Result<Message, Error>>
where
    S: futures_util::Stream<Item = Result<Message, Error>> + Unpin,
{
    let mut items = Vec::new();
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match tokio::time::timeout(left, stream.next())
            .await
            .expect("the stream ends")
        {
            Some(item) => {
                let last = item.is_err();
                items.push(item);
                if last {
                    assert_gone(ids);
                }
            }
            None => return items,
        }
    }
}

fn assert_cancelled(items: &[Result<Message, Error>]) {
    assert!(
        matches!(items.last(), Some(Err(Error::Cancelled))),
        "{items:?}"
    );
    assert!(
        !items.iter().any(|i| matches!(i, Ok(Message::Result(_)))),
        "{items:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02103_a_query_during_the_first_run() {
    let cwd = temp("02103a");
    let api = MockApi::start().await.unwrap();
    for a in successes(2) {
        api.push(a);
    }
    let mut q = query("Hi", options(&cwd, &api, numbered(&sleep_then("key-a"))));
    let handle = q.cancel_handle();
    // The query starts its turn when the stream is polled; its init message comes first.
    let ids = loop {
        tokio::select! {
            item = q.next() => match item {
                Some(Ok(Message::System(_))) => {}
                other => panic!("an item before the helper waited: {other:?}"),
            },
            ids = recorded(&cwd, 2) => break ids,
        }
    };
    handle.cancel();
    let items = rest(&mut q, &ids).await;
    assert_cancelled(&items);
    assert_eq!((runs(&cwd), api.requests().len()), (1, 0));
}

#[tokio::test(flavor = "multi_thread")]
async fn key_helper_interrupt_ts_02103_a_client_session_during_the_rerun_after_http_401() {
    let cwd = temp("02103b");
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(401, "authentication_error", "rejected"));
    for a in successes(2) {
        api.push(a);
    }
    let (client, mut stream) = Client::connect(options(&cwd, &api, key_1_then_sleep()))
        .await
        .unwrap();
    client.send("Hi").await.unwrap();
    let ids = recorded(&cwd, 2).await;
    client.cancel();
    let items = rest(&mut stream, &ids).await;
    assert_cancelled(&items);
    assert_eq!((runs(&cwd), api.requests().len()), (2, 1));
}
