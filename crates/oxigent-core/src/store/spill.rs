//! Spill directories (C001-T-054; C001-IF-010 §7).
//!
//! A persisted session spills into `projects/<key>/spill/<session-id>/` under the storage
//! directory, created on the first spill with owner-only modes (0700 directories, 0600 files on
//! Unix). The temporary per-query directory for persistence off comes with C001-T-071.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use oxigent_protocol::SessionId;

/// Called once with the directory when it is created: the read grant of step 1a.
pub type OnCreate = Box<dyn Fn(&Path) + Send + Sync>;

/// The spill directory of one session.
pub struct SpillDir {
    storage: PathBuf,
    cwd: PathBuf,
    session_id: SessionId,
    created: OnceLock<PathBuf>,
    on_create: std::sync::Mutex<Option<OnCreate>>,
}

impl std::fmt::Debug for SpillDir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpillDir")
            .field("storage", &self.storage)
            .field("session_id", &self.session_id)
            .field("created", &self.created.get())
            .finish_non_exhaustive()
    }
}

impl SpillDir {
    /// The persistent spill directory of `session_id` for the project of `cwd` under `storage`.
    #[must_use]
    pub fn persistent(storage: &Path, cwd: &Path, session_id: SessionId) -> Self {
        Self {
            storage: storage.to_path_buf(),
            cwd: cwd.to_path_buf(),
            session_id,
            created: OnceLock::new(),
            on_create: std::sync::Mutex::new(None),
        }
    }

    /// Calls `hook` with the directory when it is created (the permission engine's read grant of
    /// step 1a, C001-REQ-0324).
    pub fn on_create(&self, hook: OnCreate) {
        *self
            .on_create
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(hook);
    }

    /// The directory, created on first use with owner-only modes. Blocking: it writes the file
    /// system.
    ///
    /// # Errors
    ///
    /// The I/O error of the creation.
    pub fn dir(&self) -> io::Result<PathBuf> {
        if let Some(dir) = self.created.get() {
            return Ok(dir.clone());
        }
        let canonical = crate::store::key::canonical_path(&self.cwd)?;
        let project = crate::store::key::project_dir_blocking(&self.storage, &canonical)?;
        let spill = project.join("spill");
        let dir = spill.join(self.session_id.to_string());
        std::fs::create_dir_all(&dir)?;
        owner_only_dir(&spill)?;
        owner_only_dir(&dir)?;
        let dir = self.created.get_or_init(|| dir).clone();
        if let Some(hook) = self
            .on_create
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            hook(&dir);
        }
        Ok(dir)
    }

    /// Writes `bytes` to the file `name` of the directory (mode 0600 on Unix); returns its path.
    ///
    /// # Errors
    ///
    /// The I/O error of the write.
    pub fn write(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.dir()?.join(sanitise(name));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        io::Write::write_all(&mut options.open(&path)?, bytes)?;
        Ok(path)
    }
}

/// A file name from `name`: ASCII letters, digits, `-`, `_` and `.` kept, anything else `_`, and
/// never a name that walks out of the directory.
#[must_use]
pub fn sanitise(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_start_matches('.');
    if trimmed.is_empty() {
        "spill".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(unix)]
fn owner_only_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn owner_only_dir(_dir: &Path) -> io::Result<()> {
    Ok(())
}
