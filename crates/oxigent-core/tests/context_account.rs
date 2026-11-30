//! Module-level part of C001-TC-024 (C001-T-026): the compaction threshold from the window of
//! the model table, the 200 000 default, the configured value capped, the minimum of 100 000, a
//! settings value checked, a switch of model, the remaining context and the token estimate.
//! The scenarios run in the C001-T-124 extension (`compaction.rs`, C001-M-05).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_core::context::account::{
    CompactionThresholdTooLow, ContextAccount, MIN_THRESHOLD, check_threshold, context_size,
    default_threshold, estimate_tokens,
};
use oxigent_model::table::ModelTable;
use oxigent_protocol::Usage;

fn table() -> &'static ModelTable {
    ModelTable::release().expect("table")
}

fn usage(input: u64, read: u64, write: u64, output: u64) -> Usage {
    let mut u = Usage::default();
    u.input_tokens = input;
    u.cache_read_input_tokens = read;
    u.cache_creation_input_tokens = write;
    u.output_tokens = output;
    u
}

#[test]
fn context_threshold_from_the_window_of_the_model_table() {
    let t = table();
    assert_eq!(default_threshold(t, "claude-opus-5-5"), 1_000_000 - 33_000);
    assert_eq!(default_threshold(t, "claude-haiku-4-5"), 200_000 - 33_000);
    assert_eq!(
        default_threshold(t, "not-in-table"),
        167_000,
        "200 000 window outside the table"
    );
    assert_eq!(
        ContextAccount::new(t, "claude-opus-5-5", None).threshold(),
        967_000
    );
}

#[test]
fn context_configured_threshold_is_used_and_capped_at_the_default() {
    let t = table();
    assert_eq!(
        ContextAccount::new(t, "claude-opus-5-5", Some(300_000)).threshold(),
        300_000
    );
    assert_eq!(
        ContextAccount::new(t, "claude-haiku-4-5", Some(300_000)).threshold(),
        167_000,
        "a configured value above the default uses the default"
    );
}

#[test]
fn context_minimum_threshold_and_settings_value() {
    assert_eq!(check_threshold(MIN_THRESHOLD), Ok(100_000));
    assert_eq!(
        check_threshold(99_999),
        Err(CompactionThresholdTooLow { value: 99_999 })
    );
    assert_eq!(
        CompactionThresholdTooLow { value: 5 }.to_string(),
        "compaction_threshold must be at least 100000 tokens, got 5"
    );
    // A settings value (`autoCompactWindow`, read by C001-T-034) goes through the same check.
    let from_settings: u64 = serde_json::from_str("250000").expect("number");
    assert_eq!(check_threshold(from_settings), Ok(250_000));
}

#[test]
fn context_threshold_follows_a_switch_of_model() {
    let mut account = ContextAccount::new(table(), "claude-opus-5-5", Some(500_000));
    assert_eq!(account.threshold(), 500_000);
    account.set_model("claude-haiku-4-5");
    assert_eq!(account.threshold(), 167_000);
}

#[test]
fn context_size_reached_and_remaining() {
    let mut account = ContextAccount::new(table(), "claude-haiku-4-5", None);
    assert_eq!(context_size(&usage(100, 20, 30, 50)), 200);
    account.record_response(&usage(150_000, 10_000, 0, 2_000));
    assert_eq!(account.size(), 162_000);
    assert!(!account.threshold_reached());
    assert_eq!(account.remaining(), 5_000);
    account.add_estimate(&"x".repeat(8_000));
    assert_eq!(account.remaining(), 3_000);
    account.add_estimate(&"y".repeat(100_000));
    assert_eq!(account.remaining(), 0, "never below 0");
    account.record_response(&usage(160_000, 7_000, 0, 0));
    assert!(account.threshold_reached());
    assert_eq!(account.remaining(), 0);
}

#[test]
fn context_token_estimate_is_four_bytes_per_token_rounded_up() {
    assert_eq!(estimate_tokens(""), 0);
    assert_eq!(estimate_tokens("abcd"), 1);
    assert_eq!(estimate_tokens("abcde"), 2);
    assert_eq!(estimate_tokens("日本"), 2, "6 bytes");
}
