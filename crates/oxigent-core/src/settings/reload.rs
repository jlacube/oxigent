//! The turn-start reload (C001-REQ-0834 to C001-REQ-0836; C001-T-047).
//!
//! At each turn start after the first, the settings files of the query start are read again and
//! the permission rules and additional directories rebuilt from them, with the rules and
//! directories of the options and the programmatic layer as at query start; the engine keeps its
//! session layer and re-applies failed saves (`PermissionEngine::reload`, C001-REQ-0771). A file
//! that became invalid keeps its last valid content, with warning `settings.reload_failed`
//! (C001-REQ-0835). Of the other keys, only the six proxy variables of the merged `env` key are
//! re-applied, to the proxy rules (C001-REQ-0836); trust is the query start's, so an untrusted
//! project file's `env` stays withheld (C001-REQ-0823).

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use oxigent_protocol::{DiagnosticCode, DiagnosticLevel, RuleBehavior};

use super::load::{Content, load_blocking};
use super::merge::merge;
use super::sources::SourceFile;
use super::validate::{LayerSettings, validate};
use crate::diagnostics::Diagnostics;
use crate::permission::case_rule::case_rule_at;
use crate::permission::dirs::{DirForms, WorkingDirs};
use crate::permission::rules::{Layer, RuleSet};

/// The proxy variables a reload re-applies (C001-IF-014 §2).
pub const PROXY_VARIABLES: [&str; 6] = [
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "no_proxy",
];

/// Whether `name` is one of the proxy variables under the name rule of
/// [`super::env::same`] (on Windows `Http_Proxy` names `http_proxy`; C001-T-136).
#[must_use]
pub fn is_proxy_variable(name: &str) -> bool {
    PROXY_VARIABLES.iter().any(|p| super::env::same(p, name))
}

/// What a reload gives.
#[derive(Debug, Clone)]
pub struct Reloaded {
    /// The rules of every layer but the session layer.
    pub rules: RuleSet,
    /// The working directories of every layer but the session layer.
    pub dirs: WorkingDirs,
    /// The proxy variables of the merged `env` key.
    pub proxy: BTreeMap<String, String>,
}

/// Re-reads the settings files of a query.
#[derive(Debug)]
pub struct Reloader {
    files: Vec<SourceFile>,
    trusted: bool,
    programmatic: Option<LayerSettings>,
    option_rules: Vec<(RuleBehavior, String)>,
    option_dirs: Vec<PathBuf>,
    cwd: PathBuf,
    diagnostics: Diagnostics,
    last_valid: Mutex<HashMap<PathBuf, LayerSettings>>,
}

impl Reloader {
    /// A reloader for the files of the query start, with its trust decision, programmatic
    /// layer, option rules and option directories.
    #[must_use]
    pub fn new(
        files: Vec<SourceFile>,
        trusted: bool,
        programmatic: Option<LayerSettings>,
        option_rules: Vec<(RuleBehavior, String)>,
        option_dirs: Vec<PathBuf>,
        cwd: PathBuf,
        diagnostics: Diagnostics,
    ) -> Self {
        let reloader = Self {
            files,
            trusted,
            programmatic,
            option_rules,
            option_dirs,
            cwd,
            diagnostics,
            last_valid: Mutex::new(HashMap::new()),
        };
        // The content at query start is the first "last valid" content.
        reloader.layers(false);
        reloader
    }

    /// The typed layers of the files now; an invalid file gives its last valid content, with a
    /// warning when `warn`.
    fn layers(&self, warn: bool) -> Vec<(Layer, LayerSettings)> {
        let mut last_valid = self
            .last_valid
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        load_blocking(&self.files)
            .into_iter()
            .map(|loaded| {
                let layer = match &loaded.content {
                    Content::Missing => LayerSettings::default(),
                    Content::Json(value) => validate(value).0,
                    Content::Invalid(_) => {
                        if warn {
                            self.diagnostics.emit(
                                DiagnosticLevel::Warning,
                                Some(DiagnosticCode::SettingsReloadFailed),
                                format!(
                                    "{}: not valid JSON, keeping the previous content",
                                    loaded.path.display()
                                ),
                            );
                        }
                        return (
                            loaded.layer,
                            last_valid.get(&loaded.path).cloned().unwrap_or_default(),
                        );
                    }
                };
                last_valid.insert(loaded.path.clone(), layer.clone());
                (loaded.layer, layer)
            })
            .collect()
    }

    /// Reads the files again and rebuilds the rules, the directories and the proxy variables
    /// (blocking).
    #[must_use]
    pub fn reload(&self) -> Reloaded {
        let mut layers = self.layers(true);
        if let Some(programmatic) = &self.programmatic {
            layers.push((Layer::Programmatic, programmatic.clone()));
        }
        let quiet = Diagnostics::disabled();
        let effective = merge(&layers, self.trusted, false, &quiet);
        let mut rules = RuleSet::new();
        for (behavior, text) in &self.option_rules {
            let _ = rules.add_text(Layer::Options, *behavior, text, &quiet);
        }
        for (layer, behavior, text) in &effective.rules {
            let _ = rules.add_text(*layer, *behavior, text, &quiet);
        }
        let mut dirs = WorkingDirs::new(DirForms::of(&self.cwd, &self.cwd));
        for dir in &self.option_dirs {
            dirs.add(
                Layer::Options,
                DirForms::of(dir, &self.cwd),
                case_rule_at(dir),
            );
        }
        for (layer, dir) in &effective.additional_directories {
            let path = self.cwd.join(dir);
            dirs.add(*layer, DirForms::of(&path, &self.cwd), case_rule_at(&path));
        }
        let proxy = effective
            .env
            .into_iter()
            .filter(|(name, _)| is_proxy_variable(name))
            .collect();
        Reloaded { rules, dirs, proxy }
    }
}
