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
components: [C001-COMP-009, C001-COMP-014, C001-COMP-016]
risk_refs: [C001-RISK-008, C001-RISK-005]
estimate: L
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
  mailbox cnd-0065, cnd-0067 to cnd-0070).** The C001-DOD-032 review of C001-T-099 found the
  OS-version lookup of `prompt/environment.rs` starting its process outside the process runner of
  C001-COMP-016. The spec revision approved at G2 on 2026-12-09 (e4173e5) adds C001-REQ-1113 (off
  the console, through the runner), C001-REQ-1114 (`unknown` when the lookup gives no version) and
  C001-REQ-1115 (the first completed lookup serves the whole process), with C001-IF-012 §9
  "Console on Windows", item 7, and C001-TS-1138 to C001-TS-1142. The fix is a follow-up on this
  done task, recorded as the fixes of cnd-0049 were (D-063 under C001-T-146): the rows marked
  D-066 in the Targets, tested by C001-TC-125 (`60-test-plan.md` §4.10).
  - **Built so far:** fe20914 routes the lookup through the runner, but on an own thread with a
    current-thread Tokio runtime, which C001-CON-15 forbids, and with `cmd /C ver`.
  - **Rework (cnd-0068, decided under the standing approval):** the lookup becomes async on the
    caller's runtime with a once-per-process async cell; the session start awaits it; the public
    signatures of `query()` and `Client::connect` stay. One visible change follows: the first poll
    of a `query()` stream now returns Pending, and a start error still arrives as the stream's
    first item. The conductor accepted it under the standing approval (cnd-0068); P-01 confirms
    it with the G3 approval of this touch-up (`10-strategy.md` §4.12). No public signature and no
    spec statement changes; it is named in `CHANGELOG.md` [Unreleased].
  - **Done-check (C001-CON-15):** the lookup has no runtime and no thread of its own; a module
    test owns a current-thread runtime and awaits the lookup on it.
  - **Status:** the task keeps `done` and its report until the implementer reports the fix
    (commits and a green `ci` run), as for D-063; the rows then name their commits. C001-T-146
    (the runner's console flag) is done, so the follow-up needs no new edge.
  - **Size:** the follow-up adds 5 scenarios (17 in all) and the async rework of the session
    start, so the task is L by the sizing rule of `10-strategy.md` §6 (§4.12).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/prompt/system.rs` › prompt assembly and snapshot | Custom, preset, append, base |
| add | `crates/oxigent-core/src/prompt/environment.rs` › environment block | Working directory, platform, operating-system version, and the Bash shell or the no-shell line (C001-REQ-1106; no git status snapshot in CHG-001) |
| add | `crates/oxigent-core/prompts/preset.md`, `base.md` › versioned texts | Version header; no text copied from Claude Code |
| add | `crates/oxigent-core/tests/system_prompt.rs` › golden tests | Every scenario |
| modify | `crates/oxigent-core/src/prompt/environment.rs` › `version_command`, `os_version` (D-066) | The lookup's program starts only through the `run` of C001-COMP-016's process runner (`crates/oxigent-core/src/process/runner.rs`), with the settings of C001-IF-012 §9 "Console on Windows", item 7: `cmd /D /C ver` on Windows (`/D`: no AutoRun command of the registry runs before `ver`), `sw_vers -productVersion` on macOS, started directly and not through a shell or Git Bash; the host process environment without the session's `env` overlay; the system temporary directory as working directory; standard input an empty pipe closed at once; the time limit `VERSION_LIMIT` (10 s), after which the runner stops the lookup with its tree. Linux reads `/proc/sys/kernel/osrelease` and starts no process. No process start in the module outside the runner (C001-REQ-1113). `unknown` (C001-REQ-1114) for: a failed start, a non-zero exit status, standard output that is empty or white space only (on macOS this gave `macOS ` before), a run ended at the time limit, and on Linux a version file that cannot be read or holds white space only (this gave `Linux ` before). Every block of the process states the outcome of the first completed lookup, `unknown` included, and no lookup starts after it; a run ended at the time limit is completed. A run stopped by an interrupt, a cancel or the drop of the session start is not kept, and the next session start runs the lookup again (C001-REQ-1115). Routed in fe20914, which still runs `cmd /C ver` and gives `macOS ` or `Linux ` for blank output; the rework commit brings this row to the text above |
| modify | `crates/oxigent-core/src/prompt/environment.rs` › `os_version`, and the facade's session start that builds the environment block (`crates/oxigent/src/start.rs`, `client.rs` › `Client::connect`, `query.rs` › the start of `query()`) (D-066; C001-CON-15) | Rework of cnd-0068 (standing approval). `os_version` is an async function awaited on the caller's runtime, before the block is built and only when the preset prompt is used; the once-per-process cache is a Tokio `OnceCell`, so a second session start waits for a lookup under way instead of starting its own, and a lookup future dropped by an interrupt, a cancel or the drop of the session start leaves the cell empty (C001-REQ-1115). `Environment::detect` takes the version as a parameter; `start.rs` › `prepare` takes it and passes it to the prompt builder; `Client::connect` awaits it before `prepare`; `query()` starts through a task spawned on the caller's runtime that awaits it, then prepares as now (inline or in `spawn_blocking`). So the first poll of such a query stream returns Pending instead of starting at once, and a start error still arrives as the stream's first item (C001-IF-001). No library crate creates a Tokio runtime or a thread of its own for the lookup, and no runtime thread blocks on it (C001-CON-15; architecture §6.2, "OS-version lookup through the process runner", point for the D-066 task). Removes the own thread and current-thread runtime of fe20914. The public signatures of `query()` and `Client::connect` do not change |
| modify | `crates/oxigent-core/tests/system_prompt.rs`, `crates/oxigent-core/tests/compaction_rebuild.rs`, `crates/oxigent-it/tests/system_prompt.rs` (C001-TS-1110) (D-066) | Follow the new signatures of `Environment::detect` and `prepare`; the windows row of C001-TS-1110 checks the block built from `cmd /D /C ver`. No assertion is weakened |
| modify | `CHANGELOG.md` › [Unreleased] (D-066) | Names the routing of the OS-version lookup through the process runner, `unknown` for blank output, and the changed first poll of `query()`: Pending, with start errors still the stream's first item (cnd-0068) |
| modify | `crates/oxigent-core/Cargo.toml` › `[features]`; `crates/oxigent-core/src/prompt/environment.rs` › the lookup seam; `crates/oxigent-it/Cargo.toml` › `[dev-dependencies]` (D-066) | The lookup seam of the CAP-11 test setup ("The lookup seam"; the plan decides its form; cnd-0069): a non-default cargo feature of `oxigent-core`, used as `test-connector` is (C001-ADR-009 point 6; `60-test-plan.md` §3): enabled only from the `[dev-dependencies]` of `oxigent-it`, never in a release build. Under the feature, a test process sets, before its first environment block, replacements for the lookup's program, its arguments, its time limit and the Linux version-file path; any value not set keeps its release value. The replaced lookup still goes through the runner with the item 7 settings. On Windows the seam passes the replaced command line raw, through the safe `std::os::windows::process::CommandExt::raw_arg`, so the cmd quoting of C001-TS-1138 reaches `cmd` as written (cnd-0070). A call after the process's lookup has completed is refused with an error, so a test cannot pass on a stale value. Without the feature the seam does not exist (C001-TS-1138 to C001-TS-1142) |
| add | `crates/oxigent-it/tests/os_version.rs` (D-066); module-level tests in `crates/oxigent-core/src/prompt/environment.rs` | C001-TC-125 (cnd-0069, cnd-0070): C001-TS-1138 (`#[cfg(windows)]`, with the console checks of C001-TC-124), C001-TS-1139, C001-TS-1141 and C001-TS-1142 (`#[cfg(any(windows, target_os = "macos"))]`), C001-TS-1140 (`#[cfg(target_os = "linux")]`), one test function per example row. The lookup runs once per process, so each scenario re-runs the test binary as a child process that builds its first environment block there; the scripted lookup programs and their data are those of `60-test-plan.md` §4.10, which wins where it differs from this row. Module level, the done-check of C001-CON-15: no process start in the module outside the runner, no `Runtime::new`, `runtime::Builder` or `std::thread::spawn` in it; the lookup awaited on a current-thread runtime that the test owns returns the version |

## Preconditions

- C001-T-027, C001-T-048 and C001-T-067 done.

## Step outline (no production code)

1. Send a custom string byte for byte (C001-REQ-1101).
2. Send preset text, then appended text, then the environment block (C001-REQ-1102, C001-REQ-1103, C001-REQ-1106).
3. Default to the base prompt (C001-REQ-1104).
4. Record the snapshot in the transcript and reuse it on resume (C001-REQ-1105).
5. Write the prompt texts from scratch with version identifiers and a review note for C001-DOD-036.
6. D-066 follow-up (rows marked D-066): write the C001-TC-125 tests and the module-level checks
   first and record which fail on fe20914; add the lookup seam; make the lookup async on the
   caller's runtime through the runner, with `cmd /D /C ver`, `unknown` for blank output and the
   once-per-process rule of C001-REQ-1115 (C001-REQ-1113 to C001-REQ-1115, C001-CON-15); bring the
   existing system-prompt and compaction-rebuild tests to the new signatures; add the CHANGELOG
   entry; run everything on the three platforms.

## Verification

- `cargo test -p oxigent-core --test system_prompt`
- D-066: `cargo test -p oxigent-it --test os_version`, `cargo test -p oxigent-it --test system_prompt`, `cargo test -p oxigent-core environment`, `cargo test -p oxigent-core --test compaction_rebuild`, and a green `ci` run on the last fix commit

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-011)
- [ ] Prompt texts carry version identifiers
- [ ] D-066: C001-TS-1138 to C001-TS-1142 pass on their platforms (C001-TC-125); the lookup has no runtime and no thread of its own (C001-CON-15, module-level done-check); `CHANGELOG.md` [Unreleased] names the changed first poll of `query()`; the report names the fix commits, fe20914 included, and the green `ci` run
- [ ] Progress reported
