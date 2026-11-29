//! The result message and its value enums (C001-IF-002 §5).

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::json::{FromJson, Reader, ToJson, Writer, open_string_enum, serde_via_json};
use crate::{MessageId, ModelUsage, ProtocolError, SessionId, Usage};

/// Ends every turn that is not cancelled (C001-REQ-0127, C001-REQ-0128).
///
/// JSON: `"type": "result"` with the fields of C001-IF-003. `None` fields and an empty `errors`
/// list are omitted; unknown fields are kept and written back unchanged (C001-REQ-0118).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{Message, ResultSubtype, TerminalReason};
/// use serde_json::json;
///
/// let message = Message::from_json(json!({
///     "type": "result",
///     "subtype": "success",
///     "uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
///     "session_id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
///     "is_error": false,
///     "terminal_reason": "completed",
///     "result": "Done",
///     "duration_ms": 1200,
///     "duration_api_ms": 900,
///     "num_turns": 2,
///     "usage": {"input_tokens": 10, "output_tokens": 5, "cache_read_input_tokens": 0,
///               "cache_creation_input_tokens": 0, "web_search_requests": 0},
///     "model_usage": {},
///     "total_cost_usd": 0.001,
///     "permission_denials": [],
///     "user_message_uuids": []
/// }))?;
/// let Message::Result(result) = &message else { panic!("not a result") };
/// assert_eq!(result.subtype, ResultSubtype::Success);
/// assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
/// assert_eq!(result.result.as_deref(), Some("Done"));
/// assert_eq!(Message::from_json(message.to_json())?, message);
/// # Ok::<(), oxigent_protocol::ProtocolError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResultMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// Result subtype.
    pub subtype: ResultSubtype,
    /// True when the turn failed.
    pub is_error: bool,
    /// Why the turn ended; `None` for an unknown stop reason or a failure after the first request.
    pub terminal_reason: Option<TerminalReason>,
    /// Stop reason of the last response.
    pub stop_reason: Option<StopReason>,
    /// Subtype success only.
    pub result: Option<String>,
    /// Error subtypes only; empty otherwise.
    pub errors: Vec<String>,
    /// HTTP status of the failed request, if any.
    pub api_error_status: Option<u16>,
    /// Wall-clock duration of the turn in milliseconds.
    pub duration_ms: u64,
    /// Time spent in model requests in milliseconds.
    pub duration_api_ms: u64,
    /// Number of model requests of the turn (reference field name kept).
    pub num_turns: u32,
    /// Token usage of the turn.
    pub usage: Usage,
    /// Usage and cost per model ID.
    pub model_usage: BTreeMap<String, ModelUsage>,
    /// Total cost of the turn in US dollars.
    pub total_cost_usd: f64,
    /// Tool calls denied during the turn.
    pub permission_denials: Vec<PermissionDenial>,
    /// IDs of the user messages of the turn.
    pub user_message_uuids: Vec<MessageId>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl ResultMessage {
    /// A result message whose subtype and `is_error` follow from `terminal_reason` by the pairing
    /// of C001-IF-002 §5 and C001-IF-003, so no invalid pair can be built:
    ///
    /// | `terminal_reason` | `subtype` | `is_error` |
    /// |---|---|---|
    /// | `Completed` | `Success` | false |
    /// | `ApiError` | `Success` | true |
    /// | `MaxTurns` | `ErrorMaxTurns` | true |
    /// | `BudgetExhausted` | `ErrorMaxBudgetUsd` | true |
    /// | `AbortedStreaming`, `AbortedTools`, `TurnSetupFailed`, `PromptTooLong`, `RapidRefillBreaker`, or `None` | `ErrorDuringExecution` | true |
    ///
    /// For the success subtype `text` becomes `result`; for an error subtype it becomes the one
    /// entry of `errors` (C001-IF-003 requires at least one; more can be pushed). The other
    /// fields start empty, zero or `None`, and are set through their public fields.
    ///
    /// # Errors
    ///
    /// A [`ProtocolError`] for [`TerminalReason::Other`]: this version pairs no subtype with a
    /// reason it does not know.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{MessageId, ResultMessage, ResultSubtype, SessionId, TerminalReason};
    ///
    /// let (uuid, session) = (MessageId::new_random(), SessionId::new_random());
    /// let done = ResultMessage::new(uuid, session, Some(TerminalReason::Completed), "Done")?;
    /// assert_eq!((done.subtype, done.is_error), (ResultSubtype::Success, false));
    /// assert_eq!(done.result.as_deref(), Some("Done"));
    ///
    /// let crashed = ResultMessage::new(uuid, session, None, "transcript write failed")?;
    /// assert_eq!(crashed.subtype, ResultSubtype::ErrorDuringExecution);
    /// assert_eq!(crashed.errors, ["transcript write failed"]);
    /// assert!(crashed.is_error && crashed.result.is_none());
    ///
    /// assert!(ResultMessage::new(uuid, session, Some(TerminalReason::Other("x".into())), "").is_err());
    /// # Ok::<(), oxigent_protocol::ProtocolError>(())
    /// ```
    pub fn new(
        uuid: MessageId,
        session_id: SessionId,
        terminal_reason: Option<TerminalReason>,
        text: impl Into<String>,
    ) -> Result<Self, ProtocolError> {
        let (subtype, is_error) = paired_subtype(terminal_reason.as_ref()).ok_or_else(|| {
            ProtocolError::new(format!(
                "result message: no subtype is paired with the terminal reason {:?}",
                terminal_reason
                    .as_ref()
                    .map_or("", TerminalReason::as_json_str)
            ))
        })?;
        let text = text.into();
        let (result, errors) = if subtype.is_error_subtype() {
            (None, vec![text])
        } else {
            (Some(text), Vec::new())
        };
        Ok(Self {
            uuid,
            session_id,
            subtype,
            is_error,
            terminal_reason,
            stop_reason: None,
            result,
            errors,
            api_error_status: None,
            duration_ms: 0,
            duration_api_ms: 0,
            num_turns: 0,
            usage: Usage::default(),
            model_usage: BTreeMap::new(),
            total_cost_usd: 0.0,
            permission_denials: Vec::new(),
            user_message_uuids: Vec::new(),
            extra: Map::new(),
        })
    }
}

