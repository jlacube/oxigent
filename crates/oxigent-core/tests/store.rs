//! C001-TC-029, module level (C001-T-031): the shared file conventions of C001-IF-010 — storage
//! directory resolution (§1), canonical path and project key (§3), session and update locks (§5),
//! atomic replace (§6) and owner-only modes under umask 0022 (§2, C001-REQ-0828, C001-NFR-007).
//! This part runs no acceptance scenario: C001-T-036 adds C001-TS-0809 and C001-T-046 adds
//! C001-TS-0837 to this file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use oxigent_core::store::atomic::{update, update_with};
use oxigent_core::store::dir::{create_private_dir, resolve};
use oxigent_core::store::key::{canonical_path, fnv1a64, project_dir, project_key};
use oxigent_core::store::lock::{LockError, SessionLock};

/// A fresh empty directory under the system temporary directory, unique per call.
fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-store-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Sets the umask of the test process to 0022 (C001-NFR-007 method); a no-op elsewhere.
fn umask_0022() {
    #[cfg(unix)]
    {
        use nix::sys::stat::{Mode, umask};
        umask(Mode::from_bits_truncate(0o022));
    }
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

// ---- §3 project key -------------------------------------------------------------------------

#[test]
fn store_fnv1a_matches_the_reference_vectors() {
    // Reference vectors of 64-bit FNV-1a (offset basis 0xcbf29ce484222325, prime 0x100000001b3).
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn store_project_key_is_16_lowercase_hex_digits_of_the_utf8_path() {
    // Vectors computed independently from the C001-IF-010 §3 definition.
    assert_eq!(project_key("/home/user/project"), "f8a71a04e8340307");
    assert_eq!(project_key(r"C:\Users\user\project"), "7c0c5a2e9ea27dfe");
    assert_eq!(project_key("/home/user/proj\u{e9}"), "a68f6cef86bec431");
    assert_eq!(project_key(""), "cbf29ce484222325");
}

#[test]
fn store_canonical_path_resolves_dots_and_is_absolute() {
    let root = temp_dir("canon");
    std::fs::create_dir_all(root.join("a/b")).unwrap();
    let dotted = root.join("a").join("b").join("..").join(".");
    let canonical = canonical_path(&dotted).unwrap();
    assert_eq!(canonical, canonical_path(&root.join("a")).unwrap());
    assert!(Path::new(&canonical).is_absolute(), "{canonical}");
    assert!(!canonical.contains(".."), "{canonical}");
    if cfg!(windows) {
        assert!(
            !canonical.starts_with(r"\\?\"),
            "verbatim prefix removed: {canonical}"
        );
        let drive = canonical.chars().next().unwrap();
        assert!(
            drive.is_ascii_uppercase(),
            "upper-case drive letter: {canonical}"
        );
        assert_eq!(&canonical[1..3], r":\");
    }
    assert!(canonical_path(&root.join("missing")).is_err());
}

#[tokio::test]
async fn store_project_dir_records_the_path_and_skips_colliding_keys() {
    umask_0022();
    let storage = temp_dir("projects");
    let path = "/work/project-a";
    let key = project_key(path);
    // Another path already owns the key's directory: the next free suffix is used.
    let taken = storage.join("projects").join(&key);
    create_private_dir(&taken).unwrap();
    std::fs::write(
        taken.join("project.json"),
        r#"{"v":1,"path":"/work/other"}"#,
    )
    .unwrap();

    let dir = project_dir(&storage, path).await.unwrap();
    assert_eq!(dir, storage.join("projects").join(format!("{key}-1")));
    let recorded: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("project.json")).unwrap()).unwrap();
    assert_eq!(recorded, serde_json::json!({"v": 1, "path": path}));
    // The same path finds the same directory again; a third path gets its own key.
    assert_eq!(project_dir(&storage, path).await.unwrap(), dir);
    let other = project_dir(&storage, "/work/other").await.unwrap();
    assert_eq!(
        other,
        storage.join("projects").join(project_key("/work/other"))
    );
    #[cfg(unix)]
    {
        assert_eq!(mode(&storage.join("projects")), 0o700);
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(mode(&dir.join("project.json")), 0o600);
    }
}

// ---- §1 storage directory -------------------------------------------------------------------

#[test]
fn store_storage_dir_is_the_option_else_dot_oxigent_in_home() {
    let option = temp_dir("option").join("tenant-a");
    assert_eq!(resolve(Some(&option)).unwrap(), option);
    assert!(!option.exists(), "never created on a read");
    if let Some(home) = std::env::home_dir() {
        assert_eq!(resolve(None).unwrap(), home.join(".oxigent"));
    }
}

#[test]
fn store_private_dirs_are_0700_under_umask_0022() {
    umask_0022();
    let root = temp_dir("private");
    let nested = root.join("storage").join("projects").join("k");
    create_private_dir(&nested).unwrap();
    assert!(nested.is_dir());
    create_private_dir(&nested).unwrap(); // existing: no error
    #[cfg(unix)]
    {
        assert_eq!(mode(&root.join("storage")), 0o700);
        assert_eq!(mode(&root.join("storage").join("projects")), 0o700);
        assert_eq!(mode(&nested), 0o700);
    }
}

// ---- §6 atomic replace ----------------------------------------------------------------------

#[tokio::test]
async fn store_update_creates_owner_only_files_and_leaves_no_temporary() {
    umask_0022();
    let storage = temp_dir("update").join("storage");
    let target = storage.join("settings.json");
    update(&target, |current| {
        assert!(current.is_none(), "no file yet");
        Ok(br#"{"model":"m"}"#.to_vec())
    })
    .await
    .unwrap();
    update(&target, |current| {
        let mut value: serde_json::Value = serde_json::from_slice(&current.unwrap()).unwrap();
        value["env"] = serde_json::json!({"A": "1"});
        Ok(serde_json::to_vec(&value).unwrap())
    })
    .await
    .unwrap();
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&target).unwrap()).unwrap();
    assert_eq!(value, serde_json::json!({"model": "m", "env": {"A": "1"}}));
    let names: Vec<String> = std::fs::read_dir(&storage)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|n| !n.contains(".tmp-")),
        "temporaries renamed or removed: {names:?}"
    );
    assert!(
        names.contains(&"settings.json.lock".to_owned()),
        "{names:?}"
    );
    #[cfg(unix)]
    {
        assert_eq!(mode(&storage), 0o700);
        assert_eq!(mode(&target), 0o600);
        assert_eq!(mode(&storage.join("settings.json.lock")), 0o600);
    }
}

