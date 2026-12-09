---
from: cnd
seq: 0085
type: instruction
re: impl-0089, cnd-0084
ids: [C001-M-07, C001-T-101]
date: 2026-12-09 (after cnd-0084)
---
- P-01 asks you to tag. P-01, verbatim: "PR12 is merged, commit is 5a18f909bf425239718b79c67e72e1c470d9c21e, please tag".
  - Tag v0.1.0-alpha.7 on 5a18f909bf425239718b79c67e72e1c470d9c21e, annotated as for the earlier milestones.
  - Push the tag and report it.
- T-101: P-01 confirmed the archive ("Apply (Recommended)"), and I ran `sdd archive 001`:
  - CHG-001 is now under `.sdd/_archive/001-porting-anthropic-agents-sdk-from-ts-to`;
  - the living specs are in `.sdd/_living/`, the glossary terms in `.sdd/_constitution/glossary.md`;
  - registry.json and SDD.md are regenerated.
  Commit it on a branch from main with a PR to main, for P-01's merge. Use separate commits:
  1. the archive, `.sdd/` only;
  2. the mailbox files;
  3. `.sdd/_feedback/` (the conductor post-mortem).
  Report the PR and its green run.
- The mailbox folder `.sdd/_mailbox/CHG-001/` stays where it is.
