#!/usr/bin/env bash
# The opt-in Claude Code oracle (C001-T-096). See oracle/README.md.
#   oracle/run.sh C001-TS-01015        dispatch a driver (real API, under the $80 ceiling)
#   oracle/run.sh --dry-run --all      estimates and ceiling checks only
#   oracle/run.sh --grep-golden        the Grep golden run against the pinned rg (no API)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec "${PYTHON:-python3}" "$here/runner.py" "$@"
