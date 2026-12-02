//! Compiled model table (C001-IF-015, C001-T-010).
//!
//! The release's table (`data/model-table.json`) is embedded with `include_str!` and parsed once.
//! Alias resolution (C001-REQ-0211) and the default model (C001-REQ-0212) come from this table
//! only. A model ID the table does not list passes through unchanged and gets the fallbacks of
//! `model-table.schema.json`: context window 200 000, 32 000 output tokens, thinking (disabled
//! included) and effort sent as configured, prior read required, no price.
//!
//! The optional fields `reviewed`, `price_tiers` and `thinking.disabled` come from
//! Q-modeltable-01 (defect D-002, C001-T-126); a table without them keeps its meaning.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use serde::Deserialize;

/// The table compiled into this release.
const RELEASE_TABLE: &str = include_str!("../data/model-table.json");

/// Context window of a model outside the table (C001-REQ-1002).
pub const FALLBACK_CONTEXT_WINDOW: u64 = 200_000;
/// Output limit of a model outside the table.
pub const FALLBACK_MAX_OUTPUT_TOKENS: u64 = 32_000;

/// An effort level (C001-REQ-0218).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    /// `low`.
    Low,
    /// `medium`.
    Medium,
    /// `high`.
    High,
    /// `xhigh`.
    Xhigh,
    /// `max`.
    Max,
}

/// Whether a model needs a Read before Write or Edit (C001-REQ-0418, C001-REQ-0419).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PriorRead {
    /// A Read is required before an overwrite or edit (C001-REQ-0418, C001-REQ-0429).
    Required,
    /// The relaxed rule (C001-REQ-0419, C001-REQ-0430).
    Relaxed,
}

/// Whether a model takes `thinking: {"type": "disabled"}` (C001-REQ-0219, C001-IF-015).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisabledThinking {
    /// Always sent; also the meaning of an absent field.
    #[default]
    Accepted,
    /// Never sent; the thinking parameter is left out with warning `model.unsupported_parameter`.
    Rejected,
    /// Sent unless the request carries the effort `xhigh` or `max`.
    UpToEffortHigh,
}

/// Thinking support of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThinkingSupport {
    /// The model offers adaptive thinking, the default when the developer sets none
    /// (C001-REQ-0217).
    pub adaptive: bool,
    /// The model accepts thinking enabled with a token budget.
    pub enabled: bool,
    /// Whether the model takes disabled thinking; [`DisabledThinking::Accepted`] when absent.
    #[serde(default)]
    pub disabled: DisabledThinking,
}

/// Prices of a model in USD.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prices {
    /// Per million input tokens.
    pub input: f64,
    /// Per million output tokens.
    pub output: f64,
    /// Per million cache-read input tokens.
    pub cache_read: f64,
    /// Per million 5-minute cache-write input tokens.
    pub cache_write_5m: f64,
    /// Per 1 000 server-side web searches.
    pub web_search_per_1000: f64,
}

/// A prompt-length price tier (C001-REQ-0232).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceTier {
    /// The tier applies to a request with more prompt tokens than this.
    pub above_prompt_tokens: u64,
    /// Per million input tokens.
    pub input: f64,
    /// Per million output tokens.
    pub output: f64,
}

/// One model of the table.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelInfo {
    /// Context window in tokens.
    pub context_window: u64,
    /// Output limit in tokens.
    pub max_output_tokens: u64,
    /// Thinking support.
    pub thinking: ThinkingSupport,
    /// Supported effort levels; empty when the model takes no effort parameter.
    pub effort: Vec<Effort>,
    /// Prior-read policy.
    pub prior_read: PriorRead,
    /// Prices; `None` counts cost as 0 USD with a warning (C001-REQ-0234).
    pub prices: Option<Prices>,
    /// Prompt-length tiers, thresholds ascending; empty: the base prices apply to every request.
    #[serde(default)]
    pub price_tiers: Vec<PriceTier>,
}

/// A table that does not parse or whose references do not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableError(String);

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid model table: {}", self.0)
    }
}

impl std::error::Error for TableError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    version: u32,
    #[serde(default)]
    reviewed: Option<String>,
    default_model: String,
    aliases: BTreeMap<String, String>,
    models: BTreeMap<String, ModelInfo>,
}

