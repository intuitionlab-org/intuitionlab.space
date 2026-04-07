#!/usr/bin/env bash
set -euo pipefail

cd /workspace

cargo check -p intuitionlab-core -p intuitionlab-api -p intuitionlab-http -p intuitionlab-ffi
npm run lint:web
npm run build:web

echo "platform checks ok"
