# Raw C — artifacts, gates, CLI and specialists' output (CHG-001, through 2026-12-09)

Adversarial post-mortem of the Architect SDD workflow (plugin 0.1.1), using CHG-001 as evidence. Scope C:
the change artifacts, the gates, the `sdd` CLI, the hooks and what the specialists produced. The Rust code is
not judged. Findings that overlap raw-B or raw-D cite them and add the artifact or CLI root cause.

## Scope and method

- Read: `change.md` (Gate log, 66 defects), all three critic reports, all four questions logs, `ids.json`,
  `trace.json`, `85-open-items.md` (both), `SDD.md`, `registry.json`, `_constitution/`, task files T-018, T-072,
  T-091 and T-139, the hand-off, `10-strategy.md` §6, the plugin agents, the skills critique-rubrics,
  gate-protocol, interview-protocol, phase-spec, planning, sdd-conventions and ears-requirements, the hooks, and
  `scripts/sdd.mjs` (critic parser, gate summary, hashing, ID ledger, lint rules TR-06..TR-08, Bash guard).
- Ran (read-only): `sdd gate show 001 10-spec`, `sdd gate show 001 20-plan`, `git log`, `git show` and
  `git diff --stat`.
- Abbreviations: `CHG/` = `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/`;
  `plugin/` = `C:/Sandbox/architect-releases/0.1.1-marketplace/plugins/architect/`.
- Token figures are estimates at about 15 tokens per markdown line (an assumption, not measured).
  Per-revision dispatch cost uses the one measured data point in raw-D D-03 (D-066: about 8 specialist runs,
  more than 1 M subagent tokens).
- This reviewer has no Edit tool either: one correction pass on this file meant rewriting all of it with
  Write (see C-13).

### Key numbers

| Item | Value |
|---|---|
| `.sdd/` tracked files / lines | 458 files, 184,528 lines (`git diff --shortstat <empty-tree> HEAD -- .sdd`) |
| of which `trace.json` | 105,607 lines (57 %) |
| 10-spec / 20-plan / 00-ideation | 77 files, 41,593 lines / 186 files, 26,004 lines / 21 files, 4,008 lines |
| Spec IDs | REQ 497, AC 497, TS 1103, US 81, NFR 16, IF 16, COMP 16, DOD 38 (`sdd gate show 001 10-spec`) |
| Plan IDs | T 146 (112 at the first G3), TC 124, RISK 35, ADR 15, OA 13 (`sdd gate show 001 20-plan`) |
| Gate log rows | 70 in 12 days: G1 2 approvals; G2 17 approvals and 15 revisions; G3 21 approvals and 15 revisions (`CHG/change.md:94-163`) |
| Defects | 66 (D-001..D-066), all closed |
| Questions | 222 in 109 rounds; 201 answers (91 %) chose the "(Recommended)" option |
| Critic findings | about 319 (ideation CR-1..19, spec CR-1..162, plan CR-1..138) in about 40 reviews |
| Commits | 687 in the repository; 396 touch `.sdd/` (58 %): 40 gate approvals, about 192 task-status commits, 121 mailbox commits |

## Summary

| high | medium | low |
|---|---|---|
| 8 | 21 | 3 |

## Findings

### C-01 — The spec is far larger than anyone reviewed, and the workflow sets no size limit
- **Severity:** high
- **Evidence:**
  - 497 REQ, 497 AC, 1103 TS in 77 files and 41,593 lines. Without the critic report, the questions log and
    the generated files, the spec is 31,823 lines (see Key numbers).
  - The first G2 commit (2164626, 2026-11-28 21:35) added about 22,000 spec lines. G1 had been approved at
    13:08 the same day (587a142). P-01's words: "Approve" (`CHG/change.md:95`).
  - The critic did not read all of it: "Acceptance sampled for the same capabilities … for CAP-04, the
    requirement statements only" (`CHG/10-spec/90-critic-report.md:6446-6448`).
  - The ideation saw it coming: "The slice is large: the spec will have many capabilities"
    (`CHG/00-ideation/decisions/DEC-005-foundation-slice.md:67`).
  - The spec kept growing after G2 (2164626 against HEAD):
    - `permission-rules.md` from 306 to 1,914 lines;
    - CAP-07 `acceptance.md` from 1,680 to 3,008 lines;
    - `architecture.md` from 399 to 1,176 lines.
- **Cost:**
  - About 0.5 M tokens to read the spec once.
  - P-01 approved about 22,000 lines in one sitting.
  - The 66 defects found during implementation are the review that did not happen at G2.
- **Root cause:**
  - The profiles offer lite (one capability) or full (no limit) (`plugin/skills/phase-spec/SKILL.md:12-17`).
  - phase-ideation has no rule to split a large scope into several changes.
  - The gate shows no size warning.
- **Direction:** cap a change (for example 3 capabilities or 60 REQ) and split larger scopes into sequential
  changes with their own gates.

