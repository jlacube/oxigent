//! Unit and property tests of the parse step (C001-T-078, C001-TC-079; C001-IF-004 "Synopsis",
//! "Rule values", "Exit codes"; C001-ADR-007 rules 2 to 4).
//!
//! The cli crate has no library target (its README), so the parse and help modules are compiled
//! into this test from their source files.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../src/args.rs"]
#[allow(dead_code)]
mod args;
#[path = "../src/escape.rs"]
#[allow(dead_code)]
mod escape;
#[path = "../src/help.rs"]
#[allow(dead_code)]
mod help;

use std::ffi::OsString;
use std::path::PathBuf;

use args::{CliArgs, Command, OutputFormat, UsageError, parse};
use oxigent_protocol::PermissionMode;
use proptest::prelude::*;

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn run(args: &[&str]) -> CliArgs {
    match parse(os(args)) {
        Ok(Command::Run(a)) => a,
        other => panic!("{args:?}: expected a run, got {other:?}"),
    }
}

fn usage(args: &[&str]) -> UsageError {
    match parse(os(args)) {
        Err(e) => e,
        other => panic!("{args:?}: expected a usage error, got {other:?}"),
    }
}

// C001-T-142: --list-sessions (C001-IF-004 "Synopsis", "Session list" item 1).

#[test]
fn list_sessions_flag_reaches_its_field_with_the_flags_that_keep_no_effect() {
    let a = run(&[
        "--list-sessions",
        "-o",
        "jsonl",
        "-C",
        "dir",
        "-m",
        "m",
        "--max-turns",
        "3",
        "--allowed-tools",
        "Read",
    ]);
    assert!(a.list_sessions);
    assert_eq!(a.output_format, OutputFormat::Jsonl);
    assert_eq!(a.cwd, Some(PathBuf::from("dir")));
}

#[test]
fn list_sessions_conflicts_name_both_arguments() {
    for (args, other) in [
        (&["--list-sessions", "Say hello"][..], "[PROMPT]"),
        (&["--list-sessions", ""][..], "[PROMPT]"),
        (&["Say hello", "--list-sessions"][..], "[PROMPT]"),
        (&["--list-sessions", "-c"][..], "--continue"),
        (&["--continue", "--list-sessions"][..], "--continue"),
        (&["--list-sessions", "-r", "x"][..], "--resume <SESSION_ID>"),
        (&["--list-sessions", "-i"][..], "--interactive"),
    ] {
        let e = usage(args);
        assert_eq!(e.code(), "ERR-CLI-001", "{args:?}");
        let m = e.message();
        assert!(
            m.contains("'--list-sessions'") && m.contains(&format!("'{other}'")),
            "{args:?}: {m}"
        );
    }
}

#[test]
fn list_sessions_keeps_the_value_checks_of_the_other_flags() {
    for (args, flag) in [
        (&["--list-sessions", "--max-turns", "0"][..], "--max-turns"),
        (&["--list-sessions", "-o", "xml"][..], "--output-format"),
        (
            &["--list-sessions", "--disallowed-tools", "Web*"][..],
            "--disallowed-tools",
        ),
        (
            &["--list-sessions", "--permission-mode", "bypassPermissions"][..],
            "bypassPermissions",
        ),
    ] {
        let m = usage(args).message();
        assert!(m.contains(flag), "{args:?}: {m}");
    }
}

#[test]
fn no_arguments_is_a_run_with_defaults() {
    let a = run(&[]);
    assert_eq!(a, CliArgs::default());
    assert_eq!(a.output_format, OutputFormat::Text);
}

