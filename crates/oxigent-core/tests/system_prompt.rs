//! C001-TC-073 (C001-T-072): system prompt assembly against the golden prompt files
//! `crates/oxigent-core/prompts/preset.md` and `base.md`, read from disk here, and the environment
//! block of every platform row of C001-TS-1110 (C001-REQ-1101 to C001-REQ-1106). The scenarios run
//! end to end, with the model requests, in `crates/oxigent-it/tests/system_prompt.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::PathBuf;

use oxigent_core::prompt::environment::{Environment, NO_SHELL};
use oxigent_core::prompt::system::{self, PromptConfig};

/// The golden text of a prompt file: its lines after the version header.
fn golden(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("prompts")
        .join(name);
    let file = std::fs::read_to_string(path).unwrap();
    assert!(
        !file.contains('\r'),
        "{name} keeps LF line ends on every platform"
    );
    let (header, body) = file.split_once('\n').unwrap();
    assert!(header.starts_with("<!-- oxigent prompt: ") && header.contains("version"));
    body.strip_suffix('\n').unwrap().to_owned()
}

fn env(platform: &str, dir: &str, shell: Option<&str>) -> Environment {
    Environment {
        cwd: dir.to_owned(),
        platform: platform.to_owned(),
        os_version: "OS 1.2.3".to_owned(),
        shell: shell.map(PathBuf::from),
    }
}

fn linux() -> Environment {
    env("linux", "/home/ci/repo", Some("/bin/bash"))
}

#[test]
fn ts_1101_1102_a_custom_string_is_the_whole_prompt_byte_for_byte() {
    for text in ["You are a SQL reviewer.", "  Réponds en français.\n\n"] {
        let built = PromptConfig::Custom(text.to_owned()).build(|| panic!("no environment"));
        assert_eq!(built.as_bytes(), text.as_bytes());
    }
}

#[test]
fn ts_1103_the_preset_then_the_environment_block() {
    let built = PromptConfig::Preset { append: None }.build(linux);
    let golden = golden("preset.md");
    assert!(built.starts_with(&golden));
    assert_eq!(built, format!("{golden}\n\n{}", linux().block()));
    assert_eq!(system::preset_text(), golden);
}

#[test]
fn ts_1104_1105_appended_text_between_the_preset_and_the_block() {
    let line = "x".repeat(985);
    let three = format!("Always answer in French.\n{line}\n  {line}  ");
    assert_eq!((three.lines().count(), three.len()), (3, 2_000));
    for append in ["Always answer in French.".to_owned(), three] {
        let built = PromptConfig::Preset {
            append: Some(append.clone()),
        }
        .build(linux);
        assert_eq!(
            built,
            format!("{}\n\n{append}\n\n{}", golden("preset.md"), linux().block())
        );
    }
}

#[test]
fn ts_1106_the_base_prompt_by_default() {
    let built = PromptConfig::Base.build(|| panic!("no environment"));
    assert_eq!(built, golden("base.md"));
    assert!(!built.contains(&golden("preset.md")));
}

#[test]
fn ts_1110_the_environment_block_per_platform() {
    for (platform, dir, shell) in [
        ("linux", "/home/ci/repo", "/bin/bash"),
        ("macos", "/Users/ci/repo", "/bin/bash"),
        (
            "windows",
            r"C:\Users\ci\repo",
            r"C:\Program Files\Git\bin\bash.exe",
        ),
    ] {
        let built = PromptConfig::Preset { append: None }.build(|| env(platform, dir, Some(shell)));
        let block = built.rsplit_once("\n\n").unwrap().1;
        assert!(block.starts_with("<environment>") && block.ends_with("</environment>"));
        for fact in [
            format!("Working directory: {dir}\n"),
            format!("Platform: {platform}\n"),
            "OS version: OS 1.2.3\n".to_owned(),
            format!("Shell: {shell}\n"),
        ] {
            assert!(block.contains(&fact), "{platform}: {fact:?} in {block}");
        }
    }
    // The host's own facts: its platform and a version it reports.
    let version = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(oxigent_core::prompt::environment::os_version());
    let host = Environment::detect("/w".to_owned(), None, version);
    assert_eq!(host.platform, std::env::consts::OS);
    assert_ne!(host.os_version, "unknown", "the host reports a version");
}

#[test]
fn ts_1111_a_directory_with_spaces_and_non_ascii_is_stated_verbatim() {
    let built = PromptConfig::Preset { append: None }
        .build(|| env("linux", "/home/ci/my project/Zoë", Some("/bin/bash")));
    assert!(built.contains("Working directory: /home/ci/my project/Zoë\n"));
}

#[test]
fn ts_1132_without_a_shell_the_block_says_none_is_available() {
    let built =
        PromptConfig::Preset { append: None }.build(|| env("windows", r"C:\Users\ci\repo", None));
    let block = built.rsplit_once("\n\n").unwrap().1;
    assert!(block.contains(&format!("Shell: {NO_SHELL}\n")));
    assert!(!block.to_lowercase().contains("bash.exe"));
}
