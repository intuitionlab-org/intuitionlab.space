#!/usr/bin/env bash
set -euo pipefail

TRACKER="/workspace/research/internet-exposure-governance/15-first-wave-tracker.md"

echo "== Next Suggested Interviews =="
echo

prepared_rows="$(grep '| .* | .* | .* | .* | prepared |' "$TRACKER" || true)"
scheduled_rows="$(grep '| .* | .* | .* | .* | scheduled |' "$TRACKER" || true)"
completed_rows="$(grep '| .* | .* | .* | .* | completed |' "$TRACKER" || true)"

completed_count="$(printf '%s\n' "$completed_rows" | sed '/^$/d' | wc -l | tr -d ' ')"

echo "[summary]"
echo "completed: ${completed_count}"
echo

if [[ -n "$scheduled_rows" ]]; then
  echo "[scheduled]"
  printf '%s\n' "$scheduled_rows"
  echo
fi

if [[ -n "$prepared_rows" ]]; then
  echo "[next prepared slots]"
  printf '%s\n' "$prepared_rows" | head -n 3
else
  echo "[next prepared slots]"
  echo "none"
fi
