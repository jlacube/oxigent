---
id: "C001-PLAN-QLOG"
artifact: plan/questions-log
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Questions log (20-plan)

## Round 1 — 2026-11-28

ADR decisions (step 2); options analyses by sdd-architect. All crate facts are from memory and
marked "to verify" in the ADRs (cargo deny, registry).

### Q-bashparser-01 — Which Bash parser should the permission engine use for Bash command analysis (C001-IF-011 §4.1)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-006)
- **Why it matters:** Parser-differential risk for deny rules (RK-6); dependency; first permission-engine task.
- **Options:**
  1. brush-parser + adapter (Recommended) — 3.85: bash-compatible shell's parser, pure Rust, MIT, pre-1.0; internal adapter keeps it swappable.
  2. tree-sitter-bash — 3.30: byte ranges, but a C runtime and error-recovering trees.
  3. Own parser — 3.05: no dependency, largest effort, highest divergence risk.
- **Rejected:** Word and operator splitters only — breaks C001-REQ-0728; yash-syntax — GPL, POSIX-only grammar.
- **Sources:** C001-OA-006, C001-ADR-002, C001-R-003, C001-IF-011
- **Answer:** brush-parser + adapter (Recommended)
- **Extracted instructions:** none

### Q-proctree-01 — Which mechanism should the process runner use to terminate Bash process trees (C001-IF-012 §9, C001-NFR-002)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-007)
- **Why it matters:** Dependency; whether children can escape the Windows Job Object; the Windows-native alternative needs unsafe code (C001-CON-16).
- **Options:**
  1. process-wrap (Recommended) — 4.45: process groups and Job Objects through safe APIs, race-free assignment, tokio support.
  2. std + nix + win32job — 3.50: lighter, but a spawn-then-assign race.
- **Rejected:** nix + windows-sys — unsafe fn breaks C001-CON-16; sysinfo process walk — misses orphans; taskkill — no Job Object, no emptiness signal.
- **Sources:** C001-OA-007, C001-ADR-003, C001-R-003, C001-CON-16
- **Answer:** process-wrap (Recommended)
- **Extracted instructions:** none

### Q-osquery-01 — How should the SDK read the effective user ID on Unix and the macOS case sensitivity of C001-IF-011 §6?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-008)
- **Why it matters:** Whether C001-IF-011 §6 is implemented as specified or needs a spec revision.
- **Options:**
  1. nix; macOS unknown fallback (Recommended) — 4.30: pathconf through nix; if nix lacks _PC_CASE_SENSITIVE, macOS uses the spec's unknown path until upstream adds it.
  2. nix + std case probe — 3.85: needs a revision of C001-IF-011 §6.
  3. macOS always unknown — 3.50: departs from Q-pathnorm-02; needs a spec revision.
- **Rejected:** libc with a scoped unsafe module — breaks C001-CON-16; objc2-foundation — large macOS-only dependency, likely unsafe.
- **Sources:** C001-OA-008, C001-ADR-008, C001-IF-011, Q-pathnorm-02
- **Answer:** nix; macOS unknown fallback (Recommended)
- **Extracted instructions:** none

### Q-terminal-01 — Which safe API should the CLI app use to flush terminal input and read the Windows virtual-terminal mode (C001-REQ-1244, C001-REQ-1248)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (C001-OA-009)
- **Why it matters:** CLI terminal dependencies and input model; direct FFI needs unsafe code (C001-CON-16).
- **Options:**
  1. nix + crossterm_winapi + winapi-util (Recommended) — 3.95: safe APIs, keeps the line-based reader; crossterm_winapi's old winapi dependency must pass RustSec.
  2. crossterm input layer — 3.20: raw mode replaces the line discipline; fails under mintty without a pseudo console.
- **Rejected:** Scoped unsafe FFI — breaks C001-CON-16; App-level discard only — breaks C001-REQ-1244.
- **Sources:** C001-OA-009, C001-ADR-010, C001-IF-004, C001-R-003
- **Answer:** nix + crossterm_winapi + winapi-util (Recommended)
- **Extracted instructions:** none

## Round 2 — 2026-11-28

### Q-mclient-01 — Which Messages API client and rustls crypto provider should oxigent-model use (C001-ADR-001)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-004)
- **Why it matters:** Settles C001-CON-14 (ideation OQ-2): HTTP dependency of C001-COMP-002, the TLS provider checked by C001-NFR-004/005, Windows build cost (RK-7, RK-11).
- **Options:**
  1. In-house on reqwest, ring (Recommended) — 4.70 (provider 4.00): own IF-014 behaviour, reqwest supplies pool, CONNECT and TLS wiring; ring advisory state to verify.
  2. In-house on hyper, ring — 4.55: smallest graph; own proxy-tunnelling and pool code.
  3. claudius, ring — 3.00: raw-event access and retry semantics unverified.
- **Rejected:** genai — 2.65, cannot show the raw event stream (C001-REQ-0123); agent-loop crates (rig-core, yoagent) — 1.65, conflict with C001-DEC-003.
- **Sources:** C001-OA-004, C001-R-002, C001-R-003, C001-IF-014, C001-CON-14
- **Answer:** In-house on reqwest, ring (Recommended)
- **Extracted instructions:** none

### Q-webfetchnet-01 — How should WebFetch implement host parsing, pinned name resolution, the proxy opt-in and the test connection seam (C001-ADR-009)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (C001-OA-005)
- **Why it matters:** Whether C001-REQ-0612's pinning and the C001-NFR-006 seam hold by construction.
- **Options:**
  1. Own connector on hyper (Recommended) — 4.50: pinning and the seam hold by construction; a few hundred lines.
  2. reqwest with hooks — 3.80: IP-literal hosts and proxies bypass the seam; hook unverified.
  3. ureq 3 — 3.25: a second, blocking HTTP stack.
- **Rejected:** Model client unchanged, literal-host checks only — 3.05, violates C001-REQ-0612 and C001-REQ-0628.
- **Sources:** C001-OA-005, C001-IF-012, C001-NFR-006, C001-REQ-0612, C001-REQ-0629
- **Answer:** Own connector on hyper (Recommended)
- **Extracted instructions:** none

### Q-jsonschema-01 — Which JSON Schema validator should check custom-tool schemas, tool inputs and the C001-NFR-011 output tests?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (C001-OA-010)
- **Why it matters:** A dependency in the input path of every tool call (C001-REQ-0303, 0304, 0751).
- **Options:**
  1. jsonschema, no net (Recommended) — 4.05: full 2020-12/draft-07; built without default features and with an in-memory-only retriever.
  2. boon — 3.80: small tree, one maintainer.
- **Rejected:** Own subset validator — violates C001-REQ-0303/0304; valico — no 2020-12; Messages API strict mode — violates C001-REQ-0751.
- **Sources:** C001-OA-010, C001-ADR-004, C001-IF-012, C001-NFR-006
- **Answer:** jsonschema, no net (Recommended)
- **Extracted instructions:** none

### Q-htmlmd-01 — Which HTML-to-Markdown converter should WebFetch use?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (C001-OA-011)
- **Why it matters:** The converter parses hostile web content; recursion can abort the host process (Principle 5); the most familiar crate has a forbidden licence.
- **Options:**
  1. htmd with a robustness gate (Recommended) — 3.90: adopted only if it handles 100 000 nested elements and a 10 MiB page; else the own converter.
  2. Own on html5ever — 3.80: ~400–700 lines.
  3. html2text — 3.60: terminal text, not Markdown.
- **Rejected:** fast_html2md — unclear licence history, MPL-2.0 deps; html2md — GPL (forbidden).
- **Sources:** C001-OA-011, C001-ADR-005, C001-REQ-0608, C001-AC-0608.1
- **Answer:** htmd with a robustness gate (Recommended)
- **Extracted instructions:** none

## Round 3 — 2026-11-28

### Q-search-01 — Which libraries should back the Glob and Grep tools and the gitignore-style Read and Edit permission patterns?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (C001-OA-012)
- **Why it matters:** Grep's parity with ripgrep (C001-IF-012 §8) and how the permission engine matches path rules (C001-IF-011 §3).
- **Options:**
  1. ripgrep crates + globset rules (Recommended) — 4.45: ripgrep semantics in-process; rules keep exactly C001-IF-011's grammar.
  2. ripgrep crates + gitignore rules — 4.30: brings undefined negation and directory-only rules.
  3. Lean own search loop — 3.25: own code differing from ripgrep.
