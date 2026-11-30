//! Context account (C001-REQ-1001, C001-REQ-1002, C001-REQ-1016 to C001-REQ-1018,
//! C001-IF-012 §3; C001-T-026).
//!
//! Tracks the context size of the latest model response (from its usage: input, cache-read,
//! cache-creation and output tokens) and the effective compaction threshold of the current
//! model: its context window from the model table minus 33 000 tokens (200 000 for a model the
//! table does not list), or a configured threshold capped at that default. Content added since
//! the latest response is counted with the local estimate `ceil(bytes / 4)`.

use std::fmt;

use oxigent_model::table::ModelTable;
use oxigent_protocol::Usage;

/// Tokens kept free below the context window (C001-REQ-1002).
pub const WINDOW_RESERVE: u64 = 33_000;
/// The smallest configurable threshold (C001-REQ-1017).
pub const MIN_THRESHOLD: u64 = 100_000;

/// ERR-CFG-015: a configured threshold below 100 000 tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactionThresholdTooLow {
    /// The rejected value.
    pub value: u64,
}

impl fmt::Display for CompactionThresholdTooLow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "compaction_threshold must be at least {MIN_THRESHOLD} tokens, got {}",
            self.value
        )
    }
}

impl std::error::Error for CompactionThresholdTooLow {}

/// Checks a configured threshold (C001-REQ-1017): the options reject a value below the minimum;
/// the settings validation skips one with a warning (C001-T-034).
///
/// # Errors
///
/// [`CompactionThresholdTooLow`] below 100 000 tokens.
pub fn check_threshold(value: u64) -> Result<u64, CompactionThresholdTooLow> {
    if value < MIN_THRESHOLD {
        Err(CompactionThresholdTooLow { value })
    } else {
        Ok(value)
    }
}

/// The local token estimate: `ceil(utf8_byte_len / 4)` (C001-REQ-0404).
///
/// # Examples
///
/// ```
/// use oxigent_core::context::account::estimate_tokens;
///
/// assert_eq!(estimate_tokens(""), 0);
/// assert_eq!(estimate_tokens("abcde"), 2);
/// assert_eq!(estimate_tokens("é"), 1);
/// ```
#[must_use]
pub fn estimate_tokens(text: &str) -> u64 {
    (text.len() as u64).div_ceil(4)
}

/// The context size a response's usage reports.
#[must_use]
pub fn context_size(usage: &Usage) -> u64 {
    usage.input_tokens
        + usage.cache_read_input_tokens
        + usage.cache_creation_input_tokens
        + usage.output_tokens
}

/// The default threshold of `model` (C001-REQ-1002).
#[must_use]
pub fn default_threshold(table: &ModelTable, model: &str) -> u64 {
    table.context_window(model).saturating_sub(WINDOW_RESERVE)
}

/// A session's context account.
///
/// # Examples
///
/// ```
/// use oxigent_core::context::account::ContextAccount;
/// use oxigent_model::table::ModelTable;
///
/// let table = ModelTable::release().unwrap();
/// let account = ContextAccount::new(table, "gateway/model", None);
/// assert_eq!(account.threshold(), 167_000);
/// ```
#[derive(Debug, Clone)]
pub struct ContextAccount {
    table: &'static ModelTable,
    model: String,
    configured: Option<u64>,
    last_size: u64,
    added: u64,
}

impl ContextAccount {
    /// An account for `model`, with an optional configured threshold already checked.
    #[must_use]
    pub fn new(table: &'static ModelTable, model: &str, configured: Option<u64>) -> Self {
        Self {
            table,
            model: model.to_owned(),
            configured,
            last_size: 0,
            added: 0,
        }
    }

    /// The model changed (a fallback switch): its window sets the default from now on.
    pub fn set_model(&mut self, model: &str) {
        self.model = model.to_owned();
    }

    /// The effective compaction threshold of the current model (C001-REQ-1016, C001-REQ-1018).
    #[must_use]
    pub fn threshold(&self) -> u64 {
        let default = default_threshold(self.table, &self.model);
        self.configured.map_or(default, |c| c.min(default))
    }

    /// Records the latest agent-loop response; what was added before it is now counted in it.
    pub fn record_response(&mut self, usage: &Usage) {
        self.last_size = context_size(usage);
        self.added = 0;
    }

    /// Counts content added since the latest response (tool results, messages).
    pub fn add_estimate(&mut self, text: &str) {
        self.added = self.added.saturating_add(estimate_tokens(text));
    }

    /// The context size of the latest response.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.last_size
    }

    /// Whether the latest response reached the threshold (C001-REQ-1001).
    #[must_use]
    pub fn threshold_reached(&self) -> bool {
        self.last_size >= self.threshold()
    }

    /// The remaining context for `allow_large` (C001-REQ-0407): threshold minus the latest size
    /// minus the estimate of content added since; never below 0.
    #[must_use]
    pub fn remaining(&self) -> u64 {
        self.threshold()
            .saturating_sub(self.last_size)
            .saturating_sub(self.added)
    }
}
