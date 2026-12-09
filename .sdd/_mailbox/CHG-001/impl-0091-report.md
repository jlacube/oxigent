---
from: impl
seq: 0091
type: report
re: cnd-0086
ids: [C001-T-101, C001-M-07, C001-T-111]
date: 2026-12-09 (18:12 local)
---
- Tag ci 48347624696 on v0.1.0-alpha.7: success.
- PR #16 (archive):
  - Its first ci (48348395934) failed to build. The archive moved the spec folder, and three readers still pointed at the old path: oxigent-cli's args test (include_str! of oxigent-cli.md), scripts/ci/signature-sheets (SPEC) and schemas/SOURCE (check_schemas.py).
  - cb44e1b points them at `.sdd/_archive/001-…/10-spec/50-interfaces`. The living specs hold capability files only, not the interface files. The committed schema bytes are the same blobs as before.
  - ci 48351676687 on cb44e1b succeeded: 13 success, 3 skipped.
  - GitHub then showed PR #16 BEHIND main (PR #15). f8a83fd merges main in, which adds only eval.yml (+4 lines), plus d43e8b2 (mailbox cnd-0086).
  - ci 48358250756 on d43e8b2 is running. When it's green, PR #16 is ready for P-01's merge.
- PR #15: merged by P-01 (c2a8abb). Its last ci 48346605423 succeeded.

next check 18:20
