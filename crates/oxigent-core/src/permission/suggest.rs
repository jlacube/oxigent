//! Suggested permission updates for the callback (C001-IF-011 §9; C001-REQ-0749, C001-REQ-0768).
//!
//! Each suggestion is the narrowest allow rule that names the call's own target, with destination
//! `Session`; never a working directory, never a mode change:
//!
//! | Call | Rule |
//! |---|---|
//! | Bash | `Bash(<matching text>)` for each subcommand not yet approved |
//! | Write, Edit | `Edit(/<path relative to the primary working directory>)`, or `Edit(//<absolute path>)` outside it |
//! | Read, Glob, Grep | `Read(//<absolute path>)` (the search path for Glob and Grep); `Read(/<relative path>)` inside the primary working directory |
//! | WebFetch | `WebFetch(domain:<host>)` |
//! | any other tool | `<tool name>` |
//!
//! Paths are the lexical form with `/` separators; the pattern characters `*`, `?`, `[`, `]` and
//! `\` are escaped with `\` so the rule names that path only. A call on a protected path gets no
//! suggestion.

use oxigent_protocol::{
    PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior, UpdateDestination,
};

/// `path` with the glob characters `*`, `?`, `[`, `]` and `\` escaped by `\`.
#[must_use]
pub fn escape_pattern(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The path part of a Read or Edit rule for the lexical path `path` (`/`-separated):
/// `/<relative>` below the primary working directory `cwd`, else `//<absolute>`.
#[must_use]
pub fn path_specifier(path: &str, cwd: &str) -> String {
    let cwd = cwd.strip_suffix('/').unwrap_or(cwd);
    match path
        .strip_prefix(cwd)
        .and_then(|rest| rest.strip_prefix('/'))
    {
        Some(relative) if !relative.is_empty() => format!("/{}", escape_pattern(relative)),
        _ => {
            let absolute = path.strip_prefix('/').unwrap_or(path);
            format!("//{}", escape_pattern(absolute))
        }
    }
}

/// One `AddRules` allow update with destination `Session` for `rules`; `None` when a rule does not
/// parse or there is none.
#[must_use]
pub fn add_rules(rules: &[(&str, Option<String>)]) -> Option<PermissionUpdate> {
    let rules: Vec<PermissionRule> = rules
        .iter()
        .map(|(tool, spec)| PermissionRule::new(*tool, spec.clone()))
        .collect::<Result<_, _>>()
        .ok()?;
    (!rules.is_empty()).then(|| {
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules,
            },
            UpdateDestination::Session,
        )
    })
}

/// The host of a URL: the authority without user information and port; `None` when the text is
/// not an absolute `scheme://host` URL.
#[must_use]
pub fn url_host(url: &str) -> Option<String> {
    let (_, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host_port = authority.rsplit('@').next()?;
    let host = if let Some(bracketed) = host_port.strip_prefix('[') {
        bracketed.split(']').next()?
    } else {
        host_port.split(':').next()?
    };
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}
