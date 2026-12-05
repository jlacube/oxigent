//! C001-TC-110 (C001-T-134): the nesting bound of the Bash analysis (C001-IF-011 §4.1; defect
//! D-031). Its own test binary, because a stack overflow aborts the whole process: each case runs
//! in a child process (this binary re-executed with `--exact nesting_child`), and the parent reads
//! the child's exit status.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::process::Command;

use oxigent_core::permission::bash::{Analysis, analyse};

/// The environment variable that selects the child role: `<kind>:<levels>`.
const CHILD: &str = "OXIGENT_NESTING_CHILD";
/// The stack of the thread that runs the analysis (critic CR-38).
const STACK: usize = 2 * 1024 * 1024;
/// Whether the nesting check of C001-T-134 step 3 is built; until then the confirmation table is a
/// record, not an assertion (step 1b).
const NESTING_CHECK_BUILT: bool = true;
/// The substitution nesting limit of the adapter as built (`adapter.rs` › `MAX_DEPTH`).
const MAX_DEPTH: usize = 64;

/// A command of `kind` nested `n` levels deep around `echo hi` (`a == a` for `[[ ( … ) ]]`).
fn nested(kind: &str, n: usize) -> String {
    let inner = if kind == "test-paren" {
        "a == a"
    } else {
        "echo hi"
    };
    nested_with(kind, n, inner)
}

/// A command of `kind` nested `n` levels deep around `inner`. The `spread-` kinds are rows 16
/// and 17 of C001-TS-07520: `n` subshells around `echo $( … )` (or `echo "$( … )"`), whose body
/// is `n` more subshells around `inner`: `2n + 1` levels over two texts.
fn nested_with(kind: &str, n: usize, inner: &str) -> String {
    let wrap = |open: &str, inner: &str, close: &str| {
        format!("{}{inner}{}", open.repeat(n), close.repeat(n))
    };
    match kind {
        // Spaced: `((` would open an arithmetic command.
        "subshell" => wrap("( ", inner, " )"),
        "group" => wrap("{ ", &format!("{inner};"), " };"),
        "if" => wrap("if true; then ", inner, "; fi"),
        "while" => wrap("while false; do ", inner, "; done"),
        "function" => wrap("f() { ", inner, "; }"),
        "subst-subshell" => format!("echo {}", wrap("$( ( ", inner, " ) )")),
        "test-paren" => format!("[[ {} ]]", wrap("( ", inner, " )")),
        "test-paren-echo" => format!("[[ {} ]] && echo hi", wrap("( ", inner, " )")),
        "case" => wrap("( case x in a) ", inner, " ;; esac )"),
        // Rows 18 and 19 of C001-TS-07520: `case` commands alone (defect D-040).
        "case-plain" => wrap("case x in a) ", inner, " ;; esac"),
        "spread-unquoted" => wrap("( ", &format!("echo $({})", wrap("( ", inner, " )")), " )"),
        "spread-quoted" => wrap(
            "( ",
            &format!("echo \"$({})\"", wrap("( ", inner, " )")),
            " )",
        ),
        "subst-unquoted" => format!("echo {}", substitutions(n, |b| format!("$({b})"))),
        "subst-quoted" => format!("echo {}", substitutions(n, |b| format!("\"$({b})\""))),
        "subst-operand" => format!("echo {}", substitutions(n, |b| format!("${{x:-$({b})}}"))),
        other => panic!("unknown kind {other}"),
    }
}

/// `n` subshell levels inside each of `MAX_DEPTH` nested substitutions, each written by `wrap`.
fn substitutions(n: usize, wrap: impl Fn(&str) -> String) -> String {
    let mut body = "echo hi".to_owned();
    for _ in 0..MAX_DEPTH {
        body = format!("{}echo {}{}", "( ".repeat(n), wrap(&body), " )".repeat(n));
    }
    body
}

