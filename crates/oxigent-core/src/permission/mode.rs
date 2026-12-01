//! Permission modes (C001-REQ-0701 to C001-REQ-0713; C001-T-042).
//!
//! - `default`: the ask outcome calls the permission callback; with no callback the call is
//!   denied (C001-REQ-0703).
//! - `acceptEdits`: a Write or Edit call inside the working directories and not on a protected
//!   path is approved when no deny or ask rule matches (C001-REQ-0704).
//! - `dontAsk`: the ask outcome denies without calling the callback (C001-REQ-0705).
//! - `bypassPermissions`: every call that no deny or ask rule stops is approved (C001-REQ-0706);
//!   it needs the explicit opt-in (C001-REQ-0707, C001-REQ-0713) and is refused as root
//!   (C001-REQ-0708).
//!
//! The decision order that places these effects among the rules is C001-T-043's; this module
//! answers the mode's part of it and holds the mode in effect for a session.

use std::sync::{Mutex, PoisonError};

use oxigent_protocol::PermissionMode;

use super::root::running_as_root;

/// Why a permission mode is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeRefusal {
    /// `bypassPermissions` without the explicit opt-in (ERR-PERM-001).
    NoOptIn,
    /// `bypassPermissions` while running as root (ERR-PERM-002).
    RunningAsRoot,
    /// A mode outside the slice (C001-REQ-0701).
    Unsupported(String),
}

/// Whether `mode` may take effect, given the bypass opt-in and whether the process runs as root.
///
/// # Errors
///
/// The [`ModeRefusal`] of the first failed condition.
pub fn check_mode(mode: &PermissionMode, opt_in: bool, root: bool) -> Result<(), ModeRefusal> {
    match mode {
        PermissionMode::Default | PermissionMode::AcceptEdits | PermissionMode::DontAsk => Ok(()),
        PermissionMode::BypassPermissions if !opt_in => Err(ModeRefusal::NoOptIn),
        PermissionMode::BypassPermissions if root => Err(ModeRefusal::RunningAsRoot),
        PermissionMode::BypassPermissions => Ok(()),
        PermissionMode::Other(name) => Err(ModeRefusal::Unsupported(name.clone())),
        other => Err(ModeRefusal::Unsupported(format!("{other:?}"))),
    }
}

/// The kind of call a mode looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeCall {
    /// A Write or Edit call, or a Bash output redirection, with where its target lies.
    FileEdit {
        /// Inside the working directories (C001-IF-011 §8).
        inside: bool,
        /// On a protected path (C001-IF-011 §6).
        protected: bool,
    },
    /// Any other call.
    Other,
}

/// Whether `mode` approves `call` once no deny or ask rule matched it: `acceptEdits` for file
/// edits inside the working directories off protected paths, `bypassPermissions` for every call.
#[must_use]
pub fn mode_approves(mode: &PermissionMode, call: ModeCall) -> bool {
    matches!(
        (mode, call),
        (PermissionMode::BypassPermissions, _)
            | (
                PermissionMode::AcceptEdits,
                ModeCall::FileEdit {
                    inside: true,
                    protected: false,
                },
            )
    )
}

/// What the ask outcome becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskResolution {
    /// Call the permission callback.
    Callback,
    /// Deny the call without asking.
    Deny,
}

/// The ask outcome under `mode`: denied in `dontAsk` or when no callback is registered
/// (C001-REQ-0703, C001-REQ-0705), else the callback decides.
#[must_use]
pub fn ask_resolution(mode: &PermissionMode, has_callback: bool) -> AskResolution {
    if *mode == PermissionMode::DontAsk || !has_callback {
        AskResolution::Deny
    } else {
        AskResolution::Callback
    }
}

/// The permission mode in effect for a session, read at the start of each permission check
/// (C001-REQ-0710).
#[derive(Debug)]
pub struct ModeState {
    current: Mutex<PermissionMode>,
    opt_in: bool,
}

impl ModeState {
    /// The state of a session that starts in `initial`, already checked, with the bypass opt-in
    /// given or not.
    #[must_use]
    pub fn new(initial: PermissionMode, opt_in: bool) -> Self {
        Self {
            current: Mutex::new(initial),
            opt_in,
        }
    }

    /// The mode in effect.
    #[must_use]
    pub fn current(&self) -> PermissionMode {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Switches to `mode` for every check that starts afterwards and returns the mode now in
    /// effect with whether it changed (C001-REQ-0710, C001-REQ-0711).
    ///
    /// # Errors
    ///
    /// The [`ModeRefusal`] of `mode`; the current mode is kept (C001-REQ-0713).
    pub fn set(&self, mode: PermissionMode) -> Result<(PermissionMode, bool), ModeRefusal> {
        check_mode(&mode, self.opt_in, running_as_root())?;
        let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *current != mode;
        *current = mode.clone();
        Ok((mode, changed))
    }
}
