//! Schema registry helper (C001-T-008, C001-ADR-004).
//!
//! Loads the published schema copies of `schemas/v1/`, registers each one in memory under its
//! `$id`, and validates `serde_json::Value` documents against a whole schema or one of its
//! `$defs` entries. References resolve only from memory: the retriever refuses every URI, so a
//! schema with an external `$ref` fails to compile without a network or file access
//! (C001-ADR-004 item 5).
//!
//! The module depends only on `std`, `serde_json` and `jsonschema`, so a crate below
//! `oxigent-it` in the dependency graph (such as `oxigent-protocol`) can include it in its tests
//! with `#[path = "../../oxigent-it/src/schema.rs"] mod schema;` instead of a dev-dependency
//! cycle.

#![allow(dead_code)]

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use jsonschema::{Draft, PatternOptions, Registry, Retrieve, Uri, Validator};
use serde_json::{Value, json};

/// `$schema` of the 2020-12 dialect.
const DRAFT_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";
/// `$schema` of draft-07, with and without the trailing `#`.
const DRAFT_7: [&str; 2] = [
    "http://json-schema.org/draft-07/schema#",
    "http://json-schema.org/draft-07/schema",
];

/// A schema problem: a file that cannot be read or registered, an unknown reference, or a schema
/// that does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError(pub String);

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SchemaError {}

/// One validation failure: the JSON pointer of the failing instance and the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// JSON pointer into the validated document (`""` for the root).
    pub instance_path: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = if self.instance_path.is_empty() {
            "/"
        } else {
            &self.instance_path
        };
        write!(f, "{path}: {}", self.message)
    }
}

/// A retriever that knows nothing and refuses every URI; it counts its calls.
#[derive(Debug, Clone, Default)]
pub struct RefusingRetriever {
    calls: Arc<AtomicUsize>,
}

impl RefusingRetriever {
    /// How often a reference outside the registry was asked for.
    #[must_use]
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Retrieve for RefusingRetriever {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Err(format!("refused: {uri} is not registered in memory").into())
    }
}

/// The schemas of one directory, registered in memory under their `$id`.
pub struct Schemas {
    registry: Registry<'static>,
    /// File name → (`$id`, draft).
    documents: Vec<(String, String, Draft)>,
    retriever: RefusingRetriever,
}

impl fmt::Debug for Schemas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Schemas")
            .field("documents", &self.documents)
            .finish_non_exhaustive()
    }
}

/// The repository's `schemas/v1/` directory.
#[must_use]
pub fn published_dir() -> PathBuf {
    // Every crate sits at `crates/<name>/`, also the one that includes this file by path.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/v1")
}

/// The draft named by a schema's `$schema`.
///
/// # Errors
///
/// A missing or unsupported `$schema`.
pub fn draft_of(schema: &Value) -> Result<Draft, SchemaError> {
    match schema.get("$schema").and_then(Value::as_str) {
        Some(DRAFT_2020_12) => Ok(Draft::Draft202012),
        Some(s) if DRAFT_7.contains(&s) => Ok(Draft::Draft7),
        Some(other) => Err(SchemaError(format!("unsupported $schema {other:?}"))),
        None => Err(SchemaError("the schema has no $schema".to_owned())),
    }
}

impl Schemas {
    /// The published schemas of `schemas/v1/`.
    ///
    /// # Errors
    ///
    /// See [`Schemas::load_from`].
    pub fn published() -> Result<Self, SchemaError> {
        Self::load_from(&published_dir())
    }

    /// Every `*.json` file of `dir`, registered under its `$id`.
    ///
    /// # Errors
    ///
    /// A file that cannot be read or parsed, has no `$id` or `$schema`, or cannot be registered.
    pub fn load_from(dir: &Path) -> Result<Self, SchemaError> {
        let entries = std::fs::read_dir(dir)
            .map_err(|e| SchemaError(format!("cannot read {}: {e}", dir.display())))?;
        let mut files: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        let retriever = RefusingRetriever::default();
        let mut builder = Registry::new().retriever(retriever.clone());
        let mut documents = Vec::new();
        for path in files {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let text = std::fs::read_to_string(&path)
                .map_err(|e| SchemaError(format!("cannot read {}: {e}", path.display())))?;
            let schema: Value = serde_json::from_str(&text)
                .map_err(|e| SchemaError(format!("{name}: not JSON: {e}")))?;
            let id = schema
                .get("$id")
                .and_then(Value::as_str)
                .ok_or_else(|| SchemaError(format!("{name}: no $id")))?
                .to_owned();
            let draft = draft_of(&schema).map_err(|e| SchemaError(format!("{name}: {e}")))?;
            builder = builder
                .add(&id, draft.create_resource(schema))
                .map_err(|e| SchemaError(format!("{name}: cannot register {id}: {e}")))?;
            documents.push((name, id, draft));
        }
        let registry = builder
            .prepare()
            .map_err(|e| SchemaError(format!("cannot prepare the registry: {e}")))?;
        Ok(Self {
            registry,
            documents,
            retriever,
        })
    }

