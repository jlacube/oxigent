//! C001-T-046: permission updates on the layered rule set (C001-IF-011 §10; C001-REQ-0757 to
//! C001-REQ-0771). Scenarios C001-TS-0772, C001-TS-0774 to C001-TS-0781, C001-TS-0790,
//! C001-TS-0791, C001-TS-0795 to C001-TS-0797 and C001-TS-0824 through stub tools under the
//! built-in names (`60-test-plan.md` §8 rule 3), the engine composed from settings files and a
//! recording callback; the processes of C001-TS-0781 and C001-TS-0790 are this test binary run as
//! a child and two threads with their own file handles (OS locks are per open file).
//! C001-TS-0773 is a compile-fail case of `crates/oxigent/tests/ui/`; C001-TS-0837 is in
//! `store.rs`; C001-T-047 adds C001-TS-0798.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::settings::{Project, recorded};
use common::{Behavior, Fixture, call, collect, prompt, response, spec_fixtures, text};
use oxigent_core::permission::gate::{CallbackDecision, CallbackRequest, GateCallback};
use oxigent_core::permission::rules::Layer;
use oxigent_core::session::start_query;
use oxigent_core::settings::save::{save, target_file};
use oxigent_core::settings::sources::Source;
use oxigent_core::store::key::canonical_path;
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{
    Diagnostic, PermissionMode, PermissionRule, PermissionUpdate, PermissionUpdateKind,
    RuleBehavior, ToolResultContent, UpdateDestination,
};
use serde_json::{Value, json};

// ---- fixtures --------------------------------------------------------------------------------

fn rule(text: &str) -> PermissionRule {
    text.parse().unwrap()
}

fn add(behavior: RuleBehavior, rules: &[&str], dest: UpdateDestination) -> PermissionUpdate {
    PermissionUpdate::new(
        PermissionUpdateKind::AddRules {
            behavior,
            rules: rules.iter().map(|r| rule(r)).collect(),
        },
        dest,
    )
}

fn remove(behavior: RuleBehavior, rules: &[&str], dest: UpdateDestination) -> PermissionUpdate {
    PermissionUpdate::new(
        PermissionUpdateKind::RemoveRules {
            behavior,
            rules: rules.iter().map(|r| rule(r)).collect(),
        },
        dest,
    )
}

fn replace(behavior: RuleBehavior, rules: &[&str], dest: UpdateDestination) -> PermissionUpdate {
    PermissionUpdate::new(
        PermissionUpdateKind::ReplaceRules {
            behavior,
            rules: rules.iter().map(|r| rule(r)).collect(),
        },
        dest,
    )
}

fn dirs(add: bool, list: &[&Path], dest: UpdateDestination) -> PermissionUpdate {
    let directories = list.iter().map(|p| p.to_path_buf()).collect();
    let kind = if add {
        PermissionUpdateKind::AddDirectories { directories }
    } else {
        PermissionUpdateKind::RemoveDirectories { directories }
    };
    PermissionUpdate::new(kind, dest)
}

/// Stand-ins for the mutating built-in tools: they run one at a time and count their runs.
fn tool(name: &'static str) -> Fixture {
    Fixture::with(
        name,
        false,
        json!({"type": "object"}),
        Behavior::Content(vec![ToolResultContent::Text { text: "ok".into() }], false),
    )
}

/// A callback that answers the first call with allow and `updates`, every later one with deny;
/// it records the input of each call.
fn first_allows(updates: Vec<PermissionUpdate>) -> (GateCallback, Arc<Mutex<Vec<Value>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    let callback: GateCallback = Arc::new(move |r: CallbackRequest| {
        let mut log = log.lock().unwrap();
        log.push(r.call.input.clone());
        let decision = if log.len() == 1 {
            CallbackDecision::Allow {
                updated_input: None,
                updates: updates.clone(),
            }
        } else {
            CallbackDecision::Deny {
                message: "no".into(),
                interrupt: false,
            }
        };
        Box::pin(async move { Ok(decision) })
    });
    (callback, asked)
}

fn bash(command: &str) -> Value {
    json!({"command": command})
}

fn file(path: &Path) -> Value {
    json!({"file_path": path.to_string_lossy()})
}

