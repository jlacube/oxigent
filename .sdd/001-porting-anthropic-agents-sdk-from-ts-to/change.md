---
id: "CHG-001"
title: "Porting Anthropic Agents SDK from TS to Rust - keeping spirit but can be designed and implemented differently"
kind: "greenfield"
profile: "full"
status: active
phase: 10-spec
phases:
  00-ideation: { status: approved, approved_hash: "sha256:2400b2564d2ce9bdacbadc5332e6860f8f7ac6a6656b651966a50dff206ec54c", approved_at: 2026-11-28, approved_by: "Jerome LACUBE" }
  10-spec: { status: approved, approved_hash: "sha256:2ed9f29ef36e2056a07805ad1a20dc8397d92dfeb1576a5b45ca7536ea4c1abf", approved_at: 2026-12-02, approved_by: "Jerome LACUBE" }
  20-plan: { status: stale, approved_hash: "sha256:d595090903ce2fce29e60c8ddf86eaafaee730d50455aa0ad7e20287db9c2cb7", approved_at: 2026-11-29, approved_by: "Jerome LACUBE" }
implementation: { status: not-started }
stopped: null
owners: []
defects:
  - { id: D-001, ref: C001-IF-002, summary: "IF-002 §8 requires a JSON form for PermissionRule, RuleBehavior, PermissionUpdate, UpdateDestination, but IF-003 and no other interface define it; reference SDK uses camelCase. Found by C001-T-007.", reporter: "Jerome LACUBE", date: 2026-11-29, status: closed, resolution: "Spec revision C001-T-100 (Q-permjson-01, 10-spec Round 15): C001-IF-003 message.schema.json $defs and C001-IF-002 §1/§6 define the snake_case JSON form of PermissionRule, RuleBehavior, PermissionUpdate and UpdateDestination, with a parity note; G2 re-approved 2026-11-29", closed_at: 2026-11-29 }
  - { id: D-002, ref: C001-IF-015, summary: "model-table.schema.json cannot express (1) Haiku 5.5 prompt-length price tier (0.10/0.50 up to 100K prompt tokens, 0.50/2.50 above), (2) models that reject thinking disabled (Opus 5.5, Sonnet 5.5, Fable 5.x; Opus 5 and Haiku 5.5 only at effort high or below), needed by C001-REQ-0219, (3) the review date T-010 step 1 asks to record in the file (no extra fields allowed). T-010 uses the base Haiku tier and records the date in data/README.md; affects C001-T-014 and C001-T-016.", reporter: C001-T-010, date: 2026-11-29, status: open, resolution: null, closed_at: null }
  - { id: D-003, ref: C001-TS-01087, summary: "TS-01087 requires every public function returning Result in oxigent and oxigent-protocol to use the public error enum, but C001-IF-002 itself declares Message::from_json -> Result<Message, ProtocolError> and FromStr for PermissionRule with Err = RuleParseError, and oxigent-protocol cannot depend on oxigent::Error (dependency direction, C001-CON-12). The scenario needs a scope (oxigent only? inherent fns only? exempt protocol errors?).", reporter: C001-T-018, date: 2026-11-29, status: open, resolution: null, closed_at: null }
  - { id: D-004, ref: C001-TS-01026, summary: "C001-TS-01026 (verified_by of C001-T-028) needs Client::interrupt, which C001-T-030 builds, and C001-T-030 depends on C001-T-028: the scenario cannot run in its task; move it to C001-T-030 (interrupt.rs) or reorder", reporter: implementer, date: 2026-11-30, status: closed, resolution: "C001-TS-01026 runs in crates/oxigent/tests/interrupt.rs with C001-T-030 (9923caf); plan text to move it from C001-T-028 to C001-T-030 later (P-01, 2026-11-30)", closed_at: 2026-11-30 }
  - { id: D-005, ref: C001-TS-01074, summary: "C001-TS-01074 row 'a budget of 0.01 USD spent at 0.012 USD' expects the next request to hold the synthetic tool result, but C001-TS-01065 (C001-REQ-0134) refuses that turn with 0 requests once the budget is spent: the row cannot hold; drop the row or observe the result another way", reporter: implementer, date: 2026-11-30, status: open, resolution: null, closed_at: null }
  - { id: D-006, ref: C001-TS-0788, summary: "C001-TS-0788 row 4 (blockReadsOutsideWorkingDirectories) requests a Read on /work/proj/a.txt, inside the working directories, which the built-in read approval (C001-REQ-0740, step 5 of C001-REQ-0715) approves before the ask outcome: the callback is never asked, so no changed input arises and the row cannot hold; use a call that reaches the callback (for example a Read outside the working directories or under an ask rule)", reporter: "Jerome LACUBE", date: 2026-12-01, status: open, resolution: null, closed_at: null }
  - { id: D-007, ref: C001-TS-0788, summary: "C001-TS-0788 row 2 (a deny rule in bypassPermissions) requests a Bash call 'make test' that the bypassPermissions mode approves at step 3 of C001-REQ-0715 (C001-REQ-0706) before the ask outcome: the callback is never asked, so no changed input arises and the row cannot hold as written", reporter: "Jerome LACUBE", date: 2026-12-01, status: open, resolution: null, closed_at: null }
  - { id: D-008, ref: C001-REQ-0749, summary: "C001-IF-011 §9 names the lexical form of the path in suggested Read and Edit rules, but §8 approves a call only when both the lexical and the resolved form match an allow rule (stricter outcome): for a path whose forms differ (a symbolic link, macOS /var -> /private/var, Windows 8.3 short names) the suggestion does not approve the same call, against C001-REQ-0749; suggest both forms, or let §8 approve on the lexical form for suggested rules", reporter: "Jerome LACUBE", date: 2026-12-01, status: open, resolution: null, closed_at: null }
  - { id: D-009, ref: C001-TS-02020, summary: "errors.md ERR-DIAG-009 words warning auth.key_helper_slow as 'key helper <command> took longer than 10 s', naming the command, but C001-TS-02020 uses the key-helper command 'sleep <seconds>; echo key-slow-9d1e' and requires that no diagnostic record contains 'key-slow-9d1e', which the command text holds; either the warning names the helper by its credential source (option:key_helper, settings:apiKeyHelper) or the scenario's canary must not appear in the command", reporter: "Jerome LACUBE", date: 2026-12-01, status: open, resolution: null, closed_at: null }
  - { id: D-010, ref: C001-TS-0512, summary: "C001-TS-0512 lists 'env FOO=1 diff file.txt other.txt' as a command whose exit status 1 is a valid result, but C001-IF-012 §9 decides the exit-code rule of C001-REQ-0506 on the first subcommand after the stripping of C001-IF-011 §4.3, which explicitly does not strip env, so the command name is env, which is not a listed command, and the result is an error; either §4.3 or §9 strips env (with its assignments) for the exit-code rule, or the row is dropped", reporter: "Jerome LACUBE", date: 2026-12-01, status: open, resolution: null, closed_at: null }
  - { id: D-011, ref: C001-TS-0790, summary: "C001-TS-0790 needs all 100 updates saved, but storage-layout §5 update locks (try_lock every 50 ms, 5 s timeout) let one writer starve the other: on slow Windows disks 50 back-to-back saves exceed 5 s and the waiting save times out (6 CI failures); needs a fair or blocking lock wait, a longer timeout, or a relaxed scenario", reporter: "Jerome LACUBE", date: 2026-12-02, status: open, resolution: null, closed_at: null }
  - { id: D-012, ref: C001-REQ-0749, summary: "Bash calls that ask only because of a redirect or tee target (C001-IF-011 §4.6) get a suggestion that does not approve the call (make > /tmp/x gets Bash(make)) or none (echo hi > /tmp/x), against C001-REQ-0749; fix needs Edit/Read rules for the targets in the C001-IF-011 §9 Bash row plus code. Found by the architect in the 2026-12-02 revision; P-01 Q-bashredirsuggest-01: fix later", reporter: "Jerome LACUBE", date: 2026-12-02, status: open, resolution: null, closed_at: null }
  - { id: D-013, ref: C001-REQ-0749, summary: "Bash calls with a subcommand starting with an assignment that no allow rule can match (C001-REQ-0732) get a suggestion that does not approve the call (FOO=bar make && cargo build gets only Bash(cargo build)), against the intent of C001-REQ-0749; critic CR-52, P-01 Q-bashassignsuggest-01: fold into D-012, fix together before C001-M-06 (Q-redirfix-01)", reporter: "Jerome LACUBE", date: 2026-12-02, status: open, resolution: null, closed_at: null }
