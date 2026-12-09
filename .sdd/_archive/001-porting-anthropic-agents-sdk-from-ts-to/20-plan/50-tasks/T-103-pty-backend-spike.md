---
id: "C001-T-103"
title: "Spike: pseudo-terminal backend and Windows console control events for the CLI test harness"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-001, C001-T-003]
implements: [C001-REQ-1201, C001-REQ-1234, C001-REQ-1239]
satisfies_ac: []
verified_by: [C001-TS-1201, C001-TS-1280, C001-TS-1289]
components: [C001-COMP-015]
risk_refs: [C001-RISK-027]
estimate: M
report: { commit: 273b26c, completed_at: 2026-11-29, notes: "portable-pty works on Linux/macOS/Windows without unsafe: 0x03->SIGINT/CTRL_C, kill SIGTERM, win32-input-mode Ctrl+Break->CTRL_BREAK; nix openpty lacks ctty; expectrl dropped; recommendation A for ADR-011." }
---

# C001-T-103 — Spike: pseudo-terminal backend and Windows console control events

## Intent

The CLI harness of C001-T-077 needs a pseudo terminal on Linux, macOS and Windows (ConPTY) and must
deliver an interrupt (SIGINT; CTRL_C_EVENT on Windows) and a termination (SIGTERM;
CTRL_BREAK_EVENT on Windows, CAP-12 acceptance conventions) to the `oxigent` binary. `oxigent-it`
is a workspace crate, so C001-CON-16 forbids `unsafe` code in it, and no ADR yet names the crate.
This spike tries the candidates on the three CI runners in M-01, so that the architect can write
`C001-ADR-011` before C001-T-100's G3 re-approval and a dead end surfaces before any CLI work.

- **Candidates (to verify; facts recalled without web access):** A `portable-pty` (pty on Unix, ConPTY on Windows behind one safe API); B `nix::pty::openpty` on Unix with the child's standard streams set to the pty, plus a ConPTY wrapper crate such as `conpty` on Windows; C `expectrl` (wraps a pty backend per platform). C001-T-003 checks their licence, `rust-version`, RustSec state and absence of copyleft; this spike checks behaviour.
- **Questions the spike answers on `windows-latest`:** does writing byte `0x03` to the ConPTY input raise CTRL_C_EVENT in the attached `oxigent` process; can CTRL_BREAK_EVENT be delivered without `unsafe` code in the workspace (candidate mechanisms: the ConPTY win32-input-mode encoding of Ctrl+Break, or a safe crate API wrapping `GenerateConsoleCtrlEvent`); on Unix, do SIGINT and SIGTERM reach the child through `nix::sys::signal::kill`.
- **Outcome rule:** `10-strategy.md` §5 rows "pseudo-terminal backend" and "Windows CTRL_BREAK_EVENT delivery".
- **Links:** `implements` and `verified_by` name the requirements and scenarios whose harness depends on the outcome; C001-T-077 and C001-T-088 build and test them.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `spikes/pty/` (outside the workspace members, deleted after the ADR) › probe binary and driver per candidate | Spawns a probe that reports received console events and signals |
| modify | `docs/dependencies.md` › section "Pseudo-terminal backend (for `C001-ADR-011`)" | Per candidate: licence, `rust-version`, RustSec, `unsafe` in project code (must be none), results per platform, recommendation |

## Preconditions

- C001-T-001 and C001-T-003 done (candidate crate facts recorded).

## Step outline (no production code)

1. For each candidate, open a pseudo terminal on the three runners, spawn the probe, type a line and read it back.
2. Deliver an interrupt and a termination per platform; record what the probe received.
3. On Windows, try `0x03` for CTRL_C_EVENT and each CTRL_BREAK_EVENT mechanism named above.
4. Record results and a recommendation in `docs/dependencies.md`; hand them to the architect for `C001-ADR-011` and to C001-T-100.
5. Apply the outcome rule of `10-strategy.md` §5 for any failed question.

## Verification

- A manual CI run of the spike workflow on `ubuntu-latest`, `macos-latest` and `windows-latest` shows each probe's received events
- `docs/dependencies.md` has the completed section

## Done when

- [ ] Each candidate has a recorded result on the three platforms
- [ ] Interrupt and termination delivery has a recorded mechanism per platform, or the §5 outcome rule was applied (P-01 informed where it says so)
- [ ] The architect has the input for `C001-ADR-011`
- [ ] Progress reported