/// The model table (C001-IF-015).
///
/// # Examples
///
/// ```
/// use oxigent_model::table::ModelTable;
///
/// let table = ModelTable::release()?;
/// assert_eq!(table.resolve("my-gateway/model"), "my-gateway/model");
/// assert!(table.model(table.resolve("haiku")).is_some());
/// # Ok::<(), oxigent_model::table::TableError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ModelTable {
    reviewed: Option<String>,
    default_model: String,
    aliases: BTreeMap<String, String>,
    models: BTreeMap<String, ModelInfo>,
}

impl ModelTable {
    /// The table compiled into this release, parsed on first use.
    ///
    /// # Errors
    ///
    /// The compiled table does not parse; the crate's tests rule this out for a release.
    pub fn release() -> Result<&'static Self, TableError> {
        static TABLE: OnceLock<Result<ModelTable, TableError>> = OnceLock::new();
        TABLE
            .get_or_init(|| Self::parse(RELEASE_TABLE))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Parses a table in the format of C001-IF-015 and checks that the default model and every
    /// alias target are models of the table.
    ///
    /// # Errors
    ///
    /// Invalid JSON, an unknown field, another format version, or a dangling reference.
    pub fn parse(text: &str) -> Result<Self, TableError> {
        let raw: Raw = serde_json::from_str(text).map_err(|e| TableError(e.to_string()))?;
        if raw.version != 1 {
            return Err(TableError(format!(
                "format version {} is not 1",
                raw.version
            )));
        }
        if !raw.models.contains_key(&raw.default_model) {
            return Err(TableError(format!(
                "default model {:?} is not in models",
                raw.default_model
            )));
        }
        for required in ["opus", "sonnet", "haiku"] {
            if !raw.aliases.contains_key(required) {
                return Err(TableError(format!("alias {required:?} is missing")));
            }
        }
        if let Some((alias, target)) = raw
            .aliases
            .iter()
            .find(|(_, target)| !raw.models.contains_key(*target))
        {
            return Err(TableError(format!(
                "alias {alias:?} names {target:?}, which is not in models"
            )));
        }
        if let Some(date) = &raw.reviewed {
            let digits = |r: std::ops::Range<usize>| {
                date.get(r)
                    .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
            };
            let shaped = date.len() == 10
                && digits(0..4)
                && date.get(4..5) == Some("-")
                && digits(5..7)
                && date.get(7..8) == Some("-")
                && digits(8..10);
            if !shaped {
                return Err(TableError(format!(
                    "reviewed {date:?} is not a YYYY-MM-DD date"
                )));
            }
        }
        for (id, model) in &raw.models {
            if model.price_tiers.is_empty() {
                continue;
            }
            if model.prices.is_none() {
                return Err(TableError(format!(
                    "model {id:?} has price_tiers but no prices"
                )));
            }
            let mut previous = 0;
            for tier in &model.price_tiers {
                if tier.above_prompt_tokens <= previous {
                    return Err(TableError(format!(
                        "model {id:?}: price tier thresholds must be at least 1, unique and ascending"
                    )));
                }
                previous = tier.above_prompt_tokens;
            }
        }
        Ok(Self {
            reviewed: raw.reviewed,
            default_model: raw.default_model,
            aliases: raw.aliases,
            models: raw.models,
        })
    }

    /// The date the table's values were last checked (C001-DOD-035); data only.
    #[must_use]
    pub fn reviewed(&self) -> Option<&str> {
        self.reviewed.as_deref()
    }

    /// The default model (C001-REQ-0212).
    #[must_use]
    pub fn default_model(&self) -> &str {
        &self.default_model
    }

    /// The aliases and their model IDs.
    pub fn aliases(&self) -> impl Iterator<Item = (&str, &str)> {
        self.aliases.iter().map(|(a, m)| (a.as_str(), m.as_str()))
    }

    /// The model ID an alias names, or `name` unchanged when it is not an alias
    /// (C001-REQ-0211). Matching is exact.
    #[must_use]
    pub fn resolve<'a>(&'a self, name: &'a str) -> &'a str {
        self.aliases.get(name).map_or(name, String::as_str)
    }

