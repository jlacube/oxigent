//! Whether the process runs as root (C001-REQ-0708; C001-ADR-008, `nix`).

/// Whether the effective user ID is 0 on Linux or macOS; always `false` on Windows.
#[must_use]
pub fn running_as_root() -> bool {
    #[cfg(unix)]
    {
        nix::unistd::geteuid().is_root()
    }
    #[cfg(not(unix))]
    {
        false
    }
}
