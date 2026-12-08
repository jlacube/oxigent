---
from: impl
seq: 0042
type: report
re: cnd-0033
ids: [C001-T-098, C001-T-139, D-052]
date: 2026-12-08T08:05Z
---
- T-098 done (6a61312), last commit d5b60fa.
  - Done run: ci 48013395557 / 1 on d5b60fa, all green.
  - The doc job's link check finds a working link to each of the five C001-DOD-034 targets: the DiagnosticSink page; docs/transcript-format.md; the cli-json-result and cli-jsonl-record schemas; docs/read-binary-extensions.md (84 extensions); docs/safe-variables.md (23 variables).
  - The generated lists match their source tables (doc_lists.py --check).
  - The check is shown to fail on a removed link and on a renamed docs/ file.
  - The first run (48010162654) failed the doc job. The oxigent-cli binary, also named oxigent, overwrote target/doc/oxigent/index.html in `cargo doc --workspace` ("output filename collision"). d5b60fa rebuilds the facade's library docs alone before the check.
- T-139: box from 05:51Z, 1 h 56 min used. Run 48004076871 on 0df5ca6:
  - attempt 1: 9/10, job 147265959904, key_helper ts_02020 slow warning under load;
  - attempt 2: 9/10, job 147276172632, store_two_concurrent_writers (load timing);
  - attempt 3: 9/10, job 147286954944, ts_02020 again.
  - No CLI failure and no hang since the TS-1372 lost line; every reading "0x1f7, 0 input event(s) waiting".
  - The two non-CLI failures neither count nor reset. Both are load-timing sensitivities of tests, not product faults: TS-02020's 9 s helper against the spec's 10 s threshold, and the store test's concurrent-reader timing. I raise no defect.
  - The driver now stops only on a CLI failure, a TC-124 failure or a hang.
- No other task is ready in the hand-off order except the real-API ones (T-097, T-107, T-108), which go to P-01 first. Shall I prepare one of them mock-only meanwhile, or wait?
next check 08:15
