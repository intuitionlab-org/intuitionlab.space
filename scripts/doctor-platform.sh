#!/usr/bin/env bash
set -euo pipefail

cd /workspace

echo "== Platform Doctor =="
echo

echo "[rust]"
rustc --version
cargo --version
echo

echo "[node]"
node -v
npm -v
echo

echo "[workspace]"
if [[ -d node_modules ]]; then
  echo "node_modules: present"
else
  echo "node_modules: missing"
fi

if [[ -x target/debug/intuitionlab-http ]]; then
  echo "http binary: present"
else
  echo "http binary: missing"
  echo "hint: npm run build:api:lowmem"
fi

if [[ -d web/out ]]; then
  echo "web export: present"
else
  echo "web export: missing"
fi
echo

echo "[desktop prerequisites]"
if ./scripts/check-desktop-prereqs.sh >/tmp/desktop-prereqs.out 2>&1; then
  cat /tmp/desktop-prereqs.out
else
  cat /tmp/desktop-prereqs.out
fi
echo

echo "[env hints]"
echo "api runtime: HOST PORT DATA_DIR RUST_LOG"
echo "web runtime: API_BASE_URL NEXT_PUBLIC_API_BASE_URL"
