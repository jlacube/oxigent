//! The directory report file of each command (C001-T-052; C001-IF-012 §9 "Directory report
//! file" steps 1 to 5, "Epilogue").
//!
//! Before a command starts, a new empty file `oxigent-cwd-<UUID v4>` is created exclusively in
//! the host's temporary directory (mode 0600 on Unix); its path goes to the shell in
//! `OXIGENT_CWD_FILE`, set after the environment overlay. The epilogue writes the final directory
//! there. When the process tree is empty the runtime reads the entry without following a link
//! and without blocking, at most [`READ_CAP`] bytes, and deletes it in every outcome.

use std::io::Read;
use std::path::{Path, PathBuf};

/// The variable that names the report file (C001-IF-001 §11).
pub const VARIABLE: &str = "OXIGENT_CWD_FILE";

/// The longest directory report, in bytes.
pub const MAX_REPORT: usize = 131_072;

/// The bytes read at most: one more than the longest report.
pub const READ_CAP: u64 = 131_074;

/// The epilogue: keeps the command's status, writes the final directory, exits with the status.
#[must_use]
pub fn epilogue() -> &'static str {
    if cfg!(windows) {
        r#"oxigent_status=$?; set +eu; { builtin pwd -W >| "$OXIGENT_CWD_FILE"; } 2>/dev/null; exit "$oxigent_status""#
    } else {
        r#"oxigent_status=$?; set +eu; { builtin pwd -P >| "$OXIGENT_CWD_FILE"; } 2>/dev/null; exit "$oxigent_status""#
    }
}

/// What a command's report file gave (step 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// No report: nothing at the path, or an empty regular file (or the runtime stopped the call).
    None,
    /// A directory report: an existing directory named by an absolute path.
    Directory(PathBuf),
    /// Anything else.
    Bad,
}

/// One command's report file.
#[derive(Debug)]
pub struct ReportFile {
    path: PathBuf,
}

impl ReportFile {
    /// Creates the file exclusively in the host's temporary directory.
    ///
    /// # Errors
    ///
    /// The I/O error of the creation.
    pub fn create() -> std::io::Result<Self> {
        let dir = std::env::temp_dir();
        loop {
            let name = format!("oxigent-cwd-{}", oxigent_protocol::MessageId::new_random());
            let path = dir.join(name);
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            match options.open(&path) {
                Ok(_) => return Ok(Self { path }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
    }

    /// The file's path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the report (step 3, cases 2 and 3).
    #[must_use]
    pub fn read(&self) -> Report {
        let Ok(meta) = std::fs::symlink_metadata(&self.path) else {
            return Report::None;
        };
        if meta.file_type().is_file() && meta.len() == 0 {
            return Report::None;
        }
        if !meta.file_type().is_file() {
            return Report::Bad;
        }
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(
                nix::fcntl::OFlag::O_NOFOLLOW.bits() | nix::fcntl::OFlag::O_NONBLOCK.bits(),
            );
        }
        let Ok(file) = options.open(&self.path) else {
            return Report::Bad;
        };
        if !file.metadata().is_ok_and(|m| m.is_file()) {
            return Report::Bad;
        }
        let mut content = Vec::new();
        if file.take(READ_CAP).read_to_end(&mut content).is_err() {
            return Report::Bad;
        }
        if content.is_empty() {
            return Report::None;
        }
        if content.last() == Some(&b'\n') {
            content.pop();
        }
        if content.len() > MAX_REPORT || content.is_empty() || content.contains(&b'\n') {
            return Report::Bad;
        }
        match super::paths::report_path(&content) {
            Some(dir) if dir.is_dir() => Report::Directory(dir),
            _ => Report::Bad,
        }
    }
}

impl Drop for ReportFile {
    fn drop(&mut self) {
        // Step 5: deleted in every outcome; a failed deletion is ignored. A directory the command
        // put there is removed too.
        if std::fs::symlink_metadata(&self.path).is_ok_and(|m| m.is_dir()) {
            let _ = std::fs::remove_dir(&self.path);
        } else {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
