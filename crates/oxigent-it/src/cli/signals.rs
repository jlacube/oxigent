//! Interrupt and termination delivery of the CLI harness (C001-ADR-011, decision table).
//!
//! | Event | Linux and macOS | Windows (ConPTY only, rule 3) |
//! |---|---|---|
//! | Interrupt | pty: byte `0x03` on the input, SIGINT by the line discipline; pipes: `kill(pid, SIGINT)` | byte `0x03` on the ConPTY input raises CTRL_C_EVENT |
//! | Termination | `kill(pid, SIGTERM)` in both modes | the win32-input-mode Ctrl+Break sequence raises CTRL_BREAK_EVENT |
//!
//! [`ctrl_c_preflight`] checks Ctrl+C delivery to the echo probe. Every Windows test target
//! outside `cli_harness` that delivers Ctrl+C calls it before its first Ctrl+C (rule 5).

use std::io;
use std::path::Path;
use std::time::Duration;

use super::harness::{CliRun, StdinMode};

/// The interrupt as typed on a terminal: byte `0x03` (Ctrl+C).
pub const CTRL_C: &[u8] = b"\x03";

/// One win32-input-mode key event: `ESC [ Vk ; Sc ; Uc ; Kd ; Cs ; Rc _`.
fn win32_key(vk: u16, sc: u16, uc: u16, down: bool, cs: u16) -> Vec<u8> {
    format!("\x1b[{vk};{sc};{uc};{};{cs};1_", u8::from(down)).into_bytes()
}

/// Ctrl+C as a win32-input-mode key press and release (VK_C, scan code 0x2E, character 0x03,
/// LEFT_CTRL_PRESSED): the verified alternative to [`CTRL_C`] on ConPTY.
pub fn win32_ctrl_c() -> Vec<u8> {
    let mut bytes = win32_key(0x43, 0x2E, 3, true, 0x0008);
    bytes.extend(win32_key(0x43, 0x2E, 3, false, 0x0008));
    bytes
}

/// Ctrl+Break as a win32-input-mode key press and release (VK_CANCEL, scan code 0x46,
/// LEFT_CTRL_PRESSED): raises CTRL_BREAK_EVENT on ConPTY (`ESC[3;70;0;1;8;1_`).
pub fn win32_ctrl_break() -> Vec<u8> {
    let mut bytes = win32_key(0x03, 0x46, 0, true, 0x0008);
    bytes.extend(win32_key(0x03, 0x46, 0, false, 0x0008));
    bytes
}

/// A Unix signal for [`send_signal`].
#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnixSignal {
    /// SIGINT, the interrupt.
    Interrupt,
    /// SIGTERM, the termination.
    Termination,
}

/// Sends `signal` to process `pid` through the workspace `nix` (C001-ADR-011 rule 1).
#[cfg(unix)]
pub fn send_signal(pid: u32, signal: UnixSignal) -> io::Result<()> {
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;
    let pid = i32::try_from(pid).map_err(|_| io::Error::other("process ID out of range"))?;
    let signal = match signal {
        UnixSignal::Interrupt => Signal::SIGINT,
        UnixSignal::Termination => Signal::SIGTERM,
    };
    kill(Pid::from_raw(pid), signal).map_err(io::Error::from)
}

/// The error of an interrupt or termination asked for a Windows child with piped streams.
#[cfg(not(unix))]
pub(crate) fn needs_conpty() -> io::Error {
    io::Error::other(
        "a Windows child with piped standard streams cannot receive a console control event: \
         run it in ConPTY mode (StdinMode::Pty; C001-ADR-011 rule 3)",
    )
}

/// The likely cause named when Ctrl+C is not delivered (C001-ADR-011 rule 5, C001-RISK-028).
pub const INHERITED_FLAG_HINT: &str = "On Windows the likely cause is the inherited \"ignore \
    Ctrl+C\" flag: the test process descends from a parent that ignores Ctrl+C (Git Bash does), \
    and every child inherits the flag. Start `cargo test` from PowerShell (`shell: pwsh` in CI; \
    C001-ADR-011 rule 5, C001-RISK-028); this is not a defect of the binary under test.";

/// Checks that Ctrl+C reaches a child: the echo probe in a pseudo terminal must report the
/// interrupt (CTRL_C_EVENT on Windows, SIGINT on Unix). The error names the inherited "ignore
/// Ctrl+C" flag as the likely cause on Windows.
///
/// `probe` is the echo probe of this crate: an integration test of `oxigent-it` passes
/// `env!("CARGO_BIN_EXE_cli-probe")` (the test executable's own location says nothing reliable
/// about where Cargo put the binaries).
pub fn ctrl_c_preflight(probe: &Path) -> Result<(), String> {
    let wait = Duration::from_secs(20);
    let expected = if cfg!(windows) {
        "EVENT:CTRL_C"
    } else {
        "EVENT:SIGINT"
    };
    let failed = |what: String| {
        let hint = if cfg!(windows) {
            INHERITED_FLAG_HINT
        } else {
            "On Unix the pseudo terminal should be the probe's controlling terminal."
        };
        format!("Ctrl+C preflight failed: {what}\n{hint}")
    };
    let mut probe = CliRun::new(probe)
        .stdin(StdinMode::Pty)
        .spawn()
        .map_err(|e| failed(format!("the echo probe did not start: {e}")))?;
    probe.wait_for_stdout("READY", wait).map_err(failed)?;
    probe
        .interrupt()
        .map_err(|e| failed(format!("Ctrl+C could not be sent: {e}")))?;
    probe
        .wait_for_stdout(expected, Duration::from_secs(10))
        .map_err(|e| failed(format!("the probe did not report the interrupt: {e}")))?;
    let _ = probe.kill();
    Ok(())
}
