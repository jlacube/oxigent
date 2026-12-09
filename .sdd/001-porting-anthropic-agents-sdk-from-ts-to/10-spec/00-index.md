---
id: "C001-SPEC-INDEX"
artifact: spec/index
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Specification index

## Reading order
1. This index.
2. [10-context/problem-and-goals.md](10-context/problem-and-goals.md), then
   [stakeholders-and-personas.md](10-context/stakeholders-and-personas.md),
   [scope.md](10-context/scope.md) and [current-state.md](10-context/current-state.md).
3. The capability folders under `20-capabilities/`, in number order: `stories.md`, then
   `requirements.md`, then `acceptance.md`.
4. [30-nfr/nfr.md](30-nfr/nfr.md).
5. [40-domain/glossary-delta.md](40-domain/glossary-delta.md), then
   [domain-model.md](40-domain/domain-model.md) and
   [state-machines.md](40-domain/state-machines.md).
6. [50-interfaces/README.md](50-interfaces/README.md), then the interfaces it registers.
7. [60-architecture/architecture.md](60-architecture/architecture.md), then
   [constraints.md](60-architecture/constraints.md) and the flows in `60-architecture/sequences/`.
8. [70-dod.md](70-dod.md).
9. [questions-log.md](questions-log.md) and [90-critic-report.md](90-critic-report.md).
10. Generated: [80-traceability.md](80-traceability.md) and [85-open-items.md](85-open-items.md).

## Files
| File | Purpose |
|---|---|
| [10-context/problem-and-goals.md](10-context/problem-and-goals.md) | Goals, success criteria and non-goals of the change |
| [10-context/stakeholders-and-personas.md](10-context/stakeholders-and-personas.md) | Personas P-01 to P-03 and the stakeholder map |
| [10-context/scope.md](10-context/scope.md) | In-scope items per capability, out of scope, assumptions, constraints C001-CON-01 to C001-CON-11, external dependencies |
| [10-context/current-state.md](10-context/current-state.md) | Repository baseline (greenfield) and its implications |
| `20-capabilities/CAP-nn-<slug>/stories.md` | User stories of one capability (table below) |
| `20-capabilities/CAP-nn-<slug>/requirements.md` | EARS requirements and parity notes of one capability (table below) |
| `20-capabilities/CAP-nn-<slug>/acceptance.md` | Acceptance criteria and test scenarios of one capability (table below) |
| [30-nfr/nfr.md](30-nfr/nfr.md) | Non-functional requirements C001-NFR-001 to C001-NFR-016 |
| [40-domain/glossary-delta.md](40-domain/glossary-delta.md) | New terms and the system names allowed in EARS statements |
| [40-domain/domain-model.md](40-domain/domain-model.md) | Entities, owners and invariants C001-INV-01 to C001-INV-15 |
| [40-domain/state-machines.md](40-domain/state-machines.md) | Lifecycles with diagrams and transition tables |
| [50-interfaces/README.md](50-interfaces/README.md) | Register of interfaces C001-IF-001 to C001-IF-016 and their files |
| [60-architecture/architecture.md](60-architecture/architecture.md) | Components C001-COMP-001 to C001-COMP-016, threat model, quality scenarios |
| [60-architecture/constraints.md](60-architecture/constraints.md) | Architecture constraints C001-CON-12 to C001-CON-19 |
| `60-architecture/sequences/` | Sequence diagrams of the main flows |
| [70-dod.md](70-dod.md) | Definition of Done items of the change |
| [questions-log.md](questions-log.md) | Questions and P-01 answers of the spec phase |
| [90-critic-report.md](90-critic-report.md) | Spec review findings |
| [80-traceability.md](80-traceability.md) | Generated trace matrix (do not edit) |
| [85-open-items.md](85-open-items.md) | Generated list of markers (do not edit) |

## Capabilities and ID blocks
AC IDs derive from the requirement: one criterion `C001-AC-<req-seq>.1` per requirement. TS blocks
are listed per capability in the next section.

