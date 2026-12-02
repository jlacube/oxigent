//! Request assembly (C001-IF-014 §3 and §4, C001-T-014).
//!
//! Builds the Messages API body of one request: the resolved model, `max_tokens` from the model
//! table, the tool definitions, the system prompt as one text block, the messages (the project
//! context as the first block of the first user message), thinking, effort and the cache markers.
//! The parts are emitted the same way every time, so two requests of a session share their prefix
//! up to the last marker (C001-REQ-0227).

use std::fmt;

use serde_json::{Map, Value, json};

use crate::seam::ModelRequest;
use crate::table::{Effort, ModelTable};

/// The smallest thinking budget (C001-REQ-0238).
pub const MIN_THINKING_BUDGET: u32 = 1024;

/// The thinking mode of a request (C001-REQ-0216).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thinking {
    /// `{"type": "adaptive"}`.
    Adaptive,
    /// `{"type": "enabled", "budget_tokens": N}`, N at least [`MIN_THINKING_BUDGET`].
    Enabled {
        /// The token budget.
        budget_tokens: u32,
    },
    /// `{"type": "disabled"}`.
    Disabled,
}

/// ERR-CFG-019: a thinking budget below 1024 tokens, checked by `build()` whatever the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidThinkingBudget {
    /// The rejected budget.
    pub budget_tokens: u32,
}

impl InvalidThinkingBudget {
    /// The stable error code.
    pub const CODE: &'static str = "ERR-CFG-019";
}

impl fmt::Display for InvalidThinkingBudget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "thinking budget must be at least {MIN_THINKING_BUDGET} tokens, got {}",
            self.budget_tokens
        )
    }
}

impl std::error::Error for InvalidThinkingBudget {}

/// Checks a thinking option (C001-REQ-0238).
///
/// # Errors
///
/// [`InvalidThinkingBudget`] for an enabled budget below [`MIN_THINKING_BUDGET`].
///
/// # Examples
///
/// ```
/// use oxigent_model::request::{check_thinking, Thinking};
///
/// assert!(check_thinking(Thinking::Enabled { budget_tokens: 1023 }).is_err());
/// assert!(check_thinking(Thinking::Enabled { budget_tokens: 1024 }).is_ok());
/// ```
pub fn check_thinking(thinking: Thinking) -> Result<(), InvalidThinkingBudget> {
    match thinking {
        Thinking::Enabled { budget_tokens } if budget_tokens < MIN_THINKING_BUDGET => {
            Err(InvalidThinkingBudget { budget_tokens })
        }
        _ => Ok(()),
    }
}

fn effort_text(effort: Effort) -> &'static str {
    match effort {
        Effort::Low => "low",
        Effort::Medium => "medium",
        Effort::High => "high",
        Effort::Xhigh => "xhigh",
        Effort::Max => "max",
    }
}

/// A parameter left out because the model table marks it unsupported (ERR-DIAG-010,
/// `model.unsupported_parameter`, C001-REQ-0219).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedParameter {
    /// `thinking` or `effort`, with the value, for example `thinking (adaptive)`.
    pub parameter: String,
    /// The model ID.
    pub model: String,
}

impl UnsupportedParameter {
    /// The diagnostic code.
    pub const CODE: &'static str = "model.unsupported_parameter";
}

impl fmt::Display for UnsupportedParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} is not supported by {}; left out",
            self.parameter, self.model
        )
    }
}

/// The inputs of one request.
#[derive(Debug, Clone, Default)]
pub struct RequestParts<'a> {
    /// The resolved model ID (C001-REQ-0211).
    pub model: &'a str,
    /// The system prompt snapshot (C001-REQ-1105).
    pub system: &'a str,
    /// The project context, sent as the first block of the first user message (C001-REQ-1108).
    pub project_context: Option<&'a str>,
    /// The tool definitions (C001-IF-012 §1), in a stable order.
    pub tools: &'a [Value],
    /// The conversation in Messages API form (`{"role", "content"}`).
    pub messages: &'a [Value],
    /// The thinking option; `None` means the default of C001-REQ-0217.
    pub thinking: Option<Thinking>,
    /// The effort option.
    pub effort: Option<Effort>,
}

/// An assembled request and the parameters it left out.
#[derive(Debug, Clone, PartialEq)]
pub struct Assembled {
    /// The request.
    pub request: ModelRequest,
    /// One entry per parameter left out (C001-REQ-0219).
    pub left_out: Vec<UnsupportedParameter>,
}

fn ephemeral() -> Value {
    json!({"type": "ephemeral"})
}

/// A message's content as a list of blocks (a string becomes one text block).
fn blocks(content: &Value) -> Vec<Value> {
    match content {
        Value::Array(items) => items.clone(),
        Value::String(text) => vec![json!({"type": "text", "text": text})],
        Value::Null => Vec::new(),
        other => vec![other.clone()],
    }
}