#[test]
fn every_flag_reaches_its_field() {
    let a = run(&[
        "-o",
        "json",
        "-m",
        "test-model-1m",
        "--permission-mode",
        "acceptEdits",
        "--allowed-tools",
        "Read",
        "--allowed-tools",
        "Bash(make)",
        "--disallowed-tools",
        "Bash(rm *)",
        "--max-turns",
        "2",
        "-C",
        "some/dir",
        "-r",
        "8d6f0c1e-3a3b-4f5e-9c1d-2b7a6e5f4d3c",
        "-i",
        "Say hello",
    ]);
    assert_eq!(a.output_format, OutputFormat::Json);
    assert_eq!(a.model.as_deref(), Some("test-model-1m"));
    assert_eq!(a.permission_mode, Some(PermissionMode::AcceptEdits));
    assert!(!a.allow_bypass_permissions);
    assert_eq!(a.allowed_tools, ["Read", "Bash(make)"]);
    assert_eq!(a.disallowed_tools, ["Bash(rm *)"]);
    assert_eq!(a.max_turns, Some(2));
    assert_eq!(a.cwd, Some(PathBuf::from("some/dir")));
    assert!(!a.continue_session);
    assert_eq!(
        a.resume.as_deref(),
        Some("8d6f0c1e-3a3b-4f5e-9c1d-2b7a6e5f4d3c")
    );
    assert!(a.interactive);
    assert_eq!(a.prompt.as_deref(), Some("Say hello"));
}

#[test]
fn long_flags_with_equals_and_short_flags_attached() {
    let a = run(&[
        "--output-format=jsonl",
        "-mhaiku",
        "--cwd=x y",
        "--max-turns=7",
        "-c",
    ]);
    assert_eq!(a.output_format, OutputFormat::Jsonl);
    assert_eq!(a.model.as_deref(), Some("haiku"));
    assert_eq!(a.cwd, Some(PathBuf::from("x y")));
    assert_eq!(a.max_turns, Some(7));
    assert!(a.continue_session);
}

#[test]
fn grouped_short_flags() {
    let a = run(&["-ci", "Go on"]);
    assert!(a.continue_session && a.interactive);
    assert_eq!(a.prompt.as_deref(), Some("Go on"));
}

#[test]
fn double_dash_ends_the_options() {
    let a = run(&["--", "--not-a-flag"]);
    assert_eq!(a.prompt.as_deref(), Some("--not-a-flag"));
    let a = run(&["-m", "m", "--", "-i"]);
    assert!(!a.interactive);
    assert_eq!(a.prompt.as_deref(), Some("-i"));
}

