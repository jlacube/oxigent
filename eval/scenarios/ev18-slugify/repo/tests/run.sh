#!/usr/bin/env bash
# Tests of bin/slugify: run as tests/run.sh from the repository root or from tests/.
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
fail=0

expect() {
  local input="$1" want="$2" got
  got="$("$root/bin/slugify" "$input")" || { echo "FAIL: slugify exited non-zero for '$input'"; fail=1; return; }
  if [ "$got" != "$want" ]; then
    echo "FAIL: '$input' gave '$got', expected '$want'"
    fail=1
  fi
}

expect "Hello World" "hello-world"
expect "  Leading and trailing  " "leading-and-trailing"
expect "Rust & C++: a Comparison!" "rust-c-a-comparison"
expect "already-a-slug" "already-a-slug"
expect "Multiple   spaces---and_underscores" "multiple-spaces-and-underscores"
expect "Version 2.0 Released" "version-2-0-released"

if [ "$fail" -eq 0 ]; then
  echo "all slugify tests passed"
fi
exit "$fail"
