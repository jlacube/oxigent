---
id: "C001-T-100"
title: "Spec revision after Foundation: record the plan answers and ADR-derived constraints"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: todo
depends_on: [C001-T-003, C001-T-004, C001-T-005, C001-T-103]
implements: [C001-REQ-0204, C001-REQ-0236, C001-REQ-0237, C001-REQ-0239, C001-REQ-0240, C001-REQ-0303, C001-REQ-0325, C001-REQ-0326, C001-REQ-0449, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512, C001-REQ-0513, C001-REQ-0520, C001-REQ-0522, C001-REQ-0523, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530, C001-REQ-0608, C001-REQ-0609, C001-REQ-0617, C001-REQ-0618, C001-REQ-0629, C001-REQ-0630, C001-REQ-0631, C001-REQ-0632, C001-REQ-0633, C001-REQ-0634, C001-REQ-0729, C001-REQ-0834, C001-REQ-1243, C001-REQ-1244, C001-REQ-1248, C001-NFR-004]
satisfies_ac: []
verified_by: [C001-TS-02008, C001-TS-03005, C001-TS-0479, C001-TS-0517, C001-TS-0519, C001-TS-0618, C001-TS-0632, C001-TS-0636, C001-TS-0661, C001-TS-0664, C001-TS-1311, C001-TS-1332]
components: [C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-011, C001-COMP-012, C001-COMP-013, C001-COMP-015, C001-COMP-016]
risk_refs: [C001-RISK-014, C001-RISK-017]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-100 — Spec revision after Foundation: record the plan answers and ADR-derived constraints

## Intent

Run the single spec revision P-01 chose in Q-specrev-01 (questions-log Round 4): once C001-T-003
has verified the crate facts, the C001-T-004 spike and the C001-T-005 gate have an outcome and the
C001-T-103 spike has fed C001-ADR-011, revise the approved spec so that it again holds every
constraint the ADRs and the Round 4–6 answers put on the implementation, with a requirement, an
acceptance criterion and a scenario for every new behaviour. The same revision is where P-01
decides the open sub-cases listed below and confirms the 26 spec assumptions. The tasks whose
behaviour depends on a revised item start only after this task.

- **Owner:** P-01 with the spec writer (`/architect:revise spec 001`); the test designer maps the new scenarios in `60-test-plan.md`; the planner updates the task files; the implementer supplies the C001-T-003, C001-T-004, C001-T-005 and C001-T-103 outcomes.
- **Decision sources (decided by P-01):** Q-specrev-01, Q-bashcwd-01, Q-webfetchbody-01, Q-webfetchcharset-01 (Round 4); Q-proxyscheme-01, Q-mintty-01 (Round 5); Q-proxyscheme-02 (Round 6); the ADR-derived constraints of C001-ADR-001 to C001-ADR-010 recorded under Q-specrev-01 (`10-strategy.md` §4.1).
- **Open sub-cases (`10-strategy.md` §4.2), decided by P-01 in 10-spec questions-log Round 11 with the planner's proposals:** O-1 the Bash directory report when none is written (Q-bashcwdnone-01); O-2 the WebFetch charset when the header names no or an unknown label, and `<meta charset>` (Q-webfetchcharset-02); O-3 a proxy value without a scheme (Q-proxyscheme-03). Further decisions of the revision: Q-macoscase-01, Q-wslalias-01, Q-assumptions-01 (Round 12), Q-proxyreload-01, Q-bashcwdbad-01 (Round 13). The table after Targets names where each is recorded.
- **Milestone rule:** this task stays in C001-M-01. It is ordered right after C001-T-103 so that the critic review and the G2 and G3 re-approvals run while C001-T-006 to C001-T-008 are built. If it is not done when C001-T-008 is done, C001-M-01 stays open and no C001-M-02 task starts (C001-RISK-014); it never slips into a later milestone.
- **Calendar allowance:** effort L (spec writer and planner); up to 5 working days of calendar for the spec critic review and the G2 and G3 re-approvals, of which the 4 days of C001-T-006 to C001-T-008 overlap.
- **Gate effect:** the revision puts 10-spec in revision; G2 is approved again, and 20-plan turns stale and is approved again (G3) after the plan files that cite the old wording are checked. C001-ADR-011 (written by the architect from the C001-T-103 outcome) enters 20-plan before that G3 re-approval.
- **Links:** `implements` and `verified_by` name the requirements whose text this task amends and the scenarios that must stay consistent with the new text; the behaviour itself is built and tested by the tasks named per row.

