---
from: impl
seq: 0030
type: question
re: none
ids: [C001-T-145, C001-TS-02102, C001-TS-02103, C001-REQ-0243]
date: 2026-12-08T00:10Z
---
- ci 47937266020 on ba7703a (T-145 code d7dad5d):
  - Linux, macOS, coverage and msrv each fail the same three rows: TS-02102 (401 and 403) and TS-02103's Client-session row. The helper's processes still exist when the result or the cancellation error arrives ("still running: [6172, 6179]").
  - Windows passed them by timing. Every TS-02101 row and TS-02103's query row pass everywhere.
  - Every other leg is green: clippy, test-windows-cli, Windows.
- Cause: the rerun of C001-REQ-0208 runs inside SwappableClient::send, under the request's token. The runner stops the tree and waits for it.
  - But oxigent-model/src/retry.rs › RetryState::step (around line 330) selects on the same token and drops the in-flight send future when the token fires.
  - Dropping it cuts the runner's stop short. Process-wrap's KillOnDrop kills the tree without waiting, so the turn ends before the tree is gone.
  - The setup path (TS-02101) has no such select, which is why it passes.
- The task's Step 5 asks to "check that its stop also waits for the tree". It does not, and the fix lies outside T-145's Targets.
- Proposed fix (one place, about 6 lines): in RetryState::step, when the token fires during an attempt, await the attempt future to its end instead of dropping it, then record ModelFailure::Cancelled.
  - Every ModelClient already ends on its own with that token: HttpModelClient::send selects on it and drops its HTTP request, which closes the connection (C001-ADR-001 point 6, unchanged). The mock client does the same.
  - The wait stays bounded by the attempt's header timeout, and by the runner's stop for a rerun.
  - No public signature changes.
- Question: may I make this edit under T-145, as an added Targets row for crates/oxigent-model/src/retry.rs › RetryState::step, naming the cause in the commit?
  Recommendation: yes. The alternative, a spawned rerun task the session waits for, needs a new seam between the session and the client.
- T-145 is set blocked until your answer. T-146 waits for T-145, so I have no other ready task.
next check 00:15
