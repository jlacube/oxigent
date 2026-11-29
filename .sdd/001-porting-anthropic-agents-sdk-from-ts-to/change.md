---
id: "CHG-001"
title: "Porting Anthropic Agents SDK from TS to Rust - keeping spirit but can be designed and implemented differently"
kind: "greenfield"
profile: "full"
status: active
phase: 20-plan
phases:
  00-ideation: { status: approved, approved_hash: "sha256:2400b2564d2ce9bdacbadc5332e6860f8f7ac6a6656b651966a50dff206ec54c", approved_at: 2026-11-28, approved_by: "Jerome LACUBE" }
  10-spec: { status: approved, approved_hash: "sha256:7e2fe50dff3adddf7bb4dcbe2b196d901e0d48b18cadb35ab8ed3b6232a2f282", approved_at: 2026-11-28, approved_by: "Jerome LACUBE" }
  20-plan: { status: approved, approved_hash: "sha256:8bda74dc4850d03c51f4fb18558466bfab0e316a92e2950795f9c3091815b3ac", approved_at: 2026-11-29, approved_by: "Jerome LACUBE" }
implementation: { status: not-started }
stopped: null
owners: []
defects:
  - { id: D-001, ref: C001-IF-002, summary: "IF-002 §8 requires a JSON form for PermissionRule, RuleBehavior, PermissionUpdate, UpdateDestination, but IF-003 and no other interface define it; reference SDK uses camelCase. Found by C001-T-007.", reporter: "Jerome LACUBE", date: 2026-11-29, status: open, resolution: null, closed_at: null }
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
