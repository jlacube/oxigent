//! Usage accounting (C001-REQ-0230 to C001-REQ-0234; C001-T-016).
//!
//! [`ResponseUsage`] reads one response's usage from its raw events: `message_start.message.usage`
//! and the cumulative `message_delta.usage` (C001-IF-014 §5). [`UsageAccumulator`] counts each
//! response once, keyed by its message ID (C001-REQ-0233), into the turn's sums
//! (C001-REQ-0230) and the session's cumulative counts and cost per model (C001-REQ-0231,
//! C001-REQ-0232). A model without a price costs 0 USD and is reported once (C001-REQ-0234).

use std::collections::{BTreeMap, HashSet};

use oxigent_protocol::{ModelUsage, Usage};
use serde_json::Value;

use crate::cost::request_cost_usd;
use crate::seam::RawEvent;
use crate::table::ModelTable;

/// The usage of one response as its events arrive.
///
/// # Examples
///
/// ```
/// use oxigent_model::seam::RawEvent;
/// use oxigent_model::usage::ResponseUsage;
/// use serde_json::json;
///
/// let mut response = ResponseUsage::default();
/// response.observe(&RawEvent::new("message_start", json!({"type": "message_start",
///     "message": {"id": "msg_1", "model": "claude-opus-5-5",
///                 "usage": {"input_tokens": 12, "output_tokens": 1}}})));
/// response.observe(&RawEvent::new("message_delta", json!({"type": "message_delta",
///     "usage": {"output_tokens": 40}})));
/// assert_eq!(response.id.as_deref(), Some("msg_1"));
/// assert_eq!(response.usage.input_tokens, 12);
/// assert_eq!(response.usage.output_tokens, 40);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResponseUsage {
    /// The response's message ID, from `message_start`.
    pub id: Option<String>,
    /// The model that answered, from `message_start`.
    pub model: Option<String>,
    /// The counts so far; `message_delta` values replace earlier ones (they are cumulative).
    pub usage: Usage,
}

fn apply(usage: &mut Usage, json: &Value) {
    let count = |key: &str| json.get(key).and_then(Value::as_u64);
    if let Some(n) = count("input_tokens") {
        usage.input_tokens = n;
    }
    if let Some(n) = count("output_tokens") {
        usage.output_tokens = n;
    }
    if let Some(n) = count("cache_read_input_tokens") {
        usage.cache_read_input_tokens = n;
    }
    if let Some(n) = count("cache_creation_input_tokens") {
        usage.cache_creation_input_tokens = n;
    }
    if let Some(n) = json
        .get("server_tool_use")
        .and_then(|s| s.get("web_search_requests"))
        .and_then(Value::as_u64)
    {
        usage.web_search_requests = n;
    }
}

impl ResponseUsage {
    /// Reads the usage fields of `message_start` and `message_delta`; other events are ignored.
    pub fn observe(&mut self, event: &RawEvent) {
        match event.event.as_str() {
            "message_start" => {
                let message = &event.data["message"];
                self.id = message["id"].as_str().map(str::to_owned);
                self.model = message["model"].as_str().map(str::to_owned);
                apply(&mut self.usage, &message["usage"]);
            }
            "message_delta" => apply(&mut self.usage, &event.data["usage"]),
            _ => {}
        }
    }
}

/// The result of recording one response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    /// False when a response with the same ID was already counted.
    pub counted: bool,
    /// The model, when it has no price and this is the first time it is met: the caller emits
    /// the `model.price_missing` warning naming it (ERR-DIAG-011).
    pub unpriced_model: Option<String>,
}

/// Turn and session usage of one session.
///
/// # Examples
///
/// ```
/// use oxigent_model::table::ModelTable;
/// use oxigent_model::usage::UsageAccumulator;
/// use oxigent_protocol::Usage;
///
/// let table = ModelTable::release()?;
/// let mut usage = Usage::default();
/// usage.output_tokens = 100;
/// let mut acc = UsageAccumulator::new();
/// assert!(acc.record(table, "msg_1", "claude-opus-5-5", &usage).counted);
/// assert!(!acc.record(table, "msg_1", "claude-opus-5-5", &usage).counted);
/// assert_eq!(acc.turn_usage().output_tokens, 100);
/// # Ok::<(), oxigent_model::table::TableError>(())
/// ```
#[derive(Debug, Clone, Default)]
pub struct UsageAccumulator {
    turn: Usage,
    models: BTreeMap<String, ModelUsage>,
    seen: HashSet<String>,
    unpriced: HashSet<String>,
}