    /// The model to send: the configured value resolved, or the default model when none is set.
    #[must_use]
    pub fn model_or_default<'a>(&'a self, configured: Option<&'a str>) -> &'a str {
        configured.map_or(self.default_model.as_str(), |name| self.resolve(name))
    }

    /// The table entry of a model ID.
    #[must_use]
    pub fn model(&self, id: &str) -> Option<&ModelInfo> {
        self.models.get(id)
    }

    /// Context window of a model ID.
    #[must_use]
    pub fn context_window(&self, id: &str) -> u64 {
        self.model(id)
            .map_or(FALLBACK_CONTEXT_WINDOW, |m| m.context_window)
    }

    /// Output limit of a model ID.
    #[must_use]
    pub fn max_output_tokens(&self, id: &str) -> u64 {
        self.model(id)
            .map_or(FALLBACK_MAX_OUTPUT_TOKENS, |m| m.max_output_tokens)
    }

    /// Whether adaptive thinking is requested by default (C001-REQ-0217); false outside the
    /// table.
    #[must_use]
    pub fn offers_adaptive_thinking(&self, id: &str) -> bool {
        self.model(id).is_some_and(|m| m.thinking.adaptive)
    }

    /// Whether thinking enabled with a budget may be sent; true outside the table (sent as
    /// configured, C001-REQ-0219).
    #[must_use]
    pub fn supports_enabled_thinking(&self, id: &str) -> bool {
        self.model(id).is_none_or(|m| m.thinking.enabled)
    }

    /// Whether an effort level may be sent; true outside the table (C001-REQ-0219).
    #[must_use]
    pub fn supports_effort(&self, id: &str, effort: Effort) -> bool {
        self.model(id).is_none_or(|m| m.effort.contains(&effort))
    }

    /// Prior-read policy; required outside the table (C001-REQ-0418).
    #[must_use]
    pub fn prior_read(&self, id: &str) -> PriorRead {
        self.model(id).map_or(PriorRead::Required, |m| m.prior_read)
    }

    /// Prices; `None` outside the table or when the table lists none (C001-REQ-0234).
    #[must_use]
    pub fn prices(&self, id: &str) -> Option<&Prices> {
        self.model(id).and_then(|m| m.prices.as_ref())
    }

    /// The prices of one request with `prompt_tokens` prompt tokens (`input_tokens` +
    /// `cache_read_input_tokens` + `cache_creation_input_tokens`, C001-REQ-0232): the input and
    /// output prices of the tier with the highest threshold below `prompt_tokens`, else the base
    /// prices; cache and web-search prices are always the base ones. `None` as for
    /// [`ModelTable::prices`].
    #[must_use]
    pub fn prices_for_prompt(&self, id: &str, prompt_tokens: u64) -> Option<Prices> {
        let model = self.model(id)?;
        let base = model.prices?;
        Some(
            model
                .price_tiers
                .iter()
                .rev()
                .find(|tier| prompt_tokens > tier.above_prompt_tokens)
                .map_or(base, |tier| Prices {
                    input: tier.input,
                    output: tier.output,
                    ..base
                }),
        )
    }

    /// The disabled-thinking rule of a model ID; accepted outside the table (C001-REQ-0219).
    #[must_use]
    pub fn disabled_thinking(&self, id: &str) -> DisabledThinking {
        self.model(id)
            .map_or(DisabledThinking::Accepted, |m| m.thinking.disabled)
    }

    /// Whether `thinking: {"type": "disabled"}` may be sent with the effort the request carries
    /// (C001-REQ-0219): never under [`DisabledThinking::Rejected`], not with `xhigh` or `max`
    /// under [`DisabledThinking::UpToEffortHigh`], always otherwise.
    #[must_use]
    pub fn sends_disabled_thinking(&self, id: &str, effort: Option<Effort>) -> bool {
        match self.disabled_thinking(id) {
            DisabledThinking::Accepted => true,
            DisabledThinking::Rejected => false,
            DisabledThinking::UpToEffortHigh => {
                !matches!(effort, Some(Effort::Xhigh | Effort::Max))
            }
        }
    }
}
