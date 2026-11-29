//! Token usage and per-model usage values (C001-IF-002 §5).

use serde_json::Value;

use crate::ProtocolError;
use crate::json::{FromJson, Reader, ToJson, Writer, serde_via_json};

/// Token counts of one response or of one turn.
///
/// JSON: an object with the five counts. An absent count reads as 0; unknown fields are ignored.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::Usage;
///
/// let mut usage = Usage::default();
/// usage.input_tokens = 12;
/// usage.output_tokens = 3;
/// let json = serde_json::to_value(usage)?;
/// assert_eq!(json["input_tokens"], 12);
/// assert_eq!(json["web_search_requests"], 0);
/// assert_eq!(serde_json::from_value::<Usage>(json)?, usage);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Usage {
    /// Input tokens not read from or written to the prompt cache.
    pub input_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
    /// Input tokens read from the prompt cache.
    pub cache_read_input_tokens: u64,
    /// Input tokens written to the prompt cache.
    pub cache_creation_input_tokens: u64,
    /// Server-side web search requests.
    pub web_search_requests: u64,
}

/// Token counts and cost of one model over a turn.
///
/// JSON: the five counts of [`Usage`] and `cost_usd`. An absent count or cost reads as 0; unknown
/// fields are ignored. A non-finite cost has no JSON form and is written as `null`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::ModelUsage;
///
/// let mut usage = ModelUsage::default();
/// usage.output_tokens = 40;
/// usage.cost_usd = 0.0125;
/// let json = serde_json::to_value(usage)?;
/// assert_eq!(json["cost_usd"], 0.0125);
/// assert_eq!(serde_json::from_value::<ModelUsage>(json)?, usage);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct ModelUsage {
    /// Input tokens not read from or written to the prompt cache.
    pub input_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
    /// Input tokens read from the prompt cache.
    pub cache_read_input_tokens: u64,
    /// Input tokens written to the prompt cache.
    pub cache_creation_input_tokens: u64,
    /// Server-side web search requests.
    pub web_search_requests: u64,
    /// Cost in US dollars.
    pub cost_usd: f64,
}

impl ToJson for Usage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .put("input_tokens", &self.input_tokens)
            .put("output_tokens", &self.output_tokens)
            .put("cache_read_input_tokens", &self.cache_read_input_tokens)
            .put(
                "cache_creation_input_tokens",
                &self.cache_creation_input_tokens,
            )
            .put("web_search_requests", &self.web_search_requests)
            .finish(&serde_json::Map::new())
    }
}

impl FromJson for Usage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "usage")?;
        Ok(Self {
            input_tokens: r.or_default("input_tokens")?,
            output_tokens: r.or_default("output_tokens")?,
            cache_read_input_tokens: r.or_default("cache_read_input_tokens")?,
            cache_creation_input_tokens: r.or_default("cache_creation_input_tokens")?,
            web_search_requests: r.or_default("web_search_requests")?,
        })
    }
}

impl ToJson for ModelUsage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .put("input_tokens", &self.input_tokens)
            .put("output_tokens", &self.output_tokens)
            .put("cache_read_input_tokens", &self.cache_read_input_tokens)
            .put(
                "cache_creation_input_tokens",
                &self.cache_creation_input_tokens,
            )
            .put("web_search_requests", &self.web_search_requests)
            .put("cost_usd", &self.cost_usd)
            .finish(&serde_json::Map::new())
    }
}

impl FromJson for ModelUsage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "model usage")?;
        Ok(Self {
            input_tokens: r.or_default("input_tokens")?,
            output_tokens: r.or_default("output_tokens")?,
            cache_read_input_tokens: r.or_default("cache_read_input_tokens")?,
            cache_creation_input_tokens: r.or_default("cache_creation_input_tokens")?,
            web_search_requests: r.or_default("web_search_requests")?,
            cost_usd: r.or_default("cost_usd")?,
        })
    }
}

serde_via_json!(Usage, ModelUsage);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn absent_counts_read_as_zero_and_unknown_fields_are_ignored() {
        let usage: Usage =
            serde_json::from_value(json!({"input_tokens": 5, "future": 1})).expect("reads");
        let expected = Usage {
            input_tokens: 5,
            ..Usage::default()
        };
        assert_eq!(usage, expected);
    }

    #[test]
    fn wrong_shape_is_an_error() {
        let error = serde_json::from_value::<Usage>(json!({"input_tokens": -1})).unwrap_err();
        assert!(error.to_string().contains("input_tokens"), "{error}");
        assert!(serde_json::from_value::<ModelUsage>(json!({"cost_usd": "1"})).is_err());
        assert!(serde_json::from_value::<ModelUsage>(json!([])).is_err());
    }
}
