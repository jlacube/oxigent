---
id: "C001-SPEC-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 10-spec
status: draft
reviewed_ids: [C001-IF-003, C001-TS-02096, C001-TS-01111, C001-AC-0118.1, C001-REQ-0118, C001-REQ-0123, C001-AC-0123.1, C001-TS-01044, C001-TS-01045, C001-IF-002, C001-IF-014, C001-REQ-0219, C001-AC-0219.1, C001-TS-02036, C001-TS-02037, C001-TS-02095, C001-IF-015, C001-US-0104, C001-US-0105, C001-US-0204, C001-DOD-001, C001-DOD-002, C001-DOD-006, C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-TS-01112, C001-TS-01113, C001-REQ-0117, C001-REQ-0125, C001-REQ-0126, C001-TS-01047, C001-TS-02040, C001-TS-02072]
---
# Critic report — CHG-001 10-spec

## Revision re-review — D-014 and D-015 (2026-12-02)

**Fix verification.** The same day's verification of the fixes for CR-56 to CR-58, and of the IDs
added since, is the sub-section "Fix verification of CR-56 to CR-58 (2026-12-02)" at the end of
this section. It resolves CR-56 to CR-58, adds the minors CR-59 and CR-60 and supersedes "G2
readiness (D-014 and D-015)".

**Scope.** This is a focused re-review of the 10-spec revision opened on 2026-12-02 for defects
D-014 and D-015 (Gate log: "D-014, D-015 (P-01 2026-12-02): D-014 add ping to the
StreamEventMessage event.type enum of message.schema.json (C001-IF-003), …"). It covers the two
changes and the IDs linked to them, nothing else. The set is in the frontmatter; the set of the
earlier 2026-12-02 review is reproduced at the end of this section. It comprises:
- the changes:
  - C001-IF-003: `ping` added to the `StreamEventMessage.event.type` enum
    (`10-spec/50-interfaces/message.schema.json:512`);
  - C001-TS-02096: now a module-level scenario on request assembly against a test model table,
    without the `@mock-http` tag
    (`10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:759-764`);
  - questions-log Round 25 (Q-pingevent-01, Q-ts02096level-01; `10-spec/questions-log.md:711-733`);
- the linked IDs read for consistency:
  - for D-014: C001-TS-01111 with C001-AC-0118.1 and C001-REQ-0118; C001-REQ-0123 with
    C001-AC-0123.1 (C001-TS-01044, 01045); C001-IF-014 §1, §5 and §7; C001-IF-002 §1 and the
    `StreamEventMessage` of §3; C001-US-0104 and 0105; C001-DOD-001; C001-COMP-001, 002 and 003;
  - for D-015: C001-REQ-0219 with C001-AC-0219.1, C001-TS-02036, 02037 and 02095 and its
    coverage row; C001-IF-015 (`thinking.disabled`, `effort`); C001-IF-014 §3; the glossary entry
    "Model table" and domain model §2.13; C001-US-0204; C001-DOD-002, C001-DOD-006 and the 70-dod
    preamble (the `@unit` convention).

Not in the set:
- 20-plan: C001-T-125 (the copy of the schema into `schemas/v1/`), C001-T-127 and
  `60-test-plan.md`, which the G3 re-approval covers;
- every earlier finding, which keeps its last recorded status.

P-01's decisions in Round 25 (Q-pingevent-01, Q-ts02096level-01) are taken as final; only their
consequences are reviewed.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 968 TS mapped, 133 tasks); "open items: 4". The revision adds and removes no ID, and the
  index counts (`10-spec/00-index.md:104-107`) still equal the trace.
- `git diff` of `10-spec/`.
- Read as supporting evidence for as-built statements only:
  `crates/oxigent-core/src/session/mod.rs` (stream-event forwarding),
  `crates/oxigent-model/src/http.rs` (`to_item`) and `crates/oxigent-model/src/request.rs`
  (`assemble`, `Assembled`, `UnsupportedParameter`).

**Limitations.**
- That the Messages API may add stream event types, and that clients should handle unknown ones,
  is taken from the streaming documentation as the critic knows it; it was not re-checked online
  (CR-57).
- The JSON Schema was read, not validated by a tool.
- `schemas/v1/message.schema.json` still ends the enum at `message_stop` (`:511`). Copying the
  revised schema is C001-T-125's step (Q-pingevent-01), so this is not a spec finding.

### Summary (this revision)
| blocker | major | minor |
|---|---|---|
| 0 | 0 | 3 |

- **Minor:**
  - CR-56: the schema now accepts `ping`, but its descriptions still say that version 1 lists the
    values the SDK produces and point to C001-REQ-0123 (architect).
  - CR-57: C001-IF-014 §5 emits "every received event except `ping`", while the `error` event
    becomes a failure and the closed enum rejects an event type that the API adds later
    (architect; P-01 for Q-streamevent-01, not blocking).
  - CR-58: C001-TS-02096 runs below the system boundary without the `@unit` tag, the note and the
    coverage note that the CR-29 fix set as the convention, and its test table is not tied to
    C001-IF-015 (test designer; spec writer for the DoD preamble).
- D-014 and D-015 are resolved by the text. They stay open in `change.md` until G2 and G3 are
  approved again (Round 25).

After the fix verification of the same day, CR-56 to CR-58 are resolved and two new minors are
open (CR-59, CR-60; "Fix verification of CR-56 to CR-58 — summary").

### Brief-specific checks
1. **D-014: a schema that accepts `ping` while the runtime never emits it.** Consistent in
   substance; it needs a note (CR-56).
   - What the runtime emits stays inside the enum: §5 emits every received event except `ping`
     (`10-spec/50-interfaces/messages-api-usage.md:136-137`), C001-REQ-0123 lists six types, and
     the enum holds those six and `ping` (`message.schema.json:505-513`).
   - A schema is the validity contract of the JSON form, not the list of what one producer emits.
     The form also carries messages that an application or a test builds and round-trips
     (C001-REQ-0118; C001-TS-01111 builds this one by hand), so a value that the runtime never
     produces harms no consumer.
   - C001-TS-01111 now passes as written: the stream-event message requires `type`, `uuid`,
     `session_id`, `event` and `parent_tool_use_id` (`message.schema.json:494`), allows only
     `null` for the last (`:517`) and no other field (`:519`); `{"type":"ping"}` meets the enum.
   - The same comparison shows two older gaps between §5 and the enum: the `error` event and the
     event types that the API adds later (CR-57).
2. **D-015: C001-TS-02096.**
   - Testable: the inputs and the three outputs are fixed, and request assembly takes the table as
     an input. As built, `assemble(table, parts)` returns the request and the left-out parameters,
     whose code is "model.unsupported_parameter" (`crates/oxigent-model/src/request.rs:102,
     136-141, 183`).
   - Consistent with C001-REQ-0219: disabled thinking counts as unsupported only when "the request
     carries the effort level `xhigh` or `max`", and the rationale says "An effort level that this
     requirement leaves out is not carried by the request, so it does not count against disabled
     thinking." (`10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:216-217`).
   - Consistent with C001-IF-015: `max` is not among the entry's effort levels, so the effort is
     left out, and `up_to_effort_high` then sends disabled thinking: "left out with that warning
     when the request carries the effort xhigh or max (the effort itself is sent), and sent
     otherwise" (`10-spec/50-interfaces/model-table.schema.json:45`). The parenthesis describes a
     supported effort level; it does not contradict the scenario.
   - Coverage row: still right. TS-02096 sits in the boundary column of C001-REQ-0219, next to
     TS-02037 and TS-02095, which run at the system boundary
     (`10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:1279`), so the row does
     not rest on the module-level scenario. The column note that CAP-06 gives such a scenario is
     missing: CR-58.
   - As P-01 decided, no end-to-end run checks this combination any more. The emission of a
     left-out parameter as a diagnostic stays shown at the boundary by TS-02036 and TS-02095.
3. **Round 25 against the text.**
   - Q-pingevent-01: `ping` is in the enum (`message.schema.json:512`); C001-TS-01111 is unchanged
     (no diff in CAP-01 acceptance). P-01's "probably T-125" is recorded as "C001-T-125" in the
     extracted instruction (`10-spec/questions-log.md:722`); the plan revision confirms it.
   - Q-ts02096level-01: no `@mock-http` tag and no `query()` (`acceptance.md:759-764`). The task
     and test-plan parts are 20-plan.
4. **DoD.** C001-DOD-002 still covers TS-02096, which runs as "an automated test in CI on Linux,
   macOS and Windows" (`10-spec/70-dod.md:50`). C001-DOD-001 covers C001-TS-01111.

### CR-56 — The message schema now accepts the stream event `ping`, while its descriptions still say that version 1 lists the values the SDK produces
- **Severity:** minor
- **Refs:** C001-IF-003, C001-IF-014, C001-REQ-0123, C001-TS-01111
- **Evidence:**
  - "Version 1 lists the values the SDK produces in CHG-001; Rust consumers also tolerate unknown types, subtypes, fields and values (C001-REQ-0117)." — `10-spec/50-interfaces/message.schema.json:5`
  - "Raw Messages API stream event, passed through unchanged (C001-REQ-0123)." — `10-spec/50-interfaces/message.schema.json:500`
  - `"message_stop",` and `"ping"` — `10-spec/50-interfaces/message.schema.json:511-512`
  - "with partial messages on, every received event except `ping` is emitted as a stream event in order (C001-REQ-0123)." — `10-spec/50-interfaces/messages-api-usage.md:136-137`
  - C001-REQ-0123 emits "each raw Messages API stream event of a model response (`message_start`, `content_block_start`, `content_block_delta` with text, input-JSON and thinking deltas, `content_block_stop`, `message_delta`, `message_stop`)" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:199`
  - "| stream-event  | parent_tool_use_id | the event {"type":"ping"}     | holds "event": {"type":"ping"}      |" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:464`
  - As built (supporting evidence): `if self.spec.partial_messages && event.event != "ping" {` — `crates/oxigent-core/src/session/mod.rs:752`
- **Why it matters:**
  - The widening itself is sound (check 1): the runtime still emits only values that the enum
    holds.
  - The schema's two descriptions now say otherwise. The top-level sentence says that version 1
    lists the values the SDK produces, and the event description cites C001-REQ-0123, which lists
    six types. The schema is the published contract of the CLI JSON-lines and json formats and of
    transcripts (`message.schema.json:5`), so a reader of the schema alone expects `ping` records
    that no run writes, and nothing leads to §5 or to D-014.
  - Minor: documentation only; no behaviour changes.
- **Suggested fix:**
  - Add to the `event` description: "`ping` is valid in the JSON form, so that a message built by
    an application or a test validates (C001-TS-01111), but the runtime never emits it
    (C001-IF-014 §5; Q-pingevent-01, D-014)."
  - End the top-level sentence with "… the values the SDK produces in CHG-001, and the stream event
    type `ping` (D-014)".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification of CR-56 to CR-58 — status")

### CR-57 — C001-IF-014 §5 emits "every received event except `ping`", while the `error` event becomes a failure and the closed enum rejects event types that the API adds later
- **Severity:** minor
- **Refs:** C001-IF-014, C001-IF-003, C001-REQ-0123, C001-REQ-0117, C001-AC-0123.1, C001-IF-002
- **Evidence:**
  - "- Events `message_start`, `content_block_start`, `content_block_delta` (`text_delta`, `input_json_delta`, `thinking_delta`, `signature_delta`), `content_block_stop`, `message_delta`, `message_stop`, `ping`, `error`." — `10-spec/50-interfaces/messages-api-usage.md:132-134`
  - "every received event except `ping` is emitted as a stream event in order (C001-REQ-0123)" — `10-spec/50-interfaces/messages-api-usage.md:136-137`
  - "| SSE `error` event before any assistant message of the response was emitted | yes, as its `error.type` (for example `overloaded_error` as 529) | |" — `10-spec/50-interfaces/messages-api-usage.md:164`
  - The `event.type` enum holds the six types of C001-REQ-0123 and `ping`, and no `error` — `10-spec/50-interfaces/message.schema.json:505-513`
  - For content blocks the same schema accepts later types: "A content block type the Messages API added after this schema version (ContentBlock::Unknown)." — `10-spec/50-interfaces/message.schema.json:274`
  - "A message the runtime produces itself carries no unknown field, so it validates against C001-IF-003." — `10-spec/50-interfaces/oxigent-protocol-api.md:48-49`
  - As built (supporting evidence): `to_item` turns an event named `error` into `ModelFailure::StreamError` and passes every other event on (`crates/oxigent-model/src/http.rs:381-398`); the session forwards every event except `ping` (`crates/oxigent-core/src/session/mod.rs:752-758`).
- **Why it matters:**
  - (a) Read literally, §5 emits the `error` event as a stream-event message, which the schema
    rejects. §7, the list of C001-REQ-0123 and the code make it a failure instead. A tester who
    works from §5 writes a scenario that a correct implementation fails.
  - (b) An event type that the API adds later (the streaming documentation announces such
    additions; not re-checked online) is forwarded by §5 and by the code, and the message then
    fails the closed enum: against the statement that a message the runtime produces validates
    against C001-IF-003, and unlike the schema's rule for content blocks. C001-REQ-0123 lists six
    types, so another reading drops the event. The two readings differ at the boundary: a
    stream-event message or none.
  - D-014 makes the enum look complete, which hides (b).
  - Minor: (a) is a wording fix that §7 settles for a careful reader; (b) shows only when the API
    adds an event type.
- **Suggested fix:**
  - In §5, write "every received event except `ping` and `error` (§7)".
  - For (b), put Q-streamevent-01 to P-01 (questions block of this review). With the recommended
    answer, make `event.type` a string whose description names the seven known types, as
    `StopReason` does (`message.schema.json:102-105`), and say in §5 and in the rationale of
    C001-REQ-0123 that other event types are forwarded unchanged. With the other answer, say in §5
    that they are dropped, and change the forwarding.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification of CR-56 to CR-58 — status")

### CR-58 — C001-TS-02096 now runs below the system boundary without the `@unit` tag, note and coverage note that the CR-29 fix set as the convention, and its test table is not tied to C001-IF-015
- **Severity:** minor
- **Refs:** C001-TS-02096, C001-AC-0219.1, C001-REQ-0219, C001-IF-015, C001-DOD-002, C001-TS-0682
- **Evidence:**
  - "Scenario: C001-TS-02096 — An effort level left out does not count against disabled thinking", "Given a test model table, not the release table, whose entry for the model in use has thinking.disabled "up_to_effort_high" and the effort levels ["low", "medium", "high"], the thinking mode disabled and the effort option "max"", "When the test assembles the request for that model against the test table" and "And request assembly reports one warning with the code "model.unsupported_parameter" naming the effort parameter and none naming the thinking parameter" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:759-764`. The scenario has no tag and no note.
  - "**Test conventions** (apply to every scenario unless the scenario says otherwise):" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:14`. The conventions define `@mock-http`, `@mock-model`, `@oracle` and `@unix` (`:16-34`), and nothing for a scenario below the system boundary.
  - "`@unit` = the scenario runs as a unit test of the internal function it names, because no end-to-end run reaches the behaviour (the note below the scenario says why)." — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:44-45`; "Below the system boundary (critic CR-29): an end-to-end run cannot reach this path" — `:1185`; "TS-0682 (`@unit`) appears in the C001-REQ-0634 row as a check below the system boundary; the boundary outcome of that requirement is TS-0683." — `:1422-1423`
  - "Scenarios tagged `@unit` (C001-CAP-06) count under their capability's item as unit tests." — `10-spec/70-dod.md:18-19`
  - "Release data compiled into oxigent-model (RK-10)" — `10-spec/50-interfaces/model-table.schema.json:5`; glossary "Model table": "Release data compiled into `oxigent-model`" — `10-spec/40-domain/glossary-delta.md:69`
  - "THEN THE SDK SHALL leave that parameter out of the request and emit a warning diagnostic that names it." — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:216`
- **Why it matters:**
  - Like C001-TS-0682, the scenario exercises a function of an implementation crate because no
    end-to-end run reaches the case (D-015). Unlike it, nothing marks it so. A reader cannot tell
    from the scenario that it never runs through `query()`, nor that "warning" means the entry that
    request assembly returns, not the diagnostic that C001-REQ-0219 emits.
  - "A test model table" is defined nowhere: C001-IF-015 and the glossary know only the release
    data. Whether the test table must be valid against C001-IF-015 (`version` 1, the three aliases,
    the required fields of each entry) is left to the test, so a test can use an entry that the
    release format could not hold.
  - The coverage row stays right (check 2), but unlike CAP-06 the coverage table does not say that
    one of the row's scenarios runs below the boundary.
  - Minor: the scenario is testable and its outcome is consistent with C001-REQ-0219 and
    C001-IF-015 (check 2); P-01 chose its level.
- **Suggested fix:**
  - Tag C001-TS-02096 `@unit` and name in its When the request assembly of C001-COMP-002; define
    the tag in the CAP-02 test conventions as CAP-06 does, and widen the DoD preamble's "`@unit`
    (C001-CAP-06)" to C001-CAP-02.
  - Add a note below the scenario: no release model has this entry and `query()` takes no other
    table (D-015, Q-ts02096level-01); the diagnostic emission of a left-out parameter is shown at
    the boundary by TS-02036 and TS-02095.
  - In the Given, write "a model table valid against C001-IF-015 that the test builds in place of
    the release table".
  - Add under the coverage table: "TS-02096 (`@unit`) appears in the C001-REQ-0219 row as a check
    below the system boundary."
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification of CR-56 to CR-58 — status")

### Rubric (D-014 and D-015 set)
The rows apply to the reviewed set only. No story, requirement, NFR or DoD item changed; their rows
apply to the linked IDs read for consistency. The plan and ideation-readiness rubrics do not apply
to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-57 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-57 |
| requirements | R7 Consistent | CR-57 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | n/a: no NFR in the set |
| NFRs | N2 Metric with unit | n/a: no NFR in the set |
| NFRs | N3 Threshold set | n/a: no NFR in the set |
| NFRs | N4 Feasible method and environment | n/a: no NFR in the set |
| NFRs | N5 Covered by a DoD item | n/a: no NFR in the set |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-58 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | pass |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle in the set |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-56, CR-57 |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S4:** TR-01 is at 100 %; C001-US-0104, 0105 and 0204 list C001-REQ-0118, 0123 and 0219
  (`CAP-01-query-api-and-agent-loop/stories.md:52, 62`; `CAP-02-model-client-and-auth/stories.md:52`).
- **R1, R4, R12:** C001-REQ-0118 (ubiquitous), 0123 (optional-feature) and 0219
  (unwanted-behaviour) are unchanged, with one SHALL each and the priorities of their stories.
- **R2:** C001-REQ-0219 stays observable at the boundary through TS-02036, TS-02037 and TS-02095;
  TS-02096 adds the module-level case.
- **R5, R8 to R10:** no statement changed; TS-02096 names its effort levels and its rule value.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; TS-02096 checks one rule; the `n/a` cells of the
  C001-REQ-0219 row keep their reasons.
- **A4:** the unsupported-parameter cases of C001-REQ-0219 are TS-02036 and TS-02095.
- **D1:** domain model §2.13 holds the disabled-thinking rule and the effort levels that TS-02096
  uses.
- **D4:** C001-COMP-001 provides C001-IF-003 (`10-spec/50-interfaces/README.md:14`);
  C001-COMP-002 realizes C001-REQ-0123 and C001-REQ-0219 (`10-spec/60-architecture/architecture.md:57`).
- **D5:** Round 25 records both decisions with P-01's words, and the Gate log row of 2026-12-02
  quotes them (`change.md:52`).
- **O1 to O3, X1:** check 4; the index counts equal `sdd trace 001`.

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-57 |
| Consistency | CR-56, CR-57, CR-58 |
| Ambiguity | CR-57 |
| Testability | CR-58 |

### G2 readiness (D-014 and D-015)
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-56 to CR-58. Superseded by "Fix verification of CR-56 to CR-58 — G2 readiness" below.

- Before the re-approval: CR-56 to CR-58 are small edits for the same pass. Q-streamevent-01
  (CR-57) is not blocking; part (a) of CR-57 can be fixed without it.
- At the re-approval, P-01 sees:
  - that the message schema accepts a stream event type that the runtime never emits (CR-56);
  - that C001-TS-02096 is checked below the system boundary, so no end-to-end run checks disabled
    thinking with an effort level that the model does not offer.
- Earlier findings keep their last recorded status; this review did not re-check them.

**Reviewed set of the implementer hand-off revision re-review and its fix verification
(2026-12-02).** The frontmatter now holds this revision's set, so the earlier set is reproduced
here. The sentences "The set is in the frontmatter" and "appended at the end of the frontmatter
list" in the section below refer to this list: [C001-REQ-0117, C001-REQ-0118, C001-REQ-0144,
C001-REQ-0209, C001-REQ-0219, C001-REQ-0232, C001-REQ-0506, C001-REQ-0627, C001-REQ-0635,
C001-REQ-0717, C001-REQ-0720, C001-REQ-0749, C001-REQ-0764, C001-REQ-0768, C001-REQ-0119,
C001-REQ-0134, C001-REQ-0138, C001-REQ-0205, C001-REQ-0227, C001-REQ-0230, C001-REQ-0617,
C001-REQ-0618, C001-REQ-0620, C001-REQ-0621, C001-REQ-0624, C001-REQ-0625, C001-REQ-0629,
C001-REQ-0712, C001-REQ-0715, C001-REQ-0719, C001-REQ-0725, C001-REQ-0738, C001-REQ-0757,
C001-REQ-0763, C001-REQ-0767, C001-REQ-0834, C001-REQ-1004, C001-AC-0117.1, C001-AC-0118.1,
C001-AC-0138.1, C001-AC-0144.1, C001-AC-0209.1, C001-AC-0219.1, C001-AC-0232.1, C001-AC-0506.1,
C001-AC-0617.1, C001-AC-0620.1, C001-AC-0625.1, C001-AC-0627.1, C001-AC-0629.1, C001-AC-0635.1,
C001-AC-0717.1, C001-AC-0720.1, C001-AC-0725.1, C001-AC-0749.1, C001-AC-0764.1, C001-AC-0767.1,
C001-AC-0768.1, C001-TS-01033, C001-TS-01074, C001-TS-01087, C001-TS-01109, C001-TS-01110,
C001-TS-01111, C001-TS-02020, C001-TS-02095, C001-TS-02096, C001-TS-02097, C001-TS-02098,
C001-TS-02099, C001-TS-0511, C001-TS-0512, C001-TS-0687, C001-TS-0688, C001-TS-0689,
C001-TS-0690, C001-TS-0691, C001-TS-0725, C001-TS-0729, C001-TS-0734, C001-TS-07503,
C001-TS-07504, C001-TS-07505, C001-TS-0788, C001-TS-01065, C001-TS-02036, C001-TS-0643,
C001-TS-0648, C001-TS-0686, C001-TS-0728, C001-TS-0789, C001-TS-0790, C001-US-0104,
C001-US-0109, C001-US-0202, C001-US-0204, C001-US-0207, C001-US-0501, C001-US-0601,
C001-US-0602, C001-US-0703, C001-US-0706, C001-US-0707, C001-NFR-003, C001-DOD-001,
C001-DOD-002, C001-DOD-005, C001-DOD-006, C001-DOD-007, C001-DOD-016, C001-DOD-035, C001-IF-001,
C001-IF-002, C001-IF-003, C001-IF-010, C001-IF-011, C001-IF-012, C001-IF-014, C001-IF-015,
C001-COMP-003, C001-COMP-013, C001-CON-12, C001-CON-13, C001-REQ-0772, C001-AC-0772.1,
C001-REQ-0729, C001-REQ-0732, C001-REQ-0736, C001-REQ-0741, C001-REQ-1224, C001-REQ-1235,
C001-AC-1224.1, C001-AC-1235.1, C001-TS-0642, C001-TS-0692, C001-TS-0693, C001-TS-07507,
C001-TS-0791, C001-TS-0793, C001-TS-1235, C001-TS-1282, C001-TS-1335, C001-US-1206,
C001-US-1208, C001-DOD-012, C001-COMP-005, C001-IF-004]

### Fix verification of CR-56 to CR-58 (2026-12-02)

**Scope.** This sub-section verifies the fixes for CR-56 to CR-58 and reviews the IDs changed or
added since the review above, with the IDs linked to them. The IDs added for this verification are
appended at the end of the frontmatter list, from C001-TS-01112 on; the earlier IDs of the list are
unchanged. The set comprises:
- P-01's answer to Q-streamevent-01, "Forward + open the enum (Recommended)" (questions-log Round
  26, `10-spec/questions-log.md:735-749`);
- C001-IF-003: the top-level description, the `event` description and the open `event.type`
  (`10-spec/50-interfaces/message.schema.json:5, 499-537`);
- C001-IF-014 §5 (`10-spec/50-interfaces/messages-api-usage.md:135-140`), read with §7;
- C001-REQ-0123 (statement and rationale), the heading of C001-AC-0123.1, the new C001-TS-01112
  and C001-TS-01113, the note under them and the C001-REQ-0123 coverage row;
- C001-TS-02096 with its note, the `@unit` convention of C001-CAP-02, the coverage note and the
  70-dod preamble;
- the linked IDs read for consistency: C001-REQ-0117, 0125 and 0126; C001-TS-01047; C001-TS-02040
  and 02072, which the C001-REQ-0123 coverage row now cites; C001-IF-002 §1 and §3; C001-DOD-001,
  002 and 006; C001-COMP-002; C001-US-0105; the index counts.

Not in the set:
- 20-plan: C001-T-125 and `60-test-plan.md` take the two new scenarios and the schema copy, and
  the G3 re-approval covers them;
- every finding other than CR-56 to CR-58, which keeps its last recorded status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 970 TS mapped, 133 tasks); "open items: 4".
- `git diff` of `10-spec/`.
- Read as supporting evidence for as-built statements only:
  `crates/oxigent-core/src/session/mod.rs` (forwarding, and the synthetic `message_stop` at a
  retry) and `crates/oxigent-model/src/http.rs` (`to_item`).

**Limitations.** The JSON Schema was read, not validated by a tool: the `anyOf` of `event.type` was
checked by hand against the examples of C001-TS-01111 and C001-TS-01112.

### Fix verification of CR-56 to CR-58 — status
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-56 | minor | resolved | Top-level description: "Version 1 lists the values the SDK produces in CHG-001, and the stream event type ping, which the runtime never emits (D-014)." (`10-spec/50-interfaces/message.schema.json:5`); `event` description: "ping is valid in the JSON form, so that a message built by an application or a test validates (C001-TS-01111), but the runtime never emits it (C001-IF-014 section 5; Q-pingevent-01, D-014)." (`:500`). Both are the suggested wording |
| CR-57 | minor | resolved | (a) "every received event except `ping` and `error` (§7) is emitted as a stream event in order (C001-REQ-0123)" (`10-spec/50-interfaces/messages-api-usage.md:136-137`); C001-REQ-0123 emits each event "other than `ping` and `error`" (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:199`). (b) Q-streamevent-01: "Forward + open the enum (Recommended)" (`10-spec/questions-log.md:748`); `event.type` accepts the seven known types, and "Any other string except error is a type the Messages API added after this schema version" (`message.schema.json:505-534`); §5: "An event of a type that the API adds after this release is among them: it is forwarded unchanged, and C001-IF-003 accepts its type" (`messages-api-usage.md:137-139`); the rationale of C001-REQ-0123: "The list in the statement names the event types known in CHG-001 and is no closed set" (`requirements.md:200`); C001-TS-01112 checks the forwarding and the schema (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:572-587`), C001-TS-01113 the dropped `ping` (`:589-597`). New: CR-59 |
| CR-58 | minor | resolved | `@unit` (`10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:761`), defined in the CAP-02 conventions "as in C001-CAP-06" (`:35-36`); Given "a model table valid against C001-IF-015 that the test builds in place of the release table" (`:763`); When "the test calls the request assembly function of C001-COMP-002" (`:765`); the note "Below the system boundary (critic CR-58)" says that the left-out parameter "is the entry that request assembly returns, not the warning diagnostic of C001-REQ-0219" (`:770-775`); the coverage note (`:1314-1315`); the DoD preamble: "Scenarios tagged `@unit` (C001-CAP-02, C001-CAP-06)" (`10-spec/70-dod.md:18`) |

### Fix verification of CR-56 to CR-58 — summary
Open in the reviewed set after this verification:

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 2 |

- CR-56 to CR-58 are resolved.
- New, both minor: CR-59 (test designer) and CR-60 (spec writer).
- Nothing for P-01 to decide.

### Fix verification of CR-56 to CR-58 — brief-specific checks
1. **Q-streamevent-01 against the text.** Consistent.
   - The answer is applied where the option said: the schema accepts a later type
     (`message.schema.json:518-533`), §5 forwards it (`messages-api-usage.md:137-139`), and the
     rationale of C001-REQ-0123 makes its list open (`requirements.md:200`). The code already
     forwards it (`crates/oxigent-core/src/session/mod.rs:752`).
   - The cost that P-01 accepted, "the schema no longer catches a misspelt event type"
     (`questions-log.md:743`), shows in the `type` description, which calls any other string
     except `error` a later type (`message.schema.json:505`).
   - The two branches of the `anyOf` are disjoint: the second excludes the seven known types and
     `error` (`:521-531`). `{"type":"ping"}` of C001-TS-01111 meets the first; `future_event` and
     `block_annotation` of C001-TS-01112 meet the second. The `event` object still requires `type`
     and allows other fields (`:501-503`), so the examples' `data`, `index` and `label` validate.
2. **The schema still rejects `error` as a stream event type.** This is consistent with
   Q-streamevent-01 and C001-IF-014 §7, so it is not a finding.
   - Q-streamevent-01 asked only about a type that is "not one of C001-REQ-0123's six types, nor
     ping or error" (`questions-log.md:739`). Its answer opens the enum for those types and leaves
     `error` as it was.
   - §7 makes an `error` event a failure, retried "before any assistant message of the response
     was emitted" and not after (`messages-api-usage.md:166-167`); §5 and C001-REQ-0123 exclude it
     from the stream events. As built, the model client turns it into `ModelFailure::StreamError`
     before the session sees it (`crates/oxigent-model/src/http.rs:383-395`). No message that the
     runtime produces carries it, so "error never appears" (`message.schema.json:505`) holds, and
     the schema keeps a check that an open string would lose.
   - Unlike `ping`, which D-014 made valid for messages that an application or a test builds, an
     application-built event of type `error` fails the schema. The Rust type holds any JSON
     (`pub event: serde_json::Value`, `10-spec/50-interfaces/oxigent-protocol-api.md:250`),
     including an event without `type`, which the schema also rejects (`message.schema.json:502`).
     The schema promises validity for what the runtime produces ("A message the runtime produces
     itself carries no unknown field, so it validates against C001-IF-003.",
     `oxigent-protocol-api.md:48-49`), so this difference breaks no stated promise.
   - No scenario checks the exclusion itself with partial messages on: CR-59.
3. **C001-REQ-0123 as changed.** It keeps one SHALL and the optional-feature pattern, and it is
   Should, like C001-US-0105. The statement says "each … other than `ping` and `error`" and lists
   the six known types in parentheses. The rationale settles that the list is not closed, and
   C001-TS-01112 pins that reading. The AC heading follows the statement (`acceptance.md:548`).
