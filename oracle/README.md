# Opt-in Claude Code oracle

The differential harness of C001-DEC-003 (C001-T-096; C001-TC-099, C001-DOD-013). It runs each
`@oracle` scenario through the SDK and through Claude Code CLI **2.1.332** with the same model, a
real API key and the same fixture repository, and records the outcome in
[`docs/parity-notes.md`](../docs/parity-notes.md) as a **match**, a **parity note** or
**precondition not reached**. It never runs in the default CI, and no crate depends on Claude Code
(C001-CON-01).

## Running

| Command | What it does |
|---|---|
| `oracle/run.sh C001-TS-01015` | Dispatches one driver (real API) |
| `oracle/run.sh --all` | Every driver under `oracle/drivers/` |
| `oracle/run.sh --dry-run --all` | Estimates and ceiling checks only; nothing is dispatched |
| `oracle/run.sh --grep-golden` | The Grep golden run against the pinned `rg` (no API) |
| `python3 -m unittest discover -s oracle/tests -v` | Self-tests of the harness (no API) |

Or dispatch the [`oracle`](../.github/workflows/oracle.yml) workflow with the same arguments; it
installs the pinned Claude Code and `rg` and reads the key from the `ANTHROPIC_API_KEY` secret.
Locally the runner needs `cargo build --release -p oxigent-cli` and `cargo build --release -p
oxigent-it --example oracle_sdk_side`, `rg` 14.1.1 for the Grep golden run, Claude Code 2.1.332 on `PATH` (or `--claude`), and `ANTHROPIC_API_KEY` in the
environment of the run. The runner never prints the key.

## Spend ceiling

Both sides bill the key. Every C001-M-07 real-API run (this harness and the `eval` runner of
C001-T-097, C001-T-109 to C001-T-112) shares one ceiling of **80 USD**:

1. Before each dispatch of each side, the runner estimates its cost from the driver's expected
   token counts and the pinned model's prices in `crates/oxigent-model/data/model-table.json`.
2. It dispatches only while the recorded spend plus the estimate stays within the ceiling.
3. After the dispatch it appends the cost the side reported (`total_cost_usd` of its result, else
   the gateway's token counts at the table prices) to [`spend-ledger.md`](spend-ledger.md).
4. When the ceiling stops a run, it writes a partial report: the outcomes so far, the scenarios
   not run and the spend.

## Isolation

- **Oracle side** (SW-C-03): an empty `CLAUDE_CONFIG_DIR` and a temporary home per run,
  `DISABLE_AUTOUPDATER=1`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, `--strict-mcp-config` with
  only the approval probe. The runner stops before the first dispatch unless `claude --version`
  prints 2.1.332, and records the version and these settings in the report.
- **Gateway** (`gateway.py`; SW-C-05, SW-C-06): each side reaches the API through a local gateway
  that forwards and records every request and response. Header values are redacted and a
  credential header is recorded as a `sha256:` fingerprint, so a driver can tell which credential
  a side sent while no secret enters a file (C001-NFR-003). The canned mode answers from a script
  without forwarding, for drivers that run with a dummy key.
- **Approval probe** (SW-C-05): on the oracle side, `approval_probe.py`, an MCP server used as
  Claude Code's permission-prompt tool; on the SDK side, the permission callback of
  `sdk_side.rs`. Both log `{"side", "tool_name", "input", "decision"}` and answer as the driver
  says.

## Driver format

One JSON file per scenario, `oracle/drivers/<scenario>.json`:

| Field | Meaning |
|---|---|
| `scenario`, `title` | The `@oracle` scenario |
| `model` | The pinned model, the same on both sides (an ID or an alias of the model table) |
| `fixture` | A directory under `oracle/fixtures/`, copied fresh for each side and attempt; `null` for an empty directory |
| `prompt` | The prompt both sides run |
| `sdk` | Extra request fields of the SDK side: `allowed_tools`, `max_turns` |
| `sdk_env`, `oracle_env` | Environment variables set on one side only |
| `oracle_args` | Extra Claude Code arguments |
| `env_remove` | Environment variables removed on both sides (for example `ANTHROPIC_API_KEY` and `ANTHROPIC_AUTH_TOKEN` for a key-helper scenario) |
| `setup` | Optional per-side setup hook under `oracle/`, run as `python <hook> <side> <copy>` on the fresh copy before the invocation; it also checks what it set (for example modification times) |
| `gateway` | `forward` (real API) or `canned`; a canned driver gives `canned_script: {"sdk": [...], "oracle": [...]}` and runs with a dummy key |
| `max_tokens_cap` | Optional positive number (forwarding only; D-054). The gateway then runs in its **rewrite mode** for both sides: every `POST /v1/messages` body gets `max_tokens` set to the cap (a lower value too) and loses its top-level `thinking` field, whatever its type; other fields and endpoints (`count_tokens` included) are unchanged, and the record holds the received and forwarded values. After each side, the runner checks that every model request was forwarded with the cap and without `thinking`; a miss is a **harness failure**: the run stops, no outcome is recorded, and the driver runs again once the fault is fixed (CR-93). Never set a cap through one side's environment |
| `required_stop_reason` | Optional stop reason the side's **prompt request** must reach: the last model request whose last user message is the driver's `prompt`. Other requests do not count. A side whose prompt request is missing, answered with an HTTP error or with another stop reason gives "precondition not reached" with its gateway record (CR-130, CR-93) |
| `needed_tool_call` | The tool call the scenario needs, `{"name", "input_contains"}`, or `null`. The runner checks each side's transcript for it and retries that side up to `retries` times (default 2); still missing, the outcome is "precondition not reached", neither a match nor a defect, recorded in the parity notes with the transcripts |
| `decisions` | The approval probe's answers: tool name to `allow` or `deny`, `*` as the default |
| `compare` | The result fields compared (default `subtype`, `terminal_reason`, `stop_reason`) |
| `expected_tokens` | Expected input and output tokens of one dispatch per side, used by the estimate. **A new driver is seeded with 100 000 input and 8 000 output tokens per side**, deliberately high so that the estimate errs towards stopping. **After the driver's first real dispatch, the runner replaces it with the measured counts** (the larger side's input and output tokens) and sets `expected_tokens_measured`; the report records the change |
| `blocked_by` | A defect that keeps the driver from being dispatched (a dry run still estimates it) |

After each side, the runner applies its checks in this order: the forwarding checks of the rewrite
mode (harness failure on a miss), the needed tool call (retries, then "precondition not reached"),
the prompt request's required stop reason ("precondition not reached" on a miss), and then the
outcome comparison.
| `notes` | Free text: parts of the scenario's Then that a reviewer checks in the transcripts |

The run directory of each dispatch (`target/oracle-reports/run-*/`) keeps each side's transcript
(`stdout.jsonl`), gateway record, probe log and standard error, for the parity notes.

## Grep golden run

`grep_golden/cases.json` states the `rg` command line of each case (output mode, glob and type
options, and the `--hidden`, `--no-ignore-dot`, `--no-require-git` and `--glob '!.git'` settings
that match C001-ADR-006) and pins the `rg` version (14.1.1). `grep_golden/golden.py` builds the
`search-tree` fixture fresh, runs each case through the `oxigent` binary (a scripted Grep call
through the canned gateway) and through `rg`, normalises the paths (separator `/`, relative to the
tree root), compares the outputs as sorted sets and lists every difference.
