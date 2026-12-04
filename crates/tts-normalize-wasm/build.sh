#!/usr/bin/env bash
# Builds the WebAssembly package of tts-normalize into a directory (default
# target/tts-normalize-wasm): tts_normalize.wasm, the JS loader, its .d.ts, package.json and
# VERSION. Needs the wasm32-unknown-unknown target and binaryen's wasm-opt (WASM_OPT=<path>);
# NO_WASM_OPT=1 skips wasm-opt for a quicker local build.
#   crates/tts-normalize-wasm/build.sh [out-dir]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/tts-normalize-wasm}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n1)

cargo build --locked -p tts-normalize-wasm --target wasm32-unknown-unknown --profile wasm \
  --manifest-path "$root/Cargo.toml"
wasm=$root/target/wasm32-unknown-unknown/wasm/tts_normalize_wasm.wasm

rm -rf "$out"
mkdir -p "$out"
if [ -n "${NO_WASM_OPT:-}" ]; then
  cp "$wasm" "$out/tts_normalize.wasm"
else
  # The features rustc enables by default for wasm32 (its target_features section is stripped),
  # all in Node 18+, Electron and current browsers.
  "${WASM_OPT:-wasm-opt}" -Oz --strip-debug --strip-producers \
    --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int \
    --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue \
    "$wasm" -o "$out/tts_normalize.wasm"
fi
cp "$here/js/tts_normalize.js" "$here/js/tts_normalize.d.ts" "$out/"
echo "$version" > "$out/VERSION"
cat > "$out/package.json" <<EOF
{
  "name": "tts-normalize-wasm",
  "version": "$version",
  "description": "Text normalization for text-to-speech, as WebAssembly",
  "license": "MIT",
  "type": "module",
  "exports": {
    ".": { "types": "./tts_normalize.d.ts", "default": "./tts_normalize.js" },
    "./tts_normalize.wasm": "./tts_normalize.wasm"
  }
}
EOF
echo "$out: tts_normalize.wasm $(wc -c < "$out/tts_normalize.wasm") bytes, version $version"
