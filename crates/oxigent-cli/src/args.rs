//! The parse step (C001-T-078, C001-ADR-007 rule 2): a pure function from the command-line
//! arguments to [`Command`] or a [`UsageError`], with no I/O and no SDK call.
//!
//! Flags, values and exit codes follow C001-IF-004 "Synopsis", "Rule values" and "Exit codes";
//! the messages follow clap's layout (C001-ADR-007 rule 3) and errors.md §4.

use std::ffi::OsString;
use std::path::PathBuf;

use oxigent_protocol::{PermissionMode, PermissionRule};

use crate::escape::StderrText;
use crate::help::USAGE;

/// Output format of results on standard output (`--output-format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// The result text of each turn (default).
    #[default]
    Text,
    /// One JSON result object per turn (C001-IF-005).
    Json,
    /// Every message of the run as JSON Lines (C001-IF-006).
    Jsonl,
}

/// The parsed command line of a run. Every value is the flag's value unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliArgs {
    /// `--output-format`.
    pub output_format: OutputFormat,
    /// `--model`.
    pub model: Option<String>,
    /// `--permission-mode`.
    pub permission_mode: Option<PermissionMode>,
    /// `--allow-bypass-permissions`.
    pub allow_bypass_permissions: bool,
    /// `--allowed-tools`, in order; an allow rule with `*` in its tool-name part is passed on
    /// unparsed (C001-IF-004 "Rule values").
    pub allowed_tools: Vec<String>,
    /// `--disallowed-tools`, in order.
    pub disallowed_tools: Vec<String>,
    /// `--max-turns`, at least 1.
    pub max_turns: Option<u32>,
    /// `--cwd`.
    pub cwd: Option<PathBuf>,
    /// `--continue`.
    pub continue_session: bool,
    /// `--resume`, passed to the SDK unchanged.
    pub resume: Option<String>,
    /// `--interactive`.
    pub interactive: bool,
    /// `--list-sessions` (C001-T-142): list the sessions of the working directory and exit.
    pub list_sessions: bool,
    /// The prompt argument.
    pub prompt: Option<String>,
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// A run with these arguments.
    Run(CliArgs),
    /// `-h` / `--help`: print the help text and exit 0.
    Help,
    /// `-V` / `--version`: print the version and exit 0.
    Version,
}

/// Extra text of an invalid-value error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    /// The accepted values, listed as clap does.
    Possible(&'static [&'static str]),
    /// Why the value is invalid.
    Reason(String),
}

/// A usage error: exit code 2 before any SDK call. Holds the ERR-CLI code (see
/// [`UsageError::code`]) and the offending values as data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageError {
    /// ERR-CLI-001: an unknown flag or a surplus argument.
    UnexpectedArgument {
        /// The argument as given.
        argument: String,
    },
    /// ERR-CLI-001: a flag without its value.
    MissingValue {
        /// The flag with its value name, for example `--model <MODEL>`.
        flag: &'static str,
    },
    /// ERR-CLI-001: an invalid flag value or rule.
    InvalidValue {
        /// The flag with its value name.
        flag: &'static str,
        /// The value as given.
        value: String,
        /// Accepted values or the reason.
        detail: Detail,
    },
    /// ERR-CLI-001: an argument that is not valid UTF-8.
    InvalidUtf8 {
        /// The flag whose value it is, if any.
        flag: Option<&'static str>,
    },
    /// ERR-CLI-001: a flag given twice that takes one value.
    Repeated {
        /// The flag.
        flag: &'static str,
    },
    /// ERR-CLI-001: two flags that exclude each other (`--continue` with `--resume`).
    Conflict {
        /// The flag given second.
        flag: &'static str,
        /// The flag it conflicts with.
        other: &'static str,
    },
    /// ERR-CLI-001: a value attached to a flag that takes none (`--continue=yes`).
    UnexpectedValue {
        /// The flag.
        flag: &'static str,
        /// The value as given.
        value: String,
    },
    /// ERR-CLI-002: `--permission-mode bypassPermissions` without `--allow-bypass-permissions`.
    BypassWithoutOptIn,
    /// ERR-CLI-005: the prompt argument is empty or white space only.
    EmptyPrompt,
    /// ERR-CLI-005: no prompt argument while standard input is not a terminal and holds no text.
    NoPromptOnStdin,
    /// ERR-CLI-005: `--interactive` while standard input is not a terminal.
    InteractiveNeedsTerminal,
}

