---
id: "C001-OA-008"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-008 — Effective-user-ID check and macOS case-sensitivity query

## Problem

Two small OS queries have no safe API in `std`:

1. **Effective user ID on Unix.** `bypassPermissions` must fail with a typed error when the process
   runs with effective user ID 0 on Linux or macOS (C001-REQ-0708, C001-REQ-0713, ERR-PERM-002,
   C001-AC-0708.1).
2. **Case sensitivity on macOS.** The case rule of C001-IF-011 §6 asks
   `pathconf(<deepest existing ancestor>, _PC_CASE_SENSITIVE)` through a safe wrapper: 0 means
   case-insensitive, 1 case-sensitive. A failed check means "unknown", and the path is then
   evaluated both ways, with the stricter outcome applied (C001-REQ-0737, C001-REQ-0738,
   C001-REQ-0742; Q-pathnorm-02 "follow the file system"). Windows is assumed case-insensitive and
   Linux case-sensitive, so neither needs a query.

**Binding constraints.**

- No `unsafe` in workspace crates (C001-CON-16, Principle 2). Calling `libc::geteuid` or
  `libc::pathconf` directly needs `unsafe`, because every `libc` function is a foreign function.
- Minimal dependencies (Principle 7). C001-ADR-003 already brings `nix` on Unix through
  `process-wrap`.
- C001-IF-011 §6 is part of the approved spec: a mechanism other than `pathconf` changes it and
  needs a spec revision.
- The check runs once per path and check, inside permission evaluation, so it counts against the
  5 ms p95 step budget (C001-NFR-001).

**Key uncertainty.** `nix` wraps `geteuid` safely (`unistd::geteuid`, `Uid::is_root`), and also
`pathconf` (`unistd::pathconf`, with a closed `PathconfVar` enum). The analyst does not know whether
`PathconfVar` has a variant for Apple's `_PC_CASE_SENSITIVE`, which `libc` defines for Apple
targets. If the variant is missing, a safe `pathconf` call for this name is impossible without an
upstream change to `nix`. `rustix` wraps `geteuid`, but to the analyst's knowledge it does not wrap
`pathconf`.

**Out of scope.** The comparison itself (Unicode lowercasing, C001-IF-011 §6), path normalisation
(§8) and the Windows per-directory case flag, which the spec decides not to consult.

**Evidence.** C001-IF-011 §6 and §8; architecture.md §6.2 item 8. Crate facts come from the
analyst's general knowledge and are marked "to verify"; no web source was available.

## Criteria
| Criterion | Weight (%) |
|---|---|
| Conformance to the approved spec (C001-IF-011 §6, C001-REQ-0708) without a revision | 25 |
| Accuracy: the case decision follows the actual file system (Q-pathnorm-02) | 25 |
| Safe-code compliance (C001-CON-16) | 15 |
| Light dependencies (Principle 7) | 20 |
| Low effort and delivery risk (upstream timelines, verification) | 15 |

## Candidates
- **A. `nix` for both** — `unistd::geteuid().is_root()` and `unistd::pathconf(ancestor,
  PathconfVar::<case-sensitive variant>)` on macOS. Contingency if the variant is missing: propose
  it upstream. Until a `nix` release has it, the macOS check reports "unknown", the failure path
  that C001-IF-011 §6 already defines.
- **B. `nix` for the user ID + a read-only probe in `std` for macOS** — in the deepest existing
  ancestor, take an entry whose name has a letter, flip its case, and look up the flipped name with
  `symlink_metadata`. The same device and inode means case-insensitive; "not found", or a
  different file, means case-sensitive; no suitable entry or an error means unknown. Nothing is
  written. Changes the mechanism named in C001-IF-011 §6.
- **C. `libc` in a scoped `unsafe` module** — direct `geteuid()` and `pathconf()` calls.
- **D. macOS frameworks through `objc2-foundation`** — read the volume key
  `NSURLVolumeSupportsCaseSensitiveNamesKey` of an `NSURL` for the ancestor; `nix` for the user ID.
- **E. "Do less": no macOS query** — macOS is always "unknown" (both ways, stricter outcome); `nix`
  for the user ID. Changes C001-IF-011 §6.

The user-ID half is the same safe `nix` call in A, B, D and E. `rustix::process::geteuid` and
`uzers::get_effective_uid` are equivalent safe variants. `rustix` would add a second Unix crate
next to `nix`. `uzers` is a fork of `users`, which is reported unmaintained (to verify). Neither
changes the ranking.

