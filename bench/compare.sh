#!/usr/bin/env bash
# Benchmarks one configuration: English and French, short/medium/long text, one request at a
# time, then N at once. Prints one JSON line per measurement, tagged with LABEL.
#   LABEL=after BIN=target/release/pocket-tts-server bench/compare.sh [N] [env...]
set -euo pipefail
cd "$(dirname "$0")/.."
n=${1:-8}; shift || true
port=${PORT:-8098}
bin=${BIN:-target/release/pocket-tts-server}
env "$@" MODELS=${MODELS:-english,french} DATA_DIR=data PORT=$port LOG_LEVEL=warn "$bin" > /tmp/compare-server.log 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT
until curl -sf localhost:$port/health | grep -q '"status":"ok"'; do sleep 0.5; done
for pair in english:en french:fr; do
  model=${pair%%:*}; lang=${pair##*:}
  voice=$([ "$lang" = fr ] && echo estelle || echo alba)
  python3 bench/bench.py --url http://localhost:$port --pid $pid --model ${MODEL_PREFIX:-}$model --lang $lang --voice $voice \
    --sizes short,medium,long --concurrency 1 --repeat ${REPEAT:-3} --json | sed "s/^{/{\"label\": \"${LABEL:-run}\", /"
done
python3 bench/bench.py --url http://localhost:$port --pid $pid --model english --lang en --voice alba \
  --sizes medium --concurrency "$n" --repeat 2 --warmup 0 --json | sed "s/^{/{\"label\": \"${LABEL:-run}\", /"
