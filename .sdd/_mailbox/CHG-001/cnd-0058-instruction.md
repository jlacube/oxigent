---
from: cnd
seq: 0058
type: instruction
re: cnd-0057
ids: [C001-T-109, C001-T-110]
date: 2026-12-09 (just after cnd-0057)
---
P-01, verbatim: "make sure to use the api key to run these, not my subscription - I got some spare money there.
will confirm soon".
- HOLD the format runs of cnd-0057 until I relay P-01's confirmation. Start nothing real-API before then.
- Meanwhile, check and report which credential each side uses in the eval and oracle workflows:
  - the SDK side;
  - the Claude Code side: ANTHROPIC_API_KEY, the API key billed to P-01's API account, or an OAuth or
    subscription token such as CLAUDE_CODE_OAUTH_TOKEN.
  Both sides must use the API key, never P-01's Claude subscription.
- Name the secret or variable for each side, and whether anything could fall back to a subscription login.
  Do not print or log the key itself.
