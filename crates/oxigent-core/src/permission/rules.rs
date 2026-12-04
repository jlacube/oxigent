//! Rule sources and the layered rule set (C001-IF-011 §1 to §3; C001-T-037).
//!
//! Allow, ask and deny rules come from the query options, the programmatic settings, the settings
//! files, the saved-permission file and the session layer (C001-REQ-0714). Each rule keeps its
//! layer, because a permission update acts on one layer only (§10); for the decision all layers
//! merge and their order has no effect.
//!
//! Before a rule enters a layer, [`parse_rule`] applies the checks of §2 and §3:
//!
//! - an allow rule whose tool name contains `*` is ignored with warning
//!   `permissions.allow_glob_ignored` (C001-REQ-0720). This check runs on the text before the
//!   grammar, so `Web*` in an allow rule is ignored (C001-TS-0729) while in a deny or ask rule it
//!   is a parse error; only `*` itself is a tool name (C001-REQ-0719);
//! - a Write, Glob or Grep rule with a specifier, and an allow rule with a `param:value`
//!   specifier, can never match and is ignored with warning `permissions.rule_never_matches`
//!   (C001-REQ-0723);
//! - any other text that does not follow the grammar is a [`RuleParseError`]: a typed error for
//!   the options and the programmatic settings (C001-REQ-0725), a skipped entry with a warning for
//!   files (C001-REQ-0817).

use oxigent_protocol::{
    DiagnosticCode, DiagnosticLevel, PermissionRule, RuleBehavior, RuleParseError,
};
use serde_json::Value;

use crate::diagnostics::Diagnostics;

/// The tools whose specifier has a form of its own (C001-IF-011 §3); every other tool, custom
/// tools included, takes `param:value`.
const SPECIFIER_TOOLS: [&str; 4] = ["Bash", "Read", "Edit", "WebFetch"];

/// Tools whose rules take no specifier: a specifier makes the rule unmatchable (C001-REQ-0723).
const BARE_ONLY_TOOLS: [&str; 3] = ["Write", "Glob", "Grep"];

/// The layer a rule came from (C001-IF-011 §1 and §10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    /// The `allowed_tools` and `disallowed_tools` options.
    Options,
    /// The programmatic settings.
    Programmatic,
    /// The saved-permission file of the primary working directory.
    SavedPermissions,
    /// `.claude/settings.local.json`.
    LocalSettings,
    /// `.claude/settings.json`.
    ProjectSettings,
    /// The user settings file.
    UserSettings,
    /// The in-memory layer of `Session` permission updates.
    Session,
}

/// The rules of one layer, by behavior.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerRules {
    /// Allow rules, in the order added.
    pub allow: Vec<PermissionRule>,
    /// Ask rules, in the order added.
    pub ask: Vec<PermissionRule>,
    /// Deny rules, in the order added.
    pub deny: Vec<PermissionRule>,
}

impl LayerRules {
    /// The list of `behavior`.
    #[must_use]
    pub fn list(&self, behavior: RuleBehavior) -> &[PermissionRule] {
        match behavior {
            RuleBehavior::Allow => &self.allow,
            RuleBehavior::Ask => &self.ask,
            _ => &self.deny,
        }
    }

    /// The list of `behavior`, mutable.
    pub fn list_mut(&mut self, behavior: RuleBehavior) -> &mut Vec<PermissionRule> {
        match behavior {
            RuleBehavior::Allow => &mut self.allow,
            RuleBehavior::Ask => &mut self.ask,
            _ => &mut self.deny,
        }
    }
}

/// The outcome of [`parse_rule`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    /// A rule to keep.
    Rule(PermissionRule),
    /// A rule that is ignored, with the warning to emit.
    Ignored {
        /// `permissions.allow_glob_ignored` or `permissions.rule_never_matches`.
        code: DiagnosticCode,
        /// The rule as written, trimmed.
        rule: String,
        /// Why it is ignored.
        reason: &'static str,
    },
}

/// Parses the text of a `behavior` rule and applies the ignore checks of C001-IF-011 §2 and §3.
///
/// # Errors
///
/// A [`RuleParseError`] when the text does not follow the grammar and is not ignored.
pub fn parse_rule(behavior: RuleBehavior, text: &str) -> Result<Parsed, RuleParseError> {
    let trimmed = text.trim();
    let tool_part = trimmed.split('(').next().unwrap_or(trimmed);
    if behavior == RuleBehavior::Allow && tool_part.contains('*') {
        return Ok(Parsed::Ignored {
            code: DiagnosticCode::PermissionsAllowGlobIgnored,
            rule: trimmed.to_owned(),
            reason: "an allow rule cannot name tools with \"*\"",
        });
    }
    let rule: PermissionRule = trimmed.parse()?;
    Ok(match never_matches(behavior, &rule) {
        Some(reason) => Parsed::Ignored {
            code: DiagnosticCode::PermissionsRuleNeverMatches,
            rule: trimmed.to_owned(),
            reason,
        },
        None => Parsed::Rule(rule),
    })
}

