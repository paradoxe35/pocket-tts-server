// The latency of the WebAssembly build, on the texts of the native `normalize_speed` test:
//   node crates/tts-normalize-wasm/bench.mjs [package-dir]
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const dir = process.argv[2] ?? new URL("../../target/tts-normalize-wasm", import.meta.url).pathname;
const { init } = await import(pathToFileURL(join(dir, "tts_normalize.js")));
const started = performance.now();
const normalizer = await init();
console.log(`load: ${(performance.now() - started).toFixed(2)} ms`);

const sentence = "Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %, ont payé 45,50 €. ";
const text = sentence.repeat(Math.floor(4096 / new TextEncoder().encode(sentence).length));
for (const [language, input] of [
  ["fr", sentence],
  ["fr", text],
  ["en", "Hello there, this is a plain sentence without numbers."],
]) {
  for (let i = 0; i < 200; i++) normalizer.normalize(input, language);
  const runs = 2000;
  const start = performance.now();
  for (let i = 0; i < runs; i++) normalizer.normalize(input, language);
  const micros = ((performance.now() - start) * 1000) / runs;
  console.log(`${language} ${[...input].length} chars: ${micros.toFixed(1)} µs per call`);
}