/// Subtype and `is_error` paired with a terminal reason (C001-IF-002 §5); `None` for an unknown
/// reason.
fn paired_subtype(terminal_reason: Option<&TerminalReason>) -> Option<(ResultSubtype, bool)> {
    Some(match terminal_reason {
        Some(TerminalReason::Completed) => (ResultSubtype::Success, false),
        Some(TerminalReason::ApiError) => (ResultSubtype::Success, true),
        Some(TerminalReason::MaxTurns) => (ResultSubtype::ErrorMaxTurns, true),
        Some(TerminalReason::BudgetExhausted) => (ResultSubtype::ErrorMaxBudgetUsd, true),
        Some(
            TerminalReason::AbortedStreaming
            | TerminalReason::AbortedTools
            | TerminalReason::TurnSetupFailed
            | TerminalReason::PromptTooLong
            | TerminalReason::RapidRefillBreaker,
        )
        | None => (ResultSubtype::ErrorDuringExecution, true),
        Some(TerminalReason::Other(_)) => return None,
    })
}

/// Subtype of a result message.
///
/// JSON: `"success"`, `"error_max_turns"`, `"error_max_budget_usd"`, `"error_during_execution"`;
/// any other string reads as [`ResultSubtype::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::ResultSubtype;
///
/// assert_eq!(serde_json::to_value(ResultSubtype::ErrorMaxTurns)?, "error_max_turns");
/// assert!(!ResultSubtype::Success.is_error_subtype());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ResultSubtype {
    /// The turn completed, or ended with an API error (`success`).
    Success,
    /// The turn limit was reached (`error_max_turns`).
    ErrorMaxTurns,
    /// The budget was exhausted (`error_max_budget_usd`).
    ErrorMaxBudgetUsd,
    /// The turn failed during execution (`error_during_execution`).
    ErrorDuringExecution,
    /// A subtype this version does not know; holds its JSON string.
    Other(String),
}

