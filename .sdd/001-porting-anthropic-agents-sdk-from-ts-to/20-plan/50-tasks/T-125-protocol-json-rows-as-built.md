---
id: "C001-T-125"
title: "Protocol JSON scenarios recorded as built: unknown fields, null fields and unknown tool-result items"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-006, C001-T-008]
implements: [C001-REQ-0117, C001-REQ-0118, C001-REQ-0123]
satisfies_ac: []
verified_by: [C001-TS-01033, C001-TS-01110, C001-TS-01111, C001-TS-01112, C001-TS-01113, C001-TS-01114]
components: [C001-COMP-001, C001-COMP-002, C001-COMP-003]
risk_refs: []
estimate: S
report: { commit: 8bf9044, completed_at: 2026-12-02, notes: "schema copied (611f05f); TS-01111 ping row as written; TS-01112/01113 in partial_messages.rs, TS-01114 in retry_http.rs; no code change" }
---

# C001-T-125 — Protocol JSON scenarios recorded as built

## Intent

The spec revision of 2026-12-02 recorded the JSON behaviour of `oxigent-protocol` as C001-T-006
and C001-T-007 built it (Q-serdeasbuilt-01, Q-diagserde-01; 10-spec questions-log Rounds 19 and
20): unknown fields survive the round trip on message-level structs only, required nullable fields
are written as `null`, and an unknown tool-result content item reads as `UserContentBlock::Unknown`.
The D-014 revision (Rounds 25 and 26) put `ping` among the known stream event types of the message
schema and let it accept any later type except `error` (Q-pingevent-01, Q-streamevent-01). This task
copies that schema into `schemas/v1/` and writes the new and changed scenarios as tests against the
existing code. C001-T-006 is done, so the changed C001-TS-01033 moves here from its `verified_by`.

- **Interfaces:** C001-IF-002 §1 (unknown fields, `None` fields), §3, §7; C001-IF-003; C001-IF-014 §5.
- **Scenarios:** C001-TS-01033 (new row "a new tool-result content item"), C001-TS-01110 (kept on the message object and the inner `message` object, dropped on a content block and `usage`), C001-TS-01111 (four `None` fields written as `null`, valid against the message schema; the stream-event row with `{"type":"ping"}` as written), C001-TS-01112 (a later stream event type emitted unchanged, valid against the schema) and C001-TS-01113 (no `ping` emitted), the last two with partial messages on; C001-TS-01114 (critic CR-59: no `error` event emitted with partial messages on, and the retry succeeds).
- **No further code change expected.** Besides the schema copy, the only other non-test change was already made in a978dcb: `is_synthetic` is always written (`crates/oxigent-protocol/src/message.rs`, C001-TS-01111, the user row). A failing row is a defect in the protocol module of C001-T-006 or C001-T-007, or, for C001-TS-01112 and C001-TS-01113, in the session task of C001-T-024 (which forwards a later event type and drops `ping` as built), fixed there with its module-level test extended (`handoff.md` "A scenario runs where all its parts exist"). For C001-TS-01114 the HTTP transport of C001-T-013 (`oxigent-model` › `http.rs`, C001-COMP-002) turns the `error` event into a failure as built, so no stream event of it reaches the session (C001-IF-014 §7); a failure is a defect of C001-T-013, or of C001-T-015 when the retry does not happen, fixed there.
- **DoD:** C001-DOD-001.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `schemas/v1/message.schema.json` › copy of C001-IF-003 (created by C001-T-008) | Byte-identical to `10-spec/50-interfaces/message.schema.json` as revised (`ping` among the known stream event types, D-014; any later type except `error`, Q-streamevent-01), checked by C001-T-008 in the `metadata` job (`handoff.md` "Schema copies"); done before the scenario rows |
| modify | `crates/oxigent-protocol/src/message.rs` › `UserMessage` serialisation of `is_synthetic` (created by C001-T-006) | Done in a978dcb: `is_synthetic` is always written, also when `false`, for the user row of C001-TS-01111 |
| modify | `crates/oxigent-protocol/tests/round_trip.rs` › tests (created by C001-T-006) | The new row of C001-TS-01033 and every row of C001-TS-01110 |
| modify | `crates/oxigent-protocol/tests/schema_messages.rs` › tests (created by C001-T-008) | C001-TS-01111 as the C001-T-125 extension of C001-TC-004, in the file that already holds the schema harness (`60-test-plan.md` §4, not a new `null_fields.rs`): each row serialised with `Message::to_json`, checked for the top-level `null` field and the other field on the JSON value, validated against the message schema and read back equal; the stream-event row runs as written with `{"type":"ping"}`, with no substitute event |
| modify | `crates/oxigent-core/tests/partial_messages.rs` › tests (created by C001-T-024) | C001-TS-01112 and C001-TS-01113 as the C001-T-125 extension of C001-TC-022, with the data of `60-test-plan.md` §4 and the schema helper of C001-T-008 included by path |
| modify | `crates/oxigent-it/tests/retry_http.rs` › tests (created by C001-T-117) | C001-TS-01114 as the C001-T-125 extension of C001-TC-013, with the data of `60-test-plan.md` §4.2: partial messages on, request 1 an HTTP 200 stream of `message_start` and an `error` event of type "overloaded_error", request 2 a successful response; the Then checks only that no stream-event message holds an event of type "error" and that the result message has subtype "success", and asserts nothing on the stream events of request 1 before the failure (C001-REQ-0125, C001-TS-01047) |

