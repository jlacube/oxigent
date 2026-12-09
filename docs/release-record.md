# Release record — MSRV, coverage and semver evidence

Evidence of the C001-M-07 release procedure (`75-rollout.md`), written by C001-T-095's tools:
C001-DOD-025 (MSRV), C001-DOD-027 (coverage), C001-DOD-029 (semver).

## MSRV (C001-DOD-025; SW-B-22, Q-msrvdrift-01)

The `msrv` job tests the declared `rust-version` on every pull request. The release check is the
equality "declared = latest stable − 2", run with `python3 scripts/ci/msrv_equality.py` on the day
the release is prepared and again on the tag day. Each run adds one dated entry here:

| Date | Occasion | Line printed by `msrv_equality.py` | Exit | CI run |
|---|---|---|---|---|
| 2026-12-08 | C001-T-095 trial run (not a release entry) | `2026-12-08 MSRV check: latest stable 1.100.1, latest stable - 2 = 1.98, declared ['1.98'] in 10 manifest(s): equal` | 0 | — |

Entry format: the date (ISO 8601), the occasion ("preparation day" or "tag day" of the named
release), the line exactly as printed, the exit status, and the `msrv` job run of the same commit
("run ID / attempt"). A differing declaration also lists each manifest and its value under the line.

## Coverage (C001-DOD-027; C001-NFR-012)

The `coverage` job gates each library crate at 80 % line coverage on stable
(`scripts/ci/coverage_by_crate.py --min 80`). The scheduled `coverage-doctests` job reports the
figure with doc tests on `nightly-2026-11-28`. The release entry names both runs.

## Semver (C001-DOD-029)

Neither `oxigent` nor `oxigent-protocol` is published yet, so there is no published baseline for
`cargo semver-checks -p oxigent -p oxigent-protocol`. Until the first publication, the evidence is
C001-TS-01042 in the `semver` job: the pinned cargo-semver-checks compares the rustdoc JSON of the
normal build with that of the `cfg(oxigent_semver_probe)` build (three variants visible) under
`--release-type minor` and reports no failure.
