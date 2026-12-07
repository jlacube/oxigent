//! C001-T-093: C001-NFR-008 kill injection (C001-TC-096; C001-TS-0922), run in release builds.
//!
//! The child is this test binary again, selected by an environment variable (fixture
//! `kill-child`, sweep SW-B-11). It runs a scripted 5-turn session against the mock Messages API
//! server, whose answers come after 50 ms; each turn makes one Bash call that creates a marker
//! file in the test's own directory and then sleeps (the CAP-09 `/tmp` convention of
//! C001-TS-0922). The child prints each transcript record once its append has returned.
//!
//! The parent waits for the first reported record, kills the child (`Child::kill`: SIGKILL on
//! Linux and macOS, `TerminateProcess` on Windows) at a seeded random point between that report
//! and the child's expected end, and draws again when the child had already ended. After a kill
//! inside the run it removes the markers, resumes the session, and checks that:
//!
//! - the transcript still holds every reported record, and the resumed request carries every
//!   reported message (C001-NFR-008: only the record being written at the kill may be missing);
//! - each tool call without a result before the resume gets an error tool result stating that
//!   the call was interrupted (C001-TS-0922);
//! - no marker comes back: the resumed session does not rerun a tool (RC-09).
//!
//! The 200-run loop has `nfr_loop` in its name and is ignored in the default test jobs; the `nfr`
//! job runs it on Linux, macOS and Windows with `-- --ignored` (sweep SW-B-10, Q-slownfr-01). The
//! smoke test runs 3 kills in the default `test` job. Reports go to
//! `target/nfr-reports/kill-injection-report/` (C001-DOD-023).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use oxigent::{Client, Error, Message, OptionsBuilder, SessionId, query};
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response, tool_call};

const CHILD: &str = "OXIGENT_NFR008_CHILD";
/// The child's entry: the smoke test, which is not ignored, so the child runs with or without
/// `--ignored` in the parent.
const SMOKE: &str = "nfr008_ts_0922_kill_injection_smoke";
const TURNS: u32 = 5;

/// A root holding the working directory, the storage directory and the markers.
struct Dirs {
    root: PathBuf,
    cwd: PathBuf,
    storage: PathBuf,
}

impl Dirs {
    fn new() -> Self {
        let root = temp_dir("nfr008");
        let cwd = root.join("proj");
        std::fs::create_dir_all(&cwd).unwrap();
        let storage = root.join("store");
        Self { root, cwd, storage }
    }

    fn marker(&self, turn: u32) -> PathBuf {
        self.root.join(format!("marker-{turn}"))
    }

