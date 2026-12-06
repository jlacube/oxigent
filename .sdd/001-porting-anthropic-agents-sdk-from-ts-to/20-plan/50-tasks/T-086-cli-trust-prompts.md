---
id: "C001-T-086"
title: "CLI trust prompts at the terminal"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-035, C001-T-084, C001-T-085, C001-T-087]
implements: [C001-REQ-1218, C001-REQ-1219, C001-REQ-1220]
satisfies_ac: []
verified_by: [C001-TS-1241, C001-TS-1242, C001-TS-1243, C001-TS-1244, C001-TS-1246, C001-TS-1247, C001-TS-1248, C001-TS-1249, C001-TS-1297, C001-TS-1298, C001-TS-1299, C001-TS-1300, C001-TS-1319, C001-TS-1303, C001-TS-1313, C001-TS-1328, C001-TS-0823, C001-TS-1314]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016]
estimate: L
report: { commit: 2902cf3, completed_at: 2026-12-06, notes: "D-050 accepted as built (Q-d050-01): handler_ts_1328 cfg(unix) unit test; TS-0823 passes (D-048); all entries pass on their platforms (CI 47620105483)" }
---

# C001-T-086 — CLI trust prompts at the terminal

## Intent

Ask whether to trust a folder at the terminal, showing the escaped path and sensitive key names;
remember the answer `y` ("trust and remember"), never a refusal; answer "do not trust" through the trust
handler when no terminal is attached, so a recorded folder stays trusted in unattended runs.

- **Interfaces:** C001-IF-004 "Commands" (trust prompt); C001-IF-001 §9; C001-IF-008.
- **Trust-prompt checks of C001-T-082 and C001-T-083:** C001-TS-1303 (escaped folder path, in `cli_escape.rs`), C001-TS-1313 (input waiting before the trust question is discarded, in `cli_terminal.rs`) and C001-TS-1328 (restore sequence before the trust question, a unit test of the trust handler since D-050) are written here because they need the trust prompt. C001-TS-1303 and C001-TS-1328 are `@unix` and run under `#[cfg(unix)]` on Linux and macOS only. C001-TS-1328 is `@unix` since D-044 (Q-restorewindows-01, 10-spec questions-log Round 41).
- **C001-TS-1328 as a handler test (D-050; Q-d050-01, 20-plan questions-log Round 18, "Accept as built"):** `oxigent-cli` has no library target, so `oxigent-it` cannot call the trust handler, and C001-TS-1328 drives the handler, not the binary. It runs as the `#[cfg(unix)]` unit test `handler_ts_1328_the_restore_sequence_comes_before_the_trust_question` in `crates/oxigent-cli/src/prompts/trust.rs`, built in 2902cf3. A writer capture stands in for the captured pseudo-terminal, whose output processing only adds U+000D before each line feed. No code change follows from D-050; the conductor closes it when this task and C001-T-106 are done (`handoff.md`, rule "Handler tests of D-050").
- **Scenario sweep 2026-12-06 (spec G2 065fd8e):** five scenarios of this task were revised. Their tests in `cli_trust.rs` (2902cf3) already follow the revised steps:
  - C001-TS-1241, C001-TS-1243 and C001-TS-1297 (SW-A-01): the folder named in the question and held in the trust record is the canonical path of "<home>/repo". The tests compare through `canonical_path`; their helper `names` also accepts the folder as created, and C001-T-137 narrows it to the canonical form once the harness sets `<home>` canonical;
  - C001-TS-1244 (SW-A-01, SW-A-08): the record holds the canonical path, and the second run's mock scripts the Bash call "make" and then "Done.";
  - C001-TS-1248 (SW-A-01, SW-A-11): the shared settings file holds "permissions.allow": ["Bash(make)"].

  The default end_turn "OK" answer of the CAP-12 test setup is built by C001-T-137; these five tests script every request they need, so they do not wait for it. This task changes no test for the sweep.
