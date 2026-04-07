#!/usr/bin/env bash
set -euo pipefail

ROOT="/workspace/research/internet-exposure-governance"
SCORECARD="$ROOT/45-decision-scorecard.md"
TRACKER="$ROOT/15-first-wave-tracker.md"

echo "== Research Focus =="
echo

mapfile -t weakest < <(awk '
  /^\| / && $0 !~ /---/ && $0 !~ /Conclusion/ {
    n=split($0, parts, "|");
    if (n >= 4) {
      gsub(/^ +| +$/, "", parts[2]);
      gsub(/^ +| +$/, "", parts[3]);
      if (parts[2] != "") {
        print parts[3] "\t" parts[2]
      }
    }
  }
' "$SCORECARD" | sort -n | head -n 3)

echo "[weakest conclusions]"
for row in "${weakest[@]}"; do
  score="${row%%$'\t'*}"
  conclusion="${row#*$'\t'}"
  echo "- (${score}) ${conclusion}"
done
echo

echo "[suggested prepared slots]"
grep '| .* | .* | .* | .* | prepared |' "$TRACKER" | head -n 5 || echo "none"
echo
echo "[heuristic guidance]"
echo "- governance object / entry-type hypotheses: prioritize platform-owner slots"
echo "- method-family hypothesis: prioritize security-governance slots"
echo "- buying-center / purpose hypotheses: prioritize service-owner slot"
