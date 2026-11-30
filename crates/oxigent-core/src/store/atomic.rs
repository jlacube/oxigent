//! Atomic replace under an update lock (C001-IF-010 §5 update locks, §6; C001-REQ-0764).
//!
//! Every write of `settings.json`, `permissions.json`, `trust.json` and `project.json`: take the
//! exclusive lock of `<name>.lock` (retrying every 50 ms for up to 5 s), read the current file,
//! compute the new content, write it to `<name>.tmp-<16 random hex>` in the same directory with
//! mode 0600, `sync_all`, rename it over the target and release the lock. A reader sees the old or
//! the new content, never a mix; two writers never lose each other's update.

use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::dir::{create_private_dir, open_lock_file, private_file_options};

/// How long an update waits for its lock before it gives up (C001-IF-010 §5).
pub const UPDATE_LOCK_TIMEOUT: Duration = Duration::from_secs(5);
/// The interval between two attempts to take an update lock.
pub const UPDATE_LOCK_RETRY: Duration = Duration::from_millis(50);

/// Replaces `target` with the content `change` computes from its current content (`None` when the
/// file does not exist), under its update lock. The parent directory is created (mode 0700) when
/// missing.
///
/// # Errors
///
/// [`io::ErrorKind::TimedOut`] when the lock stays held for 5 s; the error `change` returns; any
/// I/O error. On error the target is unchanged.
pub async fn update<F>(target: &Path, change: F) -> io::Result<()>
where
    F: FnOnce(Option<Vec<u8>>) -> io::Result<Vec<u8>> + Send + 'static,
{
    update_with(target, UPDATE_LOCK_TIMEOUT, change).await
}

/// [`update`] with another lock timeout.
///
/// # Errors
///
/// As [`update`].
pub async fn update_with<F>(target: &Path, timeout: Duration, change: F) -> io::Result<()>
where
    F: FnOnce(Option<Vec<u8>>) -> io::Result<Vec<u8>> + Send + 'static,
{
    let target = target.to_path_buf();
    tokio::task::spawn_blocking(move || update_blocking(&target, timeout, change))
        .await
        .map_err(io::Error::other)?
}

/// [`update_with`] for callers already on a blocking thread.
///
/// # Errors
///
/// As [`update`].
pub fn update_blocking<F>(target: &Path, timeout: Duration, change: F) -> io::Result<()>
where
    F: FnOnce(Option<Vec<u8>>) -> io::Result<Vec<u8>>,
{
    if let Some(parent) = target.parent() {
        create_private_dir(parent)?;
    }
    let lock = lock_with_retry(&sibling(target, ".lock"), timeout)?;
    let current = match std::fs::read(target) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let content = change(current)?;
    let result = replace(target, &content);
    drop(lock); // closing the file releases the lock
    result
}

/// Writes `content` to a fresh temporary file next to `target` and renames it over `target`.
fn replace(target: &Path, content: &[u8]) -> io::Result<()> {
    let temporary = sibling(target, &format!(".tmp-{:016x}", random_u64()));
    let written = (|| {
        let mut file = private_file_options()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(content)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, target)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

/// Takes the exclusive lock of `path`, retrying every 50 ms until `timeout`.
fn lock_with_retry(path: &Path, timeout: Duration) -> io::Result<File> {
    let file = open_lock_file(path)?;
    let deadline = Instant::now() + timeout;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(UPDATE_LOCK_RETRY);
            }
            Err(TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("{} stayed locked", path.display()),
                ));
            }
            Err(TryLockError::Error(e)) => return Err(e),
        }
    }
}

/// `target` with `suffix` appended to its file name.
fn sibling(target: &Path, suffix: &str) -> PathBuf {
    let mut name = target
        .file_name()
        .map_or_else(OsString::new, OsString::from);
    name.push(suffix);
    target.with_file_name(name)
}

/// 64 bits for temporary names: unique per process and call, not secret (the directory is owner
/// only and the file is created with `create_new`).
fn random_u64() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    RandomState::new().hash_one((
        COUNTER.fetch_add(1, Ordering::Relaxed),
        nanos,
        std::process::id(),
    ))
}