4. **C001-TS-01112 and C001-TS-01113.**
   - C001-TS-01112: the seven scripted events come out as seven stream-event messages in order
     (`acceptance.md:575-577`). The later event keeps every field (`:578`), validates against
     C001-IF-003 (`:579`) and leaves the turn successful (`:580`). The examples cover a nested
     payload, a bare type, and an `index` before its block's `content_block_start`.
   - C001-TS-01113: two `ping` events among six others give exactly six stream-event messages
     (`:592-595`).
   - Both run at the mock model client seam, like every CAP-01 scenario, and the session's filter
     sits at that seam (`session/mod.rs:752`). Nothing exercises the path of a later type through
     the HTTP client's server-sent-event parsing. As built, `to_item` passes on every event other
     than `error` (`http.rs:381-398`). Not a finding for this set.
5. **CR-58 and the DoD.** C001-DOD-002 keeps "test-report" evidence for CAP-02 (`70-dod.md:50`).
   The preamble counts TS-02096 as a unit test under it, as C001-DOD-006 does for CAP-06 in its
   own row (`:54`). C001-DOD-001 covers C001-TS-01112 and 01113 through C001-REQ-0101...0154
   (`:49`).

### CR-59 — The `error` exclusion of C001-REQ-0123 is checked by no scenario with partial messages on; its error cell cites two scenarios that run with partial messages off
- **Severity:** minor
- **Refs:** C001-REQ-0123, C001-AC-0123.1, C001-TS-02040, C001-TS-02072, C001-TS-01113, C001-REQ-0126
- **Evidence:**
  - "WHERE partial messages are enabled, THE SDK SHALL emit a stream-event message carrying each raw Messages API stream event of a model response other than `ping` and `error`" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:199`
  - "| C001-REQ-0123 | TS-01044 | TS-01045, TS-01112 | TS-01045, TS-01112, TS-01113 | C001-TS-02040, C001-TS-02072 (an error event ends the response as a failure, C001-IF-014 §7; cut streams are C001-REQ-0125) |" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1343`
  - "An `error` event of the response stream is not emitted as a stream event: it ends the response as a failure (C001-IF-014 §7), which C001-TS-02040 (retried) and C001-TS-02072 (failure after the last retry) cover." — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:599-601`
  - "Given the mock server answers request 1 with <failure> and request 2 with a successful response" with the example "HTTP 200 whose event stream holds message_start and then an error event of type "overloaded_error"" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:818, 830`; "Given a maximum of 0 retries, no fallback model and the mock server answers request 1 with <failure>" — `:961`. No scenario of the CAP-02 acceptance file enables partial messages.
  - "WHERE partial messages are disabled, which is the default, THE SDK SHALL NOT emit stream-event messages." — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:223`
  - For `ping` the exclusion has its scenario: "And no stream-event message holds an event of type "ping"" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:595`
  - As built (supporting evidence): only the HTTP model client turns an `error` event into a failure (`crates/oxigent-model/src/http.rs:383-395`); the session drops only `ping` (`crates/oxigent-core/src/session/mod.rs:752`).
- **Why it matters:**
  - With partial messages off, no stream-event message is emitted at all (C001-REQ-0126). So
    TS-02040 and TS-02072 pass whether or not an implementation emits the `error` event as a
    stream-event message before it fails the response. They show the failure of §7, not the
    exclusion that the statement now makes, so the error cell claims coverage that it does not
    have.
  - The exclusion happens in the HTTP model client, below the mock model client seam of every
    CAP-01 scenario. A scenario modelled on C001-TS-01113 at that seam would script an `error`
    event that the as-built session forwards. The check needs the mock HTTP server, which the
    CAP-01 test conventions do not define (`acceptance.md:14-30`).
  - Minor: the note states the rule, and the as-built client converts the event before the
    session sees it.
- **Suggested fix:**
  - Add a scenario to C001-AC-0123.1 tagged `@mock-http`. Define the tag in the CAP-01
    conventions by reference to CAP-02's, as CAP-02 refers to CAP-01 for `@mock-model`. The
    scenario: partial messages enabled; request 1 answered with HTTP 200 whose event stream holds
    `message_start` and then an `error` event of type "overloaded_error"; request 2 answered with
    a successful response. Then no stream-event message holds an event of type "error", and the
    result message has subtype "success".
  - Limit the Then to those two outcomes, because the stream events of request 1 before the
    failure also depend on C001-REQ-0125. As built, the session closes the open response with a
    synthetic `message_stop` before the retry message (`session/mod.rs:761-764`).
  - Cite the new scenario in the error cell; TS-02040 and TS-02072 can stay in the note.
- **Status:** open

### CR-60 — The index counts miss the two new scenarios
- **Severity:** minor
- **Refs:** C001-TS-01112, C001-TS-01113, C001-AC-0123.1, C001-CAP-01
- **Evidence:**
  - "C001-REQ-0101 to C001-REQ-0154 (54) | 54 | 111 |" — `10-spec/00-index.md:58`
  - "| TS | 968 |" — `10-spec/00-index.md:107`
  - "All counts date from the critic fixes of spec step 7 of the 2026-12-02 revision (Q-revscope-01)." — `10-spec/00-index.md:93`
  - `sdd trace 001`: "TR-08 Every TS mapped to ≥ 1 TC: 970 / 970 (100%)". The CAP-01 acceptance file holds 113 `Scenario:` and `Scenario Outline:` headings; the counts of the other capabilities equal the index.
- **Why it matters:**
  - The index again disagrees with the trace, by the two scenarios of this fix pass. CR-51 closed
    this gap for the last revision, and the checks of the review above found it closed.
  - The note dates the counts from "the critic fixes of spec step 7 of the 2026-12-02 revision".
    This revision's critic fixes have the same date, so the note no longer tells which text the
    counts describe.
  - Minor: the note sends a reader to `sdd trace 001` for live counts.
- **Suggested fix:** Set the CAP-01 TS cell to 113 and the TS count to 970, and date the note from
  the D-014 / D-015 revision (Q-streamevent-01).
- **Status:** open

### Fix verification of CR-56 to CR-58 — rubric
The rows apply to the IDs of this verification only. The plan and ideation-readiness rubrics do
not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed |
| stories | S2 Value / outcome stated | n/a: no story changed |
| stories | S3 INVEST | n/a: no story changed |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed |
| stories | S6 Traces to the ideation | n/a: no story changed |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | pass |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | pass |
| requirements | R7 Consistent | pass |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | n/a: C001-REQ-0123 holds no measurable value |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | n/a: no NFR in the set |
| NFRs | N2 Metric with unit | n/a: no NFR in the set |
| NFRs | N3 Threshold set | n/a: no NFR in the set |
| NFRs | N4 Feasible method and environment | n/a: no NFR in the set |
| NFRs | N5 Covered by a DoD item | n/a: no NFR in the set |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | pass |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-59 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no entity in the set |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle in the set |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-60 |

Notes on the rows marked pass:
- **S4:** C001-US-0105 still lists C001-REQ-0123 (`CAP-01-query-api-and-agent-loop/stories.md:62`);
  TR-01 is at 100 %.
- **R1, R3, R4, R12:** check 3.
- **R2:** C001-TS-01112 and C001-TS-01113 decide the later-type and `ping` parts at the boundary.
  The `error` part is testable too; its missing scenario is CR-59.
- **R5:** the statement names event types of the Messages API, the interface that the SDK
  consumes, not a design.
- **R6, R7:** the rationale states the `error` case with C001-IF-014 §7; §5, the schema, the
  statement and Q-streamevent-01 agree (checks 1 and 2).
- **R8:** as built, the session already forwards a later type and drops `ping`
  (`session/mod.rs:752`).
- **R9:** the change cites Q-streamevent-01 and C001-REQ-0117.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %, and each new scenario checks one rule. The abuse
  cell "n/a: events pass through unchanged" still holds for a later type, which the SDK forwards
  without interpreting it.
- **A2:** the new scenarios give event sequences, payloads and counts; TS-02096 gives its table,
  inputs and outputs.
- **D3:** C001-IF-003 says what `event.type` accepts and why `error` never appears; C001-IF-014 §5
  names both exclusions.
- **D4:** C001-COMP-002 owns request assembly (`10-spec/60-architecture/architecture.md:60`), which
  TS-02096 now names.
- **D5:** Round 26 records Q-streamevent-01 with three options, two rejected candidates and the
  answer (`questions-log.md:739-749`).
- **O1 to O3:** check 5; TR-05 is at 100 %.

Spec dimensions of the findings of this verification:

| Dimension | Findings |
|---|---|
| Testability | CR-59 |
| Traceability | CR-60 |

### Fix verification of CR-56 to CR-58 — why no further findings
With two findings, each rubric section applied gets a paragraph.

- **Stories.** No story text changed (`git diff`). C001-US-0105 still lists C001-REQ-0123, and
  nothing else in the set touches a story.
- **Requirements.** Only C001-REQ-0123 changed. Its exclusions match C001-IF-014 §5 and §7 and the
  schema. Its rationale and C001-TS-01112 leave one reading: every event except `ping` and
  `error`. C001-REQ-0117, 0125 and 0126 were read against it, and none contradicts the change:
  - 0117 is the same forward-compatibility rule for messages, and the rationale cites it;
  - 0125 still closes a cut stream;
  - 0126 keeps stream events off by default.
- **Acceptance.** The new scenarios are concrete and observable through the message stream and the
  schema. TS-02096 now states its level, its table and its outcome (CR-58). The `n/a` cells of the
  C001-REQ-0123 row keep credible reasons. The one gap is the `error` exclusion (CR-59).
- **Domain, interfaces, architecture.** The schema change is consistent in itself (check 1), with
  C001-IF-014 §5 and §7 (check 2), and with C001-IF-002 §3, whose `event` holds any JSON. No
  entity, lifecycle or component changed.
- **DoD and index.** The DoD preamble now names both `@unit` capabilities, and TR-05 is at 100 %.
  The one gap is the index counts (CR-60).

### Fix verification of CR-56 to CR-58 — G2 readiness
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-56 to CR-60. This supersedes "G2 readiness (D-014 and D-015)" above.

- Before the re-approval: CR-59 (test designer) and CR-60 (spec writer) are small edits for the
  same pass. Neither needs P-01.
- At the re-approval, P-01 sees:
  - the open `event.type` of C001-IF-003 (Q-streamevent-01): it accepts any type except `error`,
    so the schema no longer catches a misspelt event type;
  - `ping` valid in the schema but never emitted (D-014; CR-56);
  - C001-TS-02096 checked below the system boundary (D-015; CR-58).
- D-014 and D-015 stay open in `change.md` until G2 and G3 are approved again (Round 25).
- Earlier findings other than CR-56 to CR-58 keep their last recorded status; this verification
  did not re-check them.

## Revision re-review — implementer hand-off revision (2026-12-02)

**Fix verification.** The same day's verification of the fixes for CR-43 to CR-51, and of the IDs
added since, is the sub-section "Fix verification (2026-12-02)" after "G2 readiness after the
revision" below. It resolves CR-43 to CR-51, adds the minors CR-52 to CR-55 and supersedes that
readiness statement.

**Scope.** This is a focused re-review of the 10-spec revision opened on 2026-12-02 (Gate log:
"Fix open defects D-002, D-003, D-005 to D-011; ratify the decisions taken in code (hand-off §3);
settle the spec questions of hand-off §4; apply the plan edits of §5"). It covers the IDs that the
revision changed or added and the IDs linked to them, nothing else. The set is in the frontmatter.
It comprises:
- the changed requirements C001-REQ-0117, 0118, 0144, 0209, 0219, 0232, 0506, 0627, 0635, 0717,
  0720, 0749, 0764 (rationale only) and 0768, with their AC;
- the changed scenarios C001-TS-01033, 01074, 01087, 02020, 0511, 0512, 0725, 0729, 0734 and
  0788, and the new scenarios C001-TS-01109 to 01111, 02095 to 02099, 0687 to 0691 and 07503 to
  07505;
- interfaces:
  - C001-IF-001 §13 (`Error::Protocol`, the two `From` conversions, the scope note);
  - C001-IF-002 §1 ("`None` and `null`", "Unknown fields", "Errors"), §4 (`StatusMessage`) and §7;
  - C001-IF-010 §5 (update locks);
  - C001-IF-011 §2 and §9;
  - C001-IF-012 §1, §9, §10 and §11;
  - C001-IF-014 §3 (thinking) and §6;
  - C001-IF-015;
  - errors.md ERR-CFG-011, ERR-INP-002, ERR-TOOL-020, ERR-TOOL-022, ERR-TOOL-025 and ERR-DIAG-009;
- architecture C001-COMP-003 and C001-COMP-013, the §4 data table, §6.2 and the dependency
  diagram; domain model §2.13; the glossary entries "Lexical form", "Resolved form", "Price tier",
  "Prompt tokens" and "Model table";
- the linked IDs read for consistency: C001-REQ-0119, 0134, 0138, 0205, 0227, 0230, 0617, 0618,
  0620, 0621, 0624, 0625, 0629, 0712, 0715, 0719, 0725, 0738, 0757, 0763, 0767, 0834 and 1004;
  C001-TS-01065, 02036, 0643, 0648, 0686, 0728, 0789 and 0790; the stories, DoD items, NFR,
  constraints and components of the frontmatter.

Not in the set:
- 20-plan: the plan edits of hand-off §5, the "mode change" text of C001-T-007, and the test-plan
  mapping that ran in parallel;
- the earlier findings CR-9, CR-19, CR-20 and CR-22, whose IDs the revision does not touch.

P-01's decisions taken as final:
- questions-log Rounds 17 to 20: Q-revscope-01, Q-errscope-01, Q-budgetrow-01, Q-callbackrows-01
  as amended by Q-callbackrows-02, Q-keyhelpertext-01, Q-envexit-01, Q-modeltable-01,
  Q-suggestforms-01, Q-ratifycode-01, Q-serdeasbuilt-01, Q-modechangemsg-01, Q-ruleparens-01 and
  Q-diagserde-01;
- the decision on D-011 as the message of commit `f254486` quotes it (its record is CR-48).

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`:
  - at the start, 16 errors, all TR-08 for the 16 new scenarios. Expected, because the test plan
    was mapped in parallel; not reported as findings;
  - at the end, 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 456 REQ, 456 AC with scenarios, 16
  NFR, 964 TS mapped, 132 tasks); "open items: 4", none of them in 10-spec.
- `git diff HEAD` of the 10-spec files; `git show --stat f254486`.

**Limitations.**
- Not run; taken from documentation or source as the critic knows them:
  - the error blocks of the web search tool in CR-43: in a response with HTTP 200, a failed search
    is a `web_search_tool_result` block whose content holds an `error_code` (`max_uses_exceeded`,
    `too_many_requests`, `invalid_input`, `query_too_long` or `unavailable`). Not re-checked
    online in this review;
  - the wake-up behaviour of `flock` on Linux and macOS in CR-48.
- Code was read only as supporting evidence for "as built" statements:
  `crates/oxigent-tools/src/web_search.rs`, `crates/oxigent-tools/src/web_fetch/fetch.rs` and
  `crates/oxigent-core/src/permission/path.rs`.
- The JSON Schema was read, not validated by a tool; the signature sheets were read, not compiled.
- Not re-read: the unchanged requirements of the touched capabilities, the state machines, the
  research notes and 20-plan.

### Summary (this revision)
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 7 |

- **Major:**
  - CR-43: a WebSearch response that holds result blocks and one error block (for example
    `max_uses_exceeded` after the 8 searches of C001-REQ-0621) fails the whole call as
    `server_tool_unavailable` and drops the results, against C001-REQ-0620 and C001-REQ-0625.
    Owner: P-01 (Q-websearcherr-01), then the architect, the spec writer and the test designer.
  - CR-44: C001-REQ-0144 requires a `From` conversion from each public error type of
    `oxigent-protocol`; C001-IF-001 §13 gives `IdParseError` none. Owner: spec writer.
- **Minor:**
  - CR-45: the cache and web-search prices under a price tier (spec writer).
  - CR-46: the suggestion for a call that an ask rule sends to the callback (spec writer).
  - CR-47: the text and the anchor of the resolved form, on Windows and under a linked working
    directory (architect).
  - CR-48: the D-011 fairness claim and the record of P-01's decision (architect, conductor).
  - CR-49: bare deny rules added after the session starts (spec writer).
  - CR-50: two texts ratified as built that no scenario checks (test designer).
  - CR-51: the index counts and one decision citation (spec writer, test designer).

After the fix verification of the same day, all nine are resolved and four new minors are open
(CR-52 to CR-55; "Fix verification — summary").

### Earlier findings re-checked
| Finding | Status after this revision | Evidence |
|---|---|---|
| CR-42 | partly resolved | Settled: the statement of C001-REQ-0635 now holds "not already refused for its HTTP status (C001-REQ-0617) or its `Content-Type` header (C001-REQ-0618)" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:210`); the media-type text wins for a response refused for both (`10-spec/50-interfaces/builtin-tools.md:476-480`; `10-spec/50-interfaces/errors.md:78`), shown by C001-TS-0687 (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:849`). Open: (a) the statement does not exclude a redirect that C001-REQ-0614 follows or C001-REQ-0615 reports, which IF-012 §10 decides first ("1. a redirect status (C001-REQ-0614, C001-REQ-0615;", `builtin-tools.md:474`); (b) the absent `Accept-Encoding` header and "before its body is read" are still stated only in the rationale and the interface, while C001-AC-0635.1 (`acceptance.md:827`) and C001-TS-0686 (`:875`) test them. Owner: spec writer |
| CR-36 | partly resolved, unchanged | The row "unsets the report variable" of C001-TS-0557 (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:470`) still checks neither standard error nor a command that leaves `set -e` or `set -u` in force. Owner: test designer |
| CR-37 | open, unchanged | The statement of C001-REQ-0525 is unchanged (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:282`) |
| CR-38 | open, unchanged | C001-REQ-0531 still holds both outcomes under one SHALL (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:153`) |
| CR-39 | open, unchanged | In CAP-05 acceptance the revision changed only C001-TS-0511 and C001-TS-0512 (`git diff HEAD`) |
| CR-40 | open, unchanged | The revision does not touch CAP-12 |
| CR-41 | open, unchanged | "(C001-REQ-0834 as amended" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:349`; the list of endings of C001-REQ-0528 is unchanged (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:161`) |
| CR-9, CR-19, CR-20, CR-22 | not re-reviewed | outside the revision set |

