---
id: "C001-T-072"
title: "System prompt: custom, preset with append, environment block, base prompt and resume reuse"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-027, C001-T-048, C001-T-067]
implements: [C001-REQ-1101, C001-REQ-1102, C001-REQ-1103, C001-REQ-1104, C001-REQ-1105, C001-REQ-1106]
satisfies_ac: []
verified_by: [C001-TS-1101, C001-TS-1102, C001-TS-1103, C001-TS-1104, C001-TS-1105, C001-TS-1106, C001-TS-1107, C001-TS-1108, C001-TS-1109, C001-TS-1110, C001-TS-1111, C001-TS-1132]
components: [C001-COMP-009, C001-COMP-014]
risk_refs: [C001-RISK-008]
estimate: M
report: { commit: 6a990df, completed_at: 2026-12-04, notes: "prompt/system.rs (PromptConfig: custom, preset+append, base; configuration digest recorded as config_digest) and prompt/environment.rs (cwd, platform, OS version, Bash shell or no-shell line); prompts/base.md and preset.md written from scratch with version headers (base/1, preset/1), LF via .gitattributes, review log in prompts/README.md; resume reuses the recorded prompt only when the digest matches, else builds and records a new one; no git status snapshot (C001-REQ-1106 excludes it in CHG-001, though the task target listed it); golden and per-platform assembly tests in oxigent-core/tests/system_prompt.rs, scenarios through the mock API in oxigent-it/tests/system_prompt.rs (TS-1110 host row, TS-1132 as nogitbash_); workspace 1295 passed, clippy clean" }
---

# C001-T-072 — System prompt

## Intent

Build and record the system prompt: a custom string sent unchanged, the preset prompt with optional
appended text and the environment block, or the base prompt by default; a resumed session reuses
its recorded prompt. The preset and base texts are written from scratch, carry version identifiers
and are kept as golden files (C001-CON-07).

- **Interfaces:** C001-IF-001 §6; C001-IF-014 §3; C001-IF-009 (prompt snapshot record).
- **DoD:** C001-DOD-011, C001-DOD-036 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/prompt/system.rs` › prompt assembly and snapshot | Custom, preset, append, base |
| add | `crates/oxigent-core/src/prompt/environment.rs` › environment block | Working directory, platform, shell, date, git status via the process runner |
| add | `crates/oxigent-core/prompts/preset.md`, `base.md` › versioned texts | Version header; no text copied from Claude Code |
| add | `crates/oxigent-core/tests/system_prompt.rs` › golden tests | Every scenario |

## Preconditions

- C001-T-027, C001-T-048 and C001-T-067 done.

## Step outline (no production code)

1. Send a custom string byte for byte (C001-REQ-1101).
2. Send preset text, then appended text, then the environment block (C001-REQ-1102, C001-REQ-1103, C001-REQ-1106).
3. Default to the base prompt (C001-REQ-1104).
4. Record the snapshot in the transcript and reuse it on resume (C001-REQ-1105).
5. Write the prompt texts from scratch with version identifiers and a review note for C001-DOD-036.

## Verification

- `cargo test -p oxigent-core --test system_prompt`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-011)
- [ ] Prompt texts carry version identifiers
- [ ] Progress reported