/// Assembles one request (C001-IF-014 §3 and §4).
///
/// Cache markers: marker 1 on the project-context block, or on the system block when there is
/// none; marker 2 on the last content block of the last message. Both are `{"type": "ephemeral"}`,
/// the 5-minute lifetime (C001-REQ-0228, C001-REQ-0229).
///
/// # Examples
///
/// ```
/// use oxigent_model::request::{assemble, RequestParts};
/// use oxigent_model::table::ModelTable;
/// use serde_json::json;
///
/// let table = ModelTable::release()?;
/// let messages = [json!({"role": "user", "content": "Hi"})];
/// let assembled = assemble(table, &RequestParts {
///     model: "claude-opus-5-5",
///     system: "You are helpful.",
///     messages: &messages,
///     ..RequestParts::default()
/// });
/// assert_eq!(assembled.request.body["thinking"], json!({"type": "adaptive"}));
/// assert_eq!(assembled.request.body["stream"], true);
/// # Ok::<(), oxigent_model::table::TableError>(())
/// ```
#[must_use]
pub fn assemble(table: &ModelTable, parts: &RequestParts<'_>) -> Assembled {
    let model = parts.model;
    let listed = table.model(model).is_some();
    let mut left_out = Vec::new();
    let mut body = Map::new();
    body.insert("model".to_owned(), json!(model));
    body.insert(
        "max_tokens".to_owned(),
        json!(table.max_output_tokens(model)),
    );
    body.insert("stream".to_owned(), json!(true));
    if !parts.tools.is_empty() {
        body.insert("tools".to_owned(), Value::Array(parts.tools.to_vec()));
    }

    let mut system_block = json!({"type": "text", "text": parts.system});
    let mut messages: Vec<Value> = parts.messages.to_vec();
    match parts.project_context {
        Some(context) => {
            let block = json!({
                "type": "text",
                "text": format!("<project-context>{context}</project-context>"),
                "cache_control": ephemeral(),
            });
            if let Some(first_user) = messages.iter_mut().find(|m| m["role"] == "user") {
                let mut content = blocks(&first_user["content"]);
                content.insert(0, block);
                first_user["content"] = Value::Array(content);
            }
        }
        None => {
            system_block["cache_control"] = ephemeral();
        }
    }
    if let Some(last) = messages.last_mut() {
        let mut content = blocks(&last["content"]);
        if let Some(block) = content.last_mut().and_then(Value::as_object_mut) {
            block.insert("cache_control".to_owned(), ephemeral());
        }
        last["content"] = Value::Array(content);
    }
    body.insert("system".to_owned(), Value::Array(vec![system_block]));
    body.insert("messages".to_owned(), Value::Array(messages));

    // The effort is decided first (C001-REQ-0219): a level the table does not offer is left out
    // and does not count against disabled thinking (C001-TS-02096).
    let mut effort_sent = None;
    let mut effort_left_out = None;
    if let Some(effort) = parts.effort {
        if table.supports_effort(model, effort) {
            effort_sent = Some(effort);
        } else {
            effort_left_out = Some(UnsupportedParameter {
                parameter: format!("effort ({})", effort_text(effort)),
                model: model.to_owned(),
            });
        }
    }
    let thinking = match parts.thinking {
        Some(t) => Some(t),
        None if table.offers_adaptive_thinking(model) => Some(Thinking::Adaptive),
        None => None,
    };
    if let Some(thinking) = thinking {
        let (value, supported, label) = match thinking {
            Thinking::Adaptive => (
                json!({"type": "adaptive"}),
                !listed || table.offers_adaptive_thinking(model),
                "thinking (adaptive)",
            ),
            Thinking::Enabled { budget_tokens } => (
                json!({"type": "enabled", "budget_tokens": budget_tokens}),
                table.supports_enabled_thinking(model),
                "thinking (enabled)",
            ),
            // The table's disabled-thinking rule with the effort the request carries
            // (C001-IF-015 `thinking.disabled`; Q-modeltable-01, defect D-002).
            Thinking::Disabled => (
                json!({"type": "disabled"}),
                table.sends_disabled_thinking(model, effort_sent),
                "thinking (disabled)",
            ),
        };
        if supported {
            body.insert("thinking".to_owned(), value);
        } else {
            left_out.push(UnsupportedParameter {
                parameter: label.to_owned(),
                model: model.to_owned(),
            });
        }
    }
    if let Some(effort) = effort_sent {
        body.insert(
            "output_config".to_owned(),
            json!({"effort": effort_text(effort)}),
        );
    }
    left_out.extend(effort_left_out);
    Assembled {
        request: ModelRequest::new(Value::Object(body)),
        left_out,
    }
}
