---
id: "C001-T-086"
title: "CLI trust prompts at the terminal"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-035, C001-T-084, C001-T-085]
implements: [C001-REQ-1218, C001-REQ-1219, C001-REQ-1220]
satisfies_ac: []
verified_by: [C001-TS-1241, C001-TS-1242, C001-TS-1243, C001-TS-1244, C001-TS-1246, C001-TS-1247, C001-TS-1248, C001-TS-1249, C001-TS-1297, C001-TS-1298, C001-TS-1299, C001-TS-1300, C001-TS-1319, C001-TS-1303, C001-TS-1313, C001-TS-1328, C001-TS-0823]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-086 — CLI trust prompts at the terminal

## Intent

Ask whether to trust a folder at the terminal, showing the escaped path and sensitive key names;
remember a "trust and remember" answer, never a refusal; answer "do not trust" through the trust
handler when no terminal is attached, so a recorded folder stays trusted in unattended runs.

- **Interfaces:** C001-IF-004 "Commands" (trust prompt); C001-IF-001 §9; C001-IF-008.
- **Trust-prompt checks of C001-T-082 and C001-T-083:** C001-TS-1303 (escaped folder path, in `cli_escape.rs`), C001-TS-1313 (input waiting before the trust question is discarded) and C001-TS-1328 (restore sequence before the trust question, in `cli_terminal.rs`) are written here because they need the trust prompt. C001-TS-1303 and C001-TS-1328 are `@unix` and run under `#[cfg(unix)]` on Linux and macOS only. C001-TS-1328 is `@unix` since D-044 (Q-restorewindows-01, 10-spec questions-log Round 41).
- **Restore sequence before the trust prompt on Windows (D-044; C001-DOD-037):** this task writes the trust-prompt part of check (5) of the note under C001-TS-1332 (`60-test-plan.md`, C001-TC-085). It is a `#[cfg(windows)]` unit test of the trust handler, beside its code, with a name that starts with `win_restore_`. It uses the setup of check (4): the console-mode query result and the terminal check of standard error injected (seams of C001-T-083), and standard error captured. After a result text holding U+001B and "[8m", the restore sequence comes directly before the ERR-CLI-009 notice when typed-ahead lines were discarded, and directly before the first line of the trust prompt otherwise. After "Plain.", no restore sequence is written.
- **Folder path escaped on Windows (D-045; Q-ctrlwindows-01, 10-spec questions-log Round 42; spec G2 cabdf92; critic CR-111; C001-DOD-037):** C001-TS-1303 runs on Linux and macOS only, so on Windows this task writes the trust-handler part of the **Windows escaping check** of the note under C001-TS-1321: a `#[cfg(windows)]` unit test of the trust handler, beside its code, with a name that starts with `win_escape_`, run in `win-gb`. In a fresh run, standard error is a writer capture, the terminal check of standard error is injected and answers that standard error is a terminal (seams of C001-T-083), and nothing has been written through the app's standard-output path before. The trust handler writes the trust question for the folder path of C001-TS-1303 ("<home>/repo", U+202E, "txt.gpj"). The captured bytes show the visible escape sequence in place of U+202E, hold no raw U+202E, no raw U+001B, no raw U+0007 and no other character of the escape form of C001-IF-004 apart from layout line feeds, and no restore sequence. This task builds the trust handler, and its closure holds the seams through C001-T-084.
- **Full CLI session (`60-test-plan.md` §8, critic CR-12):** C001-TS-0823 (from C001-T-032) runs a full CLI session with trust and permission prompts and checks that no `.claude` folder is touched, so it runs here (C001-TC-088), with the permission prompts of C001-T-085 (in-milestone dependency added by the plan re-review).
- **Size:** L, unchanged: 17 scenarios, two of them on two platforms, and two Windows unit checks (trust-prompt part of check 5; the folder-path input of the escaping check, test code only).
- **DoD:** C001-DOD-008, C001-DOD-012, C001-DOD-037 (trust-prompt part of check 5; the C001-TS-1303 input of the Windows escaping check).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/prompts/trust.rs` › `TrustHandler` implementation | Prompt text and answers |
| add | `crates/oxigent-cli/src/prompts/trust.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_restore_`) | Trust-prompt part of check (5) of the note under C001-TS-1332, both forms, with the "Plain." counter-case |
| add | `crates/oxigent-cli/src/prompts/trust.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_escape_`) | Windows escaping check of the note under C001-TS-1321 for the folder path of C001-TS-1303 |
| add | `crates/oxigent-it/tests/cli_trust.rs` › pty tests | Every scenario except C001-TS-1303, C001-TS-1313 and C001-TS-1328; C001-TS-0823 with read-only `.claude` fixture folders |
| modify | `crates/oxigent-it/tests/cli_escape.rs` › pty tests (created by C001-T-082) | C001-TS-1303 under `#[cfg(unix)]` |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests (created by C001-T-083) | C001-TS-1313; C001-TS-1328 under `#[cfg(unix)]` |

## Preconditions

- C001-T-035, C001-T-084 and C001-T-085 done.
- The ConPTY probe of C001-T-083 is recorded (a2a3d48). D-045, which its part (b) raised, is answered by the spec revision approved at G2 (cabdf92) and by the plan revision for D-045 approved at G3. This task starts only after that G3 (critic CR-57).

## Step outline (no production code)

1. Restore terminal state and discard pending input before the prompt (C001-T-083).
2. Show the escaped path and key names; offer trust, trust and remember, do not trust (C001-REQ-1218).
3. Return the answer to the SDK, which records only "trust and remember" (C001-REQ-1219).
4. Without a terminal, answer "do not trust" (C001-REQ-1220).
5. Add C001-TS-1303 and C001-TS-1328 under `#[cfg(unix)]`, and C001-TS-1313.
6. Add the Windows unit test of the trust-prompt part of check (5).
7. Add the Windows escaping check for the folder path of C001-TS-1303 as a `#[cfg(windows)]` unit test of the trust handler: a fresh handler, writer capture and control tracker; the terminal check injected as a terminal; the answer source is end of input or an injected reader that answers only after the question is written, so the discard before the question does not drop the answer and no run waits on the console.

## Verification

- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_escape`
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-cli win_restore_` (on Windows: the trust-prompt part of check 5)
- `cargo test -p oxigent-cli win_escape_` (on Windows: the folder-path input of the Windows escaping check)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1303 and C001-TS-1328 (`@unix`), which pass on Linux and macOS only (C001-DOD-008, C001-DOD-012). C001-TS-1328 drives the trust handler instead of the binary
- [ ] On Windows (`win-gb`), the trust-prompt part of check (5) of the note under C001-TS-1332 passes in both forms, with its "Plain." counter-case (C001-DOD-037)
- [ ] On Windows (`win-gb`), the Windows escaping check of the note under C001-TS-1321 passes for the folder path of C001-TS-1303 (C001-DOD-037)
- [ ] Progress reported
