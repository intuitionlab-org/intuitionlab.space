#!/usr/bin/env bash
set -euo pipefail

TRACKER="${TRACKER_PATH:-/workspace/research/internet-exposure-governance/15-first-wave-tracker.md}"
SLOT="${1:-}"
CANDIDATE="${2:-}"

if [[ -z "$SLOT" || -z "$CANDIDATE" ]]; then
  echo "usage: $0 <slot> <candidate>" >&2
  exit 1
fi

python3 - "$TRACKER" "$SLOT" "$CANDIDATE" <<'PY'
from pathlib import Path
import sys

tracker = Path(sys.argv[1])
slot = sys.argv[2]
candidate = sys.argv[3]

lines = tracker.read_text().splitlines()
updated = False
for i, line in enumerate(lines):
    if line.startswith(f"| {slot} |"):
        parts = line.split("|")
        if len(parts) < 9:
            raise SystemExit(f"unexpected tracker row format: {line}")
        parts[4] = f" {candidate} "
        parts[5] = " scheduled "
        lines[i] = "|".join(parts)
        updated = True
        break

if not updated:
    raise SystemExit(f"slot not found: {slot}")

tracker.write_text("\n".join(lines) + "\n")
PY

echo "scheduled slot ${SLOT} for candidate: ${CANDIDATE}"
