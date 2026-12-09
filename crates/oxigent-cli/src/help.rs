//! Help and version text (C001-T-078; C001-ADR-007 rule 4), written by hand from C001-IF-004
//! "Synopsis". A test compares [`HELP`] with the synopsis lines, so the two cannot drift apart.

/// The usage line of the help text and of every ERR-CLI-001 message.
pub const USAGE: &str = "Usage: oxigent [OPTIONS] [PROMPT]";

/// The `--help` text, written to standard output.
pub const HELP: &str = "\
Usage: oxigent [OPTIONS] [PROMPT]

  -o, --output-format <FORMAT>        text (default) | json | jsonl
  -m, --model <MODEL>                 model alias or ID
      --permission-mode <MODE>        default | acceptEdits | dontAsk | bypassPermissions
      --allow-bypass-permissions      bypass opt-in; required with --permission-mode bypassPermissions
      --allowed-tools <RULE>          allow rule; repeatable, one rule per occurrence
      --disallowed-tools <RULE>       deny rule; repeatable, one rule per occurrence
      --max-turns <N>                 model requests per turn, N >= 1
  -C, --cwd <DIR>                     working directory of the session
  -c, --continue                      continue the most recent session of the working directory
  -r, --resume <SESSION_ID>           resume the session with this ID
      --list-sessions                 list the sessions of the working directory, newest first, and exit
  -i, --interactive                   keep a line-based conversation open after PROMPT
  -h, --help                          print help and exit 0
  -V, --version                       print \"oxigent <version>\" and exit 0

Environment:
  ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, ANTHROPIC_BASE_URL   read by the SDK (C001-REQ-0203, C001-REQ-0204)
  HTTPS_PROXY, HTTP_PROXY, NO_PROXY                             read by the SDK: model requests always, WebFetch page requests only with the opt-in (C001-IF-014 §2, C001-IF-012 §10)
  OXIGENT_GIT_BASH_PATH                                         Git Bash path on Windows, when non-empty (C001-REQ-1241)
  OXIGENT_WEBFETCH_PROXY                                        WebFetch proxy opt-in, when non-empty (C001-REQ-1247)
";

/// The `--version` text: `oxigent <version>` and a line feed.
pub fn version() -> String {
    format!("oxigent {}\n", env!("CARGO_PKG_VERSION"))
}
