#!/usr/bin/env bash
set -euo pipefail

ROOT="/workspace"
API_PID=""
WEB_PID=""

if [[ -f "$ROOT/.env" ]]; then
  set -a
  # shellcheck disable=SC1091
  source "$ROOT/.env"
  set +a
fi

HOST="${HOST:-127.0.0.1}"
PORT="${PORT:-8080}"
DATA_DIR="${DATA_DIR:-./data}"
RUST_LOG="${RUST_LOG:-info}"

if [[ "$HOST" == "0.0.0.0" ]]; then
  API_BROWSER_HOST="127.0.0.1"
else
  API_BROWSER_HOST="$HOST"
fi

API_BASE_URL="${API_BASE_URL:-http://${API_BROWSER_HOST}:${PORT}}"
NEXT_PUBLIC_API_BASE_URL="${NEXT_PUBLIC_API_BASE_URL:-$API_BASE_URL}"

cleanup() {
  if [[ -n "$WEB_PID" ]]; then
    kill "$WEB_PID" >/dev/null 2>&1 || true
    wait "$WEB_PID" 2>/dev/null || true
  fi
  if [[ -n "$API_PID" ]]; then
    kill "$API_PID" >/dev/null 2>&1 || true
    wait "$API_PID" 2>/dev/null || true
  fi
}

trap cleanup EXIT INT TERM

cd "$ROOT"

HOST="$HOST" PORT="$PORT" DATA_DIR="$DATA_DIR" RUST_LOG="$RUST_LOG" cargo run -p intuitionlab-http &
API_PID=$!

API_BASE_URL="$API_BASE_URL" NEXT_PUBLIC_API_BASE_URL="$NEXT_PUBLIC_API_BASE_URL" npm run dev:web &
WEB_PID=$!

wait -n "$API_PID" "$WEB_PID"