impl ResultSubtype {
    /// True for the subtypes whose JSON string starts with `error_`, known or not.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::ResultSubtype;
    ///
    /// assert!(ResultSubtype::ErrorDuringExecution.is_error_subtype());
    /// assert!(ResultSubtype::ErrorMaxBudgetUsd.is_error_subtype());
    /// assert!(!ResultSubtype::Success.is_error_subtype());
    /// ```
    #[must_use]
    pub fn is_error_subtype(&self) -> bool {
        self.as_json_str().starts_with("error_")
    }
}

/// C001-REQ-0130: the nine values produced in CHG-001; others read as Other.
///
/// Subtype produced with each (C001-IF-003 enforces it): Completed → Success (is_error false);
/// ApiError → Success with is_error true (C001-REQ-0225, C001-REQ-1015); MaxTurns →
/// ErrorMaxTurns; BudgetExhausted → ErrorMaxBudgetUsd; AbortedStreaming, AbortedTools,
/// TurnSetupFailed, PromptTooLong, RapidRefillBreaker → ErrorDuringExecution with an errors
/// list (C001-REQ-0137, C001-REQ-0145, C001-REQ-1013, C001-REQ-1014). No terminal reason →
/// ErrorDuringExecution (C001-REQ-0110, C001-REQ-0145).
///
/// JSON: the snake-case name of the variant, e.g. `"budget_exhausted"`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::TerminalReason;
///
/// assert_eq!(serde_json::to_value(TerminalReason::AbortedTools)?, "aborted_tools");
/// let reason: TerminalReason = serde_json::from_value("hook_stopped".into())?;
/// assert_eq!(reason, TerminalReason::Other("hook_stopped".to_owned()));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TerminalReason {
    /// The model ended the turn (`completed`).
    Completed,
    /// The turn limit was reached (`max_turns`).
    MaxTurns,
    /// The budget was exhausted (`budget_exhausted`).
    BudgetExhausted,
    /// Interrupted while the model was streaming (`aborted_streaming`).
    AbortedStreaming,
    /// Interrupted while tools were running (`aborted_tools`).
    AbortedTools,
    /// A model request failed (`api_error`).
    ApiError,
    /// The turn could not be set up (`turn_setup_failed`).
    TurnSetupFailed,
    /// The prompt is too long for the model (`prompt_too_long`).
    PromptTooLong,
    /// The rapid-refill breaker tripped (`rapid_refill_breaker`).
    RapidRefillBreaker,
    /// A reason this version does not know; holds its JSON string.
    Other(String),
}

/// Messages API stop reason.
///
/// JSON: `"end_turn"`, `"tool_use"`, `"max_tokens"`, `"stop_sequence"`, `"pause_turn"`,
/// `"refusal"`, `"model_context_window_exceeded"`; any other string reads as
/// [`StopReason::Other`] (C001-REQ-0110).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::StopReason;
///
/// let reason: StopReason = serde_json::from_value("end_turn".into())?;
/// assert_eq!(reason, StopReason::EndTurn);
/// assert_eq!(serde_json::to_value(StopReason::Other("new".into()))?, "new");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StopReason {
    /// The model finished its turn (`end_turn`).
    EndTurn,
    /// The model called a tool (`tool_use`).
    ToolUse,
    /// The output token limit was reached (`max_tokens`).
    MaxTokens,
    /// A stop sequence was generated (`stop_sequence`).
    StopSequence,
    /// The server paused a long turn (`pause_turn`).
    PauseTurn,
    /// The model refused (`refusal`).
    Refusal,
    /// The context window is full (`model_context_window_exceeded`).
    ModelContextWindowExceeded,
    /// A stop reason this version does not know; holds its JSON string.
    Other(String),
}