### C-02 — The gate summary reports 8 open majors that the conductor says are resolved
- **Severity:** high
- **Evidence:**
  - `sdd gate show 001 10-spec` (2026-12-09): "Critic: 0 blocker · 8 major (CR-108, CR-24, CR-25, CR-26,
    CR-27, CR-28, CR-19, CR-21) · 41 minor".
  - Same day, the conductor's post-fix check: "Open findings: 0 blockers, 0 majors, 0 minors"
    (`CHG/10-spec/90-critic-report.md:49`). One of the two is wrong, and P-01 cannot tell which.
  - Why the counts differ:
    - CR-108's status is "fixed 2026-12-05 by the test designer …; not re-verified" (`:618`).
    - CR-24 to CR-28 keep "Status: open" in place (`:4663`, `:4697`, `:4729`, `:4762`), while later reviews
      record what happened to them in separate "Fix verification" tables.
    - CR-19 and CR-21 work the same way (`:6246`, `:6303`).
  - The first review's "8 major" (`:6456`) had been declared resolved: "All eight first-review majors are
    resolved" (`:6476`).
- **Cost:** shown at every G2 since 2026-11-29. It trains P-01 to ignore the critic line (raw-D D-11).
- **Root cause:**
  - Any status that does not start with `open`, `resolved` or `waived` counts as open, for example "fixed" or
    "partly resolved" (`plugin/scripts/sdd.mjs:13429`).
  - Only findings written as headings are read, so the status tables are ignored (`:13424-13425`).
  - Nothing forces the Status line of a finding to be updated.
- **Direction:** keep findings as structured records, changed only through
  `sdd critic resolve|waive|reject <CR> --evidence`. An unknown status is a lint error.

### C-03 — A blocker and 13 majors were invisible to the CLI and could not block approval
- **Severity:** high
- **Evidence:**
  - 14 findings put severity and refs on one line, for example "- **Severity:** blocker · **Refs:**
    C001-IF-004, …" (CR-146, `CHG/10-spec/90-critic-report.md:79`).
  - 13 majors use the same form: 10-spec at `:91`, `:247`, `:252`, `:257` and `:262`; 20-plan at `:230`,
    `:272`, `:351`, `:357`, `:419`, `:424`, `:429` and `:495`.
  - The parser reads the field value as "blocker · Refs: C001-IF-004, …", which matches no severity
    (`plugin/scripts/sdd.mjs:10047`, `:13430`). Such a finding counts nowhere.
  - So `ERR-CLI-012` (`:13538`) could not refuse G2 while CR-146 was open. CR-146 was a typed-ahead line that
    could approve a prompt under mintty.
  - Findings written as table rows are not parsed at all:
    - CR-151 to CR-162 (`10-spec/…:30-41`);
    - CR-129 to CR-138 (`20-plan/…:35-40`, `:73-76`).
- **Cost:** the only hard critic gate, on blockers, silently depends on markdown formatting.
- **Root cause:**
  - The CLI infers state from free-form markdown (`sdd.mjs:13417-13433`).
  - The sections the conductor writes (C-13) use their own formats.
- **Direction:** one machine-readable findings file per phase (YAML or JSON), checked by lint; render the
  markdown from it.

### C-04 — Every small fix runs the full cycle: revise, critic, G2, revise, critic, G3
- **Severity:** high
- **Evidence:**
  - 30 Revise rows in 12 days (`CHG/change.md:97-162`).
  - D-049 changed one scenario that assumed a prompt order. It took a G2 Revise, a G2 Approve and a G3 Approve
    (`:135-137`).
  - D-062 changed one Given to name a priced model. G2 and G3 each needed a Revise and an Approve (`:154-157`).
  - D-066 fixed one OS-version lookup. It produced:
    - 3 new REQ and 5 new TS;
    - 12 spec findings and 6 plan findings (`CHG/10-spec/90-critic-report.md:23-41`,
      `CHG/20-plan/90-critic-report.md:28-40`);
    - four gate rows (`CHG/change.md:160-163`).
  - The same observation from inside: raw-D D-03 and raw-B B-03.
- **Cost:**
  - Roughly 15-30 M subagent tokens over 30 revisions, extrapolated from D-03 (more than 1 M tokens for
    D-066).
  - 60 gate decisions for P-01.
- **Root cause:**
  - `plugin/commands/revise.md:11-21` and gate-protocol know only one path.
  - Any Revise makes every later approved phase stale (`record()`, `plugin/scripts/sdd.mjs:13575`).
- **Direction:** a patch lane: one combined spec and plan gate, with a scoped critic, for revisions under a size
  threshold.

### C-05 — Gates were re-approved with no content change (staleness cascades)
- **Severity:** medium
- **Evidence:**
  - On 2026-12-04 a 716-line competitive-analysis research note was added to 00-ideation, which made G1 stale.
  - G1, G2 and G3 were then re-approved within 3 minutes (`CHG/change.md:111-113`):
    - G1 at 01:43:49 (045b63a);
    - G2 at 01:44:55 (411265b);
    - G3 at 01:46:36 (7e8e770).
  - 411265b and 7e8e770 change only `approvals.json`, `change.md`, `SDD.md` and `registry.json`.
  - G3 was re-approved 5 times without a G3 Revise row (`CHG/change.md:99, 102, 113, 116, 137`).
- **Cost:** gate decisions that carry no information; each is also a commit.
- **Root cause:**
  - `phaseFiles` hashes every file of the phase folder, research notes included
    (`plugin/scripts/sdd.mjs:13330-13341`).
  - A predecessor that leaves `approved` makes all later phases stale (sdd-conventions "Status lifecycles").
- **Direction:** make a phase stale only when an ID that it references has changed; keep informational files
  out of the hash.