- **Restore sequence before the trust prompt on Windows (D-044; C001-DOD-037):** this task writes the trust-prompt part of check (5) of the note under C001-TS-1332 (`60-test-plan.md`, C001-TC-085). It is a `#[cfg(windows)]` unit test of the trust handler, beside its code, with a name that starts with `win_restore_`. It uses the setup of check (4): the console-mode query result and the terminal check of standard error injected (seams of C001-T-083), and standard error captured. After a result text holding U+001B and "[8m", the restore sequence comes directly before the ERR-CLI-009 notice when typed-ahead lines were discarded, and directly before the first line of the trust prompt otherwise. After "Plain.", no restore sequence is written.
- **Folder path escaped on Windows (D-045; Q-ctrlwindows-01, 10-spec questions-log Round 42; spec G2 cabdf92; critic CR-111; C001-DOD-037):** C001-TS-1303 runs on Linux and macOS only, so on Windows this task writes the trust-handler part of the **Windows escaping check** of the note under C001-TS-1321: a `#[cfg(windows)]` unit test of the trust handler, beside its code, with a name that starts with `win_escape_`, run in `win-gb`. In a fresh run, standard error is a writer capture, the terminal check of standard error is injected and answers that standard error is a terminal (seams of C001-T-083), and nothing has been written through the app's standard-output path before. The trust handler writes the trust question for the folder path of C001-TS-1303 ("<home>/repo", U+202E, "txt.gpj"). The captured bytes show the visible escape sequence in place of U+202E, hold no raw U+202E, no raw U+001B, no raw U+0007 and no other character of the escape form of C001-IF-004 apart from layout line feeds, and no restore sequence. This task builds the trust handler, and its closure holds the seams through C001-T-084.
- **Full CLI session (`60-test-plan.md` §8, critic CR-12):** C001-TS-0823 (from C001-T-032) runs a full CLI session with trust and permission prompts and checks that no `.claude` folder is touched, so it runs here (C001-TC-088), with the permission prompts of C001-T-085 (in-milestone dependency added by the plan re-review). Since D-048 (Q-ts0823cli-01, 10-spec questions-log Round 43; critic CR-65) the run saves local permission updates only, the only destination of the "allow always" answer.
- **Warning sink (Q-t086edge-01, 20-plan questions-log Round 15; critic CR-62):** C001-TS-1247, C001-TS-1249 and C001-TS-1300 assert a `warning:` line on standard error, and C001-TS-1319 asserts its absence. The diagnostics sink that writes it is built by C001-T-087 (its step 3), so this task depends on C001-T-087 and the negative step of C001-TS-1319 cannot pass for want of a sink.
- **Prompt preamble (critic CR-64; D-046):** step 1 reuses the preamble of C001-T-085 step 1 (discard, restore sequence when armed, ERR-CLI-009 notice with its count), so the with-notice form of the trust-prompt part of check (5) has its notice here.
- **Trust row of C001-TS-1314 (D-046; critic CR-60):** C001-TS-1314 is listed here for its trust row `n` only, as C001-TS-1306 is listed in C001-T-087 for one step: the answer to the trust question is not sent as a message. Its approval rows run in C001-T-085; the scenario counts once its three rows pass (`60-test-plan.md` §8 rule 4). The row runs in `cli_conversation.rs` as the C001-T-086 extension of C001-TC-086.
- **No connection (Q-connectorrecords-02, 20-plan questions-log Round 15; critic CR-66):** the binary runs in its own process, so the test cannot read its test-connector records. For the C001-TS-1249 step "no connection is made to "127.0.0.1:9"", the test-connector table routes that address to a local recording server that counts accepted connections; the count at the end of the run is 0. C001-ADR-009 point 6 is unchanged.
- **Size:** L, unchanged: 18 entries after D-046 (17 scenarios, two of them on two platforms, and the trust row of C001-TS-1314) and two Windows unit checks (trust-prompt part of check 5; the folder-path input of the escaping check, test code only).
- **DoD:** C001-DOD-008, C001-DOD-012, C001-DOD-037 (trust-prompt part of check 5; the C001-TS-1303 input of the Windows escaping check).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/prompts/trust.rs` › `TrustHandler` implementation | Prompt text and answers |
| add | `crates/oxigent-cli/src/prompts/trust.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_restore_`) | Trust-prompt part of check (5) of the note under C001-TS-1332, both forms, with the "Plain." counter-case |
| add | `crates/oxigent-cli/src/prompts/trust.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_escape_`) | Windows escaping check of the note under C001-TS-1321 for the folder path of C001-TS-1303 |
| add | `crates/oxigent-cli/src/prompts/trust.rs` › unit test `handler_ts_1328_the_restore_sequence_comes_before_the_trust_question` (`#[cfg(unix)]`) | C001-TS-1328 through the trust handler, a writer capture standing in for the pseudo-terminal (D-050, Q-d050-01) |
| add | `crates/oxigent-it/tests/cli_trust.rs` › pty tests | Every scenario except C001-TS-1303, C001-TS-1313, C001-TS-1328 and C001-TS-1314; C001-TS-1246 under `#[cfg(unix)]`; C001-TS-0823 with read-only `.claude` fixture folders and local updates only (D-048); C001-TS-1249 with "127.0.0.1:9" routed to the local recording server (Q-connectorrecords-02) |
| modify | `crates/oxigent-it/tests/cli_conversation.rs` › pty tests (created by C001-T-084) | The trust row `n` of C001-TS-1314 (D-046) |
| modify | `crates/oxigent-it/tests/cli_escape.rs` › pty tests (created by C001-T-082) | C001-TS-1303 under `#[cfg(unix)]` |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests (created by C001-T-083) | C001-TS-1313 (C001-TS-1328 is the handler test above, D-050) |

