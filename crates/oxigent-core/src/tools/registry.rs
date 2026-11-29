//! Tool registry and the tool-name rule (C001-IF-012 §1 and §2, C001-REQ-0301, C001-REQ-0302;
//! C001-T-020).
//!
//! The registry holds the handler-independent part of each custom tool: name, description,
//! input schema (compiled once) and scheduling class. The facade keeps the handlers.

use serde_json::{Value, json};

use super::schema::{CompiledSchema, SchemaError, compile};

/// The built-in tool names, in the order of C001-REQ-0317.
pub const BUILTIN_NAMES: [&str; 8] = [
    "Read",
    "Write",
    "Edit",
    "Glob",
    "Grep",
    "Bash",
    "WebFetch",
    "WebSearch",
];

/// Whether `name` matches `^[a-zA-Z0-9_-]{1,64}$` (C001-REQ-0302).
///
/// # Examples
///
/// ```
/// use oxigent_core::tools::registry::is_valid_tool_name;
///
/// assert!(is_valid_tool_name("lookup_order-2"));
/// assert!(!is_valid_tool_name("look up"));
/// assert!(!is_valid_tool_name(""));
/// ```
#[must_use]
pub fn is_valid_tool_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Why a custom tool cannot be registered (ERR-CFG-006 to ERR-CFG-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// ERR-CFG-006.
    InvalidToolName(String),
    /// ERR-CFG-007.
    DuplicateToolName(String),
    /// ERR-CFG-008.
    ReservedToolName(String),
    /// ERR-CFG-009.
    InvalidInputSchema {
        /// The tool.
        tool: String,
        /// The schema problem.
        reason: String,
    },
}

/// One registered custom tool.
#[derive(Debug)]
pub struct ToolSpec {
    /// The name.
    pub name: String,
    /// The description sent to the model.
    pub description: String,
    /// The input schema as given.
    pub input_schema: Value,
    /// Whether it runs alongside other read-only calls (C001-REQ-0320).
    pub read_only: bool,
    /// The compiled schema.
    pub schema: CompiledSchema,
}

/// The custom tools of a session, in registration order.
///
/// # Examples
///
/// ```
/// use oxigent_core::tools::registry::Registry;
/// use serde_json::json;
///
/// let mut registry = Registry::new();
/// registry.add("echo", "Echo the input", json!({"type": "object"}), true)?;
/// assert_eq!(registry.definitions()[0]["name"], "echo");
/// # Ok::<(), oxigent_core::tools::registry::RegistryError>(())
/// ```
#[derive(Debug, Default)]
pub struct Registry {
    tools: Vec<ToolSpec>,
}

impl Registry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a custom tool: checks the name rule, uniqueness and built-in names, and
    /// compiles the schema once.
    ///
    /// # Errors
    ///
    /// [`RegistryError`] for the first rule that fails.
    pub fn add(
        &mut self,
        name: &str,
        description: &str,
        input_schema: Value,
        read_only: bool,
    ) -> Result<&ToolSpec, RegistryError> {
        if !is_valid_tool_name(name) {
            return Err(RegistryError::InvalidToolName(name.to_owned()));
        }
        if BUILTIN_NAMES.contains(&name) {
            return Err(RegistryError::ReservedToolName(name.to_owned()));
        }
        if self.tools.iter().any(|t| t.name == name) {
            return Err(RegistryError::DuplicateToolName(name.to_owned()));
        }
        let schema = compile(&input_schema).map_err(|SchemaError { reason }| {
            RegistryError::InvalidInputSchema {
                tool: name.to_owned(),
                reason,
            }
        })?;
        self.tools.push(ToolSpec {
            name: name.to_owned(),
            description: description.to_owned(),
            input_schema,
            read_only,
            schema,
        });
        Ok(&self.tools[self.tools.len() - 1])
    }

    /// The tool named `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&ToolSpec> {
        self.tools.iter().find(|t| t.name == name)
    }

    /// The registered tools in registration order.
    #[must_use]
    pub fn tools(&self) -> &[ToolSpec] {
        &self.tools
    }

    /// The request's tool definitions of the custom tools, `{name, description, input_schema}`
    /// in registration order (C001-IF-012 §1).
    #[must_use]
    pub fn definitions(&self) -> Vec<Value> {
        self.tools
            .iter()
            .map(|t| json!({"name": t.name, "description": t.description, "input_schema": t.input_schema}))
            .collect()
    }
}