- **Rejected:** wax for Glob and rules — two glob dialects, no gitignore semantics; Run the rg executable — violates C001-REQ-0451 and C001-CON-01.
- **Sources:** C001-OA-012, C001-ADR-006, C001-R-003, C001-IF-011
- **Answer:** ripgrep crates + globset rules (Recommended)
- **Extracted instructions:** none

### Q-cliparser-01 — Which argument parser should the oxigent binary use?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (C001-OA-013)
- **Why it matters:** Whether usage errors, exit codes and per-value escaping (C001-REQ-1235, 1242) are own code or come from a framework.
- **Options:**
  1. lexopt (Recommended) — 4.20: exact fit to C001-IF-004, no dependencies.
  2. clap 4 derive — 3.95: most extensible, heaviest; error text must be rebuilt to escape values.
- **Rejected:** bpaf — no fit gain, smaller community; argh — drops --flag=value; Own parser on std::env::args_os — every lexing edge case becomes own code.
- **Sources:** C001-OA-013, C001-ADR-007, C001-IF-004, C001-DEC-010
- **Answer:** lexopt (Recommended)
- **Extracted instructions:** none

## Round 4 — 2026-11-28

Spec-revision items found by the ADRs and the planner (10-strategy.md §4).

### Q-specrev-01 — When should the approved spec be revised for the plan answers that change it and for the ADR-derived constraints?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 3
- **Why it matters:** The ADRs and plan bind the implementation; the spec stays the single source of constraints only if these items are recorded in it. Broadened by the conductor from the planner's question to cover IF-012 §9/§10, IF-014 §2 and IF-004 as well as the ADR-derived items.
- **Options:**
  1. After Foundation milestone (Recommended) — decide now, bound by ADRs/plan; one /architect:revise spec after M-01 once C001-T-003 has verified the facts; affected tasks depend on that revision.
  2. Revise the spec now — reopen 10-spec before G3; G2 and G3 re-approved.
  3. Keep them in ADRs only — the spec stops being the single source.
- **Sources:** C001-ADR-001, 002, 004, 005, 006, 009, 010; 10-strategy.md §4 (planner hand-back)
- **Answer:** After Foundation milestone (Recommended)
- **Extracted instructions:** none

### Q-bashcwd-01 — Which mechanism should report the final working directory of a Bash command (C001-IF-012 §9's fd 3 needs unsafe pre_exec on Unix and is unreliable with Git Bash)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-T-052 (C001-REQ-0510..0513) cannot be built as specified without breaking C001-CON-16.
- **Options:**
  1. Temp file via env var (Recommended) — per-command file named in an environment variable; safe on Unix and Git Bash; no new dependency.
  2. Wrapper crate on Unix, file on Windows — extra dependency, two mechanisms.
  3. ADR for scoped unsafe — departs from C001-CON-16 and Principle 2.
- **Rejected:** Marker line on standard output — forgeable, mixes with bounded output (C001-REQ-0322).
- **Sources:** C001-ADR-003, C001-IF-012, C001-CON-16, C001-T-052
- **Answer:** Temp file via env var (Recommended)
- **Extracted instructions:** none

### Q-webfetchbody-01 — Should WebFetch cap the size of a downloaded page body?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** Conversion memory grows with the body; changes C001-IF-012 §10 and C001-T-064.
- **Options:**
  1. 10 MiB cap, too_large error (Recommended) — matches C001-ADR-005's robustness gate.
  2. No cap (as spec).
  3. Truncate at 10 MiB — misleading converted text.
- **Rejected:** Streamed conversion with an output cap — new own code.
- **Sources:** C001-ADR-005, C001-ADR-009, C001-IF-012, C001-T-064
- **Answer:** 10 MiB cap, too_large error (Recommended)
- **Extracted instructions:** none

### Q-webfetchcharset-01 — How should WebFetch decode an HTML body whose declared charset is not UTF-8?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** Decides the decoding step of C001-T-064.
- **Options:**
  1. Decode with encoding_rs (Recommended) — already in the graph via the ripgrep crates.
  2. UTF-8 only, U+FFFD — legacy pages show replacement characters.
  3. Refuse non-UTF-8 — loses pages.
- **Rejected:** Charset sniffing with chardetng — extra dependency, heuristic.
- **Sources:** C001-ADR-005, C001-ADR-009, C001-REQ-0412, C001-T-064
- **Answer:** Decode with encoding_rs (Recommended)
- **Extracted instructions:** none

## Round 5 — 2026-11-29

### Q-proxyscheme-01 — What should happen when HTTP_PROXY or HTTPS_PROXY holds a value that is not an http or https URL?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** Under C001-IF-014 §7 the failed connection would be retried 10 times; changes C001-IF-014 §2 and C001-T-011.
- **Options:**
  1. Config error at start (Recommended) — fail fast naming the variable, as C001-REQ-0237 does for an invalid base URL.
  2. Literal spec: retried — the user waits through the retry policy.
  3. Ignore with warning — traffic bypasses an intended proxy.
- **Rejected:** Support socks5 proxies — outside C001-ADR-001's feature set.
- **Sources:** C001-ADR-001, C001-IF-014, C001-REQ-0237, C001-T-011
- **Answer:** Config error at start (Recommended)
- **Extracted instructions:** none

### Q-mintty-01 — Under Git Bash's mintty without a pseudo console, should the terminal count as interpreting control sequences, so the CLI writes the restore sequence and flushes input best-effort?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** Under the literal rule no restore sequence is written in mintty; clarifies C001-IF-004 for C001-T-083.
- **Options:**
  1. Failed query = VT; best-effort (Recommended) — a failed console-mode query on a terminal handle counts as interpreting control sequences.
  2. Literal rule, residual risk.
  3. Detect MSYS pty names — undocumented convention.
- **Rejected:** Deny every prompt when console calls fail — CLI unusable in Git Bash.
- **Sources:** C001-ADR-010, C001-IF-004, C001-REQ-1244, C001-REQ-1248, C001-T-083
- **Answer:** Failed query = VT; best-effort (Recommended)
- **Extracted instructions:** none

## Round 6 — 2026-11-29

Questions from the plan review (90-critic-report.md CR-2, CR-4).

### Q-proxyscheme-02 — When an HTTP(S)_PROXY value that is not an http(s) URL appears only after session start (turn-start reload of the env settings key), or is met on WebFetch's opt-in proxy path, what should happen?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (critic CR-2)
- **Why it matters:** C001-T-011 builds a configuration error at session start (Q-proxyscheme-01) while C001-T-063 and C001-ADR-009 point 4 return network_failure; neither covers the reload case.
- **Options:**
  1. Same config error everywhere (Recommended) — one check in the shared proxy-rule function; a reload that introduces the value fails the next turn with the same error naming the variable.
  2. Start error, then network_failure — two outcomes for one input.
- **Rejected:** Ignore with a warning — rejected under Q-proxyscheme-01; Re-validate only at session start — keeps stale proxy settings, contradicts C001-ADR-001's rebuild on reload.
- **Sources:** C001-T-011, C001-T-063, C001-ADR-009, C001-ADR-001, C001-IF-014
- **Answer:** Same config error everywhere (Recommended)
- **Extracted instructions:** none

### Q-staffing-01 — How many implementers will build CHG-001 in parallel?
- **Blocking:** no · **Material:** no
- **Why it matters:** Sets the milestone-overlap rule and the calendar estimate (critic CR-4). The critic offered no recommendation; the conductor recommended "One implementer" for a non-commercial solo experiment.
- **Options:**
  1. One implementer (Recommended) — ~121 working days; strictly serial milestones.
  2. Two implementers — ≥ ~61 working days; overlapping milestones.
  3. Three or more — critical path binds.
- **Sources:** C001-RISK-002, C001-M-01, C001-T-100
- **Answer:** One implementer (Recommended)
- **Extracted instructions:** none

## Round 7 — 2026-12-02

Plan critic finding CR-23 (revision of 2026-12-02, `90-critic-report.md`).

