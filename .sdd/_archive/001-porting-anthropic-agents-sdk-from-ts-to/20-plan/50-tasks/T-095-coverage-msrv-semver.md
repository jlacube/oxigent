---
id: "C001-T-095"
title: "Coverage gate, MSRV and semver-check evidence"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-076, C001-T-088, C001-T-093, C001-T-094]
implements: [C001-NFR-010, C001-NFR-012, C001-NFR-014, C001-REQ-0122]
satisfies_ac: []
verified_by: [C001-TS-01042, C001-TS-01043, C001-TS-01055]
components: [C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-COMP-011, C001-COMP-014]
risk_refs: [C001-RISK-022]
estimate: M
report: { commit: 5893f66, completed_at: 2026-12-08, notes: "commits 3af3467 453a741 5893f66; done run ci 48004081626 / 1 on 0df5ca6 all green (coverage gate >=80 % per library crate; terminal-reasons: 10824 results all within the nine; semver step 208 pass 71 skip, no semver update required, both crates; msrv ran the compile-fail cases of downstream_compat and facade, test legs skip them with a notice captured by libtest); coverage-doctests dispatch 48005875287 / 1 with doc tests: oxigent 89.6, core 92.2, model 97.4, protocol 97.3, tools 89.5 %; msrv_equality 2026-12-08 equal (stable 1.100.1, 1.98); CI tools in docs/dependencies.md" }
---

# C001-T-095 — Coverage gate, MSRV and semver-check evidence

## Intent

Turn the coverage report of C001-T-002 into a gate of at least 80 % line coverage per library crate,
confirm the MSRV job and the `rust-version` declarations against the toolchain of the day, and
record the semver-check outcome (or the statement that neither public crate is published yet).

- **NFRs:** C001-NFR-010, C001-NFR-012, C001-NFR-014.
- **Terminal reasons of the suite (`60-test-plan.md` §8, critic CR-12):** C001-TS-01055 (from C001-T-007) collects the terminal reason of every result message the test suite produces and fails on a value outside the nine reasons of the scenario; it runs as the C001-T-095 extension of C001-TC-003, a step of the `coverage` job. With the recording hook and the CI step the estimate is M (was S, critic CR-14).
- **Recording helpers of C001-TS-01055 (CR-120; SW-B-21):** the scenario counts the result messages
  that these shared test helpers record during the Linux coverage run:
  `crates/oxigent-core/tests/common/mod.rs`, `crates/oxigent-core/tests/common/settings.rs` and
  `crates/oxigent-it/tests/support/mod.rs`. Each appends the terminal reason of every result
  message it reads to the file named by the `OXIGENT_TERMINAL_REASONS` variable of the `coverage`
  job, and does nothing when the variable is unset. Tests that read result messages without these
  helpers are not counted, as the scenario's Given states. The scenario runs in the `coverage` job
  only (C001-DOD-001 exception).
- **Scenario sweep 2026-12-06 and spec G2 065fd8e:**
  - SW-B-18 (Q-semverminor-01): cargo-semver-checks prints no "minor" verdict. The step runs it
    with `--release-type minor` and expects no failure. The three probe variants lose their
    `#[doc(hidden)]`, so they are visible in the public API under `cfg(oxigent_semver_probe)` and
    absent without it.
  - SW-B-19: the rustdoc JSON of both builds comes from the pinned `nightly-2026-11-28`, the
    toolchain of the `doc` job. cargo-semver-checks is installed at one pinned version that reads
    that rustdoc JSON format. The version is recorded in `docs/dependencies.md` (a CI tool, not a
    crate).
  - SW-B-20 (plan critic CR-76): the compile-fail `.stderr` files of C001-TC-001 match only one
    compiler version and one platform's paths. They are compared on one pinned toolchain, the
    declared `rust-version`, in the `msrv` job only (Linux): its test step sets
    `OXIGENT_PINNED_TOOLCHAIN=1`. The `test` legs run stable and skip the compile-fail part with a
    printed notice. The trybuild case of `crates/oxigent/tests/facade.rs` (C001-TS-01096, Linux
    only today) has the same dependence and gets the same gate, so a new stable Rust release cannot
    turn the Linux `test` leg red. When the declared version is raised, the `.stderr` files under
    `tests/ui/` are regenerated on it (`75-rollout.md`, preparation day).
  - SW-B-22, CR-121, CR-124 (Q-msrvdrift-01): the `msrv` job keeps testing the declared version on
    every pull request. The equality "declared = latest stable − 2" is a release check. This task
    builds the check and the record format. The C001-M-07 release procedure (`75-rollout.md`) runs
    it on the day the release is prepared and again on the tag day, each a dated entry
    (C001-DOD-025).
  - SW-B-23: `cargo llvm-cov` counts no doc tests on stable. A scheduled `coverage-doctests` job
    on the pinned nightly runs `--doctests` and reports the per-crate figure with doc tests
    (C001-NFR-012 Metric). The pull-request gate keeps the stable figure, which is the stricter
    one. The job uses the features of the `coverage` job (`oxigent-model/mock,oxigent-model/test-connector`)
    and installs `nightly-2026-11-28` with its `llvm-tools-preview` component (plan critic CR-80).
    The nightly, its component and the pinned cargo-semver-checks version are recorded in
    `docs/dependencies.md` as CI tools.
