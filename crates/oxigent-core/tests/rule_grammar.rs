//! C001-TC-035, module level (C001-T-037): the rule grammar of C001-IF-011 §2, the parsed rule per
//! example row, the layered rule set of §1 with the ignore warnings of §2 and §3
//! (C001-REQ-0720, C001-REQ-0723), parameter rules (C001-REQ-0724) and the typed error for
//! option rules (C001-REQ-0725). Runs no acceptance scenario: C001-T-119 adds C001-TS-0722,
//! C001-TS-0728, C001-TS-0729 and C001-TS-0732 to C001-TS-0734 to this file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::{Arc, Mutex};

use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::permission::rules::{Layer, Parsed, RuleSet, param_matches, parse_rule};
use oxigent_protocol::{Diagnostic, DiagnosticLevel, PermissionRule, RuleBehavior};
use proptest::prelude::*;
use serde_json::json;

fn rule(text: &str) -> PermissionRule {
    text.parse()
        .unwrap_or_else(|e| panic!("{text:?} parses: {e}"))
}

fn capture() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    (Diagnostics::new(sink, DiagnosticLevel::Warning), seen)
}

// ---- §2 grammar -----------------------------------------------------------------------------

#[test]
fn rule_grammar_valid_rules_parse_to_their_parts() {
    let long = "a".repeat(64);
    let rows: [(&str, &str, Option<&str>); 14] = [
        ("Bash", "Bash", None),
        ("  Bash(git status)\t", "Bash", Some("git status")),
        ("Bash(npm run test:*)", "Bash", Some("npm run test:*")),
        ("Bash(make *)", "Bash", Some("make *")),
        ("Read(//home/u/.ssh/**)", "Read", Some("//home/u/.ssh/**")),
        ("Edit(~/notes/*.md)", "Edit", Some("~/notes/*.md")),
        (
            "WebFetch(domain:*.example.com)",
            "WebFetch",
            Some("domain:*.example.com"),
        ),
        ("deploy(env:prod)", "deploy", Some("env:prod")),
        ("*", "*", None),
        ("mcp__server__tool-2", "mcp__server__tool-2", None),
        ("Bash(echo (a))", "Bash", Some("echo (a)")),
        ("Bash( spaced )", "Bash", Some(" spaced ")),
        (
            "Bash(git log --format=(%h))",
            "Bash",
            Some("git log --format=(%h)"),
        ),
        (long.as_str(), long.as_str(), None),
    ];
    for (text, tool, specifier) in rows {
        let parsed = rule(text);
        assert_eq!(parsed.tool_name(), tool, "{text:?}");
        assert_eq!(parsed.specifier(), specifier, "{text:?}");
        assert_eq!(
            rule(&parsed.to_string()),
            parsed,
            "display round trip of {text:?}"
        );
    }
}

#[test]
fn rule_grammar_invalid_rules_fail_with_their_reason() {
    let long = format!("{}(x)", "a".repeat(65));
    let rows: [(&str, &str); 12] = [
        ("", "the tool name is empty"),
        ("   ", "the tool name is empty"),
        ("Bash()", "the specifier is empty"),
        ("Bash(make", "unbalanced \"(\""),
        ("(rm *)", "the tool name is empty"),
        ("Read(//a)(//b)", "text after the closing \")\""),
        ("Bash(a)b", "text after the closing \")\""),
        ("Bash(a))", "text after the closing \")\""),
        ("my tool", "the tool name must be"),
        ("Web*", "the tool name must be"),
        ("Bash)", "the tool name must be"),
        (long.as_str(), "more than 64 characters"),
    ];
    for (text, reason) in rows {
        let error = text
            .parse::<PermissionRule>()
            .expect_err(&format!("{text:?} is refused"));
        assert!(
            error.reason.contains(reason),
            "{text:?}: {:?} names {reason:?}",
            error.reason
        );
        assert_eq!(
            error.rule,
            text.trim(),
            "the error names the rule as written"
        );
        assert!(error.to_string().contains(&error.rule));
    }
}

#[test]
fn rule_grammar_tool_names_compare_exactly() {
    assert_ne!(rule("bash"), rule("Bash"));
    assert_ne!(rule("Bash(ls)"), rule("Bash(ls )"));
    assert_eq!(rule(" Bash(ls) "), rule("Bash(ls)"));
}

proptest! {
    #[test]
    fn rule_grammar_never_panics_and_valid_rules_round_trip(text in any::<String>()) {
        if let Ok(parsed) = text.parse::<PermissionRule>() {
            prop_assert_eq!(parsed.to_string().parse::<PermissionRule>().unwrap(), parsed);
        }
    }

    #[test]
    fn rule_grammar_specifier_text_is_kept_as_written(
        tool in "[A-Za-z_][A-Za-z0-9_-]{0,20}",
        specifier in "[^()]{1,40}",
    ) {
        let parsed = format!("{tool}({specifier})").parse::<PermissionRule>().unwrap();
        prop_assert_eq!(parsed.tool_name(), tool.as_str());
        prop_assert_eq!(parsed.specifier(), Some(specifier.as_str()));
    }
}

