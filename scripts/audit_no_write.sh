#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

PATTERN='std::fs::write|std::fs::create_dir|std::fs::create_dir_all|File::create|OpenOptions::new\(\)'

if rg -n "$PATTERN" crates; then
  echo "readonly audit failed: detected potential write APIs"
  exit 1
fi

echo "readonly audit passed"
