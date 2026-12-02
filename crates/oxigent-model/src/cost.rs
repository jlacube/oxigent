//! Cost estimate (C001-REQ-0232, C001-REQ-0234; C001-T-016).
//!
//! A client-side estimate from the model table's prices, not the bill (RC-05): each token count
//! times its price per million tokens, plus web-search requests times the price per 1 000. Each
//! request is priced on its own through [`request_cost_usd`], at the price tier its prompt tokens
//! fall in (C001-IF-015 `price_tiers`, Q-modeltable-01; C001-T-128).

use oxigent_protocol::Usage;

use crate::table::{ModelTable, Prices};

/// The prompt tokens of a request: input + cache read + cache creation, no output tokens
/// (C001-REQ-0232).
#[must_use]
pub fn prompt_tokens(usage: &Usage) -> u64 {
    usage
        .input_tokens
        .saturating_add(usage.cache_read_input_tokens)
        .saturating_add(usage.cache_creation_input_tokens)
}

/// The estimated cost in USD of one request of `model` with `usage`: its input and output tokens
/// at the prices of the tier its prompt tokens fall in, its cache and web-search counts at the
/// base prices; `None` when the model has no price (C001-REQ-0234). Every request, secondary
/// ones included, is priced here.
///
/// # Examples
///
/// ```
/// use oxigent_model::cost::request_cost_usd;
/// use oxigent_model::table::ModelTable;
/// use oxigent_protocol::Usage;
///
/// let table = ModelTable::release()?;
/// let mut usage = Usage::default();
/// usage.input_tokens = 200_000;
/// // Haiku 5.5 above 100 000 prompt tokens: 0.50 USD per million input tokens.
/// let cost = request_cost_usd(table, "claude-haiku-5-5", &usage).expect("priced");
/// assert!((cost - 0.1).abs() < 1e-12);
/// assert_eq!(request_cost_usd(table, "my-gateway/model", &usage), None);
/// # Ok::<(), oxigent_model::table::TableError>(())
/// ```
#[must_use]
pub fn request_cost_usd(table: &ModelTable, model: &str, usage: &Usage) -> Option<f64> {
    table
        .prices_for_prompt(model, prompt_tokens(usage))
        .map(|prices| cost_usd(&prices, usage))
}

/// The estimated cost in USD of `usage` at `prices`.
///
/// # Examples
///
/// ```
/// use oxigent_model::cost::cost_usd;
/// use oxigent_model::table::ModelTable;
/// use oxigent_protocol::Usage;
///
/// let table = ModelTable::release()?;
/// let prices = table.prices("claude-opus-5-5").expect("priced");
/// let mut usage = Usage::default();
/// usage.input_tokens = 1_000_000;
/// assert_eq!(cost_usd(prices, &usage), prices.input);
/// # Ok::<(), oxigent_model::table::TableError>(())
/// ```
#[must_use]
pub fn cost_usd(prices: &Prices, usage: &Usage) -> f64 {
    let per_million = |tokens: u64, price: f64| tokens as f64 * price / 1_000_000.0;
    per_million(usage.input_tokens, prices.input)
        + per_million(usage.output_tokens, prices.output)
        + per_million(usage.cache_read_input_tokens, prices.cache_read)
        + per_million(usage.cache_creation_input_tokens, prices.cache_write_5m)
        + usage.web_search_requests as f64 * prices.web_search_per_1000 / 1_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn cost_counts_every_token_kind_and_web_searches() {
        let prices = Prices {
            input: 4.0,
            output: 20.0,
            cache_read: 0.2,
            cache_write_5m: 5.0,
            web_search_per_1000: 10.0,
        };
        assert_eq!(cost_usd(&prices, &usage(0, 0, 0, 0, 0)), 0.0);
        let total = cost_usd(&prices, &usage(1_000_000, 500_000, 2_000_000, 100_000, 3));
        // 4 + 10 + 0.4 + 0.5 + 0.03
        assert!((total - 14.93).abs() < 1e-9, "{total}");
    }

    #[test]
    fn a_request_is_priced_at_the_tier_its_prompt_tokens_fall_in() {
        let table = ModelTable::release().unwrap();
        let base = *table.prices("claude-haiku-5-5").unwrap();
        // (input, read, write) around the 100 000 threshold; output 2000.
        for (input, read, write, tier) in [
            (60_000, 20_000, 19_999, false),
            (60_000, 20_000, 20_000, false),
            (60_000, 20_000, 20_001, true),
            (1_000, 99_001, 0, true),
        ] {
            let u = usage(input, 2000, read, write, 0);
            assert_eq!(prompt_tokens(&u), input + read + write);
            let (i, o) = if tier {
                (0.5, 2.5)
            } else {
                (base.input, base.output)
            };
            let expected = (input as f64 * i
                + 2000.0 * o
                + read as f64 * base.cache_read
                + write as f64 * base.cache_write_5m)
                / 1_000_000.0;
            let cost = request_cost_usd(table, "claude-haiku-5-5", &u).unwrap();
            assert!(
                (cost - expected).abs() < 1e-9,
                "{input} {read} {write}: {cost}"
            );
        }
        assert_eq!(
            request_cost_usd(table, "gw/model", &usage(1, 1, 0, 0, 0)),
            None
        );
    }
}
