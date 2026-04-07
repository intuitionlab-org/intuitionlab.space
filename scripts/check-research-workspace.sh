#!/usr/bin/env bash
set -euo pipefail

TOPIC="${1:-internet-exposure-governance}"
ROOT="/workspace/research/${TOPIC}"

required_files=(
  "$ROOT/README.md"
  "$ROOT/00-problem-hypotheses.md"
  "$ROOT/10-target-personas.md"
  "$ROOT/20-interviews/TEMPLATE.md"
  "$ROOT/30-alternatives/comparison-matrix.md"
  "$ROOT/40-evidence-log.md"
  "$ROOT/50-synthesis.md"
)

for file in "${required_files[@]}"; do
  if [[ ! -f "$file" ]]; then
    echo "missing research workspace file: $file" >&2
    exit 1
  fi
done

echo "research workspace ok for ${TOPIC}"
