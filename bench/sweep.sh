#!/usr/bin/env bash
# Sweeps threads per generation and parallel requests for a CPU count, on the English model.
#   bench/sweep.sh <cpus> "<threads list>" "<concurrency list>" [size]
set -euo pipefail
cd "$(dirname "$0")/.."
cpus=$1; threads_list=$2; conc=$3; size=${4:-medium}
port=${PORT:-8099}
bin=${BIN:-target/release/pocket-tts-server}
# One logical CPU per physical core, from this process's affinity list, so that N CPUs stand for
# a machine with N cores.
cpuset=${CPUSET:-$(python3 bench/cores.py "$cpus")}
for t in $threads_list; do
  THREADS_PER_REQUEST=$t THREADS=$t MAX_PARALLEL=64 MAX_CONCURRENCY=64 MAX_QUEUE=1000 MODELS=english DATA_DIR=data PORT=$port \
    CPU_BUDGET=$cpus LOG_LEVEL=warn ${EXTRA_ENV:-} taskset -c "$cpuset" "$bin" > /tmp/sweep-server.log 2>&1 &
  pid=$!
  until curl -sf localhost:$port/health | grep -q '"status":"ok"'; do sleep 0.5; done
  python3 bench/bench.py --url http://localhost:$port --pid $pid --sizes "$size" --concurrency "$conc" --repeat ${REPEAT:-2} --json \
    | sed "s/^{/{\"cpus\": $cpus, \"threads\": $t, /"
  kill $pid; wait $pid 2>/dev/null || true
done