### Q-redirfix-01 — When should defect D-012 be fixed within CHG-001?
- **Blocking:** no · **Material:** no
- **Why it matters:** the plan has no task, risk or estimate for D-012 (C001-REQ-0749, Bash redirection or `tee` targets), but C001-T-101 and the definition of change done require no open defect; from C001-M-06 the CLI's "allow always" (C001-T-085) would save a rule that never approves such a call.
- **Options:**
  1. Before M-06 (Recommended) — a small spec revision and one task at the end of C001-M-05; about one person-day and one more revision gate.
  2. In M-07 — `v0.1.0-alpha.6` ships the CLI with the gap.
- **Sources:** plan critic CR-23; D-012, Q-bashredirsuggest-01, C001-REQ-0749, C001-T-101, C001-T-085
- **Answer:** Before M-06 (Recommended)
- **Extracted instructions:** none

## Round 8 — 2026-12-05

Defect D-042 (raised by the implementer on C001-T-079; plan revision of 2026-12-05).

### Q-t079placement-01 — Where do the six C001-T-079 scenarios whose parts later tasks build run?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-079's `verified_by` holds C001-TS-1203, C001-TS-1205, C001-TS-1208, C001-TS-1292, C001-TS-1211 and the warning step of C001-TS-1306, whose parts C001-T-081, C001-T-084 and C001-T-087 build outside its `depends_on` closure (60-test-plan.md placement rule); C001-T-079 is blocked and every later C001-M-06 task except C001-T-082 depends on it.
- **Options:**
  1. Move all six (Recommended) — C001-TS-1203 to C001-T-081, C001-TS-1205 and C001-TS-1208 to C001-T-084, C001-TS-1292, C001-TS-1211 and the warning step of C001-TS-1306 to C001-T-087, as extensions of C001-TC-080; nothing of C001-T-087's stderr sink moves.
  2. Minimal warning writer — C001-T-079 builds a small stderr warning writer so C001-TS-1211 and the C001-TS-1306 warning stay; only four move, but a slice of C001-REQ-1232 is built early.
- **Sources:** D-042; C001-T-079, C001-T-081, C001-T-084, C001-T-087, C001-TC-080
- **Answer:** Move all six (Recommended)
- **Extracted instructions:** none

### Q-connectorrecords-01 — May C001-TS-1322 and C001-TS-1323 observe the connector fact through the proxy's request count?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** the scenarios say "the test connector records …", but the CLI binary runs in its own process, so its connector records cannot be read from the test; the implementer asserts the same fact through the proxy (1 request on the proxy rows, 0 on the direct rows).
- **Options:**
  1. Accept proxy count (Recommended) — same fact, recorded in the C001-T-079 report and the C001-TC-080 note; no ADR or spec change.
  2. Add a record-file field — the binary writes its records to a file named in the test-connector table; amends C001-ADR-009 point 6 and adds work to C001-T-079.
- **Rejected:** reword the Then steps of C001-TS-1322 and C001-TS-1323 in a spec revision — a G2 revision for wording only, while the asserted fact is the same; run those scenarios in-process through the SDK instead of the binary — they are CLI scenarios and would no longer cover the CLI path.
- **Sources:** D-042 hand-off notes 1 and 2; C001-ADR-009 point 6
- **Answer:** Accept proxy count (Recommended)
- **Extracted instructions:** none

## Round 9 — 2026-12-05

Planner hand-back on D-042 (sizing rule of `10-strategy.md` §6).

### Q-t087size-01 — Keep C001-T-087 as one task at 26 scenario entries, or split it now?
- **Blocking:** yes · **Material:** no
- **Why it matters:** after D-042, C001-T-087 lists 25 whole scenarios plus the warning step of C001-TS-1306, above the 24-scenario split threshold of the sizing rule; a split adds a task, edges and about 0.5 to 1 person-day.
- **Options:**
  1. Keep one L task (Recommended) — the added scenarios assert the error report, warning sink and exit codes that C001-T-087 builds anyway; as Q-t134size-01, stop at a commit boundary and split off the remaining test cases if its 2 days run out.
  2. Split C001-T-087 now — follows the rule literally; a new task ID, edges and another G3 item.
- **Sources:** planner hand-back (D-042); Q-t079placement-01, Q-t134size-01, C001-T-087, C001-RISK-031
- **Answer:** Keep one L task (Recommended)
- **Extracted instructions:** none

## Round 10 — 2026-12-05

Plan critic finding CR-49 (D-042 re-review, `90-critic-report.md`).

### Q-clidenials-01 — Where are the "result lists … permission denial" steps of C001-TS-1209 and C001-TS-1210 checked?
- **Blocking:** no · **Material:** no
- **Why it matters:** only the `json` output built by C001-T-081 shows the result's denial list; C001-T-079's tests check error tool results instead, so reporting C001-T-079 done as built would count two steps no CLI test asserts (CR-49).
- **Options:**
  1. Move both to T-081 (Recommended) — placement rule and the C001-TS-1259 precedent; C001-T-081 adds `json` runs reading `permission_denials` to the tests already written; C001-T-079 done with 17 scenarios, C001-T-081 at 17 and still L.
  2. Accept tool-result check — C001-T-079 done now; the error tool result (or the created file) stands for the denial list, first checked on the CLI by C001-TS-1259.
- **Sources:** critic CR-49; C001-T-079, C001-T-081, C001-TC-080, C001-TS-1209, C001-TS-1210, C001-TS-1259, Q-connectorrecords-01
- **Answer:** Move both to T-081 (Recommended)
- **Extracted instructions:** none

## Round 11 — 2026-12-05

Defect D-043 (raised by the implementer on C001-T-081); asked with 10-spec questions-log Round 40.

### Q-t081placement-01 — Where do the four C001-T-081 scenarios whose steps need later tasks run?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-081 (C001-TC-083, `cli_json.rs`) holds C001-TS-1216 (line-based conversation, C001-T-084), C001-TS-1224 (terminal permission prompt, C001-T-085) and the standard-error steps of C001-TS-1215 and C001-TS-1223 (error report and warning sink, C001-T-087), outside its `depends_on` closure (placement rule of `60-test-plan.md`); C001-T-081 is blocked.
- **Options:**
  1. Move as proposed (Recommended) — C001-TS-1216 to C001-T-084, C001-TS-1224 to C001-T-085, the standard-error steps of C001-TS-1215 and C001-TS-1223 to C001-T-087, all as C001-TC-083 extensions in `cli_json.rs`; C001-T-081 keeps the rest and is accepted as built.
  2. Keep, check stdout only — the standard-error and terminal steps stay untested at CLI level.
- **Sources:** D-043; C001-T-081, C001-T-084, C001-T-085, C001-T-087, C001-TC-083; precedent D-042 (Rounds 8 and 10)
- **Answer:** Move as proposed (Recommended)
- **Extracted instructions:** none

## Round 12 — 2026-12-05

Planner and test-designer hand-backs of the D-043 and D-044 plan revision.

### Q-ctrlmeasureprobe-01 — How does the Windows ConPTY measurement of Q-ctrlwindowsmeasure-01 run, given that none of C001-TS-1301, C001-TS-1302, C001-TS-1320 or C001-TS-1321 can run as written in C001-T-083?
- **Blocking:** no · **Material:** no
- **Why it matters:** their standard-error parts are built by C001-T-085 and C001-T-087; as planned, C001-T-083 could not carry out the measurement and would stall.
- **Options:**
  1. Probe in T-083 (Recommended) — C001-T-083 runs the C001-TS-1321 setup on the binary as built under its Windows pty harness (a usage error writes escaped text to a terminal standard error) and records whether standard output is captured apart from the terminal, the raw bytes ConPTY adds, and whether escaped text survives; same timing, not a scenario as written.
  2. Run TS-1302 at T-085 — the first scenario runnable as written; later than decided and adds work to a critical-path task.
- **Sources:** test-designer hand-back; Q-ctrlwindowsmeasure-01, D-044, C001-TC-084, C001-T-083
- **Answer:** Probe in T-083 (Recommended)
- **Extracted instructions:** none

### Q-ts1215exit-01 — Does the exit-status step (`<F>`) of C001-TS-1215 move to C001-T-087 with its standard-error step?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-T-087 builds the exit-code mapping (the reason C001-TS-1292 moved under D-042); Q-t081placement-01 named only the standard-error steps.
- **Options:**
  1. Move it to T-087 (Recommended) — placement rule; C001-T-081 keeps only the json/stdout step of C001-TS-1215.
  2. Keep it in T-081 — only if it already passes as built in e48a65e.