/// F-07 error categories; mapping from HTTP status in errors.md §3.
///
/// JSON: the snake-case name of the variant, e.g. `"rate_limit"`; `"unknown"` is
/// [`AssistantErrorCategory::Unknown`]; any other string reads as [`AssistantErrorCategory::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::AssistantErrorCategory;
///
/// assert_eq!(serde_json::to_value(AssistantErrorCategory::RateLimit)?, "rate_limit");
/// let unknown: AssistantErrorCategory = serde_json::from_value("unknown".into())?;
/// assert_eq!(unknown, AssistantErrorCategory::Unknown);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AssistantErrorCategory {
    /// The credential was rejected (`authentication_failed`).
    AuthenticationFailed,
    /// The OAuth organisation is not allowed (`oauth_org_not_allowed`).
    OauthOrgNotAllowed,
    /// The account is on hold (`account_on_hold`).
    AccountOnHold,
    /// A billing problem (`billing_error`).
    BillingError,
    /// Rate limited (`rate_limit`).
    RateLimit,
    /// The API is overloaded (`overloaded`).
    Overloaded,
    /// The request was invalid (`invalid_request`).
    InvalidRequest,
    /// The model does not exist (`model_not_found`).
    ModelNotFound,
    /// A server error (`server_error`).
    ServerError,
    /// The output token limit was reached (`max_output_tokens`).
    MaxOutputTokens,
    /// A cloud-provider credential error (`cloud_credential_error`).
    CloudCredentialError,
    /// An error of no known category (`unknown`).
    Unknown,
    /// A category this version does not know; holds its JSON string.
    Other(String),
}

/// One denied tool call, listed in the result message.
///
/// JSON: `{"tool_name": …, "tool_use_id": …, "tool_input": …, "reason": …}`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::PermissionDenial;
/// use serde_json::json;
///
/// let denial = PermissionDenial::new("Bash", "toolu_01", json!({"command": "rm -rf /"}), "denied by rule");
/// let json = serde_json::to_value(&denial)?;
/// assert_eq!(json["tool_name"], "Bash");
/// assert_eq!(serde_json::from_value::<PermissionDenial>(json)?, denial);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PermissionDenial {
    /// Name of the denied tool.
    pub tool_name: String,
    /// ID of the denied call.
    pub tool_use_id: String,
    /// Input of the denied call.
    pub tool_input: Value,
    /// Why the call was denied.
    pub reason: String,
}

impl PermissionDenial {
    /// A denial of the call `tool_use_id` of `tool_name`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::PermissionDenial;
    ///
    /// let denial = PermissionDenial::new("Write", "toolu_02", serde_json::json!({}), "user said no");
    /// assert_eq!(denial.reason, "user said no");
    /// ```
    #[must_use]
    pub fn new(
        tool_name: impl Into<String>,
        tool_use_id: impl Into<String>,
        tool_input: Value,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            tool_name: tool_name.into(),
            tool_use_id: tool_use_id.into(),
            tool_input,
            reason: reason.into(),
        }
    }
}

open_string_enum!(ResultSubtype, "result subtype" {
    Success => "success",
    ErrorMaxTurns => "error_max_turns",
    ErrorMaxBudgetUsd => "error_max_budget_usd",
    ErrorDuringExecution => "error_during_execution",
});

open_string_enum!(TerminalReason, "terminal reason" {
    Completed => "completed",
    MaxTurns => "max_turns",
    BudgetExhausted => "budget_exhausted",
    AbortedStreaming => "aborted_streaming",
    AbortedTools => "aborted_tools",
    ApiError => "api_error",
    TurnSetupFailed => "turn_setup_failed",
    PromptTooLong => "prompt_too_long",
    RapidRefillBreaker => "rapid_refill_breaker",
});

open_string_enum!(StopReason, "stop reason" {
    EndTurn => "end_turn",
    ToolUse => "tool_use",
    MaxTokens => "max_tokens",
    StopSequence => "stop_sequence",
    PauseTurn => "pause_turn",
    Refusal => "refusal",
    ModelContextWindowExceeded => "model_context_window_exceeded",
});

open_string_enum!(AssistantErrorCategory, "assistant error category" {
    AuthenticationFailed => "authentication_failed",
    OauthOrgNotAllowed => "oauth_org_not_allowed",
    AccountOnHold => "account_on_hold",
    BillingError => "billing_error",
    RateLimit => "rate_limit",
    Overloaded => "overloaded",
    InvalidRequest => "invalid_request",
    ModelNotFound => "model_not_found",
    ServerError => "server_error",
    MaxOutputTokens => "max_output_tokens",
    CloudCredentialError => "cloud_credential_error",
    Unknown => "unknown",
});

