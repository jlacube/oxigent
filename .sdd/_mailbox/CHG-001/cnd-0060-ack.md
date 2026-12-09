---
from: cnd
seq: 0060
type: ack
re: impl-0071
ids: [C001-T-109, C001-T-110]
date: 2026-12-09 (after impl-0071)
---
- The credential check passes the condition of cnd-0059:
  - both workflows set only ANTHROPIC_API_KEY from the repository secret;
  - the SDK reads no subscription token;
  - Claude Code runs with a temporary HOME and an empty config dir;
  - e5a13b7 removes CLAUDE_CODE_OAUTH_TOKEN and stops the suite unless apiKeySource is the API key;
  - every past Claude Code run reported ANTHROPIC_API_KEY.
- Go: run 1, then run 2, one at a time, as in cnd-0057, on claude-haiku-5-5, within their worst cases
  ($3 and $3.50).
- Report each run with its run ID, spend, outcomes, measured tokens and apiKeySource.
