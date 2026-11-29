---
id: "CHG-001"
title: "Porting Anthropic Agents SDK from TS to Rust - keeping spirit but can be designed and implemented differently"
kind: "greenfield"
profile: "full"
status: active
phase: 20-plan
phases:
  00-ideation: { status: approved, approved_hash: "sha256:2400b2564d2ce9bdacbadc5332e6860f8f7ac6a6656b651966a50dff206ec54c", approved_at: 2026-11-28, approved_by: "Jerome LACUBE" }
  10-spec: { status: approved, approved_hash: "sha256:136f3c98e0180b7b44debe7553966b04ed0dd23b9639590e9107be71ffa3a8ab", approved_at: 2026-11-29, approved_by: "Jerome LACUBE" }
  20-plan: { status: approved, approved_hash: "sha256:d595090903ce2fce29e60c8ddf86eaafaee730d50455aa0ad7e20287db9c2cb7", approved_at: 2026-11-29, approved_by: "Jerome LACUBE" }
implementation: { status: not-started }
stopped: null
owners: []
defects:
  - { id: D-001, ref: C001-IF-002, summary: "IF-002 §8 requires a JSON form for PermissionRule, RuleBehavior, PermissionUpdate, UpdateDestination, but IF-003 and no other interface define it; reference SDK uses camelCase. Found by C001-T-007.", reporter: "Jerome LACUBE", date: 2026-11-29, status: closed, resolution: "Spec revision C001-T-100 (Q-permjson-01, 10-spec Round 15): C001-IF-003 message.schema.json $defs and C001-IF-002 §1/§6 define the snake_case JSON form of PermissionRule, RuleBehavior, PermissionUpdate and UpdateDestination, with a parity note; G2 re-approved 2026-11-29", closed_at: 2026-11-29 }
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