/// Runs one query whose responses request `calls` one after the other, through `engine`.
async fn run(
    engine: oxigent_core::permission::engine::PermissionEngine,
    tools: &[Fixture],
    calls: &[(&str, Value)],
) {
    let mock = MockModelClient::new();
    for (i, (name, input)) in calls.iter().enumerate() {
        mock.push(response(
            &format!("msg_{i}"),
            &[call(&format!("t{i}"), name, input.clone())],
            "tool_use",
        ));
    }
    mock.push(response("msg_end", &[text("done")], "end_turn"));
    let mut spec = spec_fixtures(tools);
    spec.gate = Arc::new(engine);
    collect(start_query(spec, Arc::new(mock), prompt("Go"))).await;
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn saved_file(p: &Project) -> PathBuf {
    target_file(
        UpdateDestination::Local,
        &p.storage,
        &canonical_path(&p.cwd).unwrap(),
    )
    .unwrap()
    .unwrap()
}

// ---- C001-TS-0772, C001-TS-0774 ----------------------------------------------------------------

#[tokio::test]
async fn updates_each_kind_applies_ts_0772() {
    let s = UpdateDestination::Session;
    let lib = common::settings::temp("ts0772-lib");
    let rows: Vec<(PermissionUpdate, &str, Value, bool)> = vec![
        (
            add(RuleBehavior::Allow, &["Bash(make b)"], s),
            "Bash",
            bash("make b"),
            true,
        ),
        (
            replace(RuleBehavior::Allow, &["Bash(make c)"], s),
            "Bash",
            bash("make c"),
            true,
        ),
        (
            remove(RuleBehavior::Allow, &["Bash(make d)"], s),
            "Bash",
            bash("make d"),
            false,
        ),
        (
            PermissionUpdate::new(
                PermissionUpdateKind::SetMode {
                    mode: PermissionMode::AcceptEdits,
                },
                s,
            ),
            "Write",
            json!(null),
            true,
        ),
        (
            dirs(true, &[&lib], s),
            "Read",
            file(&lib.join("a.rs")),
            true,
        ),
        (
            dirs(false, &[&lib], s),
            "Read",
            file(&lib.join("a.rs")),
            false,
        ),
    ];
    for (update, tool_name, input, silent) in rows {
        let p = Project::new("ts0772");
        let input = if tool_name == "Write" {
            file(&p.cwd.join("x.rs"))
        } else {
            input
        };
        let (callback, asked) = first_allows(vec![update.clone()]);
        let started = p.start(&p.cwd, &[], false, None, Some(callback));
        let (bash_tool, next_tool) = (
            tool("Bash"),
            tool(if tool_name == "Bash" {
                "Bash2"
            } else {
                tool_name
            }),
        );
        let tools = if tool_name == "Bash" {
            vec![bash_tool.clone()]
        } else {
            vec![bash_tool.clone(), next_tool.clone()]
        };
        run(
            started.engine,
            &tools,
            &[("Bash", bash("make a")), (tool_name, input)],
        )
        .await;
        let calls = asked.lock().unwrap().len();
        assert_eq!(calls == 1, silent, "{update:?}: callback calls {calls}");
    }
}

#[tokio::test]
async fn updates_two_identical_calls_in_one_message_ts_0774() {
    let p = Project::new("ts0774");
    let (callback, asked) = first_allows(vec![add(
        RuleBehavior::Allow,
        &["Bash(make build)"],
        UpdateDestination::Session,
    )]);
    let started = p.start(&p.cwd, &[], false, None, Some(callback));
    let bash_tool = tool("Bash");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            call("t1", "Bash", bash("make build")),
            call("t2", "Bash", bash("make build")),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let mut spec = spec_fixtures(std::slice::from_ref(&bash_tool));
    spec.gate = Arc::new(started.engine);
    collect(start_query(spec, Arc::new(mock), prompt("Go"))).await;
    assert_eq!(
        asked.lock().unwrap().len(),
        1,
        "the callback is called once"
    );
    assert_eq!(bash_tool.run_count(), 2, "both calls run");
}

// ---- saving ------------------------------------------------------------------------------------

#[tokio::test]
async fn updates_saving_a_project_or_local_update_ts_0775_ts_0824() {
    for dest in [UpdateDestination::Project, UpdateDestination::Local] {
        let p = Project::new("ts0775");
        p.project(json!({"model": "known-shared"}))
            .local(json!({"model": "known-local"}));
        let shared_before = std::fs::read(p.cwd.join(".claude").join("settings.json")).unwrap();
        let local_before =
            std::fs::read(p.cwd.join(".claude").join("settings.local.json")).unwrap();
        let (callback, _) =
            first_allows(vec![add(RuleBehavior::Allow, &["Bash(make build)"], dest)]);
        let started = p.start(
            &p.cwd,
            &[Source::User, Source::Project, Source::Local],
            true,
            None,
            Some(callback),
        );
        run(
            started.engine,
            &[tool("Bash")],
            &[("Bash", bash("make build"))],
        )
        .await;
        let saved = read_json(&saved_file(&p));
        assert_eq!(
            saved["permissions"]["allow"],
            json!(["Bash(make build)"]),
            "{dest:?}"
        );
        assert_eq!(
            std::fs::read(p.cwd.join(".claude").join("settings.json")).unwrap(),
            shared_before
        );
        assert_eq!(
            std::fs::read(p.cwd.join(".claude").join("settings.local.json")).unwrap(),
            local_before
        );
        assert!(!p.cwd.join(".oxigent").exists());
        let next = p.start(&p.cwd, &[Source::Local], true, None, None);
        assert_eq!(
            next.engine.decide("Bash", &bash("make build")),
            oxigent_core::permission::engine::Outcome::Allow
        );
        let schemas = schema::Schemas::published().unwrap();
        assert!(
            schemas.validate("settings.schema.json", &saved).is_ok(),
            "{saved}"
        );
    }
    // C001-TS-0824: no .claude folder is created anywhere.
    let p = Project::new("ts0824");
    let (callback, _) = first_allows(vec![add(
        RuleBehavior::Allow,
        &["Bash(make build)"],
        UpdateDestination::Local,
    )]);
    let started = p.start(
        &p.cwd,
        &[Source::User, Source::Project, Source::Local],
        false,
        None,
        Some(callback),
    );
    run(
        started.engine,
        &[tool("Bash")],
        &[("Bash", bash("make build"))],
    )
    .await;
    assert!(!p.cwd.join(".claude").exists());
    assert!(!p.storage.join(".claude").exists());
    assert!(saved_file(&p).exists());
}

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

#[tokio::test]
async fn updates_saving_a_user_update_keeps_other_keys_ts_0776() {
    let p = Project::new("ts0776");
    p.user(json!({"model": "m-1", "env": {"FOO": "bar"}}));
    let (callback, _) = first_allows(vec![add(
        RuleBehavior::Allow,
        &["Bash(make build)"],
        UpdateDestination::User,
    )]);
    let started = p.start(&p.cwd, &[Source::User], false, None, Some(callback));
    run(
        started.engine,
        &[tool("Bash")],
        &[("Bash", bash("make build"))],
    )
    .await;
    let user = read_json(&p.storage.join("settings.json"));
    assert_eq!(user["permissions"]["allow"], json!(["Bash(make build)"]));
    assert_eq!(user["model"], "m-1");
    assert_eq!(user["env"], json!({"FOO": "bar"}));
}

/// Every file below `root` with its content.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push((path.clone(), std::fs::read(&path).unwrap()));
            }
        }
    }
    out.sort();
    out
}

