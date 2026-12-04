---
id: "C001-T-073"
title: "Project context: CLAUDE.md loading, ordering, comment stripping and subdirectories"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-034, C001-T-055, C001-T-072]
implements: [C001-REQ-1107, C001-REQ-1108, C001-REQ-1109, C001-REQ-1110, C001-REQ-1111, C001-REQ-1112]
satisfies_ac: []
verified_by: [C001-TS-1112, C001-TS-1113, C001-TS-1114, C001-TS-1115, C001-TS-1116, C001-TS-1117, C001-TS-1118, C001-TS-1119, C001-TS-1120, C001-TS-1121, C001-TS-1122, C001-TS-1123, C001-TS-1124, C001-TS-1125, C001-TS-1126, C001-TS-1127, C001-TS-1128, C001-TS-1129, C001-TS-1130, C001-TS-1131, C001-TS-1133, C001-TS-1134, C001-TS-1135]
components: [C001-COMP-009]
risk_refs: []
estimate: L
report: { commit: 724195f, completed_at: 2026-12-04, notes: "prompt/context.rs ContextLoader: user memory file then root-to-cwd CLAUDE.md, .claude/CLAUDE.md, CLAUDE.local.md per enabled source; delivered through the request builder's project_context slot ahead of the first prompt; block-comment stripping per CommonMark rules; on-demand subdirectory context added as a context block to the tool-results message after successful Read/Write/Edit calls (session-level hook instead of a Read-tool hook, so all three file tools trigger it); <home>/.claude/CLAUDE.md excluded by canonical comparison; unreadable or non-UTF-8 files warn context.file_unreadable; home, policy and comment scenarios at loader level in oxigent-core/tests/project_context.rs with a crafted home (TS-1115 root and TS-1129 policy paths checked structurally on the loader's file list, not by writing system paths), request-level scenarios in oxigent-it/tests/project_context.rs; workspace 1324 passed, clippy clean" }
---

# C001-T-073 — Project context

## Intent

Load the project context at session start from the user memory file and the CLAUDE.md files of the
enabled sources, in the documented order, deliver it in the conversation, strip block-level HTML
comments, load subdirectory context on demand when a tool first touches that directory, never read
Claude Code's user-level or managed-policy CLAUDE.md, and skip an unreadable file with a warning.

- **Interfaces:** C001-IF-010 §8; C001-IF-001 §6.
- **Oracle:** C001-TS-1136 and C001-TS-1137 run in C001-T-096.
- **Scenarios of C001-TC-074 from earlier tasks (`60-test-plan.md` §8 and §11 item 39, critic CR-12 and CR-14):** C001-TS-02054 (from C001-T-014, project context as a cached prefix against `mock-api`), C001-TS-0758 (from C001-T-041, a CLAUDE.md file in an added directory) and C001-TS-0808 (from C001-T-031, own files with a transcript and CLAUDE.md files) need this task's loader. With them this task would hold 26 scenarios, above the L cap, so they run in C001-T-124 as an extension of C001-TC-074, after this task.
- **DoD:** C001-DOD-011, C001-DOD-024 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/prompt/context.rs` › `ProjectContext` loader | Order, comment stripping, on-demand subdirectories |
| modify | `crates/oxigent-tools/src/read/mod.rs` › directory-touch hook | Signals the first access to a subdirectory |
| add | `crates/oxigent-core/tests/project_context.rs` › tests | Every scenario |

## Preconditions

- C001-T-034, C001-T-055 and C001-T-072 done.

## Step outline (no production code)

1. Collect files per C001-IF-010 §8 for the enabled sources, in order (C001-REQ-1107); never open Claude Code's user-level or policy files (C001-REQ-1111).
2. Deliver the context as the first user content of the conversation (C001-REQ-1108).
3. Strip block-level HTML comments, leaving inline and code-block comments (C001-REQ-1109).
4. Load subdirectory context once on first touch (C001-REQ-1110).
5. Skip unreadable or malformed files with a warning (C001-REQ-1112).

## Verification

- `cargo test -p oxigent-core --test project_context`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-011)
- [ ] Progress reported
