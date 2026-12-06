//! Module-level part of C001-TC-085 (C001-T-083): the `terminal` module with injected
//! console-mode results and an injected input source, and the control-character tracker of
//! standard output (C001-IF-004 "Terminal input", "Terminal state"; C001-REQ-1244, C001-REQ-1248).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../src/output/control_tracker.rs"]
#[allow(dead_code)]
mod control_tracker;
#[path = "../src/terminal/mod.rs"]
#[allow(dead_code)]
mod terminal;

use std::collections::VecDeque;
use std::io;

use control_tracker::ControlTracker;
use terminal::{ModeQuery, RESTORE, StderrState, discard_with, interprets, write_restore};

#[test]
fn the_restore_sequence_of_c001_if_004() {
    let expected = concat!(
        "\x1b7\x1b[r\x1b8",
        "\x1b[0m",
        "\x1b(B\x0f",
        "\x1b[4l",
        "\x1b[?7h",
        "\x1b[?25h",
        "\x1b]8;;\x1b\\",
        "\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\",
    );
    assert_eq!(RESTORE, expected);
}

#[test]
fn control_characters_arm_the_tracker() {
    for c in [
        '\u{0}', '\u{8}', '\u{b}', '\u{d}', '\u{1b}', '\u{1f}', '\u{7f}', '\u{9f}',
    ] {
        let mut t = ControlTracker::default();
        t.observe(&format!("A{c}B"));
        assert!(t.armed(), "{c:?}");
    }
}

#[test]
fn other_characters_leave_the_tracker_unarmed() {
    let mut t = ControlTracker::default();
    t.observe("line 1\nline 2\tcol\u{a0}\u{202e}é→\u{a0}");
    assert!(!t.armed());
    t.observe("\u{7f}");
    assert!(t.armed());
    t.observe("plain");
    assert!(t.armed(), "the tracker stays armed for the run");
}

#[test]
fn interprets_control_sequences_by_platform_rule() {
    // Not a terminal: never.
    for mode in [
        ModeQuery::VirtualTerminal,
        ModeQuery::NoVirtualTerminal,
        ModeQuery::Failed,
    ] {
        assert!(!interprets(false, mode), "{mode:?}");
    }
    // Windows console mode read from the standard-error handle; Unix reports Unix.
    assert!(interprets(true, ModeQuery::VirtualTerminal));
    assert!(!interprets(true, ModeQuery::NoVirtualTerminal));
    // A failed query on a terminal handle counts as interpreting (Q-mintty-01).
    assert!(interprets(true, ModeQuery::Failed));
    assert!(interprets(true, ModeQuery::Unix));
}

#[test]
fn the_restore_writer_follows_the_injected_stderr_state() {
    let cases = [
        // Checks (1) and (2) of the note under C001-TS-1332 on the restore writer.
        (true, true, ModeQuery::Failed, true),
        (true, true, ModeQuery::NoVirtualTerminal, false),
        (true, true, ModeQuery::VirtualTerminal, true),
        (true, true, ModeQuery::Unix, true),
        (true, false, ModeQuery::VirtualTerminal, false),
        (false, true, ModeQuery::VirtualTerminal, false),
    ];
    for (armed, is_terminal, mode, writes) in cases {
        let mut capture = Vec::new();
        let state = StderrState { is_terminal, mode };
        let wrote = write_restore(armed, state, &mut capture).unwrap();
        let expected: &[u8] = if writes { RESTORE.as_bytes() } else { b"" };
        assert_eq!(wrote, writes, "{armed} {state:?}");
        assert_eq!(capture, expected, "{armed} {state:?}");
    }
}

#[test]
fn discard_drops_queued_lines_and_counts_drained_enters() {
    let mut queue: VecDeque<String> = ["a", "b"].map(String::from).into();
    let n = discard_with(&mut queue, || Ok(3));
    assert!(queue.is_empty());
    assert_eq!(n, 5, "2 queued lines and 3 Enter key-downs");
}

#[test]
fn a_failing_drain_still_drops_the_queue_and_does_not_fail() {
    let mut queue: VecDeque<String> = ["typed ahead"].map(String::from).into();
    let n = discard_with(&mut queue, || Err(io::Error::other("not a console")));
    assert!(queue.is_empty());
    assert_eq!(
        n, 1,
        "the failed drain counts nothing; the queued line is counted"
    );
}

#[test]
fn a_pending_partial_line_is_removed_without_counting() {
    // The platform drain removes a partial line (no Enter key-down): it reports 0 lines.
    let mut queue = VecDeque::new();
    let mut drained = false;
    let n = discard_with(&mut queue, || {
        drained = true;
        Ok(0)
    });
    assert!(drained);
    assert_eq!(n, 0);
}