#[tokio::test]
async fn updates_a_session_update_stays_in_memory_ts_0777() {
    let p = Project::new("ts0777");
    p.project(json!({"model": "x"}));
    let before = (snapshot(&p.storage), snapshot(&p.cwd));
    let (callback, _) = first_allows(vec![add(
        RuleBehavior::Allow,
        &["Bash(make build)"],
        UpdateDestination::Session,
    )]);
    let started = p.start(
        &p.cwd,
        &[Source::User, Source::Project, Source::Local],
        false,
        None,
        Some(callback),
    );
    run(
        started.engine,
        &[tool("Bash")],
        &[("Bash", bash("make build"))],
    )
    .await;
    assert_eq!((snapshot(&p.storage), snapshot(&p.cwd)), before);
}

#[tokio::test]
async fn updates_entry_limit_of_one_allow_result_ts_0778() {
    let lib = common::settings::temp("ts0778-lib");
    let rows: [(usize, usize, bool); 4] = [
        (4096, 0, true),
        (4000, 96, true),
        (4097, 0, false),
        (4000, 97, false),
    ];
    for (rules, directories, allowed) in rows {
        let p = Project::new("ts0778");
        let texts: Vec<String> = (0..rules).map(|i| format!("Bash(make r{i})")).collect();
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        let dir_paths: Vec<PathBuf> = (0..directories)
            .map(|i| lib.join(format!("d{i}")))
            .collect();
        let dir_refs: Vec<&Path> = dir_paths.iter().map(PathBuf::as_path).collect();
        let mut updates = vec![add(RuleBehavior::Allow, &refs, UpdateDestination::Session)];
        if directories > 0 {
            updates.push(dirs(true, &dir_refs, UpdateDestination::Session));
        }
        let (callback, _) = first_allows(updates);
        let started = p.start(&p.cwd, &[], false, None, Some(callback));
        let engine = started.engine.clone();
        let bash_tool = tool("Bash");
        run(
            started.engine,
            std::slice::from_ref(&bash_tool),
            &[("Bash", bash("make build"))],
        )
        .await;
        assert_eq!(bash_tool.run_count() == 1, allowed, "{rules}+{directories}");
        let session = engine
            .rules()
            .layer(Layer::Session)
            .map_or(0, |l| l.allow.len());
        assert_eq!(
            session,
            if allowed { rules } else { 0 },
            "{rules}+{directories}: entries applied"
        );
    }
}

