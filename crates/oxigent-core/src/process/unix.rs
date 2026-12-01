//! Process-group signals and the emptiness probe on Linux and macOS (C001-T-049,
//! C001-ADR-003): `killpg` from `nix`.

use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

/// The grace between the termination request and the forced stop (C001-IF-012 §9).
pub const GRACE: Duration = Duration::from_millis(500);

/// How long the probe keeps forcing a group that still has members.
const PROBE_LIMIT: Duration = Duration::from_secs(5);

/// Asks every process of group `pgid` to end: SIGTERM, then SIGCONT so a stopped process sees
/// it.
pub fn request_end(pgid: u32) {
    let pgid = group(pgid);
    let _ = killpg(pgid, Signal::SIGTERM);
    let _ = killpg(pgid, Signal::SIGCONT);
}

/// Forces every process of group `pgid` to end (SIGKILL).
pub fn force_end(pgid: u32) {
    let _ = killpg(group(pgid), Signal::SIGKILL);
}

/// Whether group `pgid` still has a member (signal 0).
#[must_use]
pub fn has_members(pgid: u32) -> bool {
    !matches!(killpg(group(pgid), None), Err(Errno::ESRCH))
}

/// Forces group `pgid` until it has no member: members that left the shell's children (orphans
/// re-parented away from this process) are not reaped by waiting on the shell, so the group is
/// probed.
pub async fn force_until_empty(pgid: u32) {
    let deadline = tokio::time::Instant::now() + PROBE_LIMIT;
    while has_members(pgid) && tokio::time::Instant::now() < deadline {
        force_end(pgid);
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

fn group(pgid: u32) -> Pid {
    Pid::from_raw(i32::try_from(pgid).unwrap_or(i32::MAX))
}
