//! Permission modes, rules and updates (C001-IF-002 §6).
//!
//! A rule is parsed from its text form with `FromStr` (grammar of C001-IF-011 §2) or built from
//! its parts with [`PermissionRule::new`].

use std::fmt;
use std::path::PathBuf;

use serde_json::{Map, Value};

use crate::ProtocolError;
use crate::json::{
    FromJson, Reader, ToJson, Writer, closed_string_enum, open_string_enum, serde_via_json,
};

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

/// Behavior of a permission rule: the list (`permissions.allow`, `.ask`, `.deny`) it belongs to.
///
/// JSON: `"allow"`, `"ask"`, `"deny"` (the settings keys of C001-IF-007); any other value is an
/// error.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::RuleBehavior;
///
/// assert_eq!(serde_json::to_value(RuleBehavior::Ask)?, "ask");
/// assert_eq!(serde_json::from_value::<RuleBehavior>("deny".into())?, RuleBehavior::Deny);
/// assert!(serde_json::from_value::<RuleBehavior>("block".into()).is_err());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RuleBehavior {
    /// Approve matching calls (`allow`).
    Allow,
    /// Ask the permission handler for matching calls (`ask`).
    Ask,
    /// Refuse matching calls (`deny`).
    Deny,
}

closed_string_enum!(RuleBehavior, "rule behavior" {
    Allow => "allow",
    Ask => "ask",
    Deny => "deny",
});

/// A permission rule: `Tool` or `Tool(specifier)`; grammar in C001-IF-011 §2.
///
/// Two rules are equal when their tool names and specifier texts are equal, compared exactly
/// (C001-IF-011 §10). [`Display`](fmt::Display) writes the text form `Tool` or `Tool(specifier)`.
///
/// JSON: `{"tool_name": …, "specifier": …}`, `specifier` omitted for a bare tool name. Reading
/// applies the same checks as [`PermissionRule::new`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::PermissionRule;
///
/// let rule = PermissionRule::new("Bash", Some("git status".to_owned()))?;
/// assert_eq!(rule.to_string(), "Bash(git status)");
/// let json = serde_json::to_value(&rule)?;
/// assert_eq!(json, serde_json::json!({"tool_name": "Bash", "specifier": "git status"}));
/// assert_eq!(serde_json::from_value::<PermissionRule>(json)?, rule);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PermissionRule {
    tool_name: String,
    specifier: Option<String>,
}

impl PermissionRule {
    /// A rule for `tool_name`, with an optional specifier.
    ///
    /// Checks the parts against C001-IF-011 §2: the tool name is `*` or 1 to 64 ASCII letters,
    /// digits, `_` and `-`; a specifier, when present, is not empty. Nothing is trimmed or
    /// otherwise normalised.
    ///
    /// # Errors
    ///
    /// A [`RuleParseError`] holding the rule's text form and the reason.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::PermissionRule;
    ///
    /// let any_tool = PermissionRule::new("*", None)?;
    /// assert_eq!(any_tool.tool_name(), "*");
    /// assert!(PermissionRule::new("Bash", Some(String::new())).is_err());
    /// assert!(PermissionRule::new("my tool", None).is_err());
    /// # Ok::<(), oxigent_protocol::RuleParseError>(())
    /// ```
    pub fn new(
        tool_name: impl Into<String>,
        specifier: Option<String>,
    ) -> Result<Self, RuleParseError> {
        let rule = Self {
            tool_name: tool_name.into(),
            specifier,
        };
        let name = rule.tool_name.as_str();
        let reason = if name.is_empty() {
            Some("the tool name is empty")
        } else if name == "*" {
            None
        } else if !name.chars().all(is_tool_name_char) {
            Some("the tool name must be \"*\" or consist of ASCII letters, digits, \"_\" and \"-\"")
        } else if name.len() > 64 {
            Some("the tool name has more than 64 characters")
        } else {
            None
        }
        .or_else(|| (rule.specifier.as_deref() == Some("")).then_some("the specifier is empty"));
        match reason {
            None => Ok(rule),
            Some(reason) => Err(RuleParseError {
                rule: rule.to_string(),
                reason: reason.to_owned(),
            }),
        }
    }

    /// The tool name, `*` for every tool.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::PermissionRule;
    ///
    /// let rule = PermissionRule::new("WebFetch", Some("domain:example.com".to_owned()))?;
    /// assert_eq!(rule.tool_name(), "WebFetch");
    /// # Ok::<(), oxigent_protocol::RuleParseError>(())
    /// ```
    #[must_use]
    pub fn tool_name(&self) -> &str {
        &self.tool_name
    }