/// Why `rule` can never match as a `behavior` rule (C001-REQ-0723), if it cannot.
fn never_matches(behavior: RuleBehavior, rule: &PermissionRule) -> Option<&'static str> {
    rule.specifier()?;
    let tool = rule.tool_name();
    if BARE_ONLY_TOOLS.contains(&tool) {
        Some("Write, Glob and Grep rules take no specifier")
    } else if behavior == RuleBehavior::Allow && tool != "*" && !SPECIFIER_TOOLS.contains(&tool) {
        Some("an allow rule cannot have a parameter specifier")
    } else if tool == "Bash" && rule.specifier().is_some_and(super::bash::names_redirection) {
        // C001-IF-011 §3 "Bash rules that name a redirection" (critic CR-83; defect D-019).
        Some("a Bash rule cannot name a redirection; use Edit(...) or Read(...) rules")
    } else {
        None
    }
}

/// Whether the `param:value` specifier of `rule` matches `input`: the top-level scalar parameter
/// `param` equals `value`, a string compared exactly, a number or boolean by its JSON text
/// (C001-REQ-0724). The specifier splits at its first `:`; a rule without a specifier or without
/// a `:` matches nothing here.
#[must_use]
pub fn param_matches(rule: &PermissionRule, input: &Value) -> bool {
    let Some((param, value)) = rule.specifier().and_then(|s| s.split_once(':')) else {
        return false;
    };
    match input.get(param) {
        Some(Value::String(text)) => text == value,
        // By JSON text: `Value == &str` would only match strings.
        #[allow(clippy::cmp_owned)]
        Some(scalar @ (Value::Number(_) | Value::Bool(_))) => scalar.to_string() == value,
        _ => false,
    }
}

/// Allow, ask and deny rules per layer (C001-REQ-0714).
#[derive(Debug, Clone, Default)]
pub struct RuleSet {
    layers: Vec<(Layer, LayerRules)>,
}

impl RuleSet {
    /// An empty rule set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses `text` as a `behavior` rule and adds it to `layer` unless the layer's list already
    /// holds an equal rule. An ignored rule emits its warning, naming the rule.
    ///
    /// Returns whether the rule is kept (added now or already present).
    ///
    /// # Errors
    ///
    /// A [`RuleParseError`] when the text does not follow the grammar; nothing is added.
    pub fn add_text(
        &mut self,
        layer: Layer,
        behavior: RuleBehavior,
        text: &str,
        diagnostics: &Diagnostics,
    ) -> Result<bool, RuleParseError> {
        match parse_rule(behavior, text)? {
            Parsed::Rule(rule) => {
                self.add(layer, behavior, rule);
                Ok(true)
            }
            Parsed::Ignored { code, rule, reason } => {
                diagnostics.emit(
                    DiagnosticLevel::Warning,
                    Some(code),
                    format!("permission rule {rule:?} is ignored: {reason}"),
                );
                Ok(false)
            }
        }
    }

    /// Adds a parsed rule to `layer` unless an equal rule is already in that list.
    pub fn add(&mut self, layer: Layer, behavior: RuleBehavior, rule: PermissionRule) {
        let list = self.layer_mut(layer).list_mut(behavior);
        if !list.contains(&rule) {
            list.push(rule);
        }
    }

    /// The rules of `layer`, `None` when nothing was ever added to it.
    #[must_use]
    pub fn layer(&self, layer: Layer) -> Option<&LayerRules> {
        self.layers
            .iter()
            .find(|(l, _)| *l == layer)
            .map(|(_, r)| r)
    }

    /// The rules of `layer`, created empty when missing.
    pub fn layer_mut(&mut self, layer: Layer) -> &mut LayerRules {
        let index = match self.layers.iter().position(|(l, _)| *l == layer) {
            Some(index) => index,
            None => {
                self.layers.push((layer, LayerRules::default()));
                self.layers.len() - 1
            }
        };
        &mut self.layers[index].1
    }

    /// Whether a bare deny rule names `tool` (or every tool with `*`): the tool is left out of
    /// the model's tool definitions (C001-REQ-0717). Allow rules never add a tool
    /// (C001-REQ-0718, C001-REQ-0315).
    #[must_use]
    pub fn removes_tool(&self, tool: &str) -> bool {
        self.rules(RuleBehavior::Deny).any(|(_, r)| {
            r.specifier().is_none() && (r.tool_name() == tool || r.tool_name() == "*")
        })
    }

    /// Every `behavior` rule of every layer, with its layer, layers in the order first used.
    pub fn rules(&self, behavior: RuleBehavior) -> impl Iterator<Item = (Layer, &PermissionRule)> {
        self.layers
            .iter()
            .flat_map(move |(layer, rules)| rules.list(behavior).iter().map(move |r| (*layer, r)))
    }
}