- **Sources:** test-designer hand-back; D-043, C001-TS-1215, C001-T-081, C001-T-087
- **Answer:** Move it to T-087 (Recommended)
- **Extracted instructions:** none

### Q-t087size-02 — Keep C001-T-087 as one task at 28 entries plus one Windows unit check?
- **Blocking:** no · **Material:** no
- **Why it matters:** Q-t087size-01 kept it one L task at 26 entries; D-043 and the D-044 check (5) part add more, above the 24-scenario split threshold.
- **Options:**
  1. Keep one L task (Recommended) — the added entries assert code C001-T-087 builds anyway; the overrun rule of C001-RISK-031 still applies.
  2. Split it now — a follow-up task, a new ID, edges and about 0.5 to 1 person-day.
- **Sources:** planner and test-designer hand-backs; Q-t087size-01, C001-RISK-031
- **Answer:** Keep one L task (Recommended)
- **Extracted instructions:** none

## Round 13 — 2026-12-05

D-046, raised by the implementer on C001-T-084; fifth placement defect of the same class (D-004, D-016, D-042, D-043).

### Q-d046sweep-01 — How should D-046 be resolved?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-084 lists C001-TS-1310, C001-TS-1314 and C001-TS-1324, whose parts come from C001-T-085, C001-T-086 and C001-T-106, which depend on C001-T-084; every remaining C001-M-06 task waits on it, and each placement fix so far looked only at the reported task.
- **Options:**
  1. Sweep, then one fix (Recommended) — check every scenario of the open tasks against its task's depends_on closure, then fix D-046 and every other finding in one plan revision and one gate.
  2. Move the three only — the implementer's proposal; quickest, but the same fault may remain in C001-T-085 to C001-T-088.
- **Sources:** implementer report 2026-12-05 22:45; D-046, C001-T-084
- **Answer:** Sweep, then one fix (Recommended)
- **Extracted instructions:** none

### Q-errreport084-01 — Is the ERR-CLI-006 error report built in C001-T-084 for C001-REQ-1213 and C001-TS-1233 acceptable, with C001-T-087 reusing it for single-turn runs?
- **Blocking:** no · **Material:** no
- **Why it matters:** the plan gives the C001-REQ-1232 format to C001-T-087; C001-T-084 needed it first for the conversation.
- **Options:**
  1. Accept as built (Recommended) — the revision records that C001-T-084 builds the report and C001-T-087 reuses it.
  2. Move it to C001-T-087 — C001-TS-1233 moves too; C001-T-087 grows further.
- **Sources:** implementer report 2026-12-05 22:45; C001-T-084, C001-T-087
- **Answer:** Accept as built (Recommended)
- **Extracted instructions:** none

## Round 14 — 2026-12-05

How to stop the placement defect class (P-01: "anything we can do to fix the tasks thinggy").

### Q-needscolumn-01 — Should each test row in 20-plan/60-test-plan.md list every requirement its steps use, so that placement becomes a simple lookup?
- **Blocking:** no · **Material:** no
- **Why it matters:** placement follows the scenario's own requirement; steps that use other requirements (for example C001-TS-1314 rows needing C001-REQ-1214) are recorded nowhere, so neither lint nor the critic can see them.
- **Options:**
  1. Add it in this revision (Recommended) — the test designer fills it in for the scenarios of the open tasks during the D-046 fix; the critic and G3 check placement against it.
  2. No, sweep only — the same fault can come back.
- **Sources:** conductor analysis of D-004, D-016, D-042, D-043, D-046
- **Answer:** Add it in this revision (Recommended)
- **Extracted instructions:** none

### Q-pluginproposal-01 — Should the conductor write a proposal for the architect plugin (a placement check in the sdd tool, plus an always-on placement check in the critic's plan review)?
- **Blocking:** no · **Material:** no
- **Why it matters:** the plugin is outside this repository; a proposal lets P-01 make the check automatic for future changes.
- **Options:**
  1. Write the proposal (Recommended) — one short note under .sdd/.
  2. Not now — fix this change only.
- **Sources:** conductor analysis
- **Answer:** Write the proposal (Recommended)
- **Extracted instructions:** none

## Round 15 — 2026-12-05

Findings of the D-046 placement sweep (critic CR-59 to CR-67). Q-ts1289exit-01 and Q-ts0823cli-01 of the same round are spec questions, logged in 10-spec questions-log Round 43.

### Q-connectorrecords-02 — How do C001-TS-1236 and C001-TS-1249 (and the CLI variant of C001-T-092) observe that the CLI binary makes no connection?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (as Q-connectorrecords-01)
- **Why it matters:** the binary runs in its own process, so its connector records cannot be read from the test; C001-T-085 and C001-T-086 would stall as C001-T-079 did (critic CR-66).
- **Options:**
  1. Local recording server (Recommended) — the test-connector table routes the host to a local server that counts accepted connections (0 expected); same approach as the accepted proxy count; no spec or ADR change.
  2. Record-file field — the binary writes its records to a file named in the test-connector table; amends C001-ADR-009 point 6, adds work before C001-T-085.
- **Rejected:** reword the Then steps in a spec revision — wording only, same fact; run in-process through the SDK — would no longer cover the CLI path.
- **Sources:** critic CR-66; C001-TS-1236, C001-TS-1249, C001-T-092; Q-connectorrecords-01
- **Answer:** Local recording server (Recommended)
- **Extracted instructions:** none

### Q-t086edge-01 — Should C001-T-086 depend on C001-T-087, so that C001-TS-1247, 1249, 1300 and 1319 have the standard-error warning sink?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the sink is built by C001-T-087, outside the closure of C001-T-086 (critic CR-62).
- **Options:**
  1. Add the dependency (Recommended) — acyclic; off the critical path; the scenarios stay in C001-T-086.
  2. Move the four to T-087 — C001-T-087 from 28 to 32 entries, past Q-t087size-02.
- **Sources:** critic CR-62; C001-T-086, C001-T-087
- **Answer:** Add the dependency (Recommended)
- **Extracted instructions:** none

## Round 16 — 2026-12-06

Findings of the D-046 to D-048 re-review (plan critic CR-68 to CR-73, spec critic CR-113 to CR-117).

### Q-t084step3-01 — C001-T-084 (b87b7a5) lacks the queue hook and the prompt-answer bypass of its step 3, which C001-T-085, C001-T-086 and C001-T-106 rely on. Where does that work go?
- **Blocking:** yes · **Material:** no
- **Why it matters:** on Linux and macOS, a prompt's answer would land in the type-ahead queue and be sent as a message (C001-REQ-1245); no open task's Targets name the work (critic CR-68).
- **Options:**
  1. Finish it in T-084 (Recommended) — C001-T-084 stays open until step 3 is built in input.rs and conversation.rs with module-level tests on both platforms.
  2. Move it to T-085 — C001-T-084 reported done now; C001-T-085 takes the work and C001-REQ-1245.
- **Sources:** critic CR-68; C001-T-084, C001-T-085
- **Answer:** Finish it in T-084 (Recommended)
- **Extracted instructions:** none

### Q-minorfixes-01 — Fix the ten minor findings (spec CR-113 to CR-117, plan CR-70 to CR-73 and note 4) in this revision, before the gates?
- **Blocking:** no · **Material:** no
- **Why it matters:** they are wording and reference fixes; leaving them open carries them to a later revision.
- **Options:**
  1. Fix all now (Recommended) — one more author pass; the conductor verifies the changes instead of another critic run.
  2. Fix only the majors — minors stay open in the critic reports.
- **Sources:** critic CR-68 to CR-73, CR-113 to CR-117
- **Answer:** Fix all now (Recommended)
- **Extracted instructions:** none

## Round 17 — 2026-12-06

Scenario-wording sweep of the 22 open tasks (`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md`), asked before this revision opened; the spec questions of the same rounds are in 10-spec Rounds 45 to 47.

### Q-oraclebudget-01 — What spend ceiling applies to the real-API runs of C001-M-07, and does the oracle side bill the API key or the operator's Claude subscription?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-RISK-015 triggers on spend "P-01 accepts" but no value exists; the runners need a ceiling and a stop rule (SW-C-02).
- **Options:**
  1. Ceiling, both on key (Recommended) — both sides on the API key; cost estimate before each dispatch; stop at the ceiling.
  2. Oracle on subscription — roughly halves API spend; another credential path, stated in the parity notes.
  3. No ceiling — spend recorded per run; credit may run out before C001-T-112.