    /// The specifier, `None` for a bare tool name.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::PermissionRule;
    ///
    /// let rule = PermissionRule::new("Read", Some("//etc/hosts".to_owned()))?;
    /// assert_eq!(rule.specifier(), Some("//etc/hosts"));
    /// assert_eq!(PermissionRule::new("Read", None)?.specifier(), None);
    /// # Ok::<(), oxigent_protocol::RuleParseError>(())
    /// ```
    #[must_use]
    pub fn specifier(&self) -> Option<&str> {
        self.specifier.as_deref()
    }
}

/// Parses the text form `Tool` or `Tool(specifier)` (C001-IF-011 §2).
///
/// Leading and trailing white space of the whole rule is removed; nothing else is normalised.
/// The specifier runs from the first `(` to the `)` that balances it, which must be the rule's
/// last character, so parentheses inside a specifier must balance.
///
/// # Errors
///
/// A [`RuleParseError`] holding the trimmed rule and the reason: an empty or invalid tool name,
/// an empty specifier (`Tool()`), an unbalanced `(` or text after the closing `)`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::PermissionRule;
///
/// let rule: PermissionRule = " Bash(npm run test:*) ".parse()?;
/// assert_eq!(rule.tool_name(), "Bash");
/// assert_eq!(rule.specifier(), Some("npm run test:*"));
/// assert!("Bash(make".parse::<PermissionRule>().is_err());
/// assert!("Read(//a)(//b)".parse::<PermissionRule>().is_err());
/// # Ok::<(), oxigent_protocol::RuleParseError>(())
/// ```
impl std::str::FromStr for PermissionRule {
    type Err = RuleParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let text = s.trim();
        let error = |reason: &str| RuleParseError {
            rule: text.to_owned(),
            reason: reason.to_owned(),
        };
        let Some(open) = text.find('(') else {
            return Self::new(text, None).map_err(|e| error(&e.reason));
        };
        let mut depth = 0usize;
        let mut close = None;
        for (index, c) in text.char_indices().skip_while(|(i, _)| *i < open) {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(index);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else {
            return Err(error("unbalanced \"(\""));
        };
        if close + 1 != text.len() {
            return Err(error("text after the closing \")\""));
        }
        let tool_name = &text[..open];
        if tool_name.is_empty() {
            return Err(error("the tool name is empty"));
        }
        Self::new(tool_name, Some(text[open + 1..close].to_owned())).map_err(|e| error(&e.reason))
    }
}

fn is_tool_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

impl fmt::Display for PermissionRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.specifier {
            None => f.write_str(&self.tool_name),
            Some(specifier) => write!(f, "{}({specifier})", self.tool_name),
        }
    }
}

/// A permission rule that does not follow the grammar of C001-IF-011 §2.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{PermissionRule, RuleParseError};
///
/// let error: RuleParseError = PermissionRule::new("Edit", Some(String::new())).unwrap_err();
/// assert_eq!(error.rule, "Edit()");
/// assert!(error.to_string().contains("Edit()"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuleParseError {
    /// The rule as written.
    pub rule: String,
    /// What is wrong with it.
    pub reason: String,
}

impl fmt::Display for RuleParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid permission rule {:?}: {}",
            self.rule, self.reason
        )
    }
}

impl std::error::Error for RuleParseError {}

/// One permission update of an allow decision (C001-REQ-0757); it acts on the one layer its
/// destination names (C001-IF-011 §10).
///
/// JSON: the fields of the kind with its `type` tag (see [`PermissionUpdateKind`]), plus
/// `destination`, all in snake_case (C001-IF-002 §6); the `mode` of a `set_mode` update keeps
/// the [`PermissionMode`] spelling. Unknown fields are ignored. Serialisation fails when a
/// directory is not valid Unicode.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{
///     PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior, UpdateDestination,
/// };
/// use serde_json::json;
///
/// let update = PermissionUpdate::new(
///     PermissionUpdateKind::AddRules {
///         behavior: RuleBehavior::Allow,
///         rules: vec![PermissionRule::new("WebSearch", None)?],
///     },
///     UpdateDestination::Session,
/// );
/// let json = serde_json::to_value(&update)?;
/// assert_eq!(json, json!({
///     "type": "add_rules",
///     "behavior": "allow",
///     "rules": [{"tool_name": "WebSearch"}],
///     "destination": "session"
/// }));
/// assert_eq!(serde_json::from_value::<PermissionUpdate>(json)?, update);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PermissionUpdate {
    /// What the update changes.
    pub kind: PermissionUpdateKind,
    /// The layer it changes.
    pub destination: UpdateDestination,
}