fn add(into: &mut Usage, usage: &Usage) {
    into.input_tokens += usage.input_tokens;
    into.output_tokens += usage.output_tokens;
    into.cache_read_input_tokens += usage.cache_read_input_tokens;
    into.cache_creation_input_tokens += usage.cache_creation_input_tokens;
    into.web_search_requests += usage.web_search_requests;
}

impl UsageAccumulator {
    /// An empty accumulator.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An accumulator whose session counts continue from `models`, the cumulative usage a
    /// resumed session recorded (C001-REQ-0915).
    #[must_use]
    pub fn from_models(models: BTreeMap<String, ModelUsage>) -> Self {
        Self {
            models,
            ..Self::default()
        }
    }

    /// Starts a new turn: the turn sums go back to zero; the session counts stay.
    pub fn start_turn(&mut self) {
        self.turn = Usage::default();
    }

    /// Counts the usage of response `response_id` from `model` once (C001-REQ-0233).
    pub fn record(
        &mut self,
        table: &ModelTable,
        response_id: &str,
        model: &str,
        usage: &Usage,
    ) -> Recorded {
        if !self.seen.insert(response_id.to_owned()) {
            return Recorded {
                counted: false,
                unpriced_model: None,
            };
        }
        add(&mut self.turn, usage);
        let entry = self.models.entry(model.to_owned()).or_default();
        let mut counts = Usage::default();
        counts.input_tokens = entry.input_tokens;
        counts.output_tokens = entry.output_tokens;
        counts.cache_read_input_tokens = entry.cache_read_input_tokens;
        counts.cache_creation_input_tokens = entry.cache_creation_input_tokens;
        counts.web_search_requests = entry.web_search_requests;
        add(&mut counts, usage);
        entry.input_tokens = counts.input_tokens;
        entry.output_tokens = counts.output_tokens;
        entry.cache_read_input_tokens = counts.cache_read_input_tokens;
        entry.cache_creation_input_tokens = counts.cache_creation_input_tokens;
        entry.web_search_requests = counts.web_search_requests;
        let unpriced_model = match request_cost_usd(table, model, usage) {
            Some(cost) => {
                entry.cost_usd += cost;
                None
            }
            None => self
                .unpriced
                .insert(model.to_owned())
                .then(|| model.to_owned()),
        };
        Recorded {
            counted: true,
            unpriced_model,
        }
    }

    /// The turn's sums (C001-REQ-0230).
    #[must_use]
    pub fn turn_usage(&self) -> Usage {
        self.turn
    }

    /// The session's cumulative counts and cost per model (C001-REQ-0231).
    #[must_use]
    pub fn model_usage(&self) -> &BTreeMap<String, ModelUsage> {
        &self.models
    }

    /// The session's total estimated cost in USD (C001-REQ-0232).
    #[must_use]
    pub fn total_cost_usd(&self) -> f64 {
        self.models.values().map(|m| m.cost_usd).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn table() -> &'static ModelTable {
        ModelTable::release().expect("table")
    }

    fn usage(input: u64, output: u64, read: u64, write: u64, searches: u64) -> Usage {
        let mut u = Usage::default();
        u.input_tokens = input;
        u.output_tokens = output;
        u.cache_read_input_tokens = read;
        u.cache_creation_input_tokens = write;
        u.web_search_requests = searches;
        u
    }

    #[test]
    fn usage_counted_once_per_response_id() {
        let mut acc = UsageAccumulator::new();
        let u = usage(10, 20, 30, 40, 1);
        assert!(acc.record(table(), "msg_a", "claude-opus-5-5", &u).counted);
        // The same response carried by a second assistant message (one per content block).
        assert!(!acc.record(table(), "msg_a", "claude-opus-5-5", &u).counted);
        assert!(acc.record(table(), "msg_b", "claude-opus-5-5", &u).counted);
        assert_eq!(acc.turn_usage(), usage(20, 40, 60, 80, 2));
    }