/// The child role: analyse the command on a 2 MiB stack and print the outcome.
#[test]
fn nesting_child() {
    let Ok(spec) = std::env::var(CHILD) else {
        return;
    };
    let (kind, levels) = spec.split_once(':').unwrap();
    let command = nested(kind, levels.parse().unwrap());
    let outcome = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || match analyse(&command) {
            Analysis::Parsed(_) => "parsed",
            Analysis::Unparseable => "unparseable",
        })
        .unwrap()
        .join()
        .unwrap();
    println!("OUTCOME {outcome}");
}

/// Runs one case in its own process: `passed: parsed|unparseable`, `stack overflow` or `other
/// failure`.
fn run_child(kind: &str, levels: usize) -> String {
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "nesting_child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, format!("{kind}:{levels}"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    // The child's line can follow the test runner's own text on the same line.
    if let Some(rest) = stdout.split("OUTCOME ").nth(1) {
        let outcome = rest.split_whitespace().next().unwrap_or_default();
        return format!("passed: {outcome}");
    }
    if stderr.contains("overflow") {
        "stack overflow".to_owned()
    } else {
        format!("other failure ({:?})", output.status.code())
    }
}

const KINDS: [&str; 8] = [
    "subshell",
    "group",
    "if",
    "while",
    "function",
    "subst-subshell",
    "test-paren",
    "case",
];
const FORMS: [&str; 3] = ["subst-unquoted", "subst-quoted", "subst-operand"];

/// Test-first confirmation run of D-031 (critic CR-38): a 10 000-level command per kind, and 64
/// levels inside each of `MAX_DEPTH` nested substitutions per form, each in its own process, the
/// table printed for the task report. No case may abort its process.
#[test]
fn nesting_confirmation_no_case_overflows_the_stack() {
    let build = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let cases = KINDS
        .iter()
        .map(|k| (*k, 10_000))
        .chain(FORMS.iter().map(|f| (*f, 64)));
    let mut failures = Vec::new();
    for (kind, levels) in cases {
        let outcome = run_child(kind, levels);
        println!("D-031 | {kind} | {levels} | {build} | {outcome}");
        if !outcome.starts_with("passed") {
            failures.push(format!("{kind}: {outcome}"));
        }
    }
    // Before the fix of D-031 the table is the record (C001-T-134 step 1b); the assertion is
    // enabled with the nesting check (step 3).
    if NESTING_CHECK_BUILT {
        assert!(failures.is_empty(), "{failures:?}");
    } else {
        println!("D-031 record only (before the fix): {failures:?}");
    }
}

/// The level of `kind` nested `n` deep: the kinds that hold one level per nesting, plus one for
/// the `[[ … ]]` around the parentheses and for the substitution of `$( ( … ) )`; a `case` counts
/// 8 levels (defect D-040).
fn total(kind: &str, n: usize) -> usize {
    match kind {
        "test-paren" => n + 1,
        "subst-subshell" => 2 * n,
        "case" => 9 * n,
        "case-plain" => 8 * n,
        _ => n,
    }
}

