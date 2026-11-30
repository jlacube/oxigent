//! The permission engine (C001-COMP-005; C001-T-043): decides each tool call in the order of
//! C001-REQ-0715 and replaces the interim gate of C001-T-022.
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
//! as a Read or Edit call; the command's decision is the strictest of all (§4.6). Step 1a (spill
//! files, C001-REQ-0324) arrives with C001-T-054; WebFetch domain rules with C001-T-044.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{PermissionMode, PermissionRule, RuleBehavior};
use serde_json::Value;

use super::bash::matcher::{all_approved, approved_by_rules, restriction_matches};
use super::bash::readonly::read_only_operands;
use super::bash::redirect::{Access, FileAccess, file_accesses};
use super::bash::{Analysis, analyse};
use super::case_rule::case_rule_at;
use super::dirs::{OutsideBlocks, WorkingDirs, search_path};
use super::gate::{GateCallback, GateDecision, GateRequest, PermissionGate};
use super::mode::{AskResolution, ModeCall, ModeState, ask_resolution, mode_approves};
use super::path::{forms, from_git_bash, slash_text};
use super::pattern::{PathMatcher, PatternBase};
use super::protected::is_protected;
use super::rules::{RuleSet, param_matches};

/// What the engine needs to decide calls.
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
    /// The home directory, for `~/` patterns and `~` operands.
    pub home: Option<PathBuf>,
    /// The permission callback; `None` denies the ask outcome.
    pub callback: Option<GateCallback>,
}

/// The decision of the steps before the callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Run the call.
    Allow,
    /// Refuse the call, with the reason.
    Deny(String),
    /// The ask outcome, with why the call needs approval.
    Ask(String),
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

/// A Read or Edit rule with its compiled pattern.
struct PathRule {
    rule: PermissionRule,
    matcher: PathMatcher,
}

struct Compiled {
    /// Per behavior: Read rules, then Edit rules (the specifier forms).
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

/// The permission engine: the gate of dispatch.
#[derive(Clone)]
pub struct PermissionEngine {
    inner: Arc<Inner>,
}

struct Inner {
    config: EngineConfig,
    compiled: Compiled,
}

impl std::fmt::Debug for PermissionEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PermissionEngine")
            .field("cwd", &self.inner.config.cwd)
            .field("mode", &self.inner.config.mode.current())
            .finish_non_exhaustive()
    }
}

impl PermissionEngine {
    /// An engine over `config`; the path rules are compiled once.
    #[must_use]
    pub fn new(config: EngineConfig) -> Self {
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
        Self {
            inner: Arc::new(Inner { config, compiled }),
        }
    }

    /// Decides `tool_name` with `input` through steps 1 to 6, the ask outcome as a value. Reads
    /// the file system (path forms); call it off the async threads.
    #[must_use]
    pub fn decide(&self, tool_name: &str, input: &Value) -> Outcome {
        let inner = &self.inner;
        let mode = inner.config.mode.current();
        match tool_name {
            "Read" | "Write" | "Edit" | "Glob" | "Grep" => {
                let kind = match tool_name {
                    "Read" => FileKind::Read,
                    "Glob" | "Grep" => FileKind::Search,
                    _ => FileKind::Write,
                };
                let path = match kind {
                    FileKind::Search => {
                        search_path(input["path"].as_str().map(Path::new), &inner.config.cwd)
                    }
                    _ => match input["file_path"].as_str() {
                        Some(text) => PathBuf::from(native(text)),
                        None => return Outcome::Ask(format!("{tool_name} names no path")),
                    },
                };
                inner.file_call(tool_name, kind, &path, &mode)
            }
            "Bash" => match input["command"].as_str() {
                Some(command) => inner.bash_call(command, &mode),
                None => Outcome::Ask("Bash names no command".to_owned()),
            },
            _ => inner.other_call(tool_name, input, &mode),
        }
    }
}

/// On Windows, a Git Bash path `/c/dir` names `C:\dir` (C001-REQ-0525).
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

impl Inner {
    /// Bare rules of `behavior` that name `tool` (or `*`, outside allow rules).
    fn bare(&self, behavior: RuleBehavior, tool: &str) -> Option<PermissionRule> {
        self.config
            .rules
            .rules(behavior)
            .map(|(_, r)| r)
            .find(|r| r.specifier().is_none() && (r.tool_name() == tool || r.tool_name() == "*"))
            .cloned()
    }

