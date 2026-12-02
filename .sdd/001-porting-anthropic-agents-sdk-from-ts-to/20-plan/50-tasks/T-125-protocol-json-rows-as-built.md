---
id: "C001-T-125"
title: "Protocol JSON scenarios recorded as built: unknown fields, null fields and unknown tool-result items"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: blocked
depends_on: [C001-T-006, C001-T-008]
implements: [C001-REQ-0117, C001-REQ-0118]
satisfies_ac: []
verified_by: [C001-TS-01033, C001-TS-01110, C001-TS-01111]
components: [C001-COMP-001]
risk_refs: []
estimate: S
report: { commit: a978dcb, completed_at: null, notes: "all other rows pass; is_synthetic now always written; blocked: D-014 on C001-TS-01111 (ping event not in the message schema)" }
---

# C001-T-125 — Protocol JSON scenarios recorded as built

## Intent

The spec revision of 2026-12-02 recorded the JSON behaviour of `oxigent-protocol` as C001-T-006
and C001-T-007 built it (Q-serdeasbuilt-01, Q-diagserde-01; 10-spec questions-log Rounds 19 and
20): unknown fields survive the round trip on message-level structs only, required nullable fields
are written as `null`, and an unknown tool-result content item reads as `UserContentBlock::Unknown`.
This task writes the new and changed scenarios as tests against the existing code. C001-T-006 is
done, so the changed C001-TS-01033 moves here from its `verified_by`.

- **Interfaces:** C001-IF-002 §1 (unknown fields, `None` fields), §3, §7; C001-IF-003.
- **Scenarios:** C001-TS-01033 (new row "a new tool-result content item"), C001-TS-01110 (kept on the message object and the inner `message` object, dropped on a content block and `usage`), C001-TS-01111 (four `None` fields written as `null`, valid against the message schema).
- **No code change expected.** A failing row is a defect in the protocol module of C001-T-006 or C001-T-007, fixed there with its module-level test extended (`handoff.md` "A scenario runs where all its parts exist").
- **DoD:** C001-DOD-001.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-protocol/tests/round_trip.rs` › tests (created by C001-T-006) | The new row of C001-TS-01033 and every row of C001-TS-01110 |
| modify | `crates/oxigent-protocol/tests/schema_messages.rs` › tests (created by C001-T-008) | C001-TS-01111 as the C001-T-125 extension of C001-TC-004, in the file that already holds the schema harness (`60-test-plan.md` §4, not a new `null_fields.rs`): each row serialised with `Message::to_json`, checked for the top-level `null` field and the other field on the JSON value, validated against the message schema and read back equal |

## Preconditions

- C001-T-006 and C001-T-008 done (C001-T-007 through C001-T-008).
- 10-spec G2 approved again after Rounds 17 to 20.

## Step outline (no production code)

1. Add the tool-result row to C001-TS-01033: a user message whose `tool_result` block holds an item of an unknown type reads as `UserContentBlock::Unknown` holding the whole block.
2. Write C001-TS-01110 with one assistant-message fixture per `place`; compare the written JSON field by field (kept or absent) and the known fields with the fixture.
3. Write C001-TS-01111 in `schema_messages.rs` for the assistant, user, stream-event and system status rows; validate the written JSON against the C001-IF-003 message schema with the harness already in that file.
4. Run the property tests of C001-TC-002 unchanged; they must still pass with the recorded rule.

## Verification

- `cargo test -p oxigent-protocol --test round_trip`
- `cargo test -p oxigent-protocol --test schema_messages`

## Done when

- [ ] C001-TS-01033, C001-TS-01110 and C001-TS-01111 pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] The property tests of C001-TC-002 and the existing schema checks of C001-TC-004 still pass
- [ ] Progress reported
