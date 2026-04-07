#!/usr/bin/env bash
set -euo pipefail

PORT="${PORT:-8091}"
ROOT="/workspace"
BIN="$ROOT/target/debug/intuitionlab-http"
DATA_DIR="$ROOT/.tmp/smoke-data-${PORT}"
LOG_FILE="/tmp/intuitionlab-smoke.log"
BASE_URL="${SMOKE_BASE_URL:-http://127.0.0.1:${PORT}}"

cleanup() {
  if [[ -n "${SERVER_PID:-}" ]]; then
    kill "$SERVER_PID" >/dev/null 2>&1 || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
}

trap cleanup EXIT

cd "$ROOT"
mkdir -p "$ROOT/.tmp"
rm -rf "$DATA_DIR"

if [[ "${SMOKE_SKIP_BUILD:-0}" != "1" || ! -x "$BIN" ]]; then
  if [[ -z "${SMOKE_BASE_URL:-}" ]]; then
    CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" \
    CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}" \
    cargo build -p intuitionlab-http >/dev/null
  fi
fi

if [[ -z "${SMOKE_BASE_URL:-}" ]]; then
  pkill -f '/workspace/target/debug/intuitionlab-http' >/dev/null 2>&1 || true

  HOST="127.0.0.1" PORT="$PORT" DATA_DIR="$DATA_DIR" "$BIN" >"$LOG_FILE" 2>&1 &
  SERVER_PID=$!
fi

for _ in $(seq 1 60); do
  if curl -fsS "${BASE_URL}/api/health" >/dev/null 2>&1; then
    break
  fi
  if [[ -n "${SERVER_PID:-}" ]] && ! kill -0 "$SERVER_PID" >/dev/null 2>&1; then
    echo "server failed to start" >&2
    cat "$LOG_FILE" >&2 || true
    exit 1
  fi
  sleep 1
done

curl -fsS "${BASE_URL}/api/health" | grep -q '"status":"ok"'
curl -fsS "${BASE_URL}/api/insights?page=1&per_page=1&sort_by=date&sort_dir=desc" | grep -q '"query":{"page":1,"per_page":1,"sort_by":"date","sort_dir":"desc"}'
curl -fsS "${BASE_URL}/api/insights?page=1&per_page=1&sort_by=date&sort_dir=desc" | grep -q '"title":"蜜罐流量中的异常模式识别"'
curl -fsS "${BASE_URL}/api/examples/chart-option" | grep -q '示例折线图'

INVALID_INSIGHTS_QUERY_CODE="$(curl -sS -o /tmp/insights-invalid-query.out -w '%{http_code}' \
  "${BASE_URL}/api/insights?per_page=0")"

if [[ "$INVALID_INSIGHTS_QUERY_CODE" == "200" ]]; then
  echo "invalid insights query should fail" >&2
  cat /tmp/insights-invalid-query.out >&2
  exit 1
fi

grep -q '"code":"validation"' /tmp/insights-invalid-query.out

curl -fsS -X POST "${BASE_URL}/api/acg/upstreams" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke origin","slug":"smoke-origin","base_url":"https://api.example.com","zone":"partner"}' \
  | grep -q '"slug":"smoke-origin"'

curl -fsS -X PUT "${BASE_URL}/api/acg/upstreams/smoke-origin" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke origin v2","base_url":"https://api-v2.example.com","zone":"public_cloud"}' \
  | grep -q '"name":"smoke origin v2"'

curl -fsS "${BASE_URL}/api/acg/upstreams" | grep -q '"slug":"smoke-origin"'
curl -fsS "${BASE_URL}/api/acg/upstreams" | grep -q '"zone":"public_cloud"'

curl -fsS -X POST "${BASE_URL}/api/acg/upstreams" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke internal origin","slug":"smoke-internal-origin","base_url":"https://admin.internal","zone":"internal"}' \
  | grep -q '"slug":"smoke-internal-origin"'

curl -fsS -X POST "${BASE_URL}/api/acg/configs" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke gateway","slug":"smoke-gw","host":"smoke.example.com","upstream_id":"smoke-origin","certificate_ref":"cert-smoke-gw","environment":"production","path_mode":"strip_prefix","status":"ready"}' \
  | grep -q '"slug":"smoke-gw"'

curl -fsS "${BASE_URL}/api/acg/configs" | grep -q '"slug":"smoke-gw"'
curl -fsS "${BASE_URL}/api/acg/configs" | grep -q '"upstream_name":"smoke origin v2"'

READY_UPDATE_WITHOUT_CERT_CODE="$(curl -sS -o /tmp/acg-update-without-cert.out -w '%{http_code}' \
  -X PUT "${BASE_URL}/api/acg/configs/smoke-gw" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke gateway","host":"smoke.example.com","upstream_id":"smoke-origin","environment":"production","path_mode":"strip_prefix"}')"

if [[ "$READY_UPDATE_WITHOUT_CERT_CODE" == "200" ]]; then
  echo "ready config update without certificate_ref should fail" >&2
  cat /tmp/acg-update-without-cert.out >&2
  exit 1
fi

grep -q 'certificate_ref' /tmp/acg-update-without-cert.out

curl -fsS -X PUT "${BASE_URL}/api/acg/configs/smoke-gw" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke gateway v2","host":"smoke-updated.example.com","upstream_id":"smoke-internal-origin","certificate_ref":"cert-smoke-gw-v2","environment":"production","path_mode":"keep_prefix"}' \
  | grep -q '"host":"smoke-updated.example.com"'

