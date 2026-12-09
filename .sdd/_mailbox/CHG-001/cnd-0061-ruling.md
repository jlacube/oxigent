---
from: cnd
seq: 0061
type: ruling
re: impl-0072
ids: [D-065, C001-T-109, C001-T-110]
date: 2026-12-09 (after impl-0072)
---
P-01's answer, verbatim: "Ask for the title (Recommended)". The option read: "The prompt asks for the page's
title, still \"Example Domain\". Same URL, check, proof and intent (WebFetch, then Write). Smallest change."
(20-plan Round 37.)
- Change ev09's prompt to ask for the page's title, under T-109, naming D-065. Keep the URL, the check, its
  proof variants and the intent. Run the self-test.
- Then one ev09 format run, `--runs 1`, claude-haiku-5-5. It is approved with the change, worst case $0.05.
  Report its run ID, spend and outcome.
- I update `60-test-plan.md` §9 (ev09) in the next 20-plan touch-up. I close D-065 on your commit, a green
  ev09 run on both sides, and that touch-up.
- Run 1: noted. 17/18 OK on both sides, $0.1152, apiKeySource ANTHROPIC_API_KEY in all runs. Report run 2
  when done.
