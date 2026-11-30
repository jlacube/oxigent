//! Fallback models (C001-REQ-0213 to C001-REQ-0215; C001-T-025).
//!
//! The fallback list is checked at options validation: after alias resolution, no fallback may
//! equal the model or another fallback. A refusal, or overload that persisted through the last
//! retry, moves the session to the next untried fallback model, which then serves the resent
//! request and every later request of the session.

use std::fmt;

use oxigent_model::table::ModelTable;

/// ERR-CFG-005: a fallback model repeats the model or another fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateFallback {
    /// The repeated model, as resolved.
    pub model: String,
}

impl fmt::Display for DuplicateFallback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "fallback model {} repeats the model or another fallback",
            self.model
        )
    }
}

impl std::error::Error for DuplicateFallback {}

/// Resolves and checks a fallback list (C001-REQ-0213).
///
/// # Errors
///
/// [`DuplicateFallback`] naming the first fallback that equals the model or an earlier fallback.
///
/// # Examples
///
/// ```
/// use oxigent_core::session::fallback::validate;
/// use oxigent_model::table::ModelTable;
///
/// let table = ModelTable::release().unwrap();
/// assert!(validate(table, "claude-opus-5-5", &["sonnet".to_owned()]).is_ok());
/// assert!(validate(table, "claude-opus-5-5", &["opus".to_owned()]).is_err());
/// ```
pub fn validate(
    table: &ModelTable,
    model: &str,
    fallbacks: &[String],
) -> Result<Vec<String>, DuplicateFallback> {
    let model = table.resolve(model).to_owned();
    let mut resolved: Vec<String> = Vec::with_capacity(fallbacks.len());
    for fallback in fallbacks {
        let id = table.resolve(fallback).to_owned();
        if id == model || resolved.contains(&id) {
            return Err(DuplicateFallback { model: id });
        }
        resolved.push(id);
    }
    Ok(resolved)
}

/// The untried fallback models of a session, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fallbacks {
    remaining: std::collections::VecDeque<String>,
}

impl Fallbacks {
    /// The fallbacks of a session, already validated.
    #[must_use]
    pub fn new(models: Vec<String>) -> Self {
        Self {
            remaining: models.into(),
        }
    }

    /// The next untried model, which is then tried.
    pub fn next_untried(&mut self) -> Option<String> {
        self.remaining.pop_front()
    }

    /// Whether an untried fallback remains.
    #[must_use]
    pub fn has_untried(&self) -> bool {
        !self.remaining.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> &'static ModelTable {
        ModelTable::release().expect("table")
    }

    #[test]
    fn fallback_validation_after_alias_resolution() {
        let ok = validate(
            table(),
            "opus",
            &["sonnet".into(), "claude-haiku-5-5".into()],
        )
        .expect("valid");
        assert_eq!(ok, ["claude-sonnet-5-5", "claude-haiku-5-5"]);
        assert_eq!(
            validate(table(), "claude-opus-5-5", &["opus".into()]),
            Err(DuplicateFallback {
                model: "claude-opus-5-5".into()
            })
        );
        assert_eq!(
            validate(table(), "model-a", &["model-b".into(), "model-b".into()]),
            Err(DuplicateFallback {
                model: "model-b".into()
            })
        );
        assert_eq!(
            validate(
                table(),
                "sonnet",
                &["haiku".into(), "claude-haiku-5-5".into()]
            )
            .unwrap_err()
            .to_string(),
            "fallback model claude-haiku-5-5 repeats the model or another fallback"
        );
        assert!(validate(table(), "m", &[]).expect("empty").is_empty());
    }

    #[test]
    fn fallback_walk_in_order() {
        let mut walk = Fallbacks::new(vec!["b".into(), "c".into()]);
        assert!(walk.has_untried());
        assert_eq!(walk.next_untried().as_deref(), Some("b"));
        assert_eq!(walk.next_untried().as_deref(), Some("c"));
        assert_eq!(walk.next_untried(), None);
        assert!(!walk.has_untried());
    }
}
