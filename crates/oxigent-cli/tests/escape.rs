//! Unit and property tests of the escape function and the standard-error text wrapper
//! (C001-T-082, module-level part of C001-TC-084; C001-IF-004 "Escaping of untrusted text",
//! C001-REQ-1242).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../src/escape.rs"]
#[allow(dead_code)]
mod escape;

use escape::{StderrText, escape, is_escaped_char};
use proptest::prelude::*;

#[test]
fn escape_control_characters_in_rust_escape_unicode_form() {
    assert_eq!(escape("a\u{1b}[31mb"), "a\\u{1b}[31mb");
    assert_eq!(escape("\u{0}"), "\\u{0}");
    assert_eq!(escape("\t"), "\\u{9}");
    assert_eq!(escape("\r"), "\\u{d}");
    assert_eq!(escape("\u{7f}"), "\\u{7f}");
    assert_eq!(escape("\u{9f}"), "\\u{9f}");
    assert_eq!(escape("\u{85}"), "\\u{85}");
}

#[test]
fn escape_line_feeds_inside_a_value() {
    assert_eq!(escape("line 1\nline 2"), "line 1\\u{a}line 2");
}

#[test]
fn escape_bidirectional_formatting_characters() {
    for (c, text) in [
        ('\u{61c}', "\\u{61c}"),
        ('\u{200e}', "\\u{200e}"),
        ('\u{200f}', "\\u{200f}"),
        ('\u{202a}', "\\u{202a}"),
        ('\u{202e}', "\\u{202e}"),
        ('\u{2066}', "\\u{2066}"),
        ('\u{2069}', "\\u{2069}"),
    ] {
        assert_eq!(escape(&c.to_string()), text, "{c:?}");
    }
}

#[test]
fn neighbours_of_the_escaped_ranges_pass_unchanged() {
    let kept = "\u{20}~\u{a0}é漢→\u{61b}\u{61d}\u{200d}\u{2010}\u{2029}\u{202f}\u{2065}\u{206a}";
    assert_eq!(escape(kept), kept);
}

#[test]
fn the_classes_of_c001_if_004() {
    let escaped: Vec<u32> = (0u32..=0x2100)
        .filter_map(char::from_u32)
        .filter(|c| is_escaped_char(*c))
        .map(u32::from)
        .collect();
    let mut expected: Vec<u32> = (0..=0x1f).chain(0x7f..=0x9f).collect();
    expected.extend([0x61c, 0x200e, 0x200f]);
    expected.extend(0x202a..=0x202e);
    expected.extend(0x2066..=0x2069);
    assert_eq!(escaped, expected);
}

#[test]
fn stderr_text_joins_fixed_texts_and_escaped_values() {
    let mut text = StderrText::fixed("error: ");
    text.push_value("bad\u{1b}value");
    text.push_fixed("\n");
    assert_eq!(text.as_str(), "error: bad\\u{1b}value\n");
    let mut other = StderrText::value("\u{202e}x");
    other.push(StderrText::fixed("!"));
    assert_eq!(other.as_str(), "\\u{202e}x!");
}

proptest! {
    /// No escaped text holds a raw control or bidirectional character.
    #[test]
    fn no_output_holds_a_raw_escaped_character(s in "\\PC*|[\\x00-\\x1f\\x7f-\\u{9f}\\u{61c}\\u{200e}\\u{200f}\\u{202a}-\\u{202e}\\u{2066}-\\u{2069}a-z]{0,40}") {
        let out = escape(&s);
        prop_assert!(!out.chars().any(is_escaped_char), "{:?}", out);
    }

    /// Text without escaped characters passes unchanged; with them, removing the escapes gives
    /// the other characters back in order.
    #[test]
    fn other_characters_pass_unchanged(s in "\\PC{0,40}") {
        let kept: String = s.chars().filter(|c| !is_escaped_char(*c)).collect();
        if kept == s {
            prop_assert_eq!(escape(&s), s);
        }
    }
}
