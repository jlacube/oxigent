//! C001-TC-074 (C001-T-073): the project-context loader at module level, with crafted home,
//! storage and working directories: load order and sources, missing and bad files, the home
//! directory's Claude Code file, managed-policy paths, block comments and on-demand subdirectory
//! loading (C001-REQ-1107 to C001-REQ-1112; C001-IF-010 §8). The scenarios that need the model
//! requests and the file tools run in `crates/oxigent-it/tests/project_context.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::prompt::context::{ContextLoader, Sources};
use oxigent_protocol::{Diagnostic, DiagnosticLevel};

/// A crafted home directory with `.oxigent` as its storage directory, removed when dropped.
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "oxigent-ctx-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self, rel: &str) -> PathBuf {
        rel.split('/').fold(self.0.clone(), |p, part| p.join(part))
    }

    fn write(&self, rel: &str, content: impl AsRef<[u8]>) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn dir(&self, rel: &str) -> PathBuf {
        let path = self.path(rel);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn loader(&self, cwd: &Path, sources: Sources, diagnostics: Diagnostics) -> ContextLoader {
        ContextLoader::new(
            cwd,
            Some(&self.0),
            Some(&self.path(".oxigent")),
            sources,
            diagnostics,
        )
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ALL: Sources = Sources {
    user: true,
    project: true,
    local: true,
};

fn capture() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    (Diagnostics::new(sink, DiagnosticLevel::Warning), seen)
}

fn context_warnings(seen: &Mutex<Vec<Diagnostic>>) -> Vec<String> {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|d| d.code.as_deref() == Some("context.file_unreadable"))
        .map(|d| d.message.clone())
        .collect()
}

/// The markers of `text`, in order of their first appearance.
fn markers<'a>(text: &str, candidates: &[&'a str]) -> Vec<&'a str> {
    let mut found: Vec<(usize, &str)> = candidates
        .iter()
        .filter_map(|m| text.find(m).map(|i| (i, *m)))
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, m)| m).collect()
}

/// The files of C001-TS-1112.
fn full(home: &Home) -> PathBuf {
    home.write(".oxigent/CLAUDE.md", "U-RULE");
    home.write("repo/CLAUDE.md", "R-RULE");
    home.write("repo/.claude/CLAUDE.md", "RC-RULE");
    home.write("repo/CLAUDE.local.md", "RL-RULE");
    home.write("repo/app/CLAUDE.md", "A-RULE");
    home.dir("repo/app")
}

const RULES: [&str; 5] = ["U-RULE", "R-RULE", "RC-RULE", "RL-RULE", "A-RULE"];

#[test]
fn ts_1112_full_load_order_with_all_sources_enabled() {
    let home = Home::new("1112");
    let app = full(&home);
    let text = home
        .loader(&app, ALL, Diagnostics::disabled())
        .at_start()
        .unwrap();
    assert_eq!(markers(&text, &RULES), RULES);
}

#[test]
fn ts_1113_only_the_files_of_enabled_sources_are_loaded() {
    let home = Home::new("1113");
    let app = full(&home);
    let s = |user, project, local| Sources {
        user,
        project,
        local,
    };
    for (sources, expected) in [
        (s(true, false, false), vec!["U-RULE"]),
        (s(false, true, false), vec!["R-RULE", "RC-RULE", "A-RULE"]),
        (s(false, false, true), vec!["RL-RULE"]),
        (
            s(false, true, true),
            vec!["R-RULE", "RC-RULE", "RL-RULE", "A-RULE"],
        ),
    ] {
        let text = home
            .loader(&app, sources, Diagnostics::disabled())
            .at_start()
            .unwrap();
        assert_eq!(markers(&text, &RULES), expected, "{sources:?}");
    }
    assert!(
        home.loader(&app, Sources::default(), Diagnostics::disabled())
            .at_start()
            .is_none()
    );
}

#[test]
fn ts_1114_missing_files_are_skipped_silently() {
    let home = Home::new("1114");
    home.write("repo/app/CLAUDE.md", "A-RULE");
    let (diagnostics, seen) = capture();
    let text = home
        .loader(&home.path("repo/app"), ALL, diagnostics)
        .at_start()
        .unwrap();
    assert_eq!(markers(&text, &RULES), ["A-RULE"]);
    assert!(seen.lock().unwrap().is_empty());
}

