//! C001-TC-113 (C001-T-134): Bash words checked as the file the shell opens, through the Git Bash
//! mount table and the shell's own `HOME` (C001-IF-011 §8 "Git Bash paths without a drive", "`~`
//! in Bash words"; defects D-021, D-022; C001-REQ-0773, C001-REQ-0774).
//!
//! Every file this binary creates under the temporary directory carries the prefix `<U>`
//! (`oxi-`, the check or scenario, the process ID), so its tests can run at the same time.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[cfg(windows)]
mod windows {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use oxigent_core::process::shell::{HostEnv, locate};

    /// The fixed script of the session query (C001-IF-011 §8 "Git Bash paths without a drive"
    /// item 3): shell builtins only; the `HOME` record, then `/proc/mounts`.
    const QUERY: &str = r#"if [ "${HOME+set}" = set ]; then printf 'H%s\0' "$HOME"; else printf 'U\0'; fi; while IFS= read -r l || [ -n "$l" ]; do printf '%s\n' "$l"; done < /proc/mounts"#;

    fn git_bash() -> PathBuf {
        locate(None, &HostEnv::from_process())
            .expect("Git Bash")
            .path
    }

    /// `<U>`: unique to the check and the process.
    fn unique(check: &str) -> String {
        format!("oxi-{check}-{}", std::process::id())
    }

    /// The session query as item 3 starts it, with `env` changes applied to this process's
    /// environment: its standard output.
    fn query(env: &[(&str, Option<&Path>)]) -> Vec<u8> {
        let mut command = Command::new(git_bash());
        command
            .args(["--noprofile", "--norc", "-c", QUERY])
            .env_remove("BASH_ENV")
            .env_remove("ENV")
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .stdout(Stdio::piped());
        for (name, value) in env {
            match value {
                Some(v) => command.env(name, v),
                None => command.env_remove(name),
            };
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "the query exits 0: {output:?}");
        output.stdout
    }

    fn visible(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).replace('\0', "<NUL>")
    }

    /// Check (f) of C001-TC-113 (critic CR-36): the output format of item 3.
    #[test]
    fn gitbash_session_query_format() {
        let u = unique("f");
        let root = std::env::temp_dir();
        let home = root.join(format!("{u} h"));
        let tmp = root.join(format!("{u} t"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&tmp).unwrap();
        let out = query(&[
            ("HOME", Some(&home)),
            ("TMP", Some(&tmp)),
            ("TEMP", Some(&tmp)),
        ]);
        println!("session query output: {}", visible(&out));
        // The HOME record: `H`, the value read whole up to the first NUL.
        assert_eq!(out.first(), Some(&b'H'), "an H record first");
        let nul = out.iter().position(|b| *b == 0).expect("a NUL byte");
        let value = String::from_utf8_lossy(&out[1..nul]).into_owned();
        assert!(
            value.ends_with(&format!("{u} h")),
            "HOME read whole: {value:?}"
        );
        // The mount table after it: the last five fields (mount point, type, options, two
        // numbers) and an entry for `/`.
        let table = String::from_utf8_lossy(&out[nul + 1..]).into_owned();
        let mut root_entry = false;
        let mut differences = Vec::new();
        for line in table.lines() {
            let fields: Vec<&str> = line.rsplitn(6, ' ').collect();
            assert_eq!(fields.len(), 6, "at least six fields: {line:?}");
            assert!(fields[0].parse::<u32>().is_ok() && fields[1].parse::<u32>().is_ok());
            root_entry |= fields[4] == "/";
            if fields[5].contains(' ') {
                differences.push(format!("unescaped space in the Windows path: {line}"));
            }
            if fields[4] == "/tmp" && !line.contains(&format!("{u}\\040t")) {
                differences.push(format!("/tmp does not follow TMP/TEMP: {line}"));
            }
        }
        assert!(root_entry, "an entry for /: {table}");
        // Differences from item 3 are defect D-038 (raised by C001-T-134 step 1c); they are
        // printed for the task report until its answer decides the format.
        for difference in &differences {
            println!("D-038: {difference}");
        }
        // With HOME removed: a `U` record, or the `H` record Git for Windows sets.
        let out = query(&[("HOME", None)]);
        match out.first() {
            Some(b'U') => println!("HOME removed: U record"),
            Some(b'H') => println!(
                "HOME removed: H record set by Git for Windows: {}",
                visible(&out[..out.iter().position(|b| *b == 0).unwrap_or(out.len())])
            ),
            other => panic!("HOME removed: record kind {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&home);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Check (g) of C001-TC-113 (critic CR-36): whether Git Bash opens `/cygdrive/<letter>/…`
    /// as `<LETTER>:\…`, and whether the mount table lists `/cygdrive`. The outcome is recorded in
    /// the task report.
    #[test]
    fn gitbash_cygdrive_drive_form() {
        let u = unique("g");
        let file = std::env::temp_dir().join(format!("{u}-cyg.txt"));
        std::fs::write(&file, format!("cyg-{u}")).unwrap();
        let text = file.to_string_lossy().replace('\\', "/");
        let (letter, rest) = text.split_once(':').unwrap();
        let cygdrive = format!("/cygdrive/{}{rest}", letter.to_ascii_lowercase());
        let output = Command::new(git_bash())
            .args(["--noprofile", "--norc", "-c", &format!("cat '{cygdrive}'")])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&output.stdout).contains(&format!("cyg-{u}"));
        let table = query(&[]);
        let listed = String::from_utf8_lossy(&table).contains(" /cygdrive ");
        println!(
            "cygdrive: {cygdrive} opened as the drive file: {printed}; /cygdrive listed: {listed}"
        );
        let _ = std::fs::remove_file(&file);
    }
}