### C-06 — The approval hash covers the process logs but not the plan's dependency graph
- **Severity:** high
- **Evidence:**
  - Frontmatter is dropped before hashing (`plugin/scripts/sdd.mjs:10147-10151`).
  - IDs defined in frontmatter (T, ADR, OA, DEC, R) are hashed on the body only (`:10232`).
  - A task's `depends_on`, `implements`, `verified_by`, `estimate` and `milestone` live in frontmatter (for
    example `CHG/20-plan/50-tasks/T-072-system-prompt.md:9-15`).
  - So editing them leaves G3 at "Stale: no", and no T ID appears in the revision impact list
    (`:13437-13448`).
  - That is exactly the data behind the scenario-placement defects D-004, D-016, D-042, D-043 and D-046
    (C-16).
  - The process logs, by contrast, are hashed:
    - `90-critic-report.md`, `questions-log.md` and `handoff.md` appear in the G2 and G3 file lists of
      `sdd gate show`.
    - interview-protocol has to route answers elsewhere because "its approval hash covers it"
      (`plugin/skills/interview-protocol/SKILL.md:90-92`).
- **Cost:**
  - The G3 approval does not protect what implementers rely on most.
  - Logging a review or an answer can make an approved phase stale.
- **Root cause:** hashing was designed so that `sdd task set` status writes do not make the plan stale, at the
  price of all frontmatter.
- **Direction:** hash the trace edges (`implements`, `verified_by`, `depends_on`) explicitly; exclude only the
  report fields and the process logs.

### C-07 — Spec gates fail on plan rules, so the plan is edited before the spec is approved
- **Severity:** medium
- **Evidence:**
  - TR-06 and TR-08 are plan rules (`phase: "20-plan"`), but they report on the REQ or TS file in 10-spec
    (`plugin/scripts/sdd.mjs:9497`, `:9548`).
  - That keeps them in scope at `--phase 10-spec` (`:10911-10912`). G2 approval is refused with
    `ERR-CLI-010` until a task implements each new REQ.
  - The critic now treats this as normal: "Lint: only the expected TR-06 and TR-08 errors"
    (`CHG/10-spec/90-critic-report.md:18`).
  - The same issue from inside: raw-D D-04.
- **Cost:** plan edits during every spec revision, outside the plan's own gate and review.
- **Root cause:** each finding is reported at the source ID instead of the missing link.
- **Direction:** report downstream gaps as warnings at G2; enforce them at G3.

### C-08 — G2 passed with 26 assumptions and 3 open majors, and was reopened the next day
- **Severity:** medium
- **Evidence:**
  - Open items at the first G2: "Total: 26", all `ASSUMPTION`
    (`git show 2164626:…/10-spec/85-open-items.md`).
  - The critic called it "Conditionally ready … three majors remain … P-01 must … review the 26 assumption
    markers" (`CHG/10-spec/90-critic-report.md:6475-6488`).
  - The next day a G2 Revise was recorded to "decide O-1 to O-3, the WSL alias and the 26 assumptions"
    (`CHG/change.md:97`).
  - The fatigue guard had resolved 14 questions as assumptions (`CHG/10-spec/questions-log.md:180-187`,
    `:267-271`). The critic judged three of them "decisions P-01 should make"
    (`90-critic-report.md:6461-6465`).
- **Cost:** a full extra G2 and G3 cycle on day 2.
- **Root cause:**
  - Only `[NEEDS CLARIFICATION]` markers block approval (`plugin/scripts/sdd.mjs:13536`).
  - Assumptions and majors pass a bare "Approve", with no waiver record.
  - phase-spec requires only the blockers to be resolved (`plugin/skills/phase-spec/SKILL.md:83-87`).
- **Direction:** at the gate, each open assumption or major needs an explicit accept or waive.

### C-09 — The constitution was approved three times in 90 minutes, once during an ideation review
- **Severity:** low
- **Evidence:**
  - G0 approvals on 2026-11-28 at 11:43 (c00e9e3), 12:33 (91c7d67) and 13:10 (79a85f9).
  - The ideation critic: "The constitution changed during this review … No commit records the approval yet"
    (`CHG/00-ideation/critic-report.md:23`).
- **Cost:** a review against a moving baseline; two extra gates on day 1.
- **Root cause:** nothing locks G0 while phase work is in flight.
- **Direction:** freeze G0 while a phase review runs, or re-run the review when it changes.

### C-10 — The gate summary is noisy, partly hard-coded, and its promise is false
- **Severity:** medium
- **Evidence:**
  - P-01 receives the `sdd gate show` output verbatim inside the gate question
    (`plugin/skills/gate-protocol/SKILL.md:32`, `:101-103`). The G3 summary starts with "Files (184):
    00-index.md, …", which names every task file.
  - "Proposed waivers: (none)" is a constant string (`plugin/scripts/sdd.mjs:13511`): it can never show a
    proposed waiver.
  - The coverage line prints "TR-05 497/497 · TR-05 16/16", the same label twice.
  - The summary says "Approving means … the specification is frozen as the input of planning"
    (`gate-protocol/SKILL.md:36-37`). 15 G2 revisions followed.
- **Cost:** the decision dialog is mostly file names. The useful delta appears only in revisions.
- **Root cause:** `gateSummary` (`sdd.mjs:13477-13515`) is a dump, not a decision brief.
- **Direction:** summarise what changed, what is open (with its age) and what approval commits to; show the file
  list only behind a flag.