const OUTPUT_FORMAT: &str = "--output-format <FORMAT>";
const MODEL: &str = "--model <MODEL>";
const PERMISSION_MODE: &str = "--permission-mode <MODE>";
const ALLOW_BYPASS: &str = "--allow-bypass-permissions";
const ALLOWED_TOOLS: &str = "--allowed-tools <RULE>";
const DISALLOWED_TOOLS: &str = "--disallowed-tools <RULE>";
const MAX_TURNS: &str = "--max-turns <N>";
/// The working-directory flag with its value name, for the directory check after parsing.
pub const CWD: &str = "--cwd <DIR>";
const CONTINUE: &str = "--continue";
const RESUME: &str = "--resume <SESSION_ID>";
const INTERACTIVE: &str = "--interactive";
const LIST_SESSIONS: &str = "--list-sessions";
/// The prompt argument as the usage line names it.
const PROMPT: &str = "[PROMPT]";

const FORMATS: &[&str] = &["text", "json", "jsonl"];
const MODES: &[&str] = &["default", "acceptEdits", "dontAsk", "bypassPermissions"];

impl UsageError {
    /// The ERR-CLI code of errors.md §4.
    #[allow(
        dead_code,
        reason = "the binary prints the message only; tests check the code"
    )]
    pub fn code(&self) -> &'static str {
        match self {
            Self::BypassWithoutOptIn => "ERR-CLI-002",
            Self::EmptyPrompt | Self::NoPromptOnStdin | Self::InteractiveNeedsTerminal => {
                "ERR-CLI-005"
            }
            _ => "ERR-CLI-001",
        }
    }

    /// The text written to standard error, as a string (see [`UsageError::text`]).
    #[allow(
        dead_code,
        reason = "the binary writes text(); tests compare the string"
    )]
    pub fn message(&self) -> String {
        self.text().as_str().to_owned()
    }

    /// The text written to standard error, ending with a line feed: fixed texts and flag names
    /// as they are, the user's values escaped (C001-IF-004 "Escaping of untrusted text").
    pub fn text(&self) -> StderrText {
        let fixed = StderrText::fixed;
        let mut t = match self {
            Self::BypassWithoutOptIn => {
                return fixed("error: bypassPermissions needs --allow-bypass-permissions\n");
            }
            Self::EmptyPrompt => return fixed("error: the prompt is empty\n"),
            Self::NoPromptOnStdin => {
                return fixed("error: no prompt given and standard input holds no text\n");
            }
            Self::InteractiveNeedsTerminal => {
                return fixed("error: --interactive needs a terminal on standard input\n");
            }
            _ => fixed("error: "),
        };
        match self {
            Self::UnexpectedArgument { argument } => {
                t.push_fixed("unexpected argument '");
                t.push_value(argument);
                t.push_fixed("' found");
            }
            Self::MissingValue { flag } => {
                t.push_fixed("a value is required for '");
                t.push_fixed(flag);
                t.push_fixed("' but none was supplied");
            }
            Self::InvalidValue {
                flag,
                value,
                detail,
            } => {
                t.push_fixed("invalid value '");
                t.push_value(value);
                t.push_fixed("' for '");
                t.push_fixed(flag);
                t.push_fixed("'");
                match detail {
                    Detail::Possible(values) => {
                        t.push_fixed("\n  [possible values: ");
                        for (i, v) in values.iter().enumerate() {
                            if i > 0 {
                                t.push_fixed(", ");
                            }
                            t.push_fixed(v);
                        }
                        t.push_fixed("]");
                    }
                    Detail::Reason(reason) => {
                        t.push_fixed(": ");
                        t.push_value(reason);
                    }
                }
            }
            Self::InvalidUtf8 { flag: None } => {
                t.push_fixed("invalid UTF-8 was detected in one or more arguments");
            }
            Self::InvalidUtf8 { flag: Some(flag) } => {
                t.push_fixed("invalid UTF-8 was detected in the value of '");
                t.push_fixed(flag);
                t.push_fixed("'");
            }
            Self::Repeated { flag } => {
                t.push_fixed("the argument '");
                t.push_fixed(flag);
                t.push_fixed("' cannot be used multiple times");
            }
            Self::Conflict { flag, other } => {
                t.push_fixed("the argument '");
                t.push_fixed(flag);
                t.push_fixed("' cannot be used with '");
                t.push_fixed(other);
                t.push_fixed("'");
            }
            Self::UnexpectedValue { flag, value } => {
                t.push_fixed("unexpected value '");
                t.push_value(value);
                t.push_fixed("' for '");
                t.push_fixed(flag);
                t.push_fixed("' found; no more were expected");
            }
            Self::BypassWithoutOptIn
            | Self::EmptyPrompt
            | Self::NoPromptOnStdin
            | Self::InteractiveNeedsTerminal => {}
        }
        t.push_fixed("\n\n");
        t.push_fixed(USAGE);
        t.push_fixed("\n\nFor more information, try '--help'.\n");
        t
    }
}