    /// The first path rule of `rules` that matches.
    fn path_rule(
        rules: &[PathRule],
        test: impl Fn(&PathMatcher) -> bool,
    ) -> Option<&PermissionRule> {
        rules.iter().find(|r| test(&r.matcher)).map(|r| &r.rule)
    }

    /// Steps 1 to 6 for a Read, Glob, Grep, Write or Edit call on `path`, with the bare rules
    /// that name the tool.
    fn file_call(&self, tool: &str, kind: FileKind, path: &Path, mode: &PermissionMode) -> Outcome {
        if let Some(rule) = self.bare(RuleBehavior::Deny, tool) {
            return Outcome::Deny(denied_by(&rule));
        }
        let bare = Bare {
            ask: self.bare(RuleBehavior::Ask, tool),
            allow: self.bare_allow(tool),
        };
        self.file_access(kind, path, mode, &bare)
    }

    /// Whether a bare allow rule names `tool` (never `*`, C001-REQ-0720).
    fn bare_allow(&self, tool: &str) -> bool {
        self.config
            .rules
            .rules(RuleBehavior::Allow)
            .any(|(_, r)| r.specifier().is_none() && r.tool_name() == tool)
    }

    /// Steps 1 to 6 for one file access, with the bare rules of the calling tool (none for a Bash
    /// redirection or `tee` operand).
    fn file_access(
        &self,
        kind: FileKind,
        path: &Path,
        mode: &PermissionMode,
        bare: &Bare,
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
        // (2) Ask rules; protected writes unless bypassing.
        let ask = index(RuleBehavior::Ask);
        let ask_rules = if kind == FileKind::Write {
            &edit[ask]
        } else {
            &read[ask]
        };
        if let Some(rule) = Self::path_rule(ask_rules, restrict).or(bare.ask.as_ref()) {
            return Outcome::Ask(format!("the rule {rule} asks"));
        }
        let protected = kind == FileKind::Write && is_protected(&forms, case);
        let bypass = *mode == PermissionMode::BypassPermissions;
        if protected && !bypass {
            return Outcome::Ask(format!("{} is a protected path", forms.lexical()));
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
        if bare.allow
            || Self::path_rule(allow_rules, |m| m.matches_for_approval(&forms, case)).is_some()
        {
            return Outcome::Allow;
        }
        // (5) Built-in approval: reads inside the working directories.
        if kind != FileKind::Write && inside {
            return Outcome::Allow;
        }
        // (6) Ask.
        Outcome::Ask(if inside {
            format!("{} needs approval", forms.lexical())
        } else {
            format!("{} is outside the working directories", forms.lexical())
        })
    }

    /// Steps 1 to 6 for a Bash call: the command, then each file access; the strictest wins.
    fn bash_call(&self, command: &str, mode: &PermissionMode) -> Outcome {
        let analysis = analyse(command);
        let specs = |behavior: RuleBehavior| -> Vec<Option<String>> {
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
        };

        // (1) Deny on any subcommand, or on the whole text when unparseable.
        let deny = specs(RuleBehavior::Deny);
        if let Some(spec) = deny
            .iter()
            .find(|s| restriction_matches(&analysis, command, &spec_refs(std::slice::from_ref(*s))))
        {
            return Outcome::Deny(format!("denied by the rule {}", bash_rule(spec.as_deref())));
        }
        // File accesses of redirections and `tee`, each decided as a Read or Edit call.
        let mut files = Outcome::Allow;
        if let Analysis::Parsed(subs) = &analysis {
            for access in subs.iter().flat_map(file_accesses) {
                let outcome = match access {
                    FileAccess::Path { path, access } => {
                        let path = self.operand_path(&path);
                        let kinds: &[FileKind] = match access {
                            Access::Read => &[FileKind::Read],
                            Access::Write => &[FileKind::Write],
                            Access::ReadWrite => &[FileKind::Read, FileKind::Write],
                        };
                        kinds.iter().fold(Outcome::Allow, |acc, kind| {
                            acc.stricter(self.file_access(*kind, &path, mode, &Bare::default()))
                        })
                    }
                    FileAccess::Unresolvable { target } => {
                        if *mode == PermissionMode::BypassPermissions {
                            Outcome::Allow
                        } else {
                            Outcome::Ask(format!(
                                "the redirection target {target} cannot be resolved"
                            ))
                        }
                    }
                };
                files = files.stricter(outcome);
            }
        }
        if let Outcome::Deny(_) = files {
            return files;
        }
        // (2) Ask rules.
        let ask = specs(RuleBehavior::Ask);
        if let Some(spec) = ask
            .iter()
            .find(|s| restriction_matches(&analysis, command, &spec_refs(std::slice::from_ref(*s))))
        {
            return Outcome::Ask(format!("the rule {} asks", bash_rule(spec.as_deref())));
        }
        // (3) Mode; (4) allow rules and (5) the read-only set, per subcommand.
        let command_outcome = if mode_approves(mode, ModeCall::Other) {
            Outcome::Allow
        } else {
            let allow = specs(RuleBehavior::Allow);
            let allow = spec_refs(&allow);
            let approved = all_approved(&analysis, |sub| {
                approved_by_rules(sub, &allow)
                    || read_only_operands(sub)
                        .is_some_and(|paths| paths.iter().all(|p| self.operand_inside(p)))
            });
            if approved {
                Outcome::Allow
            } else if analysis == Analysis::Unparseable {
                Outcome::Ask("the command cannot be parsed".to_owned())
            } else {
                Outcome::Ask("the command needs approval".to_owned())
            }
        };
        command_outcome.stricter(files)
    }

    /// A Bash operand as a path: `~` is the home directory; relative to the primary working
    /// directory; Git Bash drive paths on Windows.
    fn operand_path(&self, operand: &str) -> PathBuf {
        let home = self.config.home.as_deref();
        if operand == "~"
            && let Some(home) = home
        {
            return home.to_path_buf();
        }
        if let (Some(rest), Some(home)) = (operand.strip_prefix("~/"), home) {
            return home.join(rest);
        }
        let path = PathBuf::from(native(operand));
        if path.is_absolute() {
            path
        } else {
            self.config.cwd.join(path)
        }
    }

    fn operand_inside(&self, operand: &str) -> bool {
        let path = self.operand_path(operand);
        let forms = forms(&path, &self.config.cwd);
        self.config.dirs.contains(&forms, case_rule_at(&path))
    }

    /// Steps 1 to 6 for any other tool: bare rules and `param:value` rules (C001-REQ-0724).
    fn other_call(&self, tool: &str, input: &Value, mode: &PermissionMode) -> Outcome {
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
                            // WebFetch domain rules: C001-T-044.
                            Some(_) if tool == "WebFetch" => false,
                            Some(_) => param_matches(r, input),
                        }
                })
                .cloned()
        };
        if let Some(rule) = matching(RuleBehavior::Deny) {
            return Outcome::Deny(denied_by(&rule));
        }
        if let Some(rule) = matching(RuleBehavior::Ask) {
            return Outcome::Ask(format!("the rule {rule} asks"));
        }
        if mode_approves(mode, ModeCall::Other) || self.bare_allow(tool) {
            return Outcome::Allow;
        }
        Outcome::Ask(format!("{tool} needs approval"))
    }
}