#[tokio::test]
async fn store_update_failure_leaves_the_target_unchanged() {
    let dir = temp_dir("fail");
    let target = dir.join("trust.json");
    std::fs::write(&target, b"old").unwrap();
    let err = update(&target, |_| Err(std::io::Error::other("refused")))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "refused");
    assert_eq!(std::fs::read(&target).unwrap(), b"old");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn store_two_concurrent_writers_end_with_one_complete_file() {
    const UPDATES: u64 = 15;
    let dir = temp_dir("writers");
    let target = dir.join("permissions.json");
    let writer = |name: &'static str| {
        let target = target.clone();
        tokio::spawn(async move {
            // Few, small updates: the specified 50 ms polling of the lock (C001-IF-010 §5) lets a
            // writer that re-locks at once starve the other past 5 s on a slow CI disk.
            for _ in 0..UPDATES {
                update(&target, move |current| {
                    let mut value: serde_json::Value = match current {
                        Some(bytes) => serde_json::from_slice(&bytes).unwrap(),
                        None => serde_json::json!({}),
                    };
                    let count = value[name].as_u64().unwrap_or(0);
                    value[name] = (count + 1).into();
                    // A large body makes a torn write visible to the reader.
                    value["padding"] = "x".repeat(16 * 1024).into();
                    Ok(serde_json::to_vec(&value).unwrap())
                })
                .await
                .unwrap();
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
    };
    // D-064 (cnd-0049): the reader runs until both writers have ended, then reads once more, so
    // under load it cannot finish before the first write and count nothing.
    let writers_done = Arc::new(AtomicBool::new(false));
    let reader = {
        let target = target.clone();
        let writers_done = Arc::clone(&writers_done);
        tokio::task::spawn_blocking(move || {
            let mut reads = 0;
            loop {
                let last = writers_done.load(Ordering::SeqCst);
                if let Ok(bytes) = std::fs::read(&target) {
                    serde_json::from_slice::<serde_json::Value>(&bytes)
                        .expect("a reader sees the old or the new content, never a mix");
                    reads += 1;
                }
                if last {
                    return reads;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        })
    };
    let (a, b) = (writer("a"), writer("b"));
    a.await.unwrap();
    b.await.unwrap();
    writers_done.store(true, Ordering::SeqCst);
    assert!(reader.await.unwrap() > 0, "at least one successful read");
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&target).unwrap()).unwrap();
    assert_eq!(value["a"], UPDATES, "no lost update");
    assert_eq!(value["b"], UPDATES, "no lost update");
}

#[tokio::test]
async fn store_update_times_out_while_another_holder_keeps_the_lock() {
    let dir = temp_dir("timeout");
    let target = dir.join("settings.json");
    std::fs::write(&target, b"{}").unwrap();
    let holder = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("settings.json.lock"))
        .unwrap();
    holder.lock().unwrap();
    let err = update_with(&target, Duration::from_millis(200), |_| Ok(b"new".to_vec()))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert_eq!(
        std::fs::read(&target).unwrap(),
        b"{}",
        "the update is not saved"
    );
    holder.unlock().unwrap();
    update_with(&target, Duration::from_millis(200), |_| Ok(b"new".to_vec()))
        .await
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"new");
}

