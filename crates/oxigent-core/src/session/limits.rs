//! The max-turns limit and the budget of a session (C001-REQ-0132 to C001-REQ-0134; C001-T-029).
//!
//! Both are checked after each response that would continue the turn (tool calls to run or a
//! continuation to send): the turn ends instead, and its open calls get synthetic results. A
//! response that completes the turn completes it even on the last allowed request or over the
//! budget. A session whose cost has reached its budget refuses new turns without a request.

use oxigent_protocol::TerminalReason;

/// The limits of a session; `None` means no limit.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Limits {
    /// The most model requests per turn.
    pub max_turns: Option<u32>,
    /// The session budget in USD.
    pub max_budget_usd: Option<f64>,
}

/// Why a turn stops early, with its result text.
#[derive(Debug, Clone, PartialEq)]
pub struct Reached {
    /// `max_turns` or `budget_exhausted`.
    pub reason: TerminalReason,
    /// The text of the result's errors list.
    pub text: String,
}

impl Limits {
    /// Whether the session's cost has reached its budget (C001-REQ-0134).
    #[must_use]
    pub fn budget_spent(&self, total_cost_usd: f64) -> bool {
        self.max_budget_usd
            .is_some_and(|budget| total_cost_usd >= budget)
    }

    /// The limit a continuing turn has reached after `requests` model requests, the budget
    /// checked first (C001-REQ-0132, C001-REQ-0133).
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_core::session::limits::Limits;
    /// use oxigent_protocol::TerminalReason;
    ///
    /// let limits = Limits { max_turns: Some(2), max_budget_usd: Some(0.01) };
    /// assert!(limits.reached(1, 0.001).is_none());
    /// assert_eq!(limits.reached(2, 0.001).unwrap().reason, TerminalReason::MaxTurns);
    /// assert_eq!(limits.reached(1, 0.01).unwrap().reason, TerminalReason::BudgetExhausted);
    /// ```
    #[must_use]
    pub fn reached(&self, requests: u32, total_cost_usd: f64) -> Option<Reached> {
        if self.budget_spent(total_cost_usd) {
            return Some(self.budget_text(total_cost_usd));
        }
        match self.max_turns {
            Some(limit) if requests >= limit => Some(Reached {
                reason: TerminalReason::MaxTurns,
                text: format!("the turn reached the max-turns limit of {limit} model requests"),
            }),
            _ => None,
        }
    }

    /// The budget result of a session whose cost reached its budget.
    #[must_use]
    pub fn budget_text(&self, total_cost_usd: f64) -> Reached {
        Reached {
            reason: TerminalReason::BudgetExhausted,
            text: format!(
                "the session reached its budget of {} USD (estimated cost {total_cost_usd} USD)",
                self.max_budget_usd.unwrap_or_default()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_none_never_reached() {
        let limits = Limits::default();
        assert!(limits.reached(1000, 1e9).is_none());
        assert!(!limits.budget_spent(1e9));
    }

    #[test]
    fn limits_budget_at_or_over_is_spent() {
        let limits = Limits {
            max_turns: None,
            max_budget_usd: Some(0.01),
        };
        assert!(limits.budget_spent(0.01));
        assert!(limits.budget_spent(0.012));
        assert!(!limits.budget_spent(0.0099));
    }
}