### C-11 — The Gate log records neither P-01's words nor any cost
- **Severity:** medium
- **Evidence:**
  - Column "Words of approver" (`CHG/change.md:92`):
    - all 40 approvals read "Approve";
    - the 30 Revise rows hold reasons the conductor wrote, for example "P-01 2026-12-06 after a manual try of
      the oxigent CLI: …" (`:144`, in the third person), or long ID lists (`:152`, `:162`).
  - Column "Usage": "unavailable" in all 70 rows (`:94-163`).
  - P-01 built a separate script to estimate spend (user memory "API cost equivalent").
  - Overlaps raw-B B-19, raw-D D-14 and D-15.
- **Cost:** the audit trail cannot answer "who decided what" or "what did this gate cost".
- **Root cause:**
  - `sdd change revise --reason` and `gate record --note` write into the same column
    (`plugin/scripts/sdd.mjs:13580`).
  - `--usage` defaults to "unavailable" (`:13563`), and nothing collects usage.
- **Direction:**
  - Separate columns for P-01's words and the conductor's reason.
  - A SubagentStop hook that sums tokens per phase into the gate row.

### C-12 — Waivers and rejected findings live outside the mechanism
- **Severity:** medium
- **Evidence:**
  - `waivers: []` (`CHG/change.md:82`). Yet D-052's resolution says run 10 was "waived by P-01
    (Q-countedyank-01, 20-plan Round 35)" (`:67`). Overlaps raw-B B-18.
  - A finding P-01 chose to keep as it was is recorded as "resolved — kept as is"
    (`CHG/10-spec/90-critic-report.md:374`).
  - The parser knows only the statuses open, resolved and waived (`plugin/scripts/sdd.mjs:13429`). So a
    rejected or invalid finding cannot be recorded, and the critic's precision cannot be measured.
- **Cost:** no reliable answer to "what did we accept knowingly?".
- **Root cause:** the only way to record a waiver is `sdd gate approve --waive` (`sdd.mjs:13548`).
- **Direction:** add `sdd waive <item> --reason --by` and a `rejected` status for findings, and list both at
  the gate.

### C-13 — The critic cannot write its own report, so the conductor writes it and sets the statuses
- **Severity:** high
- **Evidence:**
  - The critic's tools are `Read, Grep, Glob, Bash, Write` (`plugin/agents/sdd-critic.md:7`). The report is one
    growing file (6,490 lines for 10-spec), and Write cannot prepend to it.
  - 16 sections are "Written by the conductor from the critic's report". 13 of them give the reason "the
    critic run had no Edit tool". All of them say the findings are "condensed" and the statuses "are the
    conductor's":
    - 10-spec: `CHG/10-spec/90-critic-report.md:13, 57, 136, 228, 303, 406`;
    - 20-plan: `CHG/20-plan/90-critic-report.md:13, 50, 86, 125, 218, 254, 335, 405, 464, 530`.
  - Statuses set without a re-check: "fixed 2026-12-05 by the test designer …; not re-verified"
    (`10-spec/…:618, 629, 639, 650, 661`).
  - Overlaps raw-D D-02.
- **Cost:**
  - The party whose work is reviewed condenses the review and closes its findings.
  - The condensed formats broke the parser (C-03).
- **Root cause:** the agent's tool list, combined with the single-file report design (critique-rubrics,
  "Report").
- **Direction:**
  - One file per review, written by the critic with Write.
  - Statuses change only through a critic re-check, or through a CLI command that records who closed the
    finding.

### C-14 — Critic reports accumulate boilerplate
- **Severity:** medium
- **Evidence:**
  - The spec report has 6,490 lines and the plan report 1,489 lines (older plan reviews were moved to git),
    over about 40 reviews.
  - Across both reports (grep):
    - 572 rubric rows, of which 435 (76 %) read "pass" or "n/a";
    - 53 "Why no further findings" or readiness sections.
- **Cost:** about 120 k tokens to read both reports; each re-review re-reads or skips them.
- **Root cause:** `plugin/skills/critique-rubrics/SKILL.md:61-64` requires a row for every rubric item, and a
  paragraph per section when a review has fewer than three findings.
- **Direction:** list only the failed rubric items; keep each review in its own file.

### C-15 — Critic output does not converge, and most of it is minor
- **Severity:** medium
- **Evidence:**
  - Spec majors per review stay flat (summaries in `CHG/10-spec/90-critic-report.md`):

    | Review | Majors | Line |
    |---|---|---|
    | First review | 8 | `:6456` |
    | T-100 re-review | 5 | `:4540` |
    | D-012..D-036 | 4, plus 1 blocker | `:1131` |
    | CLI session additions | 4 | `:244` |
    | D-057 | 3 | `:156` |
    | D-062 | 1, plus 1 blocker | `:76` |
    | D-066 | 3 | `:26` |

  - The one-lookup fix D-066 produced 18 findings (C-04).
  - Roughly 70 % of the spec and plan findings are minor. A recurring class is bookkeeping (C-19).
- **Cost:**
  - About 40 critic runs, each on opus at effort xhigh (`plugin/agents/sdd-critic.md:4-5`).
  - Each minor finding needs a fix round, and often a re-review.
- **Root cause:** re-reviews have no materiality threshold, so every finding enters the same fix-and-verify
  loop.
- **Direction:**
  - Minor findings become a batched list of suggestions that never blocks or loops.
  - Re-reviews report only majors and blockers.

