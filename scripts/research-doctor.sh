#!/usr/bin/env bash
set -euo pipefail

echo "== Research Doctor =="
echo

/workspace/scripts/check-research-workspace.sh internet-exposure-governance
echo
/workspace/scripts/check-evidence-log.sh
echo
/workspace/scripts/research-status.sh
echo
/workspace/scripts/research-focus.sh
