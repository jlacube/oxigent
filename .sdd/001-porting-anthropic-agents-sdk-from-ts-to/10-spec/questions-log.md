---
id: "C001-SPEC-QLOG"
artifact: spec/questions-log
change: "CHG-001"
phase: 10-spec
status: draft
---
# CHG-001 — Questions log (10-spec)

## Round 1 — 2026-11-28

Deferred questions from ideation (00-ideation/questions-log.md "Deferred questions"); options
analysed inline by the conductor from C001-R-003 and C001-OA-002.

### Q-names-01 — Which name family should the crates, binary and own config directory use?
- **Blocking:** yes · **Material:** no
- **Why it matters:** 7 `[NEEDS CLARIFICATION: Q-names-01]` markers in stories; names of crates, binary and the app's own directory (C001-DEC-009).
- **Options:**
  1. ragent (Recommended) — crates ragent, ragent-protocol, ragent-core, ragent-tools, ragent-model; binary ragent; directory ~/.ragent and .ragent/.
  2. oxagent — same pattern with oxagent ("oxide" + agent).
- **Sources:** ideation OQ-1, C001-R-002, C001-R-003 (branding rules)
- **Answer:** why oxide ? maybe oxigent for the play of word with oxygen
- **Extracted instructions:**
  - "why oxide ?" → explain the "oxide" pun (Rust, iron oxide) in the next message.
  - "maybe oxigent for the play of word with oxygen" → P-01 proposes `oxigent`; tentative ("maybe"), so confirmed in Round 2 (Q-names-02) before it is used.

### Q-winshell-01 — How does the Bash tool work on Windows (NFR-D-07)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (inline)
- **Why it matters:** NFR-D-07 (Windows); CAP-05 requirements; risk RK-5.
- **Options:**
  1. Require Git Bash (Recommended) — same Bash semantics on all OSes; typed "shell not found" error on Windows without Git Bash; PowerShell tool later.
  2. Git Bash + PowerShell fallback — Claude Code parity; second tool with its own permission analysis in CHG-001.
  3. PowerShell only on Windows — command semantics and rules differ per OS.
- **Rejected:** cmd.exe — no parity with Bash semantics; WSL — heavy dependency.
- **Sources:** C001-R-003 RC-16, ideation RK-5
- **Answer:** Require Git Bash (Recommended)
- **Extracted instructions:** none

### Q-crates-01 — Which crates carry a semver promise?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (inline, from C001-OA-002 staged C)
- **Why it matters:** C001-OA-002's single-crate trigger fired under C001-DEC-003 (ideation OQ-7, critic CR-7).
- **Options:**
  1. Staged: facade+protocol public (Recommended) — facade and protocol crates with semver plus the cli binary; model/core/tools are implementation crates with no stability promise.
  2. Single library + cli crate — one library crate plus the binary crate; amends C001-DEC-002/003 again.
  3. All crates public, semver — largest semver surface.
- **Rejected:** One crate including the CLI binary — dependency bloat for SDK users.
- **Sources:** C001-OA-002, C001-DEC-002, C001-DEC-003
- **Answer:** Staged: facade+protocol public (Recommended)
- **Extracted instructions:** none

### Q-settingsdefault-01 + Q-policyfiles-01 — Which settings sources load by default, and are any Claude Code user-level or managed-policy files read?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (inline); merged Q-settingsdefault-01 and Q-policyfiles-01 (one answer settles both)
- **Why it matters:** CAP-08 and CAP-11 requirements; F-24 default; C001-DEC-009.
- **Options:**
  1. SDK none, CLI all; no CC files (Recommended) — query() loads no settings files unless the caller lists sources; the CLI app loads own user, project (with trust), local and saved-permission layers; Claude Code user and managed-policy files not read in CHG-001.
  2. SDK loads all, like TS — TS parity; embedding apps inherit local files unless they opt out.
  3. Also read managed policy — as option 1 plus Claude Code's managed-policy files.
- **Rejected:** Read ~/.claude/settings.json — conflicts with C001-DEC-009's own user-level storage.
- **Sources:** ideation OQ-5, OQ-8; C001-DEC-009; C001-R-001 F-24; C001-R-003 RC-29, RC-31
- **Answer:** SDK none, CLI all; no CC files (Recommended)
- **Extracted instructions:** none

## Round 2 — 2026-11-28

### Q-names-02 — Use "oxigent" as the name family (crates oxigent, oxigent-protocol, oxigent-core, oxigent-tools, oxigent-model; binary oxigent; directories ~/.oxigent and .oxigent/)?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Confirms the tentative proposal in the Q-names-01 answer; settles Q-names-01.
- **Options:**
  1. oxigent (Recommended) — P-01's proposal: Rust "oxide" pun plus oxygen; neutral, no trademark; crates.io availability checked before any publish.
  2. ragent — the earlier shorter neutral option.
- **Sources:** Q-names-01 extracted instruction
- **Answer:** oxigent (Recommended)
- **Extracted instructions:** none

## Round 3 — 2026-11-28

### Q-nfr-01 — Maximum time from an interrupt or cancel (SDK call or Ctrl+C in the CLI app) until the message stream has ended and every process of a running Bash command's process tree has exited?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (spec-writer, CAP-10..12 + NFR hand-back)
- **Why it matters:** Sets the threshold of C001-NFR-002; decides the grace period before a forced kill and how Ctrl+C feels.
- **Options:**
  1. 1 second (Recommended) — feels immediate and leaves a short grace period before a forced kill on all three OSes.
  2. 5 seconds — longer graceful shutdown, slower Ctrl+C.
  3. 250 milliseconds — immediate kill, no grace period, flaky timing on shared Windows CI.
- **Rejected:** No numeric threshold — leaves C001-US-0108 untestable.
- **Sources:** C001-US-0108, C001-US-0504, C001-US-1210, C001-R-003
- **Answer:** 1 second (Recommended)
- **Extracted instructions:** none

### Q-nfr-02 — Which share of the evaluation scenarios must the runtime complete with its own prompts, relative to the scenarios the opt-in Claude Code oracle completes with the same model?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (spec-writer, CAP-10..12 + NFR hand-back)
- **Why it matters:** Sets the threshold of C001-NFR-016, the RK-9 mitigation.
- **Options:**
  1. ≥ 80 % of oracle (Recommended) — catches clear regressions while tolerating drift (RK-3).
  2. ≥ 95 % of oracle — near parity, costly tuning, noise-sensitive.
  3. No threshold; review report — judgement call at each gate.
- **Rejected:** Absolute success rate without the oracle — scenario difficulty dominates; 100 % of the oracle — unreachable with non-deterministic output.
- **Sources:** C001-CON-07, C001-DEC-003, C001-R-003
- **Answer:** ≥ 80 % of oracle (Recommended)
- **Extracted instructions:** none

## Round 4 — 2026-11-28

### Q-acceptedits-01 — In the acceptEdits permission mode, does the mode itself approve WebFetch and WebSearch calls, or do web calls still need a prompt or an allow rule?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-DEC-006's refinement names acceptEdits as an example; in Claude Code acceptEdits approves only file edits. C001-REQ-0704 and CAP-06 web-approval requirements depend on it.
- **Options:**
  1. Edits only; web prompts (Recommended) — a mode counts as user approval only for the calls it approves; only bypassPermissions approves web calls without a rule.
  2. Also approves web calls — literal reading of the DEC-006 example; differs from Claude Code.
- **Sources:** C001-DEC-006, C001-DEC-008, RC-24, F-12 (spec-writer CAP-07..09 hand-back)
- **Answer:** Edits only; web prompts (Recommended)
- **Extracted instructions:** none

### Q-ownfiles-01 — Should the project-level folder .oxigent/ hold anything in CHG-001?
- **Blocking:** no · **Material:** no
- **Why it matters:** Q-names-02 named both ~/.oxigent and .oxigent/, but C001-DEC-009 puts every own file under the app's own directory; a project file could be committed and bypass workspace trust.
- **Options:**
  1. Nothing; name reserved (Recommended) — all own files out of repositories; name free for later features.
  2. Saved permissions there — mirrors settings.local.json; must be git-ignored.
- **Sources:** Q-names-02, C001-DEC-009 (spec-writer CAP-07..09 hand-back)
- **Answer:** Nothing; name reserved (Recommended)
- **Extracted instructions:** none

## Round 5 — 2026-11-28

### Q-retry-01 — Which default retry policy should the SDK apply to transient Messages API failures when the developer sets none?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-REQ-0223 needs defaults for retries, backoff and header timeout; they decide how long an unattended run waits through overload before failing or switching to a fallback model (C001-REQ-0215).
- **Options:**
  1. Long-run defaults (Recommended) — 10 retries, backoff from 1 s doubling up to 32 s, retry-after honoured, 60 s header timeout.
  2. API-client defaults — 2 retries, backoff 0.5 s up to 8 s, retry-after honoured, 60 s header timeout.
- **Sources:** RC-01, C001-US-0205, C001-REQ-0223 (spec-writer CAP-01..03 hand-back)
- **Answer:** Long-run defaults (Recommended)
- **Extracted instructions:** none

## Round 6 — 2026-11-28

### Q-trustno-01 — When a CLI app user answers "do not trust" to the folder-trust question, should the app remember that answer, or ask again at the next run in that folder?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (spec-writer consolidation hand-back)
- **Why it matters:** C001-US-1205 says "remember my answer", but the CAP-08 trust record holds only trusted folders (C001-REQ-0825, 0826, 0829); decides C001-REQ-1219.
- **Options:**
  1. Ask again next run (Recommended) — trust record of trusted folders only; sensitive keys stay withheld meanwhile; one question per run in a declined folder.
  2. Remember "do not trust" — adds a not-trusted record entry, a handler answer and a CAP-08 requirement; no undo command in CHG-001.
- **Rejected:** Remember "no" only for the current conversation — same as option 1 across runs; End the run on a "no" — blocks work although deny/ask rules apply untrusted (C001-REQ-0822).
- **Sources:** C001-US-1205, C001-REQ-1219, C001-REQ-0825, C001-REQ-0826, C001-REQ-0829, C001-DEC-009
- **Answer:** Ask again next run (Recommended)
- **Extracted instructions:** none

## Round 7 — 2026-11-28

### Q-trustlocal-01 — Should workspace trust also withhold the sensitive keys of a project's .claude/settings.local.json, not only of .claude/settings.json?
- **Blocking:** no · **Material:** no
- **Why it matters:** A cloned repository can commit .claude/settings.local.json; the CLI app always loads the local source (C001-REQ-0810), so its allow rules, env and apiKeyHelper would bypass C001-REQ-0823.
- **Options:**
  1. Withhold from local too (Recommended) — same trust step closes the bypass.
  2. Shared file only — leaves a committed local file able to pre-approve calls and redirect API traffic.
- **Sources:** C001-REQ-0823, C001-REQ-0810, C001-REQ-0805, C001-DEC-009 (test-designer CAP-07..09 hand-back)
- **Answer:** Withhold from local too (Recommended)
- **Extracted instructions:** none

### Q-pathnorm-01 — When a file path does not exist yet, should permission checks resolve symbolic links in its deepest existing ancestor directory?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-REQ-0738 resolves links only for existing paths; a write through a linked directory would count as inside the working directories.
- **Options:**
  1. Resolve deepest ancestor (Recommended) — stops writes through linked directories.
  2. Existing paths only — leaves the bypass open.
- **Sources:** C001-REQ-0738, C001-US-0705 (test-designer CAP-07..09 hand-back)
- **Answer:** Resolve deepest ancestor (Recommended)
- **Extracted instructions:** none

### Q-pathnorm-02 — On case-insensitive file systems, should path rules, working-directory membership and protected paths compare case-insensitively?
- **Blocking:** no · **Material:** no
- **Why it matters:** Case variants (.GIT/config, SECRETS/) would bypass C001-REQ-0742 and deny rules.
- **Options:**
  1. Follow the file system (Recommended) — matches OS resolution; case sensitivity checked or assumed per OS.
  2. Always case-sensitive — case variants bypass rules on Windows and macOS.
- **Sources:** C001-REQ-0738, C001-REQ-0742, C001-REQ-0737 (test-designer CAP-07..09 hand-back)
- **Answer:** Follow the file system (Recommended)
- **Extracted instructions:** none

### Q-fatigue-01 — For the rest of 10-spec, should remaining non-blocking questions be resolved with their recommended options?
- **Blocking:** no · **Material:** no
- **Why it matters:** Fatigue guard (interview-protocol §7), round 7 of the phase.
- **Options:**
  1. Use recommendations (Recommended) — resolve remaining non-blocking questions with their recommended options; each logged and marked as an assumption.
  2. Keep asking.
- **Sources:** interview-protocol §7
- **Answer:** Use recommendations (Recommended)
- **Extracted instructions:** none

## Round 8 — 2026-11-28

Questions from the spec review (90-critic-report.md); candidates and rejections from the critic.

### Q-typeahead-02 — In a line-based CLI conversation, what happens to lines typed during a turn when an approval or trust prompt appears?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** Type-ahead lines and prompts read the same terminal (C001-REQ-1209, 1214, C001-IF-004); a queued line could become an approval answer; C001-TS-1294 cannot pass as written.
- **Options:**
  1. Discard at prompts (Recommended) — type-ahead still becomes later turns; buffered input discarded when a prompt appears; prompt answers never queued.
  2. No type-ahead — input read only at the input prompt and at prompts.
  3. Prompts consume queue — a typed-ahead message can approve or deny a tool call.
- **Rejected:** Join the running turn — already rejected under Q-typeahead-01; does not settle prompt reading.
- **Sources:** C001-REQ-1209, C001-REQ-1214, C001-IF-004, C001-TS-1294, Q-typeahead-01, critic CR-2
- **Answer:** Discard at prompts (Recommended)
- **Extracted instructions:** none

### Q-proxy-01 — Should WebFetch page requests honour HTTPS_PROXY, HTTP_PROXY and NO_PROXY?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** A proxy resolves names itself, defeating C001-REQ-0612's pinning; the C001-NFR-006 method relies on a recording proxy; proxy use is defined only for the model layer (C001-IF-014 §2).
- **Options:**
  1. Direct; ignore proxy (Recommended) — keeps the loopback check and pinning; WebFetch fails where only a proxy reaches the internet.
  2. Honour proxy variables — literal-host checks only.
  3. Proxy only by opt-in — direct by default; an explicit option enables the proxy with the weaker check documented.
- **Rejected:** Send the proxy the checked IP with a Host header — breaks TLS server-name checks and virtual hosting.
- **Sources:** C001-REQ-0612, C001-NFR-006, C001-IF-014, C001-IF-012, critic CR-5
- **Answer:** Proxy only by opt-in
- **Extracted instructions:** none

### Q-pipedinput-01 — Does C001-US-1209 (piped standard input as the prompt or as context) stay in CHG-001?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** Left to G2 in a rationale (C001-REQ-1236) without a logged question; C001-DEC-010 does not name piped input; RC-41 is in the slice.
- **Options:**
  1. Keep as Could (Recommended) — RC-41 in the slice; three small requirements.
  2. Move to a later change — matches DEC-010's flag list.
  3. Piped prompt only — keeps REQ-1236/1238, drops REQ-1237.
- **Rejected:** Promote to Must — no Must outcome of C001-GOAL-04 depends on it.
- **Sources:** C001-US-1209, C001-REQ-1236, C001-DEC-010, RC-41, critic CR-16
- **Answer:** Keep as Could (Recommended)
- **Extracted instructions:** none

### Q-trustcli-01 (confirmation) — With no terminal attached, should the CLI app's trust handler answer "do not trust", or pass "not trusted" as an option?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (rejected: no handler registered — implicit; CLI reads trust.json — violates C001-DEC-004)
- **Why it matters:** Previously resolved by recommendation (fatigue guard); the critic (CR-12) asked for P-01's confirmation; decides C001-REQ-1220.
- **Options:**
  1. Handler answers no (Recommended) — not trusted, nothing recorded; a folder trusted earlier keeps its sensitive keys in scripts and pipes.
  2. Force not trusted — every unattended run ignores recorded trust.
