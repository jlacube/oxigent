//! Escaped values on the standard error of the `oxigent` binary (C001-REQ-1242, C001-TC-084):
//! the usage-error case of C001-T-082. C001-T-106 (C001-TS-1301, C001-TS-1302, C001-TS-1304),
//! C001-T-086 (C001-TS-1303) and C001-T-087 (C001-TS-1320, C001-TS-1321) add their scenarios.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::time::Duration;

use oxigent_it::cli::{CliRun, StdinMode, oxigent_binary};

#[test]
fn cli_escape_a_usage_error_shows_the_escape_of_u_001b() {
    let out = CliRun::new(oxigent_binary())
        .args(["Say hello", "--fro\u{1b}[31mbnicate"])
        .stdin(StdinMode::Closed)
        .run(Duration::from_secs(30))
        .unwrap();
    assert_eq!(out.exit.code, Some(2), "{out:?}");
    assert!(out.stderr.contains("'--fro\\u{1b}[31mbnicate'"), "{out:?}");
    assert!(
        !out.stderr.contains('\u{1b}'),
        "no raw ESC on standard error: {out:?}"
    );
}
