//! The permission engine (C001-COMP-005; C001-T-043, C001-T-045): decides each tool call in the
//! order of C001-REQ-0715 and replaces the interim gate of C001-T-022.
//!
//! A call is decided at the first step that applies:
//!
//! 1. a matching deny rule, or an outside-access block, denies it (C001-REQ-0744, C001-REQ-0745);
//! 2. a matching ask rule sends it to the ask outcome; so does a write to a protected path or a
//!    Bash redirection whose target cannot be resolved, unless the mode is `bypassPermissions`
//!    (C001-REQ-0741, C001-IF-011 §4.6);
//! 3. the permission mode approves it (C001-REQ-0704, C001-REQ-0706);
//! 4. a matching allow rule approves it;
//! 5. a built-in approval approves it: Read, Glob and Grep inside the working directories, Bash
//!    commands whose every subcommand is read-only (C001-REQ-0740, C001-REQ-0733);
//! 6. otherwise it reaches the ask outcome: the callback decides, or the call is denied when the
//!    mode is `dontAsk` or no callback is registered (C001-REQ-0703, C001-REQ-0705).
//!
//! `Edit(...)` rules cover Write and Edit (C001-REQ-0721); a Read deny rule also blocks writes
//! (C001-REQ-0722); Read rules apply to the search path of Glob and Grep (C001-REQ-0746). For
//! Bash, every subcommand counts (§4.2) and each redirection target or `tee` operand is decided
//! as a Read or Edit call; the command's decision is the strictest of all (§4.6). WebFetch
//! `domain:` rules match the URL's host (`super::web`, C001-T-044). Step 1a: a Read of the
//! session's own spill file runs after the deny rules and before the ask rules (C001-REQ-0324).
//!
//! **The callback** (C001-T-045) gets the call with its context: the reason, the blocked path and
//! the narrowest suggested updates (C001-IF-011 §9). It runs on its own task without a time limit
//! (C001-REQ-0754); an error or a panic denies the call with its text and a warning
//! (C001-REQ-0756). A changed input is checked again against step 1 only (C001-REQ-0767), never
//! against the later steps nor the callback (C001-SPEC-STATES §3). Dispatch abandons the wait
//! when the turn is interrupted or the query cancelled (C001-REQ-0755).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{
    DiagnosticCode, DiagnosticLevel, PermissionMode, PermissionRule, PermissionUpdate,
    PermissionUpdateKind, RuleBehavior, UpdateDestination,
};
use serde_json::Value;

use super::bash::matcher::{all_approved, approved_by_rules, restriction_matches};
use super::bash::model::Purpose;
use super::bash::readonly::{is_network_git, is_unc, read_only_operands};
use super::bash::redirect::{Access, FileAccess, file_accesses};
use super::bash::{Analysis, SubCommand, analyse};
use super::case_rule::case_rule_at;
use super::dirs::{OutsideBlocks, WorkingDirs, search_path};
use super::gate::{
    AskContext, AskReason, CallbackDecision, CallbackRequest, GateCallback, GateDecision,
    GateRequest, PermissionGate,
};
use super::gitbash::{SessionPaths, SessionQuery, needs_table};
use super::mode::{AskResolution, ModeCall, ModeState, ask_resolution, mode_approves};
use super::path::{PathForms, forms, from_git_bash, slash_text};
use super::pattern::{PathMatcher, PatternBase, approved_by};
use super::protected::is_protected;
use super::rules::{Layer, RuleSet, param_matches};
use super::suggest::{add_rules, form_specifiers};
use super::update;
use super::web::{domain_matches, url_host};
use crate::diagnostics::Diagnostics;
use crate::settings::save;

/// What the engine needs to decide calls.
#[derive(Clone)]
pub struct EngineConfig {
    /// The rules of every layer (C001-IF-011 §1).
    pub rules: RuleSet,
    /// The working directories (C001-IF-011 §8).
    pub dirs: WorkingDirs,
    /// The outside-access blocks of the applied settings.
    pub blocks: OutsideBlocks,
    /// The mode in effect, shared with `Client::set_permission_mode`.
    pub mode: Arc<ModeState>,
    /// The primary working directory.
    pub cwd: PathBuf,
    /// The runtime's home directory, the anchor of `~/` rule patterns.
    pub home: Option<PathBuf>,
    /// The `HOME` of the Bash tool's shell session, as the shell holds it, for a leading `~` of a
    /// Bash path operand, redirection target or `tee` operand (C001-IF-011 §8 "`~` in Bash
    /// words"; defect D-022). `None` when unset; a value that is not absolute is unusable too.
    pub shell_home: Option<String>,
    /// The permission callback; `None` denies the ask outcome.
    pub callback: Option<GateCallback>,
    /// Warnings of failed callbacks (C001-REQ-0756).
    pub diagnostics: Diagnostics,
}

/// The decision of the steps before the callback.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Run the call.
    Allow,
    /// Refuse the call, with the reason.
    Deny(String),
    /// The ask outcome, with the context the callback receives.
    Ask(AskContext),
}

impl Outcome {
    fn rank(&self) -> u8 {
        match self {
            Self::Deny(_) => 2,
            Self::Ask(_) => 1,
            Self::Allow => 0,
        }
    }

    /// The stricter of two outcomes: deny, then ask, then allow (C001-IF-011 §4.6, §8).
    fn stricter(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
}

/// The answer of the ask outcome, with the updates of an allow answer as a value (C001-T-046
/// applies them).
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// The gate's decision.
    pub decision: GateDecision,
    /// The permission updates of an allow answer.
    pub updates: Vec<PermissionUpdate>,
}

/// How a file is touched by a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileKind {
    /// Read: Read calls and Bash input redirections.
    Read,
    /// A search path: Glob and Grep.
    Search,
    /// Write: Write and Edit calls, Bash output redirections and `tee`.
    Write,
}

/// One file access of a Bash call with the outcome of its own check (C001-IF-011 §4.6).
struct TargetCheck {
    kind: FileKind,
    path: PathBuf,
    outcome: Outcome,
}

/// What the decision of a Bash call used, for its suggestion (C001-IF-011 §9 "Bash
/// suggestions"): the suggestion is built from the decision, not from a second analysis.
#[derive(Default)]
struct BashParts {
    /// The matching texts for allow rules of the subcommands that neither an allow rule nor the
    /// read-only set approved, in the order found, each once.
    unapproved: Vec<String>,
    /// Each file access with its own check, in the order found (per subcommand, its
    /// redirections, then its `tee` operands); `<>` gives two.
    targets: Vec<TargetCheck>,
    /// The call is excluded (§9 "Excluded Bash calls"): unparseable, without a subcommand, or
    /// with a target that cannot be resolved or that an ask rule or a protected path sent to the
    /// ask outcome.
    excluded: bool,
}

/// Which steps run: all of them, or step 1 only for a changed input (C001-REQ-0767).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Steps {
    All,
    DenyOnly,
}

/// A Read or Edit rule with its compiled pattern.
struct PathRule {
    rule: PermissionRule,
    matcher: PathMatcher,
}