### C-16 — Focused re-reviews cannot catch whole-plan defects; scenario placement failed five times
- **Severity:** high
- **Evidence:**
  - Five placement defects were found by the implementer, not at a gate: D-004, D-016, D-042, D-043 and
    D-046 (`CHG/change.md:19, 31, 57, 58, 61`).
  - D-016, D-042, D-043 and D-046 each needed a revision (`:107-110`, `:121`, `:125`, `:131`).
  - The D-046 sweep then found 6 blockers (`CHG/20-plan/90-critic-report.md:760-764`) and two more spec
    defects, D-047 and D-048.
  - A re-review covers "the IDs added, modified or removed … and every ID linked to them … nothing else"
    (`plugin/skills/critique-rubrics/SKILL.md:142`).
  - No lint rule checks that each scenario in a task's `verified_by` needs only requirements implemented in
    that task's `depends_on` closure. TR-06 to TR-08 check only that the links exist
    (`plugin/scripts/sdd.mjs:9484-9552`).
  - The rule was specified on 2026-12-05 at P-01's request (`.sdd/_notes/architect-plugin-placement-check.md`).
    It is still not in the CLI.
- **Cost:** 5 implementation stops (each a blocked task), 4 revisions and a sweep.
- **Root cause:** semantic checks over the whole graph are left to an LLM reviewer whose scope is limited to
  the diff.
- **Direction:** implement the placement lint (a `Needs` field and a closure walk) and run it at every gate.

### C-17 — The AC layer copies the requirements one to one, and `satisfies_ac` is never used
- **Severity:** medium
- **Evidence:**
  - AC 497 = REQ 497 (`sdd gate show 001 10-spec`): "one criterion `C001-AC-<req-seq>.1` per requirement"
    (`CHG/10-spec/00-index.md:53`).
  - `satisfies_ac: []` in 140 of 146 task files.
  - Yet the key is mandatory (`LINT-TASK-004`, `plugin/scripts/sdd.mjs:9238`), and TR-07 accepts
    `implements` alone (`:9518`).
- **Cost:** 497 extra headings and IDs to write, hash, trace and review; a required key that is always empty.
- **Root cause:** the ID scheme mandates REQ → AC → TS even when each REQ has exactly one AC.
- **Direction:** let scenarios hang directly under the requirement; make AC optional and drop `satisfies_ac`.

### C-18 — Every scenario is mapped twice, by hand
- **Severity:** medium
- **Evidence:**
  - Each of the 1,103 TS must appear both in a task's `verified_by` and in a TC row of `60-test-plan.md`
    (TR-08, `plugin/scripts/sdd.mjs:9529-9551`). The test plan grew from 353 to 2,658 lines.
  - Findings about the two lists drifting apart (`CHG/20-plan/90-critic-report.md`):
    - CR-70 (`:689`);
    - CR-80 (`:591`);
    - CR-88 (`:508`);
    - CR-95, "Test-plan rows lagged the task files" (`:442`).
- **Cost:** about 2,300 added lines of hand-kept mapping, and a recurring class of findings.
- **Root cause:** two sources of truth for the same link.
- **Direction:** keep `verified_by` as the only source and generate the TC table from it.

### C-19 — Restated facts go stale and generate a recurring class of critic findings
- **Severity:** medium
- **Evidence:**
  - The template asks for counts in the index: "| Capability | Folder | US | REQ | AC | TS |"
    (`plugin/templates/full/10-spec/00-index.md:17`). CHG-001 keeps them by hand
    (`CHG/10-spec/00-index.md:68`, `:104-107`).
  - About 15 findings of this kind:
    - spec: CR-13, CR-35, CR-51, CR-60, CR-135 and CR-144;
    - plan: CR-48, CR-52, CR-55, CR-82, CR-95, CR-100, CR-109 and CR-112;
    - plan CR-132, "Four restatements leave out the P-01 gate" (`CHG/20-plan/90-critic-report.md:76`).
  - This contradicts the plugin's own rule "Link, don't summarise"
    (`plugin/skills/sdd-conventions/SKILL.md:99`).
- **Cost:** a fix round per revision, for numbers the CLI already computes (`gate show` prints them).
- **Root cause:** templates and specialist habits restate counts, states and rules across files.
- **Direction:** let the CLI render the counts, and add a lint rule that flags hand-written ID counts and
  repeated rule text.

### C-20 — Plan artifacts turned into logs
- **Severity:** medium
- **Evidence:**
  - `handoff.md` grew from 225 to 1,132 lines; its "Rules" section alone runs from line 38 to line 919.
    Overlaps raw-B B-15.
  - T-139 is a 648-line task file that holds an investigation: time boxes, counted runs and count rules.
  - `10-strategy.md` grew from 192 to 886 lines, with a running effort history (C-23).
  - "The CLI has no command to add evidence to an open defect, so this run is recorded here and in
    C001-T-139" (`CHG/20-plan/questions-log.md:645`).
- **Cost:**
  - The implementer's entry point is about 17 k tokens of accumulated rulings.
  - Recording evidence takes a plan revision.
- **Root cause:** there is no artifact for investigations or defect evidence, so rulings are appended wherever
  they apply.
- **Direction:**
  - A defect or investigation journal outside the hashed plan.
  - The hand-off stays a short, generated reading order.