- **DoD:** C001-DOD-001, C001-DOD-025, C001-DOD-027, C001-DOD-029.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `.github/workflows/ci.yml` › job `coverage` | Fails below 80 % for each of the five library crates; sets `OXIGENT_TERMINAL_REASONS` for the test run; step `terminal-reasons` fails on a terminal reason outside the nine of C001-TS-01055 |
| add | `.github/workflows/ci.yml` › job `coverage-doctests` (nightly schedule and manual dispatch) | Installs `nightly-2026-11-28` with the `llvm-tools-preview` component; `cargo +nightly-2026-11-28 llvm-cov --workspace --features oxigent-model/mock,oxigent-model/test-connector --doctests`, the features of the `coverage` job; per-crate report with doc tests uploaded as an artifact (SW-B-23, CR-80) |
| modify | `docs/dependencies.md` › CI tools | The `coverage-doctests` toolchain (`nightly-2026-11-28` with `llvm-tools-preview`) and the pinned cargo-semver-checks version that reads its rustdoc JSON format (SW-B-19, CR-80) |
| modify | `crates/oxigent-core/tests/common/mod.rs`, `crates/oxigent-core/tests/common/settings.rs`, `crates/oxigent-it/tests/support/mod.rs` › recording hook | Appends the terminal reason of each result message the helper reads to the file named by `OXIGENT_TERMINAL_REASONS`; no effect when unset |
| add | `scripts/ci/msrv_equality.py` › release check | Compares every manifest's `rust-version` with the latest stable Rust minus 2 releases and prints one dated line; fails when they differ (SW-B-22) |
| add | `docs/release-record.md` › MSRV, coverage and semver evidence | The two dated MSRV entries of C001-DOD-025 (preparation day, tag day), written by the release procedure with `scripts/ci/msrv_equality.py`; links to CI runs |
| modify | `crates/oxigent-protocol/src/message.rs`, `crates/oxigent-protocol/src/system.rs`, `crates/oxigent/src/error.rs` › the `SemverProbe` variants | `#[doc(hidden)]` removed; the variants stay behind `cfg(oxigent_semver_probe)` (SW-B-18) |
| modify | `crates/oxigent-it/tests/downstream_compat.rs` › semver step (created by C001-T-006) | Rustdoc JSON of the normal and the `cfg(oxigent_semver_probe)` build of `oxigent-protocol` and `oxigent` on `nightly-2026-11-28`; cargo-semver-checks with `--release-type minor` on the two files expects no failure (last clause of C001-TS-01042); skip with a printed notice where cargo-semver-checks is not installed; the compile-fail cases only when `OXIGENT_PINNED_TOOLCHAIN` is set, a printed notice otherwise (SW-B-20) |
| modify | `.github/workflows/ci.yml` › job `semver` | Installs the pinned nightly and cargo-semver-checks at its pinned version (`cargo install --version <pinned> --locked`), then runs `cargo test -p oxigent-it --test downstream_compat`, so the semver step executes (SW-B-19) |
| modify | `.github/workflows/ci.yml` › job `msrv` | Its `cargo test` step, on the declared `rust-version` (Linux), sets `OXIGENT_PINNED_TOOLCHAIN=1`, so the compile-fail cases of `downstream_compat.rs` and `facade.rs` run there and only there; the `test` job gets no extra step (SW-B-20, CR-76) |
| modify | `crates/oxigent/tests/facade.rs` › `ts_01096_a_wrongly_typed_value_does_not_compile` | Runs its trybuild cases only when `OXIGENT_PINNED_TOOLCHAIN` is set, a printed notice otherwise (CR-76) |

