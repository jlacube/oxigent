#!/usr/bin/env bash
# Opt-in evaluation suite (C001-T-097): eval/run.sh <scenario> ... | --all | --dry-run ...
# Needs the release `oxigent` binary (cargo build --release -p oxigent-cli), Claude Code 2.1.332 on
# PATH and ANTHROPIC_API_KEY in the environment (never printed).
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 eval/runner.py "$@"