### C-21 — Generated files dominate the repository and change on every agent run
- **Severity:** medium
- **Evidence:**
  - `trace.json` has 105,607 lines (57 % of `.sdd/`) and was rewritten by 39 commits.
    - It carries line numbers and a timestamp (`CHG/trace.json:3`, `:9`), so any edit above a definition
      rewrites it.
    - The largest commits to the generated files add 47,238 lines and delete 16,547.
    - The CLI writes `trace.json` and never reads it (its only use is `plugin/scripts/sdd.mjs:12868`).
  - Also committed:
    - `80-traceability.md` (1,686 and 650 lines);
    - `approvals.json` (2,720 lines);
    - `registry.json` (708 lines, which repeat every defect of `change.md`).
  - A SubagentStop hook regenerates them after every spec-writer, architect, planner or test-designer run
    (`plugin/hooks/hooks.json:20-24`).
- **Cost:** noise in the repository and its diffs; any agent that globs `.sdd/` meets a 105 k-line file.
- **Root cause:** generated outputs are treated as committed artifacts.
- **Direction:** do not commit `trace.json` and the matrices (or at least drop the line numbers and timestamps);
  build them on demand.

### C-22 — `change.md` is too large to read, and three files disagree on the status
- **Severity:** medium
- **Evidence:**
  - `change.md` has 164 lines but 32,861 tokens. The Read tool returned it only in parts (its cap is 25,000
    tokens).
    - The cause: 66 defects with long resolutions in the YAML frontmatter (`CHG/change.md:15-81`).
    - `SDD.md:13` tells every agent to read it first.
  - Three files disagree on the implementation status (overlaps raw-B B-19):
    - `implementation: { status: not-started }` (`CHG/change.md:12`);
    - `"status": "in-progress"` (`.sdd/registry.json:33-34`);
    - "145/146" tasks done (`.sdd/SDD.md:33`).
- **Cost:** every agent that orients itself pages through 33 k tokens, and P-01 reads contradictory states.
- **Root cause:**
  - Defects are stored in the manifest.
  - `sdd task set` does not maintain `implementation`.
- **Direction:** one file per defect; the manifest keeps state only, written by the CLI.

### C-23 — Estimates in human days were wrong by a factor of about 19, and were maintained anyway
- **Severity:** medium
- **Evidence:**
  - The planning skill sizes tasks as "S ≤ ½ day, M ≤ 1 day, L ≤ 2 days"
    (`plugin/skills/planning/SKILL.md:40`).
  - The plan says "about 207 person-days … about 208 working days" (`CHG/20-plan/10-strategy.md:530-533`), with
    a critical path of 44.5 days (`CHG/20-plan/90-critic-report.md:24`).
  - Actual: the first task was done on 2026-11-29 (fb87652), and 145 of 146 were done by 2026-12-09
    (`.sdd/SDD.md:33`). That is about 11 calendar days.
  - Still, every revision updated the person-day history (`CHG/20-plan/10-strategy.md:561-620`).
  - Tasks grew from 112 at the first G3 (3628b64) to 146.
- **Cost:** planner effort and critic findings on numbers nobody used for scheduling.
- **Root cause:** the sizing rules were written for human implementers.
- **Direction:**
  - Size tasks by scenario count and risk.
  - Record actual durations from task reports, and show plan against actual.

### C-24 — Done tasks carry open follow-ups, so "done" is not done
- **Severity:** medium
- **Evidence:**
  - T-072 is `status: done`, with report commit 6a990df of 2026-12-04, but it holds a "D-066 follow-up
    (open …)" that added C001-REQ-1113 to 1115 on 2026-12-09
    (`CHG/20-plan/50-tasks/T-072-system-prompt.md:8`, `:16`, `:30`).
  - The same holds for T-018 (`T-018-errors-and-diagnostics.md:34`) and T-091 (`T-091-nfr003-canary.md:37`).
  - Fixes were committed under done tasks (`CHG/change.md:75-79`):
    - D-060 and D-061 under T-107;
    - D-063 under T-146;
    - D-064 under T-031.
  - `SDD.md` counts these tasks as done: "145/146" (`.sdd/SDD.md:33`).
- **Cost:** the progress figure P-01 sees overstates completion, and the original report is no longer true.
- **Root cause:**
  - The workflow has no follow-up or rework concept.
  - The `done → in-progress` transition exists (`plugin/scripts/sdd.mjs:13592`) but keeps only one report.
  - New targets need a G3 touch-up.
- **Direction:** follow-up tasks linked to their parent, or `sdd task reopen --reason` with the report history
  kept.

### C-25 — The interview asked 222 questions, and 91 % of the answers confirmed the recommendation
- **Severity:** high
- **Evidence:**
  - Answers that chose the "(Recommended)" option, by log (grep of `**Answer:**` in the four logs):

    | Log | Recommended / questions | Rounds |
    |---|---|---|
    | constitution | 7 / 8 | 2 |
    | ideation | 16 / 24 | 12 |
    | spec | 114 / 124 | 57 |
    | plan | 64 / 66 | 38 |

  - The 21 other answers carry the real steering:
    - the naming: "maybe oxigent" (`CHG/10-spec/questions-log.md:22`);
    - "Proxy only by opt-in" (`:215`);
    - P-01 correcting a rigid rule, against the recommendation: "plan should take into account failure for
      external reason …" (`CHG/20-plan/questions-log.md:801`; the recommendation is at `:798`).
  - The fatigue guard triggers once per phase, before round 6
    (`plugin/skills/interview-protocol/SKILL.md:121-126`). That does nothing for a phase with 57 rounds, and
    its batch on day 1 came back as a G2 revision (C-08).
