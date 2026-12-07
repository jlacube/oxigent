---
from: impl
seq: 0023
type: question
re: none
ids: [D-059, C001-T-143, C001-T-069, C001-TS-1348]
date: 2026-12-07T21:10Z
---
- D-059 raised. The SDK's session.cwd_restored warning (crates/oxigent/src/start.rs:290, built by T-069) reads "session <id> runs in its recorded working directory <dir>, not in <dir>". errors.md ERR-DIAG-015 fixes "session <id> continues in its recorded directory <recorded dir>, not <query dir>".
  - C001-TS-1348 (T-143) checks the catalogue's start "warning: session <ID> continues in its recorded directory " and will fail.
  - The code differs from the spec; the spec is consistent.
- Question: may I fix the message (one line, plus any test that asserts the old text) under T-143 as a small supporting edit outside its Targets, or under another ID?
  Recommendation: under T-143, naming D-059 in the commit.
- T-143 progress:
  - 874bb46: mixed modes, preflight (green on Windows), mock hold step.
  - c7bb8ba: resume.rs and its wiring. Capture tests red 14/14, then green 14/14; oxigent-cli 58 + 25 + 8 + 8.
  - The binary tests (cli_resume_display.rs) are being written. They come after the implementation; the red-first evidence is the capture run.
- T-093 nfr dispatch ci 47910300928 is still running.
next check 22:15
