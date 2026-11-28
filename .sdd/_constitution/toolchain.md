---
id: toolchain
artifact: toolchain
change: none
phase: constitution
status: draft
---

# Toolchain record

Recorded 2026-11-28 by `/architect:init` (gate G0). Repository has no commits and no tracked files (no code), so no baseline survey and no living-spec stubs were written.

| Tool | Detected | Version | Path or endpoint | Fallback in use |
|---|---|---|---|---|
| node | yes | v22.13.0 | on PATH | n/a |
| git | yes | 2.45.1.windows.1 | on PATH | n/a |
| Claude Code | yes | 2.1.332 | on PATH | n/a |
| ripwire | no | n/a (`ripwire --version`: command not found, exit 127) | n/a | serena → lsp → grep |
| Serena | yes | 1.7.0 (`serena --version`; tools load as deferred MCP tools) | `mcp__plugin_architect_serena__*` | n/a |
| ast-grep | yes | 0.42.3 | on PATH | n/a (syntactic-shape search enabled) |
| uv | yes | 0.13.6 | on PATH | n/a |
| Context7 | yes (researcher probe: `context7: ok`) | n/a | https://mcp.context7.com/mcp | n/a |
| DeepWiki | yes (researcher probe: `deepwiki: ok`) | n/a | https://mcp.deepwiki.com/mcp | n/a |

## Language toolchain

| Tool | Detected | Version | Note |
|---|---|---|---|
| cargo | unknown | not probed (command not allowed) | Bash allowlist denies `cargo --version` (GUARD-BASH-001) |
| rustc | unknown | not probed (command not allowed) | Bash allowlist denies `rustc --version` (GUARD-BASH-001) |

## Notes

- Layer ladder for code discovery in this repository: ripwire absent, so Serena first, then LSP, then grep/glob; ast-grep for syntactic shapes.
- `git rev-parse HEAD` fails (no commits yet); evidence entries must record `commit: none (no commits)` until the first commit.
- Re-run `/architect:doctor` after the first Rust code is committed to refresh this record and confirm Serena and LSP (rust-analyzer) coverage for Rust.