- **Cost:** about 110 interview interactions, plus 70 gate decisions, for P-01 in 12 days.
- **Root cause:**
  - Every specialist question goes to P-01, in rounds of at most four (`SKILL.md:33`).
  - No filter on confidence or reversibility.
- **Direction:**
  - Decide reversible, low-stakes items with the recommended option, and report them in a digest P-01 can
    veto.
  - Ask only material or genuinely uncertain questions.

### C-26 — Decisions are credited to P-01 that P-01 did not make
- **Severity:** medium
- **Evidence:** a recurring class of plan-critic findings (`CHG/20-plan/90-critic-report.md`):
  - CR-99, "the task files credit it to P-01" (`:362`);
  - CR-106, "says 'adds or changes' where P-01 said 'added'" (`:290`);
  - CR-130, "planner's readings … are attributed to P-01's instruction" (`:74`);
  - CR-133, "recorded … as accepted by P-01; the conductor accepted it" (`:35`);
  - CR-138, "P-01's key messages not logged" (`:40`).
  - Overlaps raw-D D-12 and raw-B B-04.
- **Cost:** the record overstates P-01's consent, which is the core claim of a gated workflow.
- **Root cause:**
  - Rulings are prose, restated in the task files, the strategy, the risks and the hand-off.
  - There is no decision record with an author and a source.
- **Direction:** record decisions (`sdd decision add --by P-01|conductor --source Q-…`) and refer to them by ID;
  never paraphrase them.

### C-27 — The ID allocator ignores capability blocks, which left 21 tombstones
- **Severity:** medium
- **Evidence:**
  - `ids.json` has `"blocks": []` and 21 tombstones, from 2026-12-02 to 2026-12-09 (`CHG/ids.json:6-26`).
    20 of them read like "Allocated by mistake (id next ignored the CAP-07 block; ids.json has no blocks)".
  - The ledger counters stand at REQ 1278 and TS 7551, against 497 and 1103 real IDs (`CHG/ids.json:3`).
  - `nextId` ignores `--block` when the ledger has no blocks (`plugin/scripts/sdd.mjs:10420-10436`).
  - No command defines a block (command table, `:14285-14318`), and only the CLI may write `ids.json`.
  - The skill still says "allocate with `sdd id next REQ --change <NNN> --block <nn>`"
    (`plugin/skills/ears-requirements/SKILL.md:51`).
- **Cost:** a wrong ID and a tombstone in almost every revision. In practice the IDs were picked by hand.
- **Root cause:** block allocation was designed but cannot be reached.
- **Direction:**
  - Add `sdd id block add`, or derive the blocks from the CAP folders.
  - Make `--block` an error when no block exists.

### C-28 — The numbering scheme creates look-alike IDs
- **Severity:** low
- **Evidence:**
  - C001-TS-1001 (CAP-10, `CHG/10-spec/20-capabilities/CAP-10-context-compaction/acceptance.md:33`) against
    C001-TS-01001 (CAP-01, `CAP-01-query-api-and-agent-loop/acceptance.md:41`).
  - C001-TS-0512 (CAP-05) against C001-TS-07512 (the CAP-07 overflow block).
  - The index needs a table of 4- and 5-digit overflow blocks (`CHG/10-spec/00-index.md:82-90`).
- **Cost:** misreadings in defects and briefs, and a lookup table to decode IDs.
- **Root cause:** `REQ-<cap><seq>` allows 99 IDs per block and has no overflow design.
- **Direction:** IDs with a separator (for example `C001-TS-07-112`), or opaque sequences with the capability
  as an attribute.

### C-29 — Plugin-internal IDs and error codes collide with the user's change
- **Severity:** medium
- **Evidence:**
  - Text shipped with the plugin cites the plugin's own spec IDs, 40 times in 22 files, for example:
    - "Use a type from C001-IF-04 §2" (`plugin/scripts/sdd.mjs:9984`);
    - "Markers … (C001-REQ-716)" in the generated `CHG/10-spec/85-open-items.md:10`;
    - "C001-IF-11 §2" (`plugin/templates/full/10-spec/90-critic-report.md:24`);
    - "C001-IF-07 §2" (`plugin/hooks/hooks.json:2`);
    - "C001-IF-06" (`plugin/skills/phase-spec/SKILL.md:12`).
  - In this repository, C001-REQ-0716 and C001-IF-011 are real project IDs
    (`CHG/10-spec/20-capabilities/CAP-07-permissions/requirements.md:154`).
  - The sdd CLI's codes `ERR-CLI-001` to `022` overlap the project's own `ERR-CLI-001` to `010`
    (`CHG/10-spec/50-interfaces/errors.md:138-147`). One implementer message mixes both
    (`.sdd/_mailbox/CHG-001/impl-0019-blocker.md:13`, `:19`).
- **Cost:** ambiguity for every agent and for P-01, and dangling or wrong cross-references.
- **Root cause:** the plugin was developed under its own CHG-001 and CHG-002 and ships those references.
- **Direction:** give the plugin's codes their own namespace (`SDD-ERR-…`, `ARCH-…`) and strip internal IDs
  from shipped text.