#[tokio::test]
async fn updates_unwritable_storage_keeps_the_update_in_the_session_ts_0779() {
    let p = Project::new("ts0779");
    // The storage directory cannot hold files: a regular file stands in its place.
    let blocked = p.storage.join("blocked");
    std::fs::write(&blocked, "a file").unwrap();
    let project = Project {
        cwd: p.cwd.clone(),
        storage: blocked.clone(),
    };
    let (callback, asked) = first_allows(vec![add(
        RuleBehavior::Allow,
        &["Bash(make build)"],
        UpdateDestination::User,
    )]);
    let started = project.start(&project.cwd, &[], false, None, Some(callback));
    let log = Arc::clone(&started.log);
    let engine = started.engine.clone();
    let bash_tool = tool("Bash");
    run(
        started.engine,
        std::slice::from_ref(&bash_tool),
        &[("Bash", bash("make build")), ("Bash", bash("make build"))],
    )
    .await;
    assert_eq!(
        asked.lock().unwrap().len(),
        1,
        "the callback is called once"
    );
    assert_eq!(bash_tool.run_count(), 2);
    let warnings = log.lock().unwrap().clone();
    assert!(
        warnings
            .iter()
            .any(|d| d.code.as_deref() == Some("permissions.save_failed")
                && d.message.contains("settings.json")),
        "{warnings:?}"
    );
    assert_eq!(engine.failed_updates().len(), 1);
}

#[test]
fn updates_a_concurrent_reader_never_sees_partial_content_ts_0780() {
    let p = Project::new("ts0780");
    let target = saved_file(&p);
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (path, stop) = (target.clone(), Arc::clone(&done));
    let reader = std::thread::spawn(move || {
        let mut reads = 0;
        while !stop.load(std::sync::atomic::Ordering::SeqCst) {
            if let Ok(bytes) = std::fs::read(&path) {
                let value: Value = serde_json::from_slice(&bytes).expect("a whole file");
                let n = value["permissions"]["allow"].as_array().map_or(0, Vec::len);
                // The content of one save: the rules 0..n, nothing partial.
                for (i, r) in value["permissions"]["allow"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    assert_eq!(r, &json!(format!("Bash(make p{i})")), "{n}");
                }
                reads += 1;
            }
        }
        reads
    });
    for i in 0..200 {
        save(
            &target,
            &add(
                RuleBehavior::Allow,
                &[&format!("Bash(make p{i})")],
                UpdateDestination::Project,
            ),
        )
        .unwrap();
    }
    done.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(reader.join().unwrap() > 0);
    assert_eq!(
        read_json(&target)["permissions"]["allow"]
            .as_array()
            .unwrap()
            .len(),
        200
    );
}

/// Child mode of C001-TS-0781: saves user updates in a loop and reports each completed save.
#[test]
fn updates_child_saving_in_a_loop() {
    let Ok(storage) = std::env::var("OXIGENT_TS0781_STORAGE") else {
        return;
    };
    let target = PathBuf::from(storage).join("settings.json");
    for i in 0..u32::MAX {
        save(
            &target,
            &add(
                RuleBehavior::Allow,
                &[&format!("Bash(make k{i})")],
                UpdateDestination::User,
            ),
        )
        .unwrap();
        use std::io::Write;
        let mut out = std::io::stderr();
        let _ = writeln!(out, "saved {i}");
        let _ = out.flush();
    }
}

