//! Permission modes, rules and updates (C001-IF-002 §6).
//!
//! C001-T-006 adds [`PermissionMode`], which the init and status messages carry; C001-T-007 adds
//! the rules, updates and destinations.

use crate::json::open_string_enum;

/// Permission mode of a session (C001-REQ-0701).
///
/// JSON: `"default"`, `"acceptEdits"`, `"dontAsk"`, `"bypassPermissions"` (the reference spelling,
/// shared with settings files); any other string reads as [`PermissionMode::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::PermissionMode;
///
/// assert_eq!(serde_json::to_value(PermissionMode::AcceptEdits)?, "acceptEdits");
/// let mode: PermissionMode = serde_json::from_value("plan".into())?;
/// assert_eq!(mode, PermissionMode::Other("plan".to_owned()));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PermissionMode {
    /// Ask for every call no rule settles (`default`).
    Default,
    /// Accept file edits without asking (`acceptEdits`).
    AcceptEdits,
    /// Deny every call no rule allows, without asking (`dontAsk`).
    DontAsk,
    /// Allow every call (`bypassPermissions`).
    BypassPermissions,
    /// A mode this version does not know; holds its JSON string.
    Other(String),
}

open_string_enum!(PermissionMode, "permission mode" {
    Default => "default",
    AcceptEdits => "acceptEdits",
    DontAsk => "dontAsk",
    BypassPermissions => "bypassPermissions",
});