// ---- rule texts by behavior: the ignore warnings and the typed error -------------------------

#[test]
fn rule_grammar_allow_rules_with_a_star_in_the_tool_name_are_ignored() {
    // C001-REQ-0720 (C001-TS-0729 rows "*" and "Web*"): ignored, not a parse error.
    for text in ["*", "Web*", "*(x)", "mcp__*"] {
        match parse_rule(RuleBehavior::Allow, text).unwrap() {
            Parsed::Ignored { code, rule, .. } => {
                assert_eq!(code.as_str(), "permissions.allow_glob_ignored", "{text}");
                assert_eq!(rule, text);
            }
            Parsed::Rule(r) => panic!("{text}: kept as {r}"),
        }
    }
    // A deny or ask rule "*" matches every tool (C001-REQ-0719); "Web*" is no tool name there.
    for behavior in [RuleBehavior::Deny, RuleBehavior::Ask] {
        assert!(matches!(
            parse_rule(behavior, "*").unwrap(),
            Parsed::Rule(r) if r.tool_name() == "*"
        ));
        assert!(parse_rule(behavior, "Web*").is_err());
    }
}

#[test]
fn rule_grammar_rules_that_cannot_match_are_ignored() {
    // C001-REQ-0723 (C001-TS-0732 rows).
    let ignored = [
        (RuleBehavior::Allow, "Write(/src/**)"),
        (RuleBehavior::Deny, "Glob(/secrets/**)"),
        (RuleBehavior::Ask, "Grep(/src/**)"),
        (RuleBehavior::Allow, "deploy(env:prod)"),
        (RuleBehavior::Allow, "mcp__s__t(x:1)"),
    ];
    for (behavior, text) in ignored {
        match parse_rule(behavior, text).unwrap() {
            Parsed::Ignored { code, rule, .. } => {
                assert_eq!(code.as_str(), "permissions.rule_never_matches", "{text}");
                assert_eq!(rule, text);
            }
            Parsed::Rule(r) => panic!("{text}: kept as {r}"),
        }
    }
    let kept = [
        (RuleBehavior::Allow, "Write"),
        (RuleBehavior::Deny, "Glob"),
        (RuleBehavior::Deny, "deploy(env:prod)"),
        (RuleBehavior::Ask, "deploy(env:prod)"),
        (RuleBehavior::Allow, "Bash(make *)"),
        (RuleBehavior::Allow, "Read(//etc/**)"),
        (RuleBehavior::Allow, "Edit(src/**)"),
        (RuleBehavior::Allow, "WebFetch(domain:example.com)"),
        (RuleBehavior::Allow, "deploy"),
    ];
    for (behavior, text) in kept {
        assert!(
            matches!(parse_rule(behavior, text).unwrap(), Parsed::Rule(_)),
            "{text} is kept"
        );
    }
}

#[test]
fn rule_grammar_invalid_option_rules_are_typed_errors() {
    // C001-REQ-0725 (C001-TS-0734 rows): the caller turns the error into ERR-CFG-011.
    for (behavior, text) in [
        (RuleBehavior::Allow, "Bash(make"),
        (RuleBehavior::Deny, "(rm *)"),
        (RuleBehavior::Deny, "Read(//a)(//b)"),
    ] {
        let error = parse_rule(behavior, text).unwrap_err();
        assert_eq!(error.rule, text);
    }
}

// ---- §1 layered rule set --------------------------------------------------------------------