- **Sources:** SW-C-02; C001-RISK-015, C001-NFR-016, C001-T-096, C001-T-097, C001-T-112
- **Answer:** Ceiling, both on key (Recommended)
- **Extracted instructions:** none

### Q-oracleceiling-01 — Which ceiling should the C001-M-07 runners stop at?
- **Blocking:** yes · **Material:** no
- **Why it matters:** sets the value of the Q-oraclebudget-01 ceiling and of the C001-RISK-015 trigger.
- **Options:**
  1. $80 total (Recommended) — about $20 of the $100 credit kept as a reserve; one shared ceiling for all runners.
  2. All credit left — most room; nothing left for a later smoke test.
  3. $50 total — keeps half; may stop the evaluation or the C001-T-112 rework early.
- **Sources:** SW-C-02; C001-RISK-015
- **Answer:** $80 total (Recommended)
- **Extracted instructions:** none

## Round 18 — 2026-12-06

Plan critic CR-74 (scenario-sweep re-review) and defect D-050 (implementer, 0c42371).

### Q-sweepcli-01 — Who updates the done CLI tests to the CAP-12 scenarios revised at G2 (065fd8e) and builds the harness rules (canonical `<home>`, default "OK" answer)?
- **Blocking:** yes · **Material:** no
- **Why it matters:** no task's Targets hold this work, so the C001-M-06 exit cannot be met as planned (CR-74).
- **Options:**
  1. One new M-06 task (Recommended) — after C001-T-085, T-086, T-087 and T-106; done tasks keep their reports; 0.5 to 1 day, off the critical path.
  2. Reopen T-085 and T-087 — no new task; two done tasks reopen.
- **Sources:** critic CR-74; C001-T-085, C001-T-086, C001-T-087, C001-T-106, C001-TC-079
- **Answer:** One new M-06 task (Recommended)
- **Extracted instructions:** none

### Q-d050-01 — C001-TS-1302 and C001-TS-1328 cannot be driven from oxigent-it (no CLI library target); the implementer built them as cfg(unix) handler unit tests with a writer capture. How is D-050 settled?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-086 and C001-T-106 are blocked on D-050.
- **Options:**
  1. Accept as built (Recommended) — the plan names the unit tests in `prompts/permission.rs` and `prompts/trust.rs`; same pattern as the D-045 fix; no code change.
  2. Add a CLI library target — restructures the CLI crate and its tests.
- **Sources:** D-050; C001-TS-1302, C001-TS-1328, C001-T-086, C001-T-106
- **Answer:** Accept as built (Recommended)
- **Extracted instructions:** none

## Round 19 — 2026-12-06

Defect D-051 (implementer, 93d63ee).

### Q-d051-01 — The slow-tests job of C001-T-102 runs every ignored test, so it also runs the two real-API smoke tests of C001-T-105, which fail without a key on the three platforms and block the C001-M-06 exit criterion. Which fix should the plan revision specify?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the M-06 exit criterion (latest slow-tests green, 75-rollout step 1) cannot be met; nothing is spent (the tests fail at the key check).
- **Options:**
  1. Skip real_api_ (Recommended) — slow-tests runs with `--skip real_api_`, and the plan adds a rule that every real-API test name starts with `real_api_`; one CI line, the smoke tests stay as they are, and M-07's oracle tests follow the same rule.
  2. Cargo feature gate — the real-API tests compile only with a `real-api` feature, which api-smoke enables; changes T-105's test file and workflow, and M-07 needs the same feature.
  3. Return early without key — smallest code change, but an api-smoke run with a missing secret would show green while testing nothing.
- **Sources:** D-051; C001-T-102, C001-T-105, 60-test-plan §7
- **Answer:** Skip real_api_ (Recommended)
- **Extracted instructions:** none

## Round 20 — 2026-12-06

Test-designer question raised by the D-051 revision.

### Q-slownfr-01 — The slow-tests job also runs the #[ignore = "nfr"] loops (the 200-run loop of C001-TS-0906 today; the loops of C001-T-090 and C001-T-093 in M-07) in a debug build. Should slow-tests skip them too?
- **Blocking:** no · **Material:** no
- **Why it matters:** the loops are timed for the release build of the nfr job; in a debug build the 1000 ms threshold of C001-TC-092 may fail in slow-tests and block a milestone tag, as D-051 did.
- **Options:**
  1. Second rule nfr_loop (Recommended) — every NFR loop test name contains nfr_loop and slow-tests adds --skip nfr_loop; C001-T-138 renames the TS-0906 loop test and adjusts the nfr job filter in ci.yml.
  2. Keep as built — C001-T-090 and C001-T-093 must show their loops also pass in a debug build, or a defect is raised when they land.
- **Sources:** D-051, Q-d051-01, C001-T-102, C001-T-090, C001-T-093, C001-TC-092, C001-TC-096
- **Answer:** Second rule nfr_loop (Recommended)
- **Extracted instructions:** none

## Round 21 — 2026-12-06

Defects D-053 and D-052 (implementer), asked while 10-spec is in revision for the CLI session additions (10-spec Round 48) and D-054 (10-spec Round 49).

### Q-d053-01 — The Bash spill file gets mode 0644 under umask 0022 (bash/output.rs bounded() uses std::fs::write); the fix is outside C001-T-093's targets and C001-T-093 is blocked. Who fixes it?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-NFR-007 / C001-REQ-0907 fail on Linux and macOS; C001-T-093 blocked.
- **Options:**
  1. Extend C001-T-093 (Recommended) — bash/output.rs added to its Targets; its failing nfr007 mode check is the test-first evidence.
  2. New fix task — separate small M-07 task with a Bash-spill variant of TS-0911; C001-T-093 depends on it.
- **Sources:** D-053; C001-T-093; C001-TS-0911
- **Answer:** Extend C001-T-093 (Recommended)
- **Extracted instructions:** none

### Q-d052-01 — CLI terminal tests on Windows hang for 90 s intermittently (TS-0823 twice, TS-1237 twice) and stop the Windows test job early. How does the plan handle it?
- **Blocking:** no · **Material:** no
- **Why it matters:** Windows evidence of later test binaries goes missing; cause unknown (CLI or harness).
- **Options:**
  1. Investigation task (Recommended) — new M-07 task: on a hang, dump the PTY transcript and process state, find CLI or harness fault, fix; Windows test job gets --no-fail-fast.
  2. Retry + investigate — same, with one retry on Windows meanwhile.
  3. Watch only — no task.
- **Sources:** D-052; C001-T-086, C001-T-085, C001-TS-0823, C001-TS-1237
- **Answer:** Investigation task (Recommended)
- **Extracted instructions:** none

## Round 22 — 2026-12-07

Planner question on C001-T-139.

### Q-cievidence-01 — How many consecutive green Windows CI runs on the fix commit close D-052 in C001-T-139?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-T-139 Done-when and the CI time before the CLI session tasks start.
- **Options:**
  1. 10 runs (Recommended) — hangs came within a few runs; 10 clean runs make a remaining fault at that rate unlikely.
  2. 5 runs — half the CI time; a 1-in-5-to-10 fault could pass.
- **Sources:** D-052, Q-d052-01, C001-T-139
- **Answer:** 10 runs (Recommended)
- **Extracted instructions:** none

## Round 23 — 2026-12-07

Plan critic question (CR-89).

### Q-d052repro-01 — If the Windows CLI hang does not reproduce in C001-T-139's 60 loop iterations, how does C001-T-139 end and what happens to D-052?
- **Blocking:** yes · **Material:** no
- **Why it matters:** neither Done-when branch, the C001-M-07 exit nor the alpha.7 Windows evidence check can be met in that case (CR-89).
- **Options:**
  1. Done, close as not reproduced (Recommended) — done with the hang report, --no-fail-fast and 10 consecutive green Windows runs on its last commit; D-052 closes as not reproduced; a later hang reopens it with its report (C001-RISK-021 trigger).
  2. Blocked, P-01 decides then — no defect closes without a cause; M-07 exit and alpha.7 wait.
  3. Done, D-052 stays open — closed or waived at the implementation gate; needs a waiver path.
- **Sources:** C001-T-139, D-052, Q-cievidence-01, C001-M-07
- **Answer:** Done, close as not reproduced (Recommended)
- **Extracted instructions:** none

## Round 24 — 2026-12-07