impl PermissionUpdate {
    /// An update of `kind` on the layer of `destination`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{PermissionMode, PermissionUpdate, PermissionUpdateKind, UpdateDestination};
    ///
    /// let update = PermissionUpdate::new(
    ///     PermissionUpdateKind::SetMode { mode: PermissionMode::AcceptEdits },
    ///     UpdateDestination::Local,
    /// );
    /// assert_eq!(update.destination, UpdateDestination::Local);
    /// ```
    #[must_use]
    pub fn new(kind: PermissionUpdateKind, destination: UpdateDestination) -> Self {
        Self { kind, destination }
    }

    /// Rules and directories counted as entries (C001-REQ-0762); a mode change counts as none.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::path::PathBuf;
    /// use oxigent_protocol::{PermissionMode, PermissionUpdate, PermissionUpdateKind, UpdateDestination};
    ///
    /// let dirs = PermissionUpdate::new(
    ///     PermissionUpdateKind::AddDirectories {
    ///         directories: vec![PathBuf::from("/srv/a"), PathBuf::from("/srv/b")],
    ///     },
    ///     UpdateDestination::Session,
    /// );
    /// assert_eq!(dirs.entry_count(), 2);
    /// let mode = PermissionUpdate::new(
    ///     PermissionUpdateKind::SetMode { mode: PermissionMode::Default },
    ///     UpdateDestination::Session,
    /// );
    /// assert_eq!(mode.entry_count(), 0);
    /// ```
    #[must_use]
    pub fn entry_count(&self) -> usize {
        match &self.kind {
            PermissionUpdateKind::AddRules { rules, .. }
            | PermissionUpdateKind::ReplaceRules { rules, .. }
            | PermissionUpdateKind::RemoveRules { rules, .. } => rules.len(),
            PermissionUpdateKind::AddDirectories { directories }
            | PermissionUpdateKind::RemoveDirectories { directories } => directories.len(),
            PermissionUpdateKind::SetMode { .. } => 0,
        }
    }
}

/// What a permission update changes; effect per kind in C001-IF-011 §10.
///
/// JSON `type` tags: `"add_rules"`, `"replace_rules"`, `"remove_rules"` (with `behavior` and
/// `rules`), `"set_mode"` (with `mode`), `"add_directories"`, `"remove_directories"` (with
/// `directories`, an array of path strings). An unknown tag is an error, among them the
/// reference camelCase tags such as `addRules`.
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
/// use oxigent_protocol::{PermissionUpdate, PermissionUpdateKind};
/// use serde_json::json;
///
/// let update: PermissionUpdate = serde_json::from_value(json!({
///     "type": "remove_directories",
///     "directories": ["/srv/data"],
///     "destination": "user_settings"
/// }))?;
/// assert_eq!(
///     update.kind,
///     PermissionUpdateKind::RemoveDirectories { directories: vec![PathBuf::from("/srv/data")] }
/// );
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PermissionUpdateKind {
    /// Appends each listed rule not yet in the layer's `behavior` list (`add_rules`).
    AddRules {
        /// The list the rules go to.
        behavior: RuleBehavior,
        /// The rules to add.
        rules: Vec<PermissionRule>,
    },
    /// The layer's `behavior` list becomes exactly the listed rules (`replace_rules`).
    ReplaceRules {
        /// The list to replace.
        behavior: RuleBehavior,
        /// The new content of the list.
        rules: Vec<PermissionRule>,
    },
    /// Removes each listed rule from the layer's `behavior` list (`remove_rules`).
    RemoveRules {
        /// The list the rules are removed from.
        behavior: RuleBehavior,
        /// The rules to remove.
        rules: Vec<PermissionRule>,
    },
    /// Sets the session's permission mode (`set_mode`).
    SetMode {
        /// The new mode.
        mode: PermissionMode,
    },
    /// Appends each directory not yet in the layer's additional directories (`add_directories`).
    AddDirectories {
        /// The directories to add.
        directories: Vec<PathBuf>,
    },
    /// Removes equal directories from the layer's additional directories
    /// (`remove_directories`).
    RemoveDirectories {
        /// The directories to remove.
        directories: Vec<PathBuf>,
    },
}

