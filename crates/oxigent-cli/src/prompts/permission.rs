//! The permission handler (C001-T-085; C001-IF-004 "Commands", permission prompt; C001-REQ-1214
//! to C001-REQ-1217, C001-REQ-1233, C001-REQ-1246). With a terminal on standard input and
//! standard error it shows the tool, its escaped input and the updates that allow always saves,
//! then reads one answer; without one it denies.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxigent::{
    PermissionDecision, PermissionRequest, PermissionRule, PermissionUpdate, PermissionUpdateKind,
    UpdateDestination,
};

use super::PromptIo;
use crate::escape::StderrText;
use crate::input::{Input, Prompts};

/// The denial of an answer other than `y` and an offered `a` (C001-REQ-1217).
pub const DENIED: &str = "denied by the user";

/// The denial without a terminal (C001-REQ-1233).
pub const NO_TERMINAL: &str = "no terminal is available for approval";

/// Where a rule's path prefix leads, for the directory suffix (C001-REQ-1246).
#[derive(Debug, Clone)]
pub struct Places {
    /// The session's working directory: the prefix `/`.
    pub cwd: PathBuf,
    /// The home directory: the prefix `~/`.
    pub home: Option<PathBuf>,
}

/// Decides `request`: with `io` (a terminal on standard input and standard error) through the
/// approval prompt, without it a denial.
pub(crate) async fn decide<R: Prompts + Send, W: Write + Send>(
    io: Option<&PromptIo<R, W>>,
    request: &PermissionRequest,
    places: &Places,
) -> PermissionDecision {
    let Some(io) = io else {
        return PermissionDecision::deny(NO_TERMINAL);
    };
    let (text, offered) = prompt(request, places);
    match io.ask(&text).await {
        Input::Line(line) if line.trim() == "y" => PermissionDecision::allow(),
        Input::Line(line) if offered && line.trim() == "a" => {
            PermissionDecision::allow_with_updates(saved(&request.suggestions))
        }
        Input::Line(_) | Input::End => PermissionDecision::deny(DENIED),
    }
}

/// The handler on the app's prompts; `io` is `None` without a terminal.
pub(crate) fn handler<R, W>(
    io: Option<Arc<PromptIo<R, W>>>,
    places: Places,
) -> impl oxigent::PermissionHandler
where
    R: Prompts + Send + 'static,
    W: Write + Send + 'static,
{
    let places = Arc::new(places);
    move |request: PermissionRequest| {
        let (io, places) = (io.clone(), Arc::clone(&places));
        async move { Ok(decide(io.as_deref(), &request, &places).await) }
    }
}

/// The suggestions as allow always saves them: each destination set to `Local`.
fn saved(suggestions: &[PermissionUpdate]) -> Vec<PermissionUpdate> {
    suggestions
        .iter()
        .map(|s| PermissionUpdate::new(s.kind.clone(), UpdateDestination::Local))
        .collect()
}

/// The prompt text and whether it offers allow always: `suggestions` is not empty and every
/// entry can be shown.
pub(crate) fn prompt(request: &PermissionRequest, places: &Places) -> (StderrText, bool) {
    let mut text = StderrText::fixed("Tool: ");
    text.push_value(&request.tool_name);
    text.push_fixed("\nInput:\n");
    let input =
        serde_json::to_string_pretty(&request.input).unwrap_or_else(|_| request.input.to_string());
    for line in input.lines() {
        text.push_value(line);
        text.push_fixed("\n");
    }
    let lines: Option<Vec<StderrText>> = request
        .suggestions
        .iter()
        .map(|update| entry_lines(update, places))
        .collect::<Option<Vec<_>>>()
        .map(|all| all.into_iter().flatten().collect());
    let offered = match lines {
        Some(lines) if !request.suggestions.is_empty() => {
            text.push_fixed("Saved for this folder if you answer a:\n");
            for line in lines {
                text.push_fixed("  ");
                text.push(line);
                text.push_fixed("\n");
            }
            true
        }
        _ => false,
    };
    text.push_fixed(if offered {
        "Allow? [y] once, [n] deny, [a] always:"
    } else {
        "Allow? [y] once, [n] deny:"
    });
    (text, offered)
}

