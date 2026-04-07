#!/usr/bin/env bash
set -euo pipefail

TOPIC="${1:-internet-exposure-governance}"
SLUG="${2:-}"
ROOT="/workspace/research/${TOPIC}"
TEMPLATE="${ROOT}/20-interviews/TEMPLATE.md"

if [[ -z "$SLUG" ]]; then
  echo "usage: $0 <topic> <slug>" >&2
  echo "example: $0 internet-exposure-governance platform-owner-a" >&2
  exit 1
fi

if [[ ! -f "$TEMPLATE" ]]; then
  echo "missing template: $TEMPLATE" >&2
  exit 1
fi

mkdir -p "${ROOT}/20-interviews"
DATE_PREFIX="$(date +%F)"
TARGET="${ROOT}/20-interviews/${DATE_PREFIX}-${SLUG}.md"

if [[ -e "$TARGET" ]]; then
  echo "research note already exists: $TARGET" >&2
  exit 1
fi

cp "$TEMPLATE" "$TARGET"
echo "created research note: $TARGET"