/// The layer a permission update acts on (C001-REQ-0769, C001-IF-011 §10).
///
/// JSON: `"session"`, `"project_settings"`, `"local_settings"`, `"user_settings"`; any other
/// value is an error, among them the reference spellings `projectSettings`, `localSettings`,
/// `userSettings` and `cliArg` (C001-IF-002 §6).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::UpdateDestination;
///
/// assert_eq!(serde_json::to_value(UpdateDestination::Project)?, "project_settings");
/// assert_eq!(
///     serde_json::from_value::<UpdateDestination>("local_settings".into())?,
///     UpdateDestination::Local
/// );
/// assert!(serde_json::from_value::<UpdateDestination>("cliArg".into()).is_err());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UpdateDestination {
    /// The in-memory session layer; nothing is saved (`session`).
    Session,
    /// The project settings layer of the primary working directory (`project_settings`).
    Project,
    /// The local settings layer of the primary working directory (`local_settings`).
    Local,
    /// The user settings file (`user_settings`).
    User,
}

closed_string_enum!(UpdateDestination, "update destination" {
    Session => "session",
    Project => "project_settings",
    Local => "local_settings",
    User => "user_settings",
});

impl ToJson for PermissionRule {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .put("tool_name", &self.tool_name)
            .opt("specifier", &self.specifier)
            .finish(&Map::new())
    }
}

impl FromJson for PermissionRule {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "permission rule")?;
        let tool_name: String = r.req("tool_name")?;
        let specifier: Option<String> = r.opt("specifier")?;
        Self::new(tool_name, specifier)
            .map_err(|e| ProtocolError::new(format!("permission rule: {e}")))
    }
}

impl ToJson for PermissionUpdate {
    fn to_json_value(&self) -> Value {
        let writer = match &self.kind {
            PermissionUpdateKind::AddRules { behavior, rules } => Writer::new()
                .tag("type", "add_rules")
                .put("behavior", behavior)
                .put("rules", rules),
            PermissionUpdateKind::ReplaceRules { behavior, rules } => Writer::new()
                .tag("type", "replace_rules")
                .put("behavior", behavior)
                .put("rules", rules),
            PermissionUpdateKind::RemoveRules { behavior, rules } => Writer::new()
                .tag("type", "remove_rules")
                .put("behavior", behavior)
                .put("rules", rules),
            PermissionUpdateKind::SetMode { mode } => {
                Writer::new().tag("type", "set_mode").put("mode", mode)
            }
            PermissionUpdateKind::AddDirectories { directories } => Writer::new()
                .tag("type", "add_directories")
                .put("directories", directories),
            PermissionUpdateKind::RemoveDirectories { directories } => Writer::new()
                .tag("type", "remove_directories")
                .put("directories", directories),
        };
        writer
            .put("destination", &self.destination)
            .finish(&Map::new())
    }
}

impl FromJson for PermissionUpdate {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "permission update")?;
        let tag: String = r.req("type")?;
        let kind = match tag.as_str() {
            "add_rules" => PermissionUpdateKind::AddRules {
                behavior: r.req("behavior")?,
                rules: r.req("rules")?,
            },
            "replace_rules" => PermissionUpdateKind::ReplaceRules {
                behavior: r.req("behavior")?,
                rules: r.req("rules")?,
            },
            "remove_rules" => PermissionUpdateKind::RemoveRules {
                behavior: r.req("behavior")?,
                rules: r.req("rules")?,
            },
            "set_mode" => PermissionUpdateKind::SetMode {
                mode: r.req("mode")?,
            },
            "add_directories" => PermissionUpdateKind::AddDirectories {
                directories: r.req("directories")?,
            },
            "remove_directories" => PermissionUpdateKind::RemoveDirectories {
                directories: r.req("directories")?,
            },
            other => {
                return Err(ProtocolError::new(format!(
                    "permission update: unknown type {other:?}"
                )));
            }
        };
        Ok(Self {
            kind,
            destination: r.req("destination")?,
        })
    }
}

serde_via_json!(PermissionRule);

