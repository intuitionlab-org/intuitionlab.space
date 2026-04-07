#!/usr/bin/env bash
set -euo pipefail

ROOT="/workspace/research/internet-exposure-governance"
TRACKER="$ROOT/15-first-wave-tracker.md"
SLOT="${1:-}"

if [[ -z "$SLOT" ]]; then
  SLOT="$(awk -F'|' '
    /^\| [0-9]+ / {
      gsub(/^ +| +$/, "", $2);
      gsub(/^ +| +$/, "", $6);
      if ($6 == "prepared") {
        print $2;
        exit;
      }
    }
  ' "$TRACKER")"
fi

if [[ -z "$SLOT" ]]; then
  echo "no prepared slot found" >&2
  exit 1
fi

row_data="$(awk -F'|' -v slot="$SLOT" '
  /^\| [0-9]+ / {
    for (i = 1; i <= NF; i++) {
      gsub(/^ +| +$/, "", $i);
    }
    if ($2 == slot) {
      printf "%s\t%s\t%s\t%s\n", $3, $4, $6, $7;
      exit;
    }
  }
' "$TRACKER")"

if [[ -z "$row_data" ]]; then
  echo "slot not found: $SLOT" >&2
  exit 1
fi

persona="${row_data%%$'\t'*}"
remainder="${row_data#*$'\t'}"
case_type="${remainder%%$'\t'*}"
remainder="${remainder#*$'\t'}"
status="${remainder%%$'\t'*}"
note_ref="${remainder#*$'\t'}"
note_path="${ROOT}/${note_ref//\`/}"

pack_path="$ROOT/20-interviews/platform-owner-pack.zh.md"
case "$persona" in
  "Platform / infrastructure owner") pack_path="$ROOT/20-interviews/platform-owner-pack.zh.md" ;;
  "Security governance / secops") pack_path="$ROOT/20-interviews/security-governance-pack.zh.md" ;;
  "Public service owner") pack_path="$ROOT/20-interviews/service-owner-pack.zh.md" ;;
esac

echo "== Research Packet =="
echo
echo "slot: ${SLOT}"
echo "persona: ${persona}"
echo "case: ${case_type}"
echo "status: ${status}"
echo
echo "[open these files]"
echo "- brief: ${ROOT}/04-field-brief.zh.md"
echo "- tracker: ${TRACKER}"
echo "- note: ${note_path}"
echo "- role pack: ${pack_path}"
echo "- recruiting checklist: ${ROOT}/12-recruiting-checklist.md"
echo "- post-interview checklist: ${ROOT}/16-post-interview-analysis-checklist.md"
echo
echo "[after the interview]"
echo "- npm run research:check:note -- ${note_path}"
echo "- update ${ROOT}/40-evidence-log.md"
echo "- update ${ROOT}/17-contradiction-log.md if needed"
echo "- update ${ROOT}/15-first-wave-tracker.md"
