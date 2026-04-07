#!/usr/bin/env bash
set -euo pipefail

NOTE_PATH="${1:-}"

if [[ -z "$NOTE_PATH" ]]; then
  echo "usage: $0 <path-to-interview-note>" >&2
  exit 1
fi

if [[ ! -f "$NOTE_PATH" ]]; then
  echo "missing interview note: $NOTE_PATH" >&2
  exit 1
fi

required_headers=(
  "## Metadata"
  "## Real Example Discussed"
  "## Workflow Reconstruction"
  "## Pain Points"
  "## Existing Tool Stack"
  "## Strong Evidence"
  "## Weak Signals / Open Questions"
  "## Preliminary Interpretation"
)

for header in "${required_headers[@]}"; do
  if ! grep -Fq "$header" "$NOTE_PATH"; then
    echo "missing required section '$header' in $NOTE_PATH" >&2
    exit 1
  fi
done

echo "interview note structure ok: $NOTE_PATH"
