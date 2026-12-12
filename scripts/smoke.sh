#!/usr/bin/env bash
set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo is required / 需要 cargo" >&2
    exit 1
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "python3 is required for JSON validation / JSON 校验需要 python3" >&2
    exit 1
fi

echo "Building ... / 正在构建..."
cargo build --quiet --package my-info
BIN="$ROOT/target/debug/mi"

TMP="$(mktemp -d)"
PID=""
cleanup() {
    if [ -n "$PID" ]; then
        kill "$PID" 2>/dev/null || true
        wait "$PID" 2>/dev/null || true
    fi
    rm -rf "$TMP"
}
trap cleanup EXIT

echo "Checking report JSON ... / 正在检查报告 JSON..."
"$BIN" all -j --no-config > "$TMP/report.json"
python3 -m json.tool < "$TMP/report.json" >/dev/null
python3 - "$TMP/report.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
assert report["schema"] == "mi.report/v1"
assert report["schema_version"] == 1
assert report["sections"], "no sections requested"
assert report["platform"]["family"], "no platform family"
print("  report:", len(report["sections"]), "sections,", len(json.dumps(report)), "bytes")
PY

echo "Starting server on an ephemeral port ... / 正在随机端口启动服务..."
"$BIN" serve -p 0 --quiet > "$TMP/server.log" 2>&1 &
PID=$!
URL=""
for _ in $(seq 1 100); do
    URL="$(grep -m1 -o 'http://127.0.0.1:[0-9]*/' "$TMP/server.log" 2>/dev/null || true)"
    if [ -n "$URL" ]; then
        break
    fi
    sleep 0.1
done
if [ -z "$URL" ]; then
    echo "server did not start / 服务未能启动:" >&2
    cat "$TMP/server.log" >&2
    exit 1
fi
echo "  $URL"

curl -fsS "$URL"healthz | grep -qx "ok"
curl -fsS "$URL""api/v1/report?sections=cpu&compact=1" > "$TMP/cpu.json"
python3 -m json.tool < "$TMP/cpu.json" >/dev/null
curl -fsS "$URL"api/v1/metrics | grep -q "^mi_up 1$"
curl -fsS "$URL" | grep -q "my-info"

python3 - "$TMP/cpu.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
assert report["sections"] == ["cpu"]
assert report["cpu"]["logical_cores"] >= 1
print("  api: cpu JSON ok")
PY

echo "Smoke test passed. / 冒烟测试通过。"
