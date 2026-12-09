//! C001-TC-007 (C001-T-028): a query runs in-process and starts no child process
//! (C001-REQ-0102). The child processes of the test process are sampled every 10 ms during each
//! query by one long-lived helper process (`sh` with `ps` on Unix, PowerShell on Windows), whose
//! own ID is left out of the samples. C001-TS-01003 (a tool-using query on the mocked model
//! client) and C001-TS-01004 (`query()` over HTTP against the mock Messages API server).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-core/tests/common/mod.rs"]
mod common;

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{Message, Options, ResultSubtype, query};
use oxigent_core::session::start_query;
use oxigent_it::mock_api::{MockApi, Response, fixtures};
use oxigent_model::mock::MockModelClient;
use serde_json::json;

/// The tests run one at a time: each one's sampler is a child process the other would see.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// One sample: the IDs of the test process's children, without the sampler itself.
type Sample = Vec<u32>;

struct Sampler {
    child: Child,
    samples: Receiver<Sample>,
}

impl Sampler {
    /// Starts the helper and waits for its first sample.
    fn start() -> Self {
        let me = std::process::id();
        let mut command = if cfg!(windows) {
            let script = format!(
                "$p={me}; while ($true) {{ (Get-CimInstance Win32_Process -Filter \"ParentProcessId=$p\").ProcessId; '---'; Start-Sleep -Milliseconds 10 }}"
            );
            let mut c = Command::new("powershell");
            c.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
            c
        } else {
            let script = format!(
                "while :; do ps -A -o ppid= -o pid= | awk '$1 == {me} {{ print $2 }}'; echo ---; sleep 0.01; done"
            );
            let mut c = Command::new("sh");
            c.args(["-c", &script]);
            c
        };
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::null())
            .spawn()
            .expect("sampler");
        let helper = child.id();
        let stdout = child.stdout.take().expect("stdout");
        let (tx, samples) = channel();
        std::thread::spawn(move || {
            let mut current = Vec::new();
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                let line = line.trim();
                if line == "---" {
                    if tx.send(std::mem::take(&mut current)).is_err() {
                        break;
                    }
                } else if let Ok(pid) = line.parse::<u32>()
                    && pid != helper
                {
                    current.push(pid);
                }
            }
        });
        let sampler = Self { child, samples };
        sampler
            .samples
            .recv_timeout(Duration::from_secs(60))
            .expect("the sampler's first sample");
        sampler
    }

    /// Takes one more complete sample after the query, stops the helper and returns every
    /// sample taken since the first one.
    fn finish(mut self) -> Vec<Sample> {
        let mut all = Vec::new();
        while let Ok(sample) = self.samples.try_recv() {
            all.push(sample);
        }
        all.push(
            self.samples
                .recv_timeout(Duration::from_secs(60))
                .expect("a sample after the query"),
        );
        let _ = self.child.kill();
        let _ = self.child.wait();
        all
    }
}

/// Given of C001-TS-01003 and C001-TS-01004 (erratum E-001 to C001-AC-0102.1, cnd-0088): the
/// process's OS-version lookup has completed (C001-REQ-1115). It is a start that C001-REQ-1113
/// allows, and it runs once per process, so it is done before the sampling starts.
async fn os_version_lookup_completed() {
    let version = oxigent_core::prompt::environment::os_version().await;
    assert!(!version.is_empty());
}

fn assert_no_child(samples: &[Sample]) {
    assert!(!samples.is_empty());
    for sample in samples {
        assert!(sample.is_empty(), "child processes seen: {sample:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ts_01003_a_tool_using_query_starts_no_child_process() {
    let _serial = SERIAL.lock().await;
    let echo = common::Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(common::response(
        "msg_1",
        &[common::echo_call("t1", json!({"text": "ping"}))],
        "tool_use",
    ));
    mock.push(common::response(
        "msg_2",
        &[common::text("pong")],
        "end_turn",
    ));
    os_version_lookup_completed().await;
    let sampler = Sampler::start();
    let stream = start_query(
        common::spec_with(std::slice::from_ref(&echo)),
        Arc::new(mock),
        common::prompt("Ping"),
    );
    let messages: Vec<_> = stream.collect().await;
    let samples = sampler.finish();
    assert_no_child(&samples);
    assert_eq!(echo.calls(), 1);
    let Some(Message::Result(result)) = messages.last() else {
        panic!("a result last")
    };
    assert_eq!(result.subtype, ResultSubtype::Success);
}

#[tokio::test(flavor = "multi_thread")]
async fn ts_01004_the_real_model_client_talks_http_in_process() {
    let _serial = SERIAL.lock().await;
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT));
    let dir = std::env::temp_dir().join(format!("oxigent-in-process-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&dir)
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("NO_PROXY", "*")
        .build()
        .expect("built");
    os_version_lookup_completed().await;
    let sampler = Sampler::start();
    let messages: Vec<_> = query("Hi", options).collect().await;
    let samples = sampler.finish();
    assert_no_child(&samples);
    assert!(matches!(messages.last(), Some(Ok(Message::Result(_)))));
    let requests = api.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        (requests[0].method.as_str(), requests[0].path.as_str()),
        ("POST", "/v1/messages")
    );
}

/// Self-test: the sampler sees a child process of the test process.
#[tokio::test(flavor = "multi_thread")]
async fn in_process_the_sampler_sees_a_child_process() {
    let _serial = SERIAL.lock().await;
    let sampler = Sampler::start();
    let mut child = if cfg!(windows) {
        Command::new("ping")
            .args(["-n", "3", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
    } else {
        Command::new("sleep").arg("2").spawn()
    }
    .expect("a child");
    let pid = child.id();
    let seen = tokio::task::spawn_blocking(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        while std::time::Instant::now() < deadline {
            if let Ok(sample) = sampler.samples.recv_timeout(Duration::from_secs(5))
                && sample.contains(&pid)
            {
                sampler.finish();
                return true;
            }
        }
        sampler.finish();
        false
    })
    .await
    .expect("joined");
    let _ = child.kill();
    let _ = child.wait();
    assert!(seen, "the sampler did not see child {pid}");
}
