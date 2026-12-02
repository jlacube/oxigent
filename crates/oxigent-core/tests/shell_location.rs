//! C001-TC-046 and C001-TC-047 (C001-T-048): the shell locator per platform (C001-REQ-0507,
//! C001-REQ-0519 to C001-REQ-0523). The rules read a `HostEnv`, so each scenario gives its own
//! `SHELL`, `PATH` and `ProgramFiles` values; where a scenario reads the shell's output, the test
//! runs the located shell with the scenario's command. "Git for Windows is not installed" is
//! stood in for by a `PATH` without `git.exe` and a `ProgramFiles` without `Git` (the runner
//! cannot uninstall it). The tool-result and query-level parts (error result of kind
//! `shell_not_found`, the result subtype) run with the Bash tool of C001-T-051; the start warning
//! (C001-TS-0545, C001-TS-0546) runs in `crates/oxigent/tests/shell_warning.rs`.
//!
//! Test names: `gitbash_` for `@windows-gitbash`, `nogitbash_` for `@windows-no-gitbash`
//! (`60-test-plan.md` §9).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[cfg(unix)]
mod unix {
    use std::process::Command;

    use oxigent_core::process::shell::{HostEnv, ShellKind, locate_unix};

    fn env(shell: Option<&str>) -> HostEnv {
        HostEnv {
            shell: shell.map(Into::into),
            path: std::env::var_os("PATH"),
            ..HostEnv::default()
        }
    }

