#!/usr/bin/env bash
set -euo pipefail

ROOT="/workspace/research/internet-exposure-governance"
TRACKER="$ROOT/15-first-wave-tracker.md"
EVIDENCE="$ROOT/40-evidence-log.md"
CONTRADICTIONS="$ROOT/17-contradiction-log.md"
SCORECARD="$ROOT/45-decision-scorecard.md"
SYNTHESIS="$ROOT/50-synthesis.md"

prepared_count="$(grep -c '| .* | .* | .* | .* | prepared |' "$TRACKER" || true)"
scheduled_count="$(grep -c '| .* | .* | .* | .* | scheduled |' "$TRACKER" || true)"
completed_count="$(grep -c '| .* | .* | .* | .* | completed |' "$TRACKER" || true)"
evidence_count="$(grep -c '^| 20' "$EVIDENCE" || true)"
contradiction_count="$(grep -c '^| 20' "$CONTRADICTIONS" || true)"

echo "# Current Research Report"
echo
echo "## Snapshot"
echo
echo "- prepared slots: ${prepared_count}"
echo "- scheduled slots: ${scheduled_count}"
echo "- completed slots: ${completed_count}"
echo "- evidence lines: ${evidence_count}"
echo "- contradiction lines: ${contradiction_count}"
echo
echo "## Lowest-Scored Conclusions"
echo
awk '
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
' "$SCORECARD" | sort -n | head -n 3 | awk -F'\t' '{print "- (" $1 ") " $2}'
echo
echo "## Current Direction"
echo
awk '
  /## Current Direction/ {capture=1; next}
  /^## / && capture {exit}
  capture && NF {print}
' "$SYNTHESIS"
echo
echo "## Next Suggested Slots"
echo
grep '| .* | .* | .* | .* | prepared |' "$TRACKER" | head -n 3 || true
