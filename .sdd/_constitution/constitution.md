---
id: CONSTITUTION
artifact: constitution
status: approved
version: 3
updated: "2026-11-28"
---
# Constitution

<!-- Drafted by /architect:init from interview rounds 1–2 (questions-log.md); approved at gate G0
(`/architect:gate constitution`). Every change inherits these rules. -->

Project: **rust-agents-sdk**, a Rust counterpart of Anthropic's TypeScript Claude Agent SDK: an
SDK with a native, in-process agent runtime and a CLI app built on it (Q-principles-01,
Q-port-01; v3: CHG-001 C001-DEC-003, C001-DEC-008).

## Principles

1. **Parity of capability, idiomatic API.** Every ported feature matches the TypeScript Claude
   Agent SDK's capabilities, message types and observable behaviour (options, events), expressed
   with idiomatic Rust types (builders, enums, `Result`, `Stream`). Wire formats are matched only
   where a peer protocol exists. Each change cites the TypeScript SDK version it ports. (v3)
2. **Safe Rust by default.** No `unsafe` code without an ADR that justifies it.
3. **Small, stable public API.** Strict semantic versioning; any public API break is an explicit,
   recorded decision.
4. **Async-first.** Built on tokio; runtime-agnostic where it costs little.
5. **Explicit errors.** Typed errors (`thiserror`); library code never panics on recoverable
   conditions.
6. **Prefer reversible decisions.** When two options are close, choose the one that is cheaper to
   undo.
7. **Minimal dependencies.** Each new dependency must be justified in the change that adds it.

## Quality bar

- `cargo fmt --check` clean; `cargo clippy -- -D warnings` clean (clippy pedantic is advisory).
- Unit tests for every module; integration tests for every public feature.
- Doctests on every public item.
- Every requirement is traced to at least one test (`sdd trace`).
- Every pull request is reviewed by at least one reviewer before merge.

## NFR defaults

| ID | Category | Default | Metric / method |
|---|---|---|---|
| NFR-D-01 | Compatibility | MSRV = latest stable Rust minus 2 releases | CI job on the MSRV toolchain |
| NFR-D-02 | Performance | SDK overhead ≤ 5 ms p95 per agent step, excluding model and network latency | Benchmark (criterion) with a mocked model client (v2, C001-DEC-003) |
| NFR-D-03 | Security | No secrets (API keys, tokens) in logs or `Debug` output | Test asserting redaction; code review |
| NFR-D-04 | Security | TLS through rustls only | `cargo tree` check in CI |
| NFR-D-05 | Security | 0 known vulnerabilities in dependencies | `cargo audit` in CI |
| NFR-D-06 | Maintainability | Line coverage ≥ 80 % on core crates | Coverage tool (e.g. cargo-llvm-cov) in CI |
| NFR-D-07 | Portability | Builds and tests pass on Linux, macOS and Windows | CI matrix |

## Global DoD

| ID | Statement | Evidence type |
|---|---|---|
| DOD-G-01 | All automated tests pass in CI on Linux, macOS and Windows | test-report |
| DOD-G-02 | `cargo fmt --check` and `cargo clippy -- -D warnings` are clean | ci-log |
| DOD-G-03 | Every public item added or changed is documented with a doctest | test-report |
| DOD-G-04 | `cargo audit` and the licence check (e.g. cargo-deny) are clean | ci-log |
| DOD-G-05 | CHANGELOG is updated for user-visible changes | review |
| DOD-G-06 | Every requirement of the change is traced to a passing test | trace-report |
| DOD-G-07 | Parity notes against the TypeScript Agent SDK (version ported, differences) are updated | review |

## Forbidden technologies

| Forbidden | Reason |
|---|---|
| Copyleft-licensed dependencies (GPL, AGPL, LGPL) | Licence compatibility of the published crates |
| OpenSSL / native-tls | Use rustls only (NFR-D-04): pure Rust, consistent across platforms |
| Unmaintained crates flagged by RustSec | Supply-chain risk |
| Telemetry or any network call not initiated by the user | Privacy; the SDK only talks to endpoints the user configures or approves (see the rule below) |
| Nightly Rust toolchain for the published crates | Stability; published crates build on stable (NFR-D-01) |

**User-initiated network calls (v2, C001-DEC-006).** A tool call made by the model (for example
WebFetch or WebSearch) counts as initiated by the user when the permission engine approved it,
either through a prompt the user answered, through a permission rule the user configured, or
through a permission mode the user explicitly selected (v3, Q-webperm-01). A built-in default or
preapproved list shipped by the SDK is not user approval: with no user configuration, such calls
prompt.

## Profile thresholds

A change is proposed as **lite** when all of these hold; otherwise **full**:

| Measure | Lite when |
|---|---|
| Expected user stories | ≤ 3 |
| Expected requirements | ≤ 10 |
| Touched modules (crates) | ≤ 2 |

## Version control

| Setting | Value |
|---|---|
| Commit `.sdd/` at each gate approval | yes |

<!-- yes: the conductor approves with `sdd gate approve … --commit`, which commits only the change folder,
`.sdd/SDD.md` and `.sdd/registry.json` (message "CHG-<NNN>: <gate> approved by <approver>"); refused when
other changes are staged. -->

## Language & conventions

- Specs, code, identifiers and comments are written in English.
- Naming follows the Rust API Guidelines and RFC 430; formatting follows rustfmt defaults.
- Code is organised as a Cargo workspace; crate names share the SDK name as a prefix.
- Published crates are licensed `MIT OR Apache-2.0` (v2, Q-licence-02 in CHG-001).
- Glossary: `.sdd/_living/glossary.md`, including a mapping from TypeScript SDK terms to Rust names.
- Toolchain record: `.sdd/_constitution/toolchain.md`.

## Amendments

| Version | Date | Change | Source |
|---|---|---|---|
| 2 | 2026-11-28 | NFR-D-02 method: mocked model client instead of mocked transport | C001-DEC-003 |
| 2 | 2026-11-28 | Forbidden technologies: permission-approved tool calls are user-initiated | C001-DEC-006 |
| 2 | 2026-11-28 | Language & conventions: crate licence MIT OR Apache-2.0 | Q-licence-02 (CHG-001 questions log, Round 6) |
| 3 | 2026-11-28 | Project line and Principle 1: parity of capability and message types; wire formats only where a peer protocol exists | Q-constitution-01, C001-DEC-008 (CHG-001 Round 11) |
| 3 | 2026-11-28 | User-initiated rule: user-selected permission modes count; SDK defaults do not | Q-webperm-01, C001-DEC-006 (CHG-001 Round 11) |

## Approval

- **Gate:** G0 · **Version:** 1 · **Date:** 2026-11-28 · **Approver:** P-01
- **Decision (verbatim):** Approve
- **Gate:** G0 · **Version:** 2 · **Date:** 2026-11-28 · **Approver:** P-01
- **Decision (verbatim):** Approve
- **Gate:** G0 · **Version:** 3 · **Date:** 2026-11-28 · **Approver:** P-01
- **Decision (verbatim):** Approve