/// The filesystem root cannot be written by a test: the loader's file list for a working
/// directory at the root is checked instead: the root's own files and no user memory file.
#[test]
fn ts_1115_working_directory_at_the_filesystem_root() {
    let root = std::env::temp_dir()
        .ancestors()
        .last()
        .unwrap()
        .to_path_buf();
    let sources = Sources { user: false, ..ALL };
    let loader = ContextLoader::new(&root, None, None, sources, Diagnostics::disabled());
    assert_eq!(
        loader.start_candidates(),
        [
            root.join("CLAUDE.md"),
            root.join(".claude").join("CLAUDE.md"),
            root.join("CLAUDE.local.md")
        ]
    );
}

#[test]
fn ts_1133_working_directory_equal_to_the_home_directory() {
    let home = Home::new("1133");
    home.write(".oxigent/CLAUDE.md", "U-RULE");
    home.write("CLAUDE.md", "HOME-PROJECT");
    home.write(".claude/CLAUDE.md", "CC-USER");
    home.write("CLAUDE.local.md", "HOME-LOCAL");
    let text = home
        .loader(&home.0, ALL, Diagnostics::disabled())
        .at_start()
        .unwrap();
    assert_eq!(
        markers(&text, &["U-RULE", "HOME-PROJECT", "HOME-LOCAL", "CC-USER"]),
        ["U-RULE", "HOME-PROJECT", "HOME-LOCAL"]
    );
}

#[test]
fn ts_1118_1119_1120_1134_block_comments_are_removed_and_the_rest_kept() {
    let rows: [(&str, &[&str], &[&str]); 9] = [
        (
            "Line A\n<!-- maintainer note -->\nLine B",
            &["Line A\nLine B"],
            &["maintainer note"],
        ),
        (
            "Keep me\n<!--\nHIDDEN-1\nHIDDEN-2\n-->\nKeep me too",
            &["Keep me\nKeep me too"],
            &["HIDDEN-1", "HIDDEN-2"],
        ),
        (
            "<!-- top -->\nBody rule\n<!-- bottom -->",
            &["Body rule"],
            &["top", "bottom"],
        ),
        (
            "Rule A\n   <!-- GONE -->\nRule B",
            &["Rule A", "Rule B"],
            &["GONE"],
        ),
        (
            "<!-- GONE --> KEPT-TAIL\nRule B",
            &["KEPT-TAIL", "Rule B"],
            &["GONE"],
        ),
        (
            "Use tabs <!-- INLINE-KEPT --> always",
            &["Use tabs <!-- INLINE-KEPT --> always"],
            &[],
        ),
        (
            "Rule A\n\n    <!-- CODE-KEPT -->\nRule B",
            &["<!-- CODE-KEPT -->"],
            &[],
        ),
        (
            "~~~\n<!-- FENCE-KEPT -->\n~~~",
            &["<!-- FENCE-KEPT -->"],
            &[],
        ),
        (
            "Rule A\n<!-- OPEN-KEPT\nRule B",
            &["<!-- OPEN-KEPT", "Rule A", "Rule B"],
            &[],
        ),
    ];
    for (content, held, gone) in rows {
        let home = Home::new("comments");
        home.write("repo/app/CLAUDE.md", content);
        let text = home
            .loader(&home.path("repo/app"), ALL, Diagnostics::disabled())
            .at_start()
            .unwrap();
        for h in held {
            assert!(text.contains(h), "{content:?}: {h:?} in {text}");
        }
        for g in gone {
            assert!(!text.contains(g), "{content:?}: {g:?} in {text}");
        }
    }
}

#[test]
fn ts_1127_the_own_user_memory_file_is_read_instead_of_claude_codes() {
    let home = Home::new("1127");
    home.write(".oxigent/CLAUDE.md", "OX-USER");
    home.write(".claude/CLAUDE.md", "CC-USER");
    let app = home.dir("repo/app");
    let loader = home.loader(&app, ALL, Diagnostics::disabled());
    let text = loader.at_start().unwrap();
    assert!(text.contains("OX-USER") && !text.contains("CC-USER"));
    // Neither the walk nor an on-demand load of the home directory's own directories reads it.
    assert!(
        !loader
            .start_candidates()
            .contains(&home.path(".claude/CLAUDE.md"))
    );
}

