//! The session environment (C001-REQ-0815, C001-REQ-0816; C001-T-034).
//!
//! The host environment read once at query start, overlaid by the `env` settings key and then by
//! the `env` option: tool subprocesses and environment-derived configuration (base URL, proxy,
//! credentials) read this view. The host process environment is never modified: nothing here
//! calls `std::env::set_var`. Names compare without regard to case on Windows, where the host
//! environment does.

use std::collections::BTreeMap;

use crate::secret::Secret;

/// Whether two variable names are the same variable on this platform: without regard to case on
/// Windows, letter for letter elsewhere. The one name rule of the session environment, the
/// settings merge and the turn-start reload (C001-T-136).
#[must_use]
pub fn same(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

/// Sets each variable of `vars` in `env`, replacing a variable of the same name.
pub fn overlay(env: &mut Vec<(String, Secret)>, vars: &BTreeMap<String, String>) {
    for (name, value) in vars {
        env.retain(|(existing, _)| !same(existing, name));
        env.push((name.clone(), Secret::from(value.clone())));
    }
}

/// The host environment as read now (a snapshot; the host is not changed later).
#[must_use]
pub fn host() -> Vec<(String, Secret)> {
    std::env::vars_os()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                Secret::from(v.to_string_lossy().into_owned()),
            )
        })
        .collect()
}
