---
id: "C001-T-001"
title: "Create the Cargo workspace, crate layout and repository conventions"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: []
implements: [C001-REQ-0102, C001-NFR-010, C001-NFR-013]
satisfies_ac: [C001-AC-0102.1]
verified_by: [C001-TS-01003]
components: [C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-COMP-011, C001-COMP-014, C001-COMP-015]
risk_refs: [C001-RISK-001, C001-RISK-002]
estimate: M
report: { commit: 3b3d622, completed_at: 2026-11-29, notes: "Workspace of 7 crates wired per C001-CON-13, MSRV 1.98, publish=false, unsafe forbidden; CHANGELOG, parity notes, licences; build/MSRV/fmt/clippy clean; protocol has no serde until T-003; owns no TC." }
---

# C001-T-001 — Create the Cargo workspace, crate layout and repository conventions

## Intent

Lay down the greenfield repository so every later task has a place to land: one Cargo workspace
with the five library crates, the cli crate and an unpublished integration-test crate, wired in the
one-way dependency direction of C001-CON-13. The skeleton compiles on stable Rust at the MSRV and
contains no `unsafe` code and no dependency on the Claude Code CLI (C001-CON-01).

- **Interfaces:** C001-IF-001 §1, C001-IF-002 §1 (crate forms only).
- **Constraints:** C001-CON-02, C001-CON-12, C001-CON-13, C001-CON-16, C001-CON-17.
- **DoD:** DOD-G-02, DOD-G-05 (CHANGELOG created), DOD-G-07 (parity-notes file created), C001-DOD-028.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `Cargo.toml` › `[workspace]` | Members, shared `rust-version` (latest stable minus 2, not below 1.89), `license = "MIT OR Apache-2.0"`, workspace lints (`unsafe_code = "forbid"`, clippy warnings) |
| add | `crates/oxigent-protocol/` › crate | Library crate, depends only on `serde`, `serde_json` |
| add | `crates/oxigent-model/` › crate | Library crate, depends on `oxigent-protocol` |
| add | `crates/oxigent-core/` › crate | Library crate, depends on protocol and model |
| add | `crates/oxigent-tools/` › crate | Library crate, depends on protocol, model and core |
| add | `crates/oxigent/` › crate | Facade crate, depends on the four crates above |
| add | `crates/oxigent-cli/` › binary `oxigent` | Depends only on `oxigent` and `oxigent-protocol` |
| add | `crates/oxigent-it/` › crate | `publish = false`; integration, NFR and end-to-end tests |
| modify | every crate manifest › `publish = false` | Publish guard until the RK-1 review (C001-CON-11, `75-rollout.md`); removed only by the publish decision, never by a task of this change |
| add | `CHANGELOG.md`, `docs/parity-notes.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `rustfmt.toml`, `clippy.toml` | Repository conventions; parity notes cite `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code CLI 2.1.332 |

## Preconditions

- Approved spec (G2) and ADRs C001-ADR-001 to C001-ADR-010 readable.
- MSRV value fixed as the latest stable Rust release minus 2 on the day of the commit, not below 1.89 (C001-CON-17).

## Step outline (no production code)

1. Create the workspace manifest with the seven members and shared package metadata; set `rust-version` once and inherit it in every crate.
2. Add `#![forbid(unsafe_code)]` (or the workspace lint) and `#![deny(missing_docs)]` to every library crate root.
3. Declare inter-crate dependencies exactly in the direction of C001-CON-13; the cli crate lists only `oxigent` and `oxigent-protocol`.
4. Add an empty public module tree per crate that mirrors the components of `60-architecture/architecture.md` §2, each with a crate-level doc comment.
5. Create `CHANGELOG.md` (Keep a Changelog layout, "Unreleased" section) and `docs/parity-notes.md` (header naming the reference versions, one section per capability, empty tables).
6. Add a `README.md` per published crate stating the semver promise (facade and protocol only, Q-crates-01).

## Verification

- `cargo build --workspace --all-targets`
- `cargo +<msrv> build --workspace`
- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo metadata --format-version 1` shows the cli crate depending only on `oxigent` and `oxigent-protocol` among workspace members

## Done when

- [ ] The workspace builds on stable and on the MSRV toolchain
- [ ] Every crate manifest declares the same `rust-version`, licence and repository fields
- [ ] No workspace crate contains `unsafe` code and none depends on the Claude Code CLI
- [ ] `CHANGELOG.md` and `docs/parity-notes.md` exist (DOD-G-05, DOD-G-07)
- [ ] Progress reported