## Scores
| Candidate | Spec conformance | Accuracy | Safe code | Light dependencies | Low effort and delivery risk | Weighted |
|---|---|---|---|---|---|---|
| A. `nix` for both | 4 | 5 | 5 | 5 | 2 | 4.30 |
| B. `nix` + `std` probe | 2 | 4 | 5 | 5 | 4 | 3.85 |
| C. `libc` with `unsafe` | 3 | 5 | 1 | 5 | 5 | 3.90 |
| D. `objc2-foundation` | 2 | 5 | 2 | 1 | 2 | 2.55 |
| E. macOS always unknown | 2 | 2 | 5 | 5 | 5 | 3.50 |

Justifications:

- **A.** Conformance 4: exactly the specified mechanism once the variant exists; until then the
  macOS check reports "unknown", which is the spec's own failure path but not its intent.
  Accuracy 5: the file system answers for itself (APFS and HFS+ case-sensitive volumes, and network
  volumes as far as their driver reports). Safe 5. Dependencies 5: `nix` is already in the tree
  (C001-ADR-003). Delivery 2: the variant may be missing, and an upstream change waits for a `nix`
  release.
- **B.** Conformance 2: replaces `pathconf` with a probe, which needs a revision of C001-IF-011 §6.
  Accuracy 4: it observes real lookup behaviour, mount points included when the device is checked,
  but it is inconclusive in an empty directory or one without a lettered entry (then "unknown").
  A directory without read permission falls back to probing the ancestor's own name in its parent.
  Safe 5. Dependencies 5: `std` only for the probe. Delivery 4: small and testable now.
- **C.** Conformance 3: the right call, but C001-IF-011 §6 asks for a safe wrapper. Accuracy 5.
  Safe 1: `unsafe` in a workspace crate, against C001-CON-16. Dependencies 5: `libc` is already in
  the tree. Delivery 5.
- **D.** Conformance 2: a different mechanism. Accuracy 5. Safe 2: reading the framework's
  extern key constants and the out-parameter call are likely `unsafe` in the bindings (to verify).
  Dependencies 1: `objc2` and `objc2-foundation` are large, for one query. Delivery 2.
- **E.** Conformance 2: never performs the check that C001-IF-011 §6 specifies, and departs from
  P-01's "follow the file system" answer (Q-pathnorm-02). Accuracy 2: on every macOS volume, case
  variants are handled by the stricter outcome, which adds prompts and denials but never approves
  more. Safe 5. Dependencies 5. Delivery 5.

Arithmetic (weights 0.25, 0.25, 0.15, 0.20, 0.15): A = 1.00 + 1.25 + 0.75 + 1.00 + 0.30 = 4.30;
B = 0.50 + 1.00 + 0.75 + 1.00 + 0.60 = 3.85; C = 0.75 + 1.25 + 0.15 + 1.00 + 0.75 = 3.90;
D = 0.50 + 1.25 + 0.30 + 0.20 + 0.30 = 2.55; E = 0.50 + 0.50 + 0.75 + 1.00 + 0.75 = 3.50.

## Sensitivity

A leads B by 0.45. The decisive fact is whether `nix`'s `PathconfVar` has the case-sensitive
variant. If verification shows it is missing and no `nix` release with it is expected within
CHG-001, A degrades to E's behaviour plus upstream work: conformance 3, accuracy 2, delivery 3,
so A = 0.75 + 0.50 + 0.75 + 1.00 + 0.45 = 3.45. B (3.85) then leads, at the price of a revision of
C001-IF-011 §6. That outcome is plausible, so the ADR records it as the contingency for P-01 to
confirm. C leads B only because of the safe-code criterion it fails; it stays rejected while
C001-CON-16 holds.

## Presented
1. A. `nix` for both, with the "unknown" interim if the variant is missing (recommended) — 4.30
2. B. `nix` + read-only `std` probe (needs a revision of C001-IF-011 §6) — 3.85
3. E. macOS always "unknown" (needs a revision of C001-IF-011 §6) — 3.50

## Recommendation

**A. `nix` for both queries**: it is the specified mechanism through the safe wrapper already in
the tree, with the spec's own "unknown" path as a secure interim. If the variant turns out to be
missing upstream, B is the fallback, and it needs a spec revision. No near tie: the margin to B is
0.45.

## Rejected
- C. `libc` with `unsafe` — breaks C001-CON-16 (would need a spec revision and a Principle 2
  justification).
- D. `objc2-foundation` — large macOS-only dependency for one query, and likely `unsafe` at the
  call site (to verify).