Defect D-055 (implementer, head 875fd5e, ci run 47747510186): the plan order cannot proceed after spec G2 9da6ea8. The args.rs help test stays red until C001-T-142, the doc job until C001-T-140, and C001-T-142 depends on C001-T-139, whose counted runs need green Windows legs.

### Q-d055-01 — D-055: the plan can't move forward. The args.rs help test stays red until C001-T-142, which depends on C001-T-139, whose 10 counted runs need green legs. How should the plan be reordered?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5
- **Why it matters:** C001-T-093, C001-T-094 and C001-T-139 are blocked; no later task can finish on green CI.
- **Options:**
  1. A: session tasks first (Recommended) — Order: T-140, T-141, T-142, T-143, T-144, then the 10 counted runs on the commit that reports T-144 done. T-142 to T-144 depend only on T-139 steps 1 and 2 (done). No time spent waiting, and the counted runs also cover the new terminal tests; D-052 closes last (about 5 to 7 days).
  2. B: minimum forward — Order: T-140, T-141, T-142, then the 10 counted runs, then T-143 and T-144 (which still depend on T-139 done). D-052 closes about 2 to 3 days sooner, but T-143 and T-144 wait on the counted-run CI time.
  3. C: waiver, no reorder — Counted runs and T-093/T-094 accept a red leg when its only failure is the args.rs help test. No plan change, but it weakens the evidence rules, and Linux/macOS NFR-007 stays unproven until later.
- **Rejected:** temporary spec revert of the IF-004 synopsis and the signature sheet — a new G2 and G3 only to undo them again; stubs for the C001-T-140 items or ignoring the args.rs test — forbidden (working around a defect in code).
- **Sources:** D-055 (implementer options A, B, C); C001-T-139, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144; `handoff.md` rules "CLI session additions" and "Defects D-052, D-053 and D-054". Conductor correction: C001-T-142 also depends on C001-T-141 (TS-1382 lock watch), so option B includes C001-T-141.
- **Answer:** A: session tasks first (Recommended)
- **Extracted instructions:** none

### Q-d055evidence-01 — While D-055 holds, CI legs stay red until T-142 lands. What evidence closes T-093 (D-053), T-094, T-140 and T-141?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the Done-when evidence of four tasks and the closing time of D-053.
- **Options:**
  1. First all-green run (Recommended) — Each is reported done in the first ci run after T-142 where every leg is green and its tests passed on Linux and macOS, recorded by run ID; no extra run is needed. D-053 closes then (about 2 to 3 days).
  2. No-fail-fast, args.rs only — --no-fail-fast is added to the Linux and macOS test legs now, and a run whose only failure is the args.rs help test counts. D-053 closes sooner, but a red leg then counts as evidence.
- **Sources:** D-055 (implementer question "dedicated run or first green run"); C001-T-093, C001-T-094, C001-T-140, C001-T-141
- **Answer:** First all-green run (Recommended)
- **Extracted instructions:** none

### Q-oracleroute-01 — For the C001-T-096 TS-01015 run (at most $0.028 of the $80 ceiling), which route should the oracle take?
- **Blocking:** no · **Material:** no
- **Why it matters:** what P-01 sets up before the operator runs of C001-T-096 and the closing of D-054.
- **Options:**
  1. CI route (Recommended) — You add the API key as a repository secret in GitHub settings (it never enters this session), and oracle.yml reaches main through a small PR so it can be dispatched there; the pinned versions live in the workflow.
  2. Local route — You install Claude Code 2.1.332 and rg 14.1.1 on your machine and run the driver with the key in your own shell. main is untouched, but a pinned Claude Code changes the version you use day to day.
- **Sources:** D-055 report (C001-T-096 prerequisites); C001-T-096 state note; D-054
- **Answer:** CI route (Recommended)
- **Extracted instructions:** none

## Round 25 — 2026-12-07

Plan critic re-review of the D-055 revision (CR-97, CR-98) and the planner's open point on D-055.

### Q-t139early-01 — Critic CR-97 and CR-98 found that the deadlock can come back. C001-T-139 now runs after T-144, yet two failures only T-139 can fix would block the green run T-144 needs: its harness code failing on Linux/macOS in the first run after T-142, or a recurring D-052 hang. May C001-T-139 commit early in those two cases?
- **Blocking:** yes · **Material:** no
- **Why it matters:** without it, either failure leaves C001-T-140 to C001-T-144 without an all-green run while the only task allowed to fix it comes after C001-T-144 (CR-97, CR-98).
- **Options:**
  1. Yes, at once (Recommended) — T-139 fixes its step-1 code, or runs steps 2 and 3 for a hang that recurs on a done task's test, under its own ID the day it shows; its 10 counted runs still follow T-144, so option A stands. A timeout in a test that the running task added is that task's own failure, not D-052.
  2. No, decide each case — T-139 stays strictly after T-144; each such failure becomes a new defect, and the session task waits for your decision.
- **Sources:** critic CR-97, CR-98 (Q-t139early-01); C001-T-139, C001-T-142, C001-T-144; Q-d055-01, Q-d055evidence-01
- **Answer:** Yes, at once (Recommended)
- **Extracted instructions:** none

### Q-d055close-01 — When should D-055 (the plan-order deadlock) be closed?
- **Blocking:** no · **Material:** no
- **Why it matters:** the hand-off has no closing rule for D-055, and C001-T-101 needs no open defect (critic CR-102).
- **Options:**
  1. At this G3 approval (Recommended) — D-055 is a plan defect, and the approved reorder removes it; the evidence then follows the task rules, as for D-051.
  2. On the first all-green run — It closes only once the red legs are shown gone, so a plan defect stays open through T-140 to T-142.
- **Sources:** planner hand-back (Q-d055close-01); critic CR-102; D-055
- **Answer:** At this G3 approval (Recommended)
- **Extracted instructions:** none

## Round 26 — 2026-12-07

Implementer report: the D-052 hang recurred on main's code. PR #13 (oracle.yml only, no code change), ci run 47769870441 attempt 1, test (windows-latest): `cli_trust_ts_0823_a_full_cli_session_leaves_claude_folders_untouched` timed out waiting 90 s for "One done." with no output (`cli_trust.rs:690`). main has no C001-T-139 hang reports, so there is no report. The failed job was rerun as attempt 2. The CLI has no command to add evidence to an open defect, so this run is recorded here and in C001-T-139 as D-052 evidence.

### Q-d052recur-01 — D-052 hang recurred on main's code (PR #13, ci 47769870441 attempt 1, cli_trust TS-0823, no output, no hang report since main lacks T-139's reports). The 60-iteration loop on the hardening branch was green, so the loop doesn't trigger it. Can D-052 still close as "not reproduced"?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Q-d052repro-01 let C001-T-139 close D-052 as "not reproduced" after 60 green iterations; the hang has now been seen again in CI.
- **Options:**
  1. No, find the cause (Recommended) — "Not reproduced" is dropped; the hang is real. T-139 runs steps 2 and 3 now under its own ID (Round 25 "at once"), on the branch with hang reports, triggering it the way CI does (the full Windows test step, not an isolated loop), time-boxed as its task file says; D-052 closes as fixed or through an outside-cause defect you rule on.
  2. Keep the plan, record it — The run is added to D-052's evidence; "not reproduced" stays possible on the 10 counted runs after T-144. Cheaper, but D-052 could close while the fault is known to exist.
  3. Record, wait for a report — Not reproduced is dropped, but T-139 waits until a hang occurs on the branch with a hang report (from T-140 to T-144 runs) before steps 2 and 3. No search time now; the cause is found only if the hang shows up again.
- **Sources:** implementer report (ci 47769870441); D-052; C001-T-139; Q-d052repro-01; Q-t139early-01
- **Answer:** 1 + maybe look at excluding windows CI host runs for a while. cost a lot of time and effort. maybe targetted tests exclusion on windows CI tests
- **Extracted instructions:**
  - "maybe look at excluding windows CI host runs for a while … maybe targetted tests exclusion on windows CI tests" → an options analysis of reducing the Windows CI cost while D-052 is open (whole Windows legs vs targeted tests), asked as Q-d052windows-01 in Round 27, because it changes the D-052 rule "the test is not marked ignored" and the Windows evidence of C001-M-07.

## Round 27 — 2026-12-07

Follow-up of the extracted instruction of Q-d052recur-01 (Round 26).

