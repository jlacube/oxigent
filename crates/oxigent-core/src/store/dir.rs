//! The storage directory (C001-IF-010 §1) and owner-only creation of directories and files
//! (C001-IF-010 §2).
//!
//! Modes are set at creation (`DirBuilder` and `OpenOptions` modes), never by a later `chmod`, so
//! the umask cannot widen them. On Windows files inherit the access control list of their parent.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Mode of every directory the runtime creates on Linux and macOS.
pub const DIR_MODE: u32 = 0o700;
/// Mode of every file the runtime creates on Linux and macOS.
pub const FILE_MODE: u32 = 0o600;

/// The storage directory: `option` when set (C001-REQ-0808), else `.oxigent` in the user's home
/// directory. Never creates it: the directory is created on the first write.
///
/// # Errors
///
/// [`io::ErrorKind::NotFound`] when no option is set and the home directory is unknown.
pub fn resolve(option: Option<&Path>) -> io::Result<PathBuf> {
    resolve_with(option, std::env::home_dir)
}

/// [`resolve`] with the home directory given by `home`, a resolver that tests replace
/// (C001-TS-0948); production passes `std::env::home_dir`.
///
/// # Errors
///
/// [`io::ErrorKind::NotFound`] when no option is set and `home` returns none.
pub fn resolve_with(
    option: Option<&Path>,
    home: impl FnOnce() -> Option<PathBuf>,
) -> io::Result<PathBuf> {
    match option {
        Some(dir) => Ok(dir.to_path_buf()),
        None => home()
            .map(|home| home.join(".oxigent"))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no home directory")),
    }
}

/// Creates `dir` and its missing parents with mode 0700 on Unix; an existing directory is kept
/// as it is.
///
/// # Errors
///
/// Any error of the directory creation.
pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(DIR_MODE);
    }
    builder.create(dir)
}

/// Open options that create a file with mode 0600 on Unix.
#[must_use]
pub fn private_file_options() -> OpenOptions {
    #[cfg_attr(not(unix), allow(unused_mut))] // the mode is set on Unix only
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(FILE_MODE);
    }
    options
}

/// Opens `path` for writing, creating it with mode 0600 on Unix, without truncating it; its parent
/// directory is created first (mode 0700). Used for lock files.
///
/// # Errors
///
/// Any error of the directory creation or the open.
pub fn open_lock_file(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent() {
        create_private_dir(parent)?;
    }
    private_file_options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}
