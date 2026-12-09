---
id: "C001-SPEC-CTX-04"
artifact: spec/context/current-state
change: "CHG-001"
phase: 10-spec
status: draft
---
# Current state

## Repository baseline (2026-11-28)
- The change is greenfield (Q-kind-01). The repository holds no product code: no Cargo
  workspace, no crate, no Rust source file, no CI configuration, no README and no licence file.
- What exists: `.sdd/` (constitution v3, toolchain record, this change's approved ideation and
  this specification), `.claude/agent-memory/` (working notes of the research agent, not product
  code) and the git metadata.
- `.sdd/_living/` holds no specification, so no requirement of this change modifies, removes or
  renames an existing one. No baseline survey and no cartographer evidence exist for this change
  (the toolchain record states that no baseline survey was written).

## Implications for the spec
- Requirements carry no Delta field (greenfield).
- No existing public API constrains the design; the first published surface is set by this
  change, and strict semver (constitution Principle 3) applies from its first release. The
  facade crate `oxigent` and `oxigent-protocol` carry a semver promise and the `oxigent` binary
  is published; `oxigent-model`, `oxigent-core` and `oxigent-tools` are implementation crates
  with no stability promise (Q-crates-01, Q-names-02).
- The living glossary named by the constitution (`.sdd/_living/glossary.md`) does not exist yet;
  every term this change introduces goes into `40-domain/glossary-delta.md`.
- The Rust toolchain was not probed (`.sdd/_constitution/toolchain.md`, Language toolchain); the
  MSRV rule of NFR-D-01 applies once code exists.