waivers: []
---
# CHG-001 — Porting Anthropic Agents SDK from TS to Rust - keeping spirit but can be designed and implemented differently

## Index
- `00-ideation/` — ideation (gate G1)
- `10-spec/` — specification (gate G2)
- `20-plan/` — plan (gate G3; implementers start at `20-plan/handoff.md`)

## Gate log
| Date | Gate | Decision | Words of approver | Waivers | Usage |
|---|---|---|---|---|---|
| 2026-11-28 | G1 (ideation) | **Approved** | "Approve" | none | unavailable |
| 2026-11-28 | G2 (spec) | **Approved** | "Approve" | none | unavailable |
| 2026-11-29 | G3 (plan) | **Approved** | "Approve" | none | unavailable |
| 2026-11-29 | G2 (spec) | **Revise** | "C001-T-100: record the plan answers (Rounds 4-6), the ADR-derived constraints and the C001-T-003/004/005/103 outcomes; decide O-1 to O-3, the WSL alias and the 26 assumptions" | none | unavailable |
| 2026-11-29 | G2 (spec) | **Approved** | "Approve" | none | unavailable |
| 2026-11-29 | G3 (plan) | **Approved** | "Approve" | none | unavailable |
| 2026-12-02 | G2 (spec) | **Revise** | "Fix open defects D-002, D-003, D-005 to D-011; ratify the decisions taken in code (hand-off §3); settle the spec questions of hand-off §4; apply the plan edits of §5" | none | unavailable |
| 2026-12-02 | G2 (spec) | **Approved** | "Approve" | none | unavailable |
