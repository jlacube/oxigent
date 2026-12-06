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

/// Checks of the approval prompt that drive the handler (C001-T-106). On Windows (D-044, D-045;
/// C001-DOD-037): the approval-prompt part of check (5) of the note under C001-TS-1332, and the
/// Windows escaping check of the note under C001-TS-1321 for the C001-TS-1301 rows, the
/// C001-TS-1302 tool name and the C001-TS-1318 update line. On Linux and macOS: C001-TS-1302
/// (`@unix`). Each case is a fresh run: a fresh handler, writer capture and control tracker, the
/// terminal check of standard error injected as a terminal, and an answer source that ends
/// without a line, so no run waits on the console.
#[cfg(test)]
mod handler_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)
    #![cfg_attr(not(windows), allow(dead_code, unused_imports))] // helpers of the Windows checks

    use std::sync::Mutex;

    use oxigent::{RuleBehavior, SessionId};
    use serde_json::json;

    use super::*;
    use crate::args::OutputFormat;
    use crate::conversation::SharedLines;
    use crate::output::control_tracker::ControlTracker;
    use crate::terminal::{ModeQuery, RESTORE, StderrState};

    /// The reader: `discarded` typed-ahead lines in its queue, then the end of input.
    struct Reader {
        discarded: usize,
    }

    impl Prompts for Reader {
        fn discard(&mut self) -> usize {
            std::mem::take(&mut self.discarded)
        }
        async fn answer(&mut self) -> Input {
            Input::End
        }
    }

    /// A writer capture shared with the prompt.
    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);

    impl Write for Capture {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// One fresh run: `before` written through the app's standard-output path as a result in the
    /// `text` format (nothing when `None`), then the handler decides `request` with `discarded`
    /// lines in the queue. Returns the decision and the captured standard error.
    fn run(
        before: Option<&str>,
        discarded: usize,
        request: &PermissionRequest,
    ) -> (PermissionDecision, String) {
        let mut tracker = ControlTracker::default();
        if let Some(text) = before {
            let message = crate::test_support::result(text);
            if let Some(rendered) = crate::output::render(OutputFormat::Text, &message) {
                crate::emit(&rendered, &mut tracker, &mut Vec::new());
            }
        }
        let capture = Capture::default();
        let state = StderrState {
            is_terminal: true,
            mode: ModeQuery::VirtualTerminal,
        };
        let io = PromptIo::new(
            SharedLines::new(Reader { discarded }),
            capture.clone(),
            state,
            tracker,
        );
        let places = Places {
            cwd: PathBuf::from(r"C:\repo"),
            home: None,
        };
        let decision = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(decide(Some(&io), request, &places));
        let err = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
        (decision, err)
    }

    fn request(tool: &str, input: serde_json::Value) -> PermissionRequest {
        PermissionRequest::new(tool, input, "toolu_1", SessionId::new_random())
    }

    fn bash(command: &str) -> PermissionRequest {
        request("Bash", json!({ "command": command }))
    }

    const NOTICE: &str = "warning: discarded 1 line(s) typed during the turn\n";

    #[cfg(windows)]
    #[test]
    fn win_restore_check_5_before_an_approval_prompt() {
        let (_, err) = run(Some("A\u{1b}[8mB"), 0, &bash("touch x"));
        assert!(
            err.starts_with(&format!("{RESTORE}Tool: Bash\n")),
            "{err:?}"
        );
        assert_eq!(err.matches(RESTORE).count(), 1, "{err:?}");
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_check_5_before_an_approval_prompt_with_the_notice() {
        let (_, err) = run(Some("A\u{1b}[8mB"), 1, &bash("touch x"));
        assert!(
            err.starts_with(&format!("{RESTORE}{NOTICE}Tool: Bash\n")),
            "{err:?}"
        );
        assert_eq!(err.matches(RESTORE).count(), 1, "{err:?}");
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_check_5_before_an_approval_prompt_plain() {
        for discarded in [0, 1] {
            let (_, err) = run(Some("Plain."), discarded, &bash("touch x"));
            assert!(!err.contains(RESTORE), "{discarded}: {err:?}");
            let expected = if discarded == 1 { NOTICE } else { "" };
            assert!(
                err.starts_with(&format!("{expected}Tool: Bash\n")),
                "{discarded}: {err:?}"
            );
        }
    }

    /// Raw characters of the escape form of C001-IF-004, the layout line feed excepted.
    fn raw_escaped(text: &str) -> Vec<char> {
        text.chars()
            .filter(|&c| c != '\n' && crate::escape::is_escaped_char(c))
            .collect()
    }

    /// The visible escape of `c`: the app's `\u{..}` form, or the JSON string escape that the
    /// indented JSON of the input already holds (`\u001b`, `\r`).
    fn shows_escape(text: &str, c: char) -> bool {
        let app: String = c.escape_unicode().collect();
        let json = serde_json::to_string(&c.to_string()).unwrap();
        let json = json.trim_matches('"');
        text.contains(&app) || (json.starts_with('\\') && text.contains(json))
    }

    #[cfg(windows)]
    #[test]
    fn win_escape_the_approval_prompt_shows_visible_escapes() {
        // (input, characters that must show as escapes)
        let rows: [(&str, &[char]); 9] = [
            ("\u{1b}[2K", &['\u{1b}']),
            ("\u{d}", &['\u{d}']),
            ("\u{0}", &['\u{0}']),
            ("\u{7f}", &['\u{7f}']),
            ("\u{85}", &['\u{85}']),
            ("\u{9f}", &['\u{9f}']),
            ("\u{202e}", &['\u{202e}']),
            ("\u{2066}", &['\u{2066}']),
            ("\u{61c}", &['\u{61c}']),
        ];
        let mut failed = Vec::new();
        for (chars, escaped) in rows {
            let (decision, err) = run(
                None,
                0,
                &bash(&format!("touch safe{chars}x.txt && rm -rf ~")),
            );
            let ok = escaped.iter().all(|&c| shows_escape(&err, c))
                && err.contains("rm -rf ~")
                && raw_escaped(&err).is_empty()
                && !err.contains(RESTORE)
                && decision == PermissionDecision::deny(DENIED);
            if !ok {
                failed.push(format!("{chars:?}: {err:?}"));
            }
        }
        // C001-TS-1302: the tool name.
        let (_, err) = run(
            None,
            0,
            &request("look\u{1b}]0;pwned\u{7}up", json!({"q": "x"})),
        );
        if !(err.starts_with("Tool: look\\u{1b}]0;pwned\\u{7}up\n")
            && raw_escaped(&err).is_empty()
            && !err.contains(RESTORE))
        {
            failed.push(format!("tool name: {err:?}"));
        }
        // C001-TS-1318: the update line for the rule text (the `[` escaped, C001-IF-011 §9).
        let path = "//C:/home/a\u{1b}\\[2Kb.txt".to_owned();
        let mut read = request("Read", json!({"file_path": "C:\\home\\a\u{1b}[2Kb.txt"}));
        read.suggestions = vec![PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules: vec![PermissionRule::new("Read", Some(path)).unwrap()],
            },
            UpdateDestination::Session,
        )];
        let (_, err) = run(None, 0, &read);
        if !(err.contains("Saved for this folder if you answer a:\n  add allow rule Read(//C:/home/a\\u{1b}\\[2Kb.txt)\n")
            && raw_escaped(&err).is_empty()
            && !err.contains(RESTORE))
        {
            failed.push(format!("update line: {err:?}"));
        }
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }

    /// C001-TS-1302 (`@unix`, D-045): the handler writes the prompt for a tool name holding
    /// U+001B and U+0007. The writer capture stands for the captured pseudo-terminal, whose output
    /// processing only adds U+000D before each line feed.
    #[cfg(unix)]
    #[test]
    fn handler_ts_1302_a_tool_name_is_escaped_too() {
        let (decision, err) = run(
            None,
            0,
            &request("look\u{1b}]0;pwned\u{7}up", json!({"q": "x"})),
        );
        assert!(
            err.starts_with("Tool: look\\u{1b}]0;pwned\\u{7}up\n"),
            "{err:?}"
        );
        assert!(!err.contains('\u{1b}') && !err.contains('\u{7}'), "{err:?}");
        assert_eq!(decision, PermissionDecision::deny(DENIED));
    }
}
