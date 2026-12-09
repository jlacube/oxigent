//! C001-TC-001: downstream compatibility of the public enums (C001-T-006; C001-REQ-0122).
//!
//! Each `trybuild` case under `tests/ui/` compiles as its own crate outside the workspace, as a
//! downstream application would:
//!
//! - C001-TS-01043: `ui/compile_fail/message_exhaustive.rs` matches the message enum without a
//!   wildcard arm; the compiler refuses it (expected output pinned in the `.stderr` file).
//! - C001-TS-01042 (message enum): `ui/pass/message_wildcard.rs` matches it with a wildcard arm
//!   and compiles both against the normal build and against the probe build, in which
//!   `cfg(oxigent_semver_probe)` adds one visible variant to `Message` (and to the system-message
//!   and error enums; their `#[doc(hidden)]` was removed by C001-T-095, SW-B-18).
//!
//! The probe build is a nested `cargo test` of this file in its own target directory with the
//! flag set through `CARGO_ENCODED_RUSTFLAGS`, not `RUSTFLAGS`: `trybuild` removes `RUSTFLAGS`
//! from the environment of the cargo it runs for the cases, while the encoded variable, which
//! cargo ranks above every other rustflags source, reaches it. In the probe build only
//! `probe_build_compiles_the_wildcard_fixture` runs; it also compiles `ui/probe/`, which names
//! the probe variant, so the probe build fails if the flag did not reach the cases.
//!
//! Linux only: the expected compiler output is pinned to one platform. C001-T-018 added the
//! system-subtype and error enums to the fixture; C001-T-095 adds the cargo-semver-checks step and
//! gates the compile-fail cases on `OXIGENT_PINNED_TOOLCHAIN`.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

/// Name of the only test of the probe build.
#[cfg(not(oxigent_semver_probe))]
const PROBE_TEST: &str = "probe_build_compiles_the_wildcard_fixture";

/// C001-TS-01043 and the normal half of C001-TS-01042. The compile-fail cases compare compiler
/// output pinned to one toolchain, so they run only when `OXIGENT_PINNED_TOOLCHAIN` is set: in the
/// `msrv` job, on the declared `rust-version` (C001-T-095; SW-B-20, CR-76).
#[cfg(not(oxigent_semver_probe))]
#[test]
fn ts_01042_ts_01043_downstream_fixture_against_the_normal_build() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass/*.rs");
    if std::env::var_os("OXIGENT_PINNED_TOOLCHAIN").is_some() {
        cases.compile_fail("tests/ui/compile_fail/*.rs");
    } else {
        println!(
            "notice: compile-fail cases of C001-TS-01043 skipped: they run on the declared \
             rust-version with OXIGENT_PINNED_TOOLCHAIN set (the msrv job)"
        );
    }
}

/// The toolchain of the rustdoc JSON of the semver step (SW-B-19), the `doc` job's nightly.
#[cfg(not(oxigent_semver_probe))]
const NIGHTLY: &str = "+nightly-2026-11-28";

/// The rustdoc JSON of `krate` built into `target_dir`, with the probe variants when `probe`.
#[cfg(not(oxigent_semver_probe))]
fn rustdoc_json(krate: &str, target_dir: &std::path::Path, probe: bool) -> std::path::PathBuf {
    let mut command = std::process::Command::new("cargo");
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([NIGHTLY, "rustdoc", "-q", "-p", krate, "--target-dir"])
        .arg(target_dir)
        .args(["--", "-Z", "unstable-options", "--output-format", "json"])
        .env_remove("RUSTFLAGS")
        .env_remove("RUSTDOCFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS");
    if probe {
        // The cfg reaches rustc (the dependencies) and rustdoc (the documented crate).
        command
            .env("CARGO_ENCODED_RUSTFLAGS", "--cfg\u{1f}oxigent_semver_probe")
            .env("RUSTDOCFLAGS", "--cfg oxigent_semver_probe");
    }
    let output = command.output().expect("cargo starts");
    assert!(
        output.status.success(),
        "rustdoc JSON of {krate} (probe {probe}) failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    target_dir
        .join("doc")
        .join(format!("{}.json", krate.replace('-', "_")))
}

/// The last clause of C001-TS-01042 (C001-T-095; SW-B-18, SW-B-19): the pinned cargo-semver-checks
/// compares the rustdoc JSON of the normal build with that of the probe build, in which the three
/// probe variants are visible, and reports no failure for a minor release. Skipped with a printed
/// notice where cargo-semver-checks or the pinned nightly is not installed; the `semver` job
/// installs both.
#[cfg(not(oxigent_semver_probe))]
#[test]
fn ts_01042_semver_checks_accepts_the_probe_variants_as_a_minor_release() {
    use std::path::Path;
    use std::process::Command;

    let runs = |args: &[&str]| {
        Command::new("cargo")
            .args(args)
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if !runs(&["semver-checks", "--version"]) {
        println!(
            "notice: cargo-semver-checks is not installed; the semver step of C001-TS-01042 is skipped"
        );
        return;
    }
    if !runs(&[NIGHTLY, "--version"]) {
        println!("notice: {NIGHTLY} is not installed; the semver step of C001-TS-01042 is skipped");
        return;
    }
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("semver-base");
    let probe = Path::new(env!("CARGO_TARGET_TMPDIR")).join("semver-probe-doc");
    for krate in ["oxigent-protocol", "oxigent"] {
        let baseline = rustdoc_json(krate, &base, false);
        let current = rustdoc_json(krate, &probe, true);
        let output = Command::new("cargo")
            .args(["semver-checks", "--baseline-rustdoc"])
            .arg(&baseline)
            .arg("--current-rustdoc")
            .arg(&current)
            .args(["--release-type", "minor"])
            .output()
            .expect("cargo semver-checks starts");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        println!("--- {krate}\n{text}");
        assert!(
            output.status.success(),
            "cargo semver-checks reports a failure for {krate}:\n{text}"
        );
    }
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
