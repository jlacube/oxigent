//! C001-TC-040, module level (C001-T-042): the outcome per mode and call kind, the bypass
//! conditions and the switch rules (C001-REQ-0701 to C001-REQ-0713). C001-TS-0701 and
//! C001-TS-0719 run in `crates/oxigent/tests/permission_modes.rs`, which drives the options and
//! `Client`; C001-T-121 adds the other scenarios as written to this file, C001-TS-0714 with the
//! `linux_root_` prefix that the `test-linux-root` job selects.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_core::permission::mode::{
    AskResolution, ModeCall, ModeRefusal, ModeState, ask_resolution, check_mode, mode_approves,
};
use oxigent_core::permission::root::running_as_root;
use oxigent_protocol::PermissionMode as M;

const EDIT_INSIDE: ModeCall = ModeCall::FileEdit {
    inside: true,
    protected: false,
};
const EDIT_OUTSIDE: ModeCall = ModeCall::FileEdit {
    inside: false,
    protected: false,
};
const EDIT_PROTECTED: ModeCall = ModeCall::FileEdit {
    inside: true,
    protected: true,
};

#[test]
fn modes_outcome_per_mode_and_call_kind() {
    // (mode, call) -> approved before the ask outcome, once no deny or ask rule matched.
    let rows = [
        (M::Default, EDIT_INSIDE, false),
        (M::Default, ModeCall::Other, false),
        (M::AcceptEdits, EDIT_INSIDE, true),
        (M::AcceptEdits, EDIT_OUTSIDE, false),
        (M::AcceptEdits, EDIT_PROTECTED, false),
        (M::AcceptEdits, ModeCall::Other, false),
        (M::DontAsk, EDIT_INSIDE, false),
        (M::DontAsk, ModeCall::Other, false),
        (M::BypassPermissions, EDIT_INSIDE, true),
        (M::BypassPermissions, EDIT_OUTSIDE, true),
        (M::BypassPermissions, EDIT_PROTECTED, true),
        (M::BypassPermissions, ModeCall::Other, true),
    ];
    for (mode, call, approved) in rows {
        assert_eq!(mode_approves(&mode, call), approved, "{mode:?} {call:?}");
    }
}

#[test]
fn modes_the_ask_outcome_per_mode() {
    // C001-REQ-0703, C001-REQ-0705.
    for mode in [M::Default, M::AcceptEdits, M::BypassPermissions] {
        assert_eq!(
            ask_resolution(&mode, true),
            AskResolution::Callback,
            "{mode:?}"
        );
        assert_eq!(
            ask_resolution(&mode, false),
            AskResolution::Deny,
            "{mode:?}: nobody to ask"
        );
    }
    assert_eq!(ask_resolution(&M::DontAsk, true), AskResolution::Deny);
    assert_eq!(ask_resolution(&M::DontAsk, false), AskResolution::Deny);
}

#[test]
fn modes_bypass_conditions() {
    // C001-REQ-0701, C001-REQ-0707, C001-REQ-0708.
    for mode in [M::Default, M::AcceptEdits, M::DontAsk] {
        for (opt_in, root) in [(false, false), (true, true)] {
            assert_eq!(check_mode(&mode, opt_in, root), Ok(()), "{mode:?}");
        }
    }
    assert_eq!(
        check_mode(&M::BypassPermissions, false, false),
        Err(ModeRefusal::NoOptIn)
    );
    assert_eq!(
        check_mode(&M::BypassPermissions, false, true),
        Err(ModeRefusal::NoOptIn)
    );
    assert_eq!(
        check_mode(&M::BypassPermissions, true, true),
        Err(ModeRefusal::RunningAsRoot)
    );
    assert_eq!(check_mode(&M::BypassPermissions, true, false), Ok(()));
    assert_eq!(
        check_mode(&M::Other("plan".to_owned()), true, false),
        Err(ModeRefusal::Unsupported("plan".to_owned()))
    );
}

#[test]
fn modes_switch_rules() {
    // C001-REQ-0710, C001-REQ-0711, C001-REQ-0713.
    let state = ModeState::new(M::Default, false);
    assert_eq!(state.current(), M::Default);
    assert_eq!(state.set(M::AcceptEdits), Ok((M::AcceptEdits, true)));
    assert_eq!(
        state.current(),
        M::AcceptEdits,
        "later checks see the new mode"
    );
    assert_eq!(
        state.set(M::AcceptEdits),
        Ok((M::AcceptEdits, false)),
        "no change"
    );
    assert_eq!(state.set(M::BypassPermissions), Err(ModeRefusal::NoOptIn));
    assert_eq!(
        state.current(),
        M::AcceptEdits,
        "a refused switch keeps the mode"
    );
    assert!(state.set(M::Other("plan".to_owned())).is_err());
    assert_eq!(state.current(), M::AcceptEdits);

    let opted_in = ModeState::new(M::Default, true);
    let switched = opted_in.set(M::BypassPermissions);
    if running_as_root() {
        assert_eq!(switched, Err(ModeRefusal::RunningAsRoot));
        assert_eq!(opted_in.current(), M::Default);
    } else {
        assert_eq!(switched, Ok((M::BypassPermissions, true)));
    }
}

#[test]
fn modes_running_as_root_is_false_off_unix() {
    if cfg!(windows) {
        assert!(!running_as_root());
    }
}

/// Root-gated module test (C001-T-042 step 4): selected by the `test-linux-root` job, which runs
/// as user ID 0; elsewhere it returns with a printed reason.
#[test]
fn linux_root_bypass_is_refused_as_root() {
    if !cfg!(target_os = "linux") || !running_as_root() {
        eprintln!("skipped: needs Linux and user ID 0 (the test-linux-root job)");
        return;
    }
    assert_eq!(
        check_mode(&M::BypassPermissions, true, running_as_root()),
        Err(ModeRefusal::RunningAsRoot)
    );
    let state = ModeState::new(M::Default, true);
    assert_eq!(
        state.set(M::BypassPermissions),
        Err(ModeRefusal::RunningAsRoot)
    );
    assert_eq!(state.current(), M::Default);
}