| Capability | Folder | US | REQ | AC | TS |
|---|---|---|---|---|---|
| C001-CAP-01 Query API and agent loop | [CAP-01-query-api-and-agent-loop](20-capabilities/CAP-01-query-api-and-agent-loop/stories.md) | C001-US-0101 to C001-US-0111 | C001-REQ-0101 to C001-REQ-0154 (54) | 54 | 114 |
| C001-CAP-02 Model client and authentication | [CAP-02-model-client-and-auth](20-capabilities/CAP-02-model-client-and-auth/stories.md) | C001-US-0201 to C001-US-0207 | C001-REQ-0201 to C001-REQ-0243 (43) | 43 | 103 |
| C001-CAP-03 Tool framework and custom tools | [CAP-03-tool-framework-and-custom-tools](20-capabilities/CAP-03-tool-framework-and-custom-tools/stories.md) | C001-US-0301 to C001-US-0305 | C001-REQ-0301 to C001-REQ-0326 (26) | 26 | 54 |
| C001-CAP-04 File and search tools | [CAP-04-file-and-search-tools](20-capabilities/CAP-04-file-and-search-tools/stories.md) | C001-US-0401 to C001-US-0405 | C001-REQ-0401 to C001-REQ-0454 (54) | 54 | 107 |
| C001-CAP-05 Bash tool | [CAP-05-bash-tool](20-capabilities/CAP-05-bash-tool/stories.md) | C001-US-0501 to C001-US-0506 | C001-REQ-0501 to C001-REQ-0532 (32) | 32 | 73 |
| C001-CAP-06 Web tools | [CAP-06-web-tools](20-capabilities/CAP-06-web-tools/stories.md) | C001-US-0601 to C001-US-0603 | C001-REQ-0601 to C001-REQ-0635 (35) | 35 | 93 |
| C001-CAP-07 Permissions | [CAP-07-permissions](20-capabilities/CAP-07-permissions/stories.md) | C001-US-0701 to C001-US-0708 | C001-REQ-0701 to C001-REQ-0775 (75) | 75 | 144 |
| C001-CAP-08 Settings and workspace trust | [CAP-08-settings-and-workspace-trust](20-capabilities/CAP-08-settings-and-workspace-trust/stories.md) | C001-US-0801 to C001-US-0807 | C001-REQ-0801 to C001-REQ-0836 (36) | 36 | 60 |
| C001-CAP-09 Sessions | [CAP-09-sessions](20-capabilities/CAP-09-sessions/stories.md) | C001-US-0901 to C001-US-0908 | C001-REQ-0901 to C001-REQ-0944 (44) | 44 | 77 |
| C001-CAP-10 Context compaction | [CAP-10-context-compaction](20-capabilities/CAP-10-context-compaction/stories.md) | C001-US-1001 to C001-US-1004 | C001-REQ-1001 to C001-REQ-1018 (18) | 18 | 55 |
| C001-CAP-11 System prompt and project context | [CAP-11-system-prompt-and-project-context](20-capabilities/CAP-11-system-prompt-and-project-context/stories.md) | C001-US-1101 to C001-US-1103 | C001-REQ-1101 to C001-REQ-1115 (15) | 15 | 42 |
| C001-CAP-12 CLI app | [CAP-12-cli-app](20-capabilities/CAP-12-cli-app/stories.md) | C001-US-1201 to C001-US-1214 | C001-REQ-1201 to C001-REQ-1248, C001-REQ-1254 to C001-REQ-1270 (65) | 65 | 181 |

The TS column counts scenarios and scenario outlines.

## TS blocks
IDs are never renumbered, so the existing forms stay. Each capability allocates further TS IDs only
inside its own block, after its highest ID.

| Capability | TS block | Note |
|---|---|---|
| C001-CAP-01 | `C001-TS-01001` to `C001-TS-01999` | 5 digits; distinct from CAP-10's 4-digit `C001-TS-10nn` |
| C001-CAP-02 | `C001-TS-02001` to `C001-TS-02999` | 5 digits |
| C001-CAP-03 | `C001-TS-03001` to `C001-TS-03999` | 5 digits |
| C001-CAP-04 | `C001-TS-0401` to `C001-TS-0499`, overflow `C001-TS-04501` to `C001-TS-04599` | 4 digits plus a 5-digit overflow block |
| C001-CAP-05 | `C001-TS-0501` to `C001-TS-0599` | 4 digits |
| C001-CAP-06 | `C001-TS-0601` to `C001-TS-0699` | 4 digits |
| C001-CAP-07 | `C001-TS-0701` to `C001-TS-0799`, overflow `C001-TS-07501` to `C001-TS-07599` | 4 digits plus a 5-digit overflow block, as for CAP-04 |
| C001-CAP-08 | `C001-TS-0801` to `C001-TS-0899` | 4 digits |
| C001-CAP-09 | `C001-TS-0901` to `C001-TS-0999` | 4 digits |
| C001-CAP-10 | `C001-TS-1001` to `C001-TS-1099` | 4 digits; distinct from CAP-01's 5-digit `C001-TS-010nn` |
| C001-CAP-11 | `C001-TS-1101` to `C001-TS-1199` | 4 digits |
| C001-CAP-12 | `C001-TS-1201` to `C001-TS-1299`, overflow `C001-TS-1300` to `C001-TS-1399` | CHG-001 has twelve capabilities, so no other capability claims the overflow block |