## Preconditions

- C001-T-076, C001-T-088, C001-T-093 and C001-T-094 done.

## Step outline (no production code)

1. Set per-crate thresholds in the coverage job; add tests where a crate falls short.
2. Write `scripts/ci/msrv_equality.py` and the record format of `docs/release-record.md`; run the check once and keep its output in the task report. The dated entries of C001-DOD-025 are written by the C001-M-07 release procedure (`75-rollout.md`).
3. Record the cargo-semver-checks result or the "not published" statement.
4. Complete C001-TS-01042 in the downstream suite of C001-TC-001: remove `#[doc(hidden)]` from the three probe variants; build the rustdoc JSON of both builds on `nightly-2026-11-28`; run the pinned cargo-semver-checks with `--release-type minor` and expect no failure. The probe comparison needs no publication.
5. Add the recording hook to the three helper modules and the `terminal-reasons` step of the `coverage` job. The step reads the recorded values after the suite, lists them and fails on a value outside the nine reasons of C001-TS-01055.
6. Gate the compile-fail cases of `downstream_compat.rs` and the trybuild case of `facade.rs` on `OXIGENT_PINNED_TOOLCHAIN`, and set that variable on the test step of the `msrv` job (Linux, declared toolchain); the `test` legs get no extra step (SW-B-20, CR-76). Check that the `.stderr` files match on the declared toolchain, regenerating them there if they do not.
7. Add the `coverage-doctests` job with the `coverage` job's features and the `llvm-tools-preview` component of `nightly-2026-11-28`; record the CI tools in `docs/dependencies.md` (SW-B-19, SW-B-23, CR-80).

## Verification

- `cargo test -p oxigent-it --test downstream_compat` (Linux, with the pinned nightly and cargo-semver-checks installed)
- `OXIGENT_PINNED_TOOLCHAIN=1 cargo +<declared rust-version> test -p oxigent-it --test downstream_compat` and `OXIGENT_PINNED_TOOLCHAIN=1 cargo +<declared rust-version> test -p oxigent --test facade` (Linux; what the `msrv` job runs)
- The `coverage` job step `terminal-reasons` passes and lists the reasons it saw
- `cargo llvm-cov --workspace --summary-only`
- `python3 scripts/ci/msrv_equality.py`
- `cargo semver-checks -p oxigent -p oxigent-protocol` (after a first publication)

## Done when

- [ ] Each library crate has ≥ 80 % line coverage (C001-DOD-027), and the latest `coverage-doctests` run, with the `coverage` job's features on `nightly-2026-11-28` and its `llvm-tools-preview`, reports the per-crate figure with doc tests; `docs/dependencies.md` records that toolchain and the pinned cargo-semver-checks version (CR-80)
- [ ] `scripts/ci/msrv_equality.py` runs and `docs/release-record.md` holds the entry format of C001-DOD-025; semver evidence recorded (C001-DOD-029)
- [ ] C001-TS-01042 passes in the `semver` job with the semver step executed, not skipped: `--release-type minor` reports no failure against the probe build with visible variants
- [ ] C001-TS-01043 passes on the declared toolchain in the `msrv` job, with the compile-fail cases of `downstream_compat.rs` and `facade.rs` executed there; every `test` leg prints the skip notice for them (CR-76)
- [ ] C001-TS-01055 passes in the `coverage` job: every recorded terminal reason is one of the nine (C001-DOD-001)
- [ ] Progress reported
