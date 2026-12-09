---
id: "C001-T-072"
title: "System prompt: custom, preset with append, environment block, base prompt and resume reuse"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-027, C001-T-048, C001-T-067]
implements: [C001-REQ-1101, C001-REQ-1102, C001-REQ-1103, C001-REQ-1104, C001-REQ-1105, C001-REQ-1106, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115]
satisfies_ac: []
verified_by: [C001-TS-1101, C001-TS-1102, C001-TS-1103, C001-TS-1104, C001-TS-1105, C001-TS-1106, C001-TS-1107, C001-TS-1108, C001-TS-1109, C001-TS-1110, C001-TS-1111, C001-TS-1132, C001-TS-1138, C001-TS-1139, C001-TS-1140, C001-TS-1141, C001-TS-1142, C001-TC-125]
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
- **D-066 follow-up (open; Q-d066-01, 10-spec questions-log Round 57, "Route through the runner";
  mailbox cnd-0065, cnd-0067).** The C001-DOD-032 review found the OS-version lookup of
  `prompt/environment.rs` starting its process outside the process runner of C001-COMP-016. The
  fix is a follow-up on this done task, recorded as the fixes of cnd-0049 were (D-063 under
  C001-T-146): the four rows marked D-066 in the Targets, the C001-TS-1138 to C001-TS-1141 tests in
  C001-TC-125 (`60-test-plan.md` §4.10). fe20914 routes the lookup through the runner but starts a
  current-thread Tokio runtime of its own, which C001-CON-15 forbids, so the async row is still
  open. The task keeps status `done` and its report until the implementer reports the fix (commits
  and a green `ci` run); the rows then name their commits. C001-T-146 (the runner's console flag)
  is done, so the follow-up needs no new edge.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/prompt/system.rs` › prompt assembly and snapshot | Custom, preset, append, base |
| add | `crates/oxigent-core/src/prompt/environment.rs` › environment block | Working directory, platform, shell, date, git status via the process runner |
| add | `crates/oxigent-core/prompts/preset.md`, `base.md` › versioned texts | Version header; no text copied from Claude Code |
| add | `crates/oxigent-core/tests/system_prompt.rs` › golden tests | Every scenario |
| modify | `crates/oxigent-core/src/prompt/environment.rs` › `version_command`, `os_version` (D-066) | The lookup's program starts only through the `run` of C001-COMP-016's process runner (`crates/oxigent-core/src/process/runner.rs`), with the settings of C001-IF-012 §9 "Console on Windows", item 7: `cmd /C ver` on Windows, `sw_vers -productVersion` on macOS, started directly and not through a shell; the host process environment without the session's `env` overlay; the system temporary directory as working directory; the time limit `VERSION_LIMIT` (10 s), after which the runner stops the lookup with its tree. Linux reads the version file and starts no process. No process start in the module outside the runner (C001-REQ-1113). A failed start, a non-zero exit status, an output of white space only, a run stopped at the time limit or an unreadable Linux version file gives `unknown` (C001-REQ-1114). The lookup runs at most once per process; every later block of the process states the value read then, `unknown` included. Routed in fe20914 |
| modify | `crates/oxigent-core/src/prompt/environment.rs` › `os_version`, and the facade's session start that builds the environment block (`crates/oxigent/src/start.rs`, `client.rs` › `Client::connect`, `query.rs` › the start of `query()`) (D-066; C001-CON-15) | The lookup is async and is awaited on the session's runtime before the block is built, only when the preset prompt is used; the once-per-process cache is an async once-cell, so a second session waits for the first lookup instead of starting its own. No library crate creates a Tokio runtime or a thread of its own for it, and no runtime thread blocks on it (C001-CON-15; architecture §6.2, the D-066 entry's open point). Replaces the own thread and current-thread runtime of fe20914. The public signatures of `query()` and `Client::connect` do not change; a start error still arrives as the first item of the query stream or as the error returned by connecting (C001-IF-001) |
| modify | `crates/oxigent-core/Cargo.toml` › `[features]`; `crates/oxigent-core/src/prompt/environment.rs` › the lookup seam; `crates/oxigent-it/Cargo.toml` › `[dev-dependencies]` (D-066) | The lookup seam of the CAP-11 test setup ("The lookup seam"; the plan decides its form): a non-default cargo feature of `oxigent-core`, used as `test-connector` is (C001-ADR-009 point 6; `60-test-plan.md` §3): enabled only from the `[dev-dependencies]` of `oxigent-it`, never in a release build. Under the feature, a test process sets, before its first environment block, replacements for the lookup's program, its arguments, its time limit and the Linux version-file path; any value not set keeps its release value. The replaced lookup still goes through the runner with the item 7 settings. A call after the process's lookup has run is refused with an error, so a test cannot pass on a stale value. Without the feature the seam does not exist (C001-TS-1138 to C001-TS-1141) |
| add | `crates/oxigent-it/tests/os_version.rs` (D-066); module-level tests in `crates/oxigent-core/src/prompt/environment.rs` | C001-TC-125: C001-TS-1138 (`#[cfg(windows)]`), C001-TS-1139 and C001-TS-1141 (`#[cfg(any(windows, target_os = "macos"))]`), C001-TS-1140 (`#[cfg(target_os = "linux")]`), one test function per example row; each builds its first environment block in a test process of its own (`60-test-plan.md` §4.10). Module level: no process start in the module outside the runner and no `Runtime::new` or `runtime::Builder` in it; the lookup awaited on a current-thread runtime that the test owns returns the version |

## Preconditions

- C001-T-027, C001-T-048 and C001-T-067 done.

## Step outline (no production code)

1. Send a custom string byte for byte (C001-REQ-1101).
2. Send preset text, then appended text, then the environment block (C001-REQ-1102, C001-REQ-1103, C001-REQ-1106).
3. Default to the base prompt (C001-REQ-1104).
4. Record the snapshot in the transcript and reuse it on resume (C001-REQ-1105).
5. Write the prompt texts from scratch with version identifiers and a review note for C001-DOD-036.
6. D-066 follow-up: write the C001-TC-125 tests and the module-level checks first; make the lookup
   async on the session's runtime through the runner, with the lookup seam (C001-REQ-1113,
   C001-REQ-1114, C001-CON-15); run the existing system-prompt and compaction-rebuild tests on the
   three platforms.

## Verification

- `cargo test -p oxigent-core --test system_prompt`
- D-066: `cargo test -p oxigent-it --test os_version`, `cargo test -p oxigent-core environment`, and a green `ci` run on the fix commit

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-011)
- [ ] Prompt texts carry version identifiers
- [ ] D-066: C001-TS-1138 to C001-TS-1141 pass on their platforms; no runtime or thread of its own for the lookup (C001-CON-15); the report names the fix commits and the green `ci` run
- [ ] Progress reported
