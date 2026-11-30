//! Canonical path and project key (C001-IF-010 §3).
//!
//! The project key is the 16 lowercase hexadecimal digits of the 64-bit FNV-1a hash of the
//! canonical path's UTF-8 bytes, stable across releases and platforms (C001-REQ-0906). A key
//! collision is resolved by `project.json`, which records the canonical path of its directory.

use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::atomic;
use super::dir::create_private_dir;

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The 64-bit FNV-1a hash of `bytes`.
#[must_use]
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET_BASIS, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}

/// The project key of a canonical path.
#[must_use]
pub fn project_key(canonical: &str) -> String {
    format!("{:016x}", fnv1a64(canonical.as_bytes()))
}

/// The canonical path of a directory: absolute, `.` and `..` and symbolic links resolved; on
/// Windows without the `\\?\` prefix of a drive path and with an upper-case drive letter. A path
/// that is not valid Unicode is encoded lossily (keys only).
///
/// # Errors
///
/// Any error of `std::fs::canonicalize`, such as a missing path.
pub fn canonical_path(path: &Path) -> io::Result<String> {
    let resolved = std::fs::canonicalize(path)?;
    Ok(normalise(&resolved.to_string_lossy()))
}

/// Removes the verbatim prefix of a Windows drive path and upper-cases its drive letter.
fn normalise(text: &str) -> String {
    let rest = text.strip_prefix(r"\\?\").unwrap_or(text);
    let bytes = rest.as_bytes();
    let is_drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if is_drive {
        let mut out = String::with_capacity(rest.len());
        out.push(char::from(bytes[0].to_ascii_uppercase()));
        out.push_str(&rest[1..]);
        out
    } else {
        text.to_owned()
    }
}

/// The project directory of `canonical` under `storage`: `projects/<key>`, or `<key>-1`, `<key>-2`,
/// … when another path owns the key; the first directory whose `project.json` names `canonical`,
/// or that does not exist yet, is used. A new directory is created (mode 0700) with its
/// `project.json` (mode 0600).
///
/// # Errors
///
/// Any error creating the directory or writing `project.json`.
pub async fn project_dir(storage: &Path, canonical: &str) -> io::Result<PathBuf> {
    let storage = storage.to_path_buf();
    let canonical = canonical.to_owned();
    tokio::task::spawn_blocking(move || project_dir_blocking(&storage, &canonical))
        .await
        .map_err(io::Error::other)?
}

/// [`project_dir`] for callers already on a blocking thread.
///
/// # Errors
///
/// Any error creating the directory or writing `project.json`.
pub fn project_dir_blocking(storage: &Path, canonical: &str) -> io::Result<PathBuf> {
    let projects = storage.join("projects");
    let key = project_key(canonical);
    for suffix in 0u32.. {
        let name = if suffix == 0 {
            key.clone()
        } else {
            format!("{key}-{suffix}")
        };
        let dir = projects.join(name);
        match recorded_path(&dir.join("project.json"))? {
            Some(recorded) if recorded == canonical => return Ok(dir),
            Some(_) => {}
            None if dir.join("project.json").exists() => {} // unreadable record: skip the key
            None => {
                create_private_dir(&dir)?;
                let mut claimed = false;
                atomic::update_blocking(
                    &dir.join("project.json"),
                    atomic::UPDATE_LOCK_TIMEOUT,
                    |current| {
                        // Another process may have claimed the directory between the check and the lock.
                        let owner = current
                            .as_deref()
                            .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
                            .and_then(|v| v["path"].as_str().map(str::to_owned));
                        match owner {
                            Some(owner) => {
                                claimed = owner == canonical;
                                Ok(current.unwrap_or_default())
                            }
                            None => {
                                claimed = true;
                                serde_json::to_vec(&json!({"v": 1, "path": canonical}))
                                    .map_err(io::Error::other)
                            }
                        }
                    },
                )?;
                if claimed {
                    return Ok(dir);
                }
            }
        }
    }
    Err(io::Error::other("no free project directory"))
}

/// The existing project directory of `canonical` under `storage`, without creating anything
/// (C001-IF-010 §1: never created on a read); `None` when no `projects/<key>[-n]` directory
/// records it yet.
///
/// # Errors
///
/// An I/O error reading a `project.json` other than a missing file.
pub fn find_project_dir(storage: &Path, canonical: &str) -> io::Result<Option<PathBuf>> {
    let projects = storage.join("projects");
    let key = project_key(canonical);
    for suffix in 0u32.. {
        let name = if suffix == 0 {
            key.clone()
        } else {
            format!("{key}-{suffix}")
        };
        let dir = projects.join(name);
        match recorded_path(&dir.join("project.json"))? {
            Some(recorded) if recorded == canonical => return Ok(Some(dir)),
            Some(_) => {}
            None if dir.join("project.json").exists() => {}
            None => return Ok(None),
        }
    }
    Ok(None)
}

/// The path recorded in a `project.json`, `None` when the file is missing or unreadable.
fn recorded_path(file: &Path) -> io::Result<Option<String>> {
    match std::fs::read(file) {
        Ok(bytes) => Ok(serde_json::from_slice::<Value>(&bytes)
            .ok()
            .and_then(|v| v["path"].as_str().map(str::to_owned))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::normalise;

    #[test]
    fn store_normalise_strips_the_verbatim_prefix_of_drive_paths_only() {
        assert_eq!(normalise(r"\\?\c:\Users\me"), r"C:\Users\me");
        assert_eq!(normalise(r"d:\x"), r"D:\x");
        assert_eq!(normalise(r"\\?\UNC\server\share"), r"\\?\UNC\server\share");
        assert_eq!(normalise("/home/me"), "/home/me");
    }
}
