#!/usr/bin/env bash
# Builds the site into out/.
set -euo pipefail

build() {
  mkdir -p out
  cp -r site/. out/
  echo "built into out/"
}

case "${1:-build}" in
  build) build ;;
  *) echo "usage: build.sh [build]" >&2; exit 2 ;;
esac