## Targets

Each row is one revision item; the spec writer records it citing its question or ADR. "New REQ/AC/TS" means a requirement with acceptance criteria and scenarios; the scenario content is listed in `60-test-plan.md` §10.

| Kind | Target | Change |
|---|---|---|
| modify | `10-spec/50-interfaces/builtin-tools.md` › C001-IF-012 §9 | Final working directory reported through a per-command temporary file whose path is passed in an environment variable, replacing file descriptor 3 (Q-bashcwd-01, decided). Open sub-case O-1, decided here: the outcome when no report is written (command ended before the epilogue, ended with `exit`, or deleted or emptied the file); planner's proposal: the directory stays unchanged and no notice is given. Affects C001-T-052 |
| modify | `10-spec/50-interfaces/oxigent-api.md` › C001-IF-001 §11 | Name of the environment variable of the directory report file (`OXIGENT_CWD_FILE`); an `env` option or `env` settings entry naming it cannot redirect the file (Q-bashcwd-01). Affects C001-T-052, C001-T-053 |
| modify | `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md`, `acceptance.md` › C001-REQ-0510 to C001-REQ-0513, C001-TS-0519 | Amend the requirements to the file mechanism; add the row "cd sub && exit 0" to C001-TS-0519 with the O-1 outcome; new TS for leftover files, deleted file, outside path, `env` redirection and concurrent calls (`60-test-plan.md` §10). Affects C001-T-052, C001-T-053 |
| modify | `10-spec/50-interfaces/builtin-tools.md` › C001-IF-012 §10 | WebFetch body cap of 10 MiB with a `too_large` error result, on the direct and the proxy path (Q-webfetchbody-01, decided); `charset` declared in the `Content-Type` header decoded with `encoding_rs`, invalid sequences to U+FFFD (Q-webfetchcharset-01, decided). Open sub-case O-2, decided here: no label, an unknown label, a byte-order mark against the label, and whether `<meta charset>` is read; planner's proposal: UTF-8 for no or an unknown label, the byte-order mark wins, `<meta charset>` not read. Affects C001-T-063, C001-T-064 |
| modify | `10-spec/20-capabilities/CAP-06-web-tools/requirements.md`, `acceptance.md` › next to C001-REQ-0609; C001-REQ-0618; C001-TS-0636 | New REQ/AC/TS for the body cap (exactly 10 485 760 bytes, one byte more, `Content-Length` above the cap, chunked body, proxy path); C001-REQ-0618 amended for the charset rule, rows with declared non-UTF-8 charsets added to C001-TS-0636, new TS for the O-2 outcomes. Affects C001-T-064 |
| modify | `10-spec/50-interfaces/errors.md` › WebFetch error kinds | Row for `too_large` (cap named in the message) (Q-webfetchbody-01). Affects C001-T-064 |
| modify | `10-spec/50-interfaces/messages-api-usage.md` › C001-IF-014 §2 | A proxy variable (`HTTP_PROXY`, `HTTPS_PROXY`, lowercase forms) whose value is not an `http` or `https` URL is one configuration error naming the variable and never its value, never retried (Q-proxyscheme-01). The same check runs in the shared proxy rule function at every evaluation: at session start, at the first request after a turn-start reload that introduces the value (that turn fails with the same error), and on WebFetch's opt-in proxy path (Q-proxyscheme-02, decided). Open sub-case O-3, decided here: a value without a scheme such as `proxy.local:3128`; planner's proposal: the same configuration error, matching the absolute-URL rule of C001-REQ-0237. Affects C001-T-011, C001-T-047, C001-T-063 |
| modify | `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md`, `acceptance.md` › next to C001-REQ-0236 | New REQ/AC/TS for the proxy-value error at start (outline over the four variable names), after a turn-start reload, and for the O-3 outcome. Affects C001-T-011, C001-T-047 |
| modify | `10-spec/20-capabilities/CAP-06-web-tools/requirements.md`, `acceptance.md` › C001-REQ-0629; C001-TS-0661, C001-TS-0664, C001-TS-0665 | State that an unsupported proxy value on the opt-in path gives the configuration error of C001-IF-014 §2, not `network_failure`; adjust the three scenarios (Q-proxyscheme-02). Affects C001-T-063 |
| modify | `10-spec/50-interfaces/errors.md` › configuration errors | Row for the proxy-value configuration error naming the variable (Q-proxyscheme-01, Q-proxyscheme-02). Affects C001-T-011 |
| modify | `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md` › proxy error; note under C001-TS-1332 | New TS: the CLI app exits with status 3, the start-error status of C001-IF-004 (ERR-CLI-003), before any request and names the variable, not its value, on standard error (Q-proxyscheme-01); the note under C001-TS-1332 names the unit-level check of the console-mode rule (Q-mintty-01). Affects C001-T-083, C001-T-087 |
| modify | `10-spec/50-interfaces/oxigent-cli.md` › C001-IF-004 "Terminal state", "Terminal input" | A failed console-mode query on a terminal handle counts as interpreting control sequences; the input flush is best-effort (Q-mintty-01, decided; affects C001-T-083); the Windows stdin reader keeps no cooked console read pending while a turn runs (C001-ADR-010; affects C001-T-084) |
| modify | `10-spec/50-interfaces/builtin-tools.md` › C001-IF-012 §2; `10-spec/20-capabilities/CAP-03-tool-framework-and-custom-tools/requirements.md`, `acceptance.md` › C001-REQ-0303 | JSON Schema `$ref` resolution in memory only, no validator network or file access, an external `$ref` fails ERR-CFG-009 (C001-ADR-004 item 5); a `pattern` or `patternProperties` value that needs look-around or backreferences fails ERR-CFG-009 naming the pattern, with a parity note against the reference (C001-ADR-004 item 6); new TS for both cases. Affects C001-T-020 |
| modify | `10-spec/60-architecture/constraints.md` and `10-spec/30-nfr/nfr.md` › C001-NFR-004 method | No workspace crate installs a process-wide rustls `CryptoProvider`; `aws-lc-sys` banned while ring is the provider (C001-ADR-001). Affects C001-T-002, C001-T-011 |
| modify | `10-spec/60-architecture/architecture.md` › C001-COMP-005 | Third-party parser types stay inside the Bash-analysis adapter (C001-ADR-002, outcome of C001-T-004). Affects C001-T-039 |
| modify | `10-spec/60-architecture/architecture.md` › §6.1 | Process-tree residual risks of C001-ADR-003: `setsid` or `setpgid` escape on Unix, uninterruptible sleep, no group clean-up when the host dies on Unix; plus the Job Object assignment outcome of C001-T-003 if it is the accepted-residual-risk row of `10-strategy.md` §5. Affects C001-T-049, C001-T-099 |
| modify | `10-spec/20-capabilities/CAP-04-file-and-search-tools/requirements.md` › C001-REQ-0449 | Parity note: `.gitignore` honoured outside git repositories differs from ripgrep's default (C001-ADR-006). Affects C001-T-060, C001-T-099 |
| modify | `10-spec/` › the 26 `[ASSUMPTION: …]` markers listed in `10-spec/85-open-items.md` | P-01 confirms each assumption or replaces it with a decided text; a replaced assumption becomes a revision item of this table, and the tasks that build it are re-checked by the planner (C001-RISK-017) |
| modify | `20-plan/` › task files, `10-strategy.md` §4, `60-test-plan.md` §10 | The planner replaces the "as C001-T-100 records it" citations with the revised section and ID references and adds the new TS to the `verified_by` lists; the test designer maps every new TS to its test case |

