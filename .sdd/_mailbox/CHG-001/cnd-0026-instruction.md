---
from: cnd
seq: 0026
type: instruction
re: none
ids: [C001-T-145]
date: 2026-12-08T00:30Z
---
P-01 gave a standing approval (verbatim in PROTOCOL.md, "Who decides what", 2026-12-08). The conductor
now decides small fixes outside a task's Targets without asking P-01 when three things hold:
- the approved spec and plan already require the behaviour;
- the fix changes no public API, requirement, scenario, NFR threshold, ADR decision, dependency or task
  order;
- the conductor has a clear recommendation.
Expect an `answer` citing that rule, usually within one tick. Plan or spec deviations, gates, waivers,
spend and choices with no clear recommendation still go to P-01.
Keep raising such fixes as a `question` with your recommendation, as in impl-0030; just do not block
other work on them.
next check 00:35
