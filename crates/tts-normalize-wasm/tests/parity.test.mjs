// Replays the corpus of the native table tests through the WebAssembly build and requires the same
// output for every text. Skipped without a corpus:
//   TTS_NORMALIZE_CORPUS=$PWD/target/corpus.jsonl cargo test -p tts-normalize --test tables
//   TTS_NORMALIZE_CORPUS=$PWD/target/corpus.jsonl node --test crates/tts-normalize-wasm/tests/*.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const corpus = process.env.TTS_NORMALIZE_CORPUS;
const dir = process.env.TTS_NORMALIZE_WASM_DIR ?? new URL("../../../target/tts-normalize-wasm", import.meta.url).pathname;

test("the WebAssembly build reads every table text like the native crate", { skip: !corpus && "TTS_NORMALIZE_CORPUS is not set" }, async () => {
  const { init } = await import(pathToFileURL(join(dir, "tts_normalize.js")));
  const normalizer = await init();
  const records = readFileSync(corpus, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
  assert.ok(records.length > 1000, `only ${records.length} texts in ${corpus}`);
  const mismatches = records
    .map(({ language, input, output }) => ({ language, input, output, wasm: normalizer.normalize(input, language) }))
    .filter(({ output, wasm }) => output !== wasm);
  const languages = new Set(records.map(({ language }) => language));
  console.log(`parity: ${records.length} texts in ${languages.size} language codes, ${mismatches.length} mismatches`);
  assert.deepEqual(mismatches, []);
});