### Q-d052windows-01 — Following your note on D-052: Windows CI hangs cost a lot of time. While D-052 is open (C001-T-139 now hunting the cause), how should Windows CI be reduced?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (conductor analysis, this round)
- **Why it matters:** it changes the D-052 rule "the test is not marked ignored", the blocking Windows evidence of C001-M-07 and the counted runs of C001-T-139.
- **Options:**
  1. Targeted: CLI tests apart (Recommended) — The blocking Windows test leg skips only the oxigent-it CLI terminal tests (cli_*); a separate non-blocking Windows job runs them with hang reports. A timeout there goes to D-052, and no test is marked ignored. All other Windows evidence stays blocking, and the CLI tests rejoin the leg when D-052 closes.
  2. Windows off PRs for a while — Both Windows jobs run only nightly or on dispatch until D-052 closes. The most time saved, but Windows regressions of T-093 to T-144 are found late and every M-07 Windows evidence waits.
  3. No exclusion — Keep both Windows legs blocking and rerun a hung job by hand. The strongest evidence, but the time and effort stay the same.
- **Rejected:** `#[ignore]` on TS-0823 and TS-1237 only — removes C001-T-139's reproduction targets, against the D-052 rule, and the hang already hit two different tests; automatic retry of a timed-out test — hides the fault.
- **Sources:** Q-d052recur-01 extracted instruction; D-052; C001-T-139; `.github/workflows/ci.yml` (Windows `test` step `:104-114`, `test-windows-no-gitbash` `:159`)
- **Answer:** Targeted: CLI tests apart (Recommended)
- **Extracted instructions:** none

## Round 28 — 2026-12-07

Planner question from the Rounds 26 and 27 pass.

### Q-d052order-01 — C001-T-139's one-day time box may run out before it finds the D-052 cause; it then stops (blocked, D-052 open) until you decide. Should C001-T-140 and the session tasks go on meanwhile, without waiting for your decision?
- **Blocking:** no · **Material:** no
- **Why it matters:** whether the session tasks stand still while P-01 considers a stopped C001-T-139 or an outside-cause defect (handoff rule "D-052 recurrence and the Windows CLI job", point 2; `10-strategy.md` §4.8).
- **Options:**
  1. Go on with T-140 (Recommended) — The non-blocking Windows CLI job keeps hangs out of the blocking legs, so the session tasks still reach all-green runs; your decision then only shapes T-139's next step.
  2. Wait for your decision — The search and its outcome stay ahead of every later commit, but the session tasks stand idle until you decide.
- **Sources:** planner (Q-d052order-01); Q-d052recur-01, Q-d052windows-01; C001-T-139, C001-T-140
- **Answer:** Go on with T-140 (Recommended)
- **Extracted instructions:** none

## Round 29 — 2026-12-07

Plan critic re-review after Rounds 25 to 28 (CR-103).

### Q-d052blocking-01 — While D-052 is open, the NFR-002 latency test (nfr002_latency) still runs the CLI through the Windows pseudo-terminal in blocking places: a smoke run in the Windows test leg and 50 runs each in the nfr job, before the loop T-093 needs. How should a hang there be handled?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the plan says the Windows CLI job keeps hangs out of the blocking legs (the premise of Round 28); a hang in these runs still turns a blocking leg red, and no rule says whether a rerun attempt counts as the all-green run (critic CR-103).
- **Options:**
  1. Keep blocking, rerun counts (Recommended) — "All other Windows evidence stays blocking" holds. A hung attempt is recorded in D-052 and rerun by hand, and the green rerun counts as the all-green run, as for test-windows-cli. The nfr job's later steps run even if nfr002 fails.
  2. Move them to the CLI job — test-windows-cli also takes nfr002's Windows CLI runs, so no hang can block. But the NFR-002 Windows CLI evidence is non-blocking until D-052 closes.
  3. No rerun, next commit — A hung blocking leg never counts, even rerun; the all-green run comes on a later commit. Strictest, but each hang costs a commit and a full run.
- **Sources:** critic CR-103 (Q-d052blocking-01); C001-T-090, C001-T-093, C001-T-139, C001-RISK-021; Q-d052windows-01, Q-d052order-01, Q-d055evidence-01
- **Answer:** Keep blocking, rerun counts (Recommended)
- **Extracted instructions:** none

## Round 30 — 2026-12-07

Revision for D-057 and the implementer's reports (mailbox impl-0017, impl-0023).

### Q-t141deviation-01 — T-141 declares the Linux-only lock_watch helper in the test file that uses it (442d0b9), not in tests/support/mod.rs as its Targets row says, because the oxigent crate's tests include that module without nix. How should the plan record it?
- **Blocking:** no · **Material:** no
- **Options:**
  1. Record in plan revision (Recommended): correct the Targets rows of T-141 and T-142 in this revision.
  2. Revert to the plan: keep the declaration in tests/support/mod.rs and fix the oxigent crate's tests another way.
- **Sources:** impl-0017, C001-T-141, C001-T-142, 442d0b9
- **Answer:** Record in plan revision (Recommended)
- **Extracted instructions:** none

### Q-d059-01 — The ERR-DIAG-015 warning text in crates/oxigent/src/start.rs (built by done task T-069) differs from errors.md, and C001-TS-1348 of T-143 fails on it. Under which task is the one-line code fix made?
- **Blocking:** yes · **Material:** no
- **Options:**
  1. Fix under T-143 (Recommended): one-line fix plus any old-text test under T-143, naming D-059; add a T-143 Targets row in this revision; close D-059 on the commit with a green run.
  2. Reopen T-069: the fix goes under the task that built the message.
- **Sources:** D-059, impl-0023, C001-T-143, C001-T-069, C001-TS-1348, ERR-DIAG-015
- **Answer:** Fix under T-143 (Recommended)
- **Extracted instructions:** none

## Round 31 — 2026-12-07

Plan critic re-review of the D-057 revision (CR-116).

### Q-d057count-01 — The 4 % hang rate behind Q-winconsole-02 was measured on jobs that ran the full Windows test step, but the plan's count jobs run only the cli_* targets. What should a count job run?
- **Blocking:** yes · **Material:** yes
- **Why it matters:** a clean 100 confirms the cause only if a job would hang at the measured rate without the fix (CR-116).
- **Options:**
  1. Full step, like the repro (Recommended): each of the 100 jobs runs the full Windows test step under CPU load, as d052-repro did. More CI time.
  2. cli_* only, with a stated reason: keep the shorter jobs and state the equivalence in the plan.
- **Sources:** CR-116, Q-winconsole-02, C001-T-139, d052-repro 47854825460 / 1
- **Answer:** Full step, like the repro (Recommended)
- **Extracted instructions:** none

## Round 32 — 2026-12-08

Implementer question (mailbox impl-0030).

### Q-t145retry-01 — During the 401/403 rerun, RetryState::step (oxigent-model/src/retry.rs) drops the in-flight attempt when the token fires, cutting short the runner's wait for the helper's tree (TS-02102, TS-02103 fail on Linux and macOS). May the fix be made under T-145?
- **Blocking:** yes · **Material:** no
- **Options:**
  1. Allow under T-145 (Recommended): on cancel, await the attempt (it already ends on the token) instead of dropping it, then record ModelFailure::Cancelled. About 6 lines, no public API change; added as a T-145 Targets row.
  2. Separate rerun task: the rerun runs as a spawned task the session waits for. Needs a new seam and a new plan task.
- **Sources:** impl-0030, C001-T-145, C001-REQ-0243, C001-TS-02102, C001-TS-02103, ci 47937266020
- **Answer:** Allow under T-145 (Recommended)
- **Extracted instructions:** P-01's next message, verbatim: "you get permanent approval for things related to fixing issues like this one. escalate to me only for deviation to the plan/spec etc or when you don't really have a good recommendation". Recorded as the standing approval in `.sdd/_mailbox/CHG-001/PROTOCOL.md` ("Who decides what"). Gates and waivers stay with P-01.

## Round 33 — 2026-12-08

C001-T-139 stop rule after the step-2 return (mailbox impl-0038).

