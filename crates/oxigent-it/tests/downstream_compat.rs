//! C001-TC-001: downstream compatibility of the public enums (C001-T-006; C001-REQ-0122).
//!
//! Each `trybuild` case under `tests/ui/` compiles as its own crate outside the workspace, as a
//! downstream application would:
//!
//! - C001-TS-01043: `ui/compile_fail/message_exhaustive.rs` matches the message enum without a
//!   wildcard arm; the compiler refuses it (expected output pinned in the `.stderr` file).
//! - C001-TS-01042 (message enum): `ui/pass/message_wildcard.rs` matches it with a wildcard arm
//!   and compiles both against the normal build and against the probe build, in which
//!   `cfg(oxigent_semver_probe)` adds one `#[doc(hidden)]` variant to `Message`.
//!
//! The probe build is a nested `cargo test` of this file in its own target directory with the
//! flag set through `CARGO_ENCODED_RUSTFLAGS`, not `RUSTFLAGS`: `trybuild` removes `RUSTFLAGS`
//! from the environment of the cargo it runs for the cases, while the encoded variable, which
//! cargo ranks above every other rustflags source, reaches it. In the probe build only
//! `probe_build_compiles_the_wildcard_fixture` runs; it also compiles `ui/probe/`, which names
//! the probe variant, so the probe build fails if the flag did not reach the cases.
//!
//! Linux only: the expected compiler output is pinned to one platform. C001-T-018 added the
//! system-subtype and error enums to the fixture; C001-T-095 adds the cargo-semver-checks step.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

/// Name of the only test of the probe build.
#[cfg(not(oxigent_semver_probe))]
const PROBE_TEST: &str = "probe_build_compiles_the_wildcard_fixture";

/// C001-TS-01043 and the normal half of C001-TS-01042.
#[cfg(not(oxigent_semver_probe))]
#[test]
fn ts_01042_ts_01043_downstream_fixture_against_the_normal_build() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass/*.rs");
    cases.compile_fail("tests/ui/compile_fail/*.rs");
}

/// The probe half of C001-TS-01042: the wildcard fixture compiles unchanged when `Message` has one
/// more variant.
#[cfg(not(oxigent_semver_probe))]
#[test]
fn ts_01042_downstream_fixture_survives_an_added_message_variant() {
    use std::path::Path;
    use std::process::Command;

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let target_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("semver-probe");
    let output = Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "test",
            "--package",
            "oxigent-it",
            "--test",
            "downstream_compat",
        ])
        .arg("--target-dir")
        .arg(&target_dir)
        .args(["--", "--exact", PROBE_TEST])
        .env_remove("RUSTFLAGS")
        .env("CARGO_ENCODED_RUSTFLAGS", "--cfg\u{1f}oxigent_semver_probe")
        .output()
        .expect("cargo starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "probe build failed\n--- stdout\n{stdout}\n--- stderr\n{stderr}"
    );
    assert!(
        stdout.contains(&format!("test {PROBE_TEST} ... ok"))
            && stdout.contains("test result: ok. 1 passed"),
        "the probe test did not run\n--- stdout\n{stdout}\n--- stderr\n{stderr}"
    );
}

/// Runs only in the probe build (`--cfg oxigent_semver_probe`).
#[cfg(oxigent_semver_probe)]
#[test]
fn probe_build_compiles_the_wildcard_fixture() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/probe/*.rs");
    cases.pass("tests/ui/pass/*.rs");
}
