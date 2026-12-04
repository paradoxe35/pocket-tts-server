#!/bin/sh
# Runs the build made for this CPU: x86-64-v3 (AVX2) when it can, the portable one otherwise.
set -e
dir=/usr/local/bin
if [ -x "$dir/pocket-tts-server" ]; then
  exec "$dir/pocket-tts-server" "$@"
fi
if grep -q ' avx2 ' /proc/cpuinfo && grep -q ' fma ' /proc/cpuinfo; then
  exec "$dir/pocket-tts-server-v3" "$@"
fi
echo "This CPU has no AVX2: running the portable x86-64-v2 build, which is slower with QUANTIZE=true." >&2
exec "$dir/pocket-tts-server-v2" "$@"