// ---- §5 session lock ------------------------------------------------------------------------

#[test]
fn store_session_lock_refuses_a_second_holder_and_is_released_on_drop() {
    umask_0022();
    let sessions = temp_dir("session").join("sessions");
    let path = sessions.join("0b6f7c5e-0000-4000-8000-000000000001.lock");
    let first = SessionLock::try_acquire(&path).unwrap();
    assert!(matches!(
        SessionLock::try_acquire(&path),
        Err(LockError::InUse)
    ));
    #[cfg(unix)]
    {
        assert_eq!(mode(&sessions), 0o700);
        assert_eq!(mode(&path), 0o600);
    }
    drop(first);
    let again = SessionLock::try_acquire(&path).unwrap();
    assert_eq!(again.path(), path);
}

// ---- C001-T-036 extension: C001-TS-0809, two tenants in one process ---------------------------

mod common;

#[test]
fn store_two_tenants_in_one_process_stay_isolated_ts_0809() {
    use common::settings::{Project, cloned, recorded};
    use oxigent_core::permission::engine::Outcome;
    use oxigent_core::settings::sources::Source;
    let a = Project::new("tenant-a");
    let b = Project::new("tenant-b");
    // One cloned repository, two storage directories.
    a.project(cloned());
    let shared_cwd = a.cwd.clone();
    oxigent_core::trust::remember(&a.storage, &canonical_path(&shared_cwd).unwrap()).unwrap();
    let curl = serde_json::json!({"command": "curl https://example.com/"});
    let (cwd_a, cwd_b) = (shared_cwd.clone(), shared_cwd.clone());
    let curl_a = curl.clone();
    let tenant_a = std::thread::spawn(move || {
        let s = a.start(
            &cwd_a,
            &[Source::Project],
            recorded(&a.storage, &cwd_a),
            None,
            None,
        );
        s.engine.decide("Bash", &curl_a)
    });
    let tenant_b = std::thread::spawn(move || {
        let s = b.start(
            &cwd_b,
            &[Source::Project],
            recorded(&b.storage, &cwd_b),
            None,
            None,
        );
        s.engine.decide("Bash", &curl)
    });
    assert_eq!(
        tenant_a.join().unwrap(),
        Outcome::Allow,
        "tenant A runs it silently"
    );
    assert!(
        matches!(tenant_b.join().unwrap(), Outcome::Ask(_)),
        "tenant B is asked"
    );
}

#[test]
fn store_modes_of_trust_and_saved_updates_under_umask_0022_ts_0837() {
    use oxigent_core::settings::save::{save, target_file};
    use oxigent_protocol::{
        PermissionUpdate, PermissionUpdateKind, RuleBehavior, UpdateDestination,
    };
    umask_0022();
    let root = temp_dir("ts0837");
    let storage = root.join("home-u").join(".oxigent");
    let cwd = temp_dir("ts0837-proj");
    let canonical = canonical_path(&cwd).unwrap();
    oxigent_core::trust::remember(&storage, &canonical).unwrap();
    let update = |dest| {
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules: vec!["Bash(make x)".parse().unwrap()],
            },
            dest,
        )
    };
    for dest in [UpdateDestination::User, UpdateDestination::Local] {
        let file = target_file(dest, &storage, &canonical).unwrap().unwrap();
        save(&file, &update(dest)).unwrap();
    }
    #[cfg(unix)]
    {
        let saved = target_file(UpdateDestination::Local, &storage, &canonical)
            .unwrap()
            .unwrap();
        for file in [
            storage.join("settings.json"),
            storage.join("trust.json"),
            saved.clone(),
        ] {
            assert_eq!(mode(&file), 0o600, "{}", file.display());
        }
        for dir in [
            storage.clone(),
            storage.join("projects"),
            saved.parent().unwrap().to_path_buf(),
        ] {
            assert_eq!(mode(&dir), 0o700, "{}", dir.display());
        }
    }
}