#[test]
fn ts_1128_the_walk_through_the_home_directory_skips_claude_codes_user_file() {
    let home = Home::new("1128");
    home.write("CLAUDE.md", "HOME-PROJECT");
    home.write(".claude/CLAUDE.md", "CC-USER");
    let app = home.dir("repo/app");
    let sources = Sources {
        project: true,
        ..Sources::default()
    };
    let text = home
        .loader(&app, sources, Diagnostics::disabled())
        .at_start()
        .unwrap();
    assert!(
        text.contains("HOME-PROJECT") && !text.contains("CC-USER"),
        "{text}"
    );
}

/// The managed-policy CLAUDE.md paths that RC-31 lists. A test does not write them on a
/// developer's machine: the loader's file list, for a working directory below the temporary
/// directory and with every source enabled, is shown to hold none of them, so none is opened.
#[test]
fn ts_1129_managed_policy_files_are_not_read() {
    let home = Home::new("1129");
    let app = home.dir("repo/app");
    let candidates = home
        .loader(&app, ALL, Diagnostics::disabled())
        .start_candidates();
    for policy in [
        "/etc/claude-code/CLAUDE.md",
        "/Library/Application Support/ClaudeCode/CLAUDE.md",
        r"C:\Program Files\ClaudeCode\CLAUDE.md",
        r"C:\ProgramData\ClaudeCode\CLAUDE.md",
    ] {
        assert!(!candidates.contains(&PathBuf::from(policy)), "{policy}");
    }
    // Every file read lies in the storage directory or in a directory on the way to `app`.
    for c in &candidates {
        let dir = c.parent().unwrap();
        let dir = if dir.ends_with(".claude") {
            dir.parent().unwrap()
        } else {
            dir
        };
        assert!(
            c.starts_with(home.path(".oxigent")) || app.starts_with(dir),
            "{}",
            c.display()
        );
    }
}

#[test]
fn ts_1130_the_bad_file_is_skipped_and_the_others_still_load() {
    let home = Home::new("1130");
    home.write("repo/CLAUDE.md", "R-RULE");
    home.write("repo/app/CLAUDE.md", [0xFF, 0xFE, 0x00, 0x41]);
    let bad = home.path("repo/app/CLAUDE.md");
    let (diagnostics, seen) = capture();
    let text = home
        .loader(&home.path("repo/app"), ALL, diagnostics)
        .at_start()
        .unwrap();
    assert!(text.contains("R-RULE"));
    let warnings = context_warnings(&seen);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains(&bad.display().to_string()),
        "{warnings:?}"
    );
}

#[cfg(unix)]
#[test]
fn ts_1130_a_file_with_mode_000_is_skipped_with_a_warning() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new("1130m");
    home.write("repo/CLAUDE.md", "R-RULE");
    home.write("repo/app/CLAUDE.md", "A-RULE");
    let bad = home.path("repo/app/CLAUDE.md");
    std::fs::set_permissions(&bad, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&bad).is_ok() {
        eprintln!("running as root: a mode-000 file stays readable; row skipped");
        return;
    }
    let (diagnostics, seen) = capture();
    let text = home
        .loader(&home.path("repo/app"), ALL, diagnostics)
        .at_start()
        .unwrap();
    assert!(text.contains("R-RULE") && !text.contains("A-RULE"));
    assert!(context_warnings(&seen)[0].contains(&bad.display().to_string()));
}

/// The working directory and the subdirectory files of C001-TS-1121.
fn subdirs(home: &Home) -> PathBuf {
    home.write("repo/app/src/CLAUDE.md", "S-RULE");
    home.write("repo/app/src/lib/CLAUDE.md", "L-RULE");
    home.write("repo/app/src/lib/x.rs", "fn x() {}");
    home.write("repo/app/src/lib/y.rs", "fn y() {}");
    home.dir("repo/app")
}

