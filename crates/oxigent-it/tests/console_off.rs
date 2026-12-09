//! C001-TC-124 (C001-T-146): no process that the runtime starts in Git Bash joins the runtime's
//! console (C001-REQ-0532, C001-REQ-0242, C001-REQ-0775): C001-TS-0570 to C001-TS-0573,
//! C001-TS-02100 and C001-TS-07546, `@windows-gitbash`, one test per example row, names prefixed
//! `gitbash_`.
//!
//! Each row is a parent test that starts the runtime test process (this binary, re-run with the
//! exact name of the row's `gitbash_child_` test and the child role set) with `CREATE_NEW_CONSOLE`
//! or `DETACHED_PROCESS`; the child runs the scenario and fails by panicking. Outside the child
//! role a `gitbash_child_` test does nothing. Conventions: CAP-05 `acceptance.md`, "Console
//! checks"; test support: `oxigent_it::console`.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use oxigent::{
    BoxFuture, Client, HandlerError, Message, OptionsBuilder, PermissionDecision,
    PermissionHandler, PermissionRequest,
};
use oxigent_core::process::shell::{HostEnv, locate};
use oxigent_it::console::{
    self, Console, Probe, Reads, assert_reads_hold_none, drive_form, helper, is_child, probe_lines,
    runtime_process,
};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response, bash_call, fixtures};
use serde_json::{Value, json};
use support::{against, run, scrubbed, temp_dir, text_response};

const WAIT: Duration = Duration::from_secs(90);

/// The parent of a row: starts its child with `console` and checks that it passed.
fn parent(child: &str, console: Console) {
    if is_child() {
        return;
    }
    let _ = helper();
    let (passed, output) = runtime_process(child, console);
    assert!(passed, "the runtime test process {child} failed:\n{output}");
}

fn exists(pid: u32) -> bool {
    let out = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).contains(&format!(",\"{pid}\","))
}

/// The creation time (Windows file time, UTC) of each process among `ids` that exists now, from
/// one query; a process that does not exist is left out (D-063, cnd-0049).
fn creation_times(ids: &[u32]) -> std::collections::HashMap<u32, i64> {
    let filter = ids
        .iter()
        .map(|id| format!("ProcessId={id}"))
        .collect::<Vec<_>>()
        .join(" OR ");
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "Get-CimInstance Win32_Process -Filter \"{filter}\" | ForEach-Object {{ \"$($_.ProcessId) $($_.CreationDate.ToFileTimeUtc())\" }}"
            ),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "the process query failed: {out:?}");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let (id, time) = l.trim().split_once(' ')?;
            Some((id.parse().ok()?, time.parse().ok()?))
        })
        .collect()
}

fn runtime_pid() -> u32 {
    std::process::id()
}

/// The text of the tool result of `toolu_1` in the requests.
fn tool_result(requests: &[RecordedRequest]) -> Value {
    requests
        .iter()
        .rev()
        .find_map(|r| {
            r.body["messages"].as_array()?.iter().rev().find_map(|m| {
                m["content"]
                    .as_array()?
                    .iter()
                    .find(|c| c["type"] == "tool_result")
                    .cloned()
            })
        })
        .unwrap_or_else(|| panic!("a tool result"))
}

fn text_of(result: &Value) -> String {
    match &result["content"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// The options of a child: Bash allowed, `OXI_PROBE` set to the probe in drive form, and `HOME`
/// an empty directory, so that the Bash tool's prelude sources no `~/.bashrc` of the machine
/// (a developer's profile can take seconds and push a 10 s call past its timeout).
fn bash_options(api: &MockApi, name: &str, w: &Path) -> OptionsBuilder {
    let home = temp_dir(&format!("{name}-home"));
    against(&api.base_url(), name)
        .cwd(w)
        .tools(["Bash"])
        // A redirection is checked as a file write (C001-IF-011 §8): writes inside the working
        // directory are allowed by the acceptEdits mode.
        .allowed_tools(["Bash"])
        .permission_mode(oxigent::PermissionMode::AcceptEdits)
        .env("OXI_PROBE", drive_form(&helper()))
        .env("HOME", home.to_string_lossy())
}

/// Runs one Bash call `command` with `timeout_ms` while the runtime's console list is read;
/// returns the tool result's text, the call's duration and the lists read.
async fn bash(
    name: &str,
    command: &str,
    timeout_ms: u64,
) -> (String, Duration, Vec<Option<Vec<u32>>>) {
    let w = temp_dir(name);
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&bash_call(command, Some(timeout_ms))));
    api.push(Response::sse(&text_response("msg_end", "done")));
    let reads = Reads::start(&helper());
    let started = Instant::now();
    run("Run it", bash_options(&api, name, &w).build().unwrap()).await;
    let took = started.elapsed();
    let lists = reads.finish();
    (text_of(&tool_result(&api.requests())), took, lists)
}

