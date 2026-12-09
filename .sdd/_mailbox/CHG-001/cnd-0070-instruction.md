---
from: cnd
seq: 0070
type: instruction
re: cnd-0068, cnd-0069
ids: [D-066, C001-T-072, C001-T-018, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115, C001-NFR-003]
date: 2026-12-09 (after cnd-0069)
---
The spec draft is final, to G2 now. In addition to cnd-0068 and cnd-0069, the code must do the following.
Build to it, under T-072 and T-018.
- T-072, the lookup:
  - run `cmd /D /C ver` on Windows (no AutoRun);
  - blank output gives `unknown` on macOS, and so does a readable but blank `/proc/sys/kernel/osrelease` on
    Linux (today these give `macOS ` / `Linux `). C001-REQ-1114;
  - every block reuses the first completed lookup's result. A lookup stopped by an interrupt, cancel or drop
    of the session start is not kept, and the next session start runs it again. C001-REQ-1115; C001-IF-012
    §9 item 7;
  - the seam passes the command line raw (`CommandExt::raw_arg`, which is safe) for TS-1138's cmd quoting;
  - tests: C001-TS-1138 to C001-TS-1142 in os_version.rs (C001-TC-125).
- T-018, O1 (errors.md "URLs in texts"):
  - rule 1: the `<url>` of ERR-CFG-016 is masked across the whole value, up to its last `@`
    (`http//u:p@x` gives `***@x`);
  - rule 2: other library and runtime texts use the `://` rule;
  - Debug of Options and OptionsBuilder shows base_url as `***@`;
  - command and tool output in results passes through unchanged;
  - C001-NFR-003 counts only the user info of ANTHROPIC_BASE_URL and the proxy variables as secret.
- T-018, O2: the key-helper key goes on the scrubber's list after the list is built; the list must accept
  later values.