    /// The file names registered, sorted.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.documents.iter().map(|(n, _, _)| n.as_str()).collect()
    }

    /// The retriever used for references outside the registry.
    #[must_use]
    pub fn retriever(&self) -> &RefusingRetriever {
        &self.retriever
    }

    /// Compiles `schema` against the registry; references resolve only from memory.
    ///
    /// # Errors
    ///
    /// An unsupported `$schema`, an invalid schema, or a reference outside the registry.
    pub fn compile(&self, schema: &Value) -> Result<Validator, SchemaError> {
        let draft = draft_of(schema)?;
        jsonschema::options()
            .with_draft(draft)
            .should_validate_formats(false)
            .with_retriever(self.retriever.clone())
            .with_pattern_options(PatternOptions::regex())
            .with_registry(&self.registry)
            .build(schema)
            .map_err(|e| SchemaError(format!("schema does not compile: {e}")))
    }

    /// A validator for `reference`: a file name (`message.schema.json`) or a file name with a
    /// fragment (`message.schema.json#/$defs/PermissionUpdate`).
    ///
    /// # Errors
    ///
    /// An unknown file name, or a reference that does not resolve.
    pub fn validator(&self, reference: &str) -> Result<Validator, SchemaError> {
        let (file, fragment) = reference.split_once('#').unwrap_or((reference, ""));
        let (_, id, draft) = self
            .documents
            .iter()
            .find(|(n, _, _)| n == file)
            .ok_or_else(|| SchemaError(format!("no schema file {file:?}")))?;
        let target = if fragment.is_empty() {
            id.clone()
        } else {
            format!("{id}#{fragment}")
        };
        let dialect = match draft {
            Draft::Draft7 => DRAFT_7[0],
            _ => DRAFT_2020_12,
        };
        self.compile(&json!({"$schema": dialect, "$ref": target}))
    }

    /// Validates `value` against `reference` (see [`Schemas::validator`]).
    ///
    /// # Errors
    ///
    /// Every violation with its instance path; a [`SchemaError`] becomes one violation at the
    /// root.
    pub fn validate(&self, reference: &str, value: &Value) -> Result<(), Vec<Violation>> {
        let validator = self.validator(reference).map_err(|e| {
            vec![Violation {
                instance_path: String::new(),
                message: e.0,
            }]
        })?;
        let violations: Vec<Violation> = validator
            .iter_errors(value)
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

    /// Asserts that `value` is valid against `reference`, listing every violation otherwise.
    ///
    /// # Panics
    ///
    /// When `value` is invalid or `reference` does not resolve.
    #[track_caller]
    pub fn assert_valid(&self, reference: &str, value: &Value) {
        if let Err(violations) = self.validate(reference, value) {
            let list: Vec<String> = violations.iter().map(ToString::to_string).collect();
            panic!(
                "{value} is not valid against {reference}:\n  {}",
                list.join("\n  ")
            );
        }
    }

    /// Asserts that `value` is invalid against `reference`.
    ///
    /// # Panics
    ///
    /// When `value` is valid or `reference` does not resolve.
    #[track_caller]
    pub fn assert_invalid(&self, reference: &str, value: &Value) {
        let validator = self
            .validator(reference)
            .unwrap_or_else(|e| panic!("{reference}: {e}"));
        assert!(
            !validator.is_valid(value),
            "{value} is unexpectedly valid against {reference}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schemas() -> Schemas {
        Schemas::published().expect("schemas/v1 loads")
    }

    #[test]
    fn schema_every_published_file_is_registered_and_compiles() {
        let schemas = schemas();
        let names = schemas.names();
        for expected in [
            "builtin-tool-inputs.schema.json",
            "cli-json-result.schema.json",
            "cli-jsonl-record.schema.json",
            "message.schema.json",
            "model-table.schema.json",
            "settings.schema.json",
            "transcript-record.schema.json",
            "trust-record.schema.json",
        ] {
            assert!(
                names.contains(&expected),
                "{expected} missing from {names:?}"
            );
        }
        for name in names {
            schemas
                .validator(name)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        assert_eq!(
            schemas.retriever().calls(),
            0,
            "no reference left the registry"
        );
    }

    #[test]
    fn schema_cross_file_references_resolve_from_memory() {
        let schemas = schemas();
        schemas
            .validator("cli-json-result.schema.json")
            .expect("refers to message.schema.json#/$defs/ResultMessage");
        schemas
            .validator("message.schema.json#/$defs/PermissionUpdate")
            .expect("a $defs entry");
        assert_eq!(schemas.retriever().calls(), 0);
    }

    #[test]
    fn schema_with_an_external_ref_fails_without_network_or_file_access() {
        let schemas = schemas();
        for target in [
            "https://example.com/other.schema.json",
            "http://127.0.0.1:9/x.json",
            "file:///etc/passwd",
            "ftp://example.com/x.json",
        ] {
            let before = schemas.retriever().calls();
            let schema = json!({"$schema": DRAFT_2020_12, "$ref": target});
            let error = schemas.compile(&schema).expect_err(target);
            assert!(error.0.contains("refused"), "{target}: {error}");
            assert_eq!(schemas.retriever().calls(), before + 1, "{target}");
        }
    }

    #[test]
    fn schema_violations_name_the_instance_path() {
        let schemas = schemas();
        let bad = json!({
            "type": "add_rules",
            "behavior": "allow",
            "rules": [{"tool_name": "Read", "specifier": ""}],
            "destination": "session"
        });
        let violations = schemas
            // Not the `oneOf` of `PermissionUpdate`, which reports at the root.
            .validate("message.schema.json#/$defs/PermissionUpdateRules", &bad)
            .expect_err("empty specifier");
        assert!(
            violations
                .iter()
                .any(|v| v.instance_path.starts_with("/rules/0")),
            "{violations:?}"
        );
    }

    #[test]
    fn schema_unknown_file_and_unsupported_dialect_are_errors() {
        let schemas = schemas();
        assert!(schemas.validator("nope.schema.json").is_err());
        assert!(
            schemas
                .compile(&json!({"$schema": "https://json-schema.org/draft/2019-09/schema"}))
                .is_err()
        );
        assert!(schemas.compile(&json!({"type": "object"})).is_err());
    }
}