## ID counts
All counts date from the D-016 to D-018 revision (Q-resumestorage-01, Round 28), 2026-12-02, and its re-review fixes of 2026-12-03 (critic CR-61 and CR-64: C001-TS-0947 and C001-TS-0948 in C001-CAP-09); the TS count includes C001-TS-07508 to C001-TS-07514 of the D-012, D-013, D-019 and D-020 revision (2026-12-04) and C001-TS-07515 to C001-TS-07542 of the D-021 to D-036 revision (2026-12-04), and the REQ and AC counts include C001-REQ-0773 and C001-AC-0773.1 of the D-021 and D-022 revision (2026-12-04); the REQ, AC and TS counts include C001-REQ-0774, C001-AC-0774.1, C001-TS-07543 and C001-TS-07544, split from C001-REQ-0773, C001-AC-0773.1, C001-TS-07540 and C001-TS-07541 in the re-review fixes of 2026-12-04 (critic CR-78); the TS count includes C001-TS-07545 of the D-038, D-040 and D-041 revision (2026-12-05); the US, REQ, AC and TS counts include C001-US-1211 to C001-US-1214, C001-REQ-1254 to C001-REQ-1270, C001-AC-1254.1 to C001-AC-1270.1 and C001-TS-1336 to C001-TS-1380 of the Round 48 revision (2026-12-06), and C001-US-0906 to C001-US-0908, C001-REQ-0931 to C001-REQ-0944, C001-AC-0931.1 to C001-AC-0944.1 and C001-TS-0949 to C001-TS-0976 of the Round 50 revision (2026-12-06); the TS count includes C001-TS-0977 and C001-TS-1381 to C001-TS-1383 of the critique fixes of 2026-12-07 (critic CR-135); the IF count includes C001-IF-016 of the Round 48 revision; the REQ and AC counts include C001-REQ-0242, C001-REQ-0532 and C001-REQ-0775 of the D-057 revision (2026-12-07, Q-winconsole-01) and one criterion for each, and C001-REQ-0243 and C001-AC-0243.1 of its re-review fixes (2026-12-07, critic CR-142, Q-helperinterrupt-01); the TS count includes C001-TS-0570 to C001-TS-0573, C001-TS-02100 and C001-TS-07546 of the D-057 revision and C001-TS-02101 to C001-TS-02103 of its re-review fixes (2026-12-07, critic CR-142 and CR-144); the REQ and AC counts include C001-REQ-1113 of the D-066 revision (2026-12-09, Q-d066-01) and one criterion for it, and the TS count includes C001-TS-1138 of that revision; the REQ, AC and TS counts include C001-REQ-1114, C001-AC-1114.1 and C001-TS-1139 to C001-TS-1141 of the same revision (Round 57); the REQ and AC counts include C001-REQ-1115 and C001-AC-1115.1 of its re-review fixes (2026-12-09, critic CR-153), and the TS count includes C001-TS-1142 of those fixes. US, REQ, NFR and TS come from `sdd trace 001`; the other types are counted from their defining tables, headings or bullets. AC counts one criterion per requirement. Live counts come from `sdd trace 001`.

| Type | Count |
|---|---|
| GOAL | 6 |
| SC | 7 |
| NG | 7 |
| AS | 4 |
| CON | 19 |
| CAP | 12 |
| US | 81 |
| REQ | 497 |
| NFR | 16 |
| AC | 497 |
| TS | 1103 |
| INV | 15 |
| IF | 16 |
| COMP | 16 |
| DOD | 37 |