/// The module-level check at the bound (C001-TC-110): for each kind, the deepest nesting within
/// 64 levels in all is parsed and one more is unparseable, each in its own process on a 2 MiB
/// stack.
#[test]
fn nesting_at_the_bound_for_each_kind() {
    let mut failures = Vec::new();
    // A `case` counts 8 levels, so at most 8 nested `case` commands are parsed, whose time
    // brush-parser 0.5.0 bounds (defect D-040, Q-casenesting-01). The bound is checked on plain
    // `case` commands: brush-parser 0.5.0 parses no `case` inside a subshell `( … )` at any
    // depth (the pattern's `)`), so that kind is unparseable on both sides of the bound.
    for kind in KINDS
        .iter()
        .filter(|k| **k != "case")
        .chain(&["case-plain"])
    {
        let deepest = (1..=64).rev().find(|n| total(kind, *n) <= 64).unwrap();
        for (n, want) in [
            (deepest, "passed: parsed"),
            (deepest + 1, "passed: unparseable"),
        ] {
            let got = run_child(kind, n);
            println!("bound | {kind} | {n} ({} levels) | {got}", total(kind, n));
            if got != want {
                failures.push(format!("{kind} {n}: got {got}, want {want}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The analysis times that the task report records (defect D-040, C001-RISK-032): 8 nested
/// `case` commands, the deepest that the bound admits, and 7 steps of `( case x in a) …;; esac )`
/// (63 levels), the deepest of that nesting handed to the parser. Printed, not asserted: a time
/// above 1 s in the release build is the trigger of C001-RISK-032.
#[test]
fn nesting_case_analysis_times() {
    let build = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    for (kind, n) in [("case-plain", 8), ("case", 7)] {
        let command = nested(kind, n);
        let (outcome, elapsed) = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn(move || {
                let start = std::time::Instant::now();
                let outcome = match analyse(&command) {
                    Analysis::Parsed(_) => "parsed",
                    Analysis::Unparseable => "unparseable",
                };
                (outcome, start.elapsed())
            })
            .unwrap()
            .join()
            .unwrap();
        println!(
            "case time | {build} | {kind} {n} ({} levels) | {outcome} | {elapsed:?}",
            total(kind, n)
        );
    }
}

// ---- C001-TS-07520, row 5 of C001-TS-0711 and row 4 of C001-TS-0712 ---------------------------

mod common;

use std::sync::{Arc, Mutex};

use common::settings::{Project, opts};
use common::{Behavior, Fixture, call, response, spec_fixtures, text};
use futures_util::StreamExt;
use oxigent_core::permission::gate::{CallbackDecision, CallbackRequest, GateCallback};
use oxigent_protocol::{
    Message, PermissionMode,
    RuleBehavior::{self, Deny},
};

/// The environment variable that selects the scenario child role: the row index.
const SCENARIO: &str = "OXIGENT_NESTING_SCENARIO";

/// One row: the command, the rules, the mode and the expected outcome (`silent`, `asked` with no
/// suggestion, `denied`).
struct Row {
    name: String,
    command: String,
    rules: Vec<(RuleBehavior, &'static str)>,
    mode: Option<PermissionMode>,
    expected: &'static str,
}

fn rows() -> Vec<Row> {
    let row = |kind: &str, levels: usize, inner: &str, expected: &'static str| Row {
        name: format!("C001-TS-07520 {kind} {levels}"),
        command: nested_with(kind, levels, inner),
        rules: Vec::new(),
        mode: None,
        expected,
    };
    let mut rows: Vec<Row> = [
        "subshell",
        "group",
        "if",
        "while",
        "function",
        "subst-subshell",
    ]
    .iter()
    .map(|k| row(k, 10_000, "echo hi", "asked"))
    .collect();
    rows.push(row("test-paren-echo", 10_000, "-n x", "asked"));
    rows.push(row("case", 10_000, "echo hi", "asked"));
    rows.push(Row {
        rules: vec![(Deny, "Bash(*rm -rf build*)")],
        ..row("subshell", 10_000, "rm -rf build", "denied")
    });
    for kind in ["subshell", "group", "if"] {
        rows.push(row(kind, 64, "echo hi", "silent"));
        rows.push(row(kind, 65, "echo hi", "asked"));
    }
    // Rows 16 and 17: 40 + 1 + 40 levels over two texts (critic CR-80).
    rows.push(row("spread-unquoted", 40, "echo hi", "asked"));
    rows.push(row("spread-quoted", 40, "echo hi", "asked"));
    // Rows 18 and 19: 8 nested `case` commands count 64 levels, 9 count 72 (defect D-040).
    rows.push(row("case-plain", 8, "echo hi", "silent"));
    rows.push(row("case-plain", 9, "echo hi", "asked"));
    // Q-bypassunresolved-01: row 5 of C001-TS-0711 and row 4 of C001-TS-0712.
    let bypass = Some(PermissionMode::BypassPermissions);
    rows.push(Row {
        name: "C001-TS-0711 row 5".into(),
        mode: bypass.clone(),
        ..row("subshell", 65, "echo hi", "silent")
    });
    rows.push(Row {
        name: "C001-TS-0712 row 4".into(),
        mode: bypass,
        rules: vec![(Deny, "Bash(*echo hi*)")],
        ..row("subshell", 65, "echo hi", "denied")
    });
    rows
}

/// The scenario child role: an open `Client` on a runtime whose threads have a 2 MiB stack;
/// turn 1 requests the row's Bash call, turn 2 answers with text. Prints the outcome.
#[test]
fn nesting_scenario_child() {
    let Ok(index) = std::env::var(SCENARIO) else {
        return;
    };
    let row = rows().swap_remove(index.parse().unwrap());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(STACK)
        .enable_all()
        .build()
        .unwrap();
    let outcome = runtime.block_on(async move {
        let p = Project::new("nesting");
        std::fs::create_dir_all(p.cwd.join("build")).unwrap();
        let requests: Arc<Mutex<Vec<CallbackRequest>>> = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&requests);
        let callback: GateCallback = Arc::new(move |r: CallbackRequest| {
            log.lock().unwrap().push(r);
            Box::pin(async {
                Ok(CallbackDecision::Deny {
                    message: "no".into(),
                    interrupt: false,
                })
            })
        });
        let s = p.start_with(
            &p.cwd,
            &[],
            false,
            None,
            Some(callback),
            &opts(&p, &row.rules, row.mode.clone()),
        );
        let stub = Fixture::with(
            "Bash",
            false,
            serde_json::json!({"type": "object"}),
            Behavior::Content(
                vec![oxigent_protocol::ToolResultContent::Text { text: "ok".into() }],
                false,
            ),
        );
        let mock = oxigent_model::mock::MockModelClient::new();
        mock.push(response(
            "msg_1",
            &[call(
                "t1",
                "Bash",
                serde_json::json!({"command": row.command}),
            )],
            "tool_use",
        ));
        mock.push(response("msg_2", &[text("turn 1")], "end_turn"));
        mock.push(response("msg_3", &[text("turn 2")], "end_turn"));
        let mut spec = spec_fixtures(std::slice::from_ref(&stub));
        spec.gate = Arc::new(s.engine);
        let (handle, mut stream) = oxigent_core::session::start_client(spec, Arc::new(mock));
        let mut results = 0;
        for turn in ["one", "two"] {
            handle.send(turn).await.unwrap();
            while let Some(m) = stream.next().await {
                if matches!(m, Message::Result(_)) {
                    results += 1;
                    break;
                }
            }
        }
        handle.close().await;
        assert!(p.cwd.join("build").exists(), "build still exists");
        let requests = requests.lock().unwrap().clone();
        let kind = match (stub.run_count(), requests.as_slice()) {
            (1, []) => "silent".to_owned(),
            (0, [one]) if one.context.suggestions.is_empty() => "asked".to_owned(),
            (0, [_]) => "asked-with-suggestion".to_owned(),
            (0, []) => "denied".to_owned(),
            other => format!("unexpected {:?}", (other.0, other.1.len())),
        };
        format!("{kind} results={results}")
    });
    println!("SCENARIO {outcome}");
}

/// C001-TS-07520 with row 5 of C001-TS-0711 and row 4 of C001-TS-0712, each row in its own
/// process (a stack overflow aborts only that child).
#[test]
fn nesting_scenarios_ts_07520() {
    let mut failures = Vec::new();
    for (index, row) in rows().iter().enumerate() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "nesting_scenario_child",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(SCENARIO, index.to_string())
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let got = stdout
            .split("SCENARIO ")
            .nth(1)
            .map(|rest| rest.lines().next().unwrap_or_default().to_owned())
            .unwrap_or_else(|| {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if stderr.contains("overflow") {
                    "stack overflow".to_owned()
                } else {
                    format!("other failure ({:?})", output.status.code())
                }
            });
        let want = format!("{} results=2", row.expected);
        println!("{} | {got}", row.name);
        if got != want {
            failures.push(format!("{}: got {got}, want {want}", row.name));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