/// The C001-IF-011 §2 star check on the trimmed text: `*` in the tool-name part (the text
/// before the first `(`, or the whole text without one).
fn star_in_tool_name(value: &str) -> bool {
    let text = value.trim();
    text.split('(').next().unwrap_or(text).contains('*')
}

fn check_rule(flag: &'static str, value: &str) -> Result<(), UsageError> {
    if flag == ALLOWED_TOOLS && star_in_tool_name(value) {
        return Ok(());
    }
    value
        .parse::<PermissionRule>()
        .map(|_| ())
        .map_err(|e| UsageError::InvalidValue {
            flag,
            value: value.to_owned(),
            detail: Detail::Reason(e.reason),
        })
}

fn permission_mode(value: &str) -> Option<PermissionMode> {
    match value {
        "default" => Some(PermissionMode::Default),
        "acceptEdits" => Some(PermissionMode::AcceptEdits),
        "dontAsk" => Some(PermissionMode::DontAsk),
        "bypassPermissions" => Some(PermissionMode::BypassPermissions),
        _ => None,
    }
}

fn max_turns(value: &str) -> Result<u32, String> {
    match value.parse::<u32>() {
        Ok(0) => Err(format!("0 is not in 1..={}", u32::MAX)),
        Ok(n) => Ok(n),
        Err(e) => Err(e.to_string()),
    }
}

fn set<T>(slot: &mut Option<T>, flag: &'static str, value: T) -> Result<(), UsageError> {
    if slot.is_some() {
        return Err(UsageError::Repeated { flag });
    }
    *slot = Some(value);
    Ok(())
}

fn set_flag(slot: &mut bool, flag: &'static str) -> Result<(), UsageError> {
    if *slot {
        return Err(UsageError::Repeated { flag });
    }
    *slot = true;
    Ok(())
}

fn lexopt_error(error: lexopt::Error, flag: Option<&'static str>) -> UsageError {
    match error {
        lexopt::Error::MissingValue { .. } => UsageError::MissingValue {
            flag: flag.unwrap_or("?"),
        },
        lexopt::Error::UnexpectedOption(option) => {
            UsageError::UnexpectedArgument { argument: option }
        }
        lexopt::Error::UnexpectedArgument(argument) => UsageError::UnexpectedArgument {
            argument: argument.to_string_lossy().into_owned(),
        },
        lexopt::Error::UnexpectedValue { option, value } => UsageError::UnexpectedValue {
            flag: flag_name(&option),
            value: value.to_string_lossy().into_owned(),
        },
        lexopt::Error::NonUnicodeValue(_) => UsageError::InvalidUtf8 { flag },
        other => UsageError::UnexpectedArgument {
            argument: other.to_string(),
        },
    }
}

/// The display name of a value-less flag as lexopt reports it (`--continue`, `-c`).
fn flag_name(option: &str) -> &'static str {
    match option {
        "--continue" | "-c" => CONTINUE,
        "--interactive" | "-i" => INTERACTIVE,
        "--list-sessions" => LIST_SESSIONS,
        "--allow-bypass-permissions" => ALLOW_BYPASS,
        "--help" | "-h" => "--help",
        "--version" | "-V" => "--version",
        _ => "?",
    }
}

