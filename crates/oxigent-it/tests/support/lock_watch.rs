//! The lock watch of C001-TS-0977 and C001-TS-1382 (C001-T-141, Linux only): an inotify watch with
//! `IN_OPEN` on one directory, through the safe `nix::sys::inotify` module of the pinned `nix`
//! (feature `inotify`; docs/dependencies.md). The recorded file names are read without blocking.

use std::path::Path;

use nix::errno::Errno;
use nix::sys::inotify::{AddWatchFlags, InitFlags, Inotify};

/// An `IN_OPEN` watch on one directory.
pub struct LockWatch {
    inotify: Inotify,
}

impl LockWatch {
    /// Starts watching the opens of the files of `dir`.
    ///
    /// # Panics
    ///
    /// When the watch cannot be set up.
    pub fn on(dir: &Path) -> Self {
        let inotify = Inotify::init(InitFlags::IN_NONBLOCK | InitFlags::IN_CLOEXEC)
            .expect("create the inotify instance");
        inotify
            .add_watch(dir, AddWatchFlags::IN_OPEN)
            .expect("watch the directory");
        Self { inotify }
    }

    /// The names of the files opened since the watch started (or the last call), in order.
    ///
    /// # Panics
    ///
    /// On a read error other than "no event pending".
    pub fn opened(&self) -> Vec<String> {
        let mut names = Vec::new();
        loop {
            match self.inotify.read_events() {
                Ok(events) => names.extend(
                    events
                        .into_iter()
                        .filter_map(|e| e.name.map(|n| n.to_string_lossy().into_owned())),
                ),
                Err(Errno::EAGAIN) => return names,
                Err(e) => panic!("read the inotify events: {e}"),
            }
        }
    }
}