- **Sources:** C001-REQ-1220, C001-REQ-0825, C001-REQ-0829, C001-IF-004, critic CR-1, CR-12
- **Answer:** Handler answers no (Recommended)
- **Extracted instructions:** none

## Round 9 — 2026-11-28

### Q-proxycli-01 — Should the CLI app let its user give the WebFetch proxy opt-in (C001-REQ-0629), so WebFetch works where only a proxy reaches the internet?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (spec-writer critic-fix hand-back)
- **Why it matters:** Without it, CLI users behind a mandatory proxy cannot use WebFetch; decides one CAP-12 requirement and one C001-IF-004 entry.
- **Options:**
  1. Environment variable (Recommended) — a non-empty OXIGENT_WEBFETCH_PROXY gives the opt-in, like OXIGENT_GIT_BASH_PATH; keeps C001-DEC-010's flag set.
  2. No CLI opt-in now — CLI users behind a mandatory proxy cannot use WebFetch until a later change.
- **Rejected:** New command-line flag — C001-DEC-010 fixes the flag set; Key in the user settings file — adds a key; project files would have to be barred; Always on in the CLI app — drops C001-REQ-0612's checks for every CLI user.
- **Sources:** C001-REQ-0629, C001-REQ-1241, C001-IF-004, C001-DEC-010, Q-proxy-01. Note: the architect's parallel hand-back proposed "Not exposed" as its recommendation and applied it as an assumption in C001-IF-004; superseded by this answer.
- **Answer:** Environment variable (Recommended)
- **Extracted instructions:** none

## Round 10 — 2026-11-28

### Q-webfetch-02 — Besides 169.254.0.0/16 and fe80::/10, should WebFetch also refuse the cloud metadata addresses outside the link-local ranges (AWS fd00:ec2::254, Alibaba Cloud 100.100.100.200), even after approval?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (critic re-review, CR-21)
- **Why it matters:** C001-REQ-0612's rationale says metadata endpoints are refused, but these two stay reachable after a bare WebFetch allow rule or in bypassPermissions; the Q-webfetch-01 posture was set by the fatigue guard.
- **Options:**
  1. Refuse the two (Recommended) — two single-address entries; intranet, other unique-local and VPN/CGNAT hosts stay reachable after approval.
  2. Accept and document — keep the current list; name both endpoints as reachable.
  3. Refuse fc00::/7 + 100.64/10 — covers future addresses; blocks IPv6 intranet and VPN/CGNAT hosts.
- **Rejected:** Refuse every private range — reverses Q-webfetch-01's intranet posture; Configurable refusal list — additive later, does not protect defaults.
- **Sources:** C001-REQ-0612, C001-TS-0669, C001-IF-012, Q-webfetch-01, critic CR-21
- **Answer:** Refuse the two (Recommended)
- **Extracted instructions:** none

## Resolved by recommendation (fatigue guard, Q-fatigue-01) — 2026-11-28

Non-blocking questions raised after Round 7; not asked. Each statement that depends on one is
marked `[ASSUMPTION: <question-id>]` for review at G2. Answer for each:
**(fatigue guard — recommended option applied, Q-fatigue-01)**.

| ID | Question | Recommended option applied | Other options | Source |
|---|---|---|---|---|
| Q-imageinput-01 | Image with empty or invalid base64 in a user message (5 candidates; rejected: drop with warning, panic) | Reject before any request, message not added (typed error) | Validate when added to UserInput; pass through to the API | C001-REQ-0115, 0153, IF-001 |
| Q-credempty-01 | Does a credential source set to the empty string count as set? | Empty counts as not set | Empty counts as set | C001-REQ-0203, 0206 |
| Q-retryafter-01 | Upper bound on retry-after | Honour up to 60 s; longer counts as 60 s | Ignore values above 60 s; honour any value | C001-REQ-0221, 0223 |
| Q-closetwice-01 | Closing a Client session already closing/closed/cancelled | Complete without error and without effect | Return the session-closed error | C001-REQ-0142, 0154 |
| Q-allowlarge-01 | allow_large Read exceeding remaining context | Error with token estimate and remaining space | Partial view up to remaining space | C001-REQ-0407, 0453 |
| Q-gitbashpath-01 | Configured Git Bash path missing or system bash.exe | No fallback; shell-not-found naming the configured path | Fall back to discovery (REQ-0521) | C001-REQ-0520..0523 |
| Q-loopback-01 | Also refuse 0.0.0.0 / :: and names resolving to them in WebFetch | Refuse them too | Loopback only | C001-REQ-0612 |
| Q-webmedia-01 | WebFetch: no Content-Type; +json/+xml types | Accept suffix types; no Content-Type read as text when valid UTF-8 without NUL bytes | Refuse missing Content-Type; accept only listed types | C001-REQ-0618 |
| Q-updatedinput-01 | Re-check a callback-changed tool input against deny rules? | Re-check deny rules only | No re-check; full re-evaluation | C001-REQ-0750, 0767 |
| Q-typeahead-01 | CLI line typed while a turn runs | Send after the turn ends | Join the running turn | C001-REQ-1209 |
| Q-baseurl-01 | Invalid ANTHROPIC_BASE_URL with no base-URL option | Fail the start with ERR-CFG-016 | Ignore with a warning, use the default endpoint | C001-REQ-0204, 0237 |
| Q-baseurl-02 | Empty base-URL source counts as not set? | Empty counts as not set | Empty is an invalid URL | C001-REQ-0204, 0236, 0237 |
| Q-envname-01 | Also reject env values containing NUL? | Reject at build with ERR-CFG-020 | Check names only | C001-REQ-0526, 0515 |
| Q-trustcli-01 | CLI app with no terminal: trust handler answers DoNotTrust, or pass trust_decision(false)? (4 candidates; rejected: no handler registered — implicit; CLI reads trust.json — violates C001-DEC-004) | Trust handler answers DoNotTrust (recorded trust kept in unattended runs; REQ-1220 rationale wording fixed) — **later confirmed by P-01 in Round 8** | Pass trust_decision(false) | C001-REQ-1220, 0825, 0829, C001-IF-004 |
| Q-permupdate-01 | Which rules and directories may replace/remove permission updates change? (critic CR-7) | Destination's own layer only; rules from options and .claude files never removed; session changes survive the turn-start reload | Effective rule set | C001-REQ-0757, 0769..0771 |
| Q-resumecwd-01 | Working directory of a session resumed from another directory (critic CR-8) | Recorded directory; query's cwd not applied, with a warning | Resuming directory | C001-REQ-0920, 0929, 0930, 1105 |
| Q-evalsample-01 | Minimum sample for the C001-NFR-016 evaluation (critic CR-17) | 20 scenarios, 3 runs, majority | Leave it to 20-plan | C001-NFR-016 |
| Q-webfetch-01 | Besides loopback and unspecified, should WebFetch refuse link-local or private-network targets? (critic CR-12; 4 candidates; rejected: configurable refusal list — additive later) | Also refuse link-local addresses (169.254.0.0/16, fe80::/10, incl. cloud metadata) in every spelling and after resolution; intranet hosts reachable after approval | Loopback and unspecified only; refuse all private and link-local ranges | C001-REQ-0612, Q-loopback-01, C001-COMP-013 |

## Round 11 — 2026-11-29

Revision of 10-spec under C001-T-100 (`/architect:revise spec 001`). Open sub-cases from
`20-plan/10-strategy.md` §4.2.

### Q-revreason-01 — Which reason should be recorded for reopening 10-spec of CHG-001?
- **Blocking:** yes · **Material:** no
- **Why it matters:** `sdd change revise` requires a reason; it is recorded in the Gate log.
- **Options:**
  1. T-100 full reason (Recommended) — "C001-T-100: record the plan answers (Rounds 4-6), the ADR-derived constraints and the C001-T-003/004/005/103 outcomes; decide O-1 to O-3, the WSL alias and the 26 assumptions"
  2. T-100 short reason — "C001-T-100 spec revision after Foundation"
- **Sources:** `20-plan/50-tasks/T-100-spec-revision-after-foundation.md`
- **Answer:** T-100 full reason (Recommended)
- **Extracted instructions:** none

### Q-bashcwdnone-01 (O-1) — A Bash command writes no directory report (ended before the epilogue, ended with `exit`, deleted or emptied the report file): what happens to the session's working directory?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** fixes the C001-IF-012 §9 outcome and the "cd sub && exit 0" row of C001-TS-0519; C001-T-052 implements it.
- **Options:**
  1. Unchanged, no notice (Recommended) — keeps the last known directory, as the reference does for `cd sub && exit 0`.
  2. Unchanged, with notice — adds a line in the tool result; new output text to specify and test.
  3. Reset to start dir — predictable, but loses an earlier successful cd.
- **Rejected:** Error result — a command that succeeded would be reported as failed.
- **Sources:** `20-plan/10-strategy.md` §4.2 O-1, Q-bashcwd-01 (20-plan Round 4), C001-IF-012 §9, C001-TS-0519
- **Answer:** Unchanged, no notice (Recommended)
- **Extracted instructions:** none

### Q-webfetchcharset-02 (O-2) — WebFetch charset: no label or an unknown label, a byte-order mark against the label, and is an HTML `<meta charset>` read?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** fixes C001-REQ-0618 and C001-IF-012 §10 decoding; C001-T-064 implements it.
- **Options:**
  1. UTF-8, BOM wins, no meta (Recommended) — matches the encoding_rs API checked by C001-T-003 (`Encoding::for_label`, UTF-8 fallback, `Encoding::decode` lets the BOM win).
  2. Also read `<meta charset>` — HTML pre-scan of the first 1024 bytes when no header label; more pages decoded, more tests.
  3. Unknown label is an error — strict; fails pages browsers display.
- **Rejected:** Full WHATWG encoding sniffing (meta, then frequency detection) — new crate and non-deterministic outcomes.
- **Sources:** `20-plan/10-strategy.md` §4.2 O-2, Q-webfetchcharset-01 (20-plan Round 4), C001-T-003 outcome (`docs/dependencies.md`)
- **Answer:** UTF-8, BOM wins, no meta (Recommended)
- **Extracted instructions:** none

### Q-proxyscheme-03 (O-3) — A proxy value without a scheme, such as `HTTPS_PROXY=proxy.local:3128`?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** fixes the C001-IF-014 §2 proxy rule; C001-T-011, C001-T-047 and C001-T-063 implement it.
- **Options:**
  1. Configuration error (Recommended) — the same error as other unsupported values (names the variable, never the value), consistent with C001-REQ-0237.
  2. Assume http:// — as curl and reqwest do; a second rule, inconsistent with the base-URL rule.
- **Rejected:** Ignore the variable with a warning — silently bypasses a proxy the user set; Assume https:// — no common tool does it.
- **Sources:** `20-plan/10-strategy.md` §4.2 O-3, Q-proxyscheme-01, Q-proxyscheme-02 (20-plan Rounds 5–6), C001-REQ-0237
- **Answer:** Configuration error (Recommended)
- **Extracted instructions:** none

## Round 12 — 2026-11-29

