//! Tool input schemas (C001-IF-012 §2, C001-REQ-0303, C001-REQ-0304, C001-REQ-0325,
//! C001-REQ-0326; C001-ADR-004; C001-T-020).
//!
//! A schema is read as JSON Schema 2020-12 (no `$schema`, or the 2020-12 URI) or draft-07 (its
//! URI); any other `$schema` is rejected. It must be an object with top-level `type: "object"`
//! and compile under its dialect. References resolve in memory only: the retriever refuses every
//! URI, so an external `$ref` fails without a file read or a connection. Patterns compile with
//! the linear-time `regex` engine, so look-around and backreferences fail. Format assertions are
//! not enforced.

use std::fmt;

use jsonschema::{Draft, PatternOptions, Retrieve, Uri, Validator};
use serde_json::Value;

/// `$schema` of JSON Schema 2020-12.
pub const DRAFT_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";
/// `$schema` of draft-07.
pub const DRAFT_07: &str = "http://json-schema.org/draft-07/schema#";

/// Why a schema was refused: the `reason` of ERR-CFG-009 (`InvalidInputSchema`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError {
    /// What is wrong, for example `"(?=a)b" is not a "regex"`.
    pub reason: String,
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

impl std::error::Error for SchemaError {}

/// Refuses every reference outside the schema document (C001-ADR-004 item 5).
struct InMemoryOnly;

impl Retrieve for InMemoryOnly {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(
            format!("external reference {uri} is not allowed; references resolve in memory only")
                .into(),
        )
    }
}

/// One failed check of a call input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// JSON pointer of the failing value (`""` for the root).
    pub instance_path: String,
    /// What is wrong.
    pub message: String,
}

/// A compiled tool input schema.
pub struct CompiledSchema {
    validator: Validator,
    draft: Draft,
}

impl fmt::Debug for CompiledSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompiledSchema")
            .field("draft", &self.draft)
            .finish_non_exhaustive()
    }
}

/// The dialect a schema declares (C001-REQ-0303).
///
/// # Errors
///
/// A `$schema` other than the 2020-12 and draft-07 URIs.
pub fn dialect(schema: &Value) -> Result<Draft, SchemaError> {
    match schema.get("$schema") {
        None => Ok(Draft::Draft202012),
        Some(Value::String(s)) if s == DRAFT_2020_12 => Ok(Draft::Draft202012),
        Some(Value::String(s)) if s == DRAFT_07 => Ok(Draft::Draft7),
        Some(other) => Err(SchemaError {
            reason: format!("$schema {other} is not supported; use {DRAFT_2020_12} or {DRAFT_07}"),
        }),
    }
}

/// Compiles a tool input schema once (C001-REQ-0303).
///
/// # Errors
///
/// [`SchemaError`] when the schema is not an object with top-level `type: "object"`, declares an
/// unsupported dialect, does not compile, has an external reference or a pattern the `regex`
/// engine refuses.
///
/// # Examples
///
/// ```
/// use oxigent_core::tools::schema::compile;
/// use serde_json::json;
///
/// let schema = compile(&json!({"type": "object", "properties": {"n": {"type": "integer"}}}))?;
/// assert!(schema.validate(&json!({"n": 1})).is_ok());
/// assert!(schema.validate(&json!({"n": "one"})).is_err());
/// assert!(compile(&json!({"type": "array"})).is_err());
/// # Ok::<(), oxigent_core::tools::schema::SchemaError>(())
/// ```
pub fn compile(schema: &Value) -> Result<CompiledSchema, SchemaError> {
    if !schema.is_object() {
        return Err(SchemaError {
            reason: "the schema is not a JSON object".to_owned(),
        });
    }
    if schema.get("type") != Some(&Value::String("object".to_owned())) {
        return Err(SchemaError {
            reason: "the top-level type must be \"object\"".to_owned(),
        });
    }
    let draft = dialect(schema)?;
    let validator = jsonschema::options()
        .with_draft(draft)
        .should_validate_formats(false)
        .with_retriever(InMemoryOnly)
        .with_pattern_options(PatternOptions::regex())
        .build(schema)
        .map_err(|e| SchemaError {
            reason: e.to_string(),
        })?;
    Ok(CompiledSchema { validator, draft })
}

impl CompiledSchema {
    /// The schema's dialect.
    #[must_use]
    pub fn draft(&self) -> Draft {
        self.draft
    }

    /// Validates a call input (C001-REQ-0304).
    ///
    /// # Errors
    ///
    /// Every violation with its instance path.
    pub fn validate(&self, input: &Value) -> Result<(), Vec<Violation>> {
        let violations: Vec<Violation> = self
            .validator
            .iter_errors(input)
            .map(|e| Violation {
                instance_path: e.instance_path().to_string(),
                message: e.to_string(),
            })
            .collect();
        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}

/// The ERR-TOOL-002 error-result text: `Invalid input for <tool>: <validation error>`, each
/// violation prefixed with its instance path.
///
/// # Examples
///
/// ```
/// use oxigent_core::tools::schema::{invalid_input_text, Violation};
///
/// let text = invalid_input_text("Read", &[Violation {
///     instance_path: "/limit".to_owned(),
///     message: "\"x\" is not of type \"integer\"".to_owned(),
/// }]);
/// assert_eq!(text, "Invalid input for Read: /limit: \"x\" is not of type \"integer\"");
/// ```
#[must_use]
pub fn invalid_input_text(tool: &str, violations: &[Violation]) -> String {
    let details: Vec<String> = violations
        .iter()
        .map(|v| {
            if v.instance_path.is_empty() {
                v.message.clone()
            } else {
                format!("{}: {}", v.instance_path, v.message)
            }
        })
        .collect();
    format!("Invalid input for {tool}: {}", details.join("; "))
}