#[test]
fn updates_a_killed_process_leaves_a_valid_file_ts_0781() {
    let p = Project::new("ts0781");
    let target = p.storage.join("settings.json");
    let exe = std::env::current_exe().unwrap();
    for round in 0..100u64 {
        let mut child = std::process::Command::new(&exe)
            .args([
                "--exact",
                "updates_child_saving_in_a_loop",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("OXIGENT_TS0781_STORAGE", &p.storage)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(20 + (round * 37) % 60));
        child.kill().unwrap();
        let output = child.wait_with_output().unwrap();
        let reported: Vec<String> = String::from_utf8_lossy(&output.stderr)
            .lines()
            // A kill can cut the last line short: count complete numbers only.
            .filter_map(|l| l.strip_prefix("saved ")?.trim().parse::<u32>().ok())
            .map(|n| format!("Bash(make k{n})"))
            .collect();
        if !target.exists() {
            assert!(reported.is_empty(), "round {round}");
            continue;
        }
        let value = read_json(&target);
        let allow: Vec<&str> = value["permissions"]["allow"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for rule in &reported {
            assert!(
                allow.contains(&rule.as_str()),
                "round {round}: {rule} was reported saved"
            );
        }
    }
}

/// Child mode of C001-TS-0790: opens a permission engine on the shared project, saves 50 project
/// updates one after another and reports, per save, its rule, the `permissions.save_failed`
/// warnings it emitted (all, and those naming the saved-permission file) and its duration.
#[test]
fn updates_child_saving_50_project_updates() {
    let (Ok(cwd), Ok(storage), Ok(prefix)) = (
        std::env::var("OXIGENT_TS0790_CWD"),
        std::env::var("OXIGENT_TS0790_STORAGE"),
        std::env::var("OXIGENT_TS0790_PREFIX"),
    ) else {
        return;
    };
    let p = Project {
        cwd: PathBuf::from(cwd),
        storage: PathBuf::from(storage),
    };
    let started = p.start(&p.cwd, &[], false, None, None);
    let log = Arc::clone(&started.log);
    let mut out = String::new();
    for i in 1..=50 {
        let rule = format!("Bash({prefix}-{i})");
        let before = log.lock().unwrap().len();
        let begun = Instant::now();
        started.engine.apply_updates(&[add(
            RuleBehavior::Allow,
            &[&rule],
            UpdateDestination::Project,
        )]);
        let millis = begun.elapsed().as_millis();
        let emitted: Vec<Diagnostic> = log.lock().unwrap()[before..].to_vec();
        let failed = emitted
            .iter()
            .filter(|d| d.code.as_deref() == Some("permissions.save_failed"))
            .count();
        let naming = emitted
            .iter()
            .filter(|d| {
                d.code.as_deref() == Some("permissions.save_failed")
                    && d.message.contains("permissions.json")
            })
            .count();
        out.push_str(&format!(
            "save {rule} {} {failed} {naming} {millis}\n",
            emitted.len()
        ));
    }
    use std::io::Write;
    let mut stderr = std::io::stderr();
    let _ = stderr.write_all(out.as_bytes());
    let _ = stderr.flush();
}

/// C001-TS-0790 as revised by Q-ts0790-01 (critic CR-55; defect D-011): the update lock bounds the
/// wait at 5 s and does not make writers take turns, so a save may end with the lock-timeout
/// warning; no update is lost silently.
#[test]
fn updates_two_writers_lose_no_update_ts_0790() {
    let p = Project::new("ts0790");
    let target = saved_file(&p);
    let exe = std::env::current_exe().unwrap();
    let spawn = |prefix: &str| {
        std::process::Command::new(&exe)
            .args([
                "--exact",
                "updates_child_saving_50_project_updates",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("OXIGENT_TS0790_CWD", &p.cwd)
            .env("OXIGENT_TS0790_STORAGE", &p.storage)
            .env("OXIGENT_TS0790_PREFIX", prefix)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    };
    let (a, b) = (spawn("a"), spawn("b"));
    let mut saves = Vec::new();
    for child in [a, b] {
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            let Some(rest) = line.strip_prefix("save ") else {
                continue;
            };
            let fields: Vec<&str> = rest.split(' ').collect();
            assert_eq!(fields.len(), 5, "{line}");
            let number = |i: usize| fields[i].parse::<u128>().unwrap();
            saves.push((
                fields[0].to_owned(),
                number(1),
                number(2),
                number(3),
                number(4),
            ));
        }
    }
    assert_eq!(saves.len(), 100, "every save reported");
    let value = read_json(&target);
    let allow: Vec<&str> = value["permissions"]["allow"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut warned = 0;
    for (rule, emitted, failed, naming, millis) in &saves {
        if *emitted == 0 {
            assert!(
                allow.contains(&rule.as_str()),
                "{rule} saved without a warning"
            );
        } else {
            assert_eq!(
                (*emitted, *failed, *naming),
                (1, 1, 1),
                "{rule}: one warning naming the file"
            );
            assert!(!allow.contains(&rule.as_str()), "{rule} warned but saved");
            assert!(*millis >= 5_000, "{rule} warned after {millis} ms");
            warned += 1;
        }
    }
    assert_eq!(
        allow.len() + warned,
        100,
        "{} saved, {warned} warned",
        allow.len()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn updates_a_lock_held_too_long_keeps_the_update_in_the_session_ts_0791() {
    let p = Project::new("ts0791");
    let target = saved_file(&p);
    std::fs::write(&target, "{}").unwrap();
    let lock_path = target.with_file_name("permissions.json.lock");
    let holder = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .unwrap();
    holder.lock().unwrap();
    let (callback, asked) = first_allows(vec![add(
        RuleBehavior::Allow,
        &["Bash(make lint)"],
        UpdateDestination::Project,
    )]);
    let started = p.start(&p.cwd, &[Source::Local], false, None, Some(callback));
    let log = Arc::clone(&started.log);
    let bash_tool = tool("Bash");
    let begun = Instant::now();
    run(
        started.engine,
        std::slice::from_ref(&bash_tool),
        &[("Bash", bash("make lint")), ("Bash", bash("make lint"))],
    )
    .await;
    let elapsed = begun.elapsed();
    holder.unlock().unwrap();
    assert!(
        elapsed >= Duration::from_secs(5) && elapsed < Duration::from_secs(8),
        "{elapsed:?}"
    );
    assert_eq!(std::fs::read(&target).unwrap(), b"{}", "unchanged");
    assert!(
        log.lock()
            .unwrap()
            .iter()
            .any(|d| d.message.contains("permissions.json")),
        "a warning names the file"
    );
    assert_eq!(
        asked.lock().unwrap().len(),
        1,
        "the second call runs silently"
    );
    assert_eq!(bash_tool.run_count(), 2);
}

// ---- layers ------------------------------------------------------------------------------------

#[tokio::test]
async fn updates_each_kind_acts_on_its_own_layer_ts_0795() {
    let u = UpdateDestination::User;
    let lib = common::settings::temp("ts0795-lib");
    // (setup, update, next call, silent, file check)
    type Row = (&'static str, PermissionUpdate, Value, bool);
    let rows: Vec<Row> = vec![
        (
            "user-u",
            remove(
                RuleBehavior::Allow,
                &["Bash(make u)"],
                UpdateDestination::Session,
            ),
            bash("make u"),
            true,
        ),
        (
            "user-u",
            remove(RuleBehavior::Allow, &["Bash(make u)"], u),
            bash("make u"),
            false,
        ),
        (
            "saved-s",
            replace(
                RuleBehavior::Allow,
                &["Bash(make r)"],
                UpdateDestination::Local,
            ),
            bash("make s"),
            false,
        ),
        (
            "saved-s",
            replace(
                RuleBehavior::Allow,
                &["Bash(make r)"],
                UpdateDestination::Session,
            ),
            bash("make s"),
            true,
        ),
        (
            "user-lib",
            dirs(false, &[&lib], UpdateDestination::Session),
            file(&lib.join("a.rs")),
            true,
        ),
        (
            "none",
            add(RuleBehavior::Allow, &["Bash(make n)"], u),
            bash("make n"),
            true,
        ),
    ];
    for (setup, update, next, silent) in rows {
        let p = Project::new("ts0795");
        let sources = match setup {
            "user-u" => {
                p.user(json!({"permissions": {"allow": ["Bash(make u)"]}}));
                vec![Source::User]
            }
            "saved-s" => {
                p.saved(json!({"permissions": {"allow": ["Bash(make s)"]}}));
                vec![Source::Local]
            }
            "user-lib" => {
                p.user(json!({"permissions": {"additionalDirectories": [lib.to_string_lossy()]}}));
                vec![Source::User]
            }
            _ => vec![],
        };
        let (callback, asked) = first_allows(vec![update.clone()]);
        let started = p.start(&p.cwd, &sources, false, None, Some(callback));
        let tools = vec![tool("Bash"), tool("Read")];
        let next_tool = if next.get("command").is_some() {
            "Bash"
        } else {
            "Read"
        };
        run(
            started.engine,
            &tools,
            &[("Bash", bash("make a")), (next_tool, next)],
        )
        .await;
        assert_eq!(
            asked.lock().unwrap().len() == 1,
            silent,
            "{setup} {update:?}"
        );
        match (setup, update.destination) {
            ("user-u", UpdateDestination::Session) => assert_eq!(
                read_json(&p.storage.join("settings.json"))["permissions"]["allow"],
                json!(["Bash(make u)"])
            ),
            ("user-u", _) => assert_eq!(
                read_json(&p.storage.join("settings.json"))["permissions"]["allow"],
                json!([])
            ),
            ("saved-s", UpdateDestination::Local) => assert_eq!(
                read_json(&saved_file(&p))["permissions"]["allow"],
                json!(["Bash(make r)"])
            ),
            ("saved-s", _) => assert_eq!(
                read_json(&saved_file(&p))["permissions"]["allow"],
                json!(["Bash(make s)"])
            ),
            ("user-lib", _) => assert_eq!(
                read_json(&p.storage.join("settings.json"))["permissions"]["additionalDirectories"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            ),
            _ => assert_eq!(
                read_json(&p.storage.join("settings.json"))["permissions"]["allow"],
                json!(["Bash(make n)"])
            ),
        }
    }
}

#[tokio::test]
async fn updates_a_deny_rule_of_another_layer_survives_ts_0796() {
    let rows: [(&str, PermissionUpdate); 5] = [
        (
            "shared",
            remove(
                RuleBehavior::Deny,
                &["Bash(rm *)"],
                UpdateDestination::Local,
            ),
        ),
        (
            "shared",
            replace(RuleBehavior::Deny, &[], UpdateDestination::Project),
        ),
        (
            "local",
            remove(
                RuleBehavior::Deny,
                &["Bash(rm *)"],
                UpdateDestination::Session,
            ),
        ),
        (
            "option",
            remove(
                RuleBehavior::Deny,
                &["Bash(rm *)"],
                UpdateDestination::Session,
            ),
        ),
        (
            "programmatic",
            replace(RuleBehavior::Deny, &[], UpdateDestination::User),
        ),
    ];
    for (source, update) in rows {
        let p = Project::new("ts0796");
        let deny = json!({"permissions": {"deny": ["Bash(rm *)"]}});
        p.project(if source == "shared" {
            deny.clone()
        } else {
            json!({})
        });
        p.local(if source == "local" {
            deny.clone()
        } else {
            json!({})
        });
        let before = (
            std::fs::read(p.cwd.join(".claude").join("settings.json")).unwrap(),
            std::fs::read(p.cwd.join(".claude").join("settings.local.json")).unwrap(),
        );
        let (callback, asked) = first_allows(vec![update.clone()]);
        let programmatic = (source == "programmatic").then(|| deny.clone());
        let started = p.start(
            &p.cwd,
            &[Source::Project, Source::Local],
            true,
            programmatic,
            Some(callback),
        );
        if source == "option" {
            // The disallowed-tools option: its own layer, as the facade adds it.
            let mut rules = started.engine.rules();
            rules
                .add_text(
                    Layer::Options,
                    RuleBehavior::Deny,
                    "Bash(rm *)",
                    &oxigent_core::diagnostics::Diagnostics::disabled(),
                )
                .unwrap();
            started.engine.reload(
                rules,
                oxigent_core::permission::dirs::WorkingDirs::new(
                    oxigent_core::permission::dirs::DirForms::of(&p.cwd, &p.cwd),
                ),
            );
        }
        let bash_tool = tool("Bash");
        run(
            started.engine,
            std::slice::from_ref(&bash_tool),
            &[("Bash", bash("make a")), ("Bash", bash("rm -rf build"))],
        )
        .await;
        assert_eq!(
            bash_tool.run_count(),
            1,
            "{source} {update:?}: rm is denied"
        );
        assert_eq!(
            asked.lock().unwrap().len(),
            1,
            "{source}: without a callback call"
        );
        let after = (
            std::fs::read(p.cwd.join(".claude").join("settings.json")).unwrap(),
            std::fs::read(p.cwd.join(".claude").join("settings.local.json")).unwrap(),
        );
        assert_eq!(after, before, "{source}: the .claude files are unchanged");
    }
}

#[tokio::test]
async fn updates_remove_directories_cannot_drop_these_ts_0797() {
    for row in 0..3 {
        let p = Project::new("ts0797");
        let other = common::settings::temp("ts0797-dir");
        let dir = if row == 0 {
            p.cwd.clone()
        } else {
            other.clone()
        };
        let programmatic = (row == 2)
            .then(|| json!({"permissions": {"additionalDirectories": [other.to_string_lossy()]}}));
        let (callback, asked) =
            first_allows(vec![dirs(false, &[&dir], UpdateDestination::Session)]);
        let started = p.start(&p.cwd, &[], false, programmatic, Some(callback));
        if row == 1 {
            // The additional-directories option: its own layer.
            let mut working = oxigent_core::permission::dirs::WorkingDirs::new(
                oxigent_core::permission::dirs::DirForms::of(&p.cwd, &p.cwd),
            );
            working.add(
                Layer::Options,
                oxigent_core::permission::dirs::DirForms::of(&other, &p.cwd),
                oxigent_core::permission::case_rule::case_rule_at(&other),
            );
            started.engine.reload(started.engine.rules(), working);
        }
        let read = tool("Read");
        run(
            started.engine,
            &[tool("Bash"), read.clone()],
            &[("Bash", bash("make a")), ("Read", file(&dir.join("a.rs")))],
        )
        .await;
        assert_eq!(
            asked.lock().unwrap().len(),
            1,
            "row {row}: the Read runs without a callback call"
        );
        assert_eq!(read.run_count(), 1);
    }
}

#[test]
fn updates_overlays_are_re_applied_to_a_rebuilt_rule_set() {
    // A session update and a failed file save survive a reload (C001-REQ-0771).
    let p = Project::new("overlay");
    let blocked = p.storage.join("blocked");
    std::fs::write(&blocked, "file").unwrap();
    let project = Project {
        cwd: p.cwd.clone(),
        storage: blocked,
    };
    let started = project.start(&project.cwd, &[], false, None, None);
    started.engine.apply_updates(&[
        add(
            RuleBehavior::Allow,
            &["Bash(make s)"],
            UpdateDestination::Session,
        ),
        add(
            RuleBehavior::Allow,
            &["Bash(make f)"],
            UpdateDestination::User,
        ),
    ]);
    assert_eq!(started.engine.failed_updates().len(), 1);
    let fresh = oxigent_core::permission::rules::RuleSet::new();
    started.engine.reload(
        fresh,
        oxigent_core::permission::dirs::WorkingDirs::new(
            oxigent_core::permission::dirs::DirForms::of(&p.cwd, &p.cwd),
        ),
    );
    let rules = started.engine.rules();
    assert_eq!(
        rules.layer(Layer::Session).unwrap().allow,
        [rule("Bash(make s)")]
    );
    assert_eq!(
        rules.layer(Layer::UserSettings).unwrap().allow,
        [rule("Bash(make f)")]
    );
    let _ = recorded;
}

// ---- C001-T-047 extension of C001-TC-044: C001-TS-0798 ----------------------------------------

#[test]
fn updates_reload_at_the_start_of_turn_2_ts_0798() {
    use oxigent_core::permission::engine::Outcome;
    use oxigent_core::settings::reload::Reloader;
    use oxigent_core::settings::sources::files;
    let sources = [Source::User, Source::Local];
    // (case, update applied in turn 1, storage blocked, user file before, edit, call, silent)
    type Row = (
        &'static str,
        PermissionUpdate,
        bool,
        Option<Value>,
        Option<Value>,
        &'static str,
        bool,
    );
    let rows: Vec<Row> = vec![
        (
            "session add",
            add(
                RuleBehavior::Allow,
                &["Bash(make x)"],
                UpdateDestination::Session,
            ),
            false,
            None,
            None,
            "make x",
            true,
        ),
        (
            "session add, file deny",
            add(
                RuleBehavior::Allow,
                &["Bash(make x)"],
                UpdateDestination::Session,
            ),
            false,
            None,
            Some(json!({"permissions": {"deny": ["Bash(make x)"]}})),
            "make x",
            false,
        ),
        (
            "local add, save failed",
            add(
                RuleBehavior::Allow,
                &["Bash(make z)"],
                UpdateDestination::Local,
            ),
            true,
            None,
            None,
            "make z",
            true,
        ),
        (
            "user remove, save failed",
            remove(
                RuleBehavior::Allow,
                &["Bash(make y)"],
                UpdateDestination::User,
            ),
            true,
            Some(json!({"permissions": {"allow": ["Bash(make y)"]}})),
            None,
            "make y",
            false,
        ),
    ];
    for (case, update, blocked, user, edit, command, silent) in rows {
        let p = Project::new("ts0798");
        if let Some(user) = &user {
            p.user(user.clone());
        }
        // A read-only storage directory: the update lock file cannot be created.
        let store = if blocked {
            let file = p.storage.join("blocked");
            std::fs::write(&file, "x").unwrap();
            // Settings stay readable where they are; saves go to the blocked path.
            Project {
                cwd: p.cwd.clone(),
                storage: file,
            }
        } else {
            Project {
                cwd: p.cwd.clone(),
                storage: p.storage.clone(),
            }
        };
        let started = p.start(&p.cwd, &sources, true, None, None);
        let engine = started.engine.clone().with_storage(store.storage.clone());
        engine.apply_updates(std::slice::from_ref(&update));
        if let Some(edit) = edit {
            p.user(edit);
        }
        let reloader = Reloader::new(
            files(&sources, &p.storage, &p.cwd, None),
            true,
            None,
            Vec::new(),
            Vec::new(),
            p.cwd.clone(),
            oxigent_core::diagnostics::Diagnostics::disabled(),
        );
        let reloaded = reloader.reload();
        engine.reload(reloaded.rules, reloaded.dirs);
        let outcome = engine.decide("Bash", &bash(command));
        assert_eq!(outcome == Outcome::Allow, silent, "{case}: {outcome:?}");
        if case.contains("file deny") {
            assert!(matches!(outcome, Outcome::Deny(_)), "{case}: denied");
        }
    }
}
