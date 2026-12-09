---
id: "C001-T-006"
title: "Protocol types: messages, content blocks and identifiers"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0116, C001-REQ-0117, C001-REQ-0118, C001-REQ-0120, C001-REQ-0122, C001-NFR-014]
satisfies_ac: []
verified_by: [C001-TS-01032, C001-TS-01034, C001-TS-01035, C001-TS-01042, C001-TS-01043]
components: [C001-COMP-001]
risk_refs: []
estimate: L
report: { commit: c11edd6, completed_at: 2026-11-29, notes: "oxigent-protocol messages/content/ids/usage per IF-002 §1-3 with JSON round trip and unknown fallback; §4 system msgs and most §5 types ahead of T-007; downstream_compat green on Linux CI; spec questions logged for T-100." }
---

# C001-T-006 — Protocol types: messages, content blocks and identifiers

## Intent

Build the core of `oxigent-protocol`: the one typed `Message` enum and its variants, content
blocks, `SessionId` and `MessageId`, with the JSON form of C001-IF-003, the unknown-variant
fallback and a lossless round trip. Every public enum and read struct is `#[non_exhaustive]`.

- **Interfaces:** C001-IF-002 §1 to §3, §8; C001-IF-003.
- **Constraints:** C001-CON-03, C001-CON-09, C001-CON-12 (only own, `std`, `serde` and `serde_json::Value` types).
- **DoD:** C001-DOD-001, C001-DOD-033 (feeds), DOD-G-03.
- **Record correction (plan re-review, critic CR-12; `60-test-plan.md` §8 and §11 item 11):** C001-TS-01031, C001-TS-01038 and C001-TS-01039 run sessions, so they are verified by C001-T-024 (partial messages, C001-TC-022), C001-T-023 (tool rounds, its C001-TC-017 extension) and C001-T-019 (C001-TC-017). The task stays done; the type-level tests exist.
- **Spec revision of 2026-12-02 (Q-serdeasbuilt-01, 10-spec questions-log Round 19):** the spec records the round trip as built: unknown fields are kept on message-level structs only (step 3, C001-IF-002 §1); required nullable fields are written as `null`; an unknown tool-result content item reads as `UserContentBlock::Unknown`. The changed C001-TS-01033 and the new C001-TS-01110 and C001-TS-01111 run in C001-T-125. The task stays done.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-protocol/src/message.rs` › `Message` and variant structs | User, assistant, system, result, stream-event and unknown variants per C001-IF-002 §3; one `#[doc(hidden)]` probe variant under `cfg(oxigent_semver_probe)` (step 6) |
| add | `crates/oxigent-protocol/src/content.rs` › content blocks | Text, image, tool use, tool result, thinking, redacted thinking, unknown |
| add | `crates/oxigent-protocol/src/ids.rs` › `SessionId`, `MessageId`, `Uuid`-free identifier newtypes | Parsing and display per C001-IF-002 §2 |
| add | `crates/oxigent-protocol/src/usage.rs` › `Usage`, `ModelUsage` | Token and cost fields |
| add | `crates/oxigent-protocol/tests/round_trip.rs` › property tests | Round trip and unknown-field tolerance |
| add | `crates/oxigent-it/tests/downstream_compat.rs` › `trybuild` driver | C001-TC-001: the downstream fixture with a wildcard arm compiles with and without the added-variant probe (C001-TS-01042, message enum); the exhaustive match fails (C001-TS-01043) |
| add | `crates/oxigent-it/tests/ui/` › downstream fixture cases and expected compiler output | One `pass` case with a wildcard arm on the public message enum; one `compile_fail` case without a wildcard arm, with its pinned `.stderr` |
| modify | `crates/oxigent-it/Cargo.toml` › `[dev-dependencies]` | Add `trybuild` |

## Preconditions

- C001-T-001 done.

## Step outline (no production code)

1. Define the types exactly as the signature sheet C001-IF-002 states; derive `Serialize`, `Deserialize`, `Debug`, `Clone`, `PartialEq` as §8 lists.
2. Implement the unknown-variant fallback so an unknown `type` or `subtype` keeps its raw JSON and serialises back unchanged (C001-REQ-0117).
3. Keep unknown fields of the message-level structs in a flattened map so they survive the round trip (C001-REQ-0118; C001-IF-002 §1 as revised by Q-serdeasbuilt-01); nested structs drop them.
4. Mark every public enum and read struct `#[non_exhaustive]`; provide constructors for structs applications build (C001-REQ-0122).
5. Write doctests for every public item and property tests (proptest) generating messages and arbitrary JSON objects.
6. Write the downstream-compatibility suite of C001-TC-001 in `oxigent-it`: each `trybuild` case compiles as its own crate outside the workspace. For the added variant of C001-TS-01042, add a `cfg(oxigent_semver_probe)` probe that adds one `#[doc(hidden)]` variant to `Message`; only this suite sets the flag (through `RUSTFLAGS` for the probe build), so no normal build contains the variant; declare the cfg name in the workspace `check-cfg` list so `unexpected_cfgs` stays quiet. The suite runs on Linux only (`#[cfg(target_os = "linux")]`) because the expected compiler output is pinned to one platform. C001-T-018 adds the system-subtype and error enums to the fixture; C001-T-095 adds the cargo-semver-checks step of C001-TS-01042.

## Verification

- `cargo test -p oxigent-protocol`
- `cargo test -p oxigent-it --test downstream_compat` (Linux)
- `cargo test -p oxigent-protocol --doc`
- `cargo clippy -p oxigent-protocol --all-targets -- -D warnings`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001); C001-TS-01042 and C001-TS-01043 on Linux, C001-TS-01042 for the message enum only (C001-T-018 and C001-T-095 complete it)
- [ ] The probe variant compiles only with `--cfg oxigent_semver_probe`; the rustdoc of a normal build does not list it
- [ ] Every public item has a doctest (DOD-G-03)
- [ ] No type of another crate other than `serde` and `serde_json::Value` appears in a public signature (C001-CON-12)
- [ ] Progress reported
