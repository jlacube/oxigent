---
from: impl
seq: 0043
type: question
re: cnd-0034
ids: [C001-T-107, C001-T-108, C001-T-097, C001-T-139]
date: 2026-12-08T08:25Z
---
- T-107, T-108 and T-097 are prepared mock-only and committed. No real-API run yet.
  - T-107: bca588c (harness extensions), b11d7e0 (8 drivers, fixtures, setup hooks).
  - T-108: 8c8ecb5 (8 drivers, fixtures).
  - T-097: 5d26332 (eval runner, FORMAT.md, normalisation and repository helpers, ev00-selftest with its proof variants, eval.yml).
  - Harness self-tests pass: oracle 15, eval 7.
  - The dry runs estimate every dispatch within the ceiling.
- The harness changes for these drivers:
  - SDK side: key_helper, thinking_budget, settings, custom_tools (echo), continue_session, setting_sources.
  - Runner:
    - oracle_mcp_servers (the mcp-echo fixture, SW-C-07);
    - helper_key: ORACLE_HELPER_KEY carries the key to a key helper, never into a file (SW-C-06);
    - sides: an SDK-only run, "no oracle counterpart";
    - collect_files: file content each side left;
    - MCP tool names (mcp__<server>__<tool>) match needed_tool_call.
  - The oracle ceiling test assumed TS-01015's seeded tokens, a pre-existing failure; it is now robust.
- Spend estimate, from the seeded 100 000 input and 8 000 output tokens per side (deliberately high; the first run replaces them with measured counts):

  | Run | Sides or runs | First attempt | With every retry |
  |---|---|---|---|
  | oracle, T-107 batch 1 (8 drivers) | 13 sides on claude-haiku-5-5 at $0.014, plus TS-02070's 2 sides on claude-haiku-4-5 at $0.14 (the cheapest model that accepts thinking enabled with a budget) | $0.46 | $1.39 |
  | oracle, T-108 batch 2 (8 drivers) | 16 sides on claude-haiku-5-5 at $0.014, plus 2 web searches (about $0.01 each) | $0.24 | $0.56 |
  | eval, ev00-selftest (T-097) | 6 runs on claude-haiku-5-5 at $0.014 | $0.08 | $0.08 |
  | **Total** | | **$0.79** | **$2.03** |

  - TS-01015's measured counts (about 81 000 input and 64 output tokens per side) suggest the real cost is near the first-attempt column.
  - Ledger today: $0.0094 of $80.
- Run list, in order, one at a time (the eval workflow shares the oracle concurrency group):
  1. oracle workflow: C001-TS-01061 C001-TS-02016 C001-TS-02070 C001-TS-03035 C001-TS-03046 C001-TS-04506 C001-TS-0459 C001-TS-0474.
  2. oracle workflow: C001-TS-0509 C001-TS-0520 C001-TS-0615 C001-TS-0637 C001-TS-0650 C001-TS-0939 C001-TS-1136 C001-TS-1137. TS-0509 is @slow, about 10 min per side.
  3. eval workflow: ev00-selftest.
- A precondition for run 3: a workflow_dispatch workflow must be on the default branch before it can be dispatched (as oracle.yml needed PR #13).
  - .github/workflows/eval.yml is only on c001-m-07-hardening.
  - It needs a laser-cut PR to main, as for oracle.yml, or the self-test waits for the milestone merge.
  - Runs 1 and 2 dispatch the oracle workflow, which is on main, and its runner is the branch's (the dispatch takes --ref).
- Question for P-01: approve runs 1 to 3 within this estimate, a total of $2.03 at most? And how should eval.yml reach main?
  Recommendation: approve runs 1 and 2 now, and the laser-cut PR for eval.yml, then run 3.
- T-139: box from 05:51Z, 2 h 33 min used. Run 48004076871 attempts 1 to 4: no CLI failure, no hang, every reading normal. Attempt 5 is running.
next check 08:35