impl ToJson for ResultMessage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .tag("type", "result")
            .put("subtype", &self.subtype)
            .put("uuid", &self.uuid)
            .put("session_id", &self.session_id)
            .put("is_error", &self.is_error)
            .opt("terminal_reason", &self.terminal_reason)
            .opt("stop_reason", &self.stop_reason)
            .opt("result", &self.result)
            .non_empty("errors", &self.errors)
            .opt("api_error_status", &self.api_error_status)
            .put("duration_ms", &self.duration_ms)
            .put("duration_api_ms", &self.duration_api_ms)
            .put("num_turns", &self.num_turns)
            .put("usage", &self.usage)
            .put("model_usage", &self.model_usage)
            .put("total_cost_usd", &self.total_cost_usd)
            .put("permission_denials", &self.permission_denials)
            .put("user_message_uuids", &self.user_message_uuids)
            .finish(&self.extra)
    }
}

impl FromJson for ResultMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "result message")?;
        r.tag("type", "result")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            subtype: r.req("subtype")?,
            is_error: r.req("is_error")?,
            terminal_reason: r.opt("terminal_reason")?,
            stop_reason: r.opt("stop_reason")?,
            result: r.opt("result")?,
            errors: r.or_default("errors")?,
            api_error_status: r.opt("api_error_status")?,
            duration_ms: r.or_default("duration_ms")?,
            duration_api_ms: r.or_default("duration_api_ms")?,
            num_turns: r.or_default("num_turns")?,
            usage: r.or_default("usage")?,
            model_usage: r.or_default("model_usage")?,
            total_cost_usd: r.or_default("total_cost_usd")?,
            permission_denials: r.or_default("permission_denials")?,
            user_message_uuids: r.or_default("user_message_uuids")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for PermissionDenial {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .put("tool_name", &self.tool_name)
            .put("tool_use_id", &self.tool_use_id)
            .put("tool_input", &self.tool_input)
            .put("reason", &self.reason)
            .finish(&Map::new())
    }
}

impl FromJson for PermissionDenial {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "permission denial")?;
        Ok(Self {
            tool_name: r.req("tool_name")?,
            tool_use_id: r.req("tool_use_id")?,
            tool_input: r.req("tool_input")?,
            reason: r.req("reason")?,
        })
    }
}

serde_via_json!(ResultMessage, PermissionDenial);

/// C001-TC-003: the subtype and terminal-reason table of C001-IF-002 §5 (protocol level of
/// C001-TS-01053, C001-TS-01054 and C001-TS-01055; the scripted sessions run in C001-TC-017).
#[cfg(test)]
mod tests {
    use super::*;

    const NINE: [&str; 9] = [
        "completed",
        "max_turns",
        "budget_exhausted",
        "aborted_streaming",
        "aborted_tools",
        "api_error",
        "turn_setup_failed",
        "prompt_too_long",
        "rapid_refill_breaker",
    ];

    fn built(reason: Option<TerminalReason>) -> Value {
        let message = ResultMessage::new(
            MessageId::new_random(),
            SessionId::new_random(),
            reason,
            "text",
        )
        .expect("a slice reason pairs with a subtype");
        message.to_json_value()
    }

    /// The JSON constraints C001-IF-003 puts on a result message's subtype, flag and texts.
    fn assert_schema_pairing(json: &Value) {
        let subtype = json["subtype"].as_str().expect("subtype");
        let is_error = json["is_error"].as_bool().expect("is_error");
        match json.get("terminal_reason").and_then(Value::as_str) {
            Some("completed") => assert_eq!((subtype, is_error), ("success", false)),
            Some("api_error") => assert_eq!((subtype, is_error), ("success", true)),
            Some("max_turns") => assert_eq!((subtype, is_error), ("error_max_turns", true)),
            Some("budget_exhausted") => {
                assert_eq!((subtype, is_error), ("error_max_budget_usd", true));
            }
            _ => assert_eq!((subtype, is_error), ("error_during_execution", true)),
        }
        if subtype == "success" {
            assert!(json["result"].is_string(), "{json}");
            assert!(json.get("errors").is_none(), "{json}");
        } else {
            assert!(json.get("result").is_none(), "{json}");
            assert!(
                !json["errors"].as_array().expect("errors").is_empty(),
                "{json}"
            );
        }
    }

