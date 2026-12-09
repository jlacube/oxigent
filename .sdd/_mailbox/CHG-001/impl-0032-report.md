---
from: impl
seq: 0032
type: report
re: cnd-0023
ids: [C001-T-146, C001-ADR-013, C001-ADR-014, D-057, C001-T-143]
date: 2026-12-08T02:20Z
---
- T-146 is in progress. Commits:
  - 74c2230: helper program, test support, console checks.
  - 64c90c6: runner flag, docs.
  - ec1f335: CI.
- Test-first evidence, Windows from PowerShell:
  - The must-fail check of step 1 passes: a probe started from a runtime process with CREATE_NEW_CONSOLE lists that process, and the reader lists the probe.
  - Without the flag, 10 of 26 fail: TS-0570 ×3, TS-0572 ×2, TS-02100 ×3, TS-07546 ×2 ("the probe's console holds the runtime process"). TS-0571 and TS-0573 pass.
  - With the flag, 26 of 26 pass. Also green: process_tree 3, oxigent-tools bash, key_helper 17, key_helper_interrupt 7, bash_shell_paths 11.
- ADR-013 rule 6, for the architect's "Verification outcome" (also in docs/dependencies.md, section "C001-ADR-013"):
  - cargo tree: the same 11 windows features before and after; cargo deny ok; Cargo.lock unchanged.
  - Start-up time: +~40 ms per start (median 150 ms vs 109 ms, debug build, dev machine).
  - The job empties: pass. TS-0572's interrupt row records the conhost.exe of the tree's console and checks it is gone.
  - NFR-002 on Windows: pending. I dispatch nfr after the ci run.
- ADR-014 rule 6, confirmed spelling of the deny command (cargo-deny 0.22: options before check): `cargo deny --manifest-path tools/console-check/Cargo.toml --config deny.toml check licenses bans advisories sources`.
- Test-side choices inside console_off.rs, within the scenarios:
  - HOME is an empty directory for the Bash children, so a machine's ~/.bashrc does not slow the prelude past a 10 s timeout.
  - acceptEdits for TS-0572's redirections.
  - Separate log files for TS-0572's two probes.
  - Wrapper environment: OXI_WRAP_REAL_BASH, OXI_WRAP_PROBE, OXI_WRAP_WAIT_MS, OXI_WRAP_LOG.
- Side finding, outside T-146: `cargo clippy --workspace --all-targets` fails on Windows in cli_resume_display.rs (T-143). Helpers used only by the @unix tests are dead code there. CI lints on Linux only, so CI is unaffected.
  Recommendation: a cfg_attr allow of dead_code on non-Unix, under T-143 or as a small fix.
next check 02:30