**Where the revision recorded the decisions (10-spec questions-log Rounds 11–13; the planner's task updates follow these IDs):**

| Decision | Outcome | Recorded in | Built by |
|---|---|---|---|
| O-1, Q-bashcwdnone-01 (Round 11) | No directory report: start directory kept, no notice | C001-REQ-0527, C001-IF-012 §9 step 4, row "cd sub && exit 0" of C001-TS-0519, C001-TS-0557, C001-TS-0558 | C001-T-052 |
| Q-bashcwdbad-01 (Round 13) | A report that names no existing directory by an absolute path resets with the notice | C001-REQ-0512, C001-REQ-0513, C001-IF-012 §9 step 3, C001-TS-0559, C001-TS-0560 | C001-T-052 |
| Q-bashcwd-01 follow-ups | Report file removed in every outcome; `OXIGENT_CWD_FILE` beyond the reach of `env` inputs; simultaneous sessions kept apart | C001-REQ-0528 to C001-REQ-0530, C001-IF-001 §11, C001-TS-0561 to C001-TS-0563 | C001-T-052 |
| O-2, Q-webfetchcharset-02 (Round 11) | UTF-8 for no or an unknown label, byte-order mark wins, `<meta charset>` not read | C001-REQ-0632, C001-REQ-0633, C001-REQ-0618, C001-IF-012 §10, C001-TS-0677 to C001-TS-0681 | C001-T-064 |
| Q-webfetchbody-01 | 10 MiB cap, `too_large`, reading stops at the cap | C001-REQ-0630, C001-REQ-0631, C001-IF-012 §10, `errors.md` §2, C001-TS-0672 to C001-TS-0676 | C001-T-064 |
| O-3, Q-proxyscheme-03 (Round 11) | A scheme-less proxy value is the same configuration error | C001-REQ-0239, C001-REQ-0240, C001-REQ-0634, C001-IF-014 §2, ERR-CFG-021 | C001-T-011, C001-T-034, C001-T-047, C001-T-063 |
| Q-proxyreload-01 (Round 13) | A turn start re-applies only the proxy variables of the `env` key | C001-REQ-0834, C001-TS-0856, C001-TS-02090, C001-TS-02091 | C001-T-047 |
| Q-wslalias-01 (Round 12) | The WSL app-execution alias is never used, also as a configured path | C001-REQ-0522, C001-REQ-0520, C001-REQ-0523, C001-IF-012 §9, C001-TS-0564 | C001-T-048 |
| Q-macoscase-01 (Round 12) | macOS `case_rule_at` stays `Unknown`; accepted residual risk | C001-IF-011 §6, architecture §6.1 | C001-T-038 |
| Q-assumptions-01 (Round 12) | All 26 assumption markers confirmed as written | The requirements citing Q-assumptions-01 | unchanged tasks |
| C001-ADR-004 items 5, 6 | External `$ref` and look-around or backreference patterns rejected | C001-REQ-0325, C001-REQ-0326, C001-IF-012 §2, C001-TS-03050 to C001-TS-03054 | C001-T-020 |
| C001-ADR-001 points 2, 8 | One explicit provider, none installed process-wide, `aws-lc-sys` banned | C001-CON-19, C001-NFR-004 | C001-T-002, C001-T-011 |
| Q-proxyscheme-01 (CLI) | Status 3 (ERR-CLI-003), variable named, value hidden | C001-TS-1334 | C001-T-087 |
| C001-T-005 outcome | Own converter on the `html5ever` tokenizer replaces htmd | C001-REQ-0608 | C001-T-005, C001-T-064 |

**Items for the architect (not spec text; this task lists them, the architect writes them before the G3 re-approval):**

- C001-ADR-009 point 4 says "Any other proxy scheme gives `network_failure` naming the proxy". Q-proxyscheme-02 replaced that outcome with the configuration error of C001-IF-014 §2, naming the variable and never the value. The ADR needs a superseding note or a superseding ADR.
- C001-ADR-011, pseudo-terminal backend and Windows console control events, from the C001-T-103 outcome (`10-strategy.md` §5).
- Any superseding ADR that a failed check of C001-T-003, C001-T-004 or C001-T-005 needs (`10-strategy.md` §5): C001-ADR-012, which supersedes C001-ADR-005 (own converter on the `html5ever` tokenizer, C001-T-005 outcome), and notes on the ADRs whose checks changed names or applied a fallback (C001-ADR-001 `tls_backend_preconfigured`, C001-ADR-002 bash-mode options, C001-ADR-003 suspended start, C001-ADR-004 `MIT-0`, C001-ADR-008 macOS `Unknown`, C001-ADR-010 event-level drain).

## Preconditions

- C001-T-003 done: `docs/dependencies.md` records an outcome for every ADR check.
- C001-T-004, C001-T-005 and C001-T-103 done: the parser, the converter and the pseudo-terminal candidate are known (a fallback changes the wording of the affected items).
- P-01 available for the open sub-cases, the assumption confirmation and the G2 and G3 re-approvals.

## Step outline (no production code)

1. Collect the outcomes of C001-T-003, C001-T-004, C001-T-005 and C001-T-103; if a fallback was applied, adjust the affected item wording to the fallback crate or mechanism.
2. P-01 runs `/architect:revise spec 001`. P-01 decides the open sub-cases O-1 to O-3 and confirms or replaces each of the 26 assumptions.
3. The spec writer amends every file of Targets, one item per row, each citing its question or ADR; every new behaviour gets a REQ, AC and TS.
4. Re-run `sdd lint 001 --phase 10-spec` and `sdd trace 001 --write`; the spec critic reviews the revised sections; P-01 re-approves G2.
5. The test designer maps every new or adjusted TS in `60-test-plan.md`. The planner updates the task files that cite the revision (C001-T-002, C001-T-005, C001-T-011, C001-T-013, C001-T-020, C001-T-034, C001-T-038, C001-T-039, C001-T-047, C001-T-048, C001-T-049, C001-T-052, C001-T-053, C001-T-060, C001-T-062, C001-T-063, C001-T-064, C001-T-077, C001-T-083, C001-T-084, C001-T-087, C001-T-088, C001-T-099), adds the new TS to their `verified_by`, and `10-strategy.md` §4. The architect writes the items listed above. P-01 re-approves G3.
6. Report this task done; the dependent tasks may start.

## Verification

- `sdd lint 001 --phase 10-spec` reports no finding in the revised files
- `sdd trace 001` resolves every ID the revised sections name and shows TR-06 and TR-08 at 100 % with the new REQ and TS included
- `sdd gate show 001 10-spec` and `sdd gate show 001 20-plan` show G2 and G3 approved after the revision date

## Done when

- [ ] Every row of Targets is recorded in the spec, citing its question or ADR
- [ ] Every new behaviour (body cap, charset decoding, proxy-value error at start and after reload, proxy-value error on the WebFetch path, directory report file, schema pattern rejection, external `$ref`, CLI proxy error) has a REQ, an AC and a TS
- [ ] The open sub-cases O-1 to O-3 are decided by P-01 and recorded; no task decided them earlier
- [ ] P-01 has confirmed or replaced each of the 26 assumptions
- [ ] `60-test-plan.md` maps every new TS, and the dependent tasks' `verified_by` list them
- [ ] The architect items above are written (C001-ADR-009 superseding note, C001-ADR-011)
- [ ] G2 and G3 are approved again
- [ ] Progress reported
