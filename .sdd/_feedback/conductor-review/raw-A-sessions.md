# Conductor review, scope A: the conversation with P-01, as seen in the session transcripts

Reviewer: sdd-critic (adversarial post-mortem; read-only except this file). Reviewed on 2026-12-09.

## Scope and method

- Sessions read (Grep plus small Read ranges, never whole files), all under
  `~/.claude/projects/C--Sandbox-ClaudeCode-rust-agents-sdk/`:

  | Tag | File | Role | Span |
  |---|---|---|---|
  | `CND1` | `342acfa9-9e8e-496b-90dc-ba0247c1a11b.jsonl` | conductor, init to mailbox set-up | 2026-11-28 → 2026-12-07 |
  | `CND2` | `af7f08cb-1e8c-4a8a-aabc-dfc9210df0a8.jsonl` | conductor with the mailbox loop | 2026-12-07 → 2026-12-09 |
  | `LOOP` | `cb38b8e7-013e-42f9-b764-399148f37260.jsonl` | aborted conductor session (loop could not be scheduled) | 2026-12-07 |
  | `IMP` | `b28281b8-4a61-4dec-b8f9-73c483d6d4d6.jsonl` | implementer (plain Claude Code + project skill) | 2026-11-29 → 2026-12-09 |

  `CND1:22557` means line 22557 of that transcript.
- Also read: the auto-memory folder `memory/` (11 notes), the conductor's agent memory
  `.claude/agent-memory/architect-sdd-conductor/`, the questions logs and the Gate log of CHG-001,
  `.sdd/_notes/architect-plugin-placement-check.md`, and the plugin
  `C:/Sandbox/architect-releases/0.1.1-marketplace/plugins/architect/` (written `plugin/` below).
- Counting rules: P-01 messages are user records with `"origin":{"kind":"human"}` or typed text,
  excluding loop ticks, hand-backs and command expansions. Duplicate transcript records (same
  tool-use ID written twice) are counted once. Costs marked "estimate" use the Opus 5.5 list
  rate for cache reads from `memory/api-cost-equivalent.md:13` ($0.20 per million tokens).

## Key numbers

| Measure | Value | Source |
|---|---|---|
| Interview rounds logged / questions logged | 107 rounds (ideation 12, spec 57, plan 38) + constitution; 222 questions | `## Round` and `### Q-` headings in the four `questions-log.md` |
| Logged answers that picked the "(Recommended)" option | 201 of 222 (91 %); ideation only 16 of 24 (67 %) | `- **Answer:**` lines |
| Gate dialogs answered | 45 (36 in CND1, 9 in CND2), every one "Approve"; 0 waivers, 0 Revise, 0 Stop | tool results `"=\"Approve\"` |
| Gate log | 40 approvals + 30 revisions after the first G3; defects D-001 to D-066; tasks 112 at G3 → 146 | `change.md:92-163`, `sdd status` |
| Relay messages P-01 carried between the two sessions (before the mailbox) | ≈ 43 (20 in CND1, 23 in IMP) | pasted reports, "prepare the prompt …", "conductor done, check …" |
| Commands P-01 ran by hand for the conductor (`!` shell input) | 24 in CND1 (15 git, 8 python, 1 pwd) | `<bash-input>` records |
| Guard refusals seen by the conductor | ≈ 26 distinct (GUARD-BASH-001/002, GUARD-PATH-001) | `GUARD-` in CND1, CND2, LOOP |
| Auto-compactions | CND1 12 (205 k–584 k tokens before each), CND2 1 at 970 597 tokens, IMP 24 | `compact_boundary` records |
| Mailbox ticks | CND2 464 (396 answered "idle"), IMP 505 (419 "idle") | `Mailbox tick` prompts, `idle` replies |
| Status / ETA / "what is running" requests by P-01 | ≥ 13 across the sessions | see A-11 |
| Subagent hand-backs into the conductor | 314 (264 CND1, 50 CND2) | "Another Claude session sent a message" |

## Summary

| high | medium | low | total |
|---|---|---|---|
| 6 | 11 | 6 | 23 |

## Findings