#[test]
fn rule_grammar_rules_keep_their_layer_and_merge_for_the_decision() {
    let (diagnostics, seen) = capture();
    let mut set = RuleSet::new();
    assert!(
        set.add_text(
            Layer::Options,
            RuleBehavior::Allow,
            "Bash(make release)",
            &diagnostics
        )
        .unwrap()
    );
    assert!(
        set.add_text(
            Layer::Programmatic,
            RuleBehavior::Allow,
            "Bash(make *)",
            &diagnostics
        )
        .unwrap()
    );
    assert!(
        set.add_text(
            Layer::UserSettings,
            RuleBehavior::Allow,
            "Bash",
            &diagnostics
        )
        .unwrap()
    );
    assert!(
        set.add_text(
            Layer::Options,
            RuleBehavior::Deny,
            "Bash(make *)",
            &diagnostics
        )
        .unwrap()
    );
    assert!(
        set.add_text(
            Layer::Programmatic,
            RuleBehavior::Ask,
            "Bash(make release)",
            &diagnostics
        )
        .unwrap()
    );
    assert!(
        set.add_text(Layer::Session, RuleBehavior::Deny, "*", &diagnostics)
            .unwrap()
    );
    // Ignored rules return false and warn once each, naming the rule.
    assert!(
        !set.add_text(
            Layer::Programmatic,
            RuleBehavior::Allow,
            "Web*",
            &diagnostics
        )
        .unwrap()
    );
    assert!(
        !set.add_text(
            Layer::Programmatic,
            RuleBehavior::Allow,
            "Write(/src/**)",
            &diagnostics
        )
        .unwrap()
    );
    // An invalid rule is an error and adds nothing.
    assert!(
        set.add_text(
            Layer::Options,
            RuleBehavior::Allow,
            "Bash(make",
            &diagnostics
        )
        .is_err()
    );

    let allow: Vec<(Layer, String)> = set
        .rules(RuleBehavior::Allow)
        .map(|(layer, r)| (layer, r.to_string()))
        .collect();
    assert_eq!(
        allow,
        [
            (Layer::Options, "Bash(make release)".to_owned()),
            (Layer::Programmatic, "Bash(make *)".to_owned()),
            (Layer::UserSettings, "Bash".to_owned()),
        ]
    );
    let deny: Vec<Layer> = set.rules(RuleBehavior::Deny).map(|(l, _)| l).collect();
    assert_eq!(deny, [Layer::Options, Layer::Session]);
    assert_eq!(
        set.layer(Layer::Programmatic).unwrap().ask,
        [rule("Bash(make release)")]
    );
    assert!(set.layer(Layer::LocalSettings).is_none());

    let warnings = seen.lock().unwrap();
    let codes: Vec<_> = warnings.iter().map(|d| d.code.clone().unwrap()).collect();
    assert_eq!(
        codes,
        [
            "permissions.allow_glob_ignored",
            "permissions.rule_never_matches"
        ]
    );
    assert!(
        warnings[0].message.contains("Web*"),
        "{}",
        warnings[0].message
    );
    assert!(
        warnings[1].message.contains("Write(/src/**)"),
        "{}",
        warnings[1].message
    );
    assert!(warnings.iter().all(|d| d.level == DiagnosticLevel::Warning));
}

#[test]
fn rule_grammar_a_layer_holds_each_rule_once_per_behavior() {
    let mut set = RuleSet::new();
    let quiet = Diagnostics::disabled();
    set.add_text(Layer::Session, RuleBehavior::Allow, "Bash(ls)", &quiet)
        .unwrap();
    set.add_text(Layer::Session, RuleBehavior::Allow, " Bash(ls) ", &quiet)
        .unwrap();
    set.add_text(Layer::Options, RuleBehavior::Allow, "Bash(ls)", &quiet)
        .unwrap();
    assert_eq!(set.layer(Layer::Session).unwrap().allow.len(), 1);
    assert_eq!(
        set.rules(RuleBehavior::Allow).count(),
        2,
        "equal rules of two layers stay apart"
    );
}

// ---- §3 parameter rules ---------------------------------------------------------------------

#[test]
fn rule_grammar_parameter_rules_match_top_level_scalars() {
    // C001-REQ-0724 (C001-TS-0733).
    let prod = rule("deploy(env:prod)");
    assert!(param_matches(&prod, &json!({"env": "prod"})));
    assert!(param_matches(&prod, &json!({"env": "prod", "force": true})));
    assert!(
        !param_matches(&prod, &json!({"env": "Prod"})),
        "strings compare exactly"
    );
    assert!(!param_matches(&prod, &json!({"env": "dev"})));
    assert!(!param_matches(&prod, &json!({})));
    assert!(
        !param_matches(&prod, &json!({"env": ["prod"]})),
        "not a scalar"
    );
    assert!(
        !param_matches(&prod, &json!({"nested": {"env": "prod"}})),
        "top level only"
    );
    assert!(param_matches(
        &rule("deploy(retries:3)"),
        &json!({"retries": 3})
    ));
    assert!(!param_matches(
        &rule("deploy(retries:3)"),
        &json!({"retries": 3.5})
    ));
    assert!(param_matches(
        &rule("deploy(force:true)"),
        &json!({"force": true})
    ));
    assert!(!param_matches(
        &rule("deploy(force:true)"),
        &json!({"force": "TRUE"})
    ));
    assert!(
        param_matches(
            &rule("deploy(url:http://x:1)"),
            &json!({"url": "http://x:1"})
        ),
        "split at the first colon"
    );
    assert!(!param_matches(
        &rule("deploy(noColon)"),
        &json!({"noColon": ""})
    ));
    assert!(
        !param_matches(&rule("deploy"), &json!({"env": "prod"})),
        "a bare rule has no parameter"
    );
}
