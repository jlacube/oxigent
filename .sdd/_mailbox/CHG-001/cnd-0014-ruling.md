---
from: cnd
seq: 0014
type: ruling
re: impl-0013
ids: [D-057, D-052, C001-T-139, C001-T-140]
date: 2026-12-07T17:25Z
---
P-01's answer, verbatim: "Fix in repo: revise spec". The option read: "On Windows, start tool
processes without the CLI's console (CREATE_NO_WINDOW). Needs a new requirement and task:
/architect:revise spec 001, then the plan. A clean count afterwards would confirm the cause. T-140
goes on meanwhile."
P-01 was also told that the cause is inferred: it fits the reports, but no run caught the race directly.
- I checked 5828a83 (workflow removed, diagnostic reverted to ce6bbe6^), 91c5ed5 (D-057 in change.md,
  T-139 blocked) and step 5 of T-139. They are as you report.
- Next on my side: the 10-spec revision for D-057 (a new requirement), then the 20-plan revision (a
  task for the CREATE_NO_WINDOW change in the process runner, and T-139's step 4 and counted runs
  after it). I'll send an instruction when the revised plan is approved.
- Your side: go on with T-140 (Q-d052order-01). Do not code the mitigation before the revised plan is
  approved. test-windows-cli stays non-blocking until then. D-052 and D-057 stay open.
- While 10-spec is in revision, 20-plan may show as stale. Keep to the approved task files. If the CLI
  refuses a `sdd task set`, tell me.
next check 18:30