#[test]
fn ts_1121_1122_a_touch_loads_each_directory_on_the_way_once() {
    let home = Home::new("1121");
    let app = subdirs(&home);
    let loader = home.loader(&app, ALL, Diagnostics::disabled());
    let start = loader.at_start().unwrap_or_default();
    assert!(!start.contains("S-RULE") && !start.contains("L-RULE"));
    let text = loader.on_touch(Path::new("src/lib/x.rs")).unwrap();
    assert_eq!(markers(&text, &["S-RULE", "L-RULE"]), ["S-RULE", "L-RULE"]);
    assert!(loader.on_touch(Path::new("src/lib/y.rs")).is_none());
    // The absolute spelling of a loaded directory loads nothing either.
    assert!(
        loader
            .on_touch(&app.join("src").join("lib").join("x.rs"))
            .is_none()
    );
}

#[test]
fn ts_1123_concurrent_touches_in_one_subdirectory_load_its_context_once() {
    let home = Home::new("1123");
    let app = subdirs(&home);
    let loader = Arc::new(home.loader(&app, ALL, Diagnostics::disabled()));
    let handles: Vec<_> = ["a", "b", "c", "d"]
        .into_iter()
        .map(|name| {
            let loader = Arc::clone(&loader);
            std::thread::spawn(move || loader.on_touch(Path::new(&format!("src/lib/{name}.rs"))))
        })
        .collect();
    let texts: Vec<String> = handles
        .into_iter()
        .filter_map(|h| h.join().unwrap())
        .collect();
    let all = texts.join("\n");
    assert_eq!(all.matches("L-RULE").count(), 1, "{all}");
}

#[test]
fn ts_1124_files_outside_the_working_directory_load_no_context() {
    let home = Home::new("1124");
    let app = home.dir("repo/app");
    home.write("repo/other/CLAUDE.md", "OUTSIDE-RULE");
    home.write("repo/other/y.rs", "");
    home.write("shared/CLAUDE.md", "OUTSIDE-RULE");
    home.write("shared/z.txt", "");
    home.dir("repo/app/src");
    let loader = home.loader(&app, ALL, Diagnostics::disabled());
    for path in [
        PathBuf::from("../other/y.rs"),
        PathBuf::from("src/../../other/y.rs"),
        home.path("shared/z.txt"),
    ] {
        assert!(loader.on_touch(&path).is_none(), "{}", path.display());
    }
}

#[test]
fn ts_1125_a_file_directly_in_the_working_directory_adds_no_context() {
    let home = Home::new("1125");
    let app = full(&home);
    let loader = home.loader(&app, ALL, Diagnostics::disabled());
    assert!(loader.on_touch(Path::new("main.rs")).is_none());
    assert!(loader.on_touch(&app.join("main.rs")).is_none());
}

#[test]
fn ts_1126_on_demand_loading_respects_the_enabled_sources() {
    let home = Home::new("1126");
    home.write("repo/app/src/CLAUDE.md", "S-RULE");
    home.write("repo/app/src/CLAUDE.local.md", "SL-RULE");
    let app = home.dir("repo/app");
    let sources = Sources {
        project: true,
        ..Sources::default()
    };
    let text = home
        .loader(&app, sources, Diagnostics::disabled())
        .on_touch(Path::new("src/x.rs"))
        .unwrap();
    assert!(text.contains("S-RULE") && !text.contains("SL-RULE"));
}

#[test]
fn ts_1131_a_bad_subdirectory_file_is_skipped_with_a_warning() {
    let home = Home::new("1131");
    home.write("repo/app/src/CLAUDE.md", [0xFF, 0xFE, 0x00, 0x41]);
    let app = home.dir("repo/app");
    let (diagnostics, seen) = capture();
    assert!(
        home.loader(&app, ALL, diagnostics)
            .on_touch(Path::new("src/x.rs"))
            .is_none()
    );
    let warnings = context_warnings(&seen);
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].contains("CLAUDE.md") && warnings[0].contains("src"),
        "{warnings:?}"
    );
}

#[test]
fn ts_1135_on_demand_loading_under_the_home_directory_skips_claude_codes_file() {
    let home = Home::new("1135");
    home.write(".claude/CLAUDE.md", "CC-USER");
    home.write(".claude/notes.txt", "notes");
    let sources = Sources {
        project: true,
        ..Sources::default()
    };
    let loader = home.loader(&home.0, sources, Diagnostics::disabled());
    assert!(loader.at_start().is_none_or(|t| !t.contains("CC-USER")));
    assert!(
        loader
            .on_touch(&home.path(".claude/notes.txt"))
            .is_none_or(|t| !t.contains("CC-USER"))
    );
}
