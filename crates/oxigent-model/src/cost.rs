//! Cost estimate (C001-REQ-0232, C001-REQ-0234; C001-T-016).
//!
//! A client-side estimate from the model table's prices, not the bill (RC-05): each token count
//! times its price per million tokens, plus web-search requests times the price per 1 000.

use oxigent_protocol::Usage;

use crate::table::Prices;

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
}