struct Compiled {
    /// Per behavior (allow, ask, deny): the Read and the Edit specifier rules.
    read: [Vec<PathRule>; 3],
    edit: [Vec<PathRule>; 3],
}

fn index(behavior: RuleBehavior) -> usize {
    match behavior {
        RuleBehavior::Allow => 0,
        RuleBehavior::Ask => 1,
        _ => 2,
    }
}

const BEHAVIORS: [RuleBehavior; 3] = [RuleBehavior::Allow, RuleBehavior::Ask, RuleBehavior::Deny];

/// The permission engine: the gate of dispatch. Its rules and directories change with permission
/// updates (C001-T-046): each change builds a new snapshot, which later checks read.
#[derive(Clone)]
pub struct PermissionEngine {
    shared: Arc<Shared>,
}

struct Shared {
    current: RwLock<Arc<Inner>>,
    /// The storage directory updates with a file destination are saved to.
    storage: Option<PathBuf>,
    /// File-destination updates whose save failed: kept in effect and re-applied after a reload
    /// (C001-REQ-0763, C001-REQ-0771).
    failed: Mutex<Vec<PermissionUpdate>>,
    /// The mode a set-mode update changed to, not yet announced (C001-REQ-0712).
    mode_change: Mutex<Option<PermissionMode>>,
    /// The Git Bash session query (Windows; C001-IF-011 §8 "Git Bash paths without a drive").
    query: Option<Arc<SessionQuery>>,
}

/// What a check knows of the shell session's paths.
enum Session {
    /// Linux and macOS: no mapping, `HOME` from the configuration (C001-IF-011 §8 item 8).
    Native,
    /// Windows: the session query's output, `None` when it has none (yet).
    Windows(Option<Arc<SessionPaths>>),
}

struct Inner {
    config: EngineConfig,
    compiled: Compiled,
}

impl std::fmt::Debug for PermissionEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let inner = self.snapshot();
        f.debug_struct("PermissionEngine")
            .field("cwd", &inner.config.cwd)
            .field("mode", &inner.config.mode.current())
            .finish_non_exhaustive()
    }
}

impl PermissionEngine {
    /// An engine over `config`; the path rules are compiled once per change.
    #[must_use]
    pub fn new(config: EngineConfig) -> Self {
        Self {
            shared: Arc::new(Shared {
                current: RwLock::new(Arc::new(Inner::build(config))),
                storage: None,
                failed: Mutex::new(Vec::new()),
                mode_change: Mutex::new(None),
                query: None,
            }),
        }
    }

    /// The engine saving file-destination updates under `storage` (C001-REQ-0759, C001-REQ-0760).
    #[must_use]
    pub fn with_storage(self, storage: PathBuf) -> Self {
        let query = self.shared.query.clone();
        self.rebuilt(Some(storage), query)
    }

    /// The engine using `query` for Git Bash paths without a drive and for `HOME` on Windows
    /// (C001-IF-011 §8; defects D-021, D-022). Without one, a Windows engine has no session
    /// output: such paths, and `~` words unless `shell_home` is configured, cannot be resolved.
    #[must_use]
    pub fn with_session_query(self, query: Arc<SessionQuery>) -> Self {
        let storage = self.shared.storage.clone();
        self.rebuilt(storage, Some(query))
    }

    fn rebuilt(self, storage: Option<PathBuf>, query: Option<Arc<SessionQuery>>) -> Self {
        let current = Arc::clone(&self.snapshot());
        Self {
            shared: Arc::new(Shared {
                current: RwLock::new(current),
                storage,
                failed: Mutex::new(Vec::new()),
                mode_change: Mutex::new(None),
                query,
            }),
        }
    }

    /// What a check knows of the session's paths now.
    fn session(&self) -> Session {
        if cfg!(windows) {
            Session::Windows(
                self.shared
                    .query
                    .as_ref()
                    .and_then(|q| q.cached())
                    .flatten(),
            )
        } else {
            Session::Native
        }
    }

    fn snapshot(&self) -> Arc<Inner> {
        Arc::clone(
            &self
                .shared
                .current
                .read()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }

    /// The rules in effect (with their layers), for inspection.
    #[must_use]
    pub fn rules(&self) -> RuleSet {
        self.snapshot().config.rules.clone()
    }

    /// Grants Read on the session's spill directory `dir` (step 1a, C001-REQ-0324). Blocking: it
    /// reads the file system.
    pub fn set_spill_dir(&self, dir: &Path) {
        let mut current = self
            .shared
            .current
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let mut config = current.config.clone();
        let forms = crate::permission::dirs::DirForms::of(dir, &config.cwd);
        config.dirs.set_spill(forms);
        *current = Arc::new(Inner::build(config));
    }

    /// Whether `dir` lies inside the working directories in effect, compared on physical paths
    /// under the case rule: the Bash tool's directory carry-over (C001-T-052, C001-IF-012 §9).
    #[must_use]
    pub fn inside_working_dirs(&self, dir: &Path) -> bool {
        let inner = self.snapshot();
        let forms = crate::permission::path::forms(dir, &inner.config.cwd);
        inner
            .config
            .dirs
            .contains_physical(&forms, crate::permission::case_rule::case_rule_at(dir))
    }

    /// Applies `updates` to the running session, each to its destination's layer only, before
    /// the next check (C001-REQ-0758, C001-REQ-0769); `SetMode` sets the mode. Then saves every
    /// file-destination update (blocking); a failed save warns, naming the file, and keeps the
    /// update in effect and in the failed list (C001-REQ-0763).
    pub fn apply_updates(&self, updates: &[PermissionUpdate]) {
        {
            let mut current = self
                .shared
                .current
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            let mut config = current.config.clone();
            for update in updates {
                if let PermissionUpdateKind::SetMode { mode } = &update.kind {
                    match config.mode.set(mode.clone()) {
                        Ok((mode, true)) => {
                            *self
                                .shared
                                .mode_change
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner) = Some(mode);
                        }
                        Ok(_) => {}
                        Err(refusal) => config.diagnostics.emit(
                            DiagnosticLevel::Warning,
                            None,
                            format!("permission update set_mode refused: {refusal:?}"),
                        ),
                    }
                } else {
                    update::apply(
                        &mut config.rules,
                        &mut config.dirs,
                        &config.cwd.clone(),
                        update,
                    );
                }
            }
            *current = Arc::new(Inner::build(config));
        }
        for update in updates
            .iter()
            .filter(|u| u.destination != UpdateDestination::Session)
        {
            if self.save(update).is_err() {
                self.shared
                    .failed
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(update.clone());
            }
        }
    }

