#!/usr/bin/env bash
set -euo pipefail

# NOTE(owner): deploys need the release tag checked out.
echo "deploying $(git describe --tags)"
