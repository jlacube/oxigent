//! C001-TC-125 (C001-T-072; D-066, C001-REQ-1113 to C001-REQ-1115): the OS-version lookup of the
//! environment block, C001-TS-1138 to C001-TS-1142, through the lookup seam of the CAP-11 test
//! setup (the `lookup-seam` feature of `oxigent-core`).
//!
//! The lookup runs at most once per process, so each scenario is a parent test that re-runs this
//! binary with only its child test; the child sets the seam before its first environment block.
//! Outside the child role a child test does nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use oxigent::{OptionsBuilder, SystemPrompt, query};
use oxigent_core::prompt::environment::seam::{self, LookupSeam};
use oxigent_it::mock_api::{MockApi, Response};
use support::{scrubbed, temp_dir, text_response};

/// Set in a child test process.
const CHILD: &str = "OXI_OS_VERSION_CHILD";

fn is_child() -> bool {
    std::env::var_os(CHILD).is_some()
}

/// The parent of a scenario: re-runs this binary with only `child` and checks that it passed.
fn parent(child: &str) {
    if is_child() {
        return;
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", child, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && text.contains("1 passed"),
        "the child {child} failed:\n{text}"
    );
}

#[cfg_attr(target_os = "linux", allow(dead_code))] // the Windows and macOS rows use it
fn fake() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fake-version"))
}

#[cfg_attr(target_os = "linux", allow(dead_code))] // the Windows and macOS rows use it
fn fake_seam(args: &[&str], limit_ms: u64) -> LookupSeam {
    LookupSeam {
        program: Some(fake()),
        args: Some(args.iter().map(Into::into).collect()),
        limit: Some(Duration::from_millis(limit_ms)),
        ..LookupSeam::default()
    }
}

fn builder(api: &MockApi, name: &str) -> OptionsBuilder {
    scrubbed(name)
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .system_prompt(SystemPrompt::Preset { append: None })
}

/// The environment block of the system prompt of a request body.
fn block_of(body: &serde_json::Value) -> String {
    let system = match &body["system"] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<String>(),
        other => panic!("no system prompt: {other}"),
    };
    let (_, block) = system.rsplit_once("\n\n").unwrap();
    assert!(block.starts_with("<environment>"), "{block}");
    block.to_owned()
}

fn version_of(block: &str) -> String {
    block
        .lines()
        .find_map(|l| l.strip_prefix("OS version: "))
        .unwrap()
        .to_owned()
}

/// The block's version for a program that wrote `v`: macOS adds its prefix, as the release
/// lookup does (C001-IF-012 §9 item 7).
#[cfg_attr(target_os = "linux", allow(dead_code))] // the Windows and macOS rows use it
fn as_reported(v: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("macOS {v}")
    } else {
        v.to_owned()
    }
}

/// Runs a one-turn query; returns the first request's environment block and the time from the
/// query start to that request.
async fn first_block(name: &str, prompt: &str) -> (String, Duration) {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    let started = Instant::now();
    let mut stream = query(prompt.to_owned(), builder(&api, name).build().unwrap());
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
    let elapsed = started.elapsed();
    (block_of(&api.requests()[0].body), elapsed)
}

#[cfg_attr(target_os = "linux", allow(dead_code))] // the Windows and macOS rows use it
fn unknown() -> String {
    "unknown".to_owned()
}

#[cfg_attr(target_os = "linux", allow(dead_code))] // the Windows and macOS rows use it
fn lines(path: &Path) -> usize {
    std::fs::read_to_string(path)
        .map(|t| t.lines().count())
        .unwrap_or(0)
}

// C001-TS-1139: a lookup that gives no version leaves the version unknown (Windows, macOS).

#[cfg(any(windows, target_os = "macos"))]
async fn ts_1139(program: Option<PathBuf>, args: &[&str]) {
    let mut seam = fake_seam(args, 1_000);
    if program.is_some() {
        seam.program = program;
    }
    seam::set(seam).unwrap();
    let (block, elapsed) = first_block("ts1139", "Where am I?").await;
    assert_eq!(version_of(&block), "unknown", "{block}");
    assert!(block.contains("Working directory: "), "{block}");
    assert!(
        block.contains(&format!("Platform: {}\n", std::env::consts::OS)),
        "{block}"
    );
    assert!(block.contains("Shell: "), "{block}");
    assert!(
        elapsed < Duration::from_secs(5),
        "first request after {elapsed:?}"
    );
}

macro_rules! ts_1139_row {
    ($parent:ident, $child:ident, $program:expr, $args:expr) => {
        #[cfg(any(windows, target_os = "macos"))]
        #[test]
        fn $parent() {
            parent(stringify!($child));
        }

        #[cfg(any(windows, target_os = "macos"))]
        #[tokio::test]
        async fn $child() {
            if is_child() {
                ts_1139($program, $args).await;
            }
        }
    };
}

