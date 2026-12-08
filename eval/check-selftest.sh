#!/usr/bin/env bash
# Check self-test of the evaluation scenarios (C001-T-109, C001-T-110): eval/check-selftest.sh [<scenario> ...]
# Each check fails its unsolved snapshot, passes its solved variants and fails its wrong answers
# (eval/FORMAT.md, "Proof rule"). No API call. Run it from a fresh checkout of the repository.
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 eval/selftest.py "$@"
