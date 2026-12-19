// Loads the built package (TTS_NORMALIZE_WASM_DIR, default target/tts-normalize-wasm) and checks
// that it reads like the native crate: the expected texts come from its table tests.
//   node --test crates/tts-normalize-wasm/tests/*.test.mjs
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";

const dir = process.env.TTS_NORMALIZE_WASM_DIR ?? new URL("../../../target/tts-normalize-wasm", import.meta.url).pathname;
const { init, initSync } = await import(pathToFileURL(join(dir, "tts_normalize.js")));
const normalizer = await init();

const CASES = {
  fr: [
    ["JÉSUS EST LE SEIGNEUR. Gloire à L'ÉTERNEL, notre Dieu, et à l'ONU.", "Jésus est le seigneur. Gloire à l'Éternel, notre Dieu, et à l'ONU."],
    ["Le 25 juillet 1965, à 12h30, 2,5 %.", "Le vingt-cinq juillet mille neuf cent soixante-cinq, à douze heures trente, deux virgule cinq pour cent."],
    ["La facture de 1 250,50 $ est due le 15/03/2024.", "La facture de mille deux cent cinquante dollars cinquante est due le quinze mars deux mille vingt-quatre."],
    ["Le 1er mai, il a payé 45 € pour 3 livres.", "Le premier mai, il a payé quarante-cinq euros pour trois livres."],
    ["Appelez le 06 12 34 56 78", "Appelez le zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit"],
  ],
  en: [
    ["It costs $3.50. Then 2.5% more. Done.", "It costs three dollars and fifty cents. Then two point five percent more. Done."],
    ["At 12:30. Read John 3:16. Pages 1-20.", "At twelve thirty. Read John three, sixteen. Pages one to twenty."],
    ["Born in 1965. Died in 2024!", "Born in nineteen sixty-five. Died in twenty twenty-four!"],
  ],
  sw: [
    ["Watu 1,000 walikuja mwaka 1965", "Watu elfu moja walikuja mwaka elfu moja mia tisa sitini na tano"],
    ["Tarehe 25/07/1965. Saa 12:30.", "Tarehe ishirini na tano Julai elfu moja mia tisa sitini na tano. Saa kumi na mbili na nusu."],
    ["Ibada ni 19:30.", "Ibada ni saa moja na nusu usiku."],
  ],
};

test("reads French, English and Swahili like the native crate", () => {
  for (const [language, cases] of Object.entries(CASES)) {
    for (const [input, expected] of cases) {
      assert.equal(normalizer.normalize(input, language), expected, `[${language}] ${input}`);
    }
  }
});

test("matches language codes on their base and leaves other languages as written", () => {
  for (const language of ["fr", "fr-FR", "FR", "fr_CA"]) {
    assert.equal(normalizer.normalize("1965", language), "mille neuf cent soixante-cinq");
  }
  assert.equal(normalizer.normalize("25%", "swh"), "asilimia ishirini na tano");
  for (const language of ["ja", "zu", "xx", ""]) {
    assert.equal(normalizer.normalize("Mr. Smith paid $45.99.", language), "Mr. Smith paid $45.99.");
  }
  assert.equal(normalizer.normalize("", "fr"), "");
  assert.equal(normalizer.normalize("Hello world.", "en"), "Hello world.");
});

test("lists the languages and their support", () => {
  assert.deepEqual(normalizer.supportedLanguages(), ["en", "fr", "de", "es", "it", "pt", "nl", "sw", "am", "ha", "yo", "ti"]);
  assert.equal(normalizer.supportLevel("pt-BR"), "full");
  assert.equal(normalizer.supportLevel("amh"), "partial");
  assert.equal(normalizer.supportLevel("zu"), null);
  normalizer.supportedLanguages().push("xx");
  assert.equal(normalizer.supportedLanguages().length, 12);
});

test("keeps non-ASCII text and long texts intact", () => {
  assert.equal(normalizer.normalize("ሰባት 3 😀", "ti"), "ሰባት ሰለስተ 😀");
  const sentence = "Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %, ont payé 45,50 €. ";
  const expected = normalizer.normalize(sentence, "fr");
  const long = sentence.repeat(5000);
  assert.equal(normalizer.normalize(long, "fr"), expected.repeat(5000));
  assert.equal(normalizer.normalize(sentence, "fr"), expected);
});

test("loads from bytes, a module, a path and synchronously", async () => {
  const path = join(dir, "tts_normalize.wasm");
  const bytes = await readFile(path);
  const module = new WebAssembly.Module(bytes);
  for (const loaded of [await init(bytes), await init(module), await init(path), await init(pathToFileURL(path)), initSync(bytes), initSync(module)]) {
    assert.equal(loaded.normalize("2,5 %", "fr"), "deux virgule cinq pour cent");
  }
});

test("runs in a worker thread", async () => {
  const worker = new Worker(new URL("./worker.mjs", import.meta.url), {
    workerData: { loader: pathToFileURL(join(dir, "tts_normalize.js")).href, text: "Le 1er mai 2024.", language: "fr" },
  });
  const message = await new Promise((resolve, reject) => worker.once("message", resolve).once("error", reject));
  await worker.terminate();
  assert.equal(message, "Le premier mai deux mille vingt-quatre.");
});