/// Parses the arguments after the program name.
pub fn parse<I>(args: I) -> Result<Command, UsageError>
where
    I: IntoIterator,
    I::Item: Into<OsString>,
{
    use lexopt::Arg::{Long, Short, Value};

    let mut parser = lexopt::Parser::from_args(args);
    let mut a = CliArgs::default();
    let mut format: Option<OutputFormat> = None;
    let mut seen_bypass = false;

    loop {
        let arg = match parser.next() {
            Ok(Some(arg)) => arg,
            Ok(None) => break,
            Err(e) => return Err(lexopt_error(e, None)),
        };
        // The flag that takes a value, if this argument is one.
        let flag = match &arg {
            Short('o') | Long("output-format") => Some(OUTPUT_FORMAT),
            Short('m') | Long("model") => Some(MODEL),
            Long("permission-mode") => Some(PERMISSION_MODE),
            Long("allowed-tools") => Some(ALLOWED_TOOLS),
            Long("disallowed-tools") => Some(DISALLOWED_TOOLS),
            Long("max-turns") => Some(MAX_TURNS),
            Short('C') | Long("cwd") => Some(CWD),
            Short('r') | Long("resume") => Some(RESUME),
            _ => None,
        };
        if let Some(flag) = flag {
            let value = parser
                .value()
                .map_err(|e| lexopt_error(e, Some(flag)))?
                .into_string()
                .map_err(|_| UsageError::InvalidUtf8 { flag: Some(flag) })?;
            let invalid = |detail| UsageError::InvalidValue {
                flag,
                value: value.clone(),
                detail,
            };
            match flag {
                OUTPUT_FORMAT => {
                    let f = match value.as_str() {
                        "text" => OutputFormat::Text,
                        "json" => OutputFormat::Json,
                        "jsonl" => OutputFormat::Jsonl,
                        _ => return Err(invalid(Detail::Possible(FORMATS))),
                    };
                    set(&mut format, flag, f)?;
                }
                MODEL => set(&mut a.model, flag, value)?,
                PERMISSION_MODE => {
                    let mode =
                        permission_mode(&value).ok_or_else(|| invalid(Detail::Possible(MODES)))?;
                    set(&mut a.permission_mode, flag, mode)?;
                }
                ALLOWED_TOOLS => {
                    check_rule(flag, &value)?;
                    a.allowed_tools.push(value);
                }
                DISALLOWED_TOOLS => {
                    check_rule(flag, &value)?;
                    a.disallowed_tools.push(value);
                }
                MAX_TURNS => {
                    let n = max_turns(&value).map_err(|r| invalid(Detail::Reason(r)))?;
                    set(&mut a.max_turns, flag, n)?;
                }
                CWD => set(&mut a.cwd, flag, PathBuf::from(value))?,
                _ => {
                    if a.continue_session {
                        return Err(UsageError::Conflict {
                            flag: RESUME,
                            other: CONTINUE,
                        });
                    }
                    set(&mut a.resume, flag, value)?;
                }
            }
            continue;
        }
        match arg {
            Short('h') | Long("help") => return Ok(Command::Help),
            Short('V') | Long("version") => return Ok(Command::Version),
            Long("allow-bypass-permissions") => set_flag(&mut seen_bypass, ALLOW_BYPASS)?,
            Short('c') | Long("continue") => {
                if a.resume.is_some() {
                    return Err(UsageError::Conflict {
                        flag: CONTINUE,
                        other: RESUME,
                    });
                }
                set_flag(&mut a.continue_session, CONTINUE)?;
            }
            Short('i') | Long("interactive") => set_flag(&mut a.interactive, INTERACTIVE)?,
            Long("list-sessions") => set_flag(&mut a.list_sessions, LIST_SESSIONS)?,
            Value(value) => {
                if a.prompt.is_some() {
                    return Err(UsageError::UnexpectedArgument {
                        argument: value.to_string_lossy().into_owned(),
                    });
                }
                let prompt = value
                    .into_string()
                    .map_err(|_| UsageError::InvalidUtf8 { flag: None })?;
                a.prompt = Some(prompt);
            }
            Short(c) => {
                return Err(UsageError::UnexpectedArgument {
                    argument: format!("-{c}"),
                });
            }
            Long(name) => {
                return Err(UsageError::UnexpectedArgument {
                    argument: format!("--{name}"),
                });
            }
        }
    }

    a.output_format = format.unwrap_or_default();
    a.allow_bypass_permissions = seen_bypass;
    // C001-IF-004 "Session list" item 1: the conflicts of the Synopsis come first, an empty
    // prompt included, then the other value checks.
    if a.list_sessions {
        let other = if a.prompt.is_some() {
            Some(PROMPT)
        } else if a.continue_session {
            Some(CONTINUE)
        } else if a.resume.is_some() {
            Some(RESUME)
        } else if a.interactive {
            Some(INTERACTIVE)
        } else {
            None
        };
        if let Some(other) = other {
            return Err(UsageError::Conflict {
                flag: LIST_SESSIONS,
                other,
            });
        }
    }
    if a.permission_mode == Some(PermissionMode::BypassPermissions) && !seen_bypass {
        return Err(UsageError::BypassWithoutOptIn);
    }
    if a.prompt.as_deref().is_some_and(|p| p.trim().is_empty()) {
        return Err(UsageError::EmptyPrompt);
    }
    Ok(Command::Run(a))
}
