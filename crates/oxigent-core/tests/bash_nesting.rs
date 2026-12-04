//! C001-TC-110 (C001-T-134): the nesting bound of the Bash analysis (C001-IF-011 §4.1; defect
//! D-031). Its own test binary, because a stack overflow aborts the whole process: each case runs
//! in a child process (this binary re-executed with `--exact nesting_child`), and the parent reads
//! the child's exit status.
#![allow(clippy::unwrap_used, clippy::panic)] // test code (C001-T-018)

use std::process::Command;

use oxigent_core::permission::bash::{Analysis, analyse};

/// The environment variable that selects the child role: `<kind>:<levels>`.
const CHILD: &str = "OXIGENT_NESTING_CHILD";
/// The stack of the thread that runs the analysis (critic CR-38).
const STACK: usize = 2 * 1024 * 1024;
/// Whether the nesting check of C001-T-134 step 3 is built; until then the confirmation table is a
/// record, not an assertion (step 1b).
const NESTING_CHECK_BUILT: bool = false;
/// The substitution nesting limit of the adapter as built (`adapter.rs` › `MAX_DEPTH`).
const MAX_DEPTH: usize = 64;

/// A command of `kind` nested `n` levels deep.
fn nested(kind: &str, n: usize) -> String {
    let wrap = |open: &str, inner: &str, close: &str| {
        format!("{}{inner}{}", open.repeat(n), close.repeat(n))
    };
    match kind {
        "subshell" => wrap("(", "echo hi", ")"),
        "group" => wrap("{ ", "echo hi;", " };"),
        "if" => wrap("if true; then ", "echo hi", "; fi"),
        "while" => wrap("while true; do ", "echo hi", "; done"),
        "function" => wrap("f() { ", "echo hi", "; }"),
        "subst-subshell" => format!("echo {}", wrap("$( ( ", "echo hi", " ) )")),
        "test-paren" => format!("[[ {} ]]", wrap("( ", "a == a", " )")),
        "case" => wrap("( case x in a) ", "echo hi", " ;; esac )"),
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
