#!/usr/bin/env bash
# Runs the SDK tests against two servers, one open and one with an API key, then floods a third
# that has a small queue. Uses ./data for the models (downloaded on the first run).
#   tests/run.sh [path/to/pocket-tts-server]
set -euo pipefail
cd "$(dirname "$0")/.."
bin=${1:-target/release/pocket-tts-server}
python=${PYTHON:-.venv/bin/python}
models=${TEST_MODELS:-english,french,africa}
clone_model=${CLONE_MODEL:-africa-swh}
pids=()
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done; }
trap cleanup EXIT

start() {
  local port=$1; shift
  env "$@" MODELS=$models DATA_DIR=data VOICES_DIR="$(mktemp -d)" PORT=$port LOG_LEVEL=warn "$bin" > "/tmp/pocket-tts-test-$port.log" 2>&1 &
  pids+=($!)
  for _ in $(seq 1 1200); do
    curl -sf "localhost:$port/health" | grep -q '"status":"ok"' && return 0
    sleep 0.5
  done
  echo "server on $port did not start"; cat "/tmp/pocket-tts-test-$port.log"; return 1
}

if [ -z "${SKIP_SDK:-}" ]; then
start 18080
BASE_URL=http://localhost:18080 CLONE_MODEL=$clone_model "$python" -m pytest -q tests/test_openai_sdk.py

start 18081 API_KEY=test-key-123
BASE_URL=http://localhost:18081 API_KEY=test-key-123 CLONE_MODEL=$clone_model "$python" -m pytest -q tests/test_openai_sdk.py
fi

start 18082 MAX_PARALLEL=2 MAX_QUEUE=8 QUEUE_TIMEOUT_SECS=60 CPU_BUDGET=4 THREADS_PER_REQUEST=2 AUDIO_CACHE_MB=0
"$python" tests/flood.py --url http://localhost:18082 --requests 50 --pid "${pids[-1]}" --cpu-budget 4

start 18083 CPU_BUDGET=4 AUDIO_CACHE_MB=0
"$python" tests/flood.py --url http://localhost:18083 --requests 50 --pid "${pids[-1]}" --cpu-budget 4