## Preconditions

- C001-T-035, C001-T-084, C001-T-085 and C001-T-087 done (C001-T-087 for the warning sink, Q-t086edge-01).
- The ConPTY probe of C001-T-083 is recorded (a2a3d48). D-045, which its part (b) raised, is answered by the spec revision approved at G2 (cabdf92) and by the plan revision for D-045 approved at G3. This task starts only after that G3 (critic CR-57).

## Step outline (no production code)

1. Call the prompt preamble of C001-T-085 step 1 before the trust question: discard, restore sequence when armed, ERR-CLI-009 notice with its count.
2. Write to standard error the escaped folder path, the escaped sensitive key names and the prompt `Trust this folder? [y/N]:` (C001-REQ-1218; C001-IF-004 "Trust handler"), then read one line through the answer read of C001-T-084 step 3: `y` is "trust and remember"; any other answer, end of input included, is "do not trust". The prompt has these two outcomes only (C001-REQ-1219).
3. Return the answer to the SDK, which records the folder for "trust and remember" and never records "do not trust", so the next run in that folder asks again (C001-REQ-1219).
4. Without a terminal, answer "do not trust" (C001-REQ-1220).
5. Add C001-TS-1303 under `#[cfg(unix)]` and C001-TS-1313 to the pty tests, and C001-TS-1328 as the `#[cfg(unix)]` unit test `handler_ts_1328_…` of the trust handler with a writer capture (D-050).
6. Add the Windows unit test of the trust-prompt part of check (5).
7. Add the Windows escaping check for the folder path of C001-TS-1303 as a `#[cfg(windows)]` unit test of the trust handler: a fresh handler, writer capture and control tracker; the terminal check injected as a terminal; the answer source is end of input or an injected reader that answers only after the question is written, so the discard before the question does not drop the answer and no run waits on the console.
8. Add the trust row `n` of C001-TS-1314 to `cli_conversation.rs` (D-046).

## Verification

- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_conversation`
- `cargo test -p oxigent-it --test cli_escape`
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-cli handler_ts_1328` (on Linux and macOS: C001-TS-1328, D-050)
- `cargo test -p oxigent-cli win_restore_` (on Windows: the trust-prompt part of check 5)
- `cargo test -p oxigent-cli win_escape_` (on Windows: the folder-path input of the Windows escaping check)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1246, C001-TS-1303 and C001-TS-1328 (`@unix`), which pass on Linux and macOS only (C001-DOD-008, C001-DOD-012). C001-TS-1246 is `@unix` since the spec G2 of 065fd8e (SW-A-06); its test is already gated with `#[cfg(unix)]` (2902cf3), and the Windows link case of C001-REQ-1219 has no scenario (coverage note under the scenario; spec critic CR-126). C001-TS-1328 drives the trust handler instead of the binary, as the `#[cfg(unix)]` unit test `handler_ts_1328_…` in `prompts/trust.rs` (D-050, Q-d050-01). For C001-TS-1314 that is the trust row `n`; C001-TS-1249 with a count of 0 accepted connections at the recording server (Q-connectorrecords-02)
- [ ] On Windows (`win-gb`), the trust-prompt part of check (5) of the note under C001-TS-1332 passes in both forms, with its "Plain." counter-case (C001-DOD-037)
- [ ] On Windows (`win-gb`), the Windows escaping check of the note under C001-TS-1321 passes for the folder path of C001-TS-1303 (C001-DOD-037)
- [ ] Progress reported