    /// C001-TS-01053 (protocol level): each case's terminal reason yields its subtype.
    #[test]
    fn ts_01053_each_case_yields_its_subtype() {
        let cases = [
            // response 1 text with stop "end_turn"
            (Some(TerminalReason::Completed), "success"),
            // max-turns 1 and response 1 an "echo" call
            (Some(TerminalReason::MaxTurns), "error_max_turns"),
            // budget 0.01 USD and response 1 an "echo" call costing 0.012 USD
            (
                Some(TerminalReason::BudgetExhausted),
                "error_max_budget_usd",
            ),
            // response 1 with stop reason "future_reason": no terminal reason (C001-REQ-0110)
            (None, "error_during_execution"),
        ];
        for (reason, subtype) in cases {
            let json = built(reason.clone());
            assert_eq!(json["subtype"], subtype, "{reason:?}");
            assert_schema_pairing(&json);
        }
    }

    /// C001-TS-01054 (protocol level): each trigger's terminal reason is written as its JSON value
    /// with the subtype paired to it.
    #[test]
    fn ts_01054_each_trigger_yields_its_terminal_reason() {
        let triggers = [
            (TerminalReason::Completed, "completed"),
            (TerminalReason::MaxTurns, "max_turns"),
            (TerminalReason::BudgetExhausted, "budget_exhausted"),
            (TerminalReason::AbortedStreaming, "aborted_streaming"),
            (TerminalReason::AbortedTools, "aborted_tools"),
            (TerminalReason::ApiError, "api_error"),
            (TerminalReason::TurnSetupFailed, "turn_setup_failed"),
        ];
        for (reason, text) in triggers {
            let json = built(Some(reason.clone()));
            assert_eq!(json["terminal_reason"], text);
            assert_schema_pairing(&json);
            let read = ResultMessage::from_json_value(json).expect("reads");
            assert_eq!(read.terminal_reason, Some(reason));
        }
    }

    /// C001-TS-01055 (protocol level): the known terminal reasons are exactly the nine slice
    /// values, the constructor builds a result for each of them (and for none), and refuses any
    /// other reason. The suite-wide collection of terminal reasons runs with the acceptance suite.
    #[test]
    fn ts_01055_only_the_nine_slice_terminal_reasons_are_known() {
        for text in NINE {
            let reason = TerminalReason::from_json_str(text);
            assert!(!matches!(reason, TerminalReason::Other(_)), "{text}");
            assert_eq!(reason.as_json_str(), text);
            assert_schema_pairing(&built(Some(reason)));
        }
        assert_schema_pairing(&built(None));
        for text in [
            "tool_deferred",
            "hook_stopped",
            "model_error",
            "image_error",
        ] {
            let reason = TerminalReason::from_json_str(text);
            assert_eq!(reason, TerminalReason::Other(text.to_owned()));
            let error = ResultMessage::new(
                MessageId::new_random(),
                SessionId::new_random(),
                Some(reason),
                "text",
            )
            .unwrap_err();
            assert!(error.reason.contains(text), "{error}");
        }
    }

    #[test]
    fn constructed_results_round_trip() {
        for reason in NINE
            .iter()
            .map(|t| Some(TerminalReason::from_json_str(t)))
            .chain([None])
        {
            let mut message = ResultMessage::new(
                MessageId::new_random(),
                SessionId::new_random(),
                reason,
                "é",
            )
            .expect("builds");
            message.api_error_status = Some(400);
            message.permission_denials.push(PermissionDenial::new(
                "Bash",
                "toolu_01",
                Value::Null,
                "denied",
            ));
            let text = serde_json::to_string(&message).expect("writes");
            let read: ResultMessage = serde_json::from_str(&text).expect("reads");
            assert_eq!(read, message);
        }
    }
}