    fn markers(&self) -> Vec<PathBuf> {
        (1..=TURNS)
            .map(|t| self.marker(t))
            .filter(|m| m.exists())
            .collect()
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn builder(api: &MockApi, cwd: &Path, storage: &Path) -> OptionsBuilder {
    scrubbed("nfr008")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(cwd)
        .storage_dir(storage)
        .persist_session(true)
        .allowed_tools(["Bash"])
}

/// A path as the model writes it in a tool input, with forward slashes.
fn slashed(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// Every transcript under `storage`.
fn transcripts(storage: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for project in std::fs::read_dir(storage.join("projects"))
        .into_iter()
        .flatten()
        .flatten()
    {
        for file in std::fs::read_dir(project.path().join("sessions"))
            .into_iter()
            .flatten()
            .flatten()
        {
            if file.path().extension().is_some_and(|e| e == "jsonl") {
                found.push(file.path());
            }
        }
    }
    found
}

/// The complete lines of `path`, parsed.
fn records(path: &Path) -> Vec<Value> {
    let bytes = std::fs::read(path).unwrap();
    let end = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    bytes[..end]
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect()
}

/// The child: 5 turns, each a Bash call that creates its marker and sleeps, then an answer.
async fn child(cwd: &str, storage: &str, root: &str) {
    let api = MockApi::start().await.unwrap();
    for turn in 1..=TURNS {
        let marker = format!("{root}/marker-{turn}");
        api.push(
            Response::sse(&tool_call(
                &format!("msg_c{turn}"),
                &format!("toolu_{turn}"),
                "Bash",
                &json!({"command": format!("touch '{marker}' && sleep 0.2 && echo {turn}")}),
            ))
            .header_delay(Duration::from_millis(50)),
        );
        api.push(
            Response::sse(&text_response(
                &format!("msg_t{turn}"),
                &format!("answer {turn}"),
            ))
            .header_delay(Duration::from_millis(50)),
        );
    }
    let options = builder(&api, Path::new(cwd), Path::new(storage))
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    let id = client.session_id().to_string();
    let storage = PathBuf::from(storage);
    // Prints each transcript line once it is complete in the file, so its append has returned.
    std::thread::spawn(move || {
        let mut printed = 0;
        loop {
            if let Some(path) = transcripts(&storage)
                .into_iter()
                .find(|p| p.to_string_lossy().contains(&id))
            {
                let lines = records(&path);
                for line in &lines[printed..] {
                    println!("\nRECORD {line}");
                }
                printed = lines.len();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    });
    for turn in 1..=TURNS {
        client.send(format!("turn {turn}")).await.unwrap();
        while let Some(item) = stream.next().await {
            if matches!(item, Ok(Message::Result(_))) {
                break;
            }
        }
    }
    std::thread::sleep(Duration::from_millis(50));
    println!("\nEND");
    client.close().await.unwrap();
}

fn spawn_child(dirs: &Dirs) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args([SMOKE, "--exact", "--nocapture", "--test-threads=1"])
        .env(
            CHILD,
            format!(
                "{}|{}|{}",
                dirs.cwd.display(),
                dirs.storage.display(),
                slashed(&dirs.root)
            ),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

/// Reads the child's output in a thread; returns a receiver of its lines.
fn lines_of(child: &mut Child) -> Receiver<String> {
    let out = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    rx
}

/// Windows: ends what the killed child left running and returns one line ("<pid> <name>") per
/// process found. `TerminateProcess` ends the child alone; a child process it started (the Bash
/// tool's `bash`) normally ends by itself, but d052-repro 47807610825 attempt 4 job 4 kept an
/// orphan `bash` started during this test for 77 minutes. Its inherited copy of the test step's
/// output pipe kept `cargo test | Tee-Object` from ending after every test had passed. The
/// orphans still name the dead child as their parent, so they are found by that ID and ended
/// with their own trees. Linux and macOS: nothing to do (the Bash call ends within 200 ms).
fn reap_orphans(pid: u32) -> Vec<String> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let script = format!(
        "Get-CimInstance Win32_Process -Filter 'ParentProcessId={pid}' | ForEach-Object {{ \"$($_.ProcessId) $($_.Name)\"; taskkill /T /F /PID $_.ProcessId *> $null }}"
    );
    match Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(Stdio::null())
        .output()
    {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect(),
        Err(e) => vec![format!("orphan query failed: {e}")],
    }
}

/// A small seeded generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % n.max(1)
    }
}

fn seed() -> u64 {
    std::env::var("OXIGENT_NFR008_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            u64::try_from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
                    % u128::from(u64::MAX),
            )
            .unwrap()
                | 1
        })
}

/// The IDs of the tool calls of `records` that have no result.
fn unanswered(records: &[Value]) -> BTreeSet<String> {
    let mut calls = BTreeSet::new();
    let mut results = BTreeSet::new();
    for record in records.iter().filter(|r| r["kind"] == "message") {
        for block in record["content"].as_array().into_iter().flatten() {
            match block["type"].as_str() {
                Some("tool_use") => {
                    calls.insert(block["id"].as_str().unwrap().to_owned());
                }
                Some("tool_result") => {
                    results.insert(block["tool_use_id"].as_str().unwrap().to_owned());
                }
                _ => {}
            }
        }
    }
    calls.difference(&results).cloned().collect()
}

/// The outcome of one kill inside the run.
struct Kill {
    reported: usize,
    interrupted: usize,
}

/// Resumes the killed session and checks it; panics with the seed on a failure.
async fn check(seed: u64, dirs: &Dirs, reported: &[Value]) -> Kill {
    let id: SessionId = reported[0]["session_id"].as_str().unwrap().parse().unwrap();
    let file = transcripts(&dirs.storage)
        .into_iter()
        .find(|p| p.file_stem().unwrap().to_str().unwrap() == id.to_string())
        .unwrap_or_else(|| panic!("seed {seed}: no transcript of {id}"));
    let on_disk = records(&file);
    assert!(
        on_disk.len() >= reported.len() && on_disk[..reported.len()] == reported[..],
        "seed {seed}: reported records lost"
    );
    let open = unanswered(&on_disk);
    if !open.is_empty() {
        // A Bash process started before the kill outlives it; let it finish before the markers
        // are removed, so a marker seen after the resume can only come from a rerun.
        std::thread::sleep(Duration::from_millis(700));
    }
    for marker in dirs.markers() {
        std::fs::remove_file(marker).unwrap();
    }
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_r", "ok")));
    let options = builder(&api, &dirs.cwd, &dirs.storage)
        .resume(id.to_string())
        .build()
        .unwrap();
    let mut stream = query("resumed".to_owned(), options);
    while let Some(item) = stream.next().await {
        item.unwrap_or_else(|e: Error| panic!("seed {seed}: resume failed: {e}"));
    }
    // Every reported message reaches the resumed request, in order.
    let sent = api.requests()[0].body["messages"].clone();
    let sent = sent.as_array().unwrap();
    let messages: Vec<&Value> = reported.iter().filter(|r| r["kind"] == "message").collect();
    assert!(sent.len() > messages.len(), "seed {seed}");
    for (record, sent) in messages.iter().zip(sent) {
        assert_eq!(record["role"], sent["role"], "seed {seed}");
        assert_eq!(record["content"], sent["content"], "seed {seed}");
    }
    // Each call left without a result has an interrupted error result (C001-TS-0922).
    let after = records(&file);
    let interrupted: Vec<&Value> = after
        .iter()
        .filter(|r| r["origin"] == "interrupted")
        .flat_map(|r| r["content"].as_array().into_iter().flatten())
        .collect();
    for id in &open {
        let block = interrupted
            .iter()
            .find(|b| b["tool_use_id"] == id.as_str())
            .unwrap_or_else(|| panic!("seed {seed}: no interrupted result for {id}"));
        assert_eq!(block["is_error"], true, "seed {seed}: {block}");
        assert!(
            block.to_string().to_lowercase().contains("interrupted"),
            "seed {seed}: {block}"
        );
        assert!(
            sent.iter().any(|m| m["content"]
                .to_string()
                .contains(&format!("\"tool_use_id\":\"{id}\""))),
            "seed {seed}: the result of {id} is not sent"
        );
    }
    assert!(
        unanswered(&after).is_empty(),
        "seed {seed}: a call is still without a result"
    );
    // No tool ran again.
    let rerun = dirs.markers();
    assert!(
        rerun.is_empty(),
        "seed {seed}: rerun tool created {rerun:?}"
    );
    Kill {
        reported: reported.len(),
        interrupted: open.len(),
    }
}

/// Runs until `kills` kills fell inside the run; writes the report under `name`.
async fn kill_injection(kills: u32, name: &str) {
    let seed = seed();
    println!("C001-TC-096 seed {seed}");
    let mut rng = Rng(seed);
    let (mut inside, mut draws, mut while_tool_ran) = (0u32, 0u32, 0u32);
    let mut reported_counts = Vec::new();
    let mut orphans: Vec<String> = Vec::new();
    let started = Instant::now();
    // The expected length of the child's run after its first record, widened by every run that
    // ended before its kill; starts at 10 answers of 50 ms and 5 Bash calls of 200 ms.
    let mut span = Duration::from_millis(1500);
    while inside < kills {
        draws += 1;
        assert!(
            draws < kills * 4 + 20,
            "seed {seed}: too few kills inside the run"
        );
        let dirs = Dirs::new();
        let mut child = spawn_child(&dirs);
        let rx = lines_of(&mut child);
        let mut reported: Vec<Value> = Vec::new();
        let first = loop {
            let line = rx
                .recv_timeout(Duration::from_secs(60))
                .unwrap_or_else(|_| panic!("seed {seed}: no first record"));
            if let Some(r) = line.trim().strip_prefix("RECORD ") {
                reported.push(serde_json::from_str(r).unwrap());
                break Instant::now();
            }
        };
        let point = Duration::from_millis(rng.below(u64::try_from(span.as_millis()).unwrap()));
        let mut ended = false;
        while first.elapsed() < point {
            if let Ok(line) = rx.try_recv() {
                if let Some(r) = line.trim().strip_prefix("RECORD ") {
                    reported.push(serde_json::from_str(r).unwrap());
                } else if line.trim().ends_with("END") {
                    ended = true;
                }
            } else {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let running = child.try_wait().unwrap().is_none() && !ended;
        let child_id = child.id();
        child.kill().unwrap();
        child.wait().unwrap();
        if !running {
            orphans.extend(reap_orphans(child_id));
            span = span.max(first.elapsed());
            continue;
        }
        while let Ok(line) = rx.try_recv() {
            if let Some(r) = line.trim().strip_prefix("RECORD ") {
                reported.push(serde_json::from_str(r).unwrap());
            }
        }
        inside += 1;
        let kill = check(seed, &dirs, &reported).await;
        if kill.interrupted > 0 {
            while_tool_ran += 1;
        }
        reported_counts.push(kill.reported);
        // After the checks, so a Bash process that outlives the kill still runs as it would.
        orphans.extend(reap_orphans(child_id));
    }
    for orphan in &orphans {
        println!("C001-TC-096 seed {seed}: reaped a process the killed child left: {orphan}");
    }
    let report = json!({
        "nfr": "C001-NFR-008",
        "test_case": "C001-TC-096",
        "scenario": "C001-TS-0922",
        "platform": std::env::consts::OS,
        "seed": seed,
        "kills_inside_the_run": inside,
        "resumed_with_every_reported_record": inside,
        "draws": draws,
        "draws_after_the_child_ended": draws - inside,
        "kills_while_a_tool_ran": while_tool_ran,
        "reported_records_per_kill": reported_counts,
        "span_ms": span.as_millis(),
        "orphans_reaped": orphans,
        "elapsed_s": started.elapsed().as_secs(),
    });
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
    );
    let dir = target.join("nfr-reports").join("kill-injection-report");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}-{}.json", std::env::consts::OS));
    std::fs::write(&file, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!(
        "C001-TC-096 seed {seed}: {inside} kills inside the run ({while_tool_ran} while a tool ran), {draws} draws; report {}",
        file.display()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn nfr008_ts_0922_kill_injection_smoke() {
    if let Ok(spec) = std::env::var(CHILD) {
        let parts: Vec<&str> = spec.split('|').collect();
        child(parts[0], parts[1], parts[2]).await;
        return;
    }
    kill_injection(3, "nfr008_kill-smoke").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "nfr"]
async fn nfr008_nfr_loop_kill_injection_200_runs() {
    kill_injection(200, "nfr008_kill").await;
}
