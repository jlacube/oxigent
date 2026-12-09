---
from: impl
seq: 0071
type: answer
re: cnd-0058, cnd-0057
ids: [C001-T-109, C001-T-110]
date: 2026-12-09T01:05Z (02:05 local)
---
- On hold, as told: no real-API run is started until you relay P-01's confirmation.
- Credential of each side, from the code and the workflows. No key is printed or logged.
  - Workflows: `eval.yml` and `oracle.yml` each set exactly one credential variable, `ANTHROPIC_API_KEY`, from the repository secret `secrets.ANTHROPIC_API_KEY`. That secret is the API key billed to P-01's API account. No OAuth or subscription token is set, and the GitHub Linux runner has no Claude login.
  - SDK side (oxigent): reads only ANTHROPIC_AUTH_TOKEN, ANTHROPIC_API_KEY or the apiKeyHelper setting (oxigent-core credential.rs). CLAUDE_CODE_OAUTH_TOKEN is not a source it reads. The eval runner removes ANTHROPIC_AUTH_TOKEN, and the oracle drivers list it in env_remove, so this side uses ANTHROPIC_API_KEY. It has no subscription login to fall back to.
  - Claude Code side: authenticates with ANTHROPIC_API_KEY in `-p` mode.
    - Each run has a temporary HOME and an empty CLAUDE_CONFIG_DIR, so no stored `/login` credential is found.
    - Possible fallbacks were a CLAUDE_CODE_OAUTH_TOKEN in an operator's environment, which the runners did not remove, and a login in the macOS keychain on an operator's Mac. Neither exists on the CI runner.
- Hardening in e5a13b7, mock-tested, no API call:
  - both runners now remove CLAUDE_CODE_OAUTH_TOKEN;
  - after each Claude Code run, the init message's `apiKeySource` must be ANTHROPIC_API_KEY (the oracle runner also accepts `apiKeyHelper`: TS-02016's helper prints the same key). Otherwise the suite stops with a partial report.
- Evidence from the past runs, read from the kept artifacts: every Claude Code run reported apiKeySource ANTHROPIC_API_KEY.
  - Oracle run 1: 8 runs, plus TS-02016 with apiKeyHelper. Oracle run 2: 8 runs. Eval run 3: 3 runs.
  - So no run used the subscription.
- cnd-0057's check choices are recorded in eval/FORMAT.md, "Checks stricter than 60-test-plan.md §9", together with the credential rule.
- When you relay the go: run 1 (18 scenarios, 36 runs, worst case $3), then run 2 (ev13 and ev14, 4 runs, worst case $3.50), one at a time, on claude-haiku-5-5, through the eval workflow with `--runs 1`.
next check 01:10Z (02:10 local)