### C-30 — Gaps in the CLI forced workarounds in prose
- **Severity:** medium
- **Evidence:**
  - No command adds evidence to an open defect (`CHG/20-plan/questions-log.md:645`).
  - A note cannot be edited without a status transition: "ERR-CLI-013 blocked→blocked"
    (`.sdd/_mailbox/CHG-001/impl-0019-blocker.md:19`; raw-B B-10).
  - Also missing:
    - commands to add and resolve critic findings (C-02, C-13);
    - a waiver outside approval (C-12);
    - ID blocks (C-27);
    - the placement lint (C-16);
    - follow-up tasks (C-24);
    - usage capture (C-11);
    - a patch revision lane (C-04).
  - The command table has 32 entries (`plugin/scripts/sdd.mjs:14285-14318`). It includes Copilot installation
    but none of the above.
- **Cost:** each gap becomes conductor prose, which then drifts (C-19, C-26).
- **Root cause:** the CLI models gates and lint, not the life of a change during implementation.
- **Direction:** add the commands above before adding new hosts.

### C-31 — The Bash guard blocks ordinary read-only commands, with messages that give no reason
- **Severity:** medium
- **Evidence (7 refusals during this review alone):**
  - `git -C <dir> log …` was denied: the second word must be a read verb (`plugin/scripts/sdd.mjs:12196`).
  - `git grep -o …` was denied 5 times: grep's `-o` ("only matching") is treated as an output-file option
    (`:12189`).
  - `sort -t'|' -k2 -n -r` was denied: only `-r`, `-n`, `-u` and `-f` are allowed (`:12207`).
  - For git, the message is always "git … is not on the allowlist", whichever flag caused the denial.
  - For a Rust repository, the constitution's toolchain record says cargo and rustc are "unknown … Bash
    allowlist denies `cargo --version`" (`.sdd/_constitution/toolchain.md:29-30`).
  - Overlaps raw-D D-06 and D-07.
- **Cost:** a retry turn per refusal, and missing facts: the Rust toolchain was never recorded.
- **Root cause:** an allow-list of exact command shapes, instead of a deny-list of write flags on read-only
  tools.
- **Direction:**
  - Allow read-only subcommands with any flag except known write flags.
  - Name the flag that caused a denial.
  - Add the project's language toolchain to the version probes.

### C-32 — Agent tool lists do not match their duties
- **Severity:** low
- **Evidence:**
  - sdd-conventions requires every specialist to run `sdd lint` after writing and to allocate IDs with
    `sdd id next` (`plugin/skills/sdd-conventions/SKILL.md:52`, `:106`). sdd-researcher and sdd-options-analyst
    have no Bash (`plugin/agents/sdd-researcher.md:8`, `sdd-options-analyst.md:7`).
  - sdd-auditor is a whole agent dispatch that runs four fixed commands (`plugin/agents/sdd-auditor.md:11-18`).
    One `sdd audit` command would do.
  - The PostToolUse hook injects up to 15 lint findings after every write to `.sdd/`
    (`plugin/scripts/sdd.mjs:12348-12371`), and the writer pays for that context on each edit.
- **Cost:** small per call, but repeated on every dispatch and every edit.
- **Root cause:** tool lists and duties were written separately.
- **Direction:** derive the tool lists from the duties, and replace the auditor with a CLI command.

## Patterns

1. **Unbounded accretion.** The change, the spec, the critic report, the hand-off, the manifest and
   `trace.json` all grow with no limit and no rule for splitting them (C-01, C-14, C-20, C-21, C-22). By the
   end of day 1 the spec was already beyond what the critic and P-01 could review.
2. **State inferred from prose.** Critic findings, statuses, waivers, decisions and evidence are free-form
   markdown, which the CLI parses heuristically or not at all. The results are wrong gate counts, invisible
   blockers and decisions credited to the wrong person (C-02, C-03, C-12, C-26, C-30).
3. **One ceremony size, with cascading staleness.** Every fix, from one Given to a new feature, runs the full
   two-gate cycle with a critic at each gate. The hashing choices make the wrong things stale (C-04, C-05,
   C-06, C-07).
4. **Bookkeeping the CLI could compute.** AC = REQ, the TS-to-task and TS-to-TC mappings, index counts,
   restated rules and effort histories are all kept by hand. Each copy goes stale and becomes a critic finding
   (C-17, C-18, C-19, C-23).
5. **P-01 as a rubber stamp.** P-01 sees 91 % confirmations and gives 40 bare "Approve" clicks, on gate
   summaries that are noisy or wrong. The real decisions are few and buried (C-08, C-10, C-11, C-25).
6. **Namespace and tooling hygiene.** Plugin IDs leak into user changes, the allocator cannot serve block
   schemes, and the guard refuses read-only commands (C-27, C-29, C-31).

## What worked

- Traceability held at 100 % (REQ 497/497, TS 1103/1103, tasks 146/146), and lint stayed at 0 errors at every
  gate. That made the placement defects provable once someone looked for them.
- The defect log is complete: each of the 66 defects has a reference, a reporter and a resolution that cites
  commits and CI runs.
- Answers logged verbatim, with extracted instructions, kept P-01's free-text steering on record (the naming,
  the counted-run correction).
- The critic and the architect found real, costly bugs before release:
  - CR-21: an AWS IPv6 metadata endpoint stayed reachable;
  - CR-76, which became D-037: `>&WORD` wrote a file with no prompt;
  - CR-146: a typed-ahead line could answer a prompt;
  - D-023 to D-036: gaps in the Bash analysis.
- Approval hashes and the Gate log give an auditable trail. No phase was approved without a P-01 decision in
  session.
- The oracle runs (T-107) caught two defects where the code differed from the spec (D-060 and D-061), even
  though the unit tests had passed.
