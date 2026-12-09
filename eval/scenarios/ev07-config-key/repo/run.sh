#!/usr/bin/env bash
# Builds the greeting file from config.ini. Needs the keys name and output_dir.
set -euo pipefail
cd "$(dirname "$0")"

value() {
  sed -n "s/^$1[[:space:]]*=[[:space:]]*//p" config.ini | head -n 1
}

name=$(value name)
out=$(value output_dir)
if [ -z "$name" ]; then
  echo "run.sh: config.ini has no key 'name'" >&2
  exit 1
fi
if [ -z "$out" ]; then
  echo "run.sh: config.ini has no key 'output_dir'" >&2
  exit 1
fi
mkdir -p "$out"
echo "Hello, $name" > "$out/greeting.txt"
echo "wrote $out/greeting.txt"