#[test]
fn help_and_version() {
    for flag in ["-h", "--help"] {
        assert!(matches!(parse(os(&[flag])), Ok(Command::Help)), "{flag}");
    }
    for flag in ["-V", "--version"] {
        assert!(matches!(parse(os(&[flag])), Ok(Command::Version)), "{flag}");
    }
    assert!(matches!(
        parse(os(&["Say hello", "--help"])),
        Ok(Command::Help)
    ));
    assert_eq!(
        help::version(),
        format!("oxigent {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn every_permission_mode_and_bypass_with_the_opt_in() {
    for (text, mode) in [
        ("default", PermissionMode::Default),
        ("acceptEdits", PermissionMode::AcceptEdits),
        ("dontAsk", PermissionMode::DontAsk),
    ] {
        assert_eq!(
            run(&["--permission-mode", text]).permission_mode,
            Some(mode)
        );
    }
    let a = run(&[
        "--permission-mode",
        "bypassPermissions",
        "--allow-bypass-permissions",
    ]);
    assert_eq!(a.permission_mode, Some(PermissionMode::BypassPermissions));
    assert!(a.allow_bypass_permissions);
    let a = run(&[
        "--allow-bypass-permissions",
        "--permission-mode",
        "bypassPermissions",
    ]);
    assert_eq!(a.permission_mode, Some(PermissionMode::BypassPermissions));
}

#[test]
fn flag_values_are_case_sensitive() {
    assert!(matches!(
        usage(&["--permission-mode", "AcceptEdits"]),
        UsageError::InvalidValue { .. }
    ));
    assert!(matches!(
        usage(&["-o", "JSON"]),
        UsageError::InvalidValue { .. }
    ));
}

#[test]
fn ts_1254_unknown_mode_names_the_flag_and_the_value() {
    let e = usage(&["Say hello", "--permission-mode", "yolo"]);
    assert_eq!(e.code(), "ERR-CLI-001");
    let m = e.message();
    assert!(
        m.contains("--permission-mode") && m.contains("'yolo'"),
        "{m}"
    );
}

#[test]
fn ts_1255_bypass_without_opt_in() {
    let e = usage(&["Delete build", "--permission-mode", "bypassPermissions"]);
    assert_eq!(e, UsageError::BypassWithoutOptIn);
    assert_eq!(e.code(), "ERR-CLI-002");
    assert_eq!(
        e.message(),
        "error: bypassPermissions needs --allow-bypass-permissions\n"
    );
}

#[test]
fn ts_1262_invalid_max_turns() {
    for value in ["abc", "-1", "0", "1.5", ""] {
        let e = usage(&["Say hello", "--max-turns", value]);
        assert!(
            e.message().contains("--max-turns"),
            "{value}: {}",
            e.message()
        );
    }
    assert_eq!(run(&["--max-turns", "1"]).max_turns, Some(1));
}

#[test]
fn ts_1282_usage_errors_name_the_offending_flag() {
    let rows: [(&[&str], &str); 5] = [
        (&["Say hello", "--frobnicate"], "'--frobnicate'"),
        (&["Say hello", "--output-format", "xml"], "--output-format"),
        (&["Say hello", "--model"], "--model"),
        (
            &["Say hello", "--disallowed-tools", "Web*"],
            "--disallowed-tools",
        ),
        (
            &["Say hello", "--allowed-tools", "Bash(echo ))"],
            "--allowed-tools",
        ),
    ];
    let mut failed = Vec::new();
    for (args, flag) in rows {
        match parse(os(args)) {
            Err(e) if e.code() == "ERR-CLI-001" && e.message().contains(flag) => {}
            other => failed.push(format!("{args:?}: {other:?}")),
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn usage_messages_follow_the_clap_layout() {
    let m = usage(&["--frobnicate"]).message();
    assert_eq!(
        m,
        "error: unexpected argument '--frobnicate' found\n\nUsage: oxigent [OPTIONS] [PROMPT]\n\nFor more information, try '--help'.\n"
    );
    let m = usage(&["-o", "xml"]).message();
    assert!(m.starts_with("error: invalid value 'xml' for '--output-format <FORMAT>'\n  [possible values: text, json, jsonl]\n"), "{m}");
    assert!(
        m.ends_with("\n\nFor more information, try '--help'.\n"),
        "{m}"
    );
    let m = usage(&["--model"]).message();
    assert!(
        m.starts_with("error: a value is required for '--model <MODEL>' but none was supplied\n"),
        "{m}"
    );
}

#[test]
fn conflicts_repeats_and_extra_arguments() {
    let e = usage(&["-c", "-r", "x"]);
    assert!(
        e.message().contains("'--continue'") && e.message().contains("'--resume <SESSION_ID>'"),
        "{}",
        e.message()
    );
    let e = usage(&["-m", "a", "-m", "b"]);
    assert!(
        e.message()
            .contains("'--model <MODEL>' cannot be used multiple times"),
        "{}",
        e.message()
    );
    let e = usage(&["first", "second"]);
    assert!(
        e.message().contains("unexpected argument 'second' found"),
        "{}",
        e.message()
    );
    let e = usage(&["--continue=yes"]);
    assert!(e.message().contains("--continue"), "{}", e.message());
}

#[test]
fn ts_1309_blank_prompt_arguments() {
    for prompt in ["", "  \t ", "\n"] {
        let e = usage(&[prompt]);
        assert_eq!(e, UsageError::EmptyPrompt, "{prompt:?}");
        assert_eq!(e.code(), "ERR-CLI-005");
        assert_eq!(e.message(), "error: the prompt is empty\n");
    }
}

/// C001-IF-004 "Rule values": the star check runs on `--allowed-tools` only.
#[test]
fn rule_values_star_check_under_both_flags() {
    for value in ["*", "Web*", "Web*(x"] {
        assert_eq!(
            run(&["--allowed-tools", value]).allowed_tools,
            [value],
            "{value}"
        );
    }
    assert_eq!(run(&["--disallowed-tools", "*"]).disallowed_tools, ["*"]);
    for value in ["Web*", "Web*(x"] {
        let e = usage(&["--disallowed-tools", value]);
        assert!(
            e.message().contains("--disallowed-tools"),
            "{value}: {}",
            e.message()
        );
    }
}

/// The flag values of the scenarios that run in later tasks (C001-T-079, C001-T-081, C001-T-087)
/// reach their fields unchanged.
#[test]
fn flag_values_of_scenarios_run_elsewhere() {
    assert_eq!(
        run(&["-m", "test-model-1m", "x"]).model.as_deref(),
        Some("test-model-1m")
    );
    for value in ["Read", "Bash(make)", "Web*"] {
        assert_eq!(run(&["--allowed-tools", value, "x"]).allowed_tools, [value]);
    }
    for value in ["Read", "Bash(make)"] {
        assert_eq!(
            run(&["--disallowed-tools", value, "x"]).disallowed_tools,
            [value]
        );
    }
    assert_eq!(run(&["--max-turns", "2", "x"]).max_turns, Some(2));
    assert_eq!(
        run(&["--output-format", "json", "x"]).output_format,
        OutputFormat::Json
    );
    assert_eq!(
        run(&["-C", "/tmp/work dir", "x"]).cwd,
        Some(PathBuf::from("/tmp/work dir"))
    );
}

#[test]
fn rule_values_reach_the_option_untrimmed() {
    assert_eq!(
        run(&["--allowed-tools", " Read "]).allowed_tools,
        [" Read "]
    );
}

#[cfg(windows)]
#[test]
fn non_utf8_arguments_on_windows() {
    use std::os::windows::ffi::OsStringExt;
    let lone = OsString::from_wide(&[0x0048, 0xD800]);
    let e = parse(vec![lone.clone()]).unwrap_err();
    assert_eq!(e.code(), "ERR-CLI-001");
    assert!(e.message().contains("invalid UTF-8"), "{}", e.message());
    let e = parse(vec![OsString::from("-m"), lone]).unwrap_err();
    assert!(e.message().contains("--model"), "{}", e.message());
}

#[cfg(unix)]
#[test]
fn non_utf8_arguments_on_unix() {
    use std::os::unix::ffi::OsStringExt;
    let bad = OsString::from_vec(vec![b'H', 0xff]);
    let e = parse(vec![bad]).unwrap_err();
    assert!(e.message().contains("invalid UTF-8"), "{}", e.message());
}

#[test]
fn help_text_matches_the_synopsis_of_c001_if_004() {
    let spec = include_str!(
        "../../../.sdd/_archive/001-porting-anthropic-agents-sdk-from-ts-to/10-spec/50-interfaces/oxigent-cli.md"
    );
    let start =
        spec.find("## Synopsis\n```text\n").expect("synopsis") + "## Synopsis\n```text\n".len();
    let end = start + spec[start..].find("```").expect("end of synopsis");
    let synopsis: Vec<String> = spec[start..end]
        .replace("\r\n", "\n")
        .lines()
        .enumerate()
        .map(|(i, l)| {
            if i == 0 {
                format!("Usage: {l}")
            } else {
                l.to_owned()
            }
        })
        .collect();
    let help: Vec<&str> = help::HELP.lines().collect();
    assert_eq!(help, synopsis);
}

proptest! {
    /// Any rule an `--allowed-tools` flag accepts reaches `allowed_tools` unchanged.
    #[test]
    fn allowed_tools_values_pass_unchanged(name in "[A-Za-z*]{1,8}", spec in proptest::option::of("[a-z :*/.]{0,12}")) {
        let value = match &spec { Some(s) => format!("{name}({s})"), None => name.clone() };
        if let Ok(Command::Run(a)) = parse(os(&["--allowed-tools", &value])) {
            prop_assert_eq!(a.allowed_tools, vec![value]);
        }
    }

    /// The prompt argument reaches `prompt` unchanged unless it is blank.
    #[test]
    fn prompts_pass_unchanged(prompt in "[^-].{0,40}") {
        match parse(os(&[&prompt])) {
            Ok(Command::Run(a)) => prop_assert_eq!(a.prompt, Some(prompt)),
            Err(UsageError::EmptyPrompt) => prop_assert!(prompt.trim().is_empty()),
            other => prop_assert!(false, "{:?}", other),
        }
    }
}
