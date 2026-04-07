#!/usr/bin/env bash
set -euo pipefail

ROOT="/workspace/research/internet-exposure-governance"
TRACKER="$ROOT/15-first-wave-tracker.md"
EVIDENCE="$ROOT/40-evidence-log.md"
CONTRADICTIONS="$ROOT/17-contradiction-log.md"
SCORECARD="$ROOT/45-decision-scorecard.md"

prepared_count="$(grep -c '| .* | .* | .* | .* | prepared |' "$TRACKER" || true)"
open_count="$(grep -c '| .* | .* | .* | .* | open |' "$TRACKER" || true)"
evidence_count="$(grep -c '^| 20' "$EVIDENCE" || true)"
contradiction_count="$(grep -c '^| 20' "$CONTRADICTIONS" || true)"

echo "== Research Status =="
echo
echo "[first wave]"
echo "prepared slots: ${prepared_count}"
echo "open slots: ${open_count}"
echo
echo "[evidence]"
echo "evidence lines: ${evidence_count}"
echo "contradiction lines: ${contradiction_count}"
echo
echo "[scorecard]"
awk '
  BEGIN { print "conclusion | score" }
  /^\| / && $0 !~ /---/ && $0 !~ /Conclusion/ {
    n=split($0, parts, "|");
    if (n >= 4) {
      gsub(/^ +| +$/, "", parts[2]);
      gsub(/^ +| +$/, "", parts[3]);
      if (parts[2] != "") {
        print parts[2] " | " parts[3]
      }
    }
  }
' "$SCORECARD"