impl serde::Serialize for PermissionUpdate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if let PermissionUpdateKind::AddDirectories { directories }
        | PermissionUpdateKind::RemoveDirectories { directories } = &self.kind
            && let Some(bad) = directories.iter().find(|d| d.to_str().is_none())
        {
            return Err(<S::Error as serde::ser::Error>::custom(format!(
                "permission update: the directory {} is not valid Unicode",
                bad.display()
            )));
        }
        serde::Serialize::serialize(&self.to_json_value(), serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PermissionUpdate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_json_value(value).map_err(|e| <D::Error as serde::de::Error>::custom(e.reason))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rule(tool: &str, specifier: Option<&str>) -> PermissionRule {
        PermissionRule::new(tool, specifier.map(str::to_owned)).expect("valid rule")
    }

    fn round_trip(update: &PermissionUpdate) {
        let text = serde_json::to_string(update).expect("writes");
        let read: PermissionUpdate = serde_json::from_str(&text).expect("reads");
        assert_eq!(&read, update);
    }

    #[test]
    fn every_update_kind_and_destination_round_trips() {
        let rules = vec![
            rule("Bash", Some("npm test *")),
            rule("*", None),
            rule("Edit", Some("/src/**")),
        ];
        let dirs = vec![
            PathBuf::from("/srv/a"),
            PathBuf::from(r"C:\work\b"),
            PathBuf::from("Grüße"),
        ];
        let destinations = [
            UpdateDestination::Session,
            UpdateDestination::Project,
            UpdateDestination::Local,
            UpdateDestination::User,
        ];
        for behavior in [RuleBehavior::Allow, RuleBehavior::Ask, RuleBehavior::Deny] {
            for destination in destinations {
                for kind in [
                    PermissionUpdateKind::AddRules {
                        behavior,
                        rules: rules.clone(),
                    },
                    PermissionUpdateKind::ReplaceRules {
                        behavior,
                        rules: Vec::new(),
                    },
                    PermissionUpdateKind::RemoveRules {
                        behavior,
                        rules: rules.clone(),
                    },
                    PermissionUpdateKind::SetMode {
                        mode: PermissionMode::DontAsk,
                    },
                    PermissionUpdateKind::SetMode {
                        mode: PermissionMode::Other("plan".into()),
                    },
                    PermissionUpdateKind::AddDirectories {
                        directories: dirs.clone(),
                    },
                    PermissionUpdateKind::RemoveDirectories {
                        directories: dirs.clone(),
                    },
                ] {
                    round_trip(&PermissionUpdate::new(kind, destination));
                }
            }
        }
    }

    #[test]
    fn json_tags_follow_the_kind() {
        let update = PermissionUpdate::new(
            PermissionUpdateKind::SetMode {
                mode: PermissionMode::BypassPermissions,
            },
            UpdateDestination::User,
        );
        assert_eq!(
            serde_json::to_value(&update).expect("writes"),
            json!({"type": "set_mode", "mode": "bypassPermissions", "destination": "user_settings"})
        );
        let replace = PermissionUpdate::new(
            PermissionUpdateKind::ReplaceRules {
                behavior: RuleBehavior::Deny,
                rules: vec![rule("Read", Some("//etc"))],
            },
            UpdateDestination::Project,
        );
        assert_eq!(
            serde_json::to_value(&replace).expect("writes"),
            json!({"type": "replace_rules", "behavior": "deny",
                   "rules": [{"tool_name": "Read", "specifier": "//etc"}], "destination": "project_settings"})
        );
    }

    #[test]
    fn invalid_update_json_is_an_error() {
        for bad in [
            json!({"type": "future_kind", "destination": "session"}),
            json!({"type": "add_rules", "behavior": "allow", "rules": [], "destination": "cliArg"}),
            json!({"type": "add_rules", "behavior": "maybe", "rules": [], "destination": "session"}),
            json!({"type": "add_rules", "behavior": "allow", "rules": [{"tool_name": "a b"}], "destination": "session"}),
            json!({"type": "add_rules", "behavior": "allow", "rules": [{"tool_name": "Bash", "specifier": ""}], "destination": "session"}),
            json!({"type": "set_mode", "destination": "session"}),
            json!({"type": "add_directories", "directories": [1], "destination": "session"}),
            json!(["add_rules"]),
        ] {
            assert!(
                serde_json::from_value::<PermissionUpdate>(bad.clone()).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn tool_names_follow_the_grammar() {
        assert!(PermissionRule::new("a".repeat(64), None).is_ok());
        assert!(PermissionRule::new("mcp-tool_2", Some("x:y".into())).is_ok());
        for bad in ["", " Bash", "Bash ", "Bä", "Bash(x)", "a*", &"a".repeat(65)] {
            let error = PermissionRule::new(bad, None).unwrap_err();
            assert_eq!(error.rule, bad);
        }
    }

    #[test]
    fn display_writes_the_text_form() {
        assert_eq!(rule("WebSearch", None).to_string(), "WebSearch");
        assert_eq!(rule("Bash", Some("echo (x)")).to_string(), "Bash(echo (x))");
    }

    #[test]
    fn entry_count_counts_rules_and_directories() {
        let rules = PermissionUpdate::new(
            PermissionUpdateKind::RemoveRules {
                behavior: RuleBehavior::Ask,
                rules: vec![rule("A", None); 3],
            },
            UpdateDestination::Session,
        );
        assert_eq!(rules.entry_count(), 3);
    }
}