fn assert_off_console(probe: &Probe) {
    assert!(
        !probe
            .console
            .as_deref()
            .is_some_and(|c| c.contains(&runtime_pid())),
        "the probe's console holds the runtime process {}: {probe:?}",
        runtime_pid()
    );
}

// C001-TS-0570: no process of the command's tree joins the runtime's console.

async fn ts_0570(command: &str) {
    let (text, _, lists) = bash("ts0570", command, 30_000).await;
    let probes = probe_lines(&text);
    assert_eq!(probes.len(), 1, "{text:?}");
    assert_off_console(&probes[0]);
    assert_reads_hold_none(&lists, &[probes[0].pid]);
    assert!(!text.contains("[exit code"), "{text:?}");
}

#[test]
fn gitbash_ts_0570_the_probe_is_the_shells_direct_child() {
    parent("gitbash_child_ts_0570_direct", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_0570_direct() {
    if is_child() {
        ts_0570("$OXI_PROBE 2000").await;
    }
}

#[test]
fn gitbash_ts_0570_the_probe_is_started_by_a_nested_bash() {
    parent("gitbash_child_ts_0570_nested", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_0570_nested() {
    if is_child() {
        ts_0570("bash -c '$OXI_PROBE 2000'").await;
    }
}

#[test]
fn gitbash_ts_0570_the_probe_runs_in_the_background() {
    parent("gitbash_child_ts_0570_background", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_0570_background() {
    if is_child() {
        ts_0570("$OXI_PROBE 2000 & wait").await;
    }
}

// C001-TS-0571: output, the empty standard input and the exit code are unchanged.

#[test]
fn gitbash_ts_0571_output_stdin_and_exit_code_unchanged_off_the_console() {
    parent("gitbash_child_ts_0571", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_0571() {
    if !is_child() {
        return;
    }
    let (text, took, _) = bash(
        "ts0571",
        "echo out; echo err 1>&2; read line; echo rc=$?; exit 3",
        10_000,
    )
    .await;
    assert!(
        took < Duration::from_secs(3) + Duration::from_secs(2),
        "{took:?}"
    );
    assert!(text.contains("out\nrc=1"), "{text:?}");
    assert!(text.contains("err"), "{text:?}");
    assert!(text.contains("[exit code 3]"), "{text:?}");
}

// C001-TS-0572: the tree is still terminated as a unit off the console.

/// The command of C001-TS-0572, recording the shell's ID and the probes' lines in `w`.
fn ts_0572_command() -> String {
    // Each probe writes its own file: two processes holding one file open for appending can
    // collide on Windows.
    "cat /proc/$$/winpid > shell.pid; $OXI_PROBE 60000 > probe1.log & $OXI_PROBE 60000 > probe2.log & wait".to_owned()
}

/// Waits until `w` holds the shell's ID and two probe lines; returns the three IDs.
async fn recorded(w: &Path, api: &MockApi) -> Vec<u32> {
    let deadline = Instant::now() + WAIT;
    loop {
        let shell: Option<u32> = std::fs::read_to_string(w.join("shell.pid"))
            .ok()
            .and_then(|t| t.trim().parse().ok());
        let probes: Vec<Probe> = ["probe1.log", "probe2.log"]
            .iter()
            .flat_map(|f| probe_lines(&std::fs::read_to_string(w.join(f)).unwrap_or_default()))
            .collect();
        if let (Some(shell), 2) = (shell, probes.len()) {
            return vec![shell, probes[0].pid, probes[1].pid];
        }
        if Instant::now() >= deadline {
            let listing: Vec<(String, String)> = std::fs::read_dir(w)
                .map(|d| {
                    d.flatten()
                        .map(|e| {
                            let text = std::fs::read_to_string(e.path()).unwrap_or_default();
                            (e.file_name().to_string_lossy().into_owned(), text)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let requests = api.requests();
            let results: Vec<String> = requests
                .iter()
                .flat_map(|r| r.body["messages"].as_array().cloned().unwrap_or_default())
                .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
                .filter(|c| c["type"] == "tool_result")
                .map(|c| c.to_string())
                .collect();
            panic!(
                "nothing recorded in {}: {listing:?}; {} request(s); tool results {results:?}",
                w.display(),
                requests.len()
            );
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// The process IDs attached to the tree's console, as the first probe of `w` listed them.
fn console_members(w: &Path) -> Vec<u32> {
    let text = std::fs::read_to_string(w.join("probe1.log")).unwrap_or_default();
    probe_lines(&text)
        .first()
        .and_then(|p| p.console.clone())
        .unwrap_or_default()
}

/// The `conhost.exe` processes whose parent is `pid`.
fn conhosts(pid: u32) -> Vec<u32> {
    let filter = format!("ParentProcessId={pid} AND Name='conhost.exe'");
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("(Get-CimInstance Win32_Process -Filter \"{filter}\").ProcessId"),
        ])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .collect()
}

async fn ts_0572(interrupt: bool, timeout_ms: u64) {
    let w = temp_dir("ts0572");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&bash_call(
        &ts_0572_command(),
        Some(timeout_ms),
    )));
    api.push(Response::sse(&text_response("msg_end", "done")));
    let options = bash_options(&api, "ts0572", &w).build().unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    // The stream is read from the start, so the session never waits on it; the task ends with
    // the turn's result.
    let reader = tokio::spawn(async move {
        while let Some(item) = stream.next().await {
            if matches!(item.unwrap(), Message::Result(_)) {
                return;
            }
        }
        panic!("the stream ended without a result");
    });
    client.send("Run it").await.unwrap();
    let ids = recorded(&w, &api).await;
    let list = console::read_list(&helper());
    assert!(
        console::holds_none(list.as_deref(), &ids),
        "the runtime's console list {list:?} holds a process of the tree {ids:?}"
    );
    // C001-ADR-013 rule 6, item 2: the console host that Windows starts for the shell's own
    // console is recorded too, and must be gone when the call ends (the job is empty).
    // The console's processes are those the probe lists; Windows parents the host to the one
    // that created the console.
    let members = console_members(&w);
    let hosts: Vec<u32> = members.iter().flat_map(|p| conhosts(*p)).collect();
    // In the timeout row the 3 s timeout can end the tree before the lookup ends, so the host is
    // required in the interrupt row only, where the tree waits for the test.
    assert!(
        !interrupt || !hosts.is_empty(),
        "no console host under the tree's console {members:?}"
    );
    let ids: Vec<u32> = ids.into_iter().chain(hosts).collect();
    // D-063 (cnd-0049): the creation time of each process of the tree, so a PID that Windows
    // recycles after the tree has ended is not taken for the tree's process. In the interrupt row
    // the tree waits for the test, so every process must be seen here; in the timeout row the 3 s
    // timeout may already have ended some of them, and a PID listed later is then another process.
    let started = creation_times(&ids);
    if interrupt {
        assert_eq!(
            started.len(),
            ids.len(),
            "every process of the waiting tree is listed: {started:?} of {ids:?}"
        );
    }
    if interrupt {
        let c = client.clone();
        tokio::spawn(async move { c.interrupt().await });
    }
    tokio::time::timeout(WAIT, reader)
        .await
        .expect("the turn's result within the wait")
        .unwrap();
    // The instant check right after the call's result (C001-REQ-0518: the tree is terminated
    // before the call is reported as ended): a process of the tree still listed is one with the
    // same PID and the same creation time.
    let now = creation_times(&ids);
    let left: Vec<(u32, i64)> = ids
        .iter()
        .filter_map(|id| Some((*id, *now.get(id)?)))
        .filter(|(id, time)| started.get(id) == Some(time))
        .collect();
    assert!(
        left.is_empty(),
        "still running (PID, creation time): {left:?} of {ids:?}; listed now {now:?}, at the start {started:?}"
    );
    client.close().await.unwrap();
}

#[test]
fn gitbash_ts_0572_the_developer_interrupts_the_turn() {
    parent("gitbash_child_ts_0572_interrupt", Console::New);
}

#[tokio::test(flavor = "multi_thread")]
async fn gitbash_child_ts_0572_interrupt() {
    if is_child() {
        ts_0572(true, 120_000).await;
    }
}

#[test]
fn gitbash_ts_0572_the_timeout_elapses() {
    parent("gitbash_child_ts_0572_timeout", Console::New);
}

#[tokio::test(flavor = "multi_thread")]
async fn gitbash_child_ts_0572_timeout() {
    if is_child() {
        ts_0572(false, 3_000).await;
    }
}

// C001-TS-0573: a runtime process without a console runs commands as before.

#[test]
fn gitbash_ts_0573_a_runtime_process_without_a_console() {
    parent("gitbash_child_ts_0573", Console::None);
}

#[tokio::test]
async fn gitbash_child_ts_0573() {
    if !is_child() {
        return;
    }
    let (text, _, _) = bash("ts0573", "$OXI_PROBE 0; echo done", 10_000).await;
    assert!(!text.contains("[exit code"), "{text:?}");
    assert!(text.trim_end().ends_with("done"), "{text:?}");
    let probes = probe_lines(&text);
    assert_eq!(probes.len(), 1, "{text:?}");
    assert_off_console(&probes[0]);
}

// C001-TS-02100: no process of a key-helper run joins the runtime's console.

async fn ts_02100(row: usize) {
    let w = temp_dir("ts02100");
    let log = w.join("probe.log");
    let api = MockApi::start().await.unwrap();
    let tail = if row == 3 { "exit 1" } else { "printf key-win" };
    if row == 2 {
        api.push(Response::error(401, "authentication_error", "rejected"));
    }
    for _ in 0..2 {
        api.push(Response::sse(fixtures::TEXT));
    }
    let options = scrubbed("ts02100")
        .cwd(&w)
        .base_url(api.base_url())
        .env("OXI_PROBE", drive_form(&helper()))
        .env("OXI_LOG", drive_form(&log))
        .key_helper(format!("$OXI_PROBE 1500 >> $OXI_LOG; {tail}"))
        .build()
        .unwrap();
    let reads = Reads::start(&helper());
    let messages = run("Hi", options).await;
    let lists = reads.finish();
    let probes = probe_lines(&std::fs::read_to_string(&log).unwrap_or_default());
    let n = [1, 2, 3][row - 1];
    assert_eq!(probes.len(), n, "{probes:?}");
    for p in &probes {
        assert_off_console(p);
    }
    let ids: Vec<u32> = probes.iter().map(|p| p.pid).collect();
    assert_reads_hold_none(&lists, &ids);
    let result = match messages.last() {
        Some(Message::Result(r)) => serde_json::to_value(r).unwrap(),
        other => panic!("a result last: {other:?}"),
    };
    let requests = api.requests();
    match row {
        1 => assert_eq!(requests[0].header("x-api-key"), Some("key-win")),
        2 => {
            assert_eq!(requests[1].header("x-api-key"), Some("key-win"));
            assert_eq!(result["subtype"], "success", "{result}");
        }
        _ => {
            assert!(requests.is_empty());
            assert_eq!(result["terminal_reason"], "turn_setup_failed", "{result}");
        }
    }
}

#[test]
fn gitbash_ts_02100_the_first_run() {
    parent("gitbash_child_ts_02100_first", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_02100_first() {
    if is_child() {
        ts_02100(1).await;
    }
}

#[test]
fn gitbash_ts_02100_a_rerun_after_http_401() {
    parent("gitbash_child_ts_02100_rerun", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_02100_rerun() {
    if is_child() {
        ts_02100(2).await;
    }
}

#[test]
fn gitbash_ts_02100_three_failed_attempts() {
    parent("gitbash_child_ts_02100_failed", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_02100_failed() {
    if is_child() {
        ts_02100(3).await;
    }
}

// C001-TS-07546: the session query runs off the runtime's console.

fn git_bash() -> PathBuf {
    locate(None, &HostEnv::from_process())
        .expect("Git Bash")
        .path
}

/// `cygpath -m /tmp`, upper-case drive letter.
fn tmp_mixed() -> String {
    let output = std::process::Command::new(git_bash())
        .args(["--noprofile", "--norc", "-c", "/usr/bin/cygpath -m /tmp"])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    let mut chars = text.chars();
    let first = chars.next().unwrap().to_ascii_uppercase();
    format!("{first}{}", chars.as_str())
}

/// The recording permission callback: every call is denied.
#[derive(Clone, Default)]
struct Callback(Arc<Mutex<Vec<PermissionRequest>>>);

impl PermissionHandler for Callback {
    fn decide(
        &self,
        request: PermissionRequest,
    ) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>> {
        self.0.lock().unwrap().push(request);
        Box::pin(async {
            Ok(PermissionDecision::Deny {
                message: "denied by the test".to_owned(),
                interrupt: false,
            })
        })
    }
}

async fn ts_07546(wait_ms: u64) {
    let w = temp_dir("ts07546");
    let wrapper_dir = temp_dir("ts07546-wrapper");
    let wrapper = wrapper_dir.join("bash.exe");
    std::fs::copy(helper(), &wrapper).unwrap();
    let log = w.join("wrapper.log");
    let t = tmp_mixed();
    let u = format!("oxi-07546-{wait_ms}-{}", std::process::id());
    let out = format!("{t}/{u}-out");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&bash_call(
        &format!("echo hi > /tmp/{u}-out"),
        None,
    )));
    api.push(Response::sse(&text_response("msg_end", "done")));
    let callback = Callback::default();
    let env: serde_json::Map<String, Value> = support::SCRUBBED
        .iter()
        .map(|k| ((*k).to_owned(), json!("")))
        .collect();
    let options = against(&api.base_url(), "ts07546")
        .cwd(&w)
        .tools(["Bash"])
        .settings_json(
            json!({"env": env, "permissions": {"deny": [format!("Edit(//{t}/**)")]}}).to_string(),
        )
        .can_use_tool(callback.clone())
        .git_bash_path(&wrapper)
        .env("OXI_WRAP_REAL_BASH", git_bash().to_string_lossy())
        .env("OXI_WRAP_PROBE", helper().to_string_lossy())
        .env("OXI_WRAP_WAIT_MS", wait_ms.to_string())
        .env("OXI_WRAP_LOG", log.to_string_lossy())
        .build()
        .unwrap();
    let reads = Reads::start(&helper());
    run("Run it", options).await;
    let lists = reads.finish();
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let probes = probe_lines(&text);
    assert_eq!(probes.len(), 1, "{text:?}");
    assert_off_console(&probes[0]);
    let wrapper_pid: u32 = text
        .lines()
        .find_map(|l| l.strip_prefix("wrapper="))
        .and_then(|p| p.trim().parse().ok())
        .unwrap_or_else(|| panic!("no wrapper line in {text:?}"));
    assert_reads_hold_none(&lists, &[probes[0].pid, wrapper_pid]);
    let calls = callback.0.lock().unwrap().clone();
    if wait_ms < 10_000 {
        assert!(
            calls.is_empty(),
            "row 1: denied by the rule, not asked: {calls:?}"
        );
    } else {
        assert_eq!(calls.len(), 1, "row 2: asked");
        assert!(
            calls[0].suggestions.is_empty(),
            "{:?}",
            calls[0].suggestions
        );
    }
    assert!(!exists(wrapper_pid) && !exists(probes[0].pid));
    assert!(!Path::new(&out).exists(), "{out} exists");
}

#[test]
fn gitbash_ts_07546_output_within_the_time_limit() {
    parent("gitbash_child_ts_07546_within", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_07546_within() {
    if is_child() {
        ts_07546(1_500).await;
    }
}

#[test]
fn gitbash_ts_07546_no_output_within_the_time_limit() {
    parent("gitbash_child_ts_07546_beyond", Console::New);
}

#[tokio::test]
async fn gitbash_child_ts_07546_beyond() {
    if is_child() {
        ts_07546(15_000).await;
    }
}

// The must-fail check of step 1 (C001-T-146): a probe started with default creation flags from
// a runtime process that has a console lists that process, and the reader lists the probe, so
// the checks above can fail and the declaration of C001-ADR-014 rule 3 is right.

#[test]
fn gitbash_console_check_can_fail() {
    parent("gitbash_child_console_check_can_fail", Console::New);
}

#[test]
fn gitbash_child_console_check_can_fail() {
    if !is_child() {
        return;
    }
    let mut probe = std::process::Command::new(helper())
        .arg("3000")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(probe.stdout.take().unwrap()),
        &mut line,
    )
    .unwrap();
    let probes = probe_lines(&line);
    assert_eq!(probes.len(), 1, "{line:?}");
    let list = console::read_list(&helper());
    assert!(
        probes[0]
            .console
            .as_deref()
            .is_some_and(|c| c.contains(&runtime_pid())),
        "the probe does not list the runtime: {probes:?}"
    );
    assert!(
        !console::holds_none(list.as_deref(), &[probes[0].pid]),
        "the reader does not list the probe: {list:?}"
    );
    probe.wait().unwrap();
}
