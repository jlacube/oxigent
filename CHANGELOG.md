# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) for the `oxigent` and
`oxigent-protocol` crates.

## [Unreleased]

## [0.1.0-alpha.1] - 2026-11-29

C001-M-01 Foundation pre-release. No crate is published (`publish = false`).

### Added

- Cargo workspace with the crates `oxigent-protocol`, `oxigent-model`, `oxigent-core`,
  `oxigent-tools`, `oxigent` (facade), `oxigent-cli` (binary `oxigent`) and the unpublished
  test crate `oxigent-it`; MSRV 1.98; licensed MIT OR Apache-2.0.
- CI on Linux, macOS and Windows: fmt, clippy, tests, Windows without Git Bash, Linux as root,
  MSRV, `cargo deny`, coverage report, metadata and publish guard, semver check, documentation,
  plus the `nfr`, `bench` and scheduled `audit` and `slow-tests` jobs (C001-T-002, C001-T-102).
  CI also runs on `v*` tags and keeps the coverage, `cargo deny` and test reports as artifacts.
- Dependency verification of every ADR pin, with the outcomes recorded in
  `docs/dependencies.md` (C001-T-003).
- Spikes and gates: the brush-parser adapter construct suite (C001-T-004), the HTML-to-Markdown
  converter on the html5ever tokenizer with its robustness gate (C001-T-005, C001-ADR-012), and
  the pseudo-terminal and console-control-event spike behind C001-ADR-011 (C001-T-103).
- `oxigent-protocol`: messages, content blocks, identifiers and usage with a lossless JSON
  round trip and forward-compatible unknown variants (C001-T-006); result, system, permission
  and diagnostic values, with permission values in the snake_case JSON form (C001-T-007).
- Schema harness: published schema copies in `schemas/v1/`, the in-memory schema registry
  helper `oxigent_it::schema`, schema tests of the protocol messages and permission values, and
  the blocking signature-sheet checker (C001-T-008).
