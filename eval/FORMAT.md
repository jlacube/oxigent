# Evaluation scenario format (C001-T-097; C001-NFR-016, C001-TC-100)

The opt-in evaluation suite runs each scenario 3 times through the `oxigent` binary (the
**runtime** side) and 3 times through Claude Code CLI 2.1.332 (the **oracle** side), with the same
pinned model and a fresh repository copy per run, and applies the 2-of-3 majority rule per side.
The 20 counted scenarios (ev01 to ev20, `60-test-plan.md` §9) are C001-T-109 and C001-T-110;
`ev00-selftest` tests the runner and is not counted.

Run: `eval/run.sh <scenario> ...` (or `--all`, `--dry-run`) on an operator machine, or the manual
[`eval`](../.github/workflows/eval.yml) workflow. `--runs 1` makes a format run, one run per side
to catch format errors (C001-T-109 and C001-T-110 step 4): it records completion per run, no
majority, and enters no metric.

## A scenario

A directory `eval/scenarios/<id>/` with:

| Entry | Meaning |
|---|---|
| `scenario.json` | The fields below |
| `repo/` or `repo.bundle` | The repository snapshot: a directory, copied fresh for each run, or a git bundle when history matters, cloned fresh for each run (no embedded `.git`) |
| the check script | Named by `check`; see "Completion check" |
| `proof/` | For a check that compares model-written text: the solved variants and the wrong answers of the proof rule |

`scenario.json` fields:

| Field | Meaning |
|---|---|
| `id`, `title` | The scenario |
| `counted` | `false` for the self-test; counted scenarios enter the C001-NFR-016 metric |
| `model` | The pinned model, the same on both sides |
| `prompt` | The one-shot prompt |
| `check` | The completion check script, relative to the scenario directory |
| `settings` | Optional settings object written as each side's user settings (runtime: `<home>/.oxigent/settings.json`; oracle: `<CLAUDE_CONFIG_DIR>/settings.json`), for example `{"autoCompactWindow": 100000}` |
| `allow_rules` | Optional allow rules, written under `permissions.allow` of those settings |
| `expected_tokens` | Input and output tokens of one run per side, `{"runtime": {"input", "output"}, "oracle": {...}}`, used by the cost estimate. **Seeded with 100 000 input and 8 000 output tokens per side** (the default of the oracle driver format); **after the scenario's first run, the runner replaces them with the measured counts** (the larger of the two sides) and sets `expected_tokens_measured` (CR-81) |

## Runs

- **Runtime:** `oxigent "<prompt>" --output-format jsonl --permission-mode bypassPermissions
  --allow-bypass-permissions -m <model> --cwd <copy>`, with a temporary home and standard input
  closed.