### Brief-specific checks
1. **Decisions of Rounds 17 to 20.**

   | Decision | Applied in | Result |
   |---|---|---|
   | Q-revscope-01 | the scope of this revision | consistent |
   | Q-errscope-01 (D-003) | C001-REQ-0144; C001-IF-001 §13; C001-IF-002 §1 "Errors"; ERR-INP-002, ERR-CFG-011; C001-TS-01087, C001-TS-01109 | consistent, except `IdParseError` (CR-44) |
   | Q-budgetrow-01 (D-005) | the spent-budget row of C001-TS-01074 is gone (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:927-930`) | consistent. The budget cause of C001-REQ-0138 now has no scenario of its own: C001-TS-01065 checks the refused turn, not the closed call. P-01 accepted that with the answer |
   | Q-callbackrows-01, Q-callbackrows-02 (D-006, D-007) | rows 2 and 4 of C001-TS-0788 and the note under it | consistent (check 4); the note cites only the first answer (CR-51) |
   | Q-keyhelpertext-01 (D-009) | C001-REQ-0209, ERR-DIAG-009, C001-TS-02020 | consistent: the three rows check the code, the source text and the absence of both canary parts |
   | Q-envexit-01 (D-010) | C001-REQ-0506, C001-IF-012 §9, C001-TS-0511, C001-TS-0512 | consistent (check 5) |
   | Q-modeltable-01 (D-002) | C001-IF-015; C001-REQ-0219, C001-REQ-0232; C001-IF-014 §3; domain model §2.13; glossary; C001-TS-02095 to 02099 | consistent; the tier wording of the statement is CR-45 |
   | Q-suggestforms-01 (D-008) | C001-REQ-0749, C001-REQ-0768, C001-IF-011 §9, glossary, C001-TS-07504, C001-TS-07505 | consistent; CR-46 and CR-47 |
   | Q-ratifycode-01 | seven items (check 6) | CR-43, CR-49, CR-50 |
   | Q-serdeasbuilt-01 | C001-REQ-0117, C001-REQ-0118, C001-IF-002 §1, C001-TS-01033, C001-TS-01110, C001-TS-01111 | consistent: the fields written as `null` are those that the message schema requires (`10-spec/50-interfaces/message.schema.json:314, 343, 406, 494`) |
   | Q-modechangemsg-01 | C001-IF-002 §4 `StatusMessage` | consistent with C001-REQ-0712 and C001-REQ-1004: a status message without `permission_mode` and with `status: None` ends compacting |
   | Q-ruleparens-01 | C001-IF-011 §2 grammar and "Parentheses"; C001-TS-0734 rows; C001-TS-07503 | consistent: `Bash(echo ( )`, `Bash(echo ))` and `Read(//a)(//b)` fail the grammar, `Bash(echo (x))` parses |
   | Q-diagserde-01 | C001-IF-002 §7 "Text and serde form"; architecture §6.2 | consistent; it overrides the "serde form" wording of the Q-serdeasbuilt-01 option. The 15 `DiagnosticCode` variants match ERR-DIAG-001 to ERR-DIAG-015 |

2. **Defects.** Each is resolved by the text. All stay `open` in `change.md` until
   `sdd defect close`, which is the conductor's step.

   | Defect | Resolution in the text | Result |
   |---|---|---|
   | D-002 | `reviewed`, `thinking.disabled`, `price_tiers` and `PriceTier` (`10-spec/50-interfaces/model-table.schema.json:10-15, 44-47, 74-92`); C001-REQ-0219, C001-REQ-0232; C001-TS-02095 to 02099 | resolved; CR-45 |
   | D-003 | the scope of C001-REQ-0144 and C001-TS-01087; the conversions of C001-IF-001 §13 | resolved; CR-44 |
   | D-005 | row dropped | resolved |
   | D-006, D-007 | rows 2 and 4 of C001-TS-0788 rewritten | resolved (check 4) |
   | D-008 | one rule per path form | resolved; CR-46, CR-47 |
   | D-009 | "`key helper <credential source> took longer than 10 s`" (`10-spec/50-interfaces/errors.md:127`) | resolved |
   | D-010 | `env` stripped for the exit-code rule only (`10-spec/50-interfaces/builtin-tools.md:342-349`) | resolved |
   | D-011 | blocking wait in the lock queue for up to 5 s (`10-spec/50-interfaces/storage-layout.md:91-100`) | resolved in the text; CR-48 |

3. **"Prompt tokens" is defined identically** in the rationale of C001-REQ-0232
   (`10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:331`), the glossary
   (`10-spec/40-domain/glossary-delta.md:84`), C001-IF-015 ("`input_tokens +
   cache_read_input_tokens + cache_creation_input_tokens`", `model-table.schema.json:75`) and
   C001-TS-02097.
   - In each row of C001-TS-02097 (`acceptance.md:1160-1164`) the prompt value equals input plus
     cache read plus cache creation. The output of 2000 never counts: row 5 would exceed 100 000
     with it.
   - The threshold is exclusive everywhere: "exceed" (glossary `:77`, schema `:75`), "more prompt
     tokens than this" (schema `:87`), and 100 000 prices at base (`acceptance.md:1161`).
   - C001-TS-02098 prices each request of a turn at its own tier, as the statement says.
   - Which prices a tier replaces is CR-45.
4. **C001-TS-0788 against the step order of C001-REQ-0715**
   (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`). Every row reaches the
   callback once and is then denied on the changed input (C001-REQ-0767):
   - Row 1: the deny rule `Bash(rm *)` does not match "make test"; no ask rule; mode `default`
     approves nothing; no allow rule; `make` is not in the read-only set → step 6. The changed
     command "rm -rf build" matches the deny rule.
   - Row 2: `Edit(//work/proj/secrets/**)` does not match `/work/proj/a.txt`; a Write has no
     built-in approval → step 6. The changed path lies under `secrets/`, and Edit rules govern
     Write calls (C001-IF-011 §3).
   - Row 3: the Write lies inside the working directories, so the block-outside setting does not
     deny it at step 1 → step 6. `/etc/cron.d/job` lies outside.
   - Row 4: inside, so step 1 passes; the ask rule matches at step 2. `~/.ssh/id_ed25519` lies
     outside and is denied by the setting at step 1. Ask rules are not evaluated again
     (C001-TS-0789), which does not matter here.
5. **C001-REQ-0506 `env` stripping against C001-IF-011 §4.3.** Consistent.
   - C001-IF-011 §4.3 is unchanged: "Not stripped: `npx`, `docker exec`, `direnv exec`, `env`,
     `sudo`, `xargs` with options." (`10-spec/50-interfaces/permission-rules.md:106`).
   - C001-IF-012 §9 strips a leading `env` without options for the exit-code rule only
     (`builtin-tools.md:342-349`). The statement and rationale of C001-REQ-0506
     (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:67-68`) say the same.
   - C001-TS-0511 keeps `env -u FOO diff …` an error (`acceptance.md:150`); C001-TS-0512 accepts
     the two `env` rows (`:179-180`).
   - Edge, not a finding: `env FOO=1 timeout 5 grep …` is decided on `timeout`, because §9 takes
     "the first word after them" and runs no second wrapper pass. The interface defines it.
6. **The seven decisions of Q-ratifycode-01.**
   - The pinned tool version `web_search_20250305`: C001-IF-014 §6, C001-IF-012 §11,
     C001-COMP-013. No scenario checks it (CR-50).
   - The media-type text for a response refused for both media type and coding: C001-REQ-0635,
     C001-IF-012 §10, ERR-TOOL-022, C001-TS-0687. Settles that part of CR-42.
   - The failure kinds of secondary requests: C001-IF-012 §10 and §11, ERR-TOOL-020,
     ERR-TOOL-025, C001-TS-0688 to 0690. The error-block rule is CR-43.
   - The WebFetch proxy failure text: ERR-TOOL-020. No scenario checks it (CR-50).
   - The star check before the grammar: C001-REQ-0720, C001-IF-011 §2, C001-TS-0729,
     C001-TS-0734. Consistent with C001-REQ-0719 and C001-REQ-0725.
   - The session's secondary-request ledger: C001-REQ-0627, C001-COMP-003, C001-COMP-013, the §4
     data table, C001-IF-012 §10 and §11, C001-TS-0691. C001-TS-0691 matches C001-REQ-0230 (usage
     per turn: 2300 input and 240 output tokens).
   - The bare-deny filter after registration: C001-REQ-0717, C001-IF-012 §1, C001-TS-0725. Later
     deny rules are CR-49.

### CR-43 — A WebSearch response that holds results and one error block fails the whole call and drops the results
- **Severity:** major
- **Refs:** C001-REQ-0620, C001-REQ-0625, C001-REQ-0621, C001-AC-0625.1, C001-TS-0690, C001-IF-012
- **Evidence:**
  - "WHEN the permission engine allows a WebSearch call, THE WebSearch tool SHALL return the title and URL of each result of a secondary Messages API request that carries the call's `query` and the server-side web search tool." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:271`
  - "THE WebSearch tool SHALL limit the server-side web search tool of its request to at most 8 searches." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:279`
  - "IF the Messages API rejects the server-side web search tool for the account or the model, THEN THE WebSearch tool SHALL return an error result that states the cause the API reported." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:312`
  - "the request answered HTTP 400, the text holding the API's message; or a `web_search_tool_result` block holding an error, the text holding its `error_code`;" — `10-spec/50-interfaces/builtin-tools.md:539-540`
  - The remediation of ERR-TOOL-025: "Use a model and account with web search" — `10-spec/50-interfaces/errors.md:81`
  - "| an error in the result block  | status 200 and a web_search_tool_result block holding an error with the error_code "unavailable"    | unavailable                             |" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1290`. This is the only error-block row.
  - As built (supporting evidence): `crates/oxigent-tools/src/web_search.rs:220-225` returns "Web search is unavailable: {code}" at the first error block, and the results collected so far are dropped.
- **Why it matters:**
  - The API reports a failed search inside a response with HTTP 200, as a `web_search_tool_result`
    block with an `error_code`: `max_uses_exceeded`, `too_many_requests`, `invalid_input`,
    `query_too_long` or `unavailable`. These are errors of one search, not a rejection of the tool
    for the account or the model.
  - `max_uses_exceeded` is reachable by design. C001-REQ-0621 caps the request at 8 searches, so a
    model that tries a ninth gets that block after up to 8 result blocks.
  - The ratified rule then:
    - returns an error result and drops every result already received, against C001-REQ-0620;
    - tells the model "Web search is unavailable", with a remediation about the account and the
      model. The condition of C001-REQ-0625 does not cover the case.
  - No scenario has a response with results and an error block, so nothing shows the outcome.
  - P-01 ratified the rule as built (Q-ratifycode-01), but the question text named only "secondary-
    request failure kinds", not this case. Changing it changes code, so the choice is P-01's.
- **Suggested fix:**
  - Put Q-websearcherr-01 to P-01 (questions block of this review).
  - With the recommended answer:
    - in C001-IF-012 §11 and ERR-TOOL-025, return the results when at least one result block
      holds results, and ignore the error blocks;
    - give an error result naming the `error_code` only when no result arrived;
    - add a C001-TS-0690 row with result blocks followed by a `max_uses_exceeded` block, expecting
      the results.
  - With the as-built answer: widen C001-REQ-0625 to every error block of the search response,
    limit C001-REQ-0620 to responses without one, and reword the remediation of ERR-TOOL-025.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-44 — C001-REQ-0144 requires a From conversion from each public error type of oxigent-protocol, and C001-IF-001 §13 gives IdParseError none
- **Severity:** major
- **Refs:** C001-REQ-0144, C001-AC-0144.1, C001-TS-01109, C001-IF-001, C001-IF-002
- **Evidence:**
  - "THE SDK SHALL report every error of the public functions and streams that the `oxigent` crate defines, including error items of the message stream, as a variant of one public error enum that implements `std::error::Error`, is `Send`, `Sync` and `'static`, and converts with `From` from each public error type of `oxigent-protocol`." — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:375`
  - "The fallible items of this crate return its own error types: `IdParseError` (§2), `ProtocolError` (§3), `RuleParseError` (§6)." — `10-spec/50-interfaces/oxigent-protocol-api.md:51-52`
  - "`IdParseError` has no conversion: the facade takes session IDs as text (`resume`, §3), and an ID that is not a UUID is `Error::SessionNotFound` (ERR-SES-001)." — `10-spec/50-interfaces/oxigent-api.md:772-773`
  - The examples of C001-TS-01109 hold `ProtocolError` and `RuleParseError` only — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1062-1072`
  - The option P-01 chose: "protocol errors convert into `oxigent::Error` with `From`." — `10-spec/questions-log.md:493`
- **Why it matters:**
  - `IdParseError` is a public error type of `oxigent-protocol` (`FromStr for SessionId` and
    `MessageId`), and `oxigent` re-exports it (C001-IF-001 §1). Read literally, the statement
    requires `From<IdParseError> for Error`, for which §13 has no variant.
  - C001-T-018, which D-003 blocked, implements this requirement. An implementer who follows the
    statement adds a conversion that the interface rules out; one who follows the interface fails
    a review against the statement.
  - The exception is the architect's refinement of Q-errscope-01. P-01 sees it only in the
    interface.
- **Suggested fix:**
  - End the statement with "and converts with `From` from the `ProtocolError` and
    `RuleParseError` types of `oxigent-protocol`".
  - Record in the rationale why `IdParseError` has no conversion (C001-IF-001 §13), and present
    the refinement at the G2 re-approval.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-45 — C001-REQ-0232 takes every price from the tier, while C001-IF-015 and C001-TS-02097 keep the base cache and web-search prices
- **Severity:** minor
- **Refs:** C001-REQ-0232, C001-AC-0232.1, C001-TS-02097, C001-IF-015
- **Evidence:**
  - "THE SDK SHALL compute the total estimated cost in USD of a session as the sum, over its model requests, of each token count and web-search request count multiplied by the price that the release's model table gives for that model, taken from the price tier that the request's prompt tokens fall in where the table gives price tiers for that model." — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:330`
  - "is priced, for all its input and output tokens, at the input and output prices of the tier with the highest such threshold; cache and web-search prices stay those of prices." — `10-spec/50-interfaces/model-table.schema.json:75`
  - "a model request whose prompt tokens exceed the threshold is priced with the tier of the highest threshold it exceeds" — `10-spec/40-domain/glossary-delta.md:77`
  - "+ cache read <cache_read> × the base cache_read price + cache creation <cache_creation> × the base cache_write_5m price" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:1156`
- **Why it matters:**
  - A tier holds input and output prices only (`PriceTier`, `model-table.schema.json:83-92`).
    Read literally, the statement takes the cache-read, cache-write and web-search prices "from
    the price tier" as well, where the tier has none. The glossary says the request "is priced
    with the tier".
  - A tester who works from the statement or the glossary cannot derive the formula of
    C001-TS-02097. The rule that the other prices stay at base is stated only in the schema
    description.
  - Minor: the scenario states the formula exactly, and P-01's answer named "input/output prices".
- **Suggested fix:** Say in the statement "its input and output tokens multiplied by the prices of
  the price tier that the request's prompt tokens fall in, where the table gives price tiers for
  that model, and its other counts by the model's base prices", and add the same clause to the
  glossary entry "Price tier".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-46 — C001-REQ-0749 promises an approving suggestion for calls that an ask rule sends to the callback, which no allow rule can approve
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0715, C001-AC-0749.1, C001-TS-0788, C001-TS-0728, C001-IF-011
- **Evidence:**
  - "WHEN the permission engine calls the permission callback for a call that does not target a protected path, THE permission engine SHALL include at least one suggested permission update that would approve the same call if applied," — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:425`
  - "(2) a matching ask rule sends it to the ask outcome; (3) the permission mode approves it (C001-REQ-0704, C001-REQ-0706); (4) a matching allow rule approves it;" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`
  - "| Read outside the working directories | `AddRules { Allow, [Read(//<absolute path of the file>)] }` |" — `10-spec/50-interfaces/permission-rules.md:236`. The table (`:232-239`) has no row for a Read inside the working directories, and `RemoveRules` and `SetMode` are never suggested (`:254-255`).
  - Row 4 of C001-TS-0788 reaches the callback through "the ask rule "Read(//work/proj/a.txt)"" for "a Read call on "/work/proj/a.txt"" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1324`. The ask row of C001-TS-0728 does the same for a Read of `/work/proj/notes.txt` under the ask rule `*` (`:465`).
- **Why it matters:**
  - An ask rule decides at step 2, before the mode at step 3 and any allow rule at step 4. No
    update of the kinds §9 may suggest approves such a call, so the statement cannot be met.
  - The revision makes the case routine: Q-callbackrows-02 routes row 4 of C001-TS-0788 through
    an ask rule on purpose, and the new two-form clause of the statement covers that same Read.
  - For a Read inside the working directories, §9 defines no suggestion at all.
  - In the CLI app, "allow always" then saves a rule that never takes effect, and the user is
    asked again.
  - Minor: the outcome is a repeated prompt, which is the safe direction.
- **Suggested fix:**
  - Limit the statement to "a call that no ask rule sent to the ask outcome".
  - State in C001-IF-011 §9 what the callback receives for the other calls, for example no
    suggestion.
  - Add a scenario: under the ask rule `Read(//work/proj/a.txt)`, the callback receives that
    suggestion list.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-47 — The text of the resolved form on Windows, and the anchor of a /p rule per form, are left to the code, while the two-form suggestion writes and compares them
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0768, C001-REQ-0738, C001-TS-07504, C001-TS-07505, C001-IF-011
- **Evidence:**
  - "2. **Resolved form:** for an existing path, `std::fs::canonicalize` of it." — `10-spec/50-interfaces/permission-rules.md:211`
  - "the suggested update holds one rule per form: the rule of the table above for the lexical form, then the rule the same table gives for the resolved form, where a path relative to the primary working directory is taken relative to the resolved form of that directory; both are written and escaped as above. When both forms give the same rule text, the update holds it once." — `10-spec/50-interfaces/permission-rules.md:248-251`
  - "`/p` relative to the primary working directory" — `10-spec/50-interfaces/permission-rules.md:62`
  - "on Windows the `\\?\` prefix is removed when the remainder is a drive path, and the drive letter is upper case." — `10-spec/50-interfaces/storage-layout.md:51-52`. This rule applies to the project key only.
  - "Path examples use POSIX form; on Windows the same scenarios run with drive-letter paths." — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:22`
  - As built (supporting evidence): `crates/oxigent-core/src/permission/path.rs:9-10` holds both forms "on Windows without the `\\?\` prefix of a drive path and with an upper-case drive letter".
- **Why it matters:**
  - On Windows, `std::fs::canonicalize` returns a `\\?\C:\…` path with the on-disk letter case.
    Taken as written in §8, the two forms differ for every Windows path, and the second rule of the
    update carries the verbatim prefix. The code strips it; C001-IF-011 does not say so, and
    C001-TS-07504 and C001-TS-07505 run on Windows without stating the expected rule texts.
  - A path that differs from its resolved form only in letter case gives two rules that differ only
    in case. Whether "the same rule text" compares under the case rule of §6 is not said.
  - "Holds it once" relies on a `/p` rule matching each form against the same form of the primary
    working directory. §3 and §8 do not say which form anchors it. Under a primary working
    directory that is itself reached through a link (macOS temporary directories under `/var`),
    the single rule approves the call only with that anchoring.
- **Suggested fix:** State in C001-IF-011 §8:
  - the text of both forms: the prefix rule of C001-IF-010 §3, the drive-letter case, `/`
    separators, and how a drive path is written in a `//` rule;
  - that "the same rule text" compares under the case rule of §6;
  - that a `/p` pattern is anchored at the same form of the primary working directory as the path
    it is matched against.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-48 — D-011: the fairness claim is not guaranteed by the Unix lock, and P-01's decision is recorded in no spec artifact
- **Severity:** minor
- **Refs:** C001-REQ-0764, C001-REQ-0763, C001-TS-0790, C001-IF-010
- **Evidence:**
  - "when the lock is held, it waits for the exclusive lock (a blocking wait in the operating system's lock queue) for up to 5 s, so waiting writers are served in turn and a writer saving back to back cannot starve another (defect D-011, decided by P-01 on 2026-12-02; code `f254486`)." — `10-spec/50-interfaces/storage-layout.md:92-95`
  - "(lock file, a blocking wait in the operating system's lock queue for up to 5 s, so that writers saving back to back cannot starve a waiting one: defect D-011)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:565`
  - "(`std::fs::File::try_lock`, `flock` on Unix, `LockFileEx` on Windows)" — `10-spec/50-interfaces/storage-layout.md:86`
  - "the 10-spec questions log and the decision on defect D-011:" — `10-spec/60-architecture/architecture.md:359`. Rounds 17 to 20 (`10-spec/questions-log.md:475-631`) hold no question on D-011. The only record of P-01's words is the message of commit `f254486`: "P-01 decision on D-011 (2026-12-02): "make waiting writers take turns fairly, or use a blocking lock wait"".
- **Why it matters:**
  - On Unix, `flock` hands a released lock to no waiter. It wakes the blocked waiters, which then
    race for the lock with the process that released it. A writer that saves again at once can
    still win. "Served in turn" and "cannot starve" therefore hold only where the lock queue grants
    in request order. C001-TS-0790 also runs on Linux and macOS, under the same 5 s deadline.
  - The interface and the rationale cite a P-01 decision that a reader of the spec cannot find.
    The other answers of this revision are recorded verbatim in the questions log.
  - Minor: the blocking wait removes the 50 ms polling gap behind the six failures, all on the
    Windows runner.
  - Verification: the `flock` behaviour comes from the Linux and BSD lock implementations as the
    critic knows them. It was not run.
- **Suggested fix:**
  - Reword both places to "waits in the operating system's lock queue for up to 5 s, so that a
    waiting writer is woken as soon as the lock is released", or name the platforms on which the
    claim holds once C001-T-031 has checked them.
  - Record P-01's D-011 decision verbatim, in the questions log or in the defect's resolution when
    it is closed, and cite that record instead of "decided by P-01 on 2026-12-02".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51"); its consequence for C001-TS-0790 is CR-55

### CR-49 — C001-REQ-0717 removes a tool for any bare deny rule, while C001-IF-012 §1 filters the definitions once at registration
- **Severity:** minor
- **Refs:** C001-REQ-0717, C001-AC-0717.1, C001-REQ-0834, C001-REQ-0757, C001-REQ-0227, C001-IF-012
- **Evidence:**
  - "WHERE a deny rule names a tool without a specifier, THE runtime SHALL omit that tool from the tool definitions sent to the model." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:163`
  - "The rule applies once every built-in tool is registered, so the init message lists only the tools still offered (C001-REQ-0119)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:164`
  - "The definitions are filtered once, after every selected built-in tool and every custom tool is registered" — `10-spec/50-interfaces/builtin-tools.md:22-23`
  - "WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as these files are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
- **Why it matters:**
  - A bare deny rule can arrive after registration: through a settings file edited during the
    session (C001-REQ-0834), or through a callback's session update that adds the rule `WebFetch`
    to deny (C001-REQ-0757).
  - The statement then requires the tool to leave the definitions. The interface keeps it there,
    and the rule denies its calls. A tester who works from the statement fails the behaviour that
    P-01 ratified (Q-ratifycode-01).
  - The interface's rule is the better one: it keeps the cached prefix of C001-REQ-0227 stable.
  - Minor: both readings deny the call.
- **Suggested fix:**
  - Say in the statement "a deny rule in force when the session starts".
  - State in the rationale of C001-REQ-0834 that a bare deny rule added later denies calls without
    changing the tool definitions.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-50 — Two texts ratified as built have no scenario: the WebFetch proxy failure text and the pinned web search tool version
- **Severity:** minor
- **Refs:** C001-REQ-0617, C001-REQ-0629, C001-AC-0629.1, C001-REQ-0620, C001-TS-0643, C001-IF-014, C001-NFR-003
- **Evidence:**
  - "`Fetch failed: proxy <host>: <cause>` (`<host>`: the proxy URL's host, without port or user info)" — `10-spec/50-interfaces/errors.md:76`
  - "**Version pinned: `web_search_20250305`** (Q-ratifycode-01, ratified by P-01 in Round 18 of the 10-spec questions log; code `c50e7b1`;" — `10-spec/50-interfaces/messages-api-usage.md:149-150`
  - "Then the server-side web search tool declared in the secondary request carries a maximum of 8 uses" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1218`
  - A search of the acceptance files finds no scenario with "Fetch failed: proxy" or with "web_search_2025".
- **Why it matters:**
  - The proxy text exists so that a proxy URL with credentials never reaches the model
    (C001-NFR-003). No scenario gives the opt-in with an unreachable proxy whose URL holds user
    information, so neither the text nor the absence of the password is checked. `<cause>` is
    free text.
  - The tool version is now a spec fact that P-01 ratified. A later change of the declared `type`
    would still pass every scenario.
- **Suggested fix:**
  - Add a row or scenario to C001-AC-0629.1: the opt-in, and `HTTP_PROXY` naming an `http` URL
    with user `user` and password `s3cret` at `127.0.0.1` on a closed port. The result is
    `network_failure`, starts with "Fetch failed: proxy 127.0.0.1: ", and holds neither "s3cret"
    nor "user".
  - Add to C001-TS-0643 "and its type is "web_search_20250305"".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-51 — The index counts and one decision citation lag the revision
- **Severity:** minor
- **Refs:** C001-TS-0788, C001-AC-0767.1, C001-CAP-01, C001-CAP-02, C001-CAP-06, C001-CAP-07
- **Evidence:**
  - "| TS | 948 |" — `10-spec/00-index.md:107`; `sdd trace 001` maps 964.
  - The TS column reads 108, 94, 86 and 101 for C001-CAP-01, 02, 06 and 07 (`10-spec/00-index.md:58, 59, 63, 64`); the revision adds 3, 5, 5 and 3 scenarios.
  - "All counts date from the critic fixes of spec step 7 of the C001-T-100 revision (2026-11-29)." — `10-spec/00-index.md:93`
  - "Every row reaches the permission callback before the changed input is checked (C001-REQ-0715, defects D-006 and D-007, Q-callbackrows-01)" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1326-1327`, while Q-callbackrows-02 "amends Q-callbackrows-01 for row 4" — `10-spec/questions-log.md:615`
- **Why it matters:**
  - P-01 navigates the G2 re-approval from the index.
  - The note under C001-TS-0788 cites the answer that row 4 no longer follows.
- **Suggested fix:**
  - Set the TS counts to 964, and to 111, 99, 91 and 104, and date the note at `:93` from this
    revision.
  - Cite Q-callbackrows-02 for row 4 in the note under C001-TS-0788.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### Rubric (revision set)
The rows apply to the reviewed set only. The plan and ideation-readiness rubrics do not apply to
this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-45, CR-47 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-47 |
| requirements | R7 Consistent | CR-43, CR-44, CR-46, CR-49 |
| requirements | R8 Feasible | CR-46 |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | pass |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-43, CR-50 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed in the revision |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-43 |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-48 |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-51 |

Notes on the rows marked pass:
- **S4:** TR-01 is at 100 %. The changed requirements keep their stories: C001-US-0104, 0109,
  0202, 0204, 0207, 0501, 0601, 0602, 0703, 0706 and 0707.
- **R1:** C001-REQ-0118 keeps one property, the JSON round trip, and says which unknown fields it
  keeps; C001-REQ-0749 and C001-REQ-0768 each describe one suggestion; C001-REQ-0209 one warning.
- **R2:** the scope of C001-REQ-0144 is checked through rustdoc JSON (C001-TS-01087), its
  conversions by compiling an application function (C001-TS-01109).
- **R4:** unwanted-behaviour for C001-REQ-0219, 0506, 0635 and 0720; event-driven for 0117, 0209,
  0749 and 0768; ubiquitous for 0118, 0144, 0232, 0627 and 0764; optional-feature for 0717.
- **R5:** the Rust names in C001-REQ-0117, 0118 and 0144 (`From`, `Usage`, `ToolResultBlock`, …)
  belong to the public API that the application observes. The ledger's module name stays in the
  architecture.
- **R9, R12:** each change cites its question or defect; no priority changed.
- **R10:** 10 seconds, 100 000 prompt tokens, 5 s.
- **N1 to N5:** no NFR changed. C001-NFR-003, linked through ERR-DIAG-009, keeps its canary test
  (C001-DOD-016) and review record (C001-DOD-017). C001-TS-02020 now keeps its canary out of both
  the command check and the warning.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; each new scenario checks one rule; the changed
  coverage cells cite scenarios or give reasons ("TS-02099; unpriced models are C001-REQ-0234").
- **A2:** values are concrete: token counts on both sides of 100 000, rule texts, error codes and
  model-table field values.
- **D1:** domain model §2.13 adds the review date, the disabled-thinking rule and the price tiers
  to `ModelTable`.
- **D4:** C001-COMP-003 holds the ledger and realizes C001-REQ-0627. C001-COMP-013 depends on
  C001-COMP-003 for the ledger only, in the direction that C001-CON-13 allows ("core ← tools"), and
  the diagram has the edge.
- **O1 to O3:** no requirement was added. C001-DOD-035 (review record) covers the new model-table
  fields under "thinking and effort support and prices".

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-47, CR-50 |
| Consistency | CR-43, CR-44, CR-46, CR-49 |
| Ambiguity | CR-45, CR-47 |
| Testability | CR-50 |
| Traceability | CR-48, CR-51 |
| Security (highest-risk areas) | CR-46, CR-50 |

### G2 readiness after the revision
**Not ready as is.** No blocker is open, but two majors are. Superseded by "Fix verification — G2
readiness" below.

Before the re-approval:
- P-01 answers Q-websearcherr-01 (CR-43; blocking). The architect, the spec writer and the test
  designer then apply the answer.
- Fix CR-44 (one clause of C001-REQ-0144).

The seven minors are small edits for the same pass: CR-47 and CR-48 for the architect, CR-50 for
the test designer, the rest for the spec writer. From the 2026-11-29 review, the scenario part of
CR-36, CR-37 to CR-41 and parts (a) and (b) of CR-42 stay open as minors. CR-9, CR-19, CR-20 and
CR-22 have not been re-reviewed since 2026-11-28, when CR-9 and CR-19 were open majors.

At the re-approval, P-01 sees the `IdParseError` exception (CR-44), the web search failure rule
(CR-43) and the D-011 fairness claim (CR-48).

**Reviewed set of the 2026-11-29 revision re-review and its fix verification.** The frontmatter
now holds this revision's set, so the earlier set is reproduced here. The sentences "The set is in
the frontmatter" and "appended at the end of the frontmatter list" in the two sections below refer
to this list: [C001-REQ-0153, C001-REQ-0154, C001-REQ-0203, C001-REQ-0204, C001-REQ-0221,
C001-REQ-0237, C001-REQ-0239, C001-REQ-0240, C001-REQ-0303, C001-REQ-0325, C001-REQ-0326,
C001-REQ-0449, C001-REQ-0453, C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512,
C001-REQ-0513, C001-REQ-0520, C001-REQ-0522, C001-REQ-0523, C001-REQ-0525, C001-REQ-0526,
C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530, C001-REQ-0608, C001-REQ-0609,
C001-REQ-0612, C001-REQ-0618, C001-REQ-0628, C001-REQ-0629, C001-REQ-0630, C001-REQ-0631,
C001-REQ-0632, C001-REQ-0633, C001-REQ-0634, C001-REQ-0767, C001-REQ-0769, C001-REQ-0770,
C001-REQ-0771, C001-REQ-0834, C001-REQ-0929, C001-REQ-0930, C001-REQ-1231, C001-REQ-1244,
C001-REQ-1248, C001-NFR-004, C001-NFR-016, C001-AS-01, C001-AS-02, C001-AS-03, C001-AS-04,
C001-AC-0239.1, C001-AC-0240.1, C001-AC-0303.1, C001-AC-0325.1, C001-AC-0326.1, C001-AC-0449.1,
C001-AC-0511.1, C001-AC-0512.1, C001-AC-0522.1, C001-AC-0527.1, C001-AC-0528.1, C001-AC-0529.1,
C001-AC-0530.1, C001-AC-0618.1, C001-AC-0628.1, C001-AC-0629.1, C001-AC-0630.1, C001-AC-0631.1,
C001-AC-0632.1, C001-AC-0633.1, C001-AC-0634.1, C001-AC-0834.1, C001-AC-1231.1, C001-AC-1248.1,
C001-TS-02085, C001-TS-02086, C001-TS-02087, C001-TS-02088, C001-TS-02089, C001-TS-02090,
C001-TS-02091, C001-TS-03005, C001-TS-03050, C001-TS-03051, C001-TS-03052, C001-TS-03053,
C001-TS-03054, C001-TS-0494, C001-TS-0517, C001-TS-0519, C001-TS-0557, C001-TS-0558,
C001-TS-0559, C001-TS-0560, C001-TS-0561, C001-TS-0562, C001-TS-0563, C001-TS-0564,
C001-TS-0636, C001-TS-0661, C001-TS-0664, C001-TS-0665, C001-TS-0672, C001-TS-0673,
C001-TS-0674, C001-TS-0675, C001-TS-0676, C001-TS-0677, C001-TS-0678, C001-TS-0679,
C001-TS-0680, C001-TS-0681, C001-TS-0682, C001-TS-0683, C001-TS-0856, C001-TS-1332,
C001-TS-1334, C001-US-0201, C001-US-0301, C001-US-0405, C001-US-0502, C001-US-0503,
C001-US-0504, C001-US-0505, C001-US-0601, C001-US-0807, C001-US-1208, C001-DOD-002,
C001-DOD-003, C001-DOD-005, C001-DOD-006, C001-DOD-012, C001-DOD-018, C001-DOD-031,
C001-DOD-037, C001-IF-001, C001-IF-004, C001-IF-007, C001-IF-010, C001-IF-011, C001-IF-012,
C001-IF-014, C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-006, C001-COMP-012,
C001-COMP-013, C001-COMP-015, C001-CON-16, C001-CON-19, C001-REQ-0241, C001-REQ-0531,
C001-REQ-0635, C001-REQ-0836, C001-REQ-0757, C001-REQ-1239, C001-AC-0241.1, C001-AC-0513.1,
C001-AC-0525.1, C001-AC-0531.1, C001-AC-0635.1, C001-AC-0757.1, C001-AC-0836.1, C001-AC-1239.1,
C001-TS-02092, C001-TS-02093, C001-TS-02094, C001-TS-04510, C001-TS-0565, C001-TS-0566,
C001-TS-0567, C001-TS-0568, C001-TS-0569, C001-TS-0684, C001-TS-0685, C001-TS-0686,
C001-TS-07501, C001-TS-07502, C001-TS-0857, C001-TS-0858, C001-TS-0859, C001-TS-0860,
C001-TS-1289, C001-TS-1290, C001-US-0205, C001-US-0506, C001-US-1210, C001-DOD-008, C001-IF-002,
C001-IF-003]

### Fix verification (2026-12-02)

**Scope.** This sub-section verifies the fixes for CR-43 to CR-51 and reviews the IDs added or
changed since the review above, with the IDs linked to them. The IDs added for this verification
are appended at the end of the frontmatter list, from C001-REQ-0772 on; the earlier IDs of the
list are unchanged. The set comprises:
- P-01's answers of questions-log Rounds 21 to 23 (Q-clistarrule-01, Q-websearcherr-01,
  Q-askrulesuggest-01, Q-bashredirsuggest-01) and defect D-012 in `change.md`;
- the changed requirements C001-REQ-0144, 0232, 0620, 0625, 0717 and 0749, the new
  C001-REQ-0772 with C001-AC-0772.1, and the rationales of C001-REQ-0764 and 0834;
- the glossary entries "Price tier" and "Web search error";
- interfaces: C001-IF-004 "Rule values"; C001-IF-012 §11 "Error blocks"; errors.md ERR-TOOL-020
  and ERR-TOOL-025; C001-IF-011 §3, §8 and §9; C001-IF-001 §8 and §13; C001-IF-010 §5;
  architecture §6;
- scenarios: the five rows of C001-TS-0690, the new C001-TS-0692, 0693, 1335 and 07507, and the
  two new rows of C001-TS-1282;
- the linked IDs read for consistency: C001-REQ-0621, 0715, 0729, 0732, 0736, 0738, 0741, 0763,
  0768, 1224 and 1235; C001-AC-0768.1, 1224.1 and 1235.1; C001-TS-0642, 0648, 0725, 0729, 0788,
  0790, 0791, 0793, 07504, 07505 and 1235; C001-US-0706, 1206 and 1208; C001-DOD-007 and 012;
  C001-COMP-005; C001-NFR-003.

P-01's answers of Rounds 21 to 23 are taken as final. D-012 is a deferral that P-01 chose
(Q-bashredirsuggest-01), so the exclusion it puts in C001-REQ-0749 is not a finding.

Not in the set:
- 20-plan (the C001-ADR-007 amendment, C001-T-130), read only for C001-T-130's note that the
  matcher already anchors relative patterns at both forms;
- CR-36 to CR-42, and CR-9, CR-19, CR-20 and CR-22, which keep their last status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 968 TS mapped, 132 tasks); "open items: 4".
- `git diff HEAD` of the 10-spec files of the set.
- Read as supporting evidence for as-built statements only:
  `docs/handoffs/chg-001-spec-revision-handoff.md` §2 D-011;
  `crates/oxigent-core/src/permission/engine.rs` (`Inner::suggestions`, the protected-path check),
  `crates/oxigent-core/src/permission/bash/model.rs` (`SubCommand::stripped`) and
  `crates/oxigent-core/src/permission/suggest.rs` (`add_rules`).

**Limitations.**
- `git diff HEAD` holds the whole revision. The IDs changed since the review above come from the
  brief and were checked against the diff and against that review.
- Not run: the WebSearch error-block format (from the API documentation as the critic knows it, as
  in CR-43) and the wake-up order of `flock` and `LockFileEx` (CR-55, as in CR-48).
- Not re-read: the unchanged requirements of the touched capabilities, the state machines and
  20-plan.

### Fix verification — status of CR-43 to CR-51
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-43 | major | resolved | C001-REQ-0620: "ignoring every web search error of that request's response when the response holds at least one search result" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:271`); C001-REQ-0625 adds "or the response of the WebSearch tool's secondary request holds a web search error and no search result" (`:312`). C001-IF-012 §11 "Error blocks" (`10-spec/50-interfaces/builtin-tools.md:539-554`); ERR-TOOL-025: "An error block of a response with HTTP 200 is not this kind" (`10-spec/50-interfaces/errors.md:81`); glossary "Web search error" (`10-spec/40-domain/glossary-delta.md:137`). Rows 4 and 5 of C001-TS-0690 keep the results beside a `max_uses_exceeded` or `too_many_requests` block (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1322-1323`). The kind chosen for an error block without results is a G2 point (check 1) |
| CR-44 | major | resolved | "and converts with `From` from the `ProtocolError` and `RuleParseError` types of `oxigent-protocol`" (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:375`); the rationale records "Its third public error type, `IdParseError`, has no conversion" (`:376`), as C001-IF-001 §13 (`10-spec/50-interfaces/oxigent-api.md:763-773`) and C001-IF-002 §1 (`10-spec/50-interfaces/oxigent-protocol-api.md:50-56`) say |
| CR-45 | minor | resolved | "the input and output prices taken from the price tier that the request's prompt tokens fall in where the table gives price tiers for that model, and the cache-read, cache-write and web-search prices always taken from the model's base prices" (`10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:330`); glossary: "Cache-read, cache-write and web-search prices are always the model's base prices" (`10-spec/40-domain/glossary-delta.md:77`). Both match `model-table.schema.json:75` and C001-TS-02097 |
| CR-46 | minor | resolved | C001-REQ-0749 applies to "a call that no ask rule sent to the ask outcome" (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:425`); the new C001-REQ-0772 passes "an empty list of suggested permission updates" when the decision reason names an ask rule or a protected path (`:440`); C001-IF-011 §9 "Ask rules and protected paths" (`10-spec/50-interfaces/permission-rules.md:311-332`); row 1 of C001-TS-07507 is the suggested scenario (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1238-1254`). New: CR-52, CR-53 |
| CR-47 | minor | resolved | C001-IF-011 §8 "Text of the forms" (separator, `\\?\` prefix, drive letter, letter case; `permission-rules.md:219-235`), "Absolute patterns" (`:238-242`) and "Anchors of relative patterns" (both forms of the primary working directory, with the macOS `/var` example; `:243-254`); §9 "Both forms" compares the two rule texts "under the case rule of §6 at the path" (`:302-308`). The matcher already anchors at both forms (C001-T-130 note). Part (a) of CR-53 follows from this fix |
| CR-48 | minor | resolved | "The order in which waiting writers then obtain the lock is the operating system's and is not specified" and "a writer saving back to back can still win; the 5 s deadline bounds the wait on every platform" (`10-spec/50-interfaces/storage-layout.md:96-100`); P-01's words are quoted with their record, `docs/handoffs/chg-001-spec-revision-handoff.md` §2 D-011 (`storage-layout.md:101-104`; the hand-off holds them at `:126`); C001-REQ-0764: "the lock bounds the wait but does not make writers take turns" (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:580`); architecture §6 says the same (`10-spec/60-architecture/architecture.md:371-376`). New: CR-55 |
| CR-49 | minor | resolved | "WHERE a deny rule in force when the query or `Client` session starts names a tool without a specifier" (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:163`); the rationale names the later rules (`:164`); C001-REQ-0834: "A bare deny rule that the reload adds denies the tool's calls without changing the tool definitions (C001-REQ-0717)." (`10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:303`); C001-TS-0725 also checks the init message |
| CR-50 | minor | resolved | C001-TS-0693 runs a refused connection and a `CONNECT` answered 407 with the user "u-canary" and the password "s3cret" in the proxy URL, and expects "Fetch failed: proxy 127.0.0.1: " with neither string in any result, stream item or recorded request (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1134-1146`); C001-TS-0692: "that tool's type is "web_search_20250305" and its name is "web_search"" (`:1234-1237`), as C001-IF-014 §6 declares it (`10-spec/50-interfaces/messages-api-usage.md:145`) |
| CR-51 | minor | resolved | "| TS | 968 |" (`10-spec/00-index.md:107`) equals `sdd trace 001`; the TS column reads 111, 99, 93, 105 and 133 for C001-CAP-01, 02, 06, 07 and 12 and sums to 968; the note is dated from this revision (`:93`). The note under C001-TS-0788 cites "row 4 through its ask rule at step 2 (Q-callbackrows-02, which amends Q-callbackrows-01 for this row)" (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1358-1364`) |

### Fix verification — summary
Open in the reviewed set after this verification:

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 4 |

- CR-43 to CR-51 are resolved.
- New, all minor: CR-52 to CR-55.
- Owners:
  - architect: CR-52 (C001-IF-011 §9, the doc comment of C001-IF-001 §8), part (b) of CR-53 in
    C001-IF-011 §9 and C001-IF-001 §8, CR-54;
  - spec writer: CR-53 in C001-REQ-0749, C001-REQ-0768 and the glossary, and the G2 note of
    CR-52;
  - test designer: CR-55, the C001-AC-0749.1 row of CR-52 and the optional row of CR-53;
  - P-01: Q-bashassignsuggest-01 (CR-52; not blocking).

### Fix verification — brief-specific checks
1. **Decisions of Rounds 21 to 23.**

   | Decision | Applied in | Result |
   |---|---|---|
   | Q-clistarrule-01 | C001-IF-004 "Rule values" (`10-spec/50-interfaces/oxigent-cli.md:45-57`), the exit-code row 2 and the Commands table; C001-TS-1335; the last two rows of C001-TS-1282 | consistent: the app's star test is the test of C001-IF-011 §2 (`permission-rules.md:48-54`); a disallowed-tools value is always parsed; every other value meets the grammar before the SDK sees it, so no rule flag can end with ERR-CFG-011 (exit code 3). The C001-ADR-007 amendment is 20-plan |
   | Q-websearcherr-01 (CR-43) | C001-REQ-0620, C001-REQ-0625, C001-IF-012 §11 "Error blocks", ERR-TOOL-020, ERR-TOOL-025, glossary "Web search error", architecture §6, rows 2 to 5 of C001-TS-0690 | consistent. The answer named no error kind; the spec chose `network_failure`, the ratified kind of every WebSearch failure other than HTTP 400 ("The kind is `network_failure`, the kind of every WebSearch request failure other than HTTP 400", `builtin-tools.md:551`), so `query_too_long` or `invalid_input` also reach the model as `network_failure`. Present at G2 |
   | Q-askrulesuggest-01 (CR-46) | C001-REQ-0772, C001-REQ-0749, C001-IF-011 §9 "Ask rules and protected paths", the doc comment of `PermissionRequest::suggestions` (C001-IF-001 §8), C001-TS-07507; code change in C001-T-130 | consistent; two wording gaps are CR-53 |
   | Q-bashredirsuggest-01 | defect D-012 (`change.md:27`, open); the exclusion and the Open items of C001-REQ-0749 (`CAP-07-permissions/requirements.md:430, 436`); the Bash row of C001-IF-011 §9 (`permission-rules.md:278`) | consistent; a deferral P-01 chose, not a finding |

2. **C001-TS-0690 against C001-IF-012 §11** (`CAP-06-web-tools/acceptance.md:1312-1324`).
   - Row 1 (HTTP 400) expects the text of ERR-TOOL-025 with the API's message, as "Failures of
     the request" gives it (`builtin-tools.md:557-558`).
   - Rows 2 and 3 expect `network_failure` with "The search failed: <error_code>" of the first
     error block. Row 3 also shows that a result block with an empty list holds no search result
     ("A search result is an item of a `web_search_tool_result` block's result list that has a
     title and a URL", `builtin-tools.md:534-535`).
   - Rows 4 and 5 keep the results in either order ("The whole response is read, so the results of
     blocks after an error block count too", `:535-536`) and check that no `error_code` reaches the
     text.
   - A response with neither results nor error blocks stays "No results found." and no error
     result (`:536-537`; C001-TS-0642).
3. **C001-TS-07507 against the step order of C001-REQ-0715** (`CAP-07-permissions/acceptance.md:1238-1254`).
   Every row reaches the callback once, with the expected reason:
   - rows 1 to 3: the ask rule matches at step 2, before the built-in read approval (row 1), the
     mode `acceptEdits` (row 2) and the Bash analysis (row 3);
   - row 4: `Edit(/.git/**)`, relative to the primary working directory, matches at step 2,
     before the protected-path restriction of steps 3 to 5 (C001-REQ-0715 rationale);
   - row 5: no rule matches, and `acceptEdits` cannot approve a protected path (C001-REQ-0741), so
     step 6 gives the reason `ProtectedPath`.
   - The note's reference to C001-TS-1235 holds: that scenario withholds allow always when no
     update is suggested (`CAP-12-cli-app/acceptance.md:470-475`). Its Given "the permission engine
     suggests no update for the call" can now be set up with an ask rule; not a finding.
4. **C001-TS-07504 and C001-TS-07505 against §8 and §9.** The expected rule texts follow §9 "Paths
   in suggested rules": a lexical form below the primary working directory gives `Edit(/out/r.txt)`;
   the resolved form `/data/out/r.txt` is not below the resolved form of `/work/proj`, so it gives
   `Edit(//data/out/r.txt)`; paths outside give `//` rules. §8 "Text of the forms" now gives the
   Windows texts that CR-47 found missing.
5. **CLI rule values.** C001-TS-1335 matches C001-IF-004 "Rule values": `Web*` under the
   allowed-tools flag gives one `warning: ` line naming it, the WebFetch call takes the ask outcome
   and is denied for want of a terminal (C001-REQ-1233), and the exit status is 0. The two
   C001-TS-1282 rows match the table: `Web*` under the disallowed-tools flag and `Bash(echo ))`
   under the allowed-tools flag are usage errors. The glossary "Usage error" ("invalid flag value
   or rule", `glossary-delta.md:133`) stays right, because a star allow value is not an invalid
   rule.
6. **Index and DoD.** The 00-index counts equal `sdd trace 001` (TS 968 at `00-index.md:107`; REQ
   and AC 457); CAP-07 shows "C001-REQ-0701 to C001-REQ-0772 (72)" (`:64`). C001-DOD-007 covers
   C001-REQ-0701 to 0772 (`70-dod.md:55`).

### CR-52 — The three Bash exclusions of C001-REQ-0749 leave the suggestions of those calls undefined, and a compound command gets a rule that does not approve it
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0732, C001-REQ-0729, C001-REQ-0772, C001-AC-0749.1, C001-IF-011, C001-IF-001
- **Evidence:**
  - "and that is not a Bash command that cannot be parsed, has no subcommand, has a subcommand whose leading variable assignment makes it match no allow rule (C001-REQ-0732)," — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:425`
  - "- a Bash command that cannot be parsed (§4.1, C001-REQ-0729) or has no subcommand (§4.2);" and "- a Bash command with a subcommand whose leading variable assignment is not removed for allow rules (§4.3, C001-REQ-0732);" — `10-spec/50-interfaces/permission-rules.md:267-269`
  - "| Bash | `AddRules { Allow, [Bash(<matching text>)] }` for each subcommand not yet approved." — `10-spec/50-interfaces/permission-rules.md:278`
  - "/// At least one update that would approve the call, unless the target is protected or an ask rule sent the call (C001-REQ-0749, C001-IF-011 §9)." — `10-spec/50-interfaces/oxigent-api.md:457`
  - As built (supporting evidence): `SubCommand::stripped` returns `None` for an assignment that is not a safe literal one (`crates/oxigent-core/src/permission/bash/model.rs:75-93`), so `Inner::suggestions` names no rule for that subcommand but names the other subcommands not yet approved, and returns an empty list for an unparseable command (`crates/oxigent-core/src/permission/engine.rs:1047-1060`).
- **Why it matters:**
  - The fix pass added three exclusions that no question covered. They are right: no allow rule
    can approve these calls. But neither C001-IF-011 §9 nor the doc comment says what these calls
    carry, and the doc comment still promises an approving update for them.
  - Read literally, the Bash row suggests `Bash(FOO=bar make)` for `FOO=bar make`, a rule that
    never matches (§4.3); the code suggests nothing. A tester cannot write the expected list.
  - For `FOO=bar make && cargo build` the code suggests `Bash(cargo build)` only. "Allow always"
    in the CLI app then saves a rule that does not approve the call, and the user is asked again:
    the harm that P-01 removed for ask rules (Q-askrulesuggest-01) and deferred for redirects
    (D-012).
  - Minor: the outcome is a repeated prompt, the safe direction.
- **Suggested fix:**
  - State in C001-IF-011 §9 what these calls carry (as built: no rule for a subcommand that §4.3
    makes match no allow rule, and an empty list for an unparseable command), and let the doc
    comment of `PermissionRequest::suggestions` cite the exclusions of C001-REQ-0749.
  - Put Q-bashassignsuggest-01 to P-01 (questions block of this verification): record the
    compound case with D-012 and fix it later, or give no suggestion now when any subcommand is
    excluded.
  - Add a C001-AC-0749.1 row for `FOO=bar make && cargo build` with the chosen list.
  - Present the three exclusions at the G2 re-approval.
- **Status:** open

### CR-53 — "Where they differ" against one rule for case-equal texts, and "targets a protected path" against the decision reason
- **Severity:** minor
- **Refs:** C001-REQ-0768, C001-REQ-0749, C001-REQ-0772, C001-REQ-0741, C001-AC-0768.1, C001-TS-07504, C001-IF-011
- **Evidence:**
  - "and a second allow rule for that path's resolved form where it differs from the lexical form (C001-REQ-0749)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:448`
  - Glossary "Resolved form": "A suggested Read or Edit rule names both forms where they differ (C001-REQ-0749)." — `10-spec/40-domain/glossary-delta.md:90`
  - "The two forms of a path can therefore differ in letter case alone" — `10-spec/50-interfaces/permission-rules.md:231-232`
  - "When the two rule texts are equal under the case rule of §6 at the path, the update holds the rule of the lexical form only (critic CR-47): on Windows they are compared without regard to case, so a path whose forms differ only in letter case gets one rule" — `10-spec/50-interfaces/permission-rules.md:302-305`
  - "- a call that an ask rule sent to the ask outcome or that targets a protected path, which carries no suggestion (C001-REQ-0772;" — `10-spec/50-interfaces/permission-rules.md:265-266`
  - "when the decision reason of the ask outcome (C001-IF-001 §8, `DecisionReason`) is one of these two; the reason alone decides it, whatever the tool:" — `10-spec/50-interfaces/permission-rules.md:313-314`
  - "WHEN a Write or Edit call or a Bash output redirection targets a protected path" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:359`
- **Why it matters:**
  - (a) Take a Read outside the working directories of `C:\Users\u\NOTES.txt`, stored on disk as
    `notes.txt`: its two forms differ in letter case only. C001-REQ-0768 and the glossary require a
    second rule; §9 gives one, as CR-47 asked. A tester who works from the statement fails the
    interface's behaviour, and no scenario covers the case.
  - (b) Protected paths restrict writes only (C001-REQ-0741; as built, `kind == FileKind::Write`,
    `crates/oxigent-core/src/permission/engine.rs:764`). A Read of `/home/u/.bashrc` outside the
    working directories "targets a protected path" by name, but its decision reason is not
    `ProtectedPath`. The first bullet of §9 gives it no suggestion; the "reason alone" rule of the
    same section, and the code, give `Read(//home/u/.bashrc)`. The statement of C001-REQ-0749 and
    the doc comment ("unless the target is protected", `oxigent-api.md:457`) drop the promise for
    that Read with the same words.
  - Minor: both are edge cases with safe outcomes.
- **Suggested fix:**
  - In C001-REQ-0768 and the glossary entry, say "where the rule for the resolved form differs,
    under the case rule of C001-IF-011 §6, from the rule for the lexical form"; optionally add a
    `@case-insensitive-fs` row with one rule to C001-TS-07504.
  - In C001-REQ-0749, the first bullet of §9 and the doc comment, replace "targets a protected
    path" with "that a protected path sent to the ask outcome (decision reason `ProtectedPath`,
    C001-REQ-0741, C001-REQ-0772)".
- **Status:** open

### CR-54 — C001-REQ-0772 is realized by no component and is missing from the IF-011 register row; ERR-TOOL-020 does not cite C001-REQ-0625
- **Severity:** minor
- **Refs:** C001-REQ-0772, C001-COMP-005, C001-IF-011, C001-REQ-0625, C001-IF-012
- **Evidence:**
  - The Realizes list of C001-COMP-005 ends "C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771, C001-REQ-0914" — `10-spec/60-architecture/architecture.md:84`. A search of architecture.md finds no C001-REQ-0772.
  - The C001-IF-011 row of the interface register ends "REQ-0767, REQ-0768, REQ-0769, REQ-0770, REQ-0771, REQ-0822, REQ-0823, REQ-0834 |" — `10-spec/50-interfaces/README.md:22`.
  - ERR-TOOL-020 now covers "a WebSearch response whose `web_search_tool_result` blocks hold at least one error and no search result" and its requirement column reads "C001-REQ-0617, C001-REQ-0614, C001-REQ-0629, C001-REQ-0620" — `10-spec/50-interfaces/errors.md:76`. That case is the second condition of C001-REQ-0625 (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:312`), and ERR-TOOL-025 (`errors.md:81`) cites C001-REQ-0625 for the HTTP 400 case only.
- **Why it matters:**
  - The trace from requirement to component (D4) misses the new requirement; the planner and the
    G3 re-mapping assign work through components, as CR-32 noted for the earlier revision.
  - From C001-REQ-0625, errors.md does not lead to the kind of its second cause.
- **Suggested fix:** Add C001-REQ-0772 to the Realizes list of C001-COMP-005 and to the C001-IF-011
  register row; add C001-REQ-0625 to the requirement column of ERR-TOOL-020.
- **Status:** open

### CR-55 — C001-TS-0790 expects all 100 updates saved, while C001-IF-010 §5 now says that a writer saving back to back can still win the lock
- **Severity:** minor
- **Refs:** C001-TS-0790, C001-AC-0764.1, C001-REQ-0764, C001-REQ-0763, C001-IF-010
- **Evidence:**
  - "When both save 50 project updates at the same time" and "And it holds all 100 allow rules" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1601, 1603`
  - "The order in which waiting writers then obtain the lock is the operating system's and is not specified." — `10-spec/50-interfaces/storage-layout.md:96-97`
  - "On Linux and macOS, `flock` wakes the waiters, which compete for the lock with any process that locks it again, so a writer saving back to back can still win; the 5 s deadline bounds the wait on every platform (critic CR-48)." — `10-spec/50-interfaces/storage-layout.md:98-100`
  - "When the 5 s pass first, the update is not saved, a warning is emitted (C001-REQ-0763)" — `10-spec/50-interfaces/storage-layout.md:106-107`
  - "C001-TS-0790 stays as written." — `docs/handoffs/chg-001-spec-revision-handoff.md:131-132`
- **Why it matters:**
  - Each process of C001-TS-0790 saves back to back. The interface no longer promises that the
    waiting process gets the lock within 5 s. When it does not, C001-REQ-0763 keeps that update
    unsaved, the file holds fewer than 100 rules, and the scenario fails against a conforming
    implementation.
  - That is the failure D-011 recorded: 6 runs on the Windows runner, where 50 saves took longer
    than 5 s. The scenario's pass now rests on runner timing that it does not state, or on a lock
    order that the spec disclaims.
  - Minor: the blocking wait makes the failure unlikely, and no saved update can be overwritten.
- **Suggested fix:** State the condition under which the outcome holds, for example a Given that
  the 50 saves of each process complete within 5 s on the runner, so a waiting writer gets the
  lock in time even if the other wins every race. Alternatively, let the Then accept, for each
  missing rule, the warning of C001-REQ-0763 naming the file in the diagnostics of its process,
  and keep "parses as valid JSON" and "every rule whose save emitted no warning is in the file".
- **Status:** open

### Fix verification — rubric (fix set)
The rows apply to the IDs of this verification only. The plan and ideation-readiness rubrics do
not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story text changed; C001-US-0706 only lists one more requirement |
| stories | S2 Value / outcome stated | n/a: no story text changed |
| stories | S3 INVEST | pass |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story text changed |
| stories | S6 Traces to the ideation | n/a: no story text changed |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-53 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-52 |
| requirements | R7 Consistent | CR-53 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-55 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-52 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | CR-54 |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S3, S4:** C001-US-0706 gains C001-REQ-0772, an outcome of the same callback context
  (`CAP-07-permissions/stories.md:72`); TR-01 is at 100 %.
- **R1:** C001-REQ-0625 keeps one outcome, an error result that states the cause, for two
  conditions; the two kinds differ only in C001-IF-012 §11. C001-REQ-0620, 0749 and 0772 keep one
  SHALL each.
- **R4:** event-driven for C001-REQ-0620, 0749 and 0772; unwanted-behaviour for 0625;
  optional-feature for 0717; ubiquitous for 0144 and 0232.
- **R8:** the three Bash exclusions make the promise of C001-REQ-0749 feasible; what those calls
  carry is CR-52.
- **R9, R12:** each change cites its answer or finding; C001-REQ-0772 is Should, like
  C001-REQ-0749 and C001-US-0706.
- **N1 to N5:** no NFR changed; C001-TS-0693 adds evidence for C001-NFR-003 (proxy credentials).
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; each new scenario checks one rule; the coverage
  rows of C001-REQ-0620, 0625, 0749, 0768, 0772 and 1224 cite scenarios.
- **D1:** the glossary defines "Price tier" and "Web search error", the terms the statements use.
- **D3:** ERR-TOOL-020 lists its four new texts; ERR-TOOL-025 is limited to HTTP 400.
- **D5:** architecture §6 records the answers of Rounds 21 to 23 and the D-011 decision with its
  source (`10-spec/60-architecture/architecture.md:357-405`).
- **O1 to O3, X1:** check 6.

Spec dimensions of the findings of this verification:

| Dimension | Findings |
|---|---|
| Completeness | CR-52 |
| Consistency | CR-53, CR-55 |
| Ambiguity | CR-53 |
| Testability | CR-55 |
| Traceability | CR-54 |
| Security (highest-risk areas) | CR-52 |

### Fix verification — G2 readiness
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-43 to CR-55. This supersedes "G2 readiness after the revision" above.

- Before the re-approval:
  - the conductor closes D-002, D-003 and D-005 to D-011 with `sdd defect close`; the text
    resolves each (check 2 of the review above). D-012 stays open by P-01's choice;
  - CR-52 to CR-55 are small edits for the same pass; Q-bashassignsuggest-01 (CR-52) is not
    blocking.
- At the re-approval, P-01 sees:
  - the `IdParseError` exception of C001-REQ-0144;
  - the WebSearch error-block rule, with the kind `network_failure` for an error block without
    results, which the answer to Q-websearcherr-01 did not name;
  - the three Bash exclusions that the fix pass added to C001-REQ-0749 without a question (CR-52),
    next to the D-012 deferral;
  - the blocking lock wait of D-011, which bounds the wait but does not make writers take turns;
  - relative Read and Edit patterns matched under either form of the primary working directory
    (C001-IF-011 §8, as built), the refinement made under CR-47.
- Still open from earlier reviews and outside this set: CR-36 (scenario part), CR-37 to CR-41 and
  parts (a) and (b) of CR-42, all minor. CR-9, CR-19, CR-20 and CR-22 have not been re-reviewed
  since 2026-11-28.

## Revision re-review — C001-T-100 (2026-11-29)

**Scope.** This is a focused re-review of the 10-spec revision of C001-T-100 (Gate log
2026-11-29, "Revise"). It covers the IDs the revision added or changed and the IDs linked to them,
nothing else. The set is in the frontmatter. It comprises:
- the new requirements C001-REQ-0239, 0240, 0325, 0326, 0527 to 0530 and 0630 to 0634, with
  their AC and TS (C001-TS-02085 to 02091, 03050 to 03054, 0557 to 0564, 0672 to 0683, 0856 and
  1334);
- the amended requirements C001-REQ-0303, 0449, 0510 to 0513, 0520, 0522, 0523, 0608, 0609,
  0618, 0629 and 0834, and C001-NFR-004;
- the requirements, NFR and assumptions whose `[ASSUMPTION]` marker was removed under
  Q-assumptions-01: C001-REQ-0153, 0154, 0203, 0204, 0221, 0237, 0453, 0526, 0612, 0767, 0769
  to 0771, 0929 and 0930, C001-NFR-016, and C001-AS-01 to C001-AS-04;
- the adjusted scenarios and notes: C001-TS-0519, 0636, 0661, 0664 and 0665; the notes under
  C001-TS-03005 and C001-TS-1332; the titles of C001-AC-0512.1, 0522.1 and 0834.1; and the
  scenarios whose `@assumption` tag was removed (checked for the tag only);
- C001-DOD-002, 003, 005, 006 and 037, plus C001-DOD-018 and 031 through C001-NFR-004 and
  C001-NFR-016;
- interfaces:
  - C001-IF-001 §2, §11 and §13;
  - C001-IF-004 "Terminal input", "Terminal state" and "Exit codes";
  - C001-IF-007 `env`;
  - C001-IF-010;
  - C001-IF-011 §6 and §10;
  - C001-IF-012 §2, §9 and §10;
  - C001-IF-014 §1, §2 and §7;
  - errors.md ERR-CFG-009, ERR-CFG-021, ERR-TOOL-001, ERR-TOOL-012 and ERR-TOOL-020;
- architecture C001-COMP-002, 004, 005, 006, 012, 013 and 015, the §6 table, §6.1 and §6.2;
  C001-CON-16 and C001-CON-19;
- the glossary entries "Final directory" and "Git Bash path option", 00-index and 70-dod.

Not in the set:
- the 20-plan task files that cite these IDs, which belong to the G3 re-approval;
- the earlier findings CR-9, CR-19, CR-20 and CR-22, whose IDs the revision does not touch.

P-01's decisions taken as final:
- questions-log Rounds 11 to 13: Q-bashcwdnone-01, Q-webfetchcharset-02, Q-proxyscheme-03,
  Q-macoscase-01, Q-wslalias-01, Q-assumptions-01, Q-proxyreload-01 and Q-bashcwdbad-01;
- the 20-plan answers they build on: Q-bashcwd-01, Q-webfetchbody-01, Q-webfetchcharset-01,
  Q-proxyscheme-01, Q-proxyscheme-02 and Q-mintty-01.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 47 errors, 0 warnings, 0 info.
  - All 47 are TR-06 (13 new requirements implemented by no task) or TR-08 (34 new scenarios
    mapped to no test case).
  - 20-plan is being re-mapped in parallel, so they are not reported as spec findings.
- `sdd trace 001`:
  - TR-01 to TR-05 at 100 % (73 US, 452 REQ, 452 AC with scenarios, 16 NFR, every REQ and NFR
    covered by a DoD item), with 930 TS;
  - "open items: 4". All four lie outside 10-spec, and `85-open-items.md` lists 0.
- `git diff HEAD` of `10-spec/` for the changed lines.

**Limitations.**
- The spec files were edited while this review ran.
  - A first search found 31 scenarios still tagged `@assumption`; at the end of the review none
    was left. The index TS column was also updated during the review.
  - Evidence lines below are those of the files at the end of the review, re-checked before
    writing.
- CR-25 rests on Git for Windows' default mount of `/tmp` on the user's temporary directory. The
  critic knows this fact but did not check it on a Windows runner in this review.
- Facts not checked against running software:
  - the Encoding Standard label facts of CR-24 (not run against `encoding_rs`);
  - the bash redirection order and errexit behaviour of CR-36 (not run in bash).
- Not re-read: the unchanged requirements of the touched capabilities, the research notes, and the
  20-plan ADRs, which are cited only as the spec cites them.

### Summary (this revision)
| blocker | major | minor |
|---|---|---|
| 0 | 5 | 8 |

- **Major:**
  - CR-24: the requirement and the interface decode a `replacement` label (for example
    `iso-2022-kr`) differently.
    - C001-REQ-0632, read literally, decodes it per the Encoding Standard.
    - C001-IF-012 §10 and C001-TS-0678 decode it as UTF-8.
    - Owner: spec writer.
  - CR-25: on Windows, a report in a Git Bash mount form such as `/tmp/...` counts as a bad
    report.
    - The test workspace W lies under `%TEMP%`, so it is affected.
    - Owner: architect, with the spec writer for C001-REQ-0525.
  - CR-26: no outcome is defined when the session's current directory no longer exists.
    - Under C001-REQ-0527 the Bash tool can stay stuck in a deleted directory.
    - Owner: P-01 (Q-bashcwdgone-01), then the spec writer, architect and test designer.
  - CR-27: the outcome for a report path that holds no regular file is defined only in
    C001-IF-012 §9.
    - It conflicts with a link-following reading of C001-REQ-0527.
    - No scenario tests the guard.
    - Owner: spec writer and test designer.
  - CR-28: the new metric parts of C001-NFR-004 (the `aws-lc-sys` ban, no process-wide
    provider) have no DoD evidence; C001-DOD-018 is unchanged. Owner: spec writer.
- **Minor:**
  - CR-29: C001-REQ-0634 cannot be observed at the system boundary.
  - CR-30: the body-cap wording.
  - CR-31: C001-REQ-0834 bundles two reloads, and C001-TS-0856 misses one check.
  - CR-32: the component and interface registries.
  - CR-33: C001-REQ-0449 outside a git repository.
  - CR-34: the size hint of C001-US-0502.
  - CR-35: the DoD preamble and the index counts.
  - CR-36: the Bash epilogue.

### Earlier findings touched by the revision
| Finding | Status after this revision | Evidence |
|---|---|---|
| CR-12 | resolved | Q-webfetch-01 is now confirmed by P-01: "Unspecified addresses (Q-loopback-01) and link-local addresses (Q-webfetch-01) confirmed by P-01, Q-assumptions-01 (10-spec Round 12)." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:153` |
| CR-13 | resolved for the items it lists | 0 markers ("Total: 0 (none)", `10-spec/85-open-items.md:12`); no "pending" and no backticked Acceptance field is left in a requirements file; the index REQ, AC and TS counts match `sdd trace 001`. The new stale counts are CR-35 |
| CR-14 | resolved | The CAP-07 overflow block is documented (`10-spec/00-index.md:85`). Every new TS ID lies inside its capability's block, with C001-TS-1334 in CAP-12's overflow |
| CR-21 | resolved | The statement of C001-REQ-0612 refuses "one of the two cloud metadata addresses `fd00:ec2::254` (in any IPv6 notation) and `100.100.100.200`" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:152`; P-01 answered Q-webfetch-02 in Round 10 |
| CR-23 | resolved | "Then starting the query fails with the configuration error ERR-CFG-004, whose option is "resume"" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:445`; CLI scenario C001-TS-1325 |
| CR-9, CR-19, CR-20, CR-22 | not re-reviewed | outside the revision set |

### Brief-specific checks
1. **C001-REQ-0834 applies proxy variables to the proxy rules only.** Consistent across the
   artifacts:
   - C001-REQ-0834 applies the re-read proxy variables "to the proxy rules of C001-IF-014 §2".
   - The `env` description of C001-IF-007 keeps "the whole environment of tool subprocesses and
     of the key helper, proxy variables included" as applied at query start.
   - C001-IF-014 §2, C001-IF-011 §10 item 4 and the consumer table of C001-IF-001 §11 say the
     same.
   - The scenario does not check the Bash side for a proxy variable: CR-31.
2. **C001-REQ-0527 against C001-REQ-0512 and C001-IF-012 §9 step 3.**
   - The no-report cases do not overlap with the report cases. The no-report cases are a missing
     file, a zero-byte file and a terminated process tree. C001-REQ-0512 explicitly lets
     C001-REQ-0527 decide first.
   - `cd sub && exit 0` gives no report (C001-TS-0519 row 3, C001-TS-0557).
   - Content that the command writes before `exit` is judged like any other report
     (C001-TS-0560).
   - Two cases are left open: a path that holds no regular file (CR-27) and a start directory
     that the command deleted (CR-26).
3. **Details the architect added.**
   - The 131 074-byte read limit is consistent: 131 072 bytes of path, one line feed, and one
     byte more.
     - Its only observable effect is a bad report.
     - Row 5 of C001-TS-0559 cannot tell the length limit from a missing directory, because both
       reset with the notice.
     - No finding: both branches give the same outcome.
   - No following of symbolic links, and a regular file only: CR-27.
   - `/usr/bin` as a bad report is right for `/usr/bin`, but the same rule also catches `/tmp/...`:
     CR-25.
   - A `replacement` label counted as unknown: CR-24.
4. **C001-REQ-0634 is reachable only at unit level:** CR-29.
5. **CLI exit code 3 in C001-TS-1334:** consistent with the interfaces.
   - C001-IF-004 gives code 3 for "an SDK error before or during a run: ... invalid
     configuration" (`10-spec/50-interfaces/oxigent-cli.md:277`).
   - ERR-CLI-003 writes `error: <Error Display> (<code>)`.
   - The ERR-CFG-021 row says "the CLI app reports it as ERR-CLI-003".
   - The Targets row of C001-T-100 still says "exits with the failed-run status". That is plan
     text for the planner to align, not a spec finding.
6. **Leftover `@assumption` tags:** none is left in any scenario at the end of the review. The
   70-dod.md preamble still describes them: CR-35.
7. **00-index counts:**
   - The TS column now sums to 930, which equals `sdd trace 001`.
   - Each capability's increase equals its number of new scenarios.
   - REQ and AC are 452.
   - CON and DOD still read 18 and 36: CR-35.
8. **C001-US-0502 with 11 requirements:** CR-34.
9. **P-01's decisions of Rounds 11 to 13:** no contradiction found.
   - Q-bashcwdnone-01 → C001-REQ-0527.
   - Q-webfetchcharset-02 → C001-REQ-0632 (with the gap of CR-24).
   - Q-proxyscheme-03 → C001-REQ-0239, 0240 and 0634, and C001-IF-014 §2.
   - Q-macoscase-01 → C001-IF-011 §6 and architecture §6.1.
   - Q-wslalias-01 → C001-REQ-0522 and 0523, C001-IF-012 §9 and C001-TS-0564.
   - Q-assumptions-01 → no marker left.
   - Q-proxyreload-01 → C001-REQ-0834.
   - Q-bashcwdbad-01 → C001-REQ-0512, C001-REQ-0513 and C001-TS-0559.

### CR-24 — A label that names the replacement encoding: the requirement decodes with it, the interface and the scenario decode as UTF-8
- **Severity:** major
- **Refs:** C001-REQ-0632, C001-AC-0632.1, C001-TS-0678, C001-IF-012
- **Evidence:**
  - "otherwise with the encoding that the `charset` parameter of the `Content-Type` header names in the WHATWG Encoding Standard, and otherwise as UTF-8" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:210`
  - "no `charset` parameter, or a label that the WHATWG Encoding Standard does not define, gives UTF-8" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:211`
  - "a label that the Encoding Standard maps to its `replacement` encoding counts as unknown;" — `10-spec/50-interfaces/builtin-tools.md:408-409`
  - "| a label that maps to the replacement encoding | text/plain; charset=iso-2022-kr  | 63 61 66 C3 A9  | "café"" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:835`
  - "UTF-8, BOM wins, no meta (Recommended) — matches the encoding_rs API checked by C001-T-003 (`Encoding::for_label`, UTF-8 fallback," — `10-spec/questions-log.md:325`
- **Why it matters:**
  - The Encoding Standard defines `iso-2022-kr`, `iso-2022-cn`, `hz-gb-2312` and `csiso2022kr`
    as labels.
    - They name its `replacement` encoding, which decodes a non-empty body to a single U+FFFD.
    - `Encoding::for_label` returns that encoding for them.
  - Read literally, C001-REQ-0632 gives one U+FFFD for row 4 of C001-TS-0678. So does the option
    text P-01 chose.
  - The interface and the scenario expect "café" for the same row. A tester working from the
    requirement fails a correct implementation, and the reverse.
  - The interface's rule is the better one: a page decoded to one character helps nobody. It
    refines Q-webfetchcharset-02, though, and P-01 sees that refinement only in the interface.
- **Suggested fix:**
  - Add to the statement of C001-REQ-0632: "a label that the standard maps to its replacement
    encoding counting as not defined".
  - Note in the rationale that this refines Q-webfetchcharset-02: the lookup runs without the
    replacement encoding.
  - Present the refinement to P-01 at the G2 re-approval.
- **Status:** open

### CR-25 — On Windows, a directory under a Git Bash mount point such as /tmp gives a bad report, and the test workspace lies under %TEMP%
- **Severity:** major
- **Refs:** C001-REQ-0525, C001-REQ-0510, C001-REQ-0512, C001-IF-012, C001-TS-0517
- **Evidence:**
  - "On Windows they must be UTF-8, a Git Bash form (`/c/dir`) is mapped to `C:\dir` (C001-REQ-0525), and the result must be an absolute Windows path (a Git Bash path outside a drive, such as `/usr/bin`, is not);" — `10-spec/50-interfaces/builtin-tools.md:227-229`
  - "THE Bash tool SHALL treat a directory written in Windows form (`C:\dir`) and the same directory written in Git Bash form (`/c/dir`) as one directory" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:272`
  - "`oxigent_status=$?; pwd -P >| "$OXIGENT_CWD_FILE" 2>/dev/null; exit "$oxigent_status"`" — `10-spec/50-interfaces/builtin-tools.md:194`
  - "`W` is a fresh temporary directory and the working directory of the query" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:16`
  - "On Windows, directories printed by `pwd` are compared per C001-REQ-0525" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:25-26`
- **Why it matters:**
  - Git Bash prints a directory in the form of its mount table.
    - Git for Windows mounts `/tmp` on the user's temporary directory. In
      `C:\Users\u\AppData\Local\Temp\x`, `pwd -P` therefore prints `/tmp/x`, not
      `/c/Users/u/AppData/Local/Temp/x`.
    - The Git installation itself prints as `/`, `/usr` and `/mingw64`.
  - Under step 3, such a report is a bad report: the directory resets and the notice is appended,
    whatever the command did.
  - The CAP-05 scenarios run on Windows with W under `%TEMP%`, as a "fresh temporary directory".
    - Every command there, `pwd` included, would end with "Shell cwd was reset to" W.
    - Carry-over (C001-TS-0517) would fail.
    - A user whose project lies under `%TEMP%` meets the same problem.
  - The comparison rule of the scenarios ("compared per C001-REQ-0525") has the same gap.
  - Verification: the mount fact comes from Git for Windows' default `/etc/fstab`. It was not
    checked on a runner here; C001-T-052 can check it with one command.
- **Suggested fix:**
  - On Windows, have the epilogue write the Windows form, for example with MSYS bash's `pwd -W`
    or with `cygpath -m "$(pwd -P)"`. Alternatively, map every Git Bash absolute path through the
    mount table.
  - Keep the bad-report rule for paths that still have no drive form.
  - Extend C001-REQ-0525 to every Git Bash form of the directory, mount points included, and
    extend the scenarios' comparison rule with it.
  - Add a `@windows-gitbash` row with W under `%TEMP%` to C001-TS-0517 or C001-TS-0559.
- **Status:** open

### CR-26 — No outcome when the session's current directory no longer exists; the Bash tool can stay in a deleted directory for the rest of the session
- **Severity:** major
- **Refs:** C001-REQ-0527, C001-REQ-0509, C001-US-0502, C001-IF-012, C001-TS-0561
- **Evidence:**
  - "IF a command leaves no directory report, its report file (C001-IF-012 §9) being missing or empty when the command's process has exited or the Bash tool having terminated the command's process tree (C001-REQ-0518), THEN THE Bash tool SHALL start the next command of the session in the directory in which that command started" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:134`
  - "or `pwd -P` printed nothing (bash does so when the final directory was deleted), so the epilogue left the file empty." — `10-spec/50-interfaces/builtin-tools.md:249-250`
  - "started in the session's current directory (C001-REQ-0501," — `10-spec/50-interfaces/builtin-tools.md:190`
  - "| fails to start                | the session's current directory W/sub was removed after the previous call | true" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:460`
  - Only the first command is covered: "n/a: a missing working directory fails the query start (C001-REQ-0147)" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:898`
- **Why it matters:**
  - Some commands delete the directory they run in, for example `make distclean` or
    `git checkout` run from `W/build`, or `rm -rf "$PWD"`.
    - Such a command leaves `pwd -P` empty, so it leaves no report.
    - The session then keeps the deleted directory (C001-REQ-0527).
    - Another process can also delete the directory, as C001-TS-0561 assumes.
  - The next command cannot start in that directory.
    - Its report file stays empty, which again counts as "no report", so the directory is kept.
    - Every later Bash call of the session fails the same way.
    - The model cannot `cd` out, because no command runs.
  - No requirement or interface line says what the call returns in that case. The "fails to
    start" row of C001-TS-0561 therefore rests on an undefined outcome.
  - P-01 decided the neighbouring cases but not this one:
    - Q-bashcwdnone-01: no report keeps the directory unchanged;
    - Q-bashcwdbad-01: a report that names a missing directory resets with the notice.
- **Suggested fix:**
  - Put Q-bashcwdgone-01 to P-01 (questions block of this review).
  - Then add a CAP-05 requirement with AC and TS. For example: IF the session's current directory
    does not exist when a Bash command starts, THEN THE Bash tool SHALL start it in the query's
    working directory and append the notice of C001-REQ-0513.
  - Mirror the rule in C001-IF-012 §9, and give the C001-TS-0561 row its outcome.
- **Status:** open

### CR-27 — A report path that holds no regular file: outcome only in the interface, at odds with a link-following reading of C001-REQ-0527, and no scenario for the guard
- **Severity:** major
- **Refs:** C001-REQ-0527, C001-REQ-0512, C001-AC-0512.1, C001-TS-0559, C001-IF-012
- **Evidence:**
  - "inspects that path without following a symbolic link." — `10-spec/50-interfaces/builtin-tools.md:215-216`
  - "Otherwise the runtime reads the file when it is a regular file, at most 131 074 bytes (one more than the longest directory report), so that a link, FIFO or device put in its place cannot block or flood the read." — `10-spec/50-interfaces/builtin-tools.md:222-224`
  - A bad report covers the case where "the path holds no regular file (a directory, a symbolic link, a FIFO) or the read fails" — `10-spec/50-interfaces/builtin-tools.md:231-232`
  - "its report file (C001-IF-012 §9) being missing or empty" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:134`
  - "or holds content that does not name an existing directory by an absolute path" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:118`
  - The rows of C001-TS-0559 are a relative path, a missing directory, a regular file, two line feeds, an over-long path and non-UTF-8 bytes (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:353-362`). No scenario puts a link, a FIFO or a directory at the report path.
- **Why it matters:**
  - A command can replace the runtime's file, for example with
    `rm "$OXIGENT_CWD_FILE"; mkfifo "$OXIGENT_CWD_FILE"` or with `ln -s`.
    - Opening a FIFO that has no writer blocks.
    - An implementation that simply opens and reads the path would hang the session task after
      the call, with no timeout.
    - The interface guards against this, but nothing tests the guard.
  - The requirements do not state the rule:
    - A symbolic link to an empty file is "empty" if the link is followed. C001-REQ-0527 then
      keeps the directory with no notice, while the interface gives a bad report, which resets
      with a notice.
    - A FIFO or a directory neither "holds content" nor is "missing or empty".
- **Suggested fix:**
  - State in C001-REQ-0512 that a report path holding anything other than a regular file, or a
    file that cannot be read, counts as content that names no directory.
  - State in C001-REQ-0527 that the file is inspected without following links.
  - Add rows to C001-TS-0559. Each row expects W with the notice and a call that ends within its
    timeout:
    - a symbolic link to a file that holds the absolute path of W/sub;
    - a FIFO (Unix);
    - a directory.
- **Status:** open

### CR-28 — The new parts of C001-NFR-004 have no DoD evidence
- **Severity:** major
- **Refs:** C001-NFR-004, C001-DOD-018, C001-CON-19
- **Evidence:**
  - "**Statement:** THE workspace SHALL resolve no TLS implementation other than rustls in the dependency graph of any of its crates, within the threshold." — `10-spec/30-nfr/nfr.md:59`
  - "and, while ring is the rustls crypto provider, of crates named `aws-lc-sys`; (b) number of calls in workspace sources that install a process-wide rustls `CryptoProvider`." — `10-spec/30-nfr/nfr.md:60`
  - "**Threshold:** 0 crates and 0 calls." — `10-spec/30-nfr/nfr.md:61`
  - "| C001-DOD-018 | The CI dependency check reports 0 crates named `openssl`, `openssl-sys` or `native-tls` in the resolved graph of every workspace crate for all targets and features | command-output | C001-NFR-004 |" — `10-spec/70-dod.md:67`
  - "the C001-NFR-004 check runs it" — `10-spec/60-architecture/constraints.md:20`
- **Why it matters:**
  - C001-DOD-018 is the only DoD evidence of C001-NFR-004.
    - It can pass with `aws-lc-sys` in the graph, and with a workspace crate that installs a
      process-wide provider.
    - The two constraints that C001-T-100 recorded from C001-ADR-001 are therefore never checked
      at the implementation gate.
  - The statement speaks of TLS implementations other than rustls.
    - `aws-lc-sys`, a rustls provider, is not one, and neither is a call that installs a
      process-wide provider.
    - Only the metric carries these two rules.
- **Suggested fix:**
  - Extend C001-DOD-018 to the full threshold:
    - 0 crates named `openssl`, `openssl-sys` or `native-tls`;
    - 0 crates named `aws-lc-sys` while ring is the provider;
    - 0 process-wide provider installs found by the source search.
  - Widen the statement of C001-NFR-004 to "no TLS implementation other than rustls and no second
    or process-wide rustls provider", or move the provider rules to a second NFR.
- **Status:** open

### CR-29 — C001-REQ-0634 describes a call outcome that no run can reach, and its scenario tests an internal function
- **Severity:** minor
- **Refs:** C001-REQ-0634, C001-AC-0634.1, C001-TS-0682, C001-TS-0683
- **Evidence:**
  - "THEN THE WebFetch tool SHALL fail the call with the proxy-value configuration error of C001-IF-014 §2 that names the variable without its value, without a connection attempt." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:252`
  - "When the WebFetch page-request path selects the proxy for a page request to "<scheme>://docs.example.test/page" with the proxy opt-in, through the proxy rule function of C001-IF-014 §2" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1050`
  - "Unit-level check: an end-to-end run cannot reach this path." — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1061`
- **Why it matters:**
  - An observer outside the system cannot decide pass or fail (R2): C001-REQ-0239 and
    C001-REQ-0240 end the query or the turn first.
  - How "fail the call" would show is left undefined: as an error tool result, or as a query
    error.
  - C001-TS-0682 binds the test to the name and shape of an internal function. A refactoring that
    keeps the behaviour still breaks the scenario.
  - The guarantee that matters end to end is that no page request goes through a proxy whose
    value fails the check. C001-TS-0683 shows that, but the requirement does not state it.
- **Suggested fix:**
  - Restate C001-REQ-0634 as the observable guarantee, for example: "WHERE the application gives
    the WebFetch proxy opt-in, THE WebFetch tool SHALL send no page request through a proxy whose
    variable fails the proxy value check of C001-IF-014 §2". C001-TS-0683 verifies it.
  - Keep the shared-function check of Q-proxyscheme-02 in case 3 of C001-IF-014 §2 "Where it
    runs", and as a unit test in the test plan.
- **Status:** open

### CR-30 — The body-cap requirements leave three points to the interface
- **Severity:** minor
- **Refs:** C001-REQ-0630, C001-REQ-0631, C001-REQ-0617, C001-REQ-0618, C001-TS-0675, C001-IF-012
- **Evidence:**
  - "IF the body of the response to a page request is larger than 10 485 760 bytes, whether the page request connects directly or through a proxy, THEN THE WebFetch tool SHALL return an error result of kind `too_large`" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:119`
  - "SHALL close the connection of that page request after reading at most 10 485 760 bytes of the body" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:127`
  - "a body without `Content-Length` (chunked, or ended by closing the connection) stops being read at byte 10 485 761." — `10-spec/50-interfaces/builtin-tools.md:394-395`
  - "a `Content-Length` above 10 485 760 is refused when the headers arrive, after the status check and the media-type check on the headers" — `10-spec/50-interfaces/builtin-tools.md:392-393`
  - "Scenario Outline: C001-TS-0675 — With a Content-Length above the cap, <check> decides first" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:348`
  - "counted after chunked transfer decoding" — `10-spec/50-interfaces/builtin-tools.md:388`
- **Why it matters:**
  - **Precedence.** Take a 404 or `image/png` response with a 20 MiB `Content-Length`.
    - It meets C001-REQ-0630 (`too_large`) and also C001-REQ-0617 or C001-REQ-0618.
    - Only the interface says which error wins, and C001-TS-0675 tests that order.
  - **Byte count.** The requirement promises that at most 10 485 760 bytes are read, while the
    interface reads byte 10 485 761 to detect the excess. Neither number can be observed, as the
    16 MiB margin of C001-TS-0676 shows.
  - **Content codings.**
    - The cap counts bytes after transfer decoding.
    - Nothing says whether WebFetch accepts a `Content-Encoding` such as gzip, or whether the cap
      counts decoded bytes.
    - A small compressed body that the client decodes can break the memory bound that the cap
      exists for.
- **Suggested fix:**
  - State the precedence in C001-REQ-0630: the cap applies after the status and media-type
    checks.
  - Reword C001-REQ-0631 to "stop reading once more than 10 485 760 bytes have arrived".
  - State in C001-IF-012 §10 whether page requests accept content codings and, if they do, that
    the cap counts decoded bytes.
- **Status:** open

### CR-31 — C001-REQ-0834 bundles two reloads, and C001-TS-0856 does not check that the Bash environment keeps its proxy variables
- **Severity:** minor
- **Refs:** C001-REQ-0834, C001-AC-0834.1, C001-TS-0856, C001-IF-007
- **Evidence:**
  - "THE runtime SHALL apply the permission rules and additional directories of the loaded settings files, and the proxy variables `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, `http_proxy`, `https_proxy` and `no_proxy` of their `env` key to the proxy rules of C001-IF-014 §2, as these files are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
  - "When the model requests a Bash call "echo \"[$MARKER]\"" in turn 2" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:788`
  - "And the Bash tool result holds the standard output "[v1]"" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:791`
  - "and the whole environment of tool subprocesses and of the key helper, proxy variables included, stay as applied at query start" — `10-spec/50-interfaces/settings.schema.json:28`
- **Why it matters:**
  - Two outcomes that can fail independently share one SHALL (R1): the permission reload and the
    proxy reload.
    - C001-REQ-0240 depends on the second one only.
    - This is minor, not major: the trigger is the same, so is the priority (Could), and the
      scenarios are already separate.
  - Q-proxyreload-01 re-applies the proxy variables to the proxy rules only.
    - C001-TS-0856 shows that `MARKER` stays at v1.
    - An implementation that also re-applies `HTTP_PROXY` to the Bash environment still passes
      it.
- **Suggested fix:**
  - Split the proxy reload into its own requirement; C001-REQ-0240 then cites it.
  - Add to C001-TS-0856 a Bash call `echo "[$HTTP_PROXY]"` whose output is "[]".
- **Status:** open

### CR-32 — The component and interface registries do not list the new requirements
- **Severity:** minor
- **Refs:** C001-COMP-002, C001-COMP-004, C001-COMP-006, C001-COMP-012, C001-COMP-013, C001-IF-012, C001-IF-014
- **Evidence:**
  - The Realizes lists of C001-COMP-002 (`10-spec/60-architecture/architecture.md:57`), C001-COMP-004 (`:75`), C001-COMP-012 (`:147`) and C001-COMP-013 (`:156`) name none of C001-REQ-0239, 0240, 0325, 0326, 0527 to 0530 or 0630 to 0634. A search of architecture.md for these IDs finds none.
  - "reloads permission settings at turn start" — `10-spec/60-architecture/architecture.md:92`. This is C001-COMP-006, which realizes C001-REQ-0834, and C001-REQ-0834 now also reloads proxy variables.
  - The C001-IF-012 row of `10-spec/50-interfaces/README.md:23` lists C001-REQ-0527 to 0530 but not C001-REQ-0325, 0326 or 0630 to 0634. The C001-IF-014 row (`:25`) lacks C001-REQ-0634.
  - "SIGTERM and SIGCONT, 500 ms grace, SIGKILL" — `10-spec/60-architecture/architecture.md:251`
  - "SIGTERM to the group, 500 ms grace, SIGKILL to the group" — `10-spec/50-interfaces/builtin-tools.md:286`
- **Why it matters:**
  - The planner assigns tasks through components (C001-T-100 step 5). The G3 re-approval checks
    the re-mapping through the trace from requirement to component (D4).
  - The SIGCONT step exists in one place only, so an implementer of C001-IF-012 §9 leaves it out.
- **Suggested fix:**
  - Add the 13 requirements to the Realizes lists:
    - C001-REQ-0239 and 0240 to C001-COMP-002;
    - C001-REQ-0325 and 0326 to C001-COMP-004;
    - C001-REQ-0527 to 0530 to C001-COMP-012;
    - C001-REQ-0630 to 0634 to C001-COMP-013.
  - Extend the responsibility of C001-COMP-006 with the proxy reload.
  - Complete the two README rows.
  - Either add the SIGCONT step to C001-IF-012 §9 or drop it from §6.1.
- **Status:** open

### CR-33 — Grep outside a git repository has no scenario
- **Severity:** minor
- **Refs:** C001-REQ-0449, C001-AC-0449.1, C001-TS-0494
- **Evidence:**
  - "**Parity:** ripgrep applies `.gitignore` rules only inside a git repository by default; the Grep tool applies them outside a git repository too (C001-ADR-006)." — `10-spec/20-capabilities/CAP-04-file-and-search-tools/requirements.md:448`
  - "Given W is a git repository whose ".gitignore" holds the line "target/"" — `10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:1141`. This is the only scenario of C001-AC-0449.1.
- **Why it matters:**
  - The revision records a behaviour that differs from ripgrep's default and from the library
    default.
  - An implementation that keeps the default passes C001-TS-0494 and still breaks the recorded
    behaviour.
  - The parity note then documents something that no test shows.
- **Suggested fix:** Add a row or scenario to C001-AC-0449.1 in which W is not a git repository
  and its `.gitignore` excludes `target/`.
- **Status:** open

### CR-34 — C001-US-0502 grew to 11 requirements with size hint S
- **Severity:** minor
- **Refs:** C001-US-0502, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530
- **Evidence:**
  - "- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-05" — `10-spec/20-capabilities/CAP-05-bash-tool/stories.md:30`
  - "C001-REQ-0525, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530" — `10-spec/20-capabilities/CAP-05-bash-tool/stories.md:32`
- **Why it matters:**
  - The story is still one outcome, so INVEST holds for independence and value. "Small" no longer
    holds.
  - The story now carries the whole report-file mechanism:
    - creation of the file;
    - validation into three outcomes;
    - clean-up;
    - the exemption from the `env` inputs;
    - simultaneous commands.
  - For comparison, C001-US-0504 has three requirements and is sized M.
  - Size hints feed the plan estimates.
- **Suggested fix:** Raise the size hint to M, or move C001-REQ-0527 to C001-REQ-0530 into a story
  of their own ("report the final directory reliably").
- **Status:** open

### CR-35 — The DoD preamble and the index ID counts are not updated
- **Severity:** minor
- **Refs:** C001-DOD-031, C001-NFR-016, C001-CON-19, C001-DOD-037
- **Evidence:**
  - "Scenarios tagged `@assumption` check behaviour that a requirement marks with an assumption" — `10-spec/70-dod.md:16`
  - "follows the assumption Q-evalsample-01 that C001-NFR-016 marks" — `10-spec/70-dod.md:20`
  - "| CON | 18 |" — `10-spec/00-index.md:101`. C001-CON-19 is defined at `10-spec/60-architecture/constraints.md:20`.
  - "| DOD | 36 |" — `10-spec/00-index.md:111`. C001-DOD-037 is defined at `10-spec/70-dod.md:86`.
  - "the other counts at the critic fixes of spec step 7" — `10-spec/00-index.md:93`. The TS count (930) is the revision's.
- **Why it matters:**
  - No scenario carries the tag any more, and C001-NFR-016 no longer marks an assumption. The
    preamble still tells readers to expect scenarios that may change at G2.
  - The index is P-01's navigation for the G2 re-approval.
- **Suggested fix:**
  - Replace the preamble sentences with "the fatigue-guard choices were confirmed by P-01 in
    Q-assumptions-01".
  - Set CON to 19 and DOD to 37, and make the note say which counts date from the revision.
- **Status:** open

### CR-36 — The epilogue's error redirection comes too late, and inherited shell options can change the exit status
- **Severity:** minor
- **Refs:** C001-IF-012, C001-REQ-0527, C001-TS-0557
- **Evidence:**
  - "`oxigent_status=$?; pwd -P >| "$OXIGENT_CWD_FILE" 2>/dev/null; exit "$oxigent_status"`" — `10-spec/50-interfaces/builtin-tools.md:194`
  - "| unsets the report variable                  | cd sub && unset OXIGENT_CWD_FILE" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:418`
- **Why it matters:**
  - Bash performs redirections left to right.
    - `>| "$OXIGENT_CWD_FILE"` fails when the variable is unset, as in that row of C001-TS-0557,
      or when it points at a path that cannot be written.
    - Its error is written before `2>/dev/null` takes effect.
    - A line such as `bash: : No such file or directory` therefore lands in the tool result that
      the model reads.
  - `eval "$1"` runs in the same shell, so options the command set stay in force for the epilogue.
    - Under `set -e`, a failing `pwd -P` (deleted directory) or a failing redirection exits the
      shell with status 1 before `exit "$oxigent_status"` runs.
    - Under `set -u`, an unset variable has the same effect.
    - The call then reports exit code 1 for a command that succeeded.
- **Suggested fix:**
  - Write the epilogue as
    `oxigent_status=$?; set +eu; { pwd -P >| "$OXIGENT_CWD_FILE"; } 2>/dev/null; exit "$oxigent_status"`,
    or put `2>/dev/null` before the output redirection.
  - Add to the unset row of C001-TS-0557 that standard error holds no line from the epilogue.
- **Status:** partly resolved (fix verification 2026-11-29: the epilogue is fixed, the scenario
  part is open); unchanged at the 2026-12-02 re-review

### Rubric (revision set)
The rows apply to the reviewed set only. The plan and ideation-readiness rubrics do not apply to
this phase: TR-06 and TR-08 belong to 20-plan's re-mapping.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | pass |
| stories | S2 Value / outcome stated | pass |
| stories | S3 INVEST | CR-34 |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | pass |
| stories | S6 Traces to the ideation | pass |
| requirements | R1 Singular outcome | CR-31 |
| requirements | R2 Testable | CR-29 |
| requirements | R3 Unambiguous | CR-27, CR-30 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-26 |
| requirements | R7 Consistent | CR-24, CR-25 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | CR-28 |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | pass |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-27, CR-31, CR-33 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no domain entity or invariant changed; only two glossary entries |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed; the three report outcomes of C001-IF-012 §9 form a decision table, not a lifecycle |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | CR-32 |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | CR-28 |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-35 |

Notes on the rows marked pass:
- **S1, S2, S5, S6:** stories whose requirement lists grew keep their persona, value line,
  out-of-scope line and "Traces to" line: C001-US-0201, 0301, 0502, 0503, 0504 and 0601. Each
  new requirement traces to a question answer or an ADR in its rationale.
- **R4:**
  - unwanted-behaviour for the error cases: C001-REQ-0239, 0325, 0326, 0527, 0630, 0631, 0633
    and 0634;
  - event-driven: C001-REQ-0240, 0528, 0529 and 0632;
  - state-driven: C001-REQ-0530.
- **R5:**
  - The report file and `OXIGENT_CWD_FILE` in C001-REQ-0510 to 0513 and 0527 to 0530 count as
    interface, not design: the command can observe them (C001-IF-001 §11), and P-01 decided them
    (Q-bashcwd-01).
  - Library names (`encoding_rs`, html5ever, the `regex` crate) appear only in rationales and
    interfaces.
- **R8:** the Windows path mapping (CR-25) is a mapping gap, not an infeasible requirement.
- **R9:** each new requirement cites the question or ADR it records. C001-REQ-0634 records
  Q-proxyscheme-02; its form is CR-29.
- **R10:** sizes and times carry units: 10 485 760 bytes, 131 072 bytes, 1 s, 16 777 216 bytes.
- **R12:** each new priority follows the related requirement or story:
  - C001-REQ-0240 is Could, like C001-REQ-0834;
  - C001-REQ-0527 to 0530 are Should, like C001-US-0502;
  - C001-REQ-0630 and 0631 are Must, following C001-REQ-0609;
  - C001-REQ-0632 and 0633 are Should, following C001-REQ-0618;
  - C001-REQ-0634 is Should, like C001-REQ-0629;
  - C001-REQ-0325 and 0326 are Must, like C001-REQ-0303.
- **N1 to N4:** C001-NFR-004 stays Security / integrity. Its metric and threshold are counts, and
  the cargo-deny bans and the source search run on the CI Linux runner.
- **A2:** the values are concrete (byte sequences, sizes, labels). By design, the canary proxy URL
  is written out only in the test code.
- **A3:** C001-TS-0519 now mixes one C001-REQ-0511 row with two C001-REQ-0527 rows, as C001-T-100
  asked. Accepted: the outcome is the same, and C001-TS-0557 holds the C001-REQ-0527 cases on
  their own.
- **A5:** the new `n/a` cells give reasons, for example "n/a: decoding never fails; invalid
  sequences are C001-REQ-0633".
- **D3:**
  - ERR-CFG-021 is added, with `ConfigErrorKind::UnsupportedProxyValue`.
  - ERR-TOOL-001, ERR-TOOL-012 and ERR-TOOL-020 are updated.
  - The retry table of C001-IF-014 §7 has the proxy-value row.
- **D5:** C001-ADR-001 to C001-ADR-010 are cited. The superseding notes for C001-ADR-005 and for
  point 4 of C001-ADR-009 are architect follow-ups in 20-plan, outside this phase.
- **O1:**
  - C001-DOD-002, 003, 005 and 006 extend their ranges to 0240, 0326, 0530 and 0634.
  - C001-DOD-037 covers the unit-level Windows terminal checks.
  - TR-05 is at 100 %.

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-26, CR-33 |
| Consistency | CR-24, CR-25, CR-27, CR-35 |
| Testability | CR-29, CR-31 |
| Traceability | CR-28, CR-32, CR-34 |
| Ambiguity | CR-30 |
| Security (highest-risk areas) | CR-27, CR-30, CR-36 |

### G2 readiness after the revision
**Not ready as is.** No blocker is open, but five majors are.

Before the re-approval:
- fix CR-24, CR-27 and CR-28 (small edits);
- fix CR-25 (architect), after checking the mount fact on a Windows runner;
- P-01 answers Q-bashcwdgone-01 (CR-26; blocking for the re-approval), and the spec writer then
  adds the requirement.

The minors can be fixed in the same pass. CR-32 matters for the G3 re-mapping.

**Reviewed set of the 2026-11-28 re-review.** The frontmatter now holds this revision's set, so
the earlier set is reproduced here. The sentence "The reviewed set is in the frontmatter" in the
section below refers to this list: [C001-REQ-0207, C001-REQ-0223, C001-REQ-0515, C001-REQ-0612,
C001-REQ-0628, C001-REQ-0629, C001-REQ-0704, C001-REQ-0715, C001-REQ-0732, C001-REQ-0749,
C001-REQ-0757, C001-REQ-0758, C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771,
C001-REQ-0830, C001-REQ-0909, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930, C001-REQ-1002,
C001-REQ-1013, C001-REQ-1014, C001-REQ-1107, C001-REQ-1109, C001-REQ-1209, C001-REQ-1214,
C001-REQ-1216, C001-REQ-1220, C001-REQ-1228, C001-REQ-1232, C001-REQ-1236, C001-REQ-1242,
C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-REQ-1246, C001-REQ-1247, C001-AC-0223.1,
C001-AC-0612.1, C001-AC-0628.1, C001-AC-0629.1, C001-AC-0715.1, C001-AC-0768.1, C001-AC-0769.1,
C001-AC-0770.1, C001-AC-0771.1, C001-AC-0920.1, C001-AC-0929.1, C001-AC-0930.1, C001-AC-1209.1,
C001-AC-1214.1, C001-AC-1216.1, C001-AC-1220.1, C001-AC-1242.1, C001-AC-1243.1, C001-AC-1244.1,
C001-AC-1245.1, C001-AC-1246.1, C001-AC-1247.1, C001-TS-02083, C001-TS-0661, C001-TS-0662,
C001-TS-0663, C001-TS-0664, C001-TS-0665, C001-TS-0666, C001-TS-0667, C001-TS-0668,
C001-TS-0669, C001-TS-0792, C001-TS-0793, C001-TS-0794, C001-TS-0795, C001-TS-0796,
C001-TS-0797, C001-TS-0798, C001-TS-0939, C001-TS-0941, C001-TS-0942, C001-TS-0943,
C001-TS-0944, C001-TS-1136, C001-TS-1137, C001-TS-1294, C001-TS-1295, C001-TS-1301,
C001-TS-1304, C001-TS-1310, C001-TS-1311, C001-TS-1312, C001-TS-1313, C001-TS-1314,
C001-TS-1316, C001-TS-1317, C001-TS-1318, C001-TS-1319, C001-TS-1320, C001-TS-1321,
C001-TS-1322, C001-TS-1323, C001-NFR-006, C001-NFR-016, C001-DOD-006, C001-DOD-007,
C001-DOD-009, C001-DOD-012, C001-DOD-013, C001-DOD-020, C001-DOD-031, C001-IF-001, C001-IF-004,
C001-IF-010, C001-IF-011, C001-IF-012, C001-IF-014, C001-CON-05, C001-CON-16, C001-COMP-005,
C001-COMP-007, C001-COMP-013, C001-COMP-015, C001-US-0601, C001-US-0706, C001-US-0707,
C001-US-0903, C001-US-1203, C001-US-1204, C001-US-1205, C001-US-1206, C001-US-1207,
C001-US-1209]

### Fix verification (2026-11-29)

**Scope.** This sub-section verifies the fixes for CR-24 to CR-36 made in the critic fix pass of
spec step 7, and reviews the IDs that the fix pass added or changed and the IDs linked to them.
The IDs added for this verification are appended at the end of the frontmatter list, from
C001-REQ-0241 on; the earlier IDs of the list are unchanged. The set comprises:
- the new requirements C001-REQ-0241, 0531, 0635 and 0836, with C001-AC-0241.1, 0531.1, 0635.1
  and 0836.1 and their scenarios (C001-TS-02092 to 02094, 0566, 0568, 0684 to 0686, 0857, 0859
  and 0860), and the new story C001-US-0506;
- the amended requirements C001-REQ-0512, 0513, 0525, 0527, 0528, 0630 to 0632, 0634, 0834 and
  1239, C001-NFR-004, C001-DOD-018 and the 70-dod preamble;
- the new or changed scenarios C001-TS-04510, 0561, 0565, 0567, 0569, 0674, 0675, 0678, 07501,
  07502, 0856 and 0858;
- the linked IDs: C001-AC-0513.1, 0525.1, 0757.1 (with C001-REQ-0757) and 1239.1 (with
  C001-TS-1289 and 1290); C001-US-0205, 0502, 0601, 0807 and 1210; C001-DOD-002, 005, 006, 008
  and 012; C001-COMP-002, 004, 006, 012 and 013;
- interfaces: C001-IF-012 §9 and §10; C001-IF-014 §2 and §7; errors.md ERR-API-009, ERR-CFG-021,
  ERR-TOOL-009, ERR-TOOL-012 and ERR-TOOL-022; C001-IF-002 §1 and §6 and the C001-IF-003 `$defs`
  of the permission values (D-001); the C001-IF-012 and C001-IF-014 rows of the interface
  register;
- architecture §6.1, §6.2 and the Realizes lists; the 00-index counts.

P-01's answers of questions-log Rounds 14 to 16 are taken as final: Q-ctrlcinherit-01,
Q-apiredirect-01, Q-bashcwdgone-01, Q-permjson-01 (D-001) and Q-bashwdgone-01.

Not in the set:
- lint TR-06 for C001-REQ-0241, 0531, 0635 and 0836: the planner adds the `implements` entries in
  parallel;
- the earlier findings CR-9, CR-19, CR-20 and CR-22, which keep their last status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 4 errors, 0 warnings, 0 info. All four are TR-06 for
  C001-REQ-0241, 0531, 0635 and 0836. The 34 TR-08 errors of the revision review are gone.
- `sdd trace 001`:
  - TR-01 to TR-05 at 100 % (74 US, 456 REQ, 456 AC with scenarios, 16 NFR, every REQ and NFR
    covered by a DoD item);
  - TR-08 at 948 of 948, TR-06 at 452 of 456 (the four above);
  - "open items: 4". No marker is live in 10-spec: every marker text found there sits in
    backticks in questions-log.md.
- `sdd status`: 10-spec in-revision, one open defect (D-001).
- `git diff HEAD` of `10-spec/` for the changed lines.

**Limitations.**
- Not run:
  - the zsh `pwd` behaviour of CR-39, taken from zsh's source as the critic knows it;
  - MSYS bash's `pwd -W` and Git for Windows' `/tmp` mount. C001-IF-012 §9 has C001-T-052 verify
    `pwd -W`, and the second Given of C001-TS-0569 checks the mount on the runner.
- The JSON Schema was read, not validated by a tool; the signature sheet was read, not compiled.
- Not re-read: the unchanged requirements of the touched capabilities, the state machines and the
  20-plan files.

### Fix verification — status of CR-24 to CR-36
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-24 | major | resolved | The statement of C001-REQ-0632 now holds "a label that the standard maps to its `replacement` encoding counting as naming no encoding" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:219`). The rationale records "This refines Q-webfetchcharset-02, whose label lookup now runs without the replacement encoding, and is presented to P-01 at the G2 re-approval" (`:220`). C001-TS-0678 adds a `hz-gb-2312` row (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:897`) |
| CR-25 | major | resolved | "Windows (Git Bash): the same with `builtin pwd -W` in place of `builtin pwd -P`." (`10-spec/50-interfaces/builtin-tools.md:221`). C001-REQ-0525 covers the mount form (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:282`). The conventions put W under `%TEMP%` (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:25-28`), and C001-TS-0569 adds the case (`:991`). The runner checks stay with C001-T-052 (`builtin-tools.md:233-236`). A wording gap is left: CR-37 |
| CR-26 | major | resolved | Q-bashcwdgone-01 was answered "Reset with notice" (`10-spec/questions-log.md:446`). C001-REQ-0531 (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:153`); the start-directory check of C001-IF-012 §9 (`10-spec/50-interfaces/builtin-tools.md:195-207`); C001-TS-0566 and 0567. The C001-TS-0561 row is now "does not run its command" (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:549`). The working-directory case that the fix opened went to P-01 (Q-bashwdgone-01, Round 16). New: CR-38, CR-39 |
| CR-27 | major | resolved | C001-REQ-0512: "or holds anything other than a readable regular file whose content names an existing directory by an absolute path, a symbolic link, a directory and a FIFO included" (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:118`). C001-REQ-0527: "inspected without following a symbolic link" (`:145`). C001-TS-0565 puts a directory, three kinds of link and a FIFO at the report path, bounded by a 10 000 ms timeout (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:389-408`) |
| CR-28 | major | resolved | C001-NFR-004: "THE workspace SHALL hold no TLS implementation other than rustls, no second rustls crypto provider and no process-wide installation of a rustls crypto provider" (`10-spec/30-nfr/nfr.md:59`), with metric parts (a) to (c) and one CI check per part (`:60-65`). C001-DOD-018: "The three CI checks of C001-NFR-004 each report 0" (`10-spec/70-dod.md:66`) |
| CR-29 | minor | resolved | C001-REQ-0634: "THE WebFetch tool SHALL NOT send a page request to, or open a connection to, a proxy" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:261`), verified at the boundary by C001-TS-0683. C001-TS-0682 is tagged `@unit`, with the reason (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1137-1144`), and C001-DOD-006 counts `@unit` scenarios as unit tests (`10-spec/70-dod.md:54`) |
| CR-30 | minor | resolved | C001-REQ-0630: "not already refused for its HTTP status (C001-REQ-0617), its `Content-Type` header (C001-REQ-0618) or its content coding (C001-REQ-0635)" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:119`). C001-REQ-0631: "without reading further from it once the count has passed 10 485 760 bytes" (`:127`). C001-IF-012 §10 has "Content coding", "Counted bytes" and the order of checks (`10-spec/50-interfaces/builtin-tools.md:441-468`). The new C001-REQ-0635 lacks the same precedence clause: CR-42 |
| CR-31 | minor | resolved | C001-REQ-0834 keeps the permission reload only (`10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`); C001-REQ-0836 holds the proxy reload (`:310`). C001-TS-0857: "And the Bash tool result holds the standard output "[]"" (`10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:814`). A stale link to C001-REQ-0834 is left: CR-41 |
| CR-32 | minor | resolved | Realizes lists of C001-COMP-002 (`10-spec/60-architecture/architecture.md:57`), 004 (`:75`), 006 (`:93`, responsibility `:92`), 012 (`:147`) and 013 (`:156`); register rows of C001-IF-012 and C001-IF-014 (`10-spec/50-interfaces/README.md:23, 25`); "stop = SIGTERM, then SIGCONT, to the group" (`10-spec/50-interfaces/builtin-tools.md:340-341`) |
| CR-33 | minor | resolved | "Scenario: C001-TS-04510 — Outside a git repository the .gitignore rules still apply" (`10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:1148`), listed in the coverage row (`:1260`) |
| CR-34 | minor | resolved | C001-US-0502 now has "**Size hint:** M" (`10-spec/20-capabilities/CAP-05-bash-tool/stories.md:30`); the new C001-US-0506 holds C001-REQ-0527 to 0531 (`:66-74`) |
| CR-35 | minor | resolved | Preamble: "were confirmed by P-01 in Q-assumptions-01 (questions-log Round 12), so no scenario and no item rests on an assumption" (`10-spec/70-dod.md:16-18`). Index: "| CON | 19 |" and "| DOD | 37 |" (`10-spec/00-index.md:101, 111`); its REQ (456) and TS (948) counts equal `sdd trace 001` |
| CR-36 | minor | partly resolved | The epilogue is now `oxigent_status=$?; set +eu; { builtin pwd -P >| "$OXIGENT_CWD_FILE"; } 2>/dev/null; exit "$oxigent_status"` (`10-spec/50-interfaces/builtin-tools.md:219`), with its reasons (`:222-228`). Open: no scenario checks either property. The row "unsets the report variable" of C001-TS-0557 (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:462`) still checks only the directory and the notice (`:453-454`), and no scenario runs a command that leaves `set -e` or `set -u` in force. Owner: test designer |

### Fix verification — summary
Open in the reviewed set after this verification:

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 7 |

- CR-24 to CR-35 are resolved. CR-36 is partly resolved: its scenario part is open.
- New, all minor: CR-37 to CR-42.
- Owners:
  - spec writer: CR-37, CR-38, CR-40, CR-42, and CR-41 for C001-REQ-0528;
  - test designer: CR-36, CR-39, the AC split of CR-38, and CR-41 for the note under
    C001-TS-02090;
  - architect: the C001-IF-012 parts of CR-39 and CR-42.

### Fix verification — brief-specific checks
1. **The architect's two details in "Working directory gone too" match C001-REQ-0531.**
   - Current directory: "The session's current directory is left as it was, so the next Bash
     call runs the check again" (`10-spec/50-interfaces/builtin-tools.md:213-214`) matches "No
     command ran, so the start directory stays as selected, and every later Bash call fails the
     same way until the working directory exists again."
     (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:154`).
   - Report file: "A report file created for the call is removed (C001-REQ-0528)."
     (`builtin-tools.md:214-215`). The trigger of C001-REQ-0528, "WHEN a Bash call ends", covers
     this ending, and the row "does not run its command" of C001-TS-0561 tests it. The list of
     endings and the rationale of C001-REQ-0528 do not name it: CR-41.
   - No reset notice on the error result: the interface (`builtin-tools.md:212-213`), the
     rationale of C001-REQ-0531 and C001-TS-0568 agree.
2. **C001-IF-012 §9, other parts.**
   - The `pwd -W` epilogue, the link and FIFO handling and the start-directory check agree with
     C001-REQ-0512, 0513, 0525, 0527 and 0531.
   - A tool result carries the notice once (C001-REQ-0513 rationale; C001-TS-0567).
   - The mount-form wording of C001-REQ-0525 is CR-37. The bash-only assumption of the
     deleted-directory case is CR-39.
3. **C001-IF-012 §10.**
   - The check order (redirect, status, media type and coding, `Content-Length`;
     `builtin-tools.md:457-465`) matches the clause of C001-REQ-0630 and C001-TS-0675.
   - The cap counts the bytes received (`:453-456`), as the rationale of C001-REQ-0630 says.
   - A coded body is refused (`:441-446`) with the third text of ERR-TOOL-022, which
     C001-TS-0684 expects.
   - The precedence in C001-REQ-0635 itself is CR-42.
4. **C001-IF-014 §2 and §7, ERR-API-009.** Consistent with C001-REQ-0241 and its scenarios:
   - "A response with a status from 300 to 399 is an API error: it is not retried (§7), no
     request is sent to the `Location` URL" (`10-spec/50-interfaces/messages-api-usage.md:79-80`);
     the §7 row (`:159`);
   - ERR-API-009, whose text "Messages API answered HTTP <status> (redirect not followed); check
     the base URL" (`10-spec/50-interfaces/errors.md:96`) holds both strings C001-TS-02092
     expects;
   - the absent `api_error_status` follows C001-REQ-0225, and C001-TS-02093 expects the category
     `unknown`, as the row gives.
5. **D-001.** The spelling table of C001-IF-002 §6
   (`10-spec/50-interfaces/oxigent-protocol-api.md:539-548`), the C001-IF-003 `$defs`
   (`10-spec/50-interfaces/message.schema.json:20-90`) and C001-TS-07501 and 07502 agree. The
   schema's tool-name pattern matches the grammar of C001-IF-011 §2. Two points apply P-01's
   "snake_case everywhere" in a way worth one line at the G2 presentation; they are not findings:
   - the `mode` of a `set_mode` update keeps "acceptEdits", under the existing rule "permission
     modes keep the reference spelling (`acceptEdits`) because settings files share it"
     (`oxigent-protocol-api.md:22-23`); Q-permjson-01 did not list PermissionMode;
   - the rule field is `specifier`, the Rust field name, where the reference has `ruleContent`;
     the parity column records it (`:541`).
6. **Q-ctrlcinherit-01** is applied in architecture §6.1 (`10-spec/60-architecture/architecture.md:253`),
   §6.2 (`:342-343`), the rationale of C001-REQ-1239 and the harness note under C001-TS-1290.
   The statement of C001-REQ-1239 is CR-40.
7. **Rounds 14 to 16:** no contradiction with P-01's answers found.
   - Q-apiredirect-01 → C001-REQ-0241, C001-IF-014 §2 and §7, ERR-API-009.
   - Q-bashcwdgone-01 → C001-REQ-0531, C001-REQ-0513, C001-IF-012 §9.
   - Q-bashwdgone-01 → C001-REQ-0531, ERR-TOOL-009.
   - Q-permjson-01 → C001-IF-002 §6, C001-IF-003, C001-TS-07501 and 07502.
   - Q-ctrlcinherit-01 → as point 6.
8. **Index and DoD:** the index counts equal `sdd trace 001` (74 US, 456 REQ and AC, 948 TS). The
   ranges of C001-DOD-002, 005, 006 and 008 reach 0241, 0531, 0635 and 0836.

### CR-37 — C001-REQ-0525 treats a mount form of the shell's final directory as that directory, while C001-IF-012 §9 and its own rationale make a mount form in the report a bad report
- **Severity:** minor
- **Refs:** C001-REQ-0525, C001-AC-0525.1, C001-TS-0569, C001-IF-012
- **Evidence:**
  - "and the same directory shown by Git Bash under one of its own mount points (for example `/tmp/dir`) while it is the shell's current directory at the end of a command, as one directory when it applies C001-REQ-0510 to C001-REQ-0513." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:282`
  - "Report content that a command writes into the file itself is mapped only from the drive form: a mount form such as `/tmp/dir` or `/usr/bin` written there names no Windows directory and stays a bad report" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:283`
  - "or it is a Git Bash path without a drive letter, such as `/usr/bin` or `/tmp/w`, which only the shell's mount table could map (the epilogue never writes this form; only a command that writes the file itself can);" — `10-spec/50-interfaces/builtin-tools.md:281-283`
  - Row 3 of C001-TS-0569 writes "printf '/tmp/%s/sub' "${PWD##*/}" > "$OXIGENT_CWD_FILE"; exit 0" while the shell stays in W — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:1003`
- **Why it matters:**
  - Take W under `%TEMP%` and the command
    `cd sub && printf '%s' "$PWD" > "$OXIGENT_CWD_FILE" && exit 0`.
    - The report holds `/tmp/<name>/sub`: the mount form of the shell's current directory at the
      end of the command.
    - The statement makes it W/sub: inside, exit code 0, so it carries over without a notice.
    - The interface and the rationale make it a bad report: reset to W with the notice.
  - The runtime sees only the content. It cannot tell whether a path was the shell's current
    directory, so the qualifier of the statement cannot be decided at the boundary.
  - Row 3 of C001-TS-0569 does not reach the conflict, because its path is not the shell's
    directory.
  - Minor: the case needs a command that writes the report itself, and the rationale of the same
    entry states the rule.
- **Suggested fix:**
  - Restate the third form as what the runtime receives, for example "a final directory under one
    of Git Bash's mount points (for example `/tmp`), which the directory report gives in its
    Windows form".
  - State in C001-REQ-0512 that a mount form in the report names no directory, or add this case
    to C001-TS-0569 with the reset outcome.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-38 — C001-REQ-0531 bundles two outcomes under one SHALL
- **Severity:** minor
- **Refs:** C001-REQ-0531, C001-AC-0531.1, C001-TS-0566, C001-TS-0568
- **Evidence:**
  - "THEN THE Bash tool SHALL start that command in the working directory of the query when that working directory is an existing directory at that moment, and otherwise return, without running the command, an error result that carries the not-found error kind and names the working directory of the query." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:153`
  - "### C001-REQ-0531 — Start in the working directory when the start directory no longer exists, or return an error when that is gone too" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:151`
- **Why it matters:**
  - R1: the reset (Q-bashcwdgone-01) and the `not_found` error (Q-bashwdgone-01) have different
    conditions and outcomes and can fail independently. C001-TS-0566 and C001-TS-0568 already
    test them apart.
  - This is the pattern of CR-31, which the fix pass split. It is minor for the same reasons: one
    trigger, one priority, separate scenarios.
- **Suggested fix:** Split C001-REQ-0531 into the start in the working directory (with the notice
  of C001-REQ-0513) and the `not_found` error result when the working directory is gone too, each
  with its own AC; or record in the rationale why one statement is kept.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-39 — The deleted-directory row of C001-TS-0566 assumes bash, while C001-REQ-0507 also runs commands with zsh
- **Severity:** minor
- **Refs:** C001-TS-0566, C001-REQ-0531, C001-REQ-0507, C001-IF-012
- **Evidence:**
  - "the previous Bash command, started in W/sub, was "rm -rf \"$PWD\"" and exited with code 0, so it left no directory report (C001-REQ-0527)" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:505`
  - "Then the standard output in the tool result is W and the exit code is 0" and "And the tool result ends with "Shell cwd was reset to " followed by W" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:493-494`
  - "or `pwd` printed nothing (bash does so when the final directory was deleted), so the epilogue left the file empty." — `10-spec/50-interfaces/builtin-tools.md:299-300`
  - "THE Bash tool SHALL run commands with the shell named by the runtime process's `SHELL` environment variable when that shell is bash or zsh" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:75`
  - "It then leaves no directory report, so C001-REQ-0527 keeps the deleted directory" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:154`
- **Why it matters:**
  - zsh's `pwd` builtin, `-P` included, falls back to the logical `$PWD` when the physical lookup
    fails, and returns 0. Under zsh the epilogue therefore writes the deleted path, which is a bad
    report (C001-REQ-0512):
    - the deleting command's tool result gets the notice;
    - the next `pwd` starts in W through the report reset, without a notice.
  - The row expects the notice on the `pwd` call. On a Linux or macOS job whose `SHELL` is zsh
    (macOS's default login shell), it fails against a correct implementation.
  - The end state is the same either way: the next start is in W, and one notice is given.
  - Verification: zsh's behaviour is taken from its source as the critic knows it; it was not run
    in this review.
- **Suggested fix:**
  - Give the row the Given "SHELL names bash", or let the Then accept the notice on either call.
  - Add to C001-IF-012 §9 step 4 and to the rationale of C001-REQ-0531 that zsh reports the
    deleted path, which resets through C001-REQ-0512.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-40 — C001-REQ-1239 promises the interrupt without a condition while its rationale says it is not met on Windows when the parent ignores Ctrl+C
- **Severity:** minor
- **Refs:** C001-REQ-1239, C001-AC-1239.1, C001-TS-1289
- **Evidence:**
  - "WHILE a turn runs, WHEN the user sends an interrupt signal (Ctrl+C), THE CLI app SHALL interrupt the turn through the SDK so that the turn ends with its result recorded in the session." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:430`
  - "On Windows the requirement is not met when the parent process started the CLI app with Ctrl+C ignored; P-01 accepted that residual risk" — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:431`
  - "On Windows the harness starts oxigent with Ctrl+C handling enabled." — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:1562`
- **Why it matters:**
  - P-01's acceptance (Q-ctrlcinherit-01) is applied correctly in architecture §6.1, the parity
    notes and the harness note.
  - The statement still promises the interrupt in every setting. A tester who starts `oxigent`
    from Git Bash on Windows records a failure of a requirement that the spec itself declares
    unmet there (R7).
- **Suggested fix:** Put the condition in the statement, for example "WHILE a turn runs and the CLI
  app's process has Ctrl+C processing enabled, WHEN the user sends an interrupt signal (Ctrl+C),
  …", and keep the Windows case and Q-ctrlcinherit-01 in the rationale.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-41 — Two links still describe the state before the split of C001-REQ-0834 and before Round 16
- **Severity:** minor
- **Refs:** C001-TS-02090, C001-REQ-0240, C001-REQ-0836, C001-REQ-0528, C001-TS-0561
- **Evidence:**
  - "The reload re-applies the proxy variables of the `env` settings key (C001-REQ-0834 as amended under Q-proxyreload-01, questions-log Round 13)" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:349-350`
  - "WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as these files are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
  - "WHEN a Bash call ends, whether its command exited, timed out, was interrupted or cancelled, or failed to start, THE Bash tool SHALL remove the report file (C001-IF-012 §9) that it created for that call before it reports the call as ended." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:161`
  - "A start directory that no longer exists no longer makes a command fail to start (C001-REQ-0531)." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:162`
  - The C001-TS-0561 row "does not run its command" with the setup "the test removed the working directory W after the previous call" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:549`
- **Why it matters:**
  - The note under C001-TS-02090 sends the reader to a requirement that no longer holds the proxy
    reload. C001-REQ-0240 now depends on C001-REQ-0836.
  - The list of endings in C001-REQ-0528 and its rationale omit the call that C001-REQ-0531 ends
    without running the command when the working directory is gone too. C001-TS-0561 tests that
    ending under C001-AC-0528.1, and C001-IF-012 §9 removes its report file.
  - The trigger "WHEN a Bash call ends" still covers the ending, so this is wording only.
- **Suggested fix:**
  - Cite C001-REQ-0836 in the note under C001-TS-02090.
  - Add "or was not run (C001-REQ-0531)" to the list in C001-REQ-0528, and replace the rationale
    sentence with: a missing start directory starts the command in the working directory, a
    missing working directory ends the call without running it (C001-REQ-0531), and both remove
    the file.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-42 — C001-REQ-0635 leaves its precedence, and the Accept-Encoding rule that its AC tests, to the rationale
- **Severity:** minor
- **Refs:** C001-REQ-0635, C001-AC-0635.1, C001-TS-0675, C001-TS-0686, C001-REQ-0617, C001-IF-012
- **Evidence:**
  - "IF the response to a page request has a `Content-Encoding` header whose value, compared without regard to letter case and surrounding white space, is non-empty and other than `identity`, THEN THE WebFetch tool SHALL return an error result of kind `unsupported_media_type` that names the content coding, without sending the secondary request." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:210`
  - "IF a page request fails, is answered with a further same-host redirect after the call has followed 10 redirects (C001-REQ-0614), is answered with an HTTP status of 400 or above, or the secondary request fails, THEN THE WebFetch tool SHALL return an error result that names the failure and, when there is one, the HTTP status code." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:193`
  - "the header "Content-Encoding: gzip" | http_status (ERR-TOOL-021) naming the status code 404" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:364`
  - "#### C001-AC-0635.1 — A response with a Content-Encoding other than identity is refused as unsupported_media_type naming the coding, before its body is read and without a secondary request; page requests send no Accept-Encoding" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:810`
  - "Scenario Outline: C001-TS-0686 — A page request sends no Accept-Encoding header: <path>" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:847`
- **Why it matters:**
  - A 404 with `Content-Encoding: gzip` meets both statements, with different kinds. So does a
    same-host redirect whose body the server compressed, which C001-REQ-0614 follows.
    C001-REQ-0630 received the clause "not already refused for its HTTP status" for exactly this
    reason (CR-30); C001-REQ-0635 did not. Only the rationale and C001-IF-012 §10 give the order.
  - No requirement statement says that page requests send no `Accept-Encoding`, or that the coded
    body is refused before it is read. C001-AC-0635.1, C001-TS-0684 and C001-TS-0686 verify rules
    that only the rationale and the interface state.
  - Which text wins for a response refused for both its media type and its coding (`image/png`
    with gzip) is not stated either. Both give `unsupported_media_type`, with different texts.
- **Suggested fix:**
  - Add to the statement of C001-REQ-0635 "not already refused or followed for its HTTP status
    (C001-REQ-0614, C001-REQ-0615, C001-REQ-0617)" and "before reading any body byte".
  - State the absent `Accept-Encoding` header in a requirement statement (C001-REQ-0610 or a new
    one), or move C001-TS-0686 under the requirement that states it.
  - Name in C001-IF-012 §10 the text that wins when the media type and the coding both fail.
- **Status:** partly resolved at the 2026-12-02 re-review: the precedence over the HTTP status and
  the media type, and the text for a response refused for both (C001-TS-0687), are settled; the
  redirect clause and the `Accept-Encoding` statement are open (table of the 2026-12-02 section).

### Fix verification — rubric (fix set)
The rows apply to the IDs of this verification only. The plan and ideation-readiness rubrics do
not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | pass |
| stories | S2 Value / outcome stated | pass |
| stories | S3 INVEST | pass |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | pass |
| stories | S6 Traces to the ideation | pass |
| requirements | R1 Singular outcome | CR-38 |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-37, CR-41 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | pass |
| requirements | R7 Consistent | CR-37, CR-40, CR-42 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-39 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-36 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no domain entity or invariant changed; the D-001 JSON form is an interface of existing values |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S1 to S6:** C001-US-0506 names P-02, states its value ("no session stuck on a deleted or
  unknown directory"), is sized M for five requirements, has an out-of-scope line towards
  C001-US-0502 (and C001-US-0502 one towards it), and traces to C001-GOAL-03.
- **R2:** C001-REQ-0634 is now an observable guarantee (C001-TS-0683); C001-REQ-0241 is observed
  through the result text and the second server R of C001-TS-02092.
- **R4:** unwanted-behaviour for C001-REQ-0241, 0531 and 0635; event-driven for C001-REQ-0836;
  optional-feature with SHALL NOT for C001-REQ-0634.
- **R5:** `pwd -W`, `set +eu`, `O_NOFOLLOW` and `O_NONBLOCK` stay in C001-IF-012 §9; the
  requirements name observable outcomes only.
- **R6:** inputs, outputs and error cases of the four new requirements are in C001-IF-012 §9 and
  §10, C001-IF-014 §2 and §7 and errors.md.
- **R8:** `pwd -W` has the `cygpath -m` fallback and a runner check in C001-T-052; the open flags
  go through the safe `OpenOptionsExt::custom_flags` (C001-CON-16).
- **R9:** each new requirement cites a P-01 answer of Rounds 14 to 16 or a critic finding.
  C001-REQ-0635 is the architect's rule that CR-30 asked for, with a parity note, flagged for the
  G2 re-approval.
- **R10:** 10 485 760 bytes, 10 000 ms, HTTP 300 to 399.
- **R12:** C001-REQ-0241 is Must, like C001-REQ-0221 and 0224; C001-REQ-0531 is Should, like
  C001-US-0506; C001-REQ-0635 is Should, like C001-REQ-0618; C001-REQ-0836 is Could, like
  C001-REQ-0834, and C001-REQ-0240 follows it.
- **N1 to N5:** C001-NFR-004 stays Security / integrity, counts with threshold 0 for each part,
  three CI checks on the Linux runner, and C001-DOD-018 covers all three.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; each new scenario checks one behaviour; the new
  coverage cells give reasons.
- **D3:** ERR-API-009 (category `unknown`, no retry), the second text of ERR-TOOL-009, the third
  text of ERR-TOOL-022 and ERR-CFG-021 citing C001-REQ-0836; their texts match C001-TS-02092,
  C001-TS-0568 and C001-TS-0684.
- **D4:** C001-REQ-0241 and 0836 are in the Realizes list of C001-COMP-002, 0836 in that of
  C001-COMP-006, 0531 in that of C001-COMP-012 and 0635 in that of C001-COMP-013.
- **D5:** architecture §6.2 records the answers of Rounds 14 to 16 and the architect's choices of
  the fix pass (`10-spec/60-architecture/architecture.md:332-354`).
- **O1 to O3, X1:** see brief-specific check 8; C001-DOD-018 evidence is command output for three
  counts; the index stays navigation only.

### Fix verification — G2 readiness
**Ready for the re-approval as far as the revision set goes.** No blocker and no major is open
among CR-24 to CR-42.

- Before the re-approval: the planner's `implements` entries for C001-REQ-0241, 0531, 0635 and
  0836 (TR-06).
- The seven open minors (CR-36 partly, CR-37 to CR-42) are small edits. Fix them in the same pass
  or carry them into 20-plan; CR-39 matters for the macOS CI job.
- At the re-approval, P-01 sees:
  - the replacement-label refinement of Q-webfetchcharset-02 (C001-REQ-0632);
  - the refusal of content-coded page bodies, a parity difference (C001-REQ-0635);
  - the two spelling points of D-001 (brief-specific check 5).
- CR-9, CR-19, CR-20 and CR-22 were not re-reviewed. The 2026-11-28 re-review left CR-9 and CR-19
  open as majors.

## Re-review (spec step 7 re-run, 2026-11-28)

**Scope.** This is a focused re-review, not a full one. It covers:
- the fixes for CR-1 to CR-18;
- the new requirements C001-REQ-0628, 0629, 0768 to 0771, 0929, 0930 and 1243 to 1247, with
  their AC and TS;
- the revised requirements, interfaces, NFRs, DoD items, state machines, sequences and glossary
  entries that link to those IDs;
- the IDs that each earlier finding cites.

The reviewed set is in the frontmatter. P-01's answers taken into account are questions-log
Round 8 and Round 9, plus the four new fatigue-guard rows (Q-permupdate-01, Q-resumecwd-01,
Q-evalsample-01, Q-webfetch-01).

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-05 at 100 % (73 US, 438 REQ, 438 AC with scenarios, 16 NFR).
- Open items: 30. Of these, 26 are markers in 10-spec, all listed in `85-open-items.md`
  ("Total: 26"). The other 4 are the ideation assumptions A-1 to A-4
  (`00-ideation/ideation.md:180-183`). The generated list is therefore current.

**Limitations.**
- Read in full or for the changed parts:
  - requirements: the revised parts of CAP-06, CAP-07, CAP-09 and CAP-12, plus C001-REQ-0207,
    0223, 0515 and 0830, and the acceptance scenarios that are new or changed with them;
  - C001-IF-001: §4, §7, §9 (`TrustRequest`), §10 and §11;
  - C001-IF-004: in full;
  - C001-IF-011: §1 to §3, §6 and §8 to §10;
  - C001-IF-012 §10, C001-IF-014 §2 and C001-IF-010 §4;
  - the rows that changed in errors.md and in state-machines §3 to §5;
  - the resume sequence and the glossary entries of the new terms;
  - architecture §6.1 and §6.2, C001-NFR-006, C001-NFR-016, 70-dod, 00-index and the
    scope.md constraints.
- Not re-read: the stories (none changed, and TR-01 is at 100 %), unchanged capabilities and
  the research notes.
- The cloud-provider facts in CR-21 (the AWS and Alibaba Cloud metadata addresses) come from
  provider documentation known to the critic. They were not checked online in this review. The
  address-range arithmetic was checked.
- The `@oracle` method of C001-TS-1136 and C001-TS-1137 ("the project context the oracle
  records") was not checked against Claude Code's behaviour.
- Diagrams were not rendered. Signature sheets were read, not compiled.

## Summary
Findings still open after the re-review. Resolved findings are not counted.

| Severity | Count |
|---|---|
| blocker | 0 |
| major | 3 |
| minor | 6 |

- **Major:**
  - CR-9: reopened and raised from minor. The fix made the requirement and the interface
    disagree the other way round.
  - CR-19 (new): the escaping scenarios never reach a prompt.
  - CR-21 (new): cloud metadata endpoints outside the link-local ranges stay reachable.
- **Minor:**
  - CR-12, CR-13 and CR-14 are partly resolved.
  - CR-20, CR-22 and CR-23 are new.
- **First-review findings:** 14 resolved, 3 partly resolved, 1 open.

| Finding | Status | Short evidence |
|---|---|---|
| CR-1 | resolved | C001-REQ-1220 restated as the handler's answer; C001-TS-1319; Q-trustcli-01 confirmed in Round 8 |
| CR-2 | resolved | C001-REQ-1209 split; C001-REQ-1243 to 1245; Q-typeahead-02 answered; C001-TS-1294 now has `Bash(sleep *)`. The wording issue that remains is CR-20 |
| CR-3 | resolved | Narrowest-rule suggestions (C001-REQ-0768, IF-011 §9); the prompt shows the saved updates (C001-REQ-1246); C001-TS-1316, C001-TS-0794. The ambiguity that remains is CR-22 |
| CR-4 | resolved | C001-REQ-1242 widened to every value on standard error; C001-TS-1320, C001-TS-1321. Two of its older scenarios cannot reach a prompt (CR-19) |
| CR-5 | resolved | C001-REQ-0628, C001-REQ-0629, IF-012 §10, NFR-006 connection seam; Q-proxy-01 and Q-proxycli-01 answered |
| CR-6 | resolved | DOD-013 lists 18 requirements; new `@oracle` scenarios C001-TS-0939, 1136, 1137; the other parity rows reworded |
| CR-7 | resolved | C001-REQ-0769 to 0771, IF-011 §10, C001-TS-0795 to 0798; still an assumption (Q-permupdate-01) |
| CR-8 | resolved | C001-REQ-0929, C001-REQ-0930, IF-001 §10, ERR-DIAG-015; still an assumption (Q-resumecwd-01). What remains is CR-23 and a stale open item (CR-13) |
| CR-9 | **open**, now major | C001-REQ-0223 and C001-TS-02083 put the jitter above the cap; IF-001 §4 and architecture §6.2 keep it within the cap |
| CR-10 | resolved | C001-REQ-0830, state-machines §4 and IF-001 §9 depend on loaded files only |
| CR-11 | resolved | C001-CON-05 records the narrowing; the C001-DEC-006 note waits for the next ideation revision, as suggested |
| CR-12 | partly | Link-local addresses are now refused. The rest of the posture is a fatigue-guard assumption, not a P-01 answer. The new gap is CR-21 |
| CR-13 | partly | The earlier instances are fixed. New stale entries: index counts and "pending" ACs, 12 Acceptance fields in backticks, the open item of C001-REQ-0930 |
| CR-14 | partly | TS blocks documented; the CAP-07 block has one free ID left and no overflow block |
| CR-15 | resolved | Step 1a in C001-REQ-0715, state-machines §3, C001-TS-0792 |
| CR-16 | resolved | Q-pipedinput-01 answered "Keep as Could" |
| CR-17 | resolved | 20 scenarios, 3 runs, majority (C001-NFR-016, C001-DOD-031); still an assumption (Q-evalsample-01) |
| CR-18 | resolved | C001-REQ-0515 parity note reworded; C001-REQ-0207 names the helper's environment; IF-001 §11 table |

## Residual risks for gate G2
The spec accepts these risks, but P-01 has not answered them explicitly.

1. **WebFetch reaches private, unique-local and shared address space after approval**
   (Q-webfetch-01, set by the fatigue guard).
   - This covers RFC 1918 and fc00::/7, and also 100.64.0.0/10, which the spec does not name.
   - Approval includes a bare `WebFetch` allow rule and `bypassPermissions`, so no per-call view
     by the user is needed.
   - The range holds two cloud metadata endpoints:
     - AWS's IPv6 address `fd00:ec2::254`. The spec writer's note is correct: its first byte
       0xfd lies in fc00::/7 (fc00:: to fdff:…), not in fe80::/10, and C001-TS-0669 asserts that
       `[fd00::5]` stays reachable.
     - Alibaba Cloud's `100.100.100.200`, in 100.64.0.0/10.
   - Exposure needs an instance that answers a GET without headers.
   - NAT64 is already recorded as a residual risk (`architecture.md:249`).
   - See CR-21 and the question Q-webfetch-02.
2. **Terminal state set by result text that is not escaped.**
   - `architecture.md:247` records this residual risk: "result text on standard output is
     written unchanged as data for scripts (C001-REQ-1208), so terminal state it sets in an
     interactive session can still affect later output".
   - In the `text` format at a terminal, model-steered result text could, for example, leave
     concealed or same-colour text that hides the next turn's approval prompt on standard error.
   - The architect can close this without P-01, for example by resetting terminal attributes
     before each prompt when standard error is a terminal (C001-IF-004).
3. **Callback permission updates persist** (Q-permupdate-01).
   - Updates with destination `user`, `local` or `project` can remove or replace deny rules of
     the user settings file and of the saved-permission file, for good.
   - A `SetMode` update with a file destination saves `permissions.defaultMode`.
   - Callbacks are trusted application code, and the CLI app never suggests these kinds
     (`50-interfaces/permission-rules.md:222`).
4. **Changed input is checked against deny rules only** (Q-updatedinput-01). A callback can
   redirect a call to a protected path or past an ask rule
   (`20-capabilities/CAP-07-permissions/requirements.md:459`).
5. **Resume from another directory** (Q-resumecwd-01).
   - The session runs with the recorded directory's settings, trust state and saved permissions.
   - The query's `cwd`, or the CLI app's working-directory flag, only produces a warning.
   - A session whose recorded directory was removed cannot be resumed (CR-23).
6. **Evaluation sample of C001-NFR-016** (Q-evalsample-01): 20 scenarios, 3 runs, majority.
7. **Feasibility not yet verified: the terminal input-buffer flush on Windows** through a safe API
   (C001-CON-16; ADR candidate 10, `architecture.md:299-300`). If 20-plan finds no vetted safe
   wrapper, the partial-line discard of C001-REQ-1244 (C001-TS-1312) needs another mechanism or
   a waiver.
8. **Eleven technical defaults and four ideation assumptions** for P-01 to accept or change
   (`85-open-items.md`).
   - Defaults: Q-imageinput-01, Q-credempty-01, Q-retryafter-01, Q-closetwice-01,
     Q-allowlarge-01, Q-gitbashpath-01, Q-loopback-01, Q-webmedia-01, Q-baseurl-01,
     Q-baseurl-02 and Q-envname-01.
   - Ideation assumptions: C001-AS-01 to C001-AS-04.

Not residual, because P-01 answered them:
- the WebFetch proxy opt-in with its weaker check (Round 8);
- the CLI environment variable for it, where any non-empty value gives the opt-in (Round 9);
- discarding typed-ahead input at prompts (Round 8);
- the no-terminal trust answer (Round 8);
- piped input kept as Could (Round 8).

## Findings

### CR-1 — REQ-1220 prescribes the rejected trust mechanism of Q-trustcli-01 and contradicts C001-IF-004
- **Severity:** major
- **Refs:** C001-REQ-1220, C001-IF-004, C001-AC-1220.1, C001-REQ-0825
- **Evidence:**
  - "THEN THE CLI app SHALL supply the trust decision "not trusted" for that session without recording it." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:199`
  - "The decision is passed as the trust option of C001-REQ-0829, so the trust handler is not called (C001-REQ-0830)." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:200`
  - "The handler, rather than `trust_decision(false)`, carries the no-terminal decision because a trust option decides before the trust record (C001-REQ-0825): a folder the user trusted earlier stays trusted in unattended runs." — `10-spec/50-interfaces/oxigent-cli.md:90-92`
  - "Trust handler answers DoNotTrust (recorded trust kept in unattended runs; REQ-1220 rationale wording fixed)" — `10-spec/questions-log.md:211`
  - Every scenario of C001-AC-1220.1 starts from "no trust record exists" (for example `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:594`). `10-spec/85-open-items.md` lists no Q-trustcli-01 marker.
- **Why it matters:**
  - An implementer who follows the requirement passes the trust option. Under C001-REQ-0825 that
    option overrides the trust record. A folder the user trusted would then lose its allow rules,
    `env` and `apiKeyHelper` in every script or CI run, which is the opposite of the Q-trustcli-01
    resolution.
  - The condition "for which no trust record exists" requires the CLI app to read the record.
    C001-DEC-004 and C001-NFR-013 exclude that.
  - No scenario tells the two mechanisms apart.
  - Without an assumption marker, this fatigue-guard choice escapes the G2 review of assumptions.
- **Suggested fix:**
  - Restate C001-REQ-1220 as "IF no terminal is attached when the runtime calls the CLI app's trust
    handler, THEN THE CLI app SHALL answer do not trust".
  - Align the rationale with C001-IF-004 and add `[ASSUMPTION: Q-trustcli-01]`.
  - Add a scenario to C001-AC-1220.1: the trust record holds the folder and no terminal is attached;
    the allow rule applies, with no trust question and no withheld-key warning.
- **Status:** resolved (re-review).
  - The statement now reads "IF no terminal is attached when the runtime calls the CLI app's
    trust handler, THEN THE CLI app SHALL answer do not trust." —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:218`.
  - The scenario "Scenario: C001-TS-1319 — A folder trusted earlier keeps its sensitive keys in
    an unattended run" tells the two mechanisms apart —
    `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:691`.
  - No marker is needed: P-01 confirmed the choice, "- **Answer:** Handler answers no
    (Recommended)" — `10-spec/questions-log.md:237`.

### CR-2 — Lines typed ahead and terminal prompts read the same terminal; routing is undefined
- **Severity:** major
- **Refs:** C001-REQ-1209, C001-REQ-1214, C001-AC-1209.1, C001-TS-1294, C001-IF-004
- **Evidence:**
  - "and in which a line entered while a turn runs is sent, in entry order, after that turn has ended." This is followed by the Q-typeahead-01 assumption marker. — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:107`
  - "then reads one line from the terminal: `y` → `PermissionDecision::allow()`; `a` →" — `10-spec/50-interfaces/oxigent-cli.md:76`
  - "Given a line-based conversation with a terminal whose first turn "Q1" runs a Bash call "sleep 2"" and "When the user enters "Q2" and then "Q3" while that Bash call runs" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:313-314`
  - The read-only command set holds no `sleep`: "| `echo`, `printf`, `pwd`, `true`, `false`, `test`, `[`, `which`, `type`, `whoami`, `id`, `uname` | none | — |" — `10-spec/50-interfaces/permission-rules.md:128`
- **Why it matters:**
  - The shared CLI test setup has no allow rule, mode `default` and a terminal attached. Under it,
    "sleep 2" reaches the ask outcome and the approval prompt reads the next terminal line. "Q2"
    therefore becomes the answer (a deny), not a later turn, and C001-TS-1294 cannot pass as written.
  - In the other direction, a line typed just before a prompt appears ("a" or "y") is taken as an
    approval, including allow always.
  - C001-REQ-1209 also bundles two behaviours that can fail independently: starting a conversation,
    and queueing lines typed ahead. Only the second rests on the assumption.
  - The fatigue guard settled type-ahead, but it decides a safety-relevant interaction, so it is
    P-01's call.
- **Suggested fix:**
  - Split C001-REQ-1209 into conversation start and type-ahead.
  - Add a requirement that decides routing while a prompt waits. For example, typed-ahead input is
    discarded when an approval or trust prompt appears, and a prompt answer is never queued as a
    message. Alternatively, drop type-ahead.
  - Put Q-typeahead-02 to P-01.
  - Make C001-TS-1294 consistent: either add the allow rule `Bash(sleep *)` or use a read-only
    command.
- **Status:** resolved (re-review).
  - C001-REQ-1209 now covers only the start of the conversation: "THE CLI app SHALL start a
    line-based conversation in which each line the user enters at the input prompt is sent as
    the next user message of one session." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:110`.
  - Type-ahead and routing are now separate requirements:
    - C001-REQ-1243 (`:150`).
    - C001-REQ-1244: "THE CLI app SHALL discard all terminal input entered before the prompt was
      shown, including typed-ahead lines that wait to be sent." (`:236`).
    - C001-REQ-1245: "THE CLI app SHALL NOT send a line read as the answer to an approval or
      trust prompt as a user message." (`:244`).
  - The routing table is in C001-IF-004 (`10-spec/50-interfaces/oxigent-cli.md:83-100`).
  - P-01 answered: "- **Answer:** Discard at prompts (Recommended)" — `10-spec/questions-log.md:203`.
  - C001-TS-1294 now holds "started with the allowed-tools flag "Bash(sleep *)"" —
    `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:408`.
  - The conflict that remains in the statements is CR-20.

### CR-3 — "Allow always" saves updates the user never sees, and read suggestions widen the working directories for good
- **Severity:** major
- **Refs:** C001-REQ-1214, C001-REQ-1216, C001-REQ-0749, C001-IF-011, C001-IF-004
- **Evidence:**
  - "| Read, Glob, Grep outside the working directories | `AddDirectories { [<parent directory of the target>] }` |" — `10-spec/50-interfaces/permission-rules.md:210`
  - "The CLI app's "allow always" sends these back with destination `Local` (C001-REQ-1216)." — `10-spec/50-interfaces/permission-rules.md:214`
  - "it writes to standard error the tool name, the tool input as indented JSON, and the prompt" and "`Allow? [y] once, [n] deny, [a] always:`" — `10-spec/50-interfaces/oxigent-cli.md:74-75`
  - "the directories of the applied `permissions.additionalDirectories` settings key and the directories added by permission updates." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:341`
  - "a component is one of the directory names `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`," — `10-spec/50-interfaces/permission-rules.md:143`. The protected list has no `.ssh`.
- **Why it matters:**
  - Answering `a` to a Read of `~/.ssh/known_hosts` saves `~/.ssh` as a working directory of the
    project, for every later session. Answering `a` to a Read of `~/notes.txt` saves the whole home
    directory.
  - From then on, inside that directory:
    - reads run without a prompt (C001-REQ-0740);
    - read-only Bash commands with path operands there are approved (C001-REQ-0734);
    - the Bash working directory carries over there (C001-REQ-0510);
    - in `acceptEdits`, writes such as `~/.ssh/authorized_keys` are approved (C001-REQ-0704),
      because `.ssh` is not protected.
  - The prompt shows none of this. The user's consent ("allow and not be asked again",
    C001-US-1204) covers far more than the call on screen.
- **Suggested fix:**
  - Require the approval prompt to show each update that allow always will save, escaped per
    C001-REQ-1242.
  - Make the Read, Glob and Grep suggestion the narrowest rule that approves the call
    (`Read(//<absolute path>)`) instead of `AddDirectories`.
  - Add a scenario to C001-AC-1216.1.
- **Status:** resolved (re-review).
  - C001-REQ-0768: "THE permission engine SHALL limit the suggestion to an allow rule for the
    call's target path, the search path for Glob and Grep, without adding a working directory." —
    `10-spec/20-capabilities/CAP-07-permissions/requirements.md:433`.
  - C001-REQ-1246: "WHEN the CLI app offers allow always in an approval prompt, THE CLI app SHALL
    show in that prompt each permission update that allow always would save, with its kind and
    the rules, permission mode or directories it carries." —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:184`.
  - "**Never suggested:** `AddDirectories`, `RemoveDirectories`, `ReplaceRules`, `RemoveRules`
    and" — `10-spec/50-interfaces/permission-rules.md:222`.
  - Scenarios: C001-TS-1316 (`10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:511`) and
    C001-TS-0794 (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1188`).
  - The ambiguity that remains for directory rules is CR-22.

### CR-4 — Prompt escaping misses untrusted text printed right before the prompts
- **Severity:** major. The brief listed this as a known small item; the warnings path below makes it major.
- **Refs:** C001-REQ-1242, C001-REQ-1232, C001-REQ-0817, C001-AC-1242.1
- **Evidence:**
  - "that occurs in a tool name, a tool input or a folder path shown in an approval or trust prompt as a visible escape sequence instead of the character itself." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:209`
  - "| ERR-DIAG-001 | `settings.invalid_entry`: entry of wrong type or unparseable rule in a file | `<file>: skipped <key>: <reason>` |" — `10-spec/50-interfaces/errors.md:115`
  - "`rule <rule> ignored: it can never match`" — `10-spec/50-interfaces/errors.md:120`
  - "diagnostics at level `Warning` and above: `warning: <message>`;" — `10-spec/50-interfaces/oxigent-cli.md:134`
  - "2 settings layers loaded; 3 trust decided (option, record, handler)" — `10-spec/60-architecture/architecture.md:192`
  - "Given the CLI app's terminal permission handler (C001-IF-004) writing to a captured pseudo-terminal" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:655`
- **Why it matters:**
  - While settings load, the CLI app writes key names and rule texts from an untrusted, cloned
    `.claude/settings.json` raw to standard error as warnings, just before the trust question.
  - Terminal control sequences in those warnings can redraw or fake the trust prompt. That is the
    spoofing the threat model says C001-REQ-1242 prevents (architecture.md §6.1, asset "The user's
    approval decision").
  - The tool-name clause, on the other hand, has no real input in the CLI app. A call to an
    unavailable tool ends before the permission engine (C001-REQ-0316), so only built-in names
    reach the prompt. This is why C001-TS-1302 has to inject a fake request into the handler.
- **Suggested fix:**
  - Widen C001-REQ-1242 to every text the CLI app writes to standard error that comes from files,
    the model or the network: warnings, informational messages and error-result lines.
  - Alternatively, require diagnostics to escape the values they insert.
  - State that the tool-name clause guards future custom tools.
  - Add a C001-AC-1242.1 scenario with a settings key that holds ESC.
- **Status:** resolved (re-review).
  - The statement now covers "a tool name, tool input, folder path or permission update in a
    prompt, the text of a diagnostic, informational message or error, or the result text or
    errors of a turn result" — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:228`.
  - The rationale adds "the tool-name clause guards custom tools of later releases" (`:229`).
  - The escaping table is in C001-IF-004 (`10-spec/50-interfaces/oxigent-cli.md:145-172`).
  - New scenarios, in `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md`:
    - "Scenario: C001-TS-1320 — A settings key name holding ESC is escaped in the
      skipped-entry warning" (`:755`);
    - "Scenario: C001-TS-1321 — An error report on standard error is escaped while the json
      record keeps the raw text" (`:765`).
  - Two older scenarios of C001-AC-1242.1 never reach a prompt (CR-19).

### CR-5 — WebFetch's proxy behaviour is undefined, and address pinning and the NFR-006 method depend on it
- **Severity:** major
- **Refs:** C001-REQ-0612, C001-NFR-006, C001-IF-014, C001-IF-012
- **Evidence:**
  - "The page request connects only to the addresses checked, so a second name lookup cannot bypass the check." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:133`
  - "Proxy variables `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY` are honoured. No other host is" — `10-spec/50-interfaces/messages-api-usage.md:31`. This covers the model layer only; C001-IF-012 §10 says nothing about proxies.
  - "`HTTP_PROXY` and `HTTPS_PROXY` point to a recording proxy that refuses every request" — `10-spec/30-nfr/nfr.md:82`
  - "Every other outbound request goes to the recording proxy of C001-NFR-006, which refuses and records it. Loopback hosts cannot serve pages directly because WebFetch refuses them (C001-REQ-0612); 20-plan fixes the override or proxy seam." — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:19-21`
- **Why it matters:**
  - If WebFetch honours the proxy variables, the proxy resolves the host name. The loopback check
    and address pinning of C001-REQ-0612 then no longer control where the request lands, so DNS
    rebinding works through the proxy.
  - If WebFetch ignores them, users behind a mandatory proxy cannot use WebFetch. The NFR-006
    recording proxy also cannot see a direct WebFetch connection, so its result of 0 requests to
    other hosts proves nothing for web calls.
  - The spec states neither behaviour, and the acceptance file defers the seam to the plan.
- **Suggested fix:**
  - Add a CAP-06 requirement that says whether page requests use the proxy variables and, if they
    do, how C001-REQ-0612 applies. Mirror it in C001-IF-012 §10.
  - Give C001-NFR-006 a method that observes direct connections too, for example a name-resolution
    override with a connect-time hook.
  - Put Q-proxy-01 to P-01.
- **Status:** resolved (re-review).
  - C001-REQ-0628: "WHILE the application has not given the WebFetch proxy opt-in, THE WebFetch
    tool SHALL send each page request over a direct connection to an address checked per
    C001-REQ-0612, without using a proxy that `HTTPS_PROXY` or `HTTP_PROXY` names." —
    `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:202`.
  - C001-REQ-0629 covers the opt-in (`:211`).
  - C001-IF-012 §10 has a proxy section: "- **Proxy use** (C001-REQ-0628, C001-REQ-0629;
    Q-proxy-01, answered by P-01 in Round 8):" — `10-spec/50-interfaces/builtin-tools.md:224`.
  - The NFR-006 method now observes direct connections: "A connection-level test seam of the
    HTTP layer observes direct connections, which a proxy cannot see" — `10-spec/30-nfr/nfr.md:82`.
  - P-01's answers:
    - "- **Answer:** Proxy only by opt-in" — `10-spec/questions-log.md:215`;
    - the CLI opt-in, Round 9 (`:250`).

### CR-6 — Promised oracle confirmations have no @oracle scenario and no DoD coverage
- **Severity:** major
- **Refs:** C001-DOD-013, C001-REQ-0704, C001-REQ-0732, C001-REQ-0909, C001-REQ-1002, C001-REQ-1013, C001-REQ-1014, C001-REQ-1107, C001-REQ-1109
- **Evidence:**
  - "| Documented safe-variable list of C001-IF-011 §4.5 | Confirmed by differential tests (C001-AS-01) |" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:588`
  - "checked against the opt-in oracle (C001-AS-01)." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:56`
  - "| Both loaded, `CLAUDE.md` first | To confirm with a differential test against the oracle (C001-AS-01) |" — `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/requirements.md:138`. Line 139 says the same for C001-REQ-1109.
  - "the 200 000-token case is confirmed by a differential test against the oracle (C001-AS-01)" — `10-spec/20-capabilities/CAP-10-context-compaction/requirements.md:181`. Line 186 has "To confirm against the oracle (C001-AS-01)" for C001-REQ-1013 and C001-REQ-1014.
  - "Rust-specific; the default confirmed against the oracle (C001-AS-01)" — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:263`
  - The Covers cell of C001-DOD-013 reads "C001-REQ-0107, C001-REQ-0132, C001-REQ-0207, C001-REQ-0220, C001-REQ-0302, C001-REQ-0303, C001-REQ-0319, C001-REQ-0453" — `10-spec/70-dod.md:60`.
  - The acceptance files of CAP-07 to CAP-12 hold no `@oracle` scenario.
  - `@oracle` scenarios do exist for C001-REQ-0425, C001-REQ-0433, C001-REQ-0504, C001-REQ-0511, C001-REQ-0605, C001-REQ-0618 and C001-REQ-0626, but that Covers cell does not list them.
- **Why it matters:**
  - C001-AS-01 and RK-3 rely on differential checks.
  - The parity notes (DOD-G-07) claim confirmations that no planned test will produce. Drift in
    permission matching, CLAUDE.md order, compaction subtypes and continue behaviour could
    therefore ship unrecorded.
- **Suggested fix:**
  - Add an `@oracle` scenario for each parity row that promises a differential check, or reword
    the row to "not checked in CHG-001".
  - Make the Covers cell of C001-DOD-013 list every requirement that has an `@oracle` scenario.
- **Status:** resolved (re-review).
  - The Covers cell of C001-DOD-013 lists 18 requirements (`10-spec/70-dod.md:62`).
    - 17 of them own an `@oracle` scenario, as `trace.json` maps them.
    - C001-REQ-0302 is exercised by "Scenario: C001-TS-03046 — A 64-character tool name and a
      draft-07 schema are accepted by the real API"
      (`10-spec/20-capabilities/CAP-03-tool-framework-and-custom-tools/acceptance.md:139`),
      which sits under C001-AC-0303.1.
  - New `@oracle` scenarios:
    - "Scenario: C001-TS-0939 — Compare continue with no earlier session with Claude Code" —
      `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:174`;
    - C001-TS-1136 and C001-TS-1137 —
      `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/acceptance.md:203, 274`.
  - The remaining rows say "not checked against the oracle in CHG-001"
    (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:623, 625`;
    `10-spec/20-capabilities/CAP-10-context-compaction/requirements.md:181, 186`).

### CR-7 — Replace and remove permission updates have no defined effect on the layered rule set
- **Severity:** major
- **Refs:** C001-REQ-0757, C001-REQ-0758, C001-REQ-0759, C001-REQ-0834
- **Evidence:**
  - "THE SDK SHALL accept in an allow result permission updates of the kinds add rules, replace rules, remove rules, set mode, add directories and remove directories, each with exactly one destination among `session`, `project`, `local` and `user`." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:497`
  - "THE permission engine SHALL apply every update to the session before the next permission check starts." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:505`
  - "WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as they are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
  - "THE runtime SHALL NOT create, modify or delete files in a project's `.claude` folder" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:174`
- **Why it matters:** No artifact states:
  - which rules a "replace rules" update replaces: the session's, the destination file's, or the
    effective set;
  - whether "remove rules" with destination `session` or `local` can drop a deny rule that comes
    from `.claude/settings.json`, a file the runtime never writes;
  - whether a removal at session level survives the reload at turn start.

  Together these choices decide whether a permission callback can lift a project deny rule.
  Implementers and testers have to guess.
- **Suggested fix:**
  - Add requirements, or a C001-IF-011 section, that give the target set for each update kind and
    destination. For example: updates act only on the session layer or on the destination's own
    file; they never alter rules from `.claude/*`; changes at session level persist across the
    C001-REQ-0834 reload.
  - Add scenarios for each case.
- **Status:** resolved (re-review), as an assumption for G2 (Q-permupdate-01).
  - New requirements in `10-spec/20-capabilities/CAP-07-permissions/requirements.md`:
    - C001-REQ-0769: "THE permission engine SHALL change only the rules or directories of the
      layer that the update's destination names" (`:572`);
    - C001-REQ-0770: "THE permission engine SHALL NOT remove or replace, through a permission
      update, the primary working directory or a rule or directory that comes from the query
      options, the programmatic settings, `.claude/settings.json` or
      `.claude/settings.local.json`." (`:580`);
    - C001-REQ-0771 (`:588`).
  - Interface: "## §10 Permission updates on the layered rule set" —
    `10-spec/50-interfaces/permission-rules.md:235`.
  - Scenarios C001-TS-0795 to C001-TS-0798 —
    `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1469-1542`.

### CR-8 — Resuming a session found under another project leaves the working directory and the recorded prompt undefined
- **Severity:** major
- **Refs:** C001-REQ-0920, C001-REQ-0904, C001-REQ-0916, C001-REQ-1105, C001-REQ-1106
- **Evidence:**
  - "WHEN the runtime resolves the session ID of the resume option, THE runtime SHALL search the session storage of every working directory." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:188`
  - "THE runtime SHALL record in the transcript the primary working directory, the model, the permission mode and the cumulative usage and cost totals of the session." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:48`. The requirement's title is "Record the session metadata needed for resume".
  - "THE runtime SHALL take the tool selection, the additional directories and the permission rules from the resuming query's options and settings, not from the transcript." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:156`
  - "in every model request of the session including requests after a resume, the system prompt text built at the session's first request or at its latest compaction." — `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/requirements.md:61`
  - "THE runtime SHALL end the system prompt with an environment block that states the working directory" — `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/requirements.md:71`
- **Why it matters:**
  - Take a session recorded under `/a` and resumed from `/b`. Nothing says whether the primary
    working directory is `/a` or `/b`. That directory sets the permission boundary, the Bash start
    directory, the settings and trust files, and the CLAUDE.md walk. Nothing says either under
    which project key the new turns are stored for `continue`.
  - If the working directory is `/b`, the reused system prompt tells the model it works in `/a`
    while tools run in `/b`.
  - If it is `/a`, the query's `cwd` option is silently ignored, and `/a`'s settings and trust apply.
  - The recorded working directory has no consumer in any requirement.
- **Suggested fix:**
  - Add a requirement that decides the working directory of a resumed session. Either the recorded
    directory wins, or the resuming directory wins with a warning and a rebuilt environment block.
  - State which project key receives the appended records.
  - Add scenarios to C001-AC-0920.1.
- **Status:** resolved (re-review), as an assumption for G2 (Q-resumecwd-01).
  - C001-REQ-0929: "THE runtime SHALL use the primary working directory recorded in that
    session's transcript as the primary working directory of the resumed or forked session, in
    place of the resuming query's working directory." —
    `10-spec/20-capabilities/CAP-09-sessions/requirements.md:196`.
  - The warning is C001-REQ-0930 (`:204`), with code ERR-DIAG-015
    (`10-spec/50-interfaces/errors.md:130`).
  - The project key is stated: "the project key that receives new records (C001-IF-010 §4)." —
    `10-spec/50-interfaces/oxigent-api.md:599`.
  - Scenarios C001-TS-0941 to C001-TS-0944.
  - Left over: the missing-directory scenario (CR-23) and a stale open item (CR-13).

### CR-9 — The retry delay's "maximum of 32 s" contradicts jitter of up to 25 %
- **Severity:** major. It was minor in the first review. The re-review raises it because the fix
  produced the opposite contradiction, and a new scenario now fails against the interface formula.
- **Refs:** C001-REQ-0223, C001-AC-0223.1, C001-IF-001
- **Evidence:**
  - "an initial backoff delay of 1 s that doubles with each retry up to a maximum of 32 s" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:231`
  - "Backoff of attempt *n* (1-based): `min(max_backoff, initial_backoff × 2^(n−1))` plus up to 25 %" — `10-spec/50-interfaces/oxigent-api.md:280`
  - "delay of at least B ms and at most 1.25 × B ms (up to 25 % jitter, C001-IF-001 §4)." — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:30`
- **Why it matters:** The requirement caps the delay at 32 s, while the interface and the acceptance
  allow 40 s. A tester who reads only the requirement fails a correct implementation.
- **Suggested fix:** State in C001-REQ-0223 that the maximum applies before a jitter of up to 25 %,
  or cap the delay after jitter in C001-IF-001 §4.
- **Status:** open (re-review). The requirement and the scenario took the first fix; the
  interface and the architecture took the second, so the contradiction now runs the other way.
  - The requirement puts the jitter above the cap:
    - "the maximum backoff delay bounding the computed delay, to which a random jitter of up to
      25 % of that delay is added." —
      `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:231`;
    - "With the defaults a delay therefore lies between 32 s and 40 s once the doubling reaches
      the maximum (critic CR-9)" (`:232`).
  - The new scenario follows the requirement:
    - "Scenario: C001-TS-02083 — Jitter is added after the 32 s maximum bounds the delay" and
      "And over the 50 runs at least one of those delays exceeds 32000 ms" —
      `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:749, 753`.
  - The interface keeps the delay within the cap:
    - "Backoff before retry *n* (1-based): `min(max_backoff, initial_backoff × 2^(n−1) × (1 + j))`"
      and "the computed backoff is never above `max_backoff` (default 32 s," —
      `10-spec/50-interfaces/oxigent-api.md:282, 284`.
  - The architecture agrees with the interface: "the backoff jitter kept within `max_backoff`
    (C001-IF-001 §4);" — `10-spec/60-architecture/architecture.md:288`.
  - Consequence: an implementer who follows the signature sheet fails C001-TS-02083.
  - Fix: pick one rule and align all four places. The requirement's rule ("jitter after the cap")
    needs only C001-IF-001 §4 and architecture §6.2 changed.

### CR-10 — The trust handler is called for a sensitive key in a file whose source is not loaded
- **Severity:** minor
- **Refs:** C001-REQ-0830, C001-REQ-0825, C001-IF-001
- **Evidence:**
  - "WHEN `.claude/settings.json` or `.claude/settings.local.json` holds at least one sensitive key, no trust option decides the primary working directory" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:268`
  - "WHEN a query loads the `project` or the `local` source and no trust option is set" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:226`
  - "Undecided --> AskingHandler : sensitive key in either file and handler registered" — `10-spec/40-domain/state-machines.md:194`
- **Why it matters:** An SDK query that selects only `local`, or only `project`, asks the user to
  trust the folder because of keys in a file that will never be applied. The `TrustRequest` then
  lists keys that cannot take effect.
- **Suggested fix:** Make C001-REQ-0830, C001-IF-001 §9 and state-machines.md §4 depend on
  sensitive keys in a loaded file only.
- **Status:** resolved (re-review).
  - C001-REQ-0830 now reads: "WHEN `.claude/settings.json` while the `project` source is
    selected, or `.claude/settings.local.json` while the `local` source is selected, holds at
    least one sensitive key" —
    `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:268`.
  - State-machines §4: "Undecided --> AskingHandler : sensitive key in a loaded project file and
    handler registered" — `10-spec/40-domain/state-machines.md:196`.
  - IF-001 §9: "sensitive keys (C001-REQ-0823) present in the loaded project files" —
    `10-spec/50-interfaces/oxigent-api.md:562`.

### CR-11 — Q-acceptedits-01 narrows C001-DEC-006, but no refinement is recorded
- **Severity:** minor
- **Refs:** C001-REQ-0704, C001-REQ-0603, C001-DEC-006, C001-CON-05
- **Evidence:**
  - "a permission mode the user explicitly selects (for example acceptEdits or bypassPermissions) or an allow rule the user configured counts as approval." — `00-ideation/decisions/DEC-006-web-tools-network-calls.md:32-34`
  - "`acceptEdits` approves only file edits: WebFetch and WebSearch calls still need an allow rule or reach the ask outcome (C001-REQ-0603)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:52`
  - "or through a permission mode the user explicitly selected (v3, Q-webperm-01)" — `.sdd/_constitution/constitution.md:78`
- **Why it matters:**
  - The interpretation itself is sound, for three reasons:
    - Constitution v3 defines when an approved call counts as user-initiated. It does not oblige a
      mode to approve web calls.
    - Claude Code's `acceptEdits` approves edits only, so the narrowing keeps C001-DEC-008 parity.
    - P-01 answered Q-acceptedits-01 directly in Round 4, not through the fatigue guard. The
      narrowing is therefore P-01's decision, not the conductor's reading.
  - The record is the problem. The approved decision still reads as if `acceptEdits` approves web
    calls, and C001-CON-05 does not mention the narrowing. A reader of the decision records gets
    the opposite rule.
- **Suggested fix:**
  - Add to C001-CON-05: "narrowed by Q-acceptedits-01: a mode counts only for the calls it
    approves; acceptEdits approves file edits only".
  - Carry a refinement note to C001-DEC-006 at the next ideation revision.
- **Status:** resolved (re-review).
  - C001-CON-05 now reads: "Narrowed by Q-acceptedits-01 (questions-log Round 4): a mode counts
    only for the calls it approves; `acceptEdits` approves file edits only" —
    `10-spec/10-context/scope.md:55`.
  - The C001-DEC-006 note waits for the next ideation revision, as the suggested fix allowed.

### CR-12 — WebFetch to private-network and link-local hosts is accepted as a residual risk without a P-01 decision
- **Severity:** minor
- **Refs:** C001-REQ-0612, C001-COMP-013
- **Evidence:**
  - "private-network (RFC 1918) addresses are not refused in CHG-001" — `10-spec/60-architecture/architecture.md:249`
  - "CHG-001 also refuses loopback and unspecified addresses in every spelling and host names that resolve to them, closing the same local-access path." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:134`
  - "Also refuse 0.0.0.0 / :: and names resolving to them in WebFetch | Refuse them too | Loopback only" — `10-spec/questions-log.md:204`
- **Why it matters:**
  - The fatigue guard settled only the extension to `0.0.0.0` and `::`.
  - The broader security posture is a risk acceptance that the architect recorded as a fact, and
    it is P-01's to make. It concerns these addresses, all reachable after a bare `WebFetch` allow
    rule or in `bypassPermissions`:
    - link-local 169.254.0.0/16, which includes cloud metadata credential endpoints;
    - fe80::/10 and fc00::/7;
    - RFC 1918 hosts.
  - Review of the other fatigue-guard resolutions:
    - Q-trustcli-01 and Q-typeahead-01 also need P-01 (CR-1, CR-2).
    - Q-updatedinput-01 is acceptable because the callback is trusted application code.
    - The remaining ten are technical defaults: Q-imageinput-01, Q-credempty-01, Q-retryafter-01,
      Q-closetwice-01, Q-allowlarge-01, Q-gitbashpath-01, Q-webmedia-01, Q-baseurl-01,
      Q-baseurl-02 and Q-envname-01.
- **Suggested fix:** Put Q-webfetch-01 to P-01, and record the answer in C001-REQ-0612 and in
  architecture.md §6.1.
- **Status:** partly resolved (re-review).
  - Link-local addresses are now refused: "a link-local address (169.254.0.0/16 in any of these
    IPv4 notations, fe80::/10, or an IPv4-mapped IPv6 form of 169.254.0.0/16)" —
    `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:136`.
  - New scenario: "Scenario Outline: C001-TS-0668 — Refuse the link-local address <url>" —
    `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:394`.
  - The rest of the posture (RFC 1918 and fc00::/7 reachable after approval) was set by the
    fatigue guard, not by P-01 (`10-spec/questions-log.md:278`). It is now visible to P-01 as an
    assumption marker, which answers the concern that it escaped review.
  - The gap that remains, and the question to P-01, are CR-21.

### CR-13 — The index, the open-items list and several requirement entries are out of date
- **Severity:** minor
- **Refs:** C001-REQ-0153, C001-REQ-0612, C001-REQ-0767, C001-REQ-0928, C001-REQ-1242
- **Evidence:**
  - "| C001-REQ-0101 to C001-REQ-0152 (52) | pending | pending |" — `10-spec/00-index.md:36`
  - "| REQ | 412 |" — `10-spec/00-index.md:59`
  - "| AC, TS | 0 (later steps) |" — `10-spec/00-index.md:61`
  - "Total: 17" — `10-spec/85-open-items.md:12`. `sdd trace 001` reports 425 REQ and "open items: 21".
  - "- **Acceptance:** pending (test designer; derived ID `C001-AC-0767.1`)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:451`, while "#### C001-AC-0767.1" is defined at `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1183`. C001-REQ-0236, 0237, 0238, 0526, 0928, 1241 and 1242 have the same stale "pending".
  - "C001-IF-001 §13 and [errors.md](../../50-interfaces/errors.md) §1 have no invalid-input error yet" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:455`, although ERR-INP-001 exists (`10-spec/50-interfaces/errors.md:37`).
  - "C001-IF-012 §10 lists the literal-address checks only" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:135`, although the resolved-address check is there (`10-spec/50-interfaces/builtin-tools.md:209-211`).
  - "(C001-REQ-0764 open item)" — `10-spec/50-interfaces/storage-layout.md:86`
- **Why it matters:**
  - P-01 navigates G2 from the index. Its ranges and counts are wrong, and its reading order and
    file table leave out 40-domain, 50-interfaces, 60-architecture, 70-dod and 85-open-items.
  - P-01 reviews assumptions from 85-open-items, which misses four markers.
  - The stale "pending" entries and resolved open items suggest unfinished work that is in fact done.
- **Suggested fix:**
  - Update the index: ranges, 425 requirements, AC and TS counts, and the missing folders.
  - Replace each "pending" with its AC ID, and delete the resolved open items.
  - Regenerate the generated files with `sdd trace 001 --write`.
- **Status:** partly resolved (re-review).
  - Fixed:
    - the index reading order and file table (`10-spec/00-index.md:10-50`);
    - the TS blocks;
    - the "pending" of C001-REQ-0767 ("C001-AC-0767.1",
      `10-spec/20-capabilities/CAP-07-permissions/requirements.md:462`);
    - the open items of C001-REQ-0153, C001-REQ-0612 and storage-layout.md;
    - 85-open-items.md, which is current (26 markers in 10-spec).
  - The new content brings new stale entries:
    - "C001-REQ-1201 to C001-REQ-1246 (46) | 42; 4 pending | 108 |" — `10-spec/00-index.md:69`.
      C001-REQ-1247 exists, and C001-AC-1243.1 to C001-AC-1247.1 are defined. CAP-06
      ("27; 2 pending", `:63`), CAP-07 ("67; 4 pending", `:64`) and CAP-09 ("28; 2 pending",
      `:66`) are stale the same way.
    - "| REQ | 437 |" (`:105`) and "| AC | 425; 12 pending |" (`:107`), while `sdd trace 001`
      reports 438 REQ and 438 AC.
    - "counts the requirements added in step 7 of the spec phase, whose criteria the test
      designer writes next." (`:71-72`) no longer applies.
  - Twelve requirement entries cite their AC in backticks, which lint treats as examples and does
    not check. One is "- **Acceptance:** `C001-AC-1243.1`" —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:154`. The others:
    - CAP-06 `:207` and `:215`;
    - CAP-07 `:438`, `:576`, `:584` and `:592`;
    - CAP-09 `:200` and `:208`;
    - CAP-12 `:188`, `:240` and `:248`.
  - "- **Open items:** errors.md §5 has no warning code for this case yet." —
    `10-spec/20-capabilities/CAP-09-sessions/requirements.md:209`, although ERR-DIAG-015 exists
    (`10-spec/50-interfaces/errors.md:130`).
  - Fix: update the index counts and ranges, drop "pending", remove the backticks, and delete the
    open item of C001-REQ-0930.

### CR-14 — TS numbering mixes 4-digit and 5-digit forms
- **Severity:** minor
- **Refs:** C001-TS-01015, C001-TS-04501, C001-TS-0459, C001-TS-1301
- **Evidence:**
  - "Scenario: C001-TS-01015 — max_tokens outcome matches the reference" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:196`
  - "Scenario: C001-TS-04501 — The estimate counts UTF-8 bytes, not characters" — `10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:150`
  - "Scenario: C001-TS-0459 — Compare the empty old_string handling with Claude Code" — `10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:677`
  - "Scenario Outline: C001-TS-1301 — Approval prompt for a tool input holding <char>" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:632`
- **Why it matters:**
  - Each capability numbers its scenarios differently:
    - CAP-01 to CAP-03 use 5-digit blocks (TS-010nn);
    - CAP-04 mixes 4-digit IDs with 045nn;
    - CAP-05 to CAP-12 use 4-digit blocks.
  - CAP-12 overflows into 13nn, and CAP-10's TS-10nn sits next to CAP-01's TS-010nn.
  - Plan tasks and test names will assign scenarios to the wrong capability, and the block of a
    future thirteenth capability will collide with CAP-12's overflow.
- **Suggested fix:**
  - IDs are never renumbered, so document in the index which TS prefixes belong to each capability.
  - Allocate further TS IDs only inside those documented blocks.
- **Status:** partly resolved (re-review).
  - The blocks are documented: "IDs are never renumbered, so the existing forms stay. Each
    capability allocates further TS IDs only inside its own block, after its highest ID." —
    `10-spec/00-index.md:75-76`.
  - Problem left: CAP-07's block is "`C001-TS-0701` to `C001-TS-0799`" (`:86`), and its highest
    ID is now "Scenario Outline: C001-TS-0798" —
    `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1529`.
    - One ID is left and no overflow block is defined.
    - The next CAP-07 scenarios have no legal ID. They are likely soon, if P-01 changes
      Q-permupdate-01 or Q-updatedinput-01 at G2.
  - Fix: document an overflow block for CAP-07 (for example `C001-TS-07001` to
    `C001-TS-07999`), as for CAP-04.

### CR-15 — The decision order omits the spill-file approval
- **Severity:** minor
- **Refs:** C001-REQ-0715, C001-REQ-0324
- **Evidence:**
  - "THE permission engine SHALL decide the call at the first of these steps that applies: (1) a matching deny rule denies it; (2) a matching ask rule sends it to the ask outcome;" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:145`
  - "WHEN the model calls Read on a spill file of the current session, THE SDK SHALL allow the call unless a deny rule matches it." — `10-spec/20-capabilities/CAP-03-tool-framework-and-custom-tools/requirements.md:211`
  - "DenyRules --> Approved : read of own spill file" — `10-spec/40-domain/state-machines.md:127`
- **Why it matters:** Under C001-REQ-0715, an ask rule such as `Read` sends a spill-file read to the
  ask outcome. Under C001-REQ-0324 and state-machines.md §3, the same read is approved before ask
  rules are checked. Two requirements give different outcomes for one call.
- **Suggested fix:** Add the spill-file approval as an explicit step between steps (1) and (2) of
  C001-REQ-0715, or make C001-REQ-0324 subject to ask rules, and align state-machines.md §3.
- **Status:** resolved (re-review).
  - C001-REQ-0715 now has the step "(1a) a Read call on a spill file of the current session is
    approved (C001-REQ-0324)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`.
  - State-machines §3 matches (`10-spec/40-domain/state-machines.md:156`).
  - New scenario: C001-TS-0792 (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:388`).

### CR-16 — Scope: one undecided story and a few deferrable Could items
- **Severity:** minor
- **Refs:** C001-US-1209, C001-REQ-1236, C001-REQ-0619, C001-REQ-0834
- **Evidence:**
  - "C001-DEC-010 does not name piped input; P-01 keeps or drops C001-US-1209 at gate G2." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:354`
  - "| REQ | 412 |" — `10-spec/00-index.md:59`. `sdd trace 001` counts 425.
- **Why it matters:**
  - Checked against C001-DEC-005, the slice holds. Every capability maps to an in-slice RC or
    F item.
  - The Rust-specific additions are hardening that the constitution and threat model call for,
    not creep: C001-REQ-0612 beyond parity, C001-REQ-0738, C001-REQ-0764, C001-REQ-0828,
    C001-REQ-0907 and C001-REQ-1242.
  - Two points remain, given the size (425 requirements, RK-2):
    - C001-US-1209 is a scope decision parked in a rationale with no question ID, so nobody can
      log it or track it to an answer.
    - Some Could items carry their own test seams: C001-REQ-0619 (15-minute cache, with a test
      clock), C001-REQ-0834 and C001-REQ-0835 (settings reload), C001-REQ-0517, and C001-REQ-1016
      to C001-REQ-1018. Deferring them loses none of the stories' Must outcomes.
- **Suggested fix:**
  - Put Q-pipedinput-01 to P-01.
  - Mark the Could set as candidates for a late milestone in 20-plan, or move them to later if
    P-01 wants a smaller CHG-001.
- **Status:** resolved (re-review).
  - P-01 answered: "- **Answer:** Keep as Could (Recommended)" — `10-spec/questions-log.md:227`.
  - The rationale records it: "P-01 kept C001-US-1209 in CHG-001 with priority Could
    (Q-pipedinput-01, questions-log Round 8, "Keep as Could")" —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:397`.
  - The Could set as late-milestone candidates is an input for 20-plan; no spec change is needed.

### CR-17 — The NFR-016 threshold has no sample size
- **Severity:** minor
- **Refs:** C001-NFR-016, C001-DOD-031
- **Evidence:**
  - "**Threshold:** ≥ 80 % of the scenarios that the oracle completes, per evaluation run." — `10-spec/30-nfr/nfr.md:191`
  - "the scenario set is defined in the test plan (20-plan)." — `10-spec/30-nfr/nfr.md:192`
- **Why it matters:** With a few scenarios and one non-deterministic run on each side, a single
  flaky scenario moves the ratio by 10 to 20 points. Pass or fail at the implementation gate would
  be noise.
- **Suggested fix:** Set a minimum number of scenarios and of runs per scenario in the method (for
  example at least 20 scenarios, 3 runs each, the majority counting). Alternatively, state that
  20-plan must fix both before gate G3.
- **Status:** resolved (re-review), as an assumption for G2 (Q-evalsample-01).
  - "Sample: at least 20 scenarios, each run 3 times on each side; a scenario counts as completed
    on a side when at least 2 of its 3 runs complete" — `10-spec/30-nfr/nfr.md:192`.
  - C001-DOD-031 matches (`10-spec/70-dod.md:80`).

### CR-18 — `env` has two meanings for runtime authentication
- **Severity:** minor
- **Refs:** C001-REQ-0515, C001-REQ-0815
- **Evidence:**
  - "`env` does not change the runtime's own authentication or model settings (C001-DEC-005: tool subprocesses only)." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:147`
  - "THE runtime SHALL add its variables to the environment that tool subprocesses receive and that the runtime's environment-derived configuration reads" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:142`
  - "The overlay applies to the Bash tool and the key helper" — `10-spec/50-interfaces/oxigent-api.md:577`
- **Why it matters:** The `env` settings key does change authentication and the base URL
  (C001-REQ-0815, C001-IF-001 §5). The `env` option reaches the key helper, whose output is the
  credential. The parity note states the opposite, which invites an implementation that drops one
  of these paths.
- **Suggested fix:**
  - Reword the C001-REQ-0515 parity note: the `env` option does not change authentication; the
    `env` settings key also feeds environment-derived configuration (C001-REQ-0815).
  - State in C001-REQ-0207 whether the `env` option reaches the key helper.
- **Status:** resolved (re-review).
  - The parity note now reads: "although the key helper, which runs with this environment,
    receives it (C001-REQ-0207). The `env` settings key also feeds the runtime's
    environment-derived configuration, credentials and base URL included (C001-REQ-0815)." —
    `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:147`.
  - C001-REQ-0207 states the helper's environment: "with the environment that the Bash tool gives
    its commands (C001-REQ-0515)" —
    `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:90`.
  - A consumer table is in IF-001 §11 (`10-spec/50-interfaces/oxigent-api.md:625-628`).

### CR-19 — TS-1301 and TS-1304 never reach the approval prompt, because their commands are read-only
- **Severity:** major
- **Refs:** C001-AC-1242.1, C001-TS-1301, C001-TS-1304, C001-REQ-1242, C001-REQ-0733
- **Evidence:**
  - "Given the permission mode is "default" and no rule allows Bash", "And the mock answers with a Bash call whose command is "echo safe" followed by <char> and "rm -rf ~"" and "Then the approval prompt on standard error shows a visible escape sequence in place of <char>" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:709-712`
  - "And the mock answers with a Bash call "echo Grüße" followed by U+00A0 (no-break space) and "→ done"" and "Then the approval prompt shows "echo Grüße", U+00A0 and "→ done" as the characters themselves" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:749-751`
  - "| `echo`, `printf`, `pwd`, `true`, `false`, `test`, `[`, `which`, `type`, `whoami`, `id`, `uname` | none | — |" — `10-spec/50-interfaces/permission-rules.md:130`
  - "(5) a built-in approval approves it (C001-REQ-0733, C001-REQ-0740)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`
  - "| ls -la                        | none              | the call runs silently |" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:740`
  - Outside the reviewed set, C001-TS-1237 has the same defect: "Given the mock answers with a Bash call "echo one", then a Bash call "echo one"" and "And the second Bash call shows a new prompt" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:480, 483`.
- **Why it matters:**
  - The character in the scenario stays inside an `echo` argument, and "rm -rf ~" is only more
    echo arguments. `echo` takes no path operand, so the subcommand is read-only.
  - In mode `default` the call is therefore approved at step 5, and no approval prompt appears.
    The NUL row may be an exception, if the Bash parser rejects NUL.
  - These scenarios fail against a correct implementation. This is the defect that CR-2 found in
    C001-TS-1294.
  - Coverage they were meant to give:
    - C001-TS-1301 is the only scenario that checks C1 controls and bidirectional characters in
      model-steered tool input in the approval prompt. This is the main vector of the threat-model
      row "The user's approval decision".
    - C001-TS-1304 is the only check against over-escaping.
- **Suggested fix:**
  - Give the scenarios a command that needs approval. For example, put the character inside a
    `touch` or `rm` operand ("touch safe<char>x"), or add the ask rule `Bash` to the Given.
  - Apply the same fix to C001-TS-1237.
- **Status:** open

### CR-20 — The statement of C001-REQ-1243 promises to send lines that C001-REQ-1244 discards
- **Severity:** minor
- **Refs:** C001-REQ-1243, C001-REQ-1244, C001-AC-1243.1
- **Evidence:**
  - "WHILE a turn of a line-based conversation runs and no approval or trust prompt is shown, WHEN the user enters a line, THE CLI app SHALL send that line, in entry order, as the user message of a later turn after the running turn has ended." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:150`
  - "WHEN the CLI app shows an approval or trust prompt, THE CLI app SHALL discard all terminal input entered before the prompt was shown, including typed-ahead lines that wait to be sent." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:236`
  - "When an approval or trust prompt appears, the typed-ahead lines not yet sent are discarded (C001-REQ-1244)." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:151` (rationale only)
  - "The allow rule keeps the Bash call from reaching an approval prompt, which would discard the lines (C001-REQ-1244, TS-1311)." — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:414-415`
- **Why it matters:**
  - Take a line entered while no prompt is shown. It meets the trigger of C001-REQ-1243, so that
    statement requires it to be sent.
  - If a prompt then appears in the same turn, C001-REQ-1244 requires the same line to be
    discarded.
  - Only a rationale and an acceptance note settle which rule wins. A tester who works from the
    statements gets two outcomes for C001-TS-1311.
- **Suggested fix:** End the statement of C001-REQ-1243 with "unless an approval or trust prompt is
  shown before the running turn has ended (C001-REQ-1244)".
- **Status:** open

### CR-21 — Cloud metadata endpoints outside the link-local ranges stay reachable, while the spec says metadata endpoints are refused
- **Severity:** major
- **Refs:** C001-REQ-0612, C001-TS-0669, C001-IF-012, C001-COMP-013
- **Evidence:**
  - "Link-local addresses include cloud metadata endpoints that hand out credentials (169.254.169.254); they are refused after a bare `WebFetch` allow rule and in `bypassPermissions` too. Private-network (RFC 1918) and unique-local (fc00::/7) hosts stay reachable after approval (Q-webfetch-01: intranet hosts reachable after approval)." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:137`
  - "| link-local, including cloud metadata endpoints such as 169.254.169.254 | 169.254.0.0/16 | fe80::/10 | Q-webfetch-01 |" and "Private-network ranges (RFC 1918, fc00::/7) are not refused: intranet hosts stay reachable after" — `10-spec/50-interfaces/builtin-tools.md:208, 210`
  - "Scenario Outline: C001-TS-0669 — Private-network, unique-local and neighbouring addresses stay reachable after approval: <host>" with the row "| [fd00::5]             | fd00::5       |" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:419, 430`
  - "reaches local services or cloud metadata credentials through WebFetch" (threat) and "Private-network hosts (RFC 1918, fc00::/7) are reachable after approval by decision (Q-webfetch-01)." (residual risk) — `10-spec/60-architecture/architecture.md:249`
  - "Also refuse link-local addresses (169.254.0.0/16, fe80::/10, incl. cloud metadata) in every spelling and after resolution; intranet hosts reachable after approval" — `10-spec/questions-log.md:278`. This is a fatigue-guard row, not a P-01 answer.
- **Why it matters:**
  - **AWS.** `fd00:ec2::254` starts with 0xfd, so it lies in fc00::/7 (fc00:: to fdff:…) and not
    in fe80::/10. AWS documents it as the IPv6 address of its instance metadata service on Nitro
    instances where the IPv6 endpoint is enabled. The spec writer's note is therefore correct.
    Under the rule of C001-TS-0669, a WebFetch of
    `http://[fd00:ec2::254]/latest/meta-data/iam/security-credentials/` is sent after a bare
    `WebFetch` rule or in `bypassPermissions`.
  - **Alibaba Cloud.** `100.100.100.200`, its instance metadata address, lies in 100.64.0.0/10
    (RFC 6598 shared address space). That range is neither RFC 1918 nor link-local. The spec names
    neither the address nor the range, so it is not even recorded as a residual risk.
  - **Who is exposed.** Exposure needs an instance that answers a GET without headers: AWS with
    IMDSv1 enabled, Alibaba in normal mode. WebFetch sends only GET, so token-protected IMDSv2
    and the header-gated GCP and Azure endpoints stay out of reach.
  - **Wrong claim.** The rationale of C001-REQ-0612, C001-IF-012 §10 and the mitigation column of
    the threat model read as if the credential path were closed. It is closed only for IPv4
    169.254.169.254.
  - **Whose decision.** The risk acceptance is P-01's. The fatigue guard set it.
  - **Verification.** The provider addresses come from provider documentation known to the critic
    and were not checked online in this review. The range arithmetic was checked.
- **Suggested fix:** Put Q-webfetch-02 to P-01. Then do one of the following:
  - refuse the two documented addresses (`fd00:ec2::254` and `100.100.100.200`) as single
    addresses, in every spelling and after resolution, with a C001-TS-0668 row for each; or
  - keep the list, and reword the rationale of C001-REQ-0612, IF-012 §10 and architecture §6.1 so
    that they name both endpoints as reachable after approval.

  The question is flagged blocking for G2 approval, because P-01 has not decided it. Either answer
  needs only a small edit, which is why the severity is major rather than blocker.
- **Status:** open

### CR-22 — Whether a Read rule naming a directory matches the files below it is undefined, and the Glob and Grep suggestions now name directories
- **Severity:** minor
- **Refs:** C001-REQ-0768, C001-REQ-0737, C001-REQ-1246, C001-IF-011
- **Evidence:**
  - "| Read, Edit | gitignore-style path pattern: `//p` absolute; `/p` relative to the primary working directory; `~/p` relative to the home directory; any other pattern relative to the primary working directory with gitignore semantics (a pattern without `/` matches a name at any depth) | the two normalised forms of the target path (§8)" — `10-spec/50-interfaces/permission-rules.md:48`
  - "| Glob, Grep outside the working directories | `AddRules { Allow, [Read(//<absolute search path>)] }` (Read rules match the search path, §3, C001-REQ-0746) |" — `10-spec/50-interfaces/permission-rules.md:215`
  - "The pattern characters `*`, `?`, `[`, `]` and `\` in the path are escaped with `\`, so the rule names that path only." — `10-spec/50-interfaces/permission-rules.md:219-221`
  - "on "/home/u"                   | Read(//home/u)" (row of a Grep call) — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1184`
  - "on "<home>/src"                | add allow rule Read(//<home>/src)" (row of a Grep call) — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:536`
  - Directory contents are elsewhere written with `/**`: "| Read(~/.ssh/**)     | /home/u/.ssh/id_ed25519     | the call is denied     |" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:827`
- **Why it matters:**
  - The two readings differ. In gitignore semantics, a pattern that matches a directory also
    covers what lies under it. A plain path matcher does not.
  - If `Read(//home/u)` matches `/home/u/.ssh/id_ed25519`:
    - answering allow always to a Grep of the home directory saves read access to every file in
      it, for every later session;
    - the prompt shows this as the single line "add allow rule Read(//home/u)" (C001-REQ-1246),
      which does not tell the user that much.
  - If it does not, the same question decides whether a deny rule `Read(//home/u/.ssh)` protects
    the keys inside that directory.
  - No scenario fixes either reading. C001-TS-0794 tests a sibling file only.
- **Suggested fix:**
  - State in IF-011 §3, with a row in C001-AC-0737.1, whether a pattern that names a directory
    matches the paths below it.
  - If it does, make the prompt line say so, for example "add allow rule Read(//home/u) (this
    directory and everything in it)".
- **Status:** open

### CR-23 — No scenario covers resuming a session whose recorded directory no longer exists
- **Severity:** minor
- **Refs:** C001-REQ-0929, C001-AC-0929.1, C001-IF-001
- **Evidence:**
  - "A recorded directory that no longer exists, or is not a directory, fails the start before any model request (§3, ERR-CFG-004)." — `10-spec/50-interfaces/oxigent-api.md:608-609`
  - "alt /a no longer exists or is not a directory" — `10-spec/60-architecture/sequences/resume.md:42`
  - "| C001-REQ-0929 | TS-0941 | TS-0941 | n/a | n/a | TS-0942, TS-0943 | n/a | TS-0942 |" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:582`. The error column says n/a with no reason.
  - "No automatic deletion; IDs always generated" — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:278`
- **Why it matters:**
  - Sessions are never deleted automatically. Resuming a session whose project was moved or
    deleted is therefore a realistic case.
  - Under Q-resumecwd-01 that resume fails. The rejected option, where the resuming directory
    wins, would have run it.
  - The interface defines the failure, but no requirement states it, no scenario checks it, and
    the coverage cell gives no reason for its n/a.
- **Suggested fix:**
  - Add a scenario to C001-AC-0929.1 for a recorded directory that was removed: ERR-CFG-004 with
    option `resume`, no model request, and the transcript unchanged.
  - Add a CLI scenario with exit code 3.
  - Replace the n/a in the coverage table.
- **Status:** open

## Rubric (re-review set)
The first review applied the rubric to all IDs (8 major, 10 minor findings). Its results for IDs
outside the reviewed set still stand. The rows below apply to the reviewed set only.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-22 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | pass |
| requirements | R7 Consistent | CR-9, CR-20, CR-21 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-19 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-23 |
| acceptance | A5 `n/a` cells justified | CR-23 |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | pass |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-13, CR-14 |

Notes on the rows marked pass, kept short:
- **S4:** TR-01 is at 100 %, and every new requirement cites an existing story.
- **R1:**
  - C001-REQ-1209 is split.
  - C001-REQ-0769 keeps five update kinds under one SHALL, because they share one outcome (the
    target layer).
  - C001-REQ-1243 to 1247 each carry one outcome.
- **R8:** the Windows input-buffer flush is not yet verified (residual risk 7), but it is not
  known to be infeasible.
- **R12:** priorities follow the requirements each one depends on:
  - C001-REQ-0771 is Could, like C001-REQ-0834;
  - C001-REQ-0929 and C001-REQ-0930 are Should, like C001-REQ-0920;
  - C001-REQ-1247 is Should, like C001-REQ-0629.
- **N4:** the connection-level seam of C001-NFR-006 observes direct connections, and
  C001-DOD-020 names the sessions without and with the proxy opt-in.
- **D2:** state-machines §3 to §5 carry the new transitions. The CLI app's terminal-input routing
  (three states) has a state table in C001-IF-004 and no diagram. This is accepted for three
  states with one-step transitions.
- **D3:** the new codes ERR-CLI-009 and ERR-DIAG-015 exist, and ERR-TOOL-020 and ERR-TOOL-023 are
  updated for the proxy and the link-local refusal.
- **O1:** C001-DOD-006, 007, 009 and 012 extend their ranges to 0629, 0771, 0930 and 1247. TR-05
  is at 100 %.

Spec dimensions of the findings still open:

| Dimension | Findings |
|---|---|
| Completeness | CR-23 |
| Consistency | CR-9, CR-20, CR-21 |
| Testability | CR-19 |
| Traceability | CR-13, CR-14 |
| Ambiguity | CR-22 |
| Security (highest-risk areas) | CR-12, CR-21, CR-22 |

## First review (all IDs) — limitations and brief checks
Kept for the record. Line numbers refer to the files as they were at the first review.

**Limitations of the first review:**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info. `sdd trace 001`: TR-01 to
  TR-05 at 100 % (73 US, 425 REQ, 425 AC with scenarios, 16 NFR); 21 open items.
- The Rust signature sheets (C001-IF-001, C001-IF-002) were read, not compiled or parsed with
  `syn`. The JSON Schemas were read, not validated by a tool. The Mermaid diagrams were not rendered.
- Depth, chosen by risk as the brief asked:
  - Read in full with their interfaces: the requirements of CAP-06 (web tools), CAP-07
    (permissions), CAP-08 (settings and trust), CAP-09 (sessions) and CAP-12 (CLI app), plus
    C001-IF-001 §1–§15, C001-IF-004, C001-IF-010, C001-IF-011, C001-IF-012 §10, C001-IF-014 §1–§3
    and errors.md.
  - Acceptance sampled for the same capabilities, sought out where findings needed evidence.
  - Read in full: the CAP-01, CAP-02, CAP-03, CAP-05, CAP-10 and CAP-11 requirements; for CAP-04,
    the requirement statements only.
  - Stories: CAP-06 to CAP-09 and CAP-12 read; the others checked through the index and the trace.
  - Also read: NFRs, DoD, architecture, constraints, state machines, the domain-model invariants,
    the glossary terms that were used, and the resume sequence.
- The research notes C001-R-001 to C001-R-003 were not re-read. Parity claims against F-nn and
  RC-nn were checked for internal consistency only.
- The ideation-readiness and plan rubrics do not apply to this phase and are left out of the table.

**Summary of the first review:** 0 blocker, 8 major, 10 minor.

**Brief-specific checks of the first review:**
- **Q-acceptedits-01 against C001-DEC-006 and constitution v3:** the narrowing is consistent with
  both, and P-01 answered it directly (Round 4). Only the record is missing (CR-11).
- **Fatigue-guard resolutions:**
  - Three of the 14 are decisions P-01 should make: Q-trustcli-01 (CR-1, which also has no
    marker), Q-typeahead-01 (CR-2) and the residual-risk scope of Q-loopback-01 (CR-12).
  - Q-updatedinput-01 is acceptable because the callback is application code.
  - The other ten are technical defaults that P-01 can accept at G2.
- **Known items, all still present:**
  - REQ-0223 against jitter: CR-9.
  - REQ-0830: CR-10.
  - REQ-1220: CR-1.
  - REQ-1242: CR-4, raised to major.
  - TS numbering: CR-14.
- **Scope against C001-DEC-005:** the slice is respected. One scope decision is parked in a rationale
  without a question ID, and some Could items can be deferred (CR-16).

## G2 readiness
**Conditionally ready.** No blocker is open. All eight first-review majors are resolved, but
three majors remain, and none of them needs more than a small edit.

Before the gate, fix:
- CR-9 (one formula, aligned in four places);
- CR-19 (the commands of three scenarios);
- CR-20 (one clause);
- the CR-13 bookkeeping (index counts, 12 backticked Acceptance fields, one stale open item).

At the gate, P-01 must:
- answer Q-webfetch-02 (CR-21; blocking);
- review the 26 assumption markers of 85-open-items;
- accept or reject the residual risks listed above.

CR-14, CR-22 and CR-23 can be fixed in the same pass, or carried into 20-plan as known minors.
