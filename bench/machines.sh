#!/usr/bin/env bash
# Runs the server with its automatic settings on 1, 2, 4, 8 and 16 cores (taskset, one CPU per
# physical core) and measures one request, then as many at once as it allows.
#   bench/machines.sh [cores...]
set -euo pipefail
cd "$(dirname "$0")/.."
port=${PORT:-8097}
bin=${BIN:-target/release/pocket-tts-server}
for cores in ${@:-1 2 4 8 16}; do
  cpuset=$(python3 bench/cores.py "$cores")
  MODELS=english DATA_DIR=data PORT=$port LOG_LEVEL=warn AUDIO_CACHE_MB=0 taskset -c "$cpuset" "$bin" > /tmp/machines-server.log 2>&1 &
  pid=$!
  until curl -sf localhost:$port/health > /tmp/machines-health.json; do sleep 0.5; done
  read -r threads parallel limit < <(python3 -c "import json; h=json.load(open('/tmp/machines-health.json')); print(h['threads_per_request'], h['queue']['max_parallel'], h['queue']['parallel_limit'])")
  for c in 1 "$limit" $((limit * 2)); do
    python3 bench/bench.py --url http://localhost:$port --pid $pid --sizes medium --concurrency "$c" --repeat 2 --json \
      | sed "s/^{/{\"cores\": $cores, \"threads\": $threads, \"max_parallel\": $parallel, \"limit\": $limit, /"
  done
  kill $pid; wait $pid 2>/dev/null || true
done