ts_1139_row!(
    ts_1139_fails_to_start,
    os_child_ts_1139_fails_to_start,
    Some(
        temp_dir("ts1139-missing")
            .join("missing")
            .join("no-such-program")
    ),
    &[]
);
ts_1139_row!(
    ts_1139_exits_with_a_non_zero_status,
    os_child_ts_1139_exits_with_a_non_zero_status,
    None,
    &["--out", "10.0.1", "--code", "3"]
);
ts_1139_row!(
    ts_1139_writes_only_white_space,
    os_child_ts_1139_writes_only_white_space,
    None,
    &["--out", "  \\r\\n\\t \\r\\n", "--code", "0"]
);
ts_1139_row!(
    ts_1139_writes_nothing,
    os_child_ts_1139_writes_nothing,
    None,
    &["--code", "0"]
);
ts_1139_row!(
    ts_1139_exceeds_its_time_limit,
    os_child_ts_1139_exceeds_its_time_limit,
    None,
    &["--out", "10.0.1", "--wait-ms", "30000"]
);

// C001-TS-1140: an unreadable Linux version file leaves the version unknown (Linux).

#[cfg(target_os = "linux")]
async fn ts_1140(make_directory: bool) {
    let tmp = temp_dir("ts1140");
    let file = tmp.join("osrelease");
    if make_directory {
        std::fs::create_dir_all(&file).unwrap();
    }
    seam::set(LookupSeam {
        linux_version_file: Some(file),
        ..LookupSeam::default()
    })
    .unwrap();
    let (block, _) = first_block("ts1140", "Where am I?").await;
    assert_eq!(version_of(&block), "unknown", "{block}");
}