DELETE_REFERENCED_UPSTREAM_CODE="$(curl -sS -o /tmp/acg-delete-referenced-upstream.out -w '%{http_code}' \
  -X DELETE "${BASE_URL}/api/acg/upstreams/smoke-internal-origin")"

if [[ "$DELETE_REFERENCED_UPSTREAM_CODE" == "204" ]]; then
  echo "referenced upstream target delete should fail" >&2
  cat /tmp/acg-delete-referenced-upstream.out >&2
  exit 1
fi

grep -q 'referenced' /tmp/acg-delete-referenced-upstream.out

curl -fsS -X POST "${BASE_URL}/api/acg/configs/smoke-gw/status" \
  -H 'content-type: application/json' \
  -d '{"target_status":"disabled"}' \
  | grep -q '"status":"disabled"'

curl -fsS -X DELETE "${BASE_URL}/api/acg/configs/smoke-gw" >/dev/null
curl -fsS "${BASE_URL}/api/acg/configs" | grep -q '"items":\[\]'

curl -fsS -X DELETE "${BASE_URL}/api/acg/upstreams/smoke-origin" >/dev/null
curl -fsS -X DELETE "${BASE_URL}/api/acg/upstreams/smoke-internal-origin" >/dev/null
curl -fsS "${BASE_URL}/api/acg/upstreams" | grep -q '"items":\[\]'

curl -fsS -X POST "${BASE_URL}/api/acg/upstreams" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke edge origin","slug":"smoke-edge-origin","base_url":"https://api.example.com","zone":"partner"}' \
  | grep -q '"slug":"smoke-edge-origin"'

READY_WITHOUT_CERT_CODE="$(curl -sS -o /tmp/acg-ready-without-cert.out -w '%{http_code}' \
  -X POST "${BASE_URL}/api/acg/configs" \
  -H 'content-type: application/json' \
  -d '{"name":"missing cert gateway","slug":"missing-cert","host":"missing.example.com","upstream_id":"smoke-edge-origin","environment":"production","path_mode":"strip_prefix","status":"ready"}')"

if [[ "$READY_WITHOUT_CERT_CODE" == "200" ]]; then
  echo "production external ready config without certificate_ref should fail" >&2
  cat /tmp/acg-ready-without-cert.out >&2
  exit 1
fi

grep -q 'certificate_ref' /tmp/acg-ready-without-cert.out

curl -fsS -X POST "${BASE_URL}/api/acg/configs" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke internal gateway","slug":"smoke-internal","host":"admin.internal","upstream_id":"smoke-edge-origin","environment":"production","path_mode":"strip_prefix","status":"ready"}' \
  | grep -q '"slug":"smoke-internal"'

curl -fsS -X DELETE "${BASE_URL}/api/acg/configs/smoke-internal" >/dev/null
curl -fsS "${BASE_URL}/api/acg/configs" | grep -q '"items":\[\]'
curl -fsS -X DELETE "${BASE_URL}/api/acg/upstreams/smoke-edge-origin" >/dev/null
curl -fsS "${BASE_URL}/api/acg/upstreams" | grep -q '"items":\[\]'

curl -fsS -X POST "${BASE_URL}/api/ddp/resources" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke decoy","protocol":"http","entry_slug":"smoke-decoy","response_profile":"credential-harvest","deployment_zone":"internet_edge","status":"active","tags":["edge","phishing"]}' \
  | grep -q '"entry_slug":"smoke-decoy"'

curl -fsS "${BASE_URL}/api/ddp/resources" | grep -q '"entry_slug":"smoke-decoy"'

curl -fsS -X POST "${BASE_URL}/api/ddp/events" \
  -H 'content-type: application/json' \
  -d '{"asset_entry_slug":"smoke-decoy","title":"smoke reconnaissance","source_ip":"10.10.4.21","attack_phase":"reconnaissance","risk_level":"medium","status":"open","summary":"same source probed the login portal repeatedly"}' \
  | grep -q '"title":"smoke reconnaissance"'

EVENT_ID="$(curl -fsS "${BASE_URL}/api/ddp/events" | grep -o '"id":"[^"]*"' | head -n 1 | cut -d '"' -f4)"
if [[ -z "$EVENT_ID" ]]; then
  echo "could not resolve ddp event id" >&2
  exit 1
fi

curl -fsS -X POST "${BASE_URL}/api/ddp/incidents" \
  -H 'content-type: application/json' \
  -d "{\"event_id\":\"${EVENT_ID}\",\"title\":\"smoke incident\",\"status\":\"new\",\"verdict\":\"unknown\",\"summary\":\"triage queue item for smoke reconnaissance\"}" \
  | grep -q '"title":"smoke incident"'

INCIDENT_ID="$(curl -fsS "${BASE_URL}/api/ddp/incidents" | grep -o '"id":"[^"]*"' | head -n 1 | cut -d '"' -f4)"
if [[ -z "$INCIDENT_ID" ]]; then
  echo "could not resolve ddp incident id" >&2
  exit 1
fi

curl -fsS -X DELETE "${BASE_URL}/api/ddp/incidents/${INCIDENT_ID}" >/dev/null
curl -fsS "${BASE_URL}/api/ddp/incidents" | grep -q '"items":\[\]'

curl -fsS -X DELETE "${BASE_URL}/api/ddp/events/${EVENT_ID}" >/dev/null
curl -fsS "${BASE_URL}/api/ddp/events" | grep -q '"items":\[\]'

curl -fsS -X DELETE "${BASE_URL}/api/ddp/resources/smoke-decoy" >/dev/null
curl -fsS "${BASE_URL}/api/ddp/resources" | grep -q '"items":\[\]'

echo "smoke-platform ok against ${BASE_URL}"