    #[test]
    fn shell_selection_from_shell_ts_0513() {
        for (shell, name) in [
            (Some("/bin/bash"), "bash"),
            (Some("/bin/zsh"), "zsh"),
            (Some("/bin/sh"), "bash"),
            (None, "bash"),
        ] {
            if let Some(s) = shell
                && !std::path::Path::new(s).exists()
            {
                eprintln!("{s} is not installed on this runner; row skipped");
                continue;
            }
            let located = locate_unix(&env(shell)).unwrap();
            let expected = if name == "zsh" {
                ShellKind::Zsh
            } else {
                ShellKind::Bash
            };
            assert_eq!(located.kind, expected, "{shell:?}");
            let out = Command::new(&located.path)
                // As the Bash tool runs a command: through `eval` with a command after it, so the
                // shell does not replace itself with the last command (C001-IF-012 §9).
                .args(["-c", r#"eval "$1"; :"#, "oxigent", "ps -p $$ -o comm="])
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(stdout.trim_end().ends_with(name), "{shell:?}: {stdout:?}");
        }
    }

    #[test]
    fn shell_linux_or_macos_without_bash_ts_0544() {
        let empty = std::env::temp_dir().join(format!("oxigent-nobash-{}", std::process::id()));
        std::fs::create_dir_all(&empty).unwrap();
        let missing = locate_unix(&HostEnv {
            shell: Some("/bin/sh".into()),
            path: Some(empty.clone().into_os_string()),
            ..HostEnv::default()
        })
        .unwrap_err();
        assert_eq!(missing.searched, ["SHELL=/bin/sh", "bash on PATH"]);
        assert_eq!(
            missing.text(),
            "No shell found for the Bash tool. Searched: SHELL=/bin/sh, bash on PATH."
        );
    }
}

#[cfg(windows)]
mod windows {
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::OnceLock;

    use oxigent_core::process::shell::{HostEnv, ShellKind, locate_windows};

    fn program_files() -> PathBuf {
        PathBuf::from(std::env::var_os("ProgramFiles").unwrap())
    }

    fn system32() -> PathBuf {
        Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32")
    }

    fn host(path: &[&Path], program_files: &Path) -> HostEnv {
        HostEnv {
            path: Some(std::env::join_paths(path).unwrap()),
            program_files: Some(program_files.into()),
            ..HostEnv::from_process()
        }
    }

    /// A `ProgramFiles` directory without `Git`.
    fn empty_program_files() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxigent-nogit-pf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn run(bash: &Path, command: &str) -> String {
        let out = Command::new(bash).args(["-c", command]).output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        assert!(
            !stdout.is_empty(),
            "{} -c {command}: {}, stderr {}",
            bash.display(),
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        stdout
    }

    /// `cygpath -w /` of `bash`, without the trailing separator, in lower case.
    fn root_of(bash: &Path) -> String {
        run(bash, "cygpath -w /")
            .trim_end_matches('\\')
            .to_lowercase()
    }

    /// `cygpath -w /` of the portable copy's bash is P. The copy holds only the parts bash needs;
    /// a Git launcher that wants more of the installation to find its top level cannot start it,
    /// and then only the located path is checked (printed as a notice).
    fn assert_portable_root(bash: &Path, p: &Path) {
        let out = Command::new(bash)
            .args(["-c", "cygpath -w /"])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        if !out.status.success() && stderr.contains("Top-level not found") {
            eprintln!("notice: this Git launcher cannot start the partial portable copy: {stderr}");
            return;
        }
        assert_eq!(root_of(bash), lower(p));
    }

    fn lower(path: &Path) -> String {
        path.display()
            .to_string()
            .trim_end_matches('\\')
            .to_lowercase()
    }

    /// A portable Git for Windows in its own directory P: a copy of the parts of the installed one
    /// that `bin\bash.exe`, `cygpath` and `uname` need (`60-test-plan.md`: "a portable Git copy").
    fn portable_git() -> &'static Path {
        static P: OnceLock<PathBuf> = OnceLock::new();
        P.get_or_init(|| {
            let src = program_files().join("Git");
            let p =
                std::env::temp_dir().join(format!("oxigent-portable-git-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            for dir in ["bin", "cmd", "usr/bin", "mingw64/bin", "etc"] {
                std::fs::create_dir_all(p.join(dir)).unwrap();
            }
            std::fs::copy(src.join("bin/bash.exe"), p.join("bin/bash.exe")).unwrap();
            std::fs::copy(src.join("cmd/git.exe"), p.join("cmd/git.exe")).unwrap();
            // Newer launchers find the top level by the git.exe of mingw64\bin.
            let mingw_git = src.join("mingw64/bin/git.exe");
            if mingw_git.exists() {
                std::fs::copy(&mingw_git, p.join("mingw64/bin/git.exe")).unwrap();
            }
            for entry in std::fs::read_dir(src.join("usr/bin")).unwrap() {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
                if name.ends_with(".dll")
                    || ["bash.exe", "cygpath.exe", "uname.exe"].contains(&name.as_str())
                {
                    std::fs::copy(&path, p.join("usr/bin").join(&name)).unwrap();
                }
            }
            for entry in walk(&src.join("etc")) {
                let target = p
                    .join("etc")
                    .join(entry.strip_prefix(src.join("etc")).unwrap());
                std::fs::create_dir_all(target.parent().unwrap()).unwrap();
                std::fs::copy(&entry, target).unwrap();
            }
            p
        })
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else {
                out.push(path);
            }
        }
        out
    }

    fn standard_git_cmd() -> PathBuf {
        program_files().join("Git").join("cmd")
    }

    #[test]
    fn gitbash_the_shell_on_windows_is_git_bash_ts_0536() {
        let located = locate_windows(None, &HostEnv::from_process()).unwrap();
        assert_eq!(located.kind, ShellKind::Bash);
        let uname = run(&located.path, "uname -s");
        assert!(
            uname.starts_with("MINGW") || uname.starts_with("MSYS"),
            "{uname}"
        );
    }

    #[test]
    fn gitbash_use_a_portable_git_named_in_the_options_ts_0537() {
        let p = portable_git();
        let configured = p.join("bin").join("bash.exe");
        let env = host(&[&standard_git_cmd()], &program_files());
        let located = locate_windows(Some(&configured), &env).unwrap();
        assert_eq!(located.path, configured);
        assert_portable_root(&located.path, p);
    }

    #[test]
    fn nogitbash_a_configured_path_with_no_bash_exe_ts_0538() {
        let configured = Path::new(r"C:\nope\bash.exe");
        let missing = locate_windows(Some(configured), &HostEnv::from_process()).unwrap_err();
        assert_eq!(missing.searched, [r"C:\nope\bash.exe"]);
        assert_eq!(
            missing.text(),
            r"No shell found for the Bash tool. Searched: C:\nope\bash.exe."
        );
    }

    #[test]
    fn gitbash_locate_git_bash_from_the_first_git_exe_on_path_ts_0539() {
        // Row 1: the standard Git for Windows.
        let env = host(&[&standard_git_cmd()], &program_files());
        let located = locate_windows(None, &env).unwrap();
        assert_eq!(located.path, program_files().join(r"Git\bin\bash.exe"));
        assert_eq!(root_of(&located.path), lower(&program_files().join("Git")));
        // Row 2: the portable Git first on PATH.
        let p = portable_git();
        let env = host(&[&p.join("cmd"), &standard_git_cmd()], &program_files());
        let located = locate_windows(None, &env).unwrap();
        assert_eq!(located.path, p.join(r"bin\bash.exe"));
        assert_portable_root(&located.path, p);
    }

    #[test]
    fn gitbash_fall_back_to_program_files_ts_0540() {
        let env = host(&[&system32()], &program_files());
        let located = locate_windows(None, &env).unwrap();
        assert_eq!(located.path, program_files().join(r"Git\bin\bash.exe"));
        assert_eq!(root_of(&located.path), lower(&program_files().join("Git")));
    }

    #[test]
    fn nogitbash_the_wsl_launcher_first_on_path_is_not_used_ts_0541() {
        // The locator starts no process: it only reads paths, and never takes a bash.exe from
        // PATH, so neither System32\bash.exe nor wsl.exe can start.
        let pf = empty_program_files();
        let missing = locate_windows(None, &host(&[&system32()], &pf)).unwrap_err();
        assert!(
            missing
                .searched
                .iter()
                .all(|s| !s.to_lowercase().contains("system32")),
            "{missing:?}"
        );
    }

    #[test]
    fn gitbash_git_bash_when_the_wsl_launcher_comes_first_ts_0542() {
        let env = host(&[&system32(), &standard_git_cmd()], &program_files());
        let located = locate_windows(None, &env).unwrap();
        let uname = run(&located.path, "uname -s");
        assert!(
            uname.starts_with("MINGW") || uname.starts_with("MSYS"),
            "{uname}"
        );
    }

    #[test]
    fn nogitbash_windows_without_git_bash_ts_0543() {
        let pf = empty_program_files();
        let missing = locate_windows(None, &host(&[&system32()], &pf)).unwrap_err();
        let fallback = pf.join(r"Git\bin\bash.exe").display().to_string();
        assert_eq!(
            missing.searched,
            ["git.exe on PATH".to_owned(), fallback.clone()]
        );
        assert_eq!(
            missing.text(),
            format!("No shell found for the Bash tool. Searched: git.exe on PATH, {fallback}.")
        );
        // On a runner without Git for Windows (the test-windows-no-gitbash job), the host values
        // as written: the git.exe lookup on PATH and %ProgramFiles%\Git\bin\bash.exe.
        if let Err(missing) = locate_windows(None, &HostEnv::from_process()) {
            let fallback = program_files()
                .join(r"Git\bin\bash.exe")
                .display()
                .to_string();
            assert_eq!(missing.searched, ["git.exe on PATH".to_owned(), fallback]);
        }
    }

    #[test]
    fn gitbash_a_configured_path_gets_no_fallback_ts_0552() {
        let launcher = system32().join("bash.exe");
        for configured in [PathBuf::from(r"C:\nope\bash.exe"), launcher] {
            let env = host(&[&standard_git_cmd()], &program_files());
            let missing = locate_windows(Some(&configured), &env).unwrap_err();
            assert_eq!(
                missing.searched,
                [configured.display().to_string()],
                "only that path"
            );
        }
    }

    #[test]
    fn gitbash_a_configured_path_naming_the_wsl_alias_ts_0564() {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
        let apps = local.join(r"Microsoft\WindowsApps");
        let alias = apps.join("bash.exe");
        // The alias the Windows image ships, or a stand-in file created for the test.
        let created = if alias.exists() || std::fs::symlink_metadata(&alias).is_ok() {
            false
        } else {
            std::fs::create_dir_all(&apps).unwrap();
            std::fs::write(&alias, b"stand-in").unwrap();
            true
        };
        for spelling in [
            r"Microsoft\WindowsApps\bash.exe",
            r"microsoft\windowsapps\BASH.EXE",
        ] {
            let configured = local.join(spelling);
            let env = host(&[&standard_git_cmd()], &program_files());
            let missing = locate_windows(Some(&configured), &env).unwrap_err();
            assert_eq!(
                missing.searched,
                [configured.display().to_string()],
                "{spelling}"
            );
        }
        if created {
            let _ = std::fs::remove_file(&alias);
        }
    }
}
