#!/usr/bin/env bash
set -euo pipefail

EVIDENCE="/workspace/research/internet-exposure-governance/40-evidence-log.md"

if grep -Eq 'MOCK-|mock seed|demonstration' "$EVIDENCE"; then
  echo "evidence log appears to reference mock or demonstration content" >&2
  exit 1
fi

echo "evidence log contamination check ok"