### A-01 — After G3 the workflow has no loop back from the implementer; P-01 became the message bus for eight days
- **Severity:** high
- **Evidence:**
  - `CND1:31600` (P-01, 2026-12-07): "let's think about a way for you to discuss with the implementer automatically without having me in the middle."
  - `IMP:93137` (implementer's own measurement): "Before the mailbox: blockers waited about 3 to 8 hours each. D-042 and D-043/D-044 took about 7 to 8 hours each on 5 December"; "that's 62 relays avoided".
  - Relay requests: `CND1:19793`, `CND1:20485`, `CND1:21810` "prepare the prompt for the implementer"; `IMP:53552` "give me the whole thing to pass to conductor cleanly"; `IMP:30552` "conductor done, check and continue 20-plan/handoff.md".
- **Frequency / cost:** ≈ 43 relay messages from 2026-11-29 to 2026-12-07; each blocking defect waited 3–8 h for P-01 to be present; P-01 designed the replacement (mailbox, PROTOCOL.md, `/loop` prompts) himself.
- **Root cause:** the plugin stops at hand-off. `plugin/skills/gate-protocol/SKILL.md:38` "G3: the plan is handed off to implementers through `20-plan/handoff.md`"; `plugin/skills/interview-protocol/SKILL.md:98-99` "No rule applies after G3"; `plugin/templates/full/20-plan/handoff.md:13` "report a spec defect instead" with no channel or reader. The implementer runs a project-local skill that calls itself "Stop-gap until the dedicated sdd-coding framework exists" (`.claude/skills/sdd-implement/SKILL.md:3`).
- **Suggested direction:** make implementation a first-class phase with a built-in conductor↔implementer channel, defect intake and escalation rules.

### A-02 — Every defect, however small, pays the full revision ceremony (interview, critic, G2 and G3 gates, new implementer prompt)
- **Severity:** high
- **Evidence:**
  - `CND1:22754` (conductor): "Each hit cost a full plan revision: interview, critic, gate and a new implementer prompt."
  - `change.md:121-141`: 2026-12-05 and 2026-12-06 alone hold 21 Gate-log rows (Revise/Approved pairs) for D-042 to D-049 and a wording sweep.
  - `change.md:135-137`: D-049 (one scenario's prompt order) needed a spec revision, G2 and G3 although "plan text unchanged" (`IMP:56213`).
- **Frequency / cost:** 30 revisions and 40 approvals in 10 days after the first G3; 66 defects; 34 tasks added (112 → 146). Each cycle cost hours before the mailbox (A-01) and two gate dialogs.
- **Root cause:** `plugin/commands/revise.md:11-21` reopens a whole phase, stales every later phase and ends in `sdd gate show` + a full gate; `plugin/skills/gate-protocol/SKILL.md:43-46` gives every gate the same four-choice ceremony. No lighter path exists for errata, scenario wording or re-placement.
- **Suggested direction:** add a tiered change path (errata / minor revision with batched sign-off / full revision) sized by impact.

### A-03 — The same plan defect class came back five times because every review stayed local to the reported item
- **Severity:** high
- **Evidence:**
  - `CND1:22557` (P-01): "a bit worried that your discussions keep growing in size. let's see why"
  - `CND1:22754` (conductor): "Five times now (D-004, D-016, D-042, D-043, D-046) … Each fix only looked at the task that was reported, and the critic then re-reviewed only what had changed."
  - `CND1:22800` (P-01): "anything we can do to fix the tasks thinggy"; `CND1:24366` P-01 picked "Sweep all 22 tasks", broader than the conductor's recommended check of three tasks.
- **Frequency / cost:** 5 placement defects (D-004, D-016, D-042, D-043, D-046), each a full revision (A-02), plus D-049 and a 22-task wording sweep; the systemic sweep happened only after P-01 complained.
- **Root cause:** `plugin/skills/critique-rubrics/SKILL.md:138-142` (re-review covers changed IDs and linked IDs, "nothing else"); rubric `P4` (line 134) checks only that a scenario maps to a test, not that its prerequisites are built by an earlier task; `plugin/skills/planning/SKILL.md:43` checks only that `depends_on` is acyclic. Analysis in `.sdd/_notes/architect-plugin-placement-check.md:13-16`.
- **Suggested direction:** after any defect, require a class-wide sweep and add a lint rule for scenario prerequisites (`needs` per test row).

### A-04 — A plan revision built a deadlock through "CI is green", which neither the planner nor the critic modelled
- **Severity:** high
- **Evidence:**
  - `CND1:29941` (P-01, mid-turn): "also analyze afterwards why our \"optimization\" pass, led to much more scheduling problems related to tasks dependencies"
  - `CND1:30112` (conductor): "The task graph itself has no cycle, and the plan critic checked exactly that and passed it. The loop runs through something the graph doesn't show: CI being green."
  - Same message: "So the branch went red the moment the spec landed, and nobody (planner, spec critic or plan critic) asked which tests read the changed files."
- **Frequency / cost:** D-055 (plan-order deadlock) stopped M-07 and needed two more plan revisions (`change.md:148-149`); the critic found the deadlock could return (CR-97, CR-98, `CND1:30316`).
- **Root cause:** `plugin/skills/planning/SKILL.md:43` (only acyclicity); no rule separating code dependencies from evidence dependencies; spec revisions mid-implementation have no "which tests/CI jobs read this file" impact step (`plugin/commands/revise.md:15-16`). The lesson exists only in the conductor's local memory (`.claude/agent-memory/architect-sdd-conductor/spec-revision-ci-coupling.md:14-26`).
- **Suggested direction:** model shared states (CI green, counted runs) in the plan and make "green-CI reachability" and spec-to-test impact part of every mid-implementation revision.

### A-05 — The conductor invented clock times and message dates; the guard blocks `date`
- **Severity:** high
- **Evidence:**
  - `CND2:379`: "GUARD-BASH-001: Bash on \"date \\\"+%H:%M\\\"\" denied — date … is not on the allowlist."
  - `CND2:10291` (P-01): "hours are strange and not aligned with the timestamps from the scheduled tasks." `CND2:12452` (P-01): "you're drifting again when announcing times"
  - `CND2:10317` (conductor): "The \"next check\" times and the dates in my mailbox messages were my own estimates … the error has grown to about 4 hours."
- **Frequency / cost:** two corrections by P-01; every "next check" line and mailbox `date:` field over ~1.5 days was unreliable; the implementer had to stop trusting them (`memory/local-time-in-replies.md:15`: "Conductor message `date:` fields have not matched the real clock (e.g. cnd-0049 dated 20:20Z, committed 15:01Z)").
- **Root cause:** guard allowlist `plugin/scripts/sdd.mjs:11943` has no clock command; no rule in `plugin/agents/sdd-conductor.md` forbids stating values the conductor cannot observe.
- **Suggested direction:** give the conductor a trusted clock (an `sdd now` subcommand) and a rule: never state a time or date not read from a tool.

### A-06 — P-01 acted as the conductor's hands: commits, pushes, deletions and scripts, and gate commits swept draft files
- **Severity:** high
- **Evidence:**
  - `CND1:8648` (conductor): "the plugin's Bash hook only allows `sdd`, read-only `git` and version checks. It refused even `cat`".
  - `CND1:29699` (P-01 typed): `git rm .sdd/…/_critic-spec-session-section.md .sdd/…/_critic-plan-session-section.md`; `CND1:29706` (conductor): "The draft files are removed in **558f3cb**"; earlier `CND1:27093` `rm .sdd/…/20-plan/_critic-d051-section.md`.
  - `CND1:24316` (P-01): "give back the git message"; `CND1:31701`: "how to allow the gh commands ?"
- **Frequency / cost:** 24 shell commands typed by P-01 in CND1 (15 git, 8 python for a cost report, 1 pwd); 5 defect-closure commits and 3 pushes among them; two cleanups of critic drafts committed by gate commits.
- **Root cause:** `plugin/agents/sdd-conductor.md:63` (Bash only for `sdd`, read-only git); only `sdd gate approve --commit` commits (`plugin/scripts/sdd.mjs:13314-13320`), and it stages the whole change folder, so drafts that critics wrote there (the scratchpad is denied by GUARD-PATH-001, `.claude/agent-memory/architect-sdd-conductor/spec-revision-ci-coupling.md:22-24`) went into gate commits. `sdd defect close` does not commit at all.
- **Suggested direction:** let the CLI commit every state change it makes (defect close, notes) with an explicit path list, and give critics a non-committed draft area.

### A-07 — Gates were rubber stamps: 45 of 45 answers were "Approve" while 66 defects surfaced afterwards
- **Severity:** medium
- **Evidence:**
  - `change.md:94-95`: G1 and G2 both approved on 2026-11-28 ("Approve"); the G2 summary listed "Files (72)" (`CND1:4398`).
  - Every gate answer in CND1/CND2 is exactly `"Approve"` (e.g. `CND1:22499`, `CND2:16268`); no row of `change.md:92-163` records a waiver, a Revise or a Stop chosen at a gate.
- **Frequency / cost:** 45 gate dialogs over 12 days; the decisions that mattered were made in interview rounds and defect rulings, not at gates.
- **Root cause:** `plugin/skills/gate-protocol/SKILL.md:31-46`: the presentation is the `sdd gate show` counts plus "what to look at"; nothing helps P-01 review the content, and every revision re-runs the same dialog for both phases.
- **Suggested direction:** make gates risk-based (show the few decisions and diffs that matter, sample content) and batch re-approvals of unchanged downstream phases.

### A-08 — High interview volume with low information gain; P-01 had to grant standing approval to stop trivial escalations
- **Severity:** medium
- **Evidence:**
  - `CND2:4704` (P-01): "you get permanent approval for things related to fixing issues like this one. escalate to me only for deviation to the plan/spec etc or when you don't really have a good recommendation"
  - `CND1:15309`: a full round only to pick the Gate-log reason text ("The revise command needs a reason, recorded word for word in the Gate log … Which reason should be recorded?"); same at `CND1:8830`.
  - Spec questions log reached Round 57 and plan Round 38 (headings in `10-spec/questions-log.md`, `20-plan/questions-log.md`).
- **Frequency / cost:** ≈ 107 rounds and 222 questions plus 45 gates; 91 % answered with the recommendation (94 % outside ideation). After the standing approval the conductor settled 9 decisions alone (`IMP:93137`).
- **Root cause:** `plugin/agents/sdd-conductor.md:16-17` ("never decide on P-01's behalf") with no delegation tier; the fatigue guard counts rounds per phase and stays silent in revisions (`plugin/skills/interview-protocol/SKILL.md:121-126`); `plugin/commands/revise.md:8` asks P-01 for the reason.
- **Suggested direction:** add an explicit decision-rights tier (conductor decides plan-backed, low-impact items and reports them) and derive revise reasons from the defect.

### A-09 — Ideation recommended an architecture P-01 did not want; the premise was not validated before options analysis
- **Severity:** medium
- **Evidence:**
  - `CND1:701`: P-01 first accepted "Transport trait, CLI first (Recommended)"; at `CND1:873` he rejected the next question round and wrote (`CND1:888`): "1. Why would we need Claude Code CLI ? we would need a Rust equivalent too."
  - Ideation questions log: 8 of 24 answers are not the recommended option (`00-ideation/questions-log.md:64,109,121,132,146,196,207,222`).
- **Frequency / cost:** a new options analysis (OA-003), research note R-003, constitution v2 and v3 with two more G0 approvals (`CND1:1231`, `CND1:1687`), each committed by P-01 by hand (`CND1:1372`, `CND1:1888`).
- **Root cause:** `plugin/skills/phase-ideation/SKILL.md:69-79` restates the idea but has no step that tests the core premise (what product P-01 wants) before specialists frame options around the reference SDK.
- **Suggested direction:** add a premise check ("what would make this a different product?") with explicit alternatives before the first options analysis.

### A-10 — Prior-art research stayed shallow; P-01 had to ask for a competitive analysis, which then forced re-approval of all three phases
- **Severity:** medium
- **Evidence:**
  - `CND1:14833` (P-01, 2026-12-03): "did we run some market competition analysis during the ideation or specification parts ?"
  - `CND1:14920` (conductor): "What does not exist is a real market analysis … The ports' source code was never read; the evidence is README and registry summaries".
  - `CND1:15039` (P-01): "/architect:gate 001 re-approves the three phases, and implementation is unaffected"; `change.md:111-113` G1, G2 and G3 re-approved on 2026-12-04.
- **Frequency / cost:** one extra research run and three gate dialogs for an informational note.
- **Root cause:** `plugin/skills/research-protocol/SKILL.md:20` routes prior art to web search, never to the code; `plugin/commands/research.md:18-19`: a new note "makes it `stale` (and later phases with it)" even when nothing downstream changes.
- **Suggested direction:** require competitor/prior-art depth proportional to the change, and let informational notes attach without staling approved phases.

### A-11 — No progress, ETA or oversight view; P-01 asked for status at least 13 times
- **Severity:** medium
- **Evidence:**
  - `CND1:9447`: "remaining amount of work and ETA before you present me G2 ?"; `CND1:26143`: "give a progress status on the overall CHGs and Ms"; `CND2:10291`, `CND2:11844`, `CND2:17155`: "status report(s)".
  - `IMP:39989`: "can you give me a tree view of CHG/M/T/D etc + a progress status in percentage per CHG & M"; `CND1:26006`: "I received a huge message from implementer. Not sure it followed my directive to stop and wait."
  - `CND2:12645`: "I can see a lot of python code on the implementer side … we are building a Rust sdk right ? just to confirm"
- **Frequency / cost:** ≥ 13 status/visibility requests; a forensic STOP prompt (`IMP:58567`); the ETA rule had to be added to memory (`memory/eta-in-updates.md:13`).
- **Root cause:** `plugin/commands/status.md:8-9` shows phases and task counts only; the conductor's operating loop (`plugin/agents/sdd-conductor.md:21-45`) has no reporting cadence, ETA or milestone view.
- **Suggested direction:** give `sdd status` a milestone/defect/ETA view and make the conductor report it at a fixed cadence and at every milestone.

### A-12 — The conductor's tool set and guard were narrower than its job; P-01 had to patch the plugin and restart a session
- **Severity:** medium
- **Evidence:**
  - `LOOP:271` (conductor): "The blocker is the conductor agent's allowed-tools list. A fixed-interval `/loop` … needs the CronCreate tool"; `LOOP:297` (P-01): "I changed the file, you should be able to schedule the loop"; `LOOP:321`: "CronCreate still isn't among my tools after the reload."
  - `CND1:20342`: "GUARD-BASH-001: Bash on \"git tag --list …\" denied — git … is not on the allowlist" although the agent rule allows "read-only `git`" (`plugin/agents/sdd-conductor.md:63`).
  - `CND2:12184`: "I can't query GitHub from this session (the guard allows only `sdd` and read-only git)".
- **Frequency / cost:** one abandoned session (LOOP) and a restart; ≈ 26 guard refusals with retries; questions about PRs answered "give it a quick look first" (`CND2:17235`).
- **Root cause:** `plugin/agents/sdd-conductor.md:7` (tools at release lacked CronCreate; P-01 added it); allowlist `plugin/scripts/sdd.mjs:11943` covers only `git log|show|diff|blame|ls-files|rev-parse|status|grep`.
- **Suggested direction:** align the guard with the stated rule (all read-only git, `gh` read verbs, clock) and ship the coordination tools the role needs.

### A-13 — Shared working tree and shared CLI-written files between the two sessions, with no ownership model
- **Severity:** medium
- **Evidence:**
  - `CND1:24338` (conductor): "The implementer can't pull these commits until you push them"; `CND1:26087` (P-01): "the implementer and you are working on the same directory and branch. It is not mandatory to push/pull."
  - `IMP:60561` (P-01): "While a spec or plan revision is open, commit only your own hunks of .sdd/ files."
  - `IMP:66816`: "The conductor's uncommitted `.sdd/` edits are in the main working tree, so I'll build the PR in a separate worktree".
- **Frequency / cost:** P-01 ran 3 pushes on wrong advice; hunk-level staging via hand-built patches (`memory/sdd-own-hunks-only.md:15`); "one time I almost committed the conductor's draft" (`IMP:93137`).
- **Root cause:** `sdd task set` rewrites `change.md`, `SDD.md` and `registry.json`, the same files the conductor edits during a revision; `commitApproval` stages them whole (`plugin/scripts/sdd.mjs:13315-13318`).
- **Suggested direction:** split implementer-owned state (task reports) from conductor-owned state, or lock files per role, and state the topology in the hand-off.

### A-14 — The mailbox polled at full context and did not notice a silent implementer
- **Severity:** medium
- **Evidence:**
  - `CND2:7911`: an idle tick ("idle · next check 14:20") read 516 631 cached tokens; each idle tick is two requests (tool call + reply).
  - `CND2:10370-10471`: six ticks "idle · … still no implementer message since 17:25" until P-01 asked (`CND2:10319`): "but it seems nothing is running on your side, no ?"
  - `CND1:31617` (P-01's own design constraint): "Every 5 min but use ultra light prompt and check before triggering actions (to keep token usage low)".
- **Frequency / cost:** 396 idle ticks in CND2 and 419 in IMP; estimate ≈ $50–100 at list rates per session over two days (context 52 k → 970 k tokens, 2 requests per tick).
- **Root cause:** the plugin offers no event-driven channel or heartbeat, so the loop was improvised on `/loop` inside a long-lived main session (see A-01, A-15).
- **Suggested direction:** wake the conductor on events (file watcher or hook) in a small dedicated context, with a heartbeat and stall alert.

### A-15 — The conductor lives in one ever-growing session; compaction loses references P-01 relies on
- **Severity:** medium
- **Evidence:**
  - CND1 compacted 12 times, e.g. `CND1:5716` ("preTokens":584040), `CND1:22534` (466 855); CND2 compacted once at `CND2:16126` ("preTokens":970597).
  - `CND1:30045` (conductor, after P-01's "optimization pass" question): "no commit, gate note or questions-log entry uses that word, so I'm checking the likeliest candidate"; it then asked P-01 which pass he meant (`CND1:30071`).
- **Frequency / cost:** 13 conductor compactions in 12 days; every turn (including idle ticks, A-14) carries the full context.
- **Root cause:** `plugin/agents/sdd-conductor.md:3` ("Start it as the main session") and its operating loop orient only "before your first reply" (line 23); no session rotation or state hand-over exists.
- **Suggested direction:** keep conductor state in `.sdd/` and run short, re-orienting sessions instead of one long transcript.

### A-16 — The recommended constitution assumed a team; per-PR review made P-01 the merge bottleneck
- **Severity:** medium
- **Evidence:**
  - `CND1:151`: "What quality bar should specs and code meet?" = "Strict Rust bar (Recommended)"; result `.sdd/_constitution/constitution.md:39`: "Every pull request is reviewed by at least one reviewer before merge."
  - `IMP:918` (P-01): "merged, continue with T-003. But estimate how often I will need to do that. I need you to work autonomously as much as possible"
- **Frequency / cost:** about 110 planned per-task merge stops before P-01 changed the cycle (`memory/chg001-merge-cycle.md:17`), then standing approval (`IMP:31996`).
- **Root cause:** the G0 interview (`plugin/commands/init.md:26`: "principles and quality bar; NFR defaults and forbidden technologies") and the constitution template (`plugin/templates/constitution/constitution.md:19`) never ask team size or autonomy; `plugin/templates/full/20-plan/handoff.md:15` ("Commit once per task") has no merge policy.
- **Suggested direction:** ask team size and autonomy level at G0 and derive review/merge rules from it.

### A-17 — Plan evidence rules were brittle; P-01 had to rule on external failures and on what "10 runs" meant
- **Severity:** medium
- **Evidence:**
  - `CND2:12270` (P-01): "run 10 failed because of change of version of a crate after midnight"; `CND2:12316` (P-01): "2 - plan should take into account failure for external reason with possibility to fix and recover from failure without starting from scratch again"
  - `CND2:11373` (P-01): "I got the impression he's trying to do the full 10 runs. not sure it's quite what we said"
  - `CND1:30529` (P-01 on Windows CI): "cost a lot of time and effort. maybe targetted tests exclusion on windows CI tests"
- **Frequency / cost:** D-052/D-057 closure needed 100 jobs plus 10 counted runs (~5 h, `CND2:11400`) and a reset on a yanked crate; three P-01 rulings.
- **Root cause:** `plugin/skills/planning/SKILL.md:38` (Done when = checkboxes) gives no guidance on counted-run evidence, external causes or recovery.
- **Suggested direction:** provide evidence patterns (counted runs, flaky/external failure handling, recovery without reset) in the planning skill.

### A-18 — The conductor sent the implementer an instruction beyond the approved spec, with P-01's authority
- **Severity:** low (caught by the critic; the risk is higher than the cost)
- **Evidence:**
  - `CND2:16001`: "CR-134 came from my own instruction `cnd-0069`, which went beyond the approved spec."
  - `memory/conductor-mailbox.md:13`: "Conductor messages that follow the approved plan carry P-01's authority."
- **Frequency / cost:** one known case; found only by a later critic pass.
- **Root cause:** no rule makes conductor instructions cite the approved IDs they enforce; the authority tier lives in an ad-hoc PROTOCOL.md.
- **Suggested direction:** require every conductor instruction to cite the approved ID or P-01 ruling it applies, and lint it.

### A-19 — P-01's G2 "Approve" was refused by the CLI after the gate was presented
- **Severity:** low
- **Evidence:** `CND2:2954`: "The CLI refused your G2 \"Approve\" (ERR-CLI-010). Approval is blocked by the 13 lint errors: no task implements C001-REQ-0242, 0243, 0532 and 0775 (TR-06), and no test case covers the 9 new scenarios (TR-08)."
- **Frequency / cost:** one extra round and a re-presented gate.
- **Root cause:** `plugin/skills/gate-protocol/SKILL.md:20-21` prepares with `sdd lint --phase <phase>`, while approval also enforces trace rules that depend on the next phase (`plugin/scripts/sdd.mjs:13534-13535`); during a revision G2 cannot pass before the plan is relinked.
- **Suggested direction:** run the exact approval checks before presenting a gate, and order spec+plan revisions so the gate is approvable when shown.

### A-20 — The constitution gate is not supported by the CLI; G0 was recorded by hand and committed by P-01 three times
- **Severity:** low
- **Evidence:** `CND1:257` (conductor) proposed "`/architect:gate constitution`"; `CND1:343`: "ERR-CLI-003: Usage error: `<NNN> must have three digits: constitution`"; `CND1:382`: "No CLI command covers the constitution, so I'm recording G0 by hand".
- **Frequency / cost:** 3 G0 approvals, each followed by a manual `git add .sdd && git commit` by P-01 (`CND1:405`, `CND1:1372`, `CND1:1888`).
- **Root cause:** `plugin/skills/gate-protocol/SKILL.md:92-97` (G0 handled by hand edits); no `sdd gate` support for the constitution.
- **Suggested direction:** add `sdd gate approve constitution` with the same recording and commit behaviour as G1–G3.

### A-21 — Cost is never recorded although P-01 asked about it repeatedly
- **Severity:** low
- **Evidence:** every Gate-log row ends with "unavailable" (`change.md:94-163`, written by `plugin/scripts/sdd.mjs:13563` `o.usage ?? "unavailable"`); P-01 asked for cost at `CND1:8583` ("do the same for each of the last 2 weeks"), `IMP:2781`, `IMP:2858`, `IMP:90354`, `CND2:13199` ("make sure to use the api key to run these, not my subscription").
- **Frequency / cost:** 70 of 70 rows without usage; P-01 ran the cost script himself 8 times (`CND1:8651-8752`).
- **Root cause:** the gate protocol never passes `--usage`; no budget or cost field exists for changes or paid runs.
- **Suggested direction:** record token/API usage per phase and per revision, and track paid-run budgets in the change.

### A-22 — Conductor lessons are stored where they may never load
- **Severity:** low
- **Evidence:** `CND1:26102`: "GUARD-PATH-001: Write on …/memory/shared-workdir.md denied — the path is outside .sdd/"; the conductor then wrote to `.claude/agent-memory/architect-sdd-conductor/` (untracked, `?? .claude/` in `git status`), whose `MEMORY.md:1` indexes only one of its three notes; `CND1:30112`: "I saved these as a memory note for future sessions."
- **Frequency / cost:** two of three lessons (CI coupling, mailbox) are not in the index.
- **Root cause:** `plugin/scripts/sdd.mjs:12245` (GUARD-PATH-001) and no plugin-level place for workflow lessons.
- **Suggested direction:** give the conductor a sanctioned, indexed lessons file inside `.sdd/` that orientation reads.

### A-23 — The first probe could not check the project's main unknown, the Rust toolchain
- **Severity:** low
- **Evidence:** `CND1:144`: "cargo and rustc: not probed (command not allowed). The Bash guard (GUARD-BASH-001) denied both … A Rust toolchain is the main unknown for this project."
- **Frequency / cost:** one gap at init; the toolchain was settled later by the implementer (`IMP:213`).
- **Root cause:** version-probe allowlist in `plugin/scripts/sdd.mjs:11943` (node, git, claude, serena, ast-grep, uv only).
- **Suggested direction:** derive the probe list from the project's stack (cargo, rustc, go, python …).

## Memory → incident map

| Memory (`memory/`) | Incident that created it | Finding |
|---|---|---|
| `chg001-merge-cycle.md` | `IMP:918` "estimate how often I will need to do that"; `IMP:31996` standing approval to merge and tag | A-16 |
| `bash-heredoc-backslashes.md` | shell edits broke files (T-005, T-073, T-124); `IMP:38944` "only use the Edit tool"; conductor side: `CND1:205` heredoc append to a questions log refused (GUARD-BASH-002) | A-01 (no implementer guidance in the plugin) |
| `api-cost-equivalent.md` | `IMP:2781`, `IMP:2858` cost questions; `CND1:8583` weekly costs run by hand | A-21 |
| `usage-limits.md` | `IMP:4930` 95 % thresholds; "next 5h" overrun by ~2 h because the clock was not checked (`usage-limits.md:14`) | A-05, A-21 |
| `api-credits.md` | `IMP:11097` "$100 in API credits"; `CND2:13277` "got 105$ available on the API key" | A-21 |
| `disk-incremental-cache.md` | `IMP:26606` "yeah disk is full. you need to clean like last time"; `IMP:32269` | environment, not plugin (no constitution field for machine constraints) |
| `low-parallelism-tests.md` | `IMP:38631` "keep parallelism low and write this into your memory"; killed runs escalated at `CND2:11044`, `CND2:16354` | A-08 (P-01 woken for restarts) |
| `eta-in-updates.md` | `IMP:36411`, `IMP:39389`; `CND1:9447` | A-11 |
| `sdd-own-hunks-only.md` | `IMP:60561` | A-13 |
| `conductor-mailbox.md` | `CND1:31600` "without having me in the middle" | A-01, A-14, A-18 |
| `local-time-in-replies.md` | `CND2:10291`, `CND2:12452` | A-05 |
| conductor `shared-workdir.md` | `CND1:26087` push/pull correction | A-13 |
| conductor `spec-revision-ci-coupling.md` | D-055, `CND1:29941` | A-04, A-06 |
| conductor `implementer-mailbox.md` | `CND1:31617` mailbox design round | A-14 |

## Patterns

1. **The cost sits after G3, where the plugin ends.** Ideation, spec and plan took about 1.5 days
   (G1 and G2 on 2026-11-28, G3 on 2026-11-29); the next ten days held 30 revisions, 66 defects,
   ≈ 43 manual relays and an improvised mailbox (A-01, A-02, A-14, A-17).
2. **One ceremony for every size of change.** A one-line scenario fix pays the same interview,
   critic and double gate as a new capability, so gates and rounds turned into confirmations:
   45/45 "Approve", 91 % recommended answers (A-02, A-07, A-08, A-10, A-20).
3. **Local fixes, systemic defects.** Critic and conductor fix the reported instance; class-wide
   sweeps happen only when P-01 pushes (placement ×5, CI coupling, scenario wording) (A-03, A-04, A-09).
4. **The sandbox fits a document writer, not the coordinator the conductor became.** Without a
   clock, git write, `gh` or (at first) cron, the conductor either asked P-01 to act or made values
   up (A-05, A-06, A-12, A-23).
5. **State lives in a long chat and in shared files with no owner.** Compactions, 970 k-token
   contexts, idle polling at full context, hunk-level staging and wrong push advice all come from
   keeping coordination state in transcripts and shared working files (A-13, A-14, A-15, A-22).
6. **P-01 had to invent the operating rules.** Standing approvals, ETA format, local time, merge
   cadence, token-light ticks and the mailbox itself were P-01's corrections, captured in memory
   rather than in the plugin (A-08, A-11, A-16, memory map).

## What worked

- Answers were logged verbatim, free text included, with extracted instructions; 222 questions are
  traceable to a round and a date.
- Integrity held: the CLI refused an approval with lint errors (A-19 cost a round but prevented a
  bad record), and no gate was ever approved without P-01's answer.
- The critic caught real problems late in the change: the recurring deadlock (CR-97, CR-98) and the
  conductor's own overreach (CR-134).
- The conductor's self-analyses were candid and concrete when P-01 asked (`CND1:22754`,
  `CND1:30112`, `CND2:10317`).
- Options analyses gave P-01 clear, scored choices; when P-01 disagreed, free-text answers were
  taken up correctly (oxigent name, native runtime, counted-run recovery).
- Once the mailbox existed, decision latency fell from hours to about 15 minutes and P-01 stopped
  relaying (`IMP:93137`).
- Traceability checks held through the revisions (1012 of 1012 scenarios mapped to a test case on
  2026-12-05, `CND1:20146`), and the change reached 145 of 146 tasks done with no open defect
  (`sdd status`, 2026-12-09).