- **Oracle:** `claude -p "<prompt>" --model <model> --output-format stream-json --verbose
  --dangerously-skip-permissions`, the equivalent setting, in the copy, with the isolated setup of
  C001-T-096: an empty `CLAUDE_CONFIG_DIR` and a temporary home per run,
  `DISABLE_AUTOUPDATER=1`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`. The runner checks the
  version 2.1.332 before the first run and records it.
- **Cost:** before each run, the estimate and the shared $80 ceiling of `oracle/budget.py`; after
  it, the ledger row (`oracle/spend-ledger.md`, runner `eval`) with the side's reported cost. A run
  that would pass the ceiling stops the suite: the report is partial and lists the runs not done.

## Completion check

`python <check> <side> <transcript> <copy>`: `<side>` is `runtime` or `oracle`, `<transcript>`
the path of that run's transcript (empty when none was written), `<copy>` the run's repository
copy. Exit status 0 means the task was completed. A check that needs compaction looks for its
side's compact-boundary record:

| Side | Transcript | Compact-boundary record |
|---|---|---|
| runtime | `<home>/.oxigent/projects/<key>/sessions/<id>.jsonl` (C001-IF-009) | a record with `"kind": "compaction"` |
| oracle | `<CLAUDE_CONFIG_DIR>/projects/<project>/<session>.jsonl` | an entry with `"type": "system"` and `"subtype": "compact_boundary"`; this form is what the runner matches. The self-test's first run (eval run 48063277621, 2026-12-08, Claude Code 2.1.332) confirmed the transcript's location; the form is confirmed by the format run of ev13 and ev14 (eval run 48207305689, 2026-12-09, Claude Code 2.1.332): both oracle transcripts hold this entry, and both runtime transcripts a `compaction` record |

The report records, per run, whether a compact boundary occurred, apart from completion (SW-C-12).

## Normalisation rules (SW-C-14)

A check that compares text the model wrote uses `eval/lib/normalize.py`:

- line endings to LF, trailing white space of each line removed, outer blank lines removed;
- letter case folded only where the scenario accepts any case (`case=True`);
- number formats unified where the scenario allows it (`numbers=True`): thousands separators
  removed, trailing zero decimals dropped.

## Proof rule (SW-C-14, CR-79)

Each check that compares model-written text (`"text_check": true` in `scenario.json`) is proven on
**at least 3 solved variants, each in a different accepted form, and at least 1 wrong answer**; any
other check on at least 1 solved variant. They are kept beside the check as `proof/solved-<n>/` and
`proof/wrong-<n>/`.

A variant is built as a fresh copy of the snapshot with the variant's files laid over it; a file
`_apply.sh` in the variant is then run with bash in the copy (for changes that files cannot
express, such as a `git mv`), and `_transcript.<side>.jsonl` is the transcript the check receives
for that side (the compaction checks).

`eval/check-selftest.sh [<scenario> ...]` (`eval/selftest.py`, no API call) proves every check: the
unsolved snapshot fails for both sides, each solved variant passes, each wrong answer fails, and a
scenario's `pattern_check.py`, where it has one (ev13's design rule), passes. Run it from a fresh
checkout, so bundles and line endings are the committed ones. The harness tests
(`eval/tests/test_eval.py`) run it for every scenario.

Scenarios whose snapshot is large or generated keep their deterministic generator beside the check
(`make_*.py`, a fixed seed); the committed snapshot is what runs and what the checks read.

## Checks stricter than `60-test-plan.md` §9 (cnd-0057)

Decided under P-01's standing approval; each is at least as strict as §9 and keeps the scenario's
intent:

- ev13: summary.txt also holds none of the decoys, so a summary that copies every code fails.
- ev14, ev15: every public function of the snapshot must still be there; ev15 also builds.
- ev18: tests/run.sh keeps the snapshot's bytes, like the protected files of ev02 and ev07.
- ev10: answer.txt names the year 2015 and no other year.
- ev05, ev13, ev14, ev16, ev17, ev19: the snapshot comes from a seeded `make_*.py` kept beside the
  check; the committed snapshot is what runs.

## Credential (cnd-0058)

Both sides authenticate with `ANTHROPIC_API_KEY` only (the repository secret of that name in the
`eval` and `oracle` workflows), never with a Claude subscription. The runners remove
`ANTHROPIC_AUTH_TOKEN` and `CLAUDE_CODE_OAUTH_TOKEN` from each side's environment and give it a
temporary home and, for Claude Code, an empty `CLAUDE_CONFIG_DIR`, so no stored login is found. A
Claude Code run whose init message reports another `apiKeySource` than `ANTHROPIC_API_KEY` stops
the suite with a partial report (the oracle runner also accepts `apiKeyHelper`, whose helper in
C001-TS-02016 prints the same key).

## Repositories with history (SW-C-16, SW-C-17)

A repository that needs history is a git bundle `repo.bundle`, marked `binary` by `.gitattributes`,
made with a fixed author, committer and dates (`eval/lib/repo.py`, `BUNDLE_ENV`). Expected hashes
are derived from the fresh copy of each run, never stored from a checkout. Files under `eval/` are
LF on every platform.

## Report

`target/eval-reports/eval-<stamp>.json`: per run the completion, the exit status, the compact
boundary, the tokens and the cost; the majority per side; the C001-NFR-016 metric (the share of
the oracle's completed counted scenarios that the runtime also completes); the Claude Code
version; the prompt and description version (the last commit of `crates/oxigent-core/prompts` and
`crates/oxigent-tools/src/descriptions`); the operator platform; the spend; `partial`, `stopped_by`
and `not_done` when the ceiling stopped the run.
