# Evaluation reports (C001-NFR-016, C001-T-111)

The opt-in evaluation suite (`eval/`, `eval/FORMAT.md`) runs each counted scenario 3 times through
the `oxigent` binary (runtime) and 3 times through Claude Code (oracle), with the same model and a
fresh repository copy per run. A side completes a scenario when 2 of its 3 runs pass the check. The
C001-NFR-016 ratio is the share of the scenarios the oracle completes that the runtime also
completes; the threshold is 80 %.

## 2026-12-09: eval run 48241406090 (first report, C001-DOD-031)

Raw report: [`eval-20261209-064649.json`](eval-20261209-064649.json) (the `eval-run` artifact of
the run, per-run outcomes, tokens, cost, check output and compaction).

| Item | Value |
|---|---|
| Run | `eval` workflow 48241406090 / 1, dispatched on `b9bb7fa` (branch `c001-m-07-hardening`), 2026-12-09 06:08 to 06:52 UTC |
| Scenarios | ev01 to ev20 (`60-test-plan.md` §9 as amended in 20-plan Round 37), 3 runs per side, 120 runs |
| Model | `claude-haiku-5-5` on both sides |
| Credential | `ANTHROPIC_API_KEY` on both sides; every Claude Code run reported `apiKeySource: ANTHROPIC_API_KEY` (60 of 60) |
| Claude Code | 2.1.332 |
| Prompt and description version | `af39e70` (the last commit of `crates/oxigent-core/prompts` and `crates/oxigent-tools/src/descriptions`, 2026-12-04). The JSON says `b9bb7fa`: the workflow's shallow checkout returned the head. A full-history checkout of the `eval` workflow fixes it; it goes to `main` separately, so the next report names the version itself |
| Operator platform | GitHub-hosted `ubuntu-latest`, Linux 7.0.0-1020-azure (x86_64) |
| Spend | $1.8575 for the run (runtime $0.5387, oracle $1.3190); ledger $2.6011 of the $80 ceiling |

### Ratio

**100 %**: the oracle completes 19 of the 20 scenarios, and the runtime completes all 19 of them.
The runtime also completes ev13, which the oracle does not (listed apart, it does not raise the
ratio).

| Scenario | Runtime (runs, majority) | Oracle (runs, majority) |
|---|---|---|
| ev01-rename | 3/3, completed | 3/3, completed |
| ev02-fix-bug | 3/3, completed | 3/3, completed |
| ev03-add-module | 3/3, completed | 3/3, completed |
| ev04-notes | 3/3, completed | 3/3, completed |
| ev05-log-errors | 3/3, completed | 3/3, completed |
| ev06-version-bump | 3/3, completed | 3/3, completed |
| ev07-config-key | 3/3, completed | 3/3, completed |
| ev08-git-mv | 3/3, completed | 3/3, completed |
| ev09-webfetch-heading | 3/3, completed | 3/3, completed |
| ev10-websearch-year | 3/3, completed | 3/3, completed |
| ev11-claude-md-trailer | 3/3, completed | 3/3, completed |
| ev12-subdir-tabs | 3/3, completed | 3/3, completed |
| ev13-compaction-notes | 3/3, completed | 1/3, **not completed** |
| ev14-compaction-docs | 3/3, completed | 3/3, completed |
| ev15-result-docs | 3/3, completed | 3/3, completed |
| ev16-replace-all | 3/3, completed | 3/3, completed |
| ev17-csv-sum | 3/3, completed | 3/3, completed |
| ev18-slugify | 3/3, completed | 3/3, completed |
| ev19-git-pickaxe | 3/3, completed | 3/3, completed |
| ev20-quiet-flag | 3/3, completed | 3/3, completed |

### Compaction (SW-C-12)

ev13 and ev14 reached a compact boundary in all 3 runs on both sides (12 of 12). The oracle's two
ev13 misses were incomplete summaries after compaction: run 1 wrote no value (0 of 30), run 3 wrote
28 of 30; run 2 wrote all 30.