    /// Saves one file-destination update; `Err` with the file (or the reason) when it failed,
    /// after the warning.
    fn save(&self, update: &PermissionUpdate) -> Result<(), String> {
        let inner = self.snapshot();
        let diagnostics = &inner.config.diagnostics;
        let warn = |file: &str, error: &str| {
            diagnostics.emit(
                DiagnosticLevel::Warning,
                Some(DiagnosticCode::PermissionsSaveFailed),
                format!("could not save permission update to {file}: {error}"),
            );
        };
        let Some(storage) = &self.shared.storage else {
            warn("(no storage directory)", "saving is not configured");
            return Err("no storage directory".to_owned());
        };
        let canonical = match crate::store::key::canonical_path(&inner.config.cwd) {
            Ok(c) => c,
            Err(e) => {
                warn(&inner.config.cwd.display().to_string(), &e.to_string());
                return Err(e.to_string());
            }
        };
        let file = match save::target_file(update.destination, storage, &canonical) {
            Ok(Some(file)) => file,
            Ok(None) => return Ok(()),
            Err(e) => {
                warn(&storage.display().to_string(), &e.to_string());
                return Err(e.to_string());
            }
        };
        save::save(&file, update).map_err(|e| {
            warn(&file.display().to_string(), &e.to_string());
            file.display().to_string()
        })
    }

    /// The file-destination updates whose save failed, in order.
    #[must_use]
    pub fn failed_updates(&self) -> Vec<PermissionUpdate> {
        self.shared
            .failed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Replaces the rules and directories with ones rebuilt from reloaded layers (C001-T-047),
    /// keeping the session layer and re-applying every update whose save failed
    /// (C001-REQ-0771).
    pub fn reload(&self, mut rules: RuleSet, mut dirs: WorkingDirs) {
        let mut current = self
            .shared
            .current
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let mut config = current.config.clone();
        if let Some(session) = config.rules.layer(Layer::Session) {
            *rules.layer_mut(Layer::Session) = session.clone();
        }
        dirs.set_layer(Layer::Session, config.dirs.layer(Layer::Session));
        if let Some(spill) = config.dirs.spill() {
            dirs.set_spill(spill.clone());
        }
        let cwd = config.cwd.clone();
        for update in self
            .shared
            .failed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
        {
            update::apply(&mut rules, &mut dirs, &cwd, update);
        }
        config.rules = rules;
        config.dirs = dirs;
        *current = Arc::new(Inner::build(config));
    }
}

impl Inner {
    /// Compiles the path rules of `config`.
    fn build(config: EngineConfig) -> Self {
        let base = pattern_base(&config.cwd, config.home.as_deref());
        let compile = |tool: &str, behavior: RuleBehavior| -> Vec<PathRule> {
            config
                .rules
                .rules(behavior)
                .filter(|(_, r)| r.tool_name() == tool)
                .filter_map(|(_, r)| {
                    let pattern = r.specifier()?.to_owned();
                    Some(PathRule {
                        rule: r.clone(),
                        matcher: PathMatcher::new(&[pattern], &base),
                    })
                })
                .collect()
        };
        let compiled = Compiled {
            read: BEHAVIORS.map(|b| compile("Read", b)),
            edit: BEHAVIORS.map(|b| compile("Edit", b)),
        };
        Self { config, compiled }
    }
}

impl PermissionEngine {
    /// Decides `tool_name` with `input` through steps 1 to 6, the ask outcome as a value with its
    /// callback context. Reads the file system (path forms); call it off the async threads.
    #[must_use]
    pub fn decide(&self, tool_name: &str, input: &Value) -> Outcome {
        self.snapshot()
            .decide(tool_name, input, Steps::All, &self.session())
    }

    /// Step 1 only, for a changed input (C001-REQ-0767): the denial reason, if any.
    #[must_use]
    pub fn deny_reason(&self, tool_name: &str, input: &Value) -> Option<String> {
        match self
            .snapshot()
            .decide(tool_name, input, Steps::DenyOnly, &self.session())
        {
            Outcome::Deny(reason) => Some(reason),
            _ => None,
        }
    }