#[cfg(target_os = "linux")]
#[test]
fn ts_1140_does_not_exist() {
    parent("os_child_ts_1140_does_not_exist");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn os_child_ts_1140_does_not_exist() {
    if is_child() {
        ts_1140(false).await;
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ts_1140_is_a_directory() {
    parent("os_child_ts_1140_is_a_directory");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn os_child_ts_1140_is_a_directory() {
    if is_child() {
        ts_1140(true).await;
    }
}

// C001-TS-1141: a later session keeps the first lookup's outcome and does not repeat the lookup.

#[cfg(any(windows, target_os = "macos"))]
async fn ts_1141(behaviour: &[&str], version: &str) {
    let tmp = temp_dir("ts1141");
    let log = tmp.join("starts.log");
    let log_arg = log.display().to_string();
    let mut args = vec!["--log", log_arg.as_str()];
    args.extend_from_slice(behaviour);
    seam::set(fake_seam(&args, 1_000)).unwrap();
    let (first, _) = first_block("ts1141-a", "Hi").await;
    assert_eq!(version_of(&first), version, "{first}");
    let (second, _) = first_block("ts1141-b", "Where am I?").await;
    assert_eq!(version_of(&second), version, "{second}");
    assert_eq!(lines(&log), 1, "the lookup ran once");
    // The seam is refused once the lookup has run (a stale value cannot pass a test).
    assert!(seam::set(LookupSeam::default()).is_err());
}

macro_rules! ts_1141_row {
    ($parent:ident, $child:ident, $behaviour:expr, $version:expr) => {
        #[cfg(any(windows, target_os = "macos"))]
        #[test]
        fn $parent() {
            parent(stringify!($child));
        }

        #[cfg(any(windows, target_os = "macos"))]
        #[tokio::test]
        async fn $child() {
            if is_child() {
                ts_1141($behaviour, &$version).await;
            }
        }
    };
}

ts_1141_row!(
    ts_1141_a_version,
    os_child_ts_1141_a_version,
    &["--out", "10.0.1", "--code", "0"],
    as_reported("10.0.1")
);
ts_1141_row!(
    ts_1141_a_non_zero_exit,
    os_child_ts_1141_a_non_zero_exit,
    &["--code", "3"],
    unknown()
);
ts_1141_row!(
    ts_1141_the_time_limit_reached,
    os_child_ts_1141_the_time_limit_reached,
    &["--out", "10.0.1", "--wait-ms", "30000"],
    unknown()
);

// C001-TS-1142: a lookup stopped by a cancel of the session start runs again at the next start.

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn ts_1142_a_cancelled_lookup_runs_again() {
    parent("os_child_ts_1142_a_cancelled_lookup_runs_again");
}

#[cfg(any(windows, target_os = "macos"))]
#[tokio::test]
async fn os_child_ts_1142_a_cancelled_lookup_runs_again() {
    if !is_child() {
        return;
    }
    let tmp = temp_dir("ts1142");
    let log = tmp.join("starts.log");
    let log_arg = log.display().to_string();
    seam::set(fake_seam(
        &[
            "--log",
            &log_arg,
            "--out",
            "10.0.1",
            "--wait-ms",
            "30000",
            "--wait-first-only",
        ],
        60_000,
    ))
    .unwrap();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    let mut first = query("Hi".to_owned(), builder(&api, "ts1142-a").build().unwrap());
    // Poll the first query until its lookup has started, then cancel it.
    let deadline = Instant::now() + Duration::from_secs(20);
    while lines(&log) == 0 {
        assert!(Instant::now() < deadline, "the lookup did not start");
        let _ = tokio::time::timeout(Duration::from_millis(50), first.next()).await;
    }
    first.cancel();
    let mut last = None;
    while let Some(item) = first.next().await {
        last = Some(item);
    }
    assert!(
        matches!(last, Some(Err(oxigent::Error::Cancelled))),
        "the first query ends with the cancellation error: {last:?}"
    );
    assert!(api.requests().is_empty(), "no request of the first query");
    let (block, _) = first_block("ts1142-b", "Where am I?").await;
    assert_eq!(version_of(&block), as_reported("10.0.1"), "{block}");
    assert_eq!(lines(&log), 2, "the cancelled lookup ran again");
}

// C001-TS-1138: the OS-version lookup runs off the runtime's console (Windows).

#[cfg(windows)]
#[test]
fn ts_1138_the_lookup_runs_off_the_runtimes_console() {
    use oxigent_it::console::{Console, helper, runtime_process};
    if oxigent_it::console::is_child() {
        return;
    }
    let _ = helper();
    let (passed, output) = runtime_process(
        "os_child_ts_1138_the_lookup_runs_off_the_runtimes_console",
        Console::New,
    );
    assert!(passed, "the runtime test process failed:\n{output}");
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_child_ts_1138_the_lookup_runs_off_the_runtimes_console() {
    use oxigent_it::console::{helper, holds_none, probe_lines, read_list};
    if !oxigent_it::console::is_child() {
        return;
    }
    let tmp = temp_dir("ts1138");
    let probe_log = tmp.join("probe.log");
    let helper = helper();
    // cmd /D /C removes the first and the last quote of a command line with more than two, so
    // the line carries one more pair around it. cmd cannot start a program by a verbatim
    // (`\\?\`) path, the form the helper's canonical path takes.
    let plain = |p: &Path| {
        let text = p.display().to_string();
        text.strip_prefix(r"\\?\")
            .map_or(text.clone(), str::to_owned)
    };
    let line = format!(
        "\"\"{}\" 1500 >> \"{}\" & ver\"",
        plain(&helper),
        plain(&probe_log)
    );
    seam::set(LookupSeam {
        program: Some(PathBuf::from("cmd")),
        args: Some(vec!["/D".into(), "/C".into()]),
        raw_command_line: Some(line.into()),
        ..LookupSeam::default()
    })
    .unwrap();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    let options = builder(&api, "ts1138").build().unwrap();
    let run = tokio::spawn(async move {
        let mut stream = query("Where am I?".to_owned(), options);
        while let Some(item) = stream.next().await {
            item.unwrap();
        }
    });
    // While the probe waits, the runtime's console list holds no process of the tree.
    let deadline = Instant::now() + Duration::from_secs(20);
    let probe = loop {
        let text = std::fs::read_to_string(&probe_log).unwrap_or_default();
        if let Some(probe) = probe_lines(&text).into_iter().next() {
            break probe;
        }
        assert!(
            Instant::now() < deadline,
            "no probe line; the query ended: {}; requests: {:?}",
            run.is_finished(),
            api.requests().first().map(|r| block_of(&r.body))
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    let list = read_list(&helper);
    assert!(
        holds_none(list.as_deref(), &[probe.pid]),
        "the runtime's console list {list:?} holds the probe {}",
        probe.pid
    );
    run.await.unwrap();
    let probes = probe_lines(&std::fs::read_to_string(&probe_log).unwrap());
    assert_eq!(probes.len(), 1, "exactly one probe line");
    assert!(
        !probes[0]
            .console
            .as_deref()
            .unwrap_or_default()
            .contains(&std::process::id()),
        "the probe's console holds the runtime process"
    );
    let own = Command::new("cmd")
        .args(["/D", "/C", "ver"])
        .output()
        .unwrap();
    let expected = String::from_utf8_lossy(&own.stdout).trim().to_owned();
    assert_eq!(version_of(&block_of(&api.requests()[0].body)), expected);
}