    #[test]
    fn usage_per_model_accumulation_and_cost_with_web_searches() {
        let t = table();
        let mut acc = UsageAccumulator::new();
        acc.record(
            t,
            "m1",
            "claude-opus-5-5",
            &usage(1_000_000, 100_000, 0, 0, 2),
        );
        acc.record(
            t,
            "m2",
            "claude-haiku-5-5",
            &usage(200_000, 10_000, 0, 0, 0),
        );
        acc.record(t, "m3", "claude-opus-5-5", &usage(0, 0, 500_000, 0, 0));
        let models = acc.model_usage();
        let opus = &models["claude-opus-5-5"];
        assert_eq!(
            (
                opus.input_tokens,
                opus.output_tokens,
                opus.cache_read_input_tokens,
                opus.web_search_requests
            ),
            (1_000_000, 100_000, 500_000, 2)
        );
        let opus_prices = t.prices("claude-opus-5-5").expect("priced");
        let expected_opus = opus_prices.input
            + 0.1 * opus_prices.output
            + 0.5 * opus_prices.cache_read
            + 2.0 * opus_prices.web_search_per_1000 / 1000.0;
        assert!((opus.cost_usd - expected_opus).abs() < 1e-9);
        let haiku = &models["claude-haiku-5-5"];
        assert!(haiku.cost_usd > 0.0);
        assert!((acc.total_cost_usd() - (opus.cost_usd + haiku.cost_usd)).abs() < 1e-12);
    }

    #[test]
    fn usage_an_unpriced_model_costs_zero_and_is_reported_once() {
        let mut acc = UsageAccumulator::new();
        let first = acc.record(table(), "r1", "gateway/model-x", &usage(100, 100, 0, 0, 0));
        assert_eq!(first.unpriced_model.as_deref(), Some("gateway/model-x"));
        let second = acc.record(table(), "r2", "gateway/model-x", &usage(100, 100, 0, 0, 0));
        assert_eq!(second.unpriced_model, None);
        assert_eq!(acc.model_usage()["gateway/model-x"].cost_usd, 0.0);
        assert_eq!(acc.model_usage()["gateway/model-x"].output_tokens, 200);
        assert_eq!(acc.total_cost_usd(), 0.0);
    }

    #[test]
    fn usage_turn_sums_reset_session_counts_stay() {
        let mut acc = UsageAccumulator::new();
        acc.record(table(), "r1", "claude-opus-5-5", &usage(5, 5, 0, 0, 0));
        acc.start_turn();
        assert_eq!(acc.turn_usage(), Usage::default());
        acc.record(table(), "r2", "claude-opus-5-5", &usage(1, 1, 0, 0, 0));
        assert_eq!(acc.turn_usage(), usage(1, 1, 0, 0, 0));
        assert_eq!(acc.model_usage()["claude-opus-5-5"].input_tokens, 6);
    }

    #[test]
    fn usage_read_from_message_start_and_cumulative_message_delta() {
        let mut response = ResponseUsage::default();
        response.observe(&RawEvent::new(
            "message_start",
            json!({"type": "message_start", "message": {"id": "msg_9", "model": "claude-opus-5-5",
                "usage": {"input_tokens": 25, "output_tokens": 1, "cache_read_input_tokens": 7,
                          "cache_creation_input_tokens": 3}}}),
        ));
        response.observe(&RawEvent::new(
            "content_block_delta",
            json!({"type": "content_block_delta"}),
        ));
        response.observe(&RawEvent::new(
            "message_delta",
            json!({"type": "message_delta", "usage": {"output_tokens": 15,
                   "server_tool_use": {"web_search_requests": 2}}}),
        ));
        response.observe(&RawEvent::new(
            "message_delta",
            json!({"type": "message_delta", "usage": {"output_tokens": 30}}),
        ));
        assert_eq!(response.id.as_deref(), Some("msg_9"));
        assert_eq!(response.model.as_deref(), Some("claude-opus-5-5"));
        assert_eq!(response.usage, usage(25, 30, 7, 3, 2));
    }
}
