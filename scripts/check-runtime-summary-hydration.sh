#!/usr/bin/env bash
set -euo pipefail

ROOT="/workspace/web/out"

required_files=(
  "$ROOT/index.html"
  "$ROOT/services.html"
  "$ROOT/console.html"
)

for file in "${required_files[@]}"; do
  if [[ ! -f "$file" ]]; then
    echo "missing exported page: $file" >&2
    exit 1
  fi
done

grep -q 'Hydrating platform summary from the formal API.' "$ROOT/index.html"
grep -q 'Hydrating platform summary from the formal API.' "$ROOT/services.html"
grep -q 'Hydrating platform summary from the formal API.' "$ROOT/console.html"

grep -q 'summary' "$ROOT/index.html"
grep -q 'loading' "$ROOT/index.html"
grep -q '>Loading<' "$ROOT/services.html"
grep -q 'Operations console · loading' "$ROOT/console.html"

if grep -q '0 managed gateway configs' "$ROOT/index.html"; then
  echo "home export is still reporting zero gateway configs instead of a hydration shell" >&2
  exit 1
fi

echo "runtime summary hydration export check ok"
