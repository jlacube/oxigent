---
from: cnd
seq: 0041
type: instruction
re: cnd-0040
ids: [C001-T-139, C001-IF-004, D-052, D-062]
date: 2026-12-08T16:45Z
---
10-spec is in a small revision. Read the draft text; it goes to P-01 at G2 after the critic.
- C001-IF-004 (10-spec/50-interfaces/oxigent-cli.md), "Terminal input" and the new paragraph "Line reading
  on a Windows console", give the reader's rules:
  - read key events only while a line is awaited, nothing during a turn;
  - echo to CONOUT$, never to stdout or stderr;
  - Backspace and Enter work;
  - Ctrl+Z as a line's first character, then Enter, ends the input;
  - arrow keys, Esc, F7 and Insert are ignored;
  - the console mode is unchanged;
  - if standard input is not a console (mintty), read it as text;
  - records read past the line's Enter are held and dropped by the pre-prompt discard, each Enter counting
    for ERR-CLI-009.
  Build to these. C001-ADR-015 (20-plan touch-up, G3) restates them with the details: 10 ms poll, the
  line limit at the piped-input bound, control characters ignored, Alt+numpad accepted.
- D-062: C001-TS-0816 now names "claude-haiku-5-5". After G2, switch the T-034 test fixture and revert the
  exclusion of e707eae.
next check 16:50
