# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) for the `oxigent` and
`oxigent-protocol` crates.

## [Unreleased]

## [0.1.0-alpha.2] - 2026-11-30

C001-M-02 Model client and agent loop pre-release. No crate is published (`publish = false`).

### Added

- `oxigent-model`: the model-client seam with a mocked client (C001-T-009), the model table
  (C001-T-010), base-URL and proxy rules with a recording test connector (C001-T-011), the HTTPS
  Messages API client on reqwest and rustls/ring (C001-T-013), request assembly with thinking,
  effort and cache markers (C001-T-014), retries with backoff, jitter and `retry-after`
  (C001-T-015), and usage and cost accounting (C001-T-016).
- `oxigent-it`: the in-process mock Messages API server and its `mock-api` binary (C001-T-012),
  test doubles (C001-T-021), and the `query()`-over-HTTP scenario suites (C001-T-114 to
  C001-T-118).
- `oxigent-core`: credential selection (C001-T-017), the diagnostics dispatcher (C001-T-018),
  the session task with ordered streams (C001-T-019), the tool runtime and schema rules
  (C001-T-020, C001-T-022), the turn loop with tool rounds and stop reasons (C001-T-023), partial
  messages (C001-T-024), fallback models (C001-T-025), the context account (C001-T-026),
  pending inputs of `Client` sessions (C001-T-028), max-turns and budget limits (C001-T-029),
  and interrupt, cancel, close and drop on a cancellation token tree (C001-T-030).
- `oxigent` facade: `query()`, `Client`, `MessageStream`, `Options` and the options builder with
  its validation, custom tools through `Tool` and `tool()`, the permission callback, the
  `DiagnosticSink` with optional `tracing` forwarding, and the typed `Error` (C001-T-018,
  C001-T-027).
- The early C001-NFR-001 benchmark `agent_step`, scenarios (a) and (b), with a p95 summary in
  the bench report (C001-T-104), and the opt-in `api-smoke` workflow against the real Messages
  API (C001-T-105).

### Known issues

- Spec defects D-002, D-003 and D-005 are open: the model-table format cannot express some model
  facts, one error-text scenario conflicts with protocol errors, and one budget example row of
  C001-TS-01074 cannot hold. C001-T-018 and C001-T-030 are complete apart from those rows.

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