/// The JSON string of a value with one (`allow`, `acceptEdits`, …), from `to_value`.
fn json_name(value: serde_json::Result<serde_json::Value>) -> String {
    value
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The lines of one update; `None` for a kind the app cannot show.
fn entry_lines(update: &PermissionUpdate, places: &Places) -> Option<Vec<StderrText>> {
    let rule_line = |verb: &'static str, behavior: String, rule: &PermissionRule| {
        let mut line = StderrText::fixed(verb);
        line.push_value(&behavior);
        line.push_fixed(" rule ");
        line.push_value(&rule.to_string());
        line
    };
    let path_line = |verb: &'static str, dir: &Path| {
        let mut line = StderrText::fixed(verb);
        line.push_value(&dir.display().to_string());
        line
    };
    Some(match &update.kind {
        PermissionUpdateKind::AddRules { behavior, rules } => rules
            .iter()
            .map(|rule| {
                let mut line = rule_line("add ", json_name(serde_json::to_value(behavior)), rule);
                if names_directory(rule, places) {
                    line.push_fixed(" (this directory and everything in it)");
                }
                line
            })
            .collect(),
        PermissionUpdateKind::ReplaceRules { behavior, rules } => {
            let mut line = StderrText::fixed("replace saved ");
            line.push_value(&json_name(serde_json::to_value(behavior)));
            line.push_fixed(" rules with ");
            if rules.is_empty() {
                line.push_fixed("nothing");
            }
            for (i, rule) in rules.iter().enumerate() {
                if i > 0 {
                    line.push_fixed(", ");
                }
                line.push_value(&rule.to_string());
            }
            vec![line]
        }
        PermissionUpdateKind::RemoveRules { behavior, rules } => rules
            .iter()
            .map(|rule| rule_line("remove ", json_name(serde_json::to_value(behavior)), rule))
            .collect(),
        PermissionUpdateKind::SetMode { mode } => {
            let mut line = StderrText::fixed("set mode ");
            line.push_value(&json_name(serde_json::to_value(mode)));
            vec![line]
        }
        PermissionUpdateKind::AddDirectories { directories } => directories
            .iter()
            .map(|d| path_line("add working directory ", d))
            .collect(),
        PermissionUpdateKind::RemoveDirectories { directories } => directories
            .iter()
            .map(|d| path_line("remove working directory ", d))
            .collect(),
        // A later kind withdraws allow always: it never saves what the user has not seen.
        _ => return None,
    })
}

/// True for a Read or Edit rule naming a directory that exists now (directory suffix of
/// C001-IF-004): the `\` escapes of C001-IF-011 §9 removed, the prefix resolved (`//` absolute,
/// `/` below the working directory, `~/` below the home directory); a pattern of another form or
/// with an unescaped wildcard names no directory.
fn names_directory(rule: &PermissionRule, places: &Places) -> bool {
    if !matches!(rule.tool_name(), "Read" | "Edit") {
        return false;
    }
    let Some(pattern) = rule.specifier() else {
        return false;
    };
    let mut text = String::with_capacity(pattern.len());
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(escaped) => text.push(escaped),
                None => return false,
            },
            '*' | '?' | '[' | ']' | '{' | '}' => return false,
            c => text.push(c),
        }
    }
    let path = if let Some(rest) = text.strip_prefix("//") {
        let drive = rest.as_bytes().get(1) == Some(&b':');
        if cfg!(windows) && drive {
            PathBuf::from(rest)
        } else {
            PathBuf::from(format!("/{rest}"))
        }
    } else if let Some(rest) = text.strip_prefix("~/") {
        match &places.home {
            Some(home) => home.join(rest),
            None => return false,
        }
    } else if let Some(rest) = text.strip_prefix('/') {
        places.cwd.join(rest)
    } else {
        return false;
    };
    path.is_dir()
}