## Preconditions

- C001-T-006 and C001-T-008 done (C001-T-007 through C001-T-008); C001-T-024 and C001-T-117 done (milestone entry: C001-M-02).
- 10-spec G2 approved again after Rounds 17 to 20, and G2 and G3 approved again after Rounds 25 and 26 (D-014, D-015).

## Step outline (no production code)

1. Copy `10-spec/50-interfaces/message.schema.json` over `schemas/v1/message.schema.json` as the first commit and run `python3 scripts/ci/check_schemas.py`; the `metadata` job passes from then on (`handoff.md` "Schema copies").
2. Add the tool-result row to C001-TS-01033: a user message whose `tool_result` block holds an item of an unknown type reads as `UserContentBlock::Unknown` holding the whole block.
3. Write C001-TS-01110 with one assistant-message fixture per `place`; compare the written JSON field by field (kept or absent) and the known fields with the fixture.
4. Write C001-TS-01111 in `schema_messages.rs` for the assistant, user, stream-event and system status rows; validate the written JSON against the C001-IF-003 message schema with the harness already in that file. The stream-event row uses `{"type":"ping"}` as written; remove any substitute event used while D-014 was open.
5. Write C001-TS-01112 and C001-TS-01113 in `partial_messages.rs`: script each example row through the mocked model client, compare the stream-event messages in order with the scripted events, validate the later event's message against the copied schema, and check that no stream-event message has type `ping`.
6. Write C001-TS-01114 in `retry_http.rs` on the `mock-api` set-up of C001-T-117, with partial messages on: script the failing stream for request 1 and the successful response for request 2, then check only that no stream-event message holds an event of type "error" and that the result subtype is "success".
7. Run the property tests of C001-TC-002 unchanged; they must still pass with the recorded rule.

## Verification

- `python3 scripts/ci/check_schemas.py`
- `cargo test -p oxigent-protocol --test round_trip`
- `cargo test -p oxigent-protocol --test schema_messages`
- `cargo test -p oxigent-core --test partial_messages`
- `cargo test -p oxigent-it --test retry_http`

## Done when

- [ ] `schemas/v1/message.schema.json` equals the 10-spec copy byte for byte, and the schema check of the `metadata` job passes
- [ ] C001-TS-01033, C001-TS-01110 and C001-TS-01111 pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] C001-TS-01112 and C001-TS-01113 pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] C001-TS-01114 passes on Linux, macOS and Windows (C001-DOD-001)
- [ ] The property tests of C001-TC-002, the existing schema checks of C001-TC-004 and the other scenarios of C001-TC-022 and C001-TC-013 still pass
- [ ] Progress reported