/// The bare rules that name the calling tool.
#[derive(Default)]
struct Bare {
    ask: Option<PermissionRule>,
    allow: bool,
}

fn spec_refs(specs: &[Option<String>]) -> Vec<Option<&str>> {
    specs.iter().map(Option::as_deref).collect()
}

fn denied_by(rule: &PermissionRule) -> String {
    format!("denied by the rule {rule}")
}

fn bash_rule(spec: Option<&str>) -> String {
    match spec {
        Some(spec) => format!("Bash({spec})"),
        None => "Bash".to_owned(),
    }
}

impl PermissionGate for PermissionEngine {
    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision> {
        let engine = self.clone();
        Box::pin(async move {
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
                Outcome::Ask(reason) => engine.ask(request, reason).await,
            }
        })
    }
}

impl PermissionEngine {
    /// The ask outcome: the callback, or a denial in `dontAsk` or without a callback.
    async fn ask(&self, request: GateRequest, reason: String) -> GateDecision {
        let config = &self.inner.config;
        let mode = config.mode.current();
        let tool = request.tool_name.clone();
        match (
            ask_resolution(&mode, config.callback.is_some()),
            &config.callback,
        ) {
            (AskResolution::Callback, Some(callback)) => match callback(request).await {
                Ok(decision) => decision,
                // A callback error never approves (C001-REQ-0756).
                Err(error) => GateDecision::Deny {
                    message: format!("the permission callback failed: {error}"),
                    interrupt: false,
                },
            },
            _ if mode == PermissionMode::DontAsk => GateDecision::Deny {
                message: format!(
                    "{tool} needs approval ({reason}), and the permission mode is dontAsk"
                ),
                interrupt: false,
            },
            _ => GateDecision::Deny {
                message: format!(
                    "{tool} needs approval ({reason}), and no permission callback is registered"
                ),
                interrupt: false,
            },
        }
    }
}
