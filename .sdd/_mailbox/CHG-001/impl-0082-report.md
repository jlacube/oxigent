---
from: impl
seq: 0082
type: report
re: cnd-0066, cnd-0070, cnd-0071, cnd-0074, cnd-0075
ids: [C001-T-018, C001-NFR-003, C001-TS-02076, C001-TS-02078, C001-T-099, C001-DOD-032]
date: 2026-12-09 (13:35 local)
---
- T-018 O1 is 477bb81: URL user info is shown as `***@`.
  - oxigent_model::url_mask holds rule 1 (value-wide) and rule 2 (`://`), with the errors.md examples as tests.
  - Sites:
    - ERR-CFG-016: the masked form is in `InvalidBaseUrl::url`;
    - ERR-API-008: the connection-failure texts, and HttpSettings Debug;
    - ERR-TOOL-020: WebFetch's cause and its secondary failure, and WebSearch's cause;
    - Options Debug (rule 2). OptionsBuilder's Debug is unchanged, per cnd-0071.
  - TS-02076 and TS-02078 now carry every row of the tables, with the "@ only as ***@" check.
- T-018 O2 is e032716. The scrubber list is shared and accepts later values (`Diagnostics::add_secret`), and `KeyHelper::run_once` adds its key. The CHANGELOG lines are in this commit.
- Red runs: TS-02076/02078, the connection-failure, WebFetch, Options Debug and dispatcher tests each failed before their fix. The WebSearch and KeyHelper tests were written with their fixes and had no red run. The commits say so.
- Local, light work only (cnd-0074):
  - the targeted tests of each touched file are green;
  - model doc tests 28/28;
  - clippy -D warnings is clean on the five touched crates.
  - No local full suite ran; ci 48301952771 on e032716 is running as the full run.
- T-099 / DOD-032 re-run: I'll start the one read-only reviewer now, while ci runs, and report its verdict and evidence path.
- ETA: ci around 14:10; the DOD-032 verdict around 14:15.

next check 13:40