Implementer findings of C001-T-003 and C001-T-002 (`docs/dependencies.md`, PR #3) and the
assumption confirmation of C001-T-100.

### Q-macoscase-01 — macOS `case_rule_at`: stay on Unknown, or revise C001-IF-011 §6 for a probe?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-T-003 found that nix 0.32 `PathconfVar` has no `_PC_CASE_SENSITIVE` on Apple targets (`10-strategy.md` §5, C001-ADR-008 row, kind residual risk); C001-T-038 implements the outcome.
- **Options:**
  1. Stay on Unknown (Recommended) — accepted residual risk with a parity note and an architecture §6.1 entry; stricter checks on macOS; revisit when nix adds the variant.
  2. Probe in IF-011 §6 — case-flipped metadata comparison; exact, but new spec text and edge cases.
- **Rejected:** Raw `pathconf` call through `libc` — needs `unsafe` (C001-CON-16); Assume case-insensitive on macOS — wrong on case-sensitive APFS volumes.
- **Sources:** C001-ADR-008, C001-IF-011 §6, `10-strategy.md` §5, C001-T-003 outcome
- **Answer:** Stay on Unknown (Recommended)
- **Extracted instructions:** none

### Q-wslalias-01 — Extend the never-use rule of C001-REQ-0522 to the WSL app-execution alias `%LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe`?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** windows-latest ships the alias (found by C001-T-002, commit dafcdee); a configured Git Bash path (C001-REQ-0520) naming it would start WSL, which Q-winshell-01 rejected; C001-T-048 implements the lookup.
- **Options:**
  1. Ban the alias too (Recommended) — C001-REQ-0522 and C001-IF-012 §9 name it; a configured path naming it gives shell-not-found (C001-REQ-0523); one new scenario.
  2. No spec change — discovery cannot reach the alias; a configured path is the user's choice.
- **Rejected:** Ban every `bash.exe` that is not inside a Git for Windows installation — needs a Git-installation test that the spec does not define; Detect WSL by running `bash --version` — starts WSL to find out.
- **Sources:** C001-REQ-0520 to C001-REQ-0523, C001-IF-012 §9, Q-winshell-01
- **Answer:** Ban the alias too (Recommended)
- **Extracted instructions:** none

### Q-assumptions-01 — Confirm the 19 assumptions (26 `[ASSUMPTION]` markers of `85-open-items.md`) as written, or review them one by one?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-100 Targets row "the 26 `[ASSUMPTION: …]` markers"; critic CR-9; C001-RISK-017. Assumptions: A-1 to A-4 (`10-context/scope.md`), Q-imageinput-01, Q-closetwice-01, Q-credempty-01, Q-baseurl-01, Q-baseurl-02, Q-retryafter-01, Q-allowlarge-01, Q-envname-01, Q-gitbashpath-01, Q-loopback-01, Q-webfetch-01, Q-webmedia-01, Q-updatedinput-01, Q-permupdate-01, Q-resumecwd-01, Q-evalsample-01 (section "Resolved by recommendation").
- **Options:**
  1. Confirm all (Recommended) — every assumption becomes decided text citing this round; markers removed; no behaviour change.
  2. Review one by one — further rounds; replaced assumptions become revision items.
- **Sources:** `10-spec/85-open-items.md`, `20-plan/10-strategy.md` §4.1 item 14
- **Answer:** Confirm all (Recommended)
- **Extracted instructions:** none

## Round 13 — 2026-11-29

Questions raised by the spec writer during the C001-T-100 requirement revision.

### Q-proxyreload-01 — C001-REQ-0834 keeps the `env` settings key as loaded at query start; should the turn-start reload re-apply the proxy variables of the `env` key so the reload case of C001-REQ-0240 (Q-proxyscheme-02) can occur?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-REQ-0240, C001-ADR-001 point 4 (client rebuilt on reload), C001-T-047 step 1 and the reload scenario of `20-plan/60-test-plan.md` §10 assume a reload can change proxy variables; the approved C001-REQ-0834 says it never does.
- **Options:**
  1. Re-apply proxy vars (Recommended) — amend C001-REQ-0834: a turn start re-applies only the proxy variables of the `env` key; the rest stays as loaded; one CAP-08 amendment and its scenario.
  2. Keep env fixed — C001-REQ-0240 withdrawn, reload scenario and C001-T-047 proxy step dropped, ADR-001 rebuild on reload moot.
- **Rejected:** Re-apply the whole `env` key at turn start — changes Bash environment, credentials and base URL mid-session and bypasses the start checks of C001-REQ-0206 and C001-REQ-0237; Re-read the host process environment each turn — no decision covers it, and environment writes are not thread-safe (C001-REQ-0816).
- **Sources:** C001-REQ-0834, C001-REQ-0240, C001-ADR-001, C001-T-047, Q-proxyscheme-02
- **Answer:** Re-apply proxy vars (Recommended)
- **Extracted instructions:** none

### Q-bashcwdbad-01 — A Bash report file does not name an existing directory by an absolute path: reset with the notice, or keep the start directory without a notice?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-REQ-0510 to C001-REQ-0512 cover a report naming a directory and C001-REQ-0527 a missing or empty report; this case had no outcome. Fixes C001-IF-012 §9 for C001-T-052.
- **Options:**
  1. Reset with notice (Recommended) — treated like a directory outside the working directories (C001-REQ-0512, C001-REQ-0513).
  2. Keep, no notice — treated like a missing report (C001-REQ-0527).
- **Rejected:** Error result for the call — a successful command reported as failed (as for O-1); Start the next command in the named path — the shell cannot start in a missing directory.
- **Sources:** C001-REQ-0512, C001-REQ-0527, Q-bashcwdnone-01, Q-bashcwd-01
- **Answer:** Reset with notice (Recommended)
- **Extracted instructions:** none

## Round 14 — 2026-11-29

Questions raised by the architect while writing C001-ADR-011 and the ADR verification notes.

### Q-ctrlcinherit-01 — Windows: oxigent started from a parent that ignores Ctrl+C inherits the flag, so Ctrl+C does not interrupt a turn (C001-REQ-1239); how should C001-ADR-011 rule 8 handle it?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5
- **Why it matters:** decides rule 8 of C001-ADR-011 and what C001-T-088 builds; restoring Ctrl+C needs `SetConsoleCtrlHandler(NULL, FALSE)`, which has no safe wrapper in the pinned set (C001-CON-16); `10-strategy.md` §5 has P-01 confirm residual risks during C001-T-100.
- **Options:**
  1. Accept residual risk (Recommended) — no `unsafe`, no new crate; parity note and architecture §6.1 entry; Ctrl+Break still ends the run.
  2. CON-16 exception, one call — one reviewed `unsafe` call at start-up in the CLI crate; constraint revision.
  3. Look for a safe crate — none known or pinned; must pass the C001-T-003 checks.
- **Rejected:** Treat Ctrl+Break as an interrupt on Windows — contradicts C001-REQ-1234; Re-launch the binary as its own child — the child inherits the same flag.
- **Sources:** C001-ADR-011, C001-T-103 (`docs/dependencies.md`), C001-REQ-1239, C001-REQ-1234, C001-CON-16, `20-plan/10-strategy.md` §5
- **Answer:** Accept residual risk (Recommended)
- **Extracted instructions:** none

### Q-apiredirect-01 — What should the model client do when a Messages API request gets a 3xx redirect (C001-IF-014 is silent; reqwest follows up to 10 by default)?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** a followed redirect can send the API key header to another host; fixes C001-IF-014 and a CAP-02 requirement built by C001-T-011.
- **Options:**
  1. Never follow (Recommended) — redirect policy off; a 3xx answer is a non-retried API error naming the status; the credential never leaves the configured host.
  2. Follow same host only — follow redirects on the same scheme, host and port; more rules and scenarios.
- **Rejected:** reqwest default (follow up to 10, strip auth header on cross-host) — the `x-api-key` header is not a standard auth header and may not be stripped; Follow and retry as transient — hides a misconfigured base URL.
- **Sources:** C001-ADR-001 (verification outcome), C001-IF-014
- **Answer:** Never follow (Recommended)
- **Extracted instructions:** none

## Round 15 — 2026-11-29

Critic finding CR-26 (revision section of `90-critic-report.md`) and open defect D-001.

### Q-bashcwdgone-01 — The session's current directory no longer exists when the next Bash command starts: what happens?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** no requirement covers it; under C001-REQ-0527 a command deleting its start directory leaves the session on a deleted directory and every later Bash call fails to start; C001-TS-0561 assumes such a start fails. Fixes a CAP-05 requirement and C001-IF-012 §9 (C001-T-052).
- **Options:**
  1. Reset with notice (Recommended) — start in the query's working directory and append the `Shell cwd was reset to <dir>` notice, as for a bad report (Q-bashcwdbad-01).
  2. Error, then reset — error result naming the missing directory, command not run; working directory used from the next call on.
- **Rejected:** Keep the directory and return an error — every later call fails; Start in the nearest existing parent — may lie outside the working directories and adds a rule the reference does not have.
- **Sources:** critic CR-26, C001-REQ-0527, C001-REQ-0512, C001-TS-0561, Q-bashcwdnone-01, Q-bashcwdbad-01
- **Answer:** Reset with notice (Recommended)
- **Extracted instructions:** none

### Q-permjson-01 (D-001) — Which JSON form should the spec define for PermissionRule, RuleBehavior, PermissionUpdate and UpdateDestination (C001-IF-002 §8)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** defect D-001 (found by C001-T-007): C001-IF-002 §8 requires a JSON form that no interface defines; blocks C001-T-007 and the C001-M-01 exit.
- **Options:**
  1. snake_case everywhere (Recommended) — fields and enum values in snake_case (`tool_name`, `local_settings`), consistent with the C001-IF-002 naming rule; parity note against the reference's camelCase.
  2. Reference camelCase — same spelling as the TS SDK; an exception to the snake_case rule.
- **Rejected:** Mixed (snake_case fields, reference enum values) — two rules for one document; No JSON form (Rust-only types) — C001-IF-002 §8 and transcripts need it.
- **Sources:** D-001 (`change.md`), C001-IF-002 §8, C001-IF-003, `oxigent-protocol-api.md` JSON naming rule
- **Answer:** snake_case everywhere (Recommended)
- **Extracted instructions:** none

## Round 16 — 2026-11-29

Question raised by the spec writer and the architect (marker in C001-IF-012 §9) while applying Q-bashcwdgone-01.

### Q-bashwdgone-01 — The query's working directory itself no longer exists when a Bash command starts: what should the Bash call do?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-REQ-0531 resets to the query's working directory; when that is gone too, no requirement covers the case; C001-T-052 builds the start-directory check.
- **Options:**
  1. Error, command not run (Recommended) — error result of kind `not_found` (ERR-TOOL-009) naming the missing working directory; the session stays usable for other tools.
  2. End the query — working directory as a precondition of the whole query (as C001-REQ-0147 at start); ends a session that could still use other tools.
- **Rejected:** Start in the runtime process's current directory — can lie outside the working directories (C001-US-0502); Recreate the working directory — writes without a request and hides the deletion.
- **Sources:** C001-REQ-0531, C001-REQ-0147, C001-IF-012 §9, Q-bashcwdgone-01 (merged: spec writer's question and the architect's marker)
- **Answer:** Error, command not run (Recommended)
- **Extracted instructions:** none

## Round 17 — 2026-12-02

Revision for the implementer hand-off `docs/handoffs/chg-001-spec-revision-handoff.md` (after C001-M-04). Scope asked first; then the defects that block tasks. Options and recommendations come from the hand-off §2.

### Q-revscope-01 — What scope and reason should the revision record?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the reason goes verbatim into the Gate log; the scope decides whether hand-off §3, §4 and §5 are settled now.
- **Options:**
  1. Full hand-off (Recommended) — defects D-002, D-003, D-005 to D-011, §3 ratifications, §4 questions, §5 plan edits.
  2. Defects only — §3, §4 and §5 stay open.
- **Sources:** hand-off §1, §6
- **Answer:** Full hand-off (Recommended)
- **Extracted instructions:** none

### Q-errscope-01 (D-003) — How should C001-TS-01087 be scoped?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 3 (hand-off §2 D-003)
- **Why it matters:** blocks C001-T-018; C001-IF-002 declares `ProtocolError` and `RuleParseError` in `oxigent-protocol`, which cannot depend on `oxigent` (C001-CON-12).
- **Options:**
  1. oxigent only (Recommended) — scope to the `oxigent` crate's public functions; protocol errors convert into `oxigent::Error` with `From`.
  2. Inherent fns only — still conflicts with `Message::from_json`.
  3. Shared error crate — architecture change.
- **Sources:** D-003, C001-TS-01087, C001-IF-002, C001-CON-12
- **Answer:** oxigent only (Recommended)
- **Extracted instructions:** none

### Q-budgetrow-01 (D-005) — What happens to the spent-budget row of C001-TS-01074?
- **Blocking:** yes · **Material:** no
- **Why it matters:** blocks C001-T-030; the row contradicts C001-REQ-0134 / C001-TS-01065.
- **Options:**
  1. Drop the row (Recommended) — C001-TS-01065 covers the spent budget.
  2. Observe elsewhere — result message or transcript.
- **Sources:** D-005, C001-TS-01074, C001-TS-01065, C001-REQ-0134
- **Answer:** Drop the row (Recommended)
- **Extracted instructions:** none

### Q-callbackrows-01 (D-006, D-007) — How should rows 2 and 4 of C001-TS-0788 be fixed?
- **Blocking:** yes · **Material:** no
- **Why it matters:** blocks C001-T-046; neither row reaches the permission callback (C001-REQ-0740, C001-REQ-0706, steps 3 and 5 of C001-REQ-0715).
- **Options:**
  1. Rewrite both (Recommended) — row 4 reads a path outside the working directories (e.g. `/work/other/a.txt`); row 2 becomes a call that reaches the callback (mode `default`, no matching rule).
  2. Rewrite 4, drop 2.
  3. Drop both.
- **Sources:** D-006, D-007, C001-TS-0788 (merged: two defects on one scenario)
- **Answer:** Rewrite both (Recommended)
- **Extracted instructions:** none

### Q-keyhelpertext-01 (D-009) — Does ERR-DIAG-009 or C001-TS-02020 change?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (hand-off §2 D-009)
- **Why it matters:** blocks C001-T-050; the warning text names the command, which holds the scenario's canary (and could hold a secret).
- **Options:**
  1. Name the source (Recommended) — the warning names the credential source (`option:key_helper`, `settings:apiKeyHelper`), never the command.
  2. Change the canary — keep the command in the text.
- **Sources:** D-009, `errors.md` ERR-DIAG-009, C001-TS-02020
- **Answer:** Name the source (Recommended)
- **Extracted instructions:** none

## Round 18 — 2026-12-02

### Q-envexit-01 (D-010) — How is `env FOO=1 diff …` treated by the exit-code rule?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (hand-off §2 D-010)
- **Why it matters:** blocks C001-T-051; C001-IF-012 §9 uses the command name after C001-IF-011 §4.3 stripping, which keeps `env`.
- **Options:**
  1. Strip env for §9 (Recommended) — C001-IF-012 §9 strips `env` and its `NAME=value` assignments (no `env` options) for the exit-code rule of C001-REQ-0506 only; C001-IF-011 §4.3 unchanged.
  2. Drop the row.
- **Sources:** D-010, C001-TS-0512, C001-IF-012 §9, C001-IF-011 §4.3
- **Answer:** Strip env for §9 (Recommended)
- **Extracted instructions:** none

### Q-modeltable-01 (D-002) — How should C001-IF-015 change?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 3 (hand-off §2 D-002)
- **Why it matters:** the schema cannot hold Haiku 5.5's prompt-length price tier, the thinking-disabled rule per model (C001-REQ-0219) or the review date; affects C001-T-014 and C001-T-016.
- **Options:**
  1. Optional fields (Recommended) — optional `price_tiers` (prompt-token threshold with input/output prices), a per-model thinking-disabled rule and a top-level `reviewed` date.
  2. Code constants — facts in code with a note in IF-015.
  3. Date only now.
- **Sources:** D-002, C001-IF-015, C001-REQ-0219, C001-T-010
- **Answer:** Optional fields (Recommended)
- **Extracted instructions:** none

### Q-suggestforms-01 (D-008) — How do suggested Read and Edit rules match a path whose lexical and resolved forms differ?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 3 (hand-off §2 D-008)
- **Why it matters:** C001-REQ-0749 (accepting a suggestion approves the same call) fails for symbolic links, macOS `/var`, Windows 8.3 names under C001-IF-011 §8.
- **Options:**
  1. Suggest both forms (Recommended) — two rules in one update when the forms differ; §8 unchanged.
  2. Lexical for suggested — weakens §8.
  3. Known limitation.
- **Sources:** D-008, C001-REQ-0749, C001-IF-011 §8, §9
- **Answer:** Suggest both forms (Recommended)
- **Extracted instructions:** none

### Q-ratifycode-01 — Should the spec ratify the seven decisions taken in code (hand-off §3)?
- **Blocking:** no · **Material:** yes
- **Why it matters:** WebSearch version `web_search_20250305` (IF-014 §6, ADR-001 follow-up 2); media-type text wins over content coding (IF-012 §10, CR-42); secondary-request failure kinds (IF-012 §10/§11, `errors.md`); WebFetch proxy failure text (ERR-TOOL-020); allow-rule star check before the grammar (C001-REQ-0720, IF-011 §2); session ledger for secondary usage (C001-REQ-0627, COMP-004/COMP-013); deny filter after built-in registration (C001-REQ-0717, IF-012 §1).
- **Options:**
  1. Ratify all 7 (Recommended) — recorded as implemented; no code change.
  2. Review one by one.
- **Sources:** hand-off §3 (commits `c50e7b1`, `073ddd3`, `2a0797d`, `2836fa8`)
- **Answer:** Ratify all 7 (Recommended)
- **Extracted instructions:** none

## Round 19 — 2026-12-02

Spec questions raised during implementation (hand-off §4, `docs/dependencies.md`).

### Q-serdeasbuilt-01 — Record hand-off §4 items 1, 2, 3 and 5 as implemented?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 2
- **Why it matters:** C001-IF-002 §1 (unknown fields ignored, `None` omitted) and §7 disagree with the code and with C001-REQ-0118 / C001-IF-003.
- **Options:**
  1. Record as built (Recommended) — unknown fields round-trip on message-level structs only; required nullable fields written as `null`; unknown tool-result content item reads as `UserContentBlock::Unknown`; closed `DiagnosticCode` enum with a serde form for §7.
  2. Full lossless trip — catch-all fields on every nested struct (code change).
- **Sources:** hand-off §4 items 1, 2, 3, 5; C001-IF-002 §1, §7; C001-REQ-0118; C001-IF-003
- **Answer:** Record as built (Recommended)
- **Extracted instructions:** none

### Q-modechangemsg-01 — How is a permission-mode change reported?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-T-007 names a "mode change" system message that C001-IF-002 §4 does not define; the code uses the `status` system message carrying the new mode.
- **Options:**
  1. Status message (Recommended) — IF-002 §4 says so; the C001-T-007 text is corrected.
  2. New subtype.
- **Sources:** hand-off §4 item 4; `crates/oxigent-protocol/src/system.rs`
- **Answer:** Status message (Recommended)
- **Extracted instructions:** none

### Q-ruleparens-01 — How are parentheses inside a rule specifier handled?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 2
- **Why it matters:** C001-IF-011 §2 is silent; C001-T-037 needs the answer.
- **Options:**
  1. Balanced, as built (Recommended) — the specifier runs from the first `(` to the `)` that balances it, which must be the last character; unbalanced is a parse error.
  2. First ( to last ) — any text, parser change.
- **Sources:** hand-off §4 item 6; `crates/oxigent-protocol/src/permission.rs`
- **Answer:** Balanced, as built (Recommended)
- **Extracted instructions:** none

## Round 20 — 2026-12-02

Raised by the test designer and the architect while applying Rounds 17–19.

### Q-callbackrows-02 (D-006) — Row 4 of C001-TS-0788 cannot read outside the working directories: accept the ask-rule form?
- **Blocking:** yes · **Material:** no
- **Why it matters:** with `blockReadsOutsideWorkingDirectories` on, a Read outside the working directories is denied at step 1 (C001-REQ-0744) and never reaches the callback, so the Round 17 answer for row 4 cannot hold; amends Q-callbackrows-01 for row 4.
- **Options:**
  1. Use the ask rule (Recommended) — the Read stays on `/work/proj/a.txt` under the ask rule `Read(//work/proj/a.txt)` and reaches the callback at step 2 (hand-off's alternative fix).
  2. Drop row 4.
- **Sources:** test designer hand-back, D-006, C001-REQ-0744, C001-REQ-0715
- **Answer:** Use the ask rule (Recommended)
- **Extracted instructions:** none

### Q-diagserde-01 — Does `DiagnosticCode` get a serde form?
- **Blocking:** no · **Material:** no
- **Why it matters:** the Round 19 question text (Q-serdeasbuilt-01) said "with a serde form", but the code has a text form only; the architect recorded it as built.
- **Options:**
  1. As built, no serde (Recommended) — matches the code; `Diagnostic.code` carries the text form.
  2. Add a serde form — code change in `oxigent-protocol`.
- **Sources:** architect hand-back, C001-IF-002 §7, Q-serdeasbuilt-01
- **Answer:** As built, no serde (Recommended)
- **Extracted instructions:** none

## Round 21 — 2026-12-02

Raised by the architect while checking the ADRs against the revision.

### Q-clistarrule-01 — How should the CLI treat an `--allowed-tools` value whose tool-name part contains a star?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5
- **Why it matters:** C001-IF-004 and C001-ADR-007 item 2 parse every rule flag with `PermissionRule::from_str`, so `--allowed-tools Web*` exits 2, while the SDK option it feeds (C001-REQ-1224) ignores the same allow rule with a warning (C001-REQ-0720, Q-ratifycode-01); C001-T-078 needs the rule.
- **Options:**
  1. Star check first (Recommended) — a value whose text before the first `(` has a `*` skips `from_str` and goes to the SDK, which ignores it with warning ERR-DIAG-005; one sentence in C001-IF-004 and an amendment to C001-ADR-007 item 2.
  2. Usage error, documented — CLI stricter than the SDK.
- **Rejected:** Every star allow rule is a usage error — widens the conflict with C001-REQ-0720 and C001-REQ-1224; Pass rule values unparsed to the SDK — breaks C001-REQ-1235 (usage error before any SDK call); Leave it to C001-T-078 — visible CLI behaviour belongs in the spec.
- **Sources:** architect hand-back; C001-REQ-0720, C001-REQ-1224, C001-REQ-1235, C001-IF-004, C001-IF-011 §2, C001-ADR-007, C001-TS-0729
- **Answer:** Star check first (Recommended)
- **Extracted instructions:** none

## Round 22 — 2026-12-02

Critic finding CR-43 (revision section of `90-critic-report.md`).

### Q-websearcherr-01 — Keep the received WebSearch results when the secondary response also holds an error block?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** as ratified in Q-ratifycode-01, the first error block (e.g. `max_uses_exceeded` after the cap of C001-REQ-0621, `too_many_requests`) fails the call as `server_tool_unavailable` and drops results already received, against C001-REQ-0620 and C001-REQ-0625; amends Q-ratifycode-01 item 3 for WebSearch.
- **Options:**
  1. Keep the results (Recommended) — return the results when at least one result block holds results and ignore error blocks; an error result naming the `error_code` only when no result arrived; code change in `web_search.rs`, C001-IF-012 §11, ERR-TOOL-025, a C001-TS-0690 row.
  2. Fail the call, as built — restate REQ-0620/0625.
- **Rejected:** Map each error code to its own error kind — adds kinds the model does not need, results still lost; Retry the secondary request on an error block — another paid request, same answer for `max_uses_exceeded` or `query_too_long`.
- **Sources:** critic CR-43; C001-REQ-0620, C001-REQ-0621, C001-REQ-0625, C001-IF-012 §11, Q-ratifycode-01
- **Answer:** Keep the results (Recommended)
- **Extracted instructions:** none

## Round 23 — 2026-12-02

Raised by the architect while applying CR-46 (C001-IF-011 §9).

### Q-askrulesuggest-01 — Does a call sent to the callback by an ask rule carry an allow-rule suggestion?
- **Blocking:** no · **Material:** no
- **Why it matters:** as built, the CLI offers "allow always" for such a call and saves a rule that never takes effect while the ask rule exists, so the user is asked again (CR-46, C001-US-1204).
- **Options:**
  1. No suggestion (Recommended) — as for a protected path; one match arm in the engine's suggestions, a test, a sentence in C001-IF-011 §9; added to C001-T-130.
  2. Keep as built.
- **Sources:** architect hand-back; CR-46, C001-REQ-0749, C001-IF-011 §9, C001-US-1204, `crates/oxigent-core/src/permission/engine.rs`
- **Answer:** No suggestion (Recommended)
- **Extracted instructions:** none

### Q-bashredirsuggest-01 — Fix suggestions for Bash calls that ask only because of a redirect or tee target in this revision?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 2
- **Why it matters:** pre-existing gap against C001-REQ-0749: `make > /tmp/x` gets `Bash(make)`, which does not approve the call; `echo hi > /tmp/x` gets no suggestion.
- **Options:**
  1. Defect, fix later (Recommended) — record a defect on C001-REQ-0749 and exclude redirect-only asks from the promise for now.
  2. Fix in this revision.
- **Sources:** architect hand-back; C001-REQ-0749, C001-IF-011 §4.6, §9
- **Answer:** Defect, fix later (Recommended)
- **Extracted instructions:** none

## Round 24 — 2026-12-02

Critic findings CR-52 and CR-55 (fix verification of 2026-12-02, `90-critic-report.md`). The plan-side timing of D-012 was asked in the same round and is logged in `20-plan/questions-log.md` Round 7 (Q-redirfix-01: "Before M-06").

### Q-bashassignsuggest-01 — What suggestion does a Bash call get when a subcommand starts with an assignment no allow rule can match?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-REQ-0749 excludes these calls but C001-IF-011 §9 does not say what they get; `FOO=bar make && cargo build` gets only `Bash(cargo build)`, which does not approve the call (CR-52).
- **Options:**
  1. Fold into D-012 (Recommended) — C001-IF-011 §9 records the as-built behaviour; D-012 is widened to cover this case and fixed with it before C001-M-06.
  2. No suggestion now — code change in C001-T-130.
- **Sources:** critic CR-52; C001-REQ-0749, C001-REQ-0732, C001-IF-011 §9, D-012
- **Answer:** Fold into D-012 (Recommended)
- **Extracted instructions:** none

### Q-ts0790-01 — What should C001-TS-0790 require when a waiting save can time out?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-IF-010 §5 (D-011) bounds the lock wait at 5 s without fairness, so "all 100 saved" is not guaranteed (CR-55).
- **Options:**
  1. Allow timeout as error (Recommended) — a save may fail with the lock-timeout error; no update is lost silently: every update is saved or reported.
  2. Keep as written — accept a rare flaky failure as a residual risk.
- **Sources:** critic CR-55; C001-TS-0790, C001-IF-010 §5, D-011
- **Answer:** Allow timeout as error (Recommended)
- **Extracted instructions:** none

## Round 25 — 2026-12-02

Defects D-014 and D-015, which the implementer raised in C001-T-125 and C001-T-127. P-01 decided both in the revision request. No options were presented. The answers are P-01's words from that request.

### Q-pingevent-01 — How should C001-TS-01111's stream-event row pass, given that the message schema has no ping event (D-014)?
- **Blocking:** yes · **Material:** yes (an interface: C001-IF-003)
- **Why it matters:** the row serialises the event `{"type":"ping"}` and must be valid against the C001-IF-003 message schema. That schema's `StreamEventMessage.event.type` enum lists six types and leaves out `ping`.
- **Sources:** D-014; C001-TS-01111, C001-IF-003, C001-T-125
- **Answer:** D-014: add "ping" to the StreamEventMessage event.type enum in message.schema.json (C001-IF-003). Say which task copies the schema into schemas/v1/, probably T-125, which runs TS-01111 as written.
- **Extracted instructions:**
  - Add `ping` to the enum in `10-spec/50-interfaces/message.schema.json`. C001-TS-01111 stays unchanged.
  - The plan names the task that copies the revised schema into `schemas/v1/message.schema.json`: C001-T-125.

### Q-ts02096level-01 — Where does C001-TS-02096 run, given that no release model has the entry it needs (D-015)?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the scenario needs a model whose entry is `up_to_effort_high` with the effort levels `[low, medium, high]`. No release model has that entry, and `query()` takes no other table, so the scenario cannot run through `query()` over `mock-api`.
- **Sources:** D-015; C001-TS-02096, C001-IF-015, C001-T-127
- **Answer:** D-015: TS-02096 counts at module level (crates/oxigent-model/tests/request.rs). Update T-127's targets and the test plan to match.
- **Extracted instructions:**
  - C001-TS-02096 is a module-level scenario on request assembly against a test table, with no `@mock-http` tag and no `query()`.
  - C001-T-127 drops its `request_shape.rs` row for C001-TS-02096.
  - `60-test-plan.md` places C001-TS-02096 in `crates/oxigent-model/tests/request.rs`.
  - D-014 and D-015 close after G2 and G3 are approved again.

## Round 26 — 2026-12-02

Critic CR-57 (focused re-review of the D-014 / D-015 revision, `90-critic-report.md`).

### Q-streamevent-01 — With partial messages on, what should the SDK do with a stream event whose type the Messages API adds after this release (not one of C001-REQ-0123's six types, nor ping or error)?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (critic CR-57)
- **Why it matters:** C001-IF-014 §5 and the code forward such an event as a stream-event message, but the closed `event.type` enum of C001-IF-003 then rejects that message, so output read against the published schema fails.
- **Options:**
  1. Forward + open the enum (Recommended) — matches the code and the forward-compatibility rule of C001-REQ-0117, as the schema already does for new content blocks; the schema no longer catches a misspelt event type.
  2. Drop it, keep enum closed — every emitted message stays valid against the closed schema; needs a code change and hides new events until a release lists them.
  3. Keep as is, record gap — no change now; a new API event type yields stream-event messages that fail C001-IF-003 until a spec revision adds it.
- **Rejected:** Bump the schema version for each new API event type — a release per API change, invalid messages meanwhile; Wrap unknown events in another message type — changes the message model and breaks the pass-through promise of C001-REQ-0123.
- **Sources:** CR-57; C001-REQ-0123, C001-IF-003, C001-IF-014, D-014
- **Answer:** Forward + open the enum (Recommended)
- **Extracted instructions:** none

## Round 27 — 2026-12-02

Defects D-016, D-017 and D-018, which the implementer raised in C001-T-067. P-01 decided all three in the revision request. No options were presented. The answers are P-01's words from that request.

### Q-sessionscenarios-01 — Where do C001-TS-0906, C001-TS-0909 and the compaction part of C001-TS-0908 run, given that C001-T-067 has neither resume nor compaction (D-016)?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-067 lists the three scenarios in `verified_by`, but they need resume (C001-T-068, C001-T-069) or compaction (C001-T-073, C001-T-074), which its dependencies do not include, so C001-T-067 cannot finish as written.
- **Sources:** D-016; C001-TS-0906, C001-TS-0908, C001-TS-0909, C001-T-067, C001-T-069, C001-T-074
- **Answer:** D-016: move C001-TS-0906 and C001-TS-0909 from C001-T-067 to C001-T-069, and the compaction row of C001-TS-0908 to C001-T-074; update verified_by and 60-test-plan.
- **Extracted instructions:**
  - The scenario text is unchanged. The plan moves C001-TS-0906 and C001-TS-0909 to C001-T-069 (`verified_by`, test plan).
  - C001-TS-0908 runs in C001-T-067 without the compaction summary, and its compaction-summary part runs in C001-T-074 (`verified_by`, test plan).

### Q-transcriptcreate-01 — When are the transcript and its sessions directory created, and what does a failure there produce (D-017)?
- **Blocking:** yes · **Material:** yes (an interface: C001-IF-010, the error catalogue)
- **Why it matters:** C001-TS-01088 expects a `turn_setup_failed` result when the session directory path is a regular file, but ERR-STO-001 and C001-IF-010 §1 make a transcript that cannot be created at start fail the start with `Error::Storage`.
- **Sources:** D-017; C001-TS-01088, C001-REQ-0145, C001-REQ-0901, ERR-STO-001, C001-IF-010
- **Answer:** D-017: the transcript and its sessions directory are created at the first turn's setup, so a failure there is a turn_setup_failed result (C001-TS-01088 as written). ERR-STO-001 and C001-IF-010 §1 keep Error::Storage for a storage directory that can't be resolved at start.
- **Extracted instructions:**
  - The spec states that the transcript and its sessions directory are created during the first turn's setup, before its first model request. A failure to create them ends that turn with `error_during_execution` and terminal reason `turn_setup_failed` (C001-REQ-0145).
  - C001-TS-01088 stays as written.
  - ERR-STO-001 and C001-IF-010 §1 keep `Error::Storage` only for a storage directory that cannot be resolved at start, such as a missing home directory.

### Q-unrouteddiag-01 — How can C001-TS-01099 require that no file is created outside the working directory, given that session persistence is on by default (D-018)?
- **Blocking:** yes · **Material:** no
- **Why it matters:** with persistence on, the transcript and `project.json` are created in the storage directory, so the scenario fails.
- **Sources:** D-018; C001-TS-01099, C001-REQ-0152, C001-REQ-0901
- **Answer:** D-018: C001-TS-01099's Given gains "session persistence is off".
- **Extracted instructions:**
  - Add "session persistence is off" to the Given of C001-TS-01099. The Then is unchanged.
  - D-016, D-017 and D-018 close after G2 and G3 are approved again.

## Round 28 — 2026-12-02

Architect's follow-up to Q-transcriptcreate-01 (D-017), raised when C001-IF-010 was revised.

### Q-resumestorage-01 — What does a query get when a resumed session (or a continued session that found its transcript) has an I/O failure at start: its lock file cannot be opened for a reason other than a lock held elsewhere, or the interrupted-call result cannot be appended to its transcript (C001-REQ-0917)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (architect hand-back)
- **Why it matters:** Q-transcriptcreate-01 limits ERR-STO-001 to a storage directory that cannot be resolved. A resumed session still opens its lock and writes the interrupted-call record at start, so without an answer these failures have no error.
- **Options:**
  1. Error::Storage at start (Recommended) — one rule: a storage failure at start is `Error::Storage`, one inside a turn is a result message; ERR-STO-001 gains this resume case; the resume flow is unchanged.
  2. Lock at start, record at turn — a lock failure is `Error::Storage` at start; the interrupted-call record moves to the first turn's setup (`turn_setup_failed`); this changes the resume flow, the sequence diagram and the state machine.
- **Rejected:** Move the resumed session's lock and record to the first turn's setup — session-in-use would stop being a typed error at start (C001-REQ-0919, C001-TS-0925); Report a lock I/O failure as `Error::SessionInUse` — wrong message and wrong fix; New code ERR-STO-002 — needs a new variant or field for a rare case.
- **Sources:** Q-transcriptcreate-01, D-017, C001-IF-010, ERR-STO-001, C001-REQ-0917, C001-REQ-0919
- **Answer:** Error::Storage at start (Recommended)
- **Extracted instructions:** none

## Round 29 — 2026-12-04

Revision reason for `/architect:revise D-012/D-013` (the command was given without a reason).

### Q-revisereason-01 — The revise command needs a reason, recorded word for word in the Gate log. D-012 and D-013 both reference C001-REQ-0749 (Bash rule suggestions), so the spec phase (10-spec) will be reopened and the plan becomes stale. Which reason should be recorded?
- **Blocking:** yes · **Material:** no
- **Why it matters:** `sdd change revise` requires a reason; it is recorded in the Gate log.
- **Options:**
  1. Fix D-012 and D-013 (Recommended) — records "D-012, D-013: Bash suggestions must approve calls that ask only because of a redirect/tee target or an assignment-prefixed subcommand (C001-REQ-0749)".
  2. Short reason — records just "D-012, D-013".
- **Sources:** D-012, D-013, C001-REQ-0749, C001-T-133
- **Answer:** Fix D-012 and D-013 (Recommended)
- **Extracted instructions:** none

## Round 30 — 2026-12-04

Architect's hand-back on the D-012/D-013 revision of C001-IF-011 §9: the D-013 rule form, and two points found in the walk.

### Q-bashassignrule-01 — D-013: what should a Bash call get as its suggestion when one subcommand starts with a variable assignment that no allow rule can match, e.g. `FOO=bar make && cargo build`?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (architect hand-back)
- **Why it matters:** Decides whether D-013 is fixed with an approving rule (change to C001-IF-011 §4.3 and C001-REQ-0732 plus matcher code in C001-T-133) or with an empty list; the C001-REQ-0749 statement and the D-013 scenario depend on it. Criteria: approves the same call 30 %, keeps the C001-REQ-0732 protection 30 %, small change before C001-M-06 20 %, predictable rule meaning 20 %.
- **Options:**
  1. Exact rule with the assignment (Recommended) — 3.90: suggests `Bash(FOO=bar make)`; such a subcommand matches only an allow rule whose specifier equals its whole text exactly, so wildcard and bare Bash rules still never match.
  2. Whole text, wildcards apply — 3.80: same matching everywhere, but `Bash(*)` would approve `LD_PRELOAD=`/`PATH=` prefixes, reversing C001-REQ-0732.
  3. No suggestion (empty list) — 3.70: smallest change; the user is asked again for every such call.
- **Rejected:** Keep as built — 3.00, saves a rule that never approves the call (CR-52); New exact-match specifier syntax — 3.30, changes the rule grammar (C001-REQ-0726) and reads differently in Claude Code.
- **Sources:** D-013, C001-REQ-0732, C001-REQ-0749, C001-IF-011 §4.3 and §9, Q-bashassignsuggest-01, CR-52
- **Answer:** Exact rule with the assignment (Recommended)
- **Extracted instructions:** none

### Q-redirmatchtext-01 — The architect suspects a parser bug in the built code: with brush-parser 0.5.0, a command ending in a redirection (`rm -rf build 2>/dev/null`) gets matching text `rm` only, so a deny rule `Bash(rm -rf *)` could be missed when `Bash(rm *)` is allowed (C001-REQ-0728). Not yet confirmed by a test. How do we handle it?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 2 (conductor)
- **Why it matters:** a deny rule that can be bypassed is a security defect; C001-IF-011 §4.4 does not say whether redirections belong to the matching text.
- **Options:**
  1. Log a defect, fix in T-133 (Recommended) — new defect on C001-REQ-0728; this revision states that redirections are not part of the matching text and adds a scenario; C001-T-133 writes the test first and fixes it if it fails.
  2. Log a defect, fix later — a later revision and task handle it.
- **Sources:** architect hand-back (brush-parser 0.5.0 `IoRedirect::location()`, `adapter.rs`), C001-REQ-0728, C001-IF-011 §4.4
- **Answer:** Log a defect, fix in T-133 (Recommended)
- **Extracted instructions:** none

### Q-parenpath-01 — Pre-existing: a path containing an unbalanced `(` or `)` cannot be written as a rule, so the whole suggestion update is dropped (the call gets no suggestion). What do we do?
- **Blocking:** no · **Material:** no
- **Why it matters:** the behaviour is unspecified today (C001-IF-011 §2, `suggest.rs` `add_rules`).
- **Options:**
  1. Accept as documented exclusion (Recommended) — listed among the excluded calls of §9; no code change.
  2. Log a defect for later — design an escaping rule in a later change.
- **Sources:** architect hand-back, C001-IF-011 §2 and §9
- **Answer:** Accept as documented exclusion (Recommended)
- **Extracted instructions:** none

## Round 31 — 2026-12-04

Architect's second hand-back: a correction to the premise of Q-parenpath-01 and two gaps found in the code.

### Q-parenpath-02 — Correction to Q-parenpath-01: the built code does NOT drop a suggested rule whose path (or Bash text) has an unbalanced parenthesis. The request carries it; in the session it approves the call, but the CLI's 'allow always' saves text that fails to parse at every later load (skipped with a warning), so you're asked again from the next turn. Should C001-T-133 drop such an update, as you assumed in Round 30?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Round 30 chose "documented exclusion, no code change" on the belief that the update was already dropped; C001-IF-011 §9 and C001-REQ-0749 state the drop.
- **Options:**
  1. Drop it, check in T-133 (Recommended) — one check in `add_rules`; the CLI never saves an entry it cannot read back.
  2. Keep as built, document it — no code change; the CLI saves an entry that warns at every load.
- **Sources:** Q-parenpath-01, C001-IF-011 §2 and §9, C001-REQ-0817, C001-REQ-1216
- **Answer:** Drop it, check in T-133 (Recommended)
- **Extracted instructions:** none

### Q-braceescape-01 — Suggested paths don't escape `{` and `}`, but the rule matcher reads `{a,b}` as alternatives, so the suggestion for /data/a{b}.txt matches /data/ab.txt and doesn't approve the call (C001-REQ-0749). The spec now lists them as escaped. How do we handle the code?
- **Blocking:** no · **Material:** no
- **Why it matters:** a suggestion that does not approve its own call breaks C001-REQ-0749 for such paths.
- **Options:**
  1. Log a defect, fix in T-133 (Recommended) — two-character change to `escape_pattern` plus a test.
  2. Log a defect, fix later — CLI users keep getting a non-approving rule meanwhile.
- **Sources:** C001-IF-011 §9, C001-REQ-0749, `suggest.rs` `escape_pattern`, `pattern.rs` `escape`
- **Answer:** Log a defect, fix in T-133 (Recommended)
- **Extracted instructions:** none

### Q-gitbashmount-01 — On Windows, a Bash redirect target or path under a Git Bash mount point without a drive (/tmp/x, /usr/...) is checked as C:/tmp/x, but Git Bash writes to the mounted directory (/tmp = the user's temp dir). Deny/ask Edit rules for the real directory can be missed and suggestions name the wrong file (C001-REQ-0736, 0738). How do we handle it?
- **Blocking:** no · **Material:** no (becomes material through its design: see the follow-up round)
- **Why it matters:** the checked path differs from the written path; C001-REQ-0525 already accounts for Git Bash mount points in the directory report.
- **Options:**
  1. Log a defect, fix later (Recommended) — mapping mount points needs its own design.
  2. Log a defect, fix in T-133 — closes the gap sooner, widens C001-T-133.
- **Sources:** C001-IF-011 §8, C001-REQ-0525, C001-REQ-0736, `engine.rs` `operand_path`
- **Answer:** Log a defect, fix in T-133
- **Extracted instructions:** none

## Round 32 — 2026-12-04

Architect's third hand-back: the D-021 design, and a related gap found in the walk.

### Q-gitbashmap-01 — D-021: on Windows, how should the permission engine learn which Windows file a Git Bash path without a drive (/tmp/x, /usr/..., /etc/...) really names, so deny/ask/allow rules and suggestions use the real file?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (architect hand-back; no OA file, the analysis is in this entry)
- **Why it matters:** decides the design of C001-IF-011 §8 "Git Bash paths without a drive", whether the runtime starts one extra Git Bash process per session, and how C001-T-133 is tested. Criteria: checked path equals written path 35 %; deny and ask rules hold, a failure never approves through a wrong path 20 %; low runtime cost 15 %; small change in C001-T-133 15 %; calls stay approvable with a suggestion naming the real file 15 %.
- **Options:**
  1. Session table from the shell (Recommended) — 4.40: the session's Git Bash prints its mount table once per session when first needed; exact for any fstab and environment; one extra Git Bash start in sessions that meet such a path; without a table such paths ask with no suggestion.
  2. Read Git's /etc/fstab — 4.00: no extra process, but re-implements Cygwin's mount rules; any divergence silently checks the wrong file.
  3. Fixed default table — 3.60: right for default installs, wrong for customised fstab.
- **Rejected:** No mapping, such paths unresolvable — 2.75, common calls ask with no suggestion and deny rules for the real directory never deny; Table written by each command's epilogue — 3.65 but excluded, the command could forge the table (C001-REQ-0736).
- **Sources:** D-021, Q-gitbashmount-01, C001-IF-011 §8, C001-IF-012 §9, C001-REQ-0525, C001-REQ-0736, C001-REQ-0738
- **Answer:** Session table from the shell (Recommended)
- **Extracted instructions:** none

### Q-tildehome-01 — Also found: a Bash operand `~/x` is checked against oxigent's home directory, but the shell writes to its own HOME, which the env option (any platform) or a host HOME variable (Windows) can change. A deny rule for the real file can then be missed. How do we handle it?
- **Blocking:** no · **Material:** no
- **Why it matters:** same kind of gap as D-021 (checked path differs from written path; C001-REQ-0736, C001-REQ-0738), on every platform; C001-IF-011 §8 does not say what `~` means in a Bash operand.
- **Options:**
  1. Log a defect, fix later (Recommended) — needs a rule for every platform; T-133 grows no further.
  2. Defect, fix in T-133 with D-021 — closes it sooner, widens T-133 again.
  3. Accept and document — known gap under RK-6.
- **Sources:** C001-IF-011 §8, C001-IF-001 §11, `engine.rs` `operand_path`, `start.rs` `home_dir`
- **Answer:** Defect, fix in T-133 with D-021
- **Extracted instructions:** none

## Round 33 — 2026-12-04

Architect's fourth hand-back (a suspected read-only bypass) and the size of C001-T-133 (a plan matter, asked now and applied in the 20-plan update of this revision).

### Q-readonlyeval-01 — Suspected, not yet confirmed by a test: the read-only command set accepts builtins that bash evaluates as variable references. `printf -v PATH %s ./bin; ls` assigns PATH then runs ./bin/ls; `[ -v 'a[$(cmd)]' ] && ls` and `[[ 'a[$(cmd)]' -eq 0 ]] && ls` may run cmd through the array subscript. All would be approved with no prompt. How do we handle it?
- **Blocking:** no · **Material:** no
- **Why it matters:** a possible command execution with no prompt in every mode that uses the read-only set; `printf -v` breaks C001-REQ-0734 (no assignment to PATH or IFS).
- **Options:**
  1. Log a defect, fix in T-133 (Recommended) — take `printf -v` and `test`/`[ -v` out of the read-only set (C001-IF-011 §5), reject array-subscript operands; tests first.
  2. Log a defect, fix later — the suspected bypass stays open until a later task.
- **Sources:** C001-REQ-0733, C001-REQ-0734, C001-IF-011 §5, `readonly.rs` `NO_OPERANDS`, `adapter.rs` `test_expr`
- **Answer:** Log a defect, fix in T-133 (Recommended)
- **Extracted instructions:** none

### Q-t133split-01 — C001-T-133 (size M) now carries D-012, D-013, D-019, D-020, D-021, D-022 and possibly the read-only fix. Should the planner split it?
- **Blocking:** no · **Material:** no
- **Why it matters:** task size and reviewability before C001-M-06.
- **Options:**
  1. Split in two tasks (Recommended) — C001-T-133 keeps the suggestion fixes (D-012, D-013, D-020, parentheses); a new task takes path resolution and matching (D-019, D-021, D-022, read-only fix); both before C001-M-06.
  2. Keep one task, size L — one large commit.
- **Sources:** C001-T-133, Q-redirfix-01
- **Answer:** Split in two tasks (Recommended)
- **Extracted instructions:** none

## Round 34 — 2026-12-04

Architect's fifth hand-back (D-023 specified; three further gaps in the Bash analysis) and the bound of this revision.

### Q-analysisgaps-01 — Found from the code, not yet confirmed by a test: (1) command substitutions hidden in ${x:-$(...)}, $((...)), for ((...)) headers or case patterns are not seen, so the deny rule Bash(rm -rf *) misses `echo ${x:-$(rm -rf build)}` and `for ((i=$(id);...))` runs id with no prompt; (2) brace expansion and `(` are read as plain text, so `cat {/etc/passwd,x}` is read-only and in acceptEdits `echo x > .clau{d..d}e/settings.json` writes .claude/settings.json with no prompt. The spec already states the right behaviour; only the code differs. How do we handle them?
- **Blocking:** no · **Material:** no
- **Why it matters:** commands run and files are read or written with no prompt, against C001-REQ-0728, 0734, 0736 and 0742; C001-IF-011 §4.2, §4.6 and §5 already state the correct behaviour.
- **Options:**
  1. Defects, fix with D-023 (Recommended) — same code (literal-word check, adapter walker); tests first; in the path-resolution task before C001-M-06.
  2. Defects, new task before M-06 — one more task to plan.
  3. Defects, fix later — the gaps stay open until a later task.
- **Sources:** C001-IF-011 §4.2, §5 "Literal words", `adapter.rs` `Walker::pieces`, `model.rs` `literal`, D-023
- **Answer:** Defects, fix with D-023 (Recommended)
- **Extracted instructions:** none

### Q-readonlypaths-01 — Also found: read-only commands can read files the check never sees: `echo ~/.ssh/id_ed25519 | xargs cat`, `sort --files0-from=-`, `date -f FILE`, `diff --from-file=FILE`, `git config --file FILE`, `cd -`, CDPATH, and `cd docs && cat link/x` (later operands checked against the start directory). This needs a design pass (xargs, cd inside a command, file-naming options). How do we handle it?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-REQ-0734 and C001-REQ-0740: files read lie outside the working directories while the engine checks other paths.
- **Options:**
  1. Defect, design now, new task (Recommended) — the architect specifies it in the next pass; a new task fixes it before C001-M-06.
  2. Defect, in path-resolution task — that task grows again.
  3. Accept and document — known gap under RK-6.
- **Sources:** C001-IF-011 §4.3, §5, `model.rs` `wrapper_len`, `readonly.rs` `read_only_operands`, C001-REQ-0730, C001-REQ-0734
- **Answer:** Defect, design now, new task (Recommended)
- **Extracted instructions:** none

### Q-evalallow-01 — D-023 takes [[ ]], (( )) and arithmetic for out of the read-only set, but allow rules only see subcommands: with Bash(ls), `[[ 'a[$(cmd)]' -eq 0 ]] && ls` is still approved and runs cmd. Should allow rules stop approving such commands?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (architect hand-back)
- **Why it matters:** decides C001-IF-011 §4.2 and §5 and whether C001-REQ-0727 and 0749 change. Criteria: hidden code never runs unseen 40 %; stays approvable by a saved rule 20 %; small change 20 %; fits the meaning of allow rules 20 %.
- **Options:**
  1. Exact rule for the construct (Recommended) — 4.00: the construct counts as a subcommand only an exact allow rule approves (as D-013), and that rule is suggested.
  2. Keep as specified — 3.80: a saved Bash(ls) approves hidden evaluation; documented gap.
  3. Never approved by allow rules — 3.80: always asks with no suggestion.
- **Rejected:** Deny such commands — 3.20, deny is for user rules; Analyse the evaluated text — 3.20, a plain name's value is unknown before the command runs.
- **Sources:** C001-IF-011 §5 "Words the shell evaluates" item 4, §4.2, C001-REQ-0727, C001-REQ-0749, D-013, D-023
- **Answer:** Exact rule for the construct (Recommended)
- **Extracted instructions:** none

### Q-revisionbound-01 — Each interface pass on the Bash analysis has found new bypasses (D-019 to D-023, plus the three above). How do we bound this revision?
- **Blocking:** no · **Material:** no
- **Why it matters:** decides whether G2/G3 wait for a complete walk of the Bash analysis.
- **Options:**
  1. Close with these, then a review (Recommended) — this revision takes the gaps found so far; a dedicated security review runs as its own revision before C001-M-06.
  2. Keep going in this revision — the architect keeps walking until no new gap appears; G2 is delayed by an unknown amount.
- **Sources:** D-019 to D-023, Q-analysisgaps-01, Q-readonlypaths-01, Q-evalallow-01
- **Answer:** Keep going in this revision
- **Extracted instructions:** none

## Round 35 — 2026-12-04

Architect's sixth hand-back: D-026 and D-027 designed, and the full walk of the Bash analysis (spec and code).

### Q-gitconfig-01 — Read-only git commands (status, log -p, diff, blame) run programs named by the repository's config (core.fsmonitor, diff.external, textconv, gpg.program), and in a partial clone they fetch from the network. Any folder with HEAD, objects/ and refs/ counts as a repository, and its config has no protected name: in acceptEdits the model can write one and run `git -C x status` to run any program with no prompt. How should the read-only set handle git?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (architect hand-back; no OA file)
- **Why it matters:** code runs with no prompt in acceptEdits, and a network call breaks C001-REQ-0735. Criteria: no unseen code from git files the model can write 40 %, git stays read-only for normal repositories 25 %, small change 20 %, independent of git version and user config 15 %.
- **Options:**
  1. Repository check in engine (Recommended) — 4.05: git stays read-only only when, walking up from its start directory, a `.git` entry is reached before any bare-repository folder and no partial clone is found; `--bare` excluded.
  2. Git never read-only — 3.80: every git status/log/diff needs a rule or a prompt.
  3. Fixed git environment — 3.75: `safe.bareRepository=explicit`, `GIT_NO_LAZY_FETCH=1`; needs git ≥ 2.38 and changes approved commands too.
- **Rejected:** Keep as specified, document under RK-6 — 3.40; Read-only git only in a trusted folder — 3.00.
- **Sources:** C001-IF-011 §5, §7, C001-REQ-0734, C001-REQ-0735, D-026, `readonly.rs` git
- **Answer:** Repository check in engine (Recommended)
- **Extracted instructions:** none

### Q-evalwords-01 — Your Round 34 answer makes [[ ]], (( )) approvable only by an exact rule. But wildcard allow rules still approve simple commands that run hidden code: Bash(echo *) approves `echo ${x:='a[$(id)]'} $((x))` (runs id); Bash(printf *) approves `printf -v PATH %s ./bin`. Should these also need an exact rule?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (architect hand-back)
- **Why it matters:** hidden code runs with no prompt under common wildcard rules; decides C001-IF-011 §5 item 4 and C001-REQ-0727.
- **Options:**
  1. Exact rule, every evaluating cmd (Recommended) — 4.20: item-2 forms, `let`, names with a subscript and commands holding an evaluating expansion match only an exact allow rule.
  2. Exact rule, item-2 forms only — 3.40.
  3. Never approved by allow rules — 3.40.
- **Rejected:** Keep as specified — 3.00; Track where each value comes from — 3.00.
- **Sources:** C001-IF-011 §5, Q-evalallow-01, D-023, D-027, C001-REQ-0727
- **Answer:** Exact rule, every evaluating cmd (Recommended)
- **Extracted instructions:** none

### Q-denyrewrite-01 — Deny/ask rules match the command text as written, so Bash(rm -rf *) misses `"rm" -rf build`, `exec rm -rf build`, `env rm -rf build`, `eval '...'`, `sh -c '...'` (accepted risk RK-6). Should deny/ask rules see through some of these?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 5 (architect hand-back)
- **Why it matters:** decides whether C001-REQ-0728 and C001-REQ-0730 grow stricter for deny and ask rules only. Criteria: deny/ask hold against rewritten commands 35 %, no false denials 25 %, small change 20 %, parity 20 %.
- **Options:**
  1. Close the cheap forms (Recommended) — 3.70: deny/ask rules also match the text with quotes removed and strip `exec` and `env`.
  2. Keep as specified (RK-6) — 3.60.
  3. Defer to the OS sandbox — 3.40.
- **Rejected:** Also parse eval and sh -c strings — 3.20; Opaque commands match every deny rule — 2.80.
- **Sources:** C001-IF-011 §4.3, §4.4, RK-6, C001-REQ-0728, C001-REQ-0730
- **Answer:** Close the cheap forms (Recommended)
- **Extracted instructions:** none

### Q-bashgapsfix-01 — The walk found seven more gaps in the built code, now specified: (1) redirections on { }, ( ), loops and function bodies never checked; (2) option spellings/missing exclusions; (3) bare Bash deny/ask rules miss commands with no subcommand; (4) no nesting bound; (5) /dev/tcp and zsh >! read as files; (6) Windows trailing dots and stream names not normalised; (7) .bash_aliases and .bashrc.d not protected. How do we log and schedule them?
- **Blocking:** yes · **Material:** no
- **Why it matters:** items 1 and 2 let commands write protected files or run programs with no prompt in every mode.
- **Options:**
  1. 7 defects, split by code area (Recommended) — items 1, 3, 4, 5 in the path-resolution task; 2, 6, 7 in the read-path task; tests first, before C001-M-06.
  2. 7 defects, all in read-path task.
  3. 7 defects, a third task.
- **Sources:** C001-IF-011 §4.1, §4.3, §4.4, §4.6, §5, §6, §8, C001-REQ-0734, C001-REQ-0736, C001-NFR-009
- **Answer:** 7 defects, split by code area (Recommended)
- **Extracted instructions:** none

## Round 36 — 2026-12-04

Planner's hand-back on the split of C001-T-133 (a plan matter, applied in the 20-plan update of this revision).

### Q-t134size-01 — C001-T-134 (path resolution and matching) carries twelve Bash defects and 21 scenarios, at the top of the 2-day L cap; it will probably overrun. Keep it as one task with an overrun rule, or split it now along its test cases?
- **Blocking:** no · **Material:** no
- **Why it matters:** the planning rule splits anything over 2 days; an overrun delays C001-M-06 day for day.
- **Options:**
  1. Keep one, split on overrun (Recommended) — no test-plan change; if the task uses its 2 days with test cases still failing, the planner splits those off then (C001-RISK-031), before C001-M-06.
  2. Split now along test cases — C001-TC-109..111 vs C001-TC-112, 113; the test plan must be updated.
- **Sources:** Q-t133split-01, Q-bashgapsfix-01, C001-T-134, C001-RISK-031
- **Answer:** Keep one, split on overrun (Recommended)
- **Extracted instructions:** none

## Round 37 — 2026-12-04

Critic's re-review of this revision (90-critic-report.md, CR-76 to CR-91).

### Q-dupredirect-01 — The critic found one more gap: `>&FILE` (no number before `>&`) writes the command's output to FILE, but C001-IF-011 §4.6 treats it as a descriptor duplication, so `echo hi >&.git/hooks/pre-commit` can run with no prompt in every mode (CR-76, blocker). How do we log and schedule it?
- **Blocking:** yes · **Material:** no
- **Why it matters:** a write to a protected path with no prompt; Q-revisionbound-01 keeps every gap found in this revision.
- **Options:**
  1. Defect, path-resolution task (Recommended) — §4.6 and §9 gain `>&WORD` as a write, checked and suggested like `&>`; scenario rows; C001-T-134 tests it first.
  2. Defect, read-path task — C001-T-135 takes the code.
  3. Defect, fix later — the write stays open until a later task.
- **Sources:** CR-76, C001-REQ-0736, C001-REQ-0741, C001-IF-011, Q-revisionbound-01
- **Answer:** Defect, path-resolution task (Recommended)
- **Extracted instructions:** none

### Q-subscripttest-01 — Your Round 35 answer made 'names with a subscript' approvable only by an exact rule. The architect implemented it as a test on any word of any command holding `[` then `$`, so `awk '{ n[$1]++ }'`, `sed 's/[ ]*$//'`, `jq '.[] | select(.k == $v)'` and `git commit -m "fix [ci] $x"` are no longer approved by Bash(awk *), Bash(jq *), Bash(git commit *) or a bare Bash rule (CR-79). Which scope should the test have?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (critic report)
- **Why it matters:** decides C001-IF-011 §4.2 item 3 and how far C001-REQ-0727 changes common allow rules.
- **Options:**
  1. Builtins that take a name (Recommended) — only read, unset, declare, typeset, local, export, readonly, mapfile, readarray, getopts, wait, zsh vared and print -v.
  2. Every command, as specified — prompts or denials for common awk, sed, jq, perl and git commit calls.
  3. Leading name[ only — misses `declare -i 'x=1+a[$(id)]'`.
- **Rejected:** Drop item 3 — `Bash(unset *)` would approve `unset 'a[$(id)]'`.
- **Sources:** CR-79, C001-REQ-0727, C001-IF-011, Q-evalwords-01, D-027
- **Answer:** Builtins that take a name (Recommended)
- **Extracted instructions:** none

## Round 38 — 2026-12-04

Architect's fix pass on CR-76 to CR-91: CR-77 turned out to be a behaviour change, not a wording fix.

### Q-bypassunresolved-01 — In bypassPermissions the built engine approves a Bash command that cannot be parsed (or nests past the bound) and one whose redirection target can't be resolved, e.g. `sort "$f" > "$f.out"` or `make > $OUT`. The critic (CR-77) reads C001-REQ-0729/0736 as asking before the mode, so in bypass these would ask, or be denied when no callback is registered. Which should hold?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (architect hand-back)
- **Why it matters:** decides C001-REQ-0706, 0729 and 0736, state machine §3 and whether C001-T-134 changes the engine. Criteria: deny rules hold in bypass 30 %, bypass stays usable unattended 30 %, fits RK-6 and the meaning of bypass 20 %, small change 20 %.
- **Options:**
  1. Bypass approves them, as built (Recommended) — 4.20: no code change; a variable target can evade an Edit deny rule in bypass, as `sh -c` already can (RK-6); C001-REQ-0729, 0736 and state machine §3 narrowed instead of C001-REQ-0706.
  2. Ask before the mode, every mode — 3.10: unattended bypass runs deny common commands; code change in C001-T-134.
  3. Ask in bypass only if a deny rule could apply — 3.40: a condition and a code change.
- **Rejected:** Unparseable asks, unresolvable targets approved — 3.10, splits one rule with no principle.
- **Sources:** CR-77, C001-REQ-0706, C001-REQ-0729, C001-REQ-0736, C001-REQ-0703, state machine §3, `engine.rs` `Inner::bash_call`
- **Answer:** Bypass approves them, as built (Recommended)
- **Extracted instructions:** none

## Round 39 — 2026-12-05

Revision for the defects C001-T-134 raised (D-038, D-039, D-040, D-041). Facts the conductor records without a question, as observed in the C001-T-134 step 1c run (critic CR-97): Git for Windows mounted `/tmp` on the Windows user's temporary directory (`usertemp`), not on the TMP/TEMP of the started shell; `/cygdrive` is neither listed nor opened as a drive (D-038). For D-039 the spec says "may evaluate", and the rule is unchanged (P-01's request, 2026-12-05).

### Q-mountparse-01 — On Git for Windows, the session query's mount lines (from /proc/mounts) write spaces raw: 'C:/Program Files/Git / ntfs binary,noacl,auto 1 1'. Both the Windows path and the mount point could contain spaces. How should oxigent parse a mount line?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (conductor)
- **Why it matters:** decides C001-IF-011 §8 "Git Bash paths without a drive" item 3 and unblocks D-021 and the Windows rows of C001-TC-113 (C001-T-134).
- **Options:**
  1. Split right, refuse ambiguity (Recommended) — drop the four fixed fields from the right (type, options, two numbers) and decode `\040`-style escapes if present; split the rest at the one space followed by `/` that leaves a drive or UNC path on the left; if more than one split fits, the table counts as unavailable (§8 item 6).
  2. Mount point has no spaces — the last token before the four fields is the mount point; a user `/etc/fstab` mount point with a space maps to the wrong file.
- **Rejected:** parse the output of the `mount` program — an external program, and just as ambiguous; one `cygpath` call per path — one process per path.
- **Sources:** D-038, C001-IF-011 §8, C001-T-134 step 1c
- **Answer:** Split right, refuse ambiguity (Recommended)
- **Extracted instructions:** none

### Q-casenesting-01 — D-040: brush-parser 0.5.0 takes exponential time on nested 'case' (16 levels: 3 s, 20 levels: 50 s in a debug build). The 64-level bound still lets one Bash call hang the permission check for hours. What should the spec do?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (conductor)
- **Why it matters:** decides C001-IF-011 §4.1 "Nesting bound" (C001-REQ-0729, C001-NFR-009) and C001-TS-07520.
- **Options:**
  1. Each case counts 8 levels (Recommended) — at most 8 nested `case` commands fit (about 0.05 s in a debug build); deeper is unparseable; new C001-TS-07520 rows at 8 and 9.
  2. Time limit on the parse — a thread cannot be stopped, so an abandoned parse keeps a core busy, possibly for hours.
  3. Accept the risk (RK entry) — a model-written command can still stall the permission check.
- **Rejected:** patch or fork brush-parser — a fork to maintain.
- **Sources:** D-040, D-031, C001-IF-011 §4.1, C001-TS-07520
- **Answer:** Each case counts 8 levels (Recommended)
- **Extracted instructions:** none

### Q-ts07518rows-01 — D-041: TS-07518 rows 2 and 3 expect the suggestion 'Bash(id)', but 'id' is in the §5 read-only set, so it is approved silently and never suggested. Which should change?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-TS-07518 rows 2 and 3 are `#[ignore = "D-041"]` in C001-T-134.
- **Options:**
  1. Use make in rows 2 and 3 (Recommended) — `$(make)` is not read-only, so the rows test what they meant to; the read-only set stays.
  2. Drop id from read-only set — the rows hold as written; other scenarios relying on `id` would need re-checking.
- **Sources:** D-041, C001-TS-07518, C001-IF-011 §5, §9
- **Answer:** Use make in rows 2 and 3 (Recommended)
- **Extracted instructions:** none

## Round 40 — 2026-12-05

Defect D-044 (raised by the implementer on C001-T-083) and an implementer note from C001-T-081.

### Q-ts1331windows-01 — How does the spec cover Windows for C001-TS-1331, whose terminal bytes ConPTY does not pass through?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-TS-1331 asserts the bytes of standard output and standard error with a terminal; on Windows the ConPTY pseudo-console re-renders output (U+0008, U+001F, U+007F, U+009F lost) and interprets the restore sequence, so the bytes never reach the harness (portable-pty 0.9.0, Windows 11, C001-T-083). C001-T-083 is blocked and later C001-M-06 tasks depend on it.
- **Options:**
  1. @unix + Windows unit tests (Recommended) — tag C001-TS-1331 `@unix`; Windows covered by the unit checks of the console-mode decision (C001-TC-085, C001-DOD-037) plus a Windows byte test of the restore writer with standard error redirected and the mode query injected; matches the note under C001-TS-1332.
  2. @unix + parity note only — tag `@unix`, record the Windows gap as a parity note; the writer's bytes are never checked on Windows.
- **Rejected:** keep Windows in the binary-level scenario through mintty — the CI runners have no mintty (note under C001-TS-1332, Q-mintty-01); make standard error a terminal and still capture its bytes on Windows — no safe mechanism exists (C001-T-083 measurement).
- **Sources:** D-044; C001-TS-1331, C001-TS-1332 note, C001-REQ-1248, C001-IF-004 "Terminal state", C001-DOD-037, C001-ADR-011
- **Answer:** @unix + Windows unit tests (Recommended)
- **Extracted instructions:** none

### Q-compactorder-01 — Keep the C001-T-074 order fix found by C001-TS-1219 (status message with the cleared status before the compact-boundary message)?
- **Blocking:** no · **Material:** no
- **Why it matters:** the fix changes behaviour shipped in `v0.1.0-alpha.5`; C001-REQ-1004, C001-REQ-1005, C001-TS-1012 and C001-TS-1015 fix no relative order, C001-TS-1219 puts the cleared status first.
- **Options:**
  1. Keep, name in CHANGELOG (Recommended) — keep the fix and its core test; the alpha.6 CHANGELOG names the changed order.
  2. Revert to the old order — boundary first; adapt the C001-TS-1219 test instead.
- **Sources:** implementer note on C001-T-081 (e48a65e); C001-T-074, C001-TS-1219
- **Answer:** Keep, name in CHANGELOG (Recommended)
- **Extracted instructions:** none

## Round 41 — 2026-12-05

Spec critic findings CR-100 and an observation of the D-044 re-review (`90-critic-report.md`).

### Q-restorewindows-01 — How does the spec cover Windows for C001-TS-1326 to C001-TS-1330 and C001-TS-1333, which assert restore-sequence bytes on a terminal standard error?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5
- **Why it matters:** the cause of D-044 applies to them: ConPTY interprets the restore sequence written to a terminal standard error, so these scenarios cannot pass on Windows, and C001-T-084, C001-T-086, C001-T-088 and C001-T-106 would each block on a defect like D-044 (CR-100).
- **Options:**
  1. @unix + unit checks (Recommended) — tag the six `@unix`; unit-level Windows checks of each write point (before an approval or trust prompt, at each return to the input prompt, before exit) and of the mode-on outcome in the note under C001-TS-1332 and C001-DOD-037.
  2. Screen-state check via ConPTY — a Windows variant that renders the ConPTY output in a terminal emulator and checks the restored prompt state; a new test dependency and per-scenario variants.
  3. @unix + parity note — no new tests; the write points are never checked on Windows.
- **Rejected:** keep the scenarios on Windows unchanged — D-044 measured that the bytes never reach the harness; run them under mintty — the CI runners have no mintty (Q-mintty-01).
- **Sources:** critic CR-100; D-044, C001-TS-1326 to C001-TS-1330, C001-TS-1333, C001-REQ-1248, C001-DOD-012, C001-DOD-037, Q-ts1331windows-01
- **Answer:** @unix + unit checks (Recommended)
- **Extracted instructions:** none

### Q-ctrlwindowsmeasure-01 — Should the implementer measure now whether C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 hit the same ConPTY limit on Windows?
- **Blocking:** no · **Material:** no
- **Why it matters:** they check for no raw control character on a terminal standard error and run on Windows; ConPTY may add or drop control characters (critic observation, not measured), which would block C001-T-087 and C001-T-106 mid-task.
- **Options:**
  1. Measure before T-087 (Recommended) — one of them run on Windows with the C001-T-083 harness while C001-T-083 is finished; any further defect is raised before C001-T-087 and C001-T-106 start.
  2. Wait until they run — a defect, if any, is raised when C001-T-087 or C001-T-106 reaches them.
- **Sources:** D-044 re-review, "Observation outside the reviewed set"
- **Answer:** Measure before T-087 (Recommended)
- **Extracted instructions:** none

## Round 42 — 2026-12-05

Defect D-045 (raised by the implementer from the ConPTY probe of C001-T-083).

### Q-ctrlwindows-01 — How does the spec cover Windows for the "standard error holds no raw U+001B / U+0007" steps of C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5
- **Why it matters:** the ConPTY probe (C001-T-083, part (b)) showed that ConPTY adds raw control sequences of its own to every Windows terminal transcript (ESC[6n, ESC[?9001h, ESC[?1004h, the window title ending in a raw BEL, cursor moves in place of line feeds), so these steps cannot be observed on Windows as written; C001-T-087 and C001-T-106 hold the four scenarios.
- **Options:**
  1. @unix + Windows unit checks (Recommended) — the steps run on Linux and macOS; on Windows, the escape-module tests and a unit check with standard error captured to a writer assert no raw control byte; probe part (c) showed escaped text survives ConPTY.
  2. Filter ConPTY's sequences — assert on the transcript minus a fixed list of ConPTY-added sequences; depends on the ConPTY version and could hide a sequence the binary wrote.
  3. @unix + parity note only — no extra Windows check beyond the existing escape-module tests.
- **Rejected:** keep the steps on Windows unchanged — the probe shows they cannot pass; capture standard error to a file on Windows inside the scenario — the scenarios test a terminal standard error, which is what the steps are about.
- **Sources:** D-045; ConPTY probe of C001-T-083 (a2a3d48, docs/parity-notes.md); C001-TS-1301, C001-TS-1302, C001-TS-1320, C001-TS-1321, C001-REQ-1242; Q-ts1331windows-01, Q-restorewindows-01
- **Answer:** @unix + Windows unit checks (Recommended)
- **Extracted instructions:** none

### Q-continuet084-01 — May the implementer continue with C001-T-084 and C001-T-085 while D-045 is revised?
- **Blocking:** no · **Material:** no
- **Why it matters:** probe part (a) passed; the four scenarios of D-045 are planned only in C001-T-087 and C001-T-106; the implementer stopped before C001-T-084.
- **Options:**
  1. Yes, T-084 and T-085 (Recommended) — neither holds the four scenarios; C001-T-087 and C001-T-106 wait until the D-045 revision is approved (G2, G3).
  2. Wait for the revision — the critical path idles for the revision's duration.
- **Sources:** D-045 hand-off; C001-T-083 step 9 outcome rule
- **Answer:** Yes, T-084 and T-085 (Recommended)
- **Extracted instructions:** none

## Round 43 — 2026-12-05

Defects D-047 and D-048, found by the D-046 placement sweep of the 20-plan critic (CR-63, CR-65). Asked in the same round as 20-plan Round 15.

### Q-ts1289exit-01 — C001-TS-1289 says a single-turn run interrupted with Ctrl+C exits with the failed-run status; C001-IF-004 and C001-T-088's check say 130. Which status holds?
- **Blocking:** yes · **Material:** no
- **Why it matters:** with `<F>` the scenario needs the exit mapping of C001-T-087, outside the closure of C001-T-088; an edge would lengthen the critical path from 40.5 to 44.5 days.
- **Options:**
  1. 130, as IF-004 says (Recommended) — only the scenario changes; no edge, no schedule change.
  2. Failed-run status (1) — C001-IF-004 and check (5) change; edge C001-T-088 → C001-T-087; +4 days.
- **Sources:** critic CR-63 (20-plan); D-047; C001-TS-1289, C001-IF-004, C001-T-088, C001-T-087
- **Answer:** 130, as IF-004 says (Recommended)
- **Extracted instructions:** none

### Q-ts0823cli-01 — C001-TS-0823 has a CLI session save project, local and user permission updates, but the CLI saves only local updates (C001-REQ-1216). How should the scenario change?
- **Blocking:** yes · **Material:** no
- **Why it matters:** no task can build a CLI path saving project or user updates without contradicting C001-REQ-1216.
- **Options:**
  1. CLI run, local only (Recommended) — local updates through allow always over 3 turns; stays in C001-T-086; project and user saves keep SDK-level coverage (C001-TS-0795).
  2. SDK run, all three — a permission callback replaces the CLI; an SDK-level test outside the CLI tasks.
- **Sources:** critic CR-65 (20-plan); D-048; C001-TS-0823, C001-REQ-1216, C001-REQ-0757, C001-T-086
- **Answer:** CLI run, local only (Recommended)
- **Extracted instructions:** none

## Round 44 — 2026-12-06

Defect D-049, raised by the implementer of C001-T-085 (7325600).

### Q-d049order-01 — The SDK asks for approval of two parallel Read calls at the same moment and the CLI serves them in arrival order; C001-TS-1296 expects the /etc/hosts prompt first, which no requirement says. How should this be settled?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (analysis in the conductor's message)
- **Why it matters:** C001-T-085 cannot close, and C001-T-087, C001-T-106 and C001-T-086 wait on it.
- **Options:**
  1. Any order (Recommended) — only C001-TS-1296 changes; matches C001-REQ-1214 (arrival order).
  2. SDK asks in call order — serialises parallel approvals; C001-IF-001 §8 and C001-REQ-0748 change, SDK code and a new task.
  3. CLI sorts by position — the C001-IF-004 handler gets the call position; SDK and CLI code change.
- **Rejected:** the CLI holds prompts until the earlier calls ask — it cannot know that a call auto-allowed by a rule will never ask.
- **Sources:** D-049; C001-TS-1296, C001-REQ-1214, C001-REQ-0748, C001-IF-001 §8, C001-IF-004
- **Answer:** Any order (Recommended)
- **Extracted instructions:** none
- **Applied to:** C001-TS-1296 (either order; files under the run's home so it runs on Windows) and C001-TS-1333 (same pair of prompts, either order).

## Round 45 — 2026-12-06

Scenario-wording sweep of the 22 open tasks (`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md`), asked before this revision opened. Q-oraclebudget-01 and Q-oracleceiling-01 of the same rounds concern the plan and are logged in 20-plan.

### Q-evalratio-01 — Which ratio decides C001-NFR-016 and C001-DOD-031?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (critic SW-C-01)
- **Why it matters:** the NFR-016 metric line (count ratio) and its threshold line and C001-DOD-031 (share of the oracle's scenarios) give different verdicts; C001-T-111 must compute one number.
- **Options:**
  1. Share of oracle's (Recommended) — matches the threshold line and DOD-031; cannot exceed 100 %; only the metric line changes.
  2. Count ratio — matches the metric line and C001-T-111; a runtime success where the oracle fails can offset a miss.
- **Rejected:** both must reach 80 % — doubles the criterion; agreement over the union — penalises runtime successes, not intended.
- **Sources:** SW-C-01; C001-NFR-016, C001-DOD-031, C001-T-111
- **Answer:** Share of oracle's (Recommended)
- **Extracted instructions:** none

### Q-panichook-01 — C001-TS-01090 row "boom": the panic hook also counts the handler's own panic. Which wording?
- **Blocking:** yes · **Material:** no
- **Why it matters:** as written the row cannot pass on any platform (SW-B-14, blocker).
- **Options:**
  1. Hook ignores boom (Recommended) — every other panic still counts.
  2. Expect count 1 — a runtime panic would hide behind the 1.
- **Sources:** SW-B-14; C001-TS-01090, C001-T-094
- **Answer:** Hook ignores boom (Recommended)
- **Extracted instructions:** none

### Q-maxturnszero-01 — C001-TS-01090 row "max_turns 0" expects a stream, but C001-REQ-0135 rejects the options at build. What should the row state?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the row contradicts C001-REQ-0135 and C001-TS-01066 (SW-B-15).
- **Options:**
  1. Build error, 0 panics (Recommended) — matches C001-REQ-0135, keeps a no-panic check.
  2. Remove the row — the no-panic check for this input is lost.
- **Sources:** SW-B-15; C001-TS-01090, C001-REQ-0135, C001-TS-01066
- **Answer:** Build error, 0 panics (Recommended)
- **Extracted instructions:** none

### Q-helpertimeout-01 — C001-NFR-003 lists a key-helper timeout run, but no timeout exists (C001-REQ-0209 warns after 10 s). What should the canary method run?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-T-091 cannot build a run for a behaviour that does not exist (SW-B-06).
- **Options:**
  1. 11 s slow helper (Recommended) — scans the C001-REQ-0209 warning for the canary.
  2. Drop the run — the warning output is never scanned.
- **Sources:** SW-B-06; C001-NFR-003, C001-REQ-0209, C001-T-091
- **Answer:** 11 s slow helper (Recommended)
- **Extracted instructions:** none

### Q-semverminor-01 — C001-TS-01042 expects cargo-semver-checks to "classify the change as minor", which the tool does not print; the probe is doc(hidden). How should the last step read?
- **Blocking:** yes · **Material:** no
- **Why it matters:** the C001-T-095 assertion has no matching tool output (SW-B-18, SW-C-19, merged).
- **Options:**
  1. --release-type minor (Recommended) — no failure expected; probe variants visible under the probe cfg.
  2. Drop the clause — only the fixture compile check remains.
- **Sources:** SW-B-18, SW-C-19 (merged); C001-TS-01042, C001-T-095
- **Answer:** --release-type minor (Recommended)
- **Extracted instructions:** none

## Round 46 — 2026-12-06

### Q-msrvdrift-01 — C001-NFR-010 requires rust-version to equal stable minus 2 "at the time of the CI run". When should the equality be checked?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (critic SW-B-22)
- **Why it matters:** the equality turns false at the next stable release (about 2026-12-24) with no code change.
- **Options:**
  1. At release (Recommended) — C001-T-095 records the dated equality in the release record; the msrv job tests the declared version.
  2. In CI — always current; needs network access and a bump every six weeks.
- **Rejected:** at most stable minus 2 — departs from constitution default NFR-D-01; keep the wording — fails after the next release.
- **Sources:** SW-B-22; C001-NFR-010, C001-T-095
- **Answer:** At release (Recommended)
- **Extracted instructions:** none

## Round 47 — 2026-12-06

### Q-mixedcaseproxy-01 — On Windows `Http_Proxy` is the same variable as `HTTP_PROXY`, but the SDK reads only the all-upper and all-lower spellings. Keep this or match Windows?
- **Blocking:** no · **Material:** no
- **Why it matters:** raised by the architect while applying SW-A-07 to C001-IF-014 §2; parity with the reference ("upper or lower case") against the OS behaviour.
- **Options:**
  1. Keep as built (Recommended) — matches the reference and the built code and tests; no change.
  2. Match Windows — any spelling counts on Windows; changes C001-IF-014 §2 and the proxy code.
- **Sources:** architect hand-back (SW-A-07); C001-IF-014 §2; test `proxy_other_variables_are_ignored`
- **Answer:** Keep as built (Recommended)
- **Extracted instructions:** none

## Round 48 — 2026-12-06

P-01's requests after a manual try of the `oxigent` CLI (alpha.6): "add both + on exit (3 ways) show up the id of the session that was quit" (both = show the resumed session and its last turns; list a folder's sessions).

### Q-cliplacement-01 — Where should the three CLI additions go?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 3 (presented in full)
- **Why it matters:** scope of CHG-001; reopens G2 and G3.
- **Options:**
  1. Revise CHG-001 now (Recommended) — spec revision, then plan revision with new M-07 tasks; ships in v0.1.0.
  2. New change later — note now, CHG-002 after the archive.
  3. New change now — CHG-002 alongside M-07, same CLI crate.
- **Rejected (added for CR-138):** Drop the requests — against P-01's instruction ("add both + …"); no fourth placement exists beyond this change, a later change, or a parallel change.
- **Answer:** Revise CHG-001 now (Recommended)
- **Extracted instructions:** none

### Q-clireplay-01 — When a session is resumed (--continue or --resume), what should the CLI show before the new turn?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (none; ID only; ID + last 3; ID + full transcript; ID + last N with flag)
- **Why it matters:** new C001-IF-004 output and CAP-12 requirements.
- **Options:**
  1. ID + last 3 exchanges (Recommended) — at a terminal only: a "resumed session <id>" line, then the last 3 user prompts and final reply texts, escaped, on standard error; tool calls one line each; JSON and piped runs show nothing extra.
  2. ID + full transcript — complete, floods long sessions.
  3. ID + last N, flag — `--replay <N>`; one more flag.
- **Rejected:** none (no context, against P-01's request); ID only (P-01 asked for the turns).
- **Answer:** ID + last 3 exchanges (Recommended)
- **Extracted instructions:** none

### Q-clilist-01 — How should the CLI list the sessions of a folder?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (flag; picker on bare --resume; both; `sessions` subcommand)
- **Why it matters:** new C001-IF-004 flag and output.
- **Options:**
  1. --list-sessions flag (Recommended) — sessions of the working folder (or --cwd), newest first: ID, last-modified time, turn count, start of the first prompt; text, or one record per line with json/jsonl; no model call.
  2. Picker on bare --resume — changes --resume syntax, terminal only.
  3. Both — about twice the work.
- **Rejected:** `oxigent sessions` subcommand — C001-IF-004 has no subcommands; adds a grammar.
- **Answer:** --list-sessions flag (Recommended)
- **Extracted instructions:** none

### Q-cliexitid-01 — When a conversation ends (exit, end of input, Ctrl+C at the prompt), which runs print the ID of the session that ended?
- **Blocking:** yes · **Material:** no
- **Why it matters:** standard-error content of every run kind.
- **Options:**
  1. Conversations only (Recommended) — one "session <id>" line on standard error at every end of a terminal conversation, termination (143) included; single-turn runs unchanged.
  2. Every run — single-turn text runs also print it.
- **Answer:** Conversations only (Recommended)
- **Extracted instructions:** none

## Round 49 — 2026-12-06

Defect D-054 (implementer, C001-T-096).

### Q-d054-01 — C001-TS-01015 assumes "the SDK uses a maximum of 16 output tokens", but nothing sets it (the SDK always sends the model table's max_output_tokens). How is it settled?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 3 (presented in full)
- **Why it matters:** blocks the C001-TS-01015 oracle driver of C001-T-096.
- **Options:**
  1. Gateway caps it (Recommended) — in the oracle run the gateway rewrites max_tokens to 16 on both sides and the Given says so; no SDK scope change.
  2. New SDK option — max_output_tokens option (maybe a CLI flag); scope change.
  3. Mock-only scenario — drop @oracle; loses the parity check.
- **Rejected (added for CR-138):** The oracle's own output-token variable (CLAUDE_CODE_MAX_OUTPUT_TOKENS) with a gateway cap on the SDK side only — two different mechanisms for one Given, so a difference could come from the mechanism rather than the SDK.
- **Sources:** D-054; C001-TS-01015; `50-interfaces/messages-api-usage.md`
- **Answer:** Gateway caps it (Recommended)
- **Extracted instructions:** none

## Round 50 — 2026-12-06

Spec-writer questions on the Round 48 additions.

### Q-clireplay-02 — When a resumed session's last 3 exchanges are shown at a terminal, should long prompts and replies be cut?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-REQ-1255 shows them in full; a piped prompt can hold up to 10 MiB (C001-REQ-1238).
- **Options:**
  1. Show in full (Recommended) — matches Round 48 and the C001-IF-004 draft; no extra rule.
  2. Cut at 20 lines — "… N more lines" mark; one more layout rule.
- **Sources:** C001-REQ-1255, Q-clireplay-01, C001-IF-004
- **Answer:** Show in full (Recommended)
- **Extracted instructions:** none

### Q-sessionhelpers-01 — Listing and the resume display need two new public SDK functions, list_sessions and recent_exchanges, bringing forward part of the session helpers C001-DEC-005 defers. Accept?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (presented in full)
- **Why it matters:** public API scope; C001-DEC-005 (F-20 row) and CAP-09 parity notes.
- **Options:**
  1. Add the two SDK functions (Recommended) — small public facade functions over C001-IF-010; the deferral narrowed to the helpers still deferred.
  2. CLI-internal only — hidden functions; bends "built on the public crates only" of C001-IF-004.
- **Rejected (added for CR-138):** The CLI reading the storage directory itself — the CLI may not read transcripts (C001-IF-009) and would duplicate the storage format; a `Client` method — listing needs no connection or session, so a free function over `Options` fits better (architecture §6.2).
- **Sources:** spec-writer hand-back; C001-DEC-005; CAP-09 parity notes
- **Answer:** Add the two SDK functions (Recommended)
- **Extracted instructions:** none

## Round 51 — 2026-12-06

Test-designer question and a conductor question on the Round 48 additions.

### Q-cliexitid-02 — When a new conversation ends before any message was sent, should the CLI still print the session line?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-REQ-1268 prints it at every end; C001-IF-004 leaves it out (no transcript, --resume fails with ERR-SES-001).
- **Options:**
  1. Leave it out (Recommended) — only when the session can be resumed; C001-REQ-1268 narrowed.
  2. Always print it — literal Round 48; prints an ID --resume rejects.
- **Sources:** C001-REQ-1268, C001-IF-004, Q-cliexitid-01
- **Answer:** Leave it out (Recommended)
- **Extracted instructions:** none

### Q-clilistjson-01 — In the --list-sessions JSON records, is first_prompt cut like the text listing or whole?
- **Blocking:** no · **Material:** no
- **Why it matters:** C001-REQ-1260 and C001-IF-016 (maxLength 53 with the marker); record size for piped prompts up to 10 MiB.
- **Options:**
  1. Cut, same as text (Recommended) — 50 characters plus "...", one rule; whole prompt via recent_exchanges.
  2. Whole prompt in JSON — no marker; records up to 10 MiB.
- **Sources:** architect hand-back (C001-IF-016), C001-REQ-1259, C001-REQ-1260
- **Answer:** Cut, same as text (Recommended)
- **Extracted instructions:** none

## Round 52 — 2026-12-07

Critic questions on the session additions (CR-127, CR-130).

### Q-cliexitid-03 — The Round 51 rule prints the session line only when the session can be resumed; C001-IF-004 prints it after any successful send. Follow the rule exactly or accept the rare case?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** session-line condition in C001-IF-004, architecture §6.2, C001-REQ-1268 (CR-127).
- **Options:**
  1. Follow exactly (Recommended) — for a new session the app checks at exit with recent_exchanges (limit 0) and writes the line only if it succeeds; one scenario added.
  2. Accept the rare case — keep the send rule; C001-REQ-1268/1269 state the exception.
- **Rejected:** decide from turn results — a termination in the first turn arrives before any result; always print with "(not saved)" — same check, second line format.
- **Sources:** CR-127, Q-cliexitid-02, C001-REQ-1268, C001-IF-004
- **Answer:** Follow exactly (Recommended)
- **Extracted instructions:** none

### Q-d054-02 — C001-TS-01015 caps max_tokens at 16 in the gateway, but a thinking budget (minimum 1024) makes the API reject every request. How does the scenario avoid that?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-TS-01015 cannot run otherwise (CR-130).
- **Options:**
  1. Gateway drops thinking (Recommended) — in this mode the gateway also removes the thinking parameter on both sides.
  2. Thinking off on both sides — the Given configures both sides; relies on a setting on each side.
- **Sources:** CR-130, D-054, Q-d054-01
- **Answer:** Gateway drops thinking (Recommended)
- **Extracted instructions:** none

## Round 53 — 2026-12-07

Revision for D-057 (outside cause of D-052; P-01 ruling "Fix in repo: revise spec", mailbox cnd-0014). Questions from the spec-writer on C001-REQ-0532.

### Q-winconsole-01 — On Windows, should only Bash tool commands be kept off the console of the runtime process, or also the runtime's other Git Bash starts: the key helper and the Windows session query?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** which components the D-057 fix covers; the key helper (C001-REQ-0207, C001-REQ-0208) and the session query (C001-IF-011 §8) start Git Bash through C001-COMP-016 and can hit the same race.
- **Options:**
  1. All three (Recommended) — one rule in the shared process runner covers Bash commands, the key helper and the session query.
  2. Bash tool only — matches the ruling's wording; the other two keep the race, recorded as a risk.
  3. Bash + session query — the two starts during a turn; the key helper keeps the race.
- **Rejected:** every child process (hooks, stdio MCP servers, status line) — none exists in CHG-001 (RC-36, RC-37 are later changes); a runner-level rule reaches them later.
- **Sources:** D-057, D-052, C001-REQ-0532, C001-REQ-0207, C001-REQ-0208, C001-IF-011, C001-COMP-016
- **Answer:** All three (Recommended)
- **Extracted instructions:** none

### Q-winconsole-02 — After the change, how many clean Windows CLI runs under CPU load confirm the D-057 cause and close D-052?
- **Blocking:** no · **Material:** no
- **Why it matters:** the cause is inferred (2 hangs in 50 jobs under load, 0 in 39 without); the count sets the closing condition of D-057 and D-052 and when the Windows cli_* tests leave the non-blocking job. The plan's counted-run rule (10 clean runs, no load) alone would pass a 4 % race by chance about 2 times in 3.
- **Options:**
  1. 100 under load (Recommended) — 100 Windows CLI jobs under CPU load, 0 hangs, plus the plan's 10 counted runs.
  2. 50 under load — same, 50 jobs; a clean 50 happens by chance about 13 % of the time.
  3. Plan's 10 runs only — the existing counted-run rule.
- **Sources:** D-057, D-052, 20-plan Q-cievidence-01, Q-d052blocking-01
- **Answer:** 100 under load (Recommended)
- **Extracted instructions:** none (a 20-plan matter: closing condition of D-057 and D-052 in C001-T-139)

## Round 54 — 2026-12-07

Critic questions on the D-057 revision (CR-140, CR-141, CR-142).

### Q-helperinterrupt-01 — On Windows a key helper that prompts at the console now waits with no input, and a key-helper run has no time limit. What should end such a run?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-IF-012 §9 item 5 names an interrupt as the end of such a run, but C001-REQ-0137 and the turn state machine define no interrupt outcome during a key-helper run (CR-142).
- **Options:**
  1. Interrupt ends it (Recommended): a new CAP-02 requirement says an interrupt or cancel during a key-helper run terminates its process tree before the turn ends. Before the first model request, the turn ends with error_during_execution / turn_setup_failed. A state-machine row and one scenario are added.
  2. Time limit on helper runs: a run that passes a fixed limit is terminated and counts as a failed attempt (C001-REQ-0210). This overturns Q-helpertimeout-01.
  3. Accept the residual: C001-REQ-0242 and the parity notes state the wait. Ctrl+C does not end such a turn.
- **Rejected:** exempt the key helper from the console rule (it reverses Q-winconsole-01).
- **Sources:** CR-142, D-057, C001-REQ-0242, C001-REQ-0137, C001-IF-012, Q-helpertimeout-01
- **Answer:** Interrupt ends it (Recommended)
- **Extracted instructions:** none

### Q-consoletest-01 — The console checks need AllocConsole, FreeConsole and GetConsoleProcessList, which are unsafe fn in the pinned windows crate, while workspace crates forbid unsafe (C001-CON-16). Which route should these tests take?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** without a route the six scenarios cannot be written in oxigent-it as specified (CR-140). It also fixes the shared-console flakiness (CR-141).
- **Options:**
  1. Safe flags + outside helper (Recommended): the test starts the runtime test process with a console of its own through std's safe creation_flags. The probe and the console-list reader are a small program outside the workspace. C001-CON-16 is unchanged.
  2. Allow unsafe in test code: a recorded exception to C001-CON-16 for oxigent-it console helpers.
  3. Vetted dependency in 20-plan: C001-CON-16's escape clause. No known crate offers these calls.
- **Rejected:** call the pinned windows 0.62.2 crate directly (the calls are unsafe fn).
- **Sources:** CR-140, CR-141, C001-CON-16, C001-AC-0532.1
- **Answer:** Safe flags + outside helper (Recommended)
- **Extracted instructions:** none

## Round 55 — 2026-12-07

Defect D-058, raised by the implementer under C001-T-142 (mailbox impl-0019).

### Q-d058-01 — Row 4 of C001-TS-1340 expects standard error to name "--permission-mode", but ERR-CLI-002's fixed text names only "--allow-bypass-permissions". Which side changes?
- **Blocking:** yes · **Material:** no
- **Why it matters:** this row is the only failing test on Linux, macOS, msrv and coverage in ci 47897751133. It blocks C001-T-142 and the first all-green run (D-055).
- **Options:**
  1. Fix the scenario row (Recommended): row 4's <flag> becomes "--allow-bypass-permissions". Spec only, no code change.
  2. Change ERR-CLI-002 text: name --permission-mode in the message. Catalogue, code and run-mode scenarios change.
- **Sources:** D-058, C001-TS-1340, ERR-CLI-002, C001-REQ-1223
- **Answer:** Fix the scenario row (Recommended)
- **Extracted instructions:** none. Applied by the conductor: C001-TS-1340 Examples row 4, <flag> "--allow-bypass-permissions".

## Round 56 — 2026-12-08

Critic question on the Windows line reader touch-up (CR-146). D-062 was ruled outside a round on 2026-12-08: "Use a priced model (Recommended)" (mailbox cnd-0038).

### Q-minttyahead-01 — Under Git Bash's mintty (stdin is a pipe), the Windows reader reads one line only when asked, so a line typed during a turn stays in the pipe and the next approval or trust prompt reads it as its answer. Read ahead there, or accept?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4
- **Why it matters:** C001-REQ-1244 (Must) and architecture §6.1 accept only a partial line surviving under mintty. As written, a typed-ahead "a" can answer "allow always" with no ERR-CLI-009 notice.
- **Options:**
  1. Read ahead on a pipe (Recommended): when stdin is not a console, the Windows reader reads lines as they arrive, as on Linux and macOS, so they enter the type-ahead queue and are dropped at a prompt.
  2. Accept the residual: the spec states that under mintty a whole typed-ahead line can answer the next prompt (C001-RISK-016).
- **Rejected:** no prompts under mintty (against Q-mintty-01); peek and drain the pipe (needs unsafe, C001-CON-16).
- **Sources:** CR-146, C001-IF-004, C001-REQ-1244, C001-RISK-016, Q-mintty-01, Q-adr010-01, impl-0052
- **Answer:** Read ahead on a pipe (Recommended)
- **Extracted instructions:** none

## Round 57 — 2026-12-09

Defect D-066, raised in the C001-T-099 release review (C001-DOD-032 failed; mailbox impl-0076).

### Q-d066-01 — The OS-version lookup of C001-REQ-1106 (`cmd /C ver` on Windows, `sw_vers` on macOS) starts a process outside the process runner at each session start, which C001-DOD-032 does not allow. How to fix?
- **Blocking:** yes · **Material:** yes
- **Options:**
  1. Route through the runner (Recommended): the lookup goes through C001-COMP-016's runner (off the console, Job Object, cleanup), with a test. A spec touch-up names it as a fourth allowed start in C001-DOD-032 and the console requirements. Small code change under C001-T-072.
  2. File on macOS, runner on Windows: same spec touch-up, slightly more code.
  3. New crate on Windows: an ADR change and a new dependency.
- **Candidates considered:** 4
- **Rejected:** keep the direct start and document it as a fourth allowed start outside the runner. That leaves the lookup on the console with no Job Object, against C001-ADR-013.
- **Sources:** D-066, impl-0076, C001-DOD-032, C001-REQ-1106, C001-REQ-0532, C001-COMP-016, C001-T-072
- **Answer:** Route through the runner (Recommended)
- **Extracted instructions:** none

### Q-dodreview-01 — Are review records by independent AI review agents enough for the DoD review items (017, 021, 032, 033, 035, 036)?
- **Blocking:** no · **Material:** no
- **Options:**
  1. AI reviewers are fine (Recommended): P-01 sees the outcomes at the implementation gate.
  2. I review some myself.
- **Sources:** impl-0076, C001-T-099
- **Answer:** AI reviewers are fine (Recommended)
- **Extracted instructions:** none

### Q-dod017obs-01 — The C001-DOD-017 review passed with two observations: O1, a base URL with `user:pass@` shows the password in ERR-CFG-016 and in connection errors; O2, a key-helper key is not on the diagnostics scrubber's secret list. What should we do?
- **Blocking:** no · **Material:** yes
- **Options:**
  1. Fix both (Recommended): O1 redacts the userinfo of any URL in errors and diagnostics (`***@`), a small change to the error text recorded in the error catalogue. O2 adds the helper's key to the scrubber's secret list. Tests for both.
  2. Fix O2 only.
  3. Record only.
- **Candidates considered:** 4
- **Rejected:** drop the value from ERR-CFG-016, as ERR-CFG-021 does. That loses the diagnostic value of the rejected URL.
- **Sources:** impl-0077, C001-DOD-017, ERR-CFG-016, `docs/reviews/C001-DOD-017.md`
- **Answer:** Fix both (Recommended)
- **Extracted instructions:** none. Recorded in the current spec and plan touch-up.