### Q-d052stop-02 — T-139 hit its stop rule with no named cause. Since the D-057 fix: 1 hang in 50 Windows jobs under load (2 in 50 before; not significant). TS-1234 runs no Git Bash before its prompt. How should we go on?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. One more day of repro (Recommended): a new T-139 time box of 1 working day. The reproduction with the extended diagnostic runs until a hang gives a reading at the lost read. test-windows-cli stays non-blocking meanwhile, and ready tasks (T-095, T-098, T-096) go on in parallel.
  2. Accept the residual: stop the search. test-windows-cli stays non-blocking for this release, D-052 is recorded as a known Windows test-harness hang, and C001-DOD-030 is evidenced without it. Needs a plan touch-up at G3.
  3. Also move `cmd /C ver` off the console: a spec change (a fourth start), then re-run the count. Speculative.
- **Sources:** impl-0036, impl-0037, impl-0038, C001-T-139, D-052, D-057, C001-T-146
- **Answer:** One more day of repro (Recommended)
- **Extracted instructions:** none. This is a new time box for C001-T-139 (8 h of implementer time, CI waits included), recorded in the next 20-plan touch-up.

## Round 34 — 2026-12-08

C001-T-139 step 2 reading at the lost read (mailbox impl-0049; d052-repro 48004076871 attempt 17).

### Q-d052fix-01 — The CLI's Windows reader (line-mode ReadConsoleW through std's stdin) stayed pending 88 s with the 6 end-of-input key events unread in the console buffer, after input typed ahead of the first read. The time box has run out. How should we go on?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Rewrite Windows reader (Recommended): wait on the console input handle with a timeout, read key events and build the line in the CLI. Echo, Ctrl+Z, Ctrl+C and the C001-T-083 discard stay unchanged. A regression test types ahead, then ends input. Then the closing count. New time box about 2 working days plus about 1 day of CI. It stays free of unsafe code (C001-CON-16) and within C001-ADR-010, or comes back as an ADR change.
  2. Watchdog on the read: cancel and re-issue a read that is pending with events waiting. Smaller, but it treats the symptom.
  3. Stop and accept residual: D-052 stays open with this cause candidate, and test-windows-cli stays non-blocking. Plan touch-up.
- **Sources:** impl-0049, C001-T-139, C001-T-083, C001-ADR-010, C001-CON-16, D-052, D-057
- **Answer:** Rewrite Windows reader (Recommended)
- **Extracted instructions:** none. New C001-T-139 step-3 time box of about 2 working days plus the closing count, recorded in the 20-plan touch-up. An ADR-010 deviation or any unsafe code goes back to P-01.

### Q-adr010-01 — The only safe rewrite of the Windows reader polls the console input event count (about every 10 ms) through the pinned crossterm_winapi and builds the line in the CLI, which drops the cooked editor's extras (arrow-key line editing, F7 history, Insert/overtype). That amends C001-ADR-010. Which way?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Amend ADR-010, poll (Recommended): no new crate, no unsafe code, no console-mode change. The editor extras are dropped and recorded as a parity note.
  2. Safe wait via unsafe wrapper: a wait-with-timeout through the windows crate behind a safe wrapper. Needs an exception to C001-CON-16.
  3. Keep ADR-010, no fix: D-052 stays open, and test-windows-cli stays non-blocking.
- **Sources:** impl-0051, C001-ADR-010, C001-CON-16, C001-IF-004, C001-T-083, D-052
- **Answer:** Amend ADR-010, poll (Recommended)
- **Extracted instructions:** none. The architect records the amendment as a new ADR that supersedes the Windows reader part of C001-ADR-010, in the 20-plan touch-up (G3).

## Round 35 — 2026-12-09

Counted run 10 of C001-T-139 (mailbox impl-0067): only the `deny` job failed, because serde, serde_core and serde_derive 1.0.229 were yanked on crates.io between runs 9 and 10. Every test passed, and no CLI test reached its harness timeout.

### Q-countedyank-01 — The counted-run rule resets the count on any red leg. Follow it (lock fix, 10 runs from 0) or waive run 10's deny job?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Follow the rule (Recommended): a Cargo.lock-only commit (serde 1.0.230) becomes the new counted-run commit, and the 10 runs restart from 0.
  2. Waive run 10's deny job: T-139 reports done on d9de1a5 with 9 clean runs plus run 10 with all tests green. The lock fix lands separately with its own green ci.
- **Sources:** impl-0067, C001-T-139, handoff "D-052 recurrence and the Windows CLI job" point 4 (counted-run rule), D-052, D-057
- **Answer:** "2 - plan should take into account failure for external reason with possibility to fix and recover from failure without starting from scratch again"
- **Extracted instructions:**
  1. Waive run 10's red `deny` job for the C001-T-139 counted runs only (D-052, D-057).
  2. Change the counted-run rule in the next 20-plan touch-up (G3): a red leg whose cause is external to the repository (for example a crates.io yank or advisory, or a runner outage) and whose tests are all green does not reset the count. It is fixed in a separate commit with its own green ci, and the count recovers instead of restarting from 0. A hang or a failing test still resets.

## Round 36 — 2026-12-09

Implementer question (mailbox impl-0070): real-API format runs for C001-T-109 and C001-T-110.

### Q-evalformat-01 — Approve the evaluation format runs, and on which model?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Approve, Haiku 5.5 (Recommended): claude-haiku-5-5 on both sides. Run 1 (18 scenarios, 36 runs) and run 2 (ev13 and ev14, 4 runs), worst case $6.50. Anything above its worst case comes back to P-01.
  2. Approve, Sonnet 5.5: about 20 times the cost. The T-111 evaluation would pass the $80 ceiling.
  3. Not now.
- **Sources:** impl-0070, C001-T-109, C001-T-110, C001-T-111, C001-NFR-016, C001-DOD-031
- **Answer:** Approve, Haiku 5.5 (Recommended)
- **Extracted instructions:** none. T-111's own runs are asked separately (cnd-0057).
- **P-01's follow-up messages (verbatim), 2026-12-09:**
  1. "make sure to use the api key to run these, not my subscription - I got some spare money there. will confirm soon". Relayed as cnd-0058: hold the runs, and check that both sides use the API key.
  2. "got 105$ available on the API key - until Dec 20th". Relayed as cnd-0059: go once the credential check passes. The $80 ledger ceiling is unchanged, and the real-API work is to finish before 2026-12-20.

## Round 37 — 2026-12-09

Defect D-065 (mailbox impl-0072): eval scenario ev09's premise no longer holds.

### Q-ev09-01 — https://example.com no longer has a heading element, only a <title>. How should ev09 change?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Ask for the title (Recommended): the prompt asks for the page's title, still "Example Domain". Same URL, check, proof and intent (WebFetch, then Write).
  2. Use another page: a stable public page with a real <h1>. Changes §9's URL.
  3. Keep as is: accept the noise.
- **Sources:** D-065, impl-0072, C001-T-109, `60-test-plan.md` §9 (ev09)
- **Answer:** Ask for the title (Recommended)
- **Extracted instructions:** none. A fresh ev09 format run (about $0.003) follows the change. §9's text is corrected in the next 20-plan touch-up (G3).

### Q-evcompact-01 — ev13 and ev14 reached no compact boundary on either side (both models used cat and grep instead of Read). How to fix, and approve one re-run?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Deny rules + re-run (Recommended): each scenario's settings deny the shortcut tools. ev13 denies Bash and Grep; ev14 denies Bash and asks to read each module in full. Checks unchanged. One re-run (ev13, ev14, plus ev09), worst case $2.10, within the approved $6.50.
  2. Prompt only + re-run: the prompts ask to read every file with Read. A model can still grep.
  3. Drop compaction from the check: changes §9's checks and T-110's Done-when.
- **Sources:** impl-0073, C001-T-110, C001-NFR-016, `60-test-plan.md` §9 (ev13, ev14), C001-REQ-0706
- **Answer:** Deny rules + re-run (Recommended)
- **Extracted instructions:** none. The deny rules are recorded in §9 in the next 20-plan touch-up (G3).

## Round 38 — 2026-12-09

Implementer question (mailbox impl-0074): the C001-T-111 evaluation run.

### Q-evalrun-01 — Approve the T-111 evaluation, one dispatch of 20 scenarios × 3 runs per side (120 runs) on claude-haiku-5-5, estimate $1.65, worst case $4.50?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Approve, worst case $4.50 (Recommended): one dispatch with the API key. Anything above comes back to P-01.
  2. Not now.
- **Sources:** impl-0074, C001-T-111, C001-NFR-016, C001-T-112
- **Answer:** Approve, worst case $4.50 (Recommended)
- **Extracted instructions:** none
