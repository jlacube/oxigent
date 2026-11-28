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