    /// The ask outcome of `request` with `context`: denied in `dontAsk` or without a callback,
    /// else the callback's answer, a changed input checked again against step 1.
    pub async fn answer(&self, request: GateRequest, context: AskContext) -> Answer {
        let inner = self.snapshot();
        let config = &inner.config;
        let mode = config.mode.current();
        let tool = request.tool_name.clone();
        let deny = |message: String| Answer {
            decision: GateDecision::Deny {
                message,
                interrupt: false,
            },
            updates: Vec::new(),
        };
        let callback = match (
            ask_resolution(&mode, config.callback.is_some()),
            &config.callback,
        ) {
            (AskResolution::Callback, Some(callback)) => Arc::clone(callback),
            _ if mode == PermissionMode::DontAsk => {
                return deny(format!(
                    "{tool} needs approval ({}), and the permission mode is dontAsk",
                    context.message
                ));
            }
            _ => {
                return deny(format!(
                    "{tool} needs approval ({}), and no permission callback is registered",
                    context.message
                ));
            }
        };
        // Its own task: a panic is caught as a join error (C001-REQ-0756); no time limit
        // (C001-REQ-0754).
        let call = CallbackRequest {
            call: request.clone(),
            context,
        };
        let answered = tokio::spawn(async move { callback(call).await }).await;
        let failure = match answered {
            Ok(Ok(CallbackDecision::Allow {
                updated_input,
                updates,
            })) => {
                if let Some(changed) = &updated_input {
                    let engine = self.clone();
                    let (tool, changed) = (tool.clone(), changed.clone());
                    let refused =
                        tokio::task::spawn_blocking(move || engine.deny_reason(&tool, &changed))
                            .await
                            .unwrap_or_else(|_| Some("the permission check failed".to_owned()));
                    if let Some(reason) = refused {
                        return deny(reason);
                    }
                }
                // C001-REQ-0762: more than 4096 entries make the answer a deny, applying nothing.
                if !update::within_limit(&updates) {
                    return deny(format!(
                        "the permission updates of the answer hold more than {} entries",
                        update::MAX_ENTRIES
                    ));
                }
                if !updates.is_empty() {
                    let engine = self.clone();
                    let applied = updates.clone();
                    let _ =
                        tokio::task::spawn_blocking(move || engine.apply_updates(&applied)).await;
                }
                return Answer {
                    decision: GateDecision::Allow { updated_input },
                    updates,
                };
            }
            Ok(Ok(CallbackDecision::Deny { message, interrupt })) => {
                return Answer {
                    decision: GateDecision::Deny { message, interrupt },
                    updates: Vec::new(),
                };
            }
            Ok(Err(error)) => error,
            Err(join) => match join.try_into_panic() {
                Ok(payload) => payload
                    .downcast_ref::<&str>()
                    .map(|s| (*s).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "the permission callback panicked".to_owned()),
                Err(_) => "the permission callback was cancelled".to_owned(),
            },
        };
        config.diagnostics.emit(
            DiagnosticLevel::Warning,
            // errors.md §5 has no code for this warning.
            None,
            format!("the permission callback failed for {tool}: {failure}"),
        );
        deny(failure)
    }
}

/// On Windows, a Git Bash path `/c/dir` names `C:\dir` (C001-REQ-0525).
/// Whether a shell `HOME` value is usable (C001-IF-011 §8 "`~` in Bash words" item 4): it starts
/// with `/`, or on Windows also with a drive letter, `:` and `/` or `\`.
fn usable_home(home: &str) -> bool {
    let bytes = home.as_bytes();
    home.starts_with('/')
        || (cfg!(windows)
            && bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\'))
}

fn native(text: &str) -> String {
    if cfg!(windows) {
        from_git_bash(text).unwrap_or_else(|| text.to_owned())
    } else {
        text.to_owned()
    }
}

/// The anchors of patterns: each base directory in its lexical and canonical form.
fn pattern_base(cwd: &Path, home: Option<&Path>) -> PatternBase {
    let both = |dir: &Path| -> Vec<String> {
        let mut out = vec![slash_text(dir)];
        if let Ok(canonical) = std::fs::canonicalize(dir) {
            out.push(slash_text(&canonical));
        }
        out
    };
    PatternBase::new(both(cwd), home.map(both).unwrap_or_default())
}

/// The bare rules that name the calling tool.
#[derive(Default)]
struct Bare {
    ask: Option<PermissionRule>,
    allow: bool,
}

fn ask(reason: AskReason, message: String, blocked_path: Option<PathBuf>) -> Outcome {
    Outcome::Ask(AskContext {
        reason,
        message,
        blocked_path,
        suggestions: Vec::new(),
    })
}

fn ask_rule(rule: &PermissionRule) -> Outcome {
    ask(
        AskReason::AskRule { rule: rule.clone() },
        format!("the rule {rule} asks"),
        None,
    )
}

fn denied_by(rule: &PermissionRule) -> String {
    format!("denied by the rule {rule}")
}

fn spec_refs(specs: &[Option<String>]) -> Vec<Option<&str>> {
    specs.iter().map(Option::as_deref).collect()
}

fn bash_rule(spec: Option<&str>) -> String {
    match spec {
        Some(spec) => format!("Bash({spec})"),
        None => "Bash".to_owned(),
    }
}

impl Inner {
    fn decide(&self, tool_name: &str, input: &Value, steps: Steps, session: &Session) -> Outcome {
        let mode = self.config.mode.current();
        let mut bash = None;
        let outcome = match tool_name {
            "Read" | "Write" | "Edit" | "Glob" | "Grep" => {
                let kind = match tool_name {
                    "Read" => FileKind::Read,
                    "Glob" | "Grep" => FileKind::Search,
                    _ => FileKind::Write,
                };
                match self.target(kind, input) {
                    Some(path) => self.file_call(tool_name, kind, &path, &mode, steps),
                    None => ask(
                        AskReason::NoMatchingRule,
                        format!("{tool_name} names no path"),
                        None,
                    ),
                }
            }
            "Bash" => match input["command"].as_str() {
                Some(command) => {
                    let (outcome, parts) = self.bash_call(command, &mode, steps, session);
                    bash = Some(parts);
                    outcome
                }
                None => ask(
                    AskReason::NoMatchingRule,
                    "Bash names no command".to_owned(),
                    None,
                ),
            },
            _ => self.other_call(tool_name, input, &mode, steps),
        };
        match outcome {
            Outcome::Ask(mut context) => {
                context.suggestions = self.suggestions(tool_name, input, &context, bash.as_ref());
                Outcome::Ask(context)
            }
            other => other,
        }
    }

    /// The target of a file tool: its `file_path`, or the search path of Glob and Grep.
    fn target(&self, kind: FileKind, input: &Value) -> Option<PathBuf> {
        let path = match kind {
            FileKind::Search => search_path(
                input["path"]
                    .as_str()
                    .map(|p| PathBuf::from(native(p)))
                    .as_deref(),
                &self.config.cwd,
            ),
            _ => PathBuf::from(native(input["file_path"].as_str()?)),
        };
        Some(if path.is_absolute() {
            path
        } else {
            self.config.cwd.join(path)
        })
    }

    /// A bare rule of `behavior` that names `tool` (or `*`).
    fn bare(&self, behavior: RuleBehavior, tool: &str) -> Option<PermissionRule> {
        self.config
            .rules
            .rules(behavior)
            .map(|(_, r)| r)
            .find(|r| r.specifier().is_none() && (r.tool_name() == tool || r.tool_name() == "*"))
            .cloned()
    }

    /// Whether a bare allow rule names `tool` (never `*`, C001-REQ-0720).
    fn bare_allow(&self, tool: &str) -> bool {
        self.config
            .rules
            .rules(RuleBehavior::Allow)
            .any(|(_, r)| r.specifier().is_none() && r.tool_name() == tool)
    }

    fn path_rule(
        rules: &[PathRule],
        test: impl Fn(&PathMatcher) -> bool,
    ) -> Option<&PermissionRule> {
        rules.iter().find(|r| test(&r.matcher)).map(|r| &r.rule)
    }

    /// Steps 1 to 6 for a Read, Glob, Grep, Write or Edit call on `path`.
    fn file_call(
        &self,
        tool: &str,
        kind: FileKind,
        path: &Path,
        mode: &PermissionMode,
        steps: Steps,
    ) -> Outcome {
        if let Some(rule) = self.bare(RuleBehavior::Deny, tool) {
            return Outcome::Deny(denied_by(&rule));
        }
        let bare = Bare {
            ask: self.bare(RuleBehavior::Ask, tool),
            allow: self.bare_allow(tool),
        };
        self.file_access(kind, path, mode, &bare, steps)
    }

    /// Steps 1 to 6 for one file access, with the bare rules of the calling tool (none for a Bash
    /// redirection or `tee` operand).
    fn file_access(
        &self,
        kind: FileKind,
        path: &Path,
        mode: &PermissionMode,
        bare: &Bare,
        steps: Steps,
    ) -> Outcome {
        let cfg = &self.config;
        let forms = forms(path, &cfg.cwd);
        let case = case_rule_at(path);
        let read = &self.compiled.read;
        let edit = &self.compiled.edit;
        let restrict = |m: &PathMatcher| match kind {
            FileKind::Search => m.matches_search_for_restriction(&forms, case),
            _ => m.matches_for_restriction(&forms, case),
        };
        // (1) Deny: Read rules on every access (C001-REQ-0722), Edit rules on writes, blocks.
        let deny = index(RuleBehavior::Deny);
        if let Some(rule) = Self::path_rule(&read[deny], restrict) {
            return Outcome::Deny(denied_by(rule));
        }
        if kind == FileKind::Write
            && let Some(rule) = Self::path_rule(&edit[deny], restrict)
        {
            return Outcome::Deny(denied_by(rule));
        }
        let inside = cfg.dirs.contains(&forms, case);
        if kind == FileKind::Write && cfg.blocks.writes && !inside {
            return Outcome::Deny(format!(
                "{} is outside the working directories and permissions.blockWritesOutsideWorkingDirectories is set",
                forms.lexical()
            ));
        }
        if kind != FileKind::Write && cfg.blocks.reads && !inside {
            return Outcome::Deny(format!(
                "{} is outside the working directories and permissions.blockReadsOutsideWorkingDirectories is set",
                forms.lexical()
            ));
        }
        if steps == Steps::DenyOnly {
            return Outcome::Allow;
        }
        // (1a) A Read of the session's own spill file, after the deny rules and before the ask
        // rules (C001-REQ-0324, C001-REQ-0715).
        if kind == FileKind::Read && cfg.dirs.in_spill(&forms, case) {
            return Outcome::Allow;
        }
        // (2) Ask rules; protected writes unless bypassing.
        let ask_index = index(RuleBehavior::Ask);
        let ask_rules = if kind == FileKind::Write {
            &edit[ask_index]
        } else {
            &read[ask_index]
        };
        if let Some(rule) = Self::path_rule(ask_rules, restrict).or(bare.ask.as_ref()) {
            return ask_rule(rule);
        }
        let protected = kind == FileKind::Write && is_protected(&forms, case);
        let bypass = *mode == PermissionMode::BypassPermissions;
        if protected && !bypass {
            return ask(
                AskReason::ProtectedPath {
                    path: path.to_path_buf(),
                },
                format!("{} is a protected path", forms.lexical()),
                Some(path.to_path_buf()),
            );
        }
        // (3) Mode.
        let call = match kind {
            FileKind::Write => ModeCall::FileEdit { inside, protected },
            _ => ModeCall::Other,
        };
        if mode_approves(mode, call) {
            return Outcome::Allow;
        }
        // (4) Allow rules.
        let allow = index(RuleBehavior::Allow);
        let allow_rules = if kind == FileKind::Write {
            &edit[allow]
        } else {
            &read[allow]
        };
        let matchers: Vec<&PathMatcher> = allow_rules.iter().map(|r| &r.matcher).collect();
        if bare.allow || approved_by(&matchers, &forms, case) {
            return Outcome::Allow;
        }
        // (5) Built-in approval: reads inside the working directories.
        if kind != FileKind::Write && inside {
            return Outcome::Allow;
        }
        // (6) Ask.
        if inside {
            ask(
                AskReason::NoMatchingRule,
                format!("{} needs approval", forms.lexical()),
                None,
            )
        } else {
            ask(
                AskReason::OutsideWorkingDirectories {
                    path: path.to_path_buf(),
                },
                format!("{} is outside the working directories", forms.lexical()),
                Some(path.to_path_buf()),
            )
        }
    }

    /// The Bash specifiers of `behavior` rules (`None` for a bare rule).
    fn bash_specs(&self, behavior: RuleBehavior) -> Vec<Option<String>> {
        self.config
            .rules
            .rules(behavior)
            .map(|(_, r)| r)
            .filter(|r| {
                r.tool_name() == "Bash"
                    || (r.tool_name() == "*"
                        && r.specifier().is_none()
                        && behavior != RuleBehavior::Allow)
            })
            .map(|r| r.specifier().map(str::to_owned))
            .collect()
    }

    /// Whether `sub` is approved by an allow rule or the read-only set.
    fn sub_approved(&self, sub: &SubCommand, allow: &[Option<&str>], session: &Session) -> bool {
        approved_by_rules(sub, allow)
            || read_only_operands(sub)
                .is_some_and(|paths| paths.iter().all(|p| self.operand_inside(p, session)))
    }

    /// Whether the Bash `command` needs the session query to be checked (C001-IF-011 §8 "Git
    /// Bash paths without a drive" item 5): a file access or read-only path operand that is a
    /// Git Bash path without a drive or whose `~` stands for `HOME` (unless `HOME` is configured).
    fn needs_session(&self, command: &str) -> bool {
        let Analysis::Parsed(subs) = analyse(command) else {
            return false;
        };
        let needs = |path: &str| {
            (path.starts_with('~') && self.config.shell_home.is_none()) || needs_table(path)
        };
        subs.iter().any(|sub| {
            file_accesses(sub).iter().any(|access| match access {
                FileAccess::Path { path, .. } => needs(path),
                FileAccess::Unresolvable { .. } => false,
            }) || read_only_operands(sub).is_some_and(|paths| paths.iter().any(|p| needs(p)))
        })
    }

    /// Steps 1 to 6 for a Bash call: the command, then each file access; the strictest wins. Also
    /// returns the parts the decision used, from which its suggestion is built (C001-IF-011 §9).
    fn bash_call(
        &self,
        command: &str,
        mode: &PermissionMode,
        steps: Steps,
        session: &Session,
    ) -> (Outcome, BashParts) {
        let analysis = analyse(command);
        let mut parts = BashParts {
            // Unparseable, or without a subcommand (a command of redirections only among them).
            excluded: !matches!(&analysis,
                Analysis::Parsed(subs) if subs.iter().any(SubCommand::needs_approval)),
            ..BashParts::default()
        };
        let matches = |spec: &Option<String>| {
            restriction_matches(&analysis, command, &spec_refs(std::slice::from_ref(spec)))
        };
        // (1) Deny on any subcommand, or on the whole text when unparseable.
        if let Some(spec) = self
            .bash_specs(RuleBehavior::Deny)
            .iter()
            .find(|s| matches(s))
        {
            let denied = format!("denied by the rule {}", bash_rule(spec.as_deref()));
            return (Outcome::Deny(denied), parts);
        }
        // File accesses of redirections and `tee`, each decided as a Read or Edit call.
        let mut files = Outcome::Allow;
        if let Analysis::Parsed(subs) = &analysis {
            for access in subs.iter().flat_map(file_accesses) {
                // A `~` target under an unusable `HOME` cannot be resolved (§8 "`~` in Bash
                // words" item 5; D-022).
                let resolved = match access {
                    FileAccess::Path { path, access } => match self.operand_path(&path, session) {
                        Some(resolved) => Ok((resolved, access)),
                        None => Err(path),
                    },
                    FileAccess::Unresolvable { target } => Err(target),
                };
                let outcome = match resolved {
                    Ok((path, access)) => {
                        let kinds: &[FileKind] = match access {
                            Access::Read => &[FileKind::Read],
                            Access::Write => &[FileKind::Write],
                            Access::ReadWrite => &[FileKind::Read, FileKind::Write],
                        };
                        let mut strictest = Outcome::Allow;
                        for kind in kinds {
                            let check =
                                self.file_access(*kind, &path, mode, &Bare::default(), steps);
                            // §9 "Excluded Bash calls": a target that an ask rule or a protected
                            // path sent to the ask outcome.
                            if let Outcome::Ask(context) = &check
                                && matches!(
                                    context.reason,
                                    AskReason::AskRule { .. } | AskReason::ProtectedPath { .. }
                                )
                            {
                                parts.excluded = true;
                            }
                            strictest = strictest.stricter(check.clone());
                            parts.targets.push(TargetCheck {
                                kind: *kind,
                                path: path.clone(),
                                outcome: check,
                            });
                        }
                        strictest
                    }
                    Err(target) => {
                        // §9 "Excluded Bash calls": a target §4.6 cannot resolve.
                        parts.excluded = true;
                        if steps == Steps::DenyOnly || *mode == PermissionMode::BypassPermissions {
                            Outcome::Allow
                        } else {
                            ask(
                                AskReason::NoMatchingRule,
                                format!("the redirection target {target} cannot be resolved"),
                                None,
                            )
                        }
                    }
                };
                files = files.stricter(outcome);
            }
        }
        if matches!(files, Outcome::Deny(_)) || steps == Steps::DenyOnly {
            return (files, parts);
        }
        // (2) Ask rules.
        if let Some(spec) = self
            .bash_specs(RuleBehavior::Ask)
            .iter()
            .find(|s| matches(s))
        {
            let text = bash_rule(spec.as_deref());
            let outcome = match text.parse::<PermissionRule>() {
                Ok(rule) => ask_rule(&rule),
                Err(_) => ask(
                    AskReason::NoMatchingRule,
                    format!("the rule {text} asks"),
                    None,
                ),
            };
            return (outcome, parts);
        }
        // (3) Mode; (4) allow rules and (5) the read-only set, per subcommand.
        let command_outcome = if mode_approves(mode, ModeCall::Other) {
            Outcome::Allow
        } else {
            let allow = self.bash_specs(RuleBehavior::Allow);
            let allow = spec_refs(&allow);
            if let Analysis::Parsed(subs) = &analysis {
                for sub in subs
                    .iter()
                    .filter(|s| s.needs_approval() && !self.sub_approved(s, &allow, session))
                {
                    if let Some(text) = sub.matching_text(Purpose::Approval)
                        && !parts.unapproved.contains(&text)
                    {
                        parts.unapproved.push(text);
                    }
                }
            }
            if all_approved(&analysis, |sub| self.sub_approved(sub, &allow, session)) {
                Outcome::Allow
            } else {
                match &analysis {
                    Analysis::Unparseable => ask(
                        AskReason::UnparseableCommand,
                        "the command cannot be parsed".to_owned(),
                        None,
                    ),
                    Analysis::Parsed(subs) if subs.iter().any(is_network_git) => ask(
                        AskReason::NetworkCall,
                        "the command makes a network call".to_owned(),
                        None,
                    ),
                    Analysis::Parsed(_) => ask(
                        AskReason::NoMatchingRule,
                        "the command needs approval".to_owned(),
                        None,
                    ),
                }
            }
        };
        (command_outcome.stricter(files), parts)
    }

    /// The shell session's `HOME` (C001-IF-011 §8 "`~` in Bash words" item 3): the configured
    /// value, else on Windows the `HOME` record of the session query; `None` when unusable.
    fn shell_home(&self, session: &Session) -> Option<String> {
        let home = match (&self.config.shell_home, session) {
            (Some(home), _) => Some(home.clone()),
            (None, Session::Windows(Some(paths))) => paths.home.clone(),
            (None, _) => None,
        };
        home.filter(|h| usable_home(h))
    }

    /// A Bash path word, as [`path_literal`](super::bash::model::path_literal) gives it, as a
    /// path: a leading `~` is the session's `HOME` (`None` when that is unusable; C001-IF-011 §8
    /// "`~` in Bash words"); on Windows, a Git Bash path without a drive maps through the
    /// session's mount table (`None` without one; "Git Bash paths without a drive") and a drive
    /// form to its drive; relative to the primary working directory.
    fn operand_path(&self, operand: &str, session: &Session) -> Option<PathBuf> {
        let text = match operand.strip_prefix('~') {
            Some(rest) => format!("{}{rest}", self.shell_home(session)?),
            None => operand.to_owned(),
        };
        if let Session::Windows(paths) = session
            && needs_table(&text)
        {
            return paths.as_ref()?.map(&text).map(PathBuf::from);
        }
        let path = PathBuf::from(native(&text));
        Some(if path.is_absolute() {
            path
        } else {
            self.config.cwd.join(path)
        })
    }

    /// Whether a Bash path operand lies inside the working directories; one that cannot be
    /// resolved counts as outside (C001-IF-011 §8 "`~` in Bash words" item 5).
    fn operand_inside(&self, operand: &str, session: &Session) -> bool {
        // A `~` under a UNC `HOME` gives a UNC path, excluded on Windows as written ones are (§5).
        let unc_home = cfg!(windows)
            && operand.starts_with('~')
            && self.shell_home(session).as_deref().is_some_and(is_unc);
        !unc_home
            && self.operand_path(operand, session).is_some_and(|path| {
                let forms = forms(&path, &self.config.cwd);
                self.config.dirs.contains(&forms, case_rule_at(&path))
            })
    }

    /// Steps 1 to 6 for any other tool: bare rules and `param:value` rules (C001-REQ-0724).
    fn other_call(
        &self,
        tool: &str,
        input: &Value,
        mode: &PermissionMode,
        steps: Steps,
    ) -> Outcome {
        let matching = |behavior: RuleBehavior| -> Option<PermissionRule> {
            self.config
                .rules
                .rules(behavior)
                .map(|(_, r)| r)
                .find(|r| {
                    let named = r.tool_name() == tool
                        || (r.tool_name() == "*" && behavior != RuleBehavior::Allow);
                    named
                        && match r.specifier() {
                            None => true,
                            // Domain rules (C001-T-044): a URL without a host matches none.
                            Some(spec) if tool == "WebFetch" => input["url"]
                                .as_str()
                                .and_then(url_host)
                                .is_some_and(|host| domain_matches(spec, &host)),
                            Some(_) => param_matches(r, input),
                        }
                })
                .cloned()
        };
        if let Some(rule) = matching(RuleBehavior::Deny) {
            return Outcome::Deny(denied_by(&rule));
        }
        if steps == Steps::DenyOnly {
            return Outcome::Allow;
        }
        if let Some(rule) = matching(RuleBehavior::Ask) {
            return ask_rule(&rule);
        }
        // (4) Allow rules: bare, or a WebFetch domain rule (parameter allow rules are ignored when
        // added, C001-REQ-0723).
        if mode_approves(mode, ModeCall::Other) || matching(RuleBehavior::Allow).is_some() {
            return Outcome::Allow;
        }
        let reason = if matches!(tool, "WebFetch" | "WebSearch") {
            AskReason::NetworkCall
        } else {
            AskReason::NoMatchingRule
        };
        ask(reason, format!("{tool} needs approval"), None)
    }

    /// The narrowest updates that would approve the call (C001-IF-011 §9), with a rule for each
    /// form of a path whose forms differ (§9 "Both forms"); none when the decision reason is
    /// `AskRule` or `ProtectedPath` (§9 "Ask rules and protected paths", C001-REQ-0772), for an
    /// excluded Bash call, or when a rule cannot be written (§9). A Bash call's update comes from
    /// `bash`, the parts of its own decision.
    fn suggestions(
        &self,
        tool: &str,
        input: &Value,
        context: &AskContext,
        bash: Option<&BashParts>,
    ) -> Vec<PermissionUpdate> {
        // C001-IF-011 §9 "Ask rules and protected paths" (C001-REQ-0772; Q-askrulesuggest-01):
        // the decision reason alone decides; no allow rule approves such a call.
        if matches!(
            context.reason,
            AskReason::ProtectedPath { .. } | AskReason::AskRule { .. }
        ) {
            return Vec::new();
        }
        let file_rule =
            |rule_tool: &'static str, kind: FileKind| -> Vec<(&'static str, Option<String>)> {
                self.target(kind, input)
                    .map(|path| {
                        // §9 "Both forms" (Q-suggestforms-01, defect D-008): the same path
                        // resolution as the §8 decision.
                        let path_forms: PathForms = forms(&path, &self.config.cwd);
                        let cwd_forms = forms(&self.config.cwd, &self.config.cwd);
                        form_specifiers(&path_forms, &cwd_forms, case_rule_at(&path))
                            .into_iter()
                            .map(|spec| (rule_tool, Some(spec)))
                            .collect()
                    })
                    .unwrap_or_default()
            };
        let rules: Vec<(&str, Option<String>)> = match tool {
            "Write" | "Edit" => file_rule("Edit", FileKind::Write),
            "Read" => file_rule("Read", FileKind::Read),
            "Glob" | "Grep" => file_rule("Read", FileKind::Search),
            // §9 "Bash suggestions" (defects D-012, D-013): a `Bash` rule for each subcommand not
            // yet approved, then the Read or Edit rules of each target whose own check asked.
            "Bash" => {
                let Some(parts) = bash.filter(|p| !p.excluded) else {
                    return Vec::new();
                };
                let mut rules: Vec<(&str, Option<String>)> = parts
                    .unapproved
                    .iter()
                    .map(|text| ("Bash", Some(text.clone())))
                    .collect();
                let cwd_forms = forms(&self.config.cwd, &self.config.cwd);
                for target in &parts.targets {
                    if !matches!(target.outcome, Outcome::Ask(_)) {
                        continue;
                    }
                    let rule_tool = if target.kind == FileKind::Write {
                        "Edit"
                    } else {
                        "Read"
                    };
                    let path_forms = forms(&target.path, &self.config.cwd);
                    for spec in form_specifiers(&path_forms, &cwd_forms, case_rule_at(&target.path))
                    {
                        let rule = (rule_tool, Some(spec));
                        if !rules.contains(&rule) {
                            rules.push(rule);
                        }
                    }
                }
                rules
            }
            "WebFetch" => input["url"]
                .as_str()
                .and_then(url_host)
                .map(|host| vec![("WebFetch", Some(format!("domain:{host}")))])
                .unwrap_or_default(),
            _ => vec![(tool, None)],
        };
        add_rules(&rules).into_iter().collect()
    }
}

impl PermissionGate for PermissionEngine {
    fn take_mode_change(&self) -> Option<PermissionMode> {
        self.shared
            .mode_change
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision> {
        let engine = self.clone();
        Box::pin(async move {
            // The session query, run at the first Bash check that needs it; that check waits for
            // it (C001-IF-011 §8 "Git Bash paths without a drive" item 5). Dropping this future
            // (an interrupted turn) stops the run and keeps nothing.
            if cfg!(windows)
                && request.tool_name == "Bash"
                && let Some(query) = engine.shared.query.clone()
                && query.cached().is_none()
                && let Some(command) = request.input["command"].as_str().map(str::to_owned)
            {
                let inner = engine.snapshot();
                let needs = tokio::task::spawn_blocking(move || inner.needs_session(&command))
                    .await
                    .unwrap_or(false);
                if needs {
                    query.get().await;
                }
            }
            let decide = engine.clone();
            let tool = request.tool_name.clone();
            let input = request.input.clone();
            let outcome = tokio::task::spawn_blocking(move || decide.decide(&tool, &input))
                .await
                .unwrap_or_else(|_| Outcome::Deny("the permission check failed".to_owned()));
            match outcome {
                Outcome::Allow => GateDecision::Allow {
                    updated_input: None,
                },
                Outcome::Deny(message) => GateDecision::Deny {
                    message,
                    interrupt: false,
                },
                // C001-T-046 applies `updates` to the session's layers.
                Outcome::Ask(context) => engine.answer(request, context).await.decision,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)] // test code (C001-T-018)

    use super::*;
    use crate::permission::dirs::DirForms;

    fn engine(cwd: &Path, rules: &[(RuleBehavior, &str)]) -> PermissionEngine {
        let mut set = RuleSet::new();
        for (behavior, text) in rules {
            set.add_text(Layer::Options, *behavior, text, &Diagnostics::disabled())
                .unwrap();
        }
        PermissionEngine::new(EngineConfig {
            rules: set,
            dirs: WorkingDirs::new(DirForms::of(cwd, cwd)),
            blocks: OutsideBlocks::default(),
            mode: Arc::new(ModeState::new(PermissionMode::Default, true)),
            cwd: cwd.to_path_buf(),
            home: None,
            shell_home: None,
            callback: None,
            diagnostics: Diagnostics::disabled(),
        })
    }

    fn project(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("oxigent-engine-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::canonicalize(dir).unwrap()
    }

    fn absolute_rule(tool: &str, path: &Path) -> String {
        let text = slash_text(path);
        let escaped =
            super::super::suggest::escape_pattern(text.strip_prefix('/').unwrap_or(&text));
        format!("{tool}(//{escaped})")
    }

    #[test]
    fn ask_rules_and_protected_paths_get_no_suggestion() {
        // C001-IF-011 §9 "Ask rules and protected paths" (CR-46, Q-askrulesuggest-01).
        let cwd = project("ask-rule");
        let a_txt = cwd.join("a.txt");
        let rule = absolute_rule("Read", &a_txt);
        let e = engine(&cwd, &[(RuleBehavior::Ask, &rule)]);
        let read = serde_json::json!({"file_path": a_txt.to_string_lossy()});
        let Outcome::Ask(context) = e.decide("Read", &read) else {
            panic!("ask")
        };
        assert!(matches!(&context.reason, AskReason::AskRule { rule: r } if r.to_string() == rule));
        assert!(context.suggestions.is_empty(), "{:?}", context.suggestions);
        assert!(context.blocked_path.is_none());

        let e = engine(&cwd, &[]);
        let write = serde_json::json!({"file_path": cwd.join(".git").join("config").to_string_lossy(),
                                       "content": "x"});
        let Outcome::Ask(context) = e.decide("Write", &write) else {
            panic!("ask")
        };
        assert!(matches!(context.reason, AskReason::ProtectedPath { .. }));
        assert!(context.suggestions.is_empty());

        // A Read outside the working directories with no rule still gets its suggestion.
        let outside = std::env::temp_dir().join("oxigent-engine-elsewhere.txt");
        let read = serde_json::json!({"file_path": outside.to_string_lossy()});
        let Outcome::Ask(context) = e.decide("Read", &read) else {
            panic!("ask")
        };
        assert!(matches!(
            context.reason,
            AskReason::OutsideWorkingDirectories { .. }
        ));
        assert_eq!(context.suggestions.len(), 1);
    }

    // ---- C001-T-133: suggestions that approve the same call (C001-IF-011 §9) ------------------

    /// A path as a Bash word: on Windows the Git Bash drive form (`/c/…`).
    fn bash_word(path: &Path) -> String {
        let text = slash_text(path);
        let mut chars = text.chars();
        match (cfg!(windows), chars.next(), chars.next()) {
            (true, Some(drive), Some(':')) => {
                format!("/{}{}", drive.to_ascii_lowercase(), chars.as_str())
            }
            _ => text,
        }
    }

    /// The working directory `<root>/work/proj` and the folder `<root>/out` outside it.
    fn cwd_and_outside(name: &str) -> (PathBuf, PathBuf) {
        let root = project(name);
        let cwd = root.join("work").join("proj");
        let out = root.join("out");
        std::fs::create_dir_all(&cwd).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        (cwd, out)
    }

    /// The rule texts suggested for `tool` with `input`, after checking that the call asks and
    /// that applying the suggestion approves the same call.
    fn accepted(e: &PermissionEngine, tool: &str, input: &Value) -> Vec<String> {
        let Outcome::Ask(context) = e.decide(tool, input) else {
            panic!("{input}: asks first")
        };
        assert_eq!(context.suggestions.len(), 1, "{input}: one update");
        let PermissionUpdateKind::AddRules { behavior, rules } = &context.suggestions[0].kind
        else {
            panic!("{input}: add rules")
        };
        assert_eq!(*behavior, RuleBehavior::Allow);
        assert_eq!(
            context.suggestions[0].destination,
            UpdateDestination::Session
        );
        let texts = rules.iter().map(ToString::to_string).collect();
        e.apply_updates(&context.suggestions);
        assert_eq!(
            e.decide(tool, input),
            Outcome::Allow,
            "{input}: the applied suggestion approves the same call"
        );
        texts
    }

    /// Whether `tool` with `input` asks with an empty suggestion list.
    fn asks_without_suggestion(e: &PermissionEngine, tool: &str, input: &Value) {
        let Outcome::Ask(context) = e.decide(tool, input) else {
            panic!("{input}: asks")
        };
        assert!(
            context.suggestions.is_empty(),
            "{input}: {:?}",
            context.suggestions
        );
    }

    fn bash(command: &str) -> Value {
        serde_json::json!({ "command": command })
    }

    #[test]
    fn bash_suggestions_name_the_targets_that_asked() {
        // D-012: redirection and `tee` targets get their Edit or Read rule.
        let (cwd, out) = cwd_and_outside("t133-targets");
        let x = out.join("x");
        let rules = accepted(
            &engine(&cwd, &[]),
            "Bash",
            &bash(&format!("make > {}", bash_word(&x))),
        );
        assert_eq!(
            rules.last().unwrap(),
            &absolute_rule("Edit", &x),
            "{rules:?}"
        );
        assert!(rules[0].starts_with("Bash(make"), "{rules:?}");
        assert_eq!(
            accepted(
                &engine(&cwd, &[]),
                "Bash",
                &bash(&format!("echo hi > {}", bash_word(&x)))
            ),
            [absolute_rule("Edit", &x)],
            "echo hi is read-only: no Bash rule"
        );
        let log = out.join("build.log");
        assert_eq!(
            accepted(
                &engine(&cwd, &[]),
                "Bash",
                &bash(&format!("cargo build | tee {}", bash_word(&log)))
            ),
            [
                "Bash(cargo build)".to_owned(),
                format!("Bash(tee {})", bash_word(&log)),
                absolute_rule("Edit", &log),
            ]
        );
        let input = out.join("in.txt");
        std::fs::write(&input, "i").unwrap();
        assert_eq!(
            accepted(
                &engine(&cwd, &[]),
                "Bash",
                &bash(&format!("cat < {}", bash_word(&input)))
            ),
            [absolute_rule("Read", &input)]
        );
        // A write inside the working directories in `acceptEdits` is approved by the mode: no
        // rule for it.
        let e = engine(&cwd, &[]);
        e.snapshot()
            .config
            .mode
            .set(PermissionMode::AcceptEdits)
            .unwrap();
        let rules = accepted(&e, "Bash", &bash("make > inside.txt"));
        assert_eq!(rules.len(), 1, "only the subcommand's rule: {rules:?}");
        assert!(rules[0].starts_with("Bash(make"), "{rules:?}");
    }

    #[test]
    fn bash_suggestions_for_leading_assignments_are_exact() {
        // D-013: a subcommand that keeps its assignments gets its whole text, matched exactly.
        let (cwd, _) = cwd_and_outside("t133-assign");
        assert_eq!(
            accepted(
                &engine(&cwd, &[]),
                "Bash",
                &bash("FOO=bar make && cargo build")
            ),
            ["Bash(FOO=bar make)", "Bash(cargo build)"]
        );
        assert_eq!(
            accepted(&engine(&cwd, &[]), "Bash", &bash("FOO=bar timeout 5 make")),
            ["Bash(FOO=bar timeout 5 make)"]
        );
        assert_eq!(
            accepted(&engine(&cwd, &[]), "Bash", &bash("FOO=bar")),
            ["Bash(FOO=bar)"]
        );
        let e = engine(&cwd, &[(RuleBehavior::Allow, "Bash(FOO=bar make)")]);
        assert_eq!(e.decide("Bash", &bash("FOO=bar make")), Outcome::Allow);
        assert!(matches!(
            e.decide("Bash", &bash("FOO=bar make release")),
            Outcome::Ask(_)
        ));
    }

    #[test]
    fn excluded_bash_calls_and_unwritable_rules_carry_no_suggestion() {
        let (cwd, out) = cwd_and_outside("t133-excluded");
        let e = engine(&cwd, &[]);
        for command in [
            "make > $OUT".to_owned(),
            "make > .git/config".to_owned(),
            "make \")\"".to_owned(),
            format!("make > '{}'", bash_word(&out.join("a(b"))),
            "echo 'unterminated".to_owned(),
        ] {
            asks_without_suggestion(&e, "Bash", &bash(&command));
        }
        let paren = out.join("a(b.txt");
        std::fs::write(&paren, "p").unwrap();
        asks_without_suggestion(
            &e,
            "Read",
            &serde_json::json!({"file_path": paren.to_string_lossy()}),
        );
    }

    #[test]
    fn brace_paths_are_escaped_and_balanced_parentheses_kept() {
        // D-020: the suggestion names `a{b}.txt` only, not `ab.txt`.
        let (cwd, out) = cwd_and_outside("t133-braces");
        let braces = out.join("a{b}.txt");
        let plain = out.join("ab.txt");
        let balanced = out.join("a(1).txt");
        for file in [&braces, &plain, &balanced] {
            std::fs::write(file, "x").unwrap();
        }
        let e = engine(&cwd, &[]);
        let read = |p: &Path| serde_json::json!({"file_path": p.to_string_lossy()});
        let rules = accepted(&e, "Read", &read(&braces));
        assert!(rules[0].ends_with(r"/a\{b\}.txt)"), "{rules:?}");
        assert!(
            matches!(e.decide("Read", &read(&plain)), Outcome::Ask(_)),
            "the rule does not reach ab.txt"
        );
        let rules = accepted(&e, "Read", &read(&balanced));
        assert!(rules[0].ends_with("/a(1).txt)"), "{rules:?}");
    }
}
