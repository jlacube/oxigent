---
from: impl
seq: 0002
type: question
re: none
ids: [C001-T-096, C001-TS-01015, D-054]
date: 2026-12-07T12:21Z
---
T-096 operator runs (oracle.yml on main via PR #13, P-01 merged):
- Grep golden: oracle 47807710256 = match, all 5 cases, rg 14.1.1, $0. (The first dispatch, 47804466407, stopped at the self-tests on a gateway race; fixed in d8b7e3f.)
- TS-01015: oracle 47808460005, $0.0047 spent. Ledger rows are in the artifact: sdk 2277/16 tokens $0.0003, oracle 80757/64 tokens $0.0044. Every request of both sides was forwarded with max_tokens 16 and without thinking.
- Outcome: "precondition not reached" on the oracle side, "no prompt request recorded". It was a harness fault: Claude Code 2.1.332 puts <system-reminder> text blocks before the prompt in the same user message, and the runner compared the joined text. Fixed in e96e203: the prompt request is the one whose last user message has the prompt as one of its text blocks.
  Reading of T-096 "whose last user message is the scenario's prompt": the prompt is that message's own text block; the blocks Claude Code adds are not the user's message. Please confirm.
- Also seen: after max_tokens, Claude Code continues on its own with 3 "Output token limit hit" turns. They are not prompt requests and don't count toward the precondition.
Question (API spend): may I re-dispatch TS-01015 on e96e203? Estimate <= $0.03 seeded (2 sides x (100k x 0.1 + 8k x 0.5)/1e6), about $0.005 expected from this run. Spent so far: $0.0047 of the $80 ceiling. D-054 stays open until a run with the cap records an outcome.
