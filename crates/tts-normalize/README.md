# tts-normalize

Text normalization for text-to-speech: numbers, decimals, percentages, ordinals, years, decades,
dates, quarters, times, amounts, units, durations, ranges, phone numbers, postal codes,
identifiers, fractions, symbols, signs between numbers, scores and ratios, Roman numerals, Bible
references, abbreviations, email addresses, links, handles, hashtags, versions, file names and
street types written out as words in the text's language, and words in capitals written as normal
text, since a TTS model reads text as written.

> Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %.
>
> Le vingt-cinq juillet mille neuf cent soixante-cinq, à douze heures trente, mille personnes,
> soit deux virgule cinq pour cent.

It only rewrites what it recognizes and leaves anything it is unsure of exactly as written
("v1.2.3-beta", "COVID-19", "localhost:8000", an English "03/04/2024"), never adds or removes a sentence end, and
takes microseconds (about 7 µs for a sentence, 0.3 ms for 4,000 characters, natively). It is
the normalizer of [pocket-tts-server](../../README.md#text-normalization), which has the details
per language, the limits and the sources.

## Languages

| Support | Languages | What is read |
|---|---|---|
| full | `en`, `fr`, `de`, `es`, `it`, `pt`, `nl` | all of the above, with the agreement, ordinals and dates each language needs |
| partial | `sw` (`swh`) | numbers, decimals ("2.5" and "2,5", "1,000" and "1.000"; a point separates thousands only where it cannot be a decimal one), percentages, amounts, units, fractions, ordinals, Roman numerals after a name, clock times the Swahili way ("19:30" is "saa moja na nusu usiku"), minutes and seconds, dates, ranges, references, abbreviations; links stay as written |
| partial | `ha` (`hau`) | numbers, decimals, percentages, naira amounts, halves and quarters, clock times after "ƙarfe", a weekday or a word of time ("ƙarfe goma da rabi"), dates, ranges |
| partial | `am`, `yo`, `ti` (`amh`, `yor`, `tir`) | numbers, decimals and percentages (Yoruba: whole numbers up to 100) |

A code is matched on its base, ignoring case: `fr`, `fr-FR`, `FR` and `fr_CA` are French. Text in
any other language comes back as written.

## From Rust

```toml
[dependencies]
tts-normalize = { git = "https://github.com/paradoxe35/pocket-tts-server", tag = "v0.1.10" }
```

```rust
use tts_normalize::{SupportLevel, normalize, support_level, supported_languages};

assert_eq!(normalize("Il a payé 45,50 €.", "fr"), "Il a payé quarante-cinq euros cinquante.");
assert_eq!(support_level("pt-BR"), Some(SupportLevel::Full));
assert_eq!(support_level("zu"), None);
assert_eq!(supported_languages()[..3], ["en", "fr", "de"]);
```

`normalize` returns a `Cow<str>`, borrowed when nothing changed.

Words in capitals are written as normal text first, in every language with case (`am` and `ti` have
none): a sentence in capitals in sentence case, a clause in capitals for emphasis inside a normal
sentence in lowercase apart from short words that are not common words of the language and may be
acronyms (in `en`, `fr`, `de`, `es`, `it`, `pt` and `nl`, which list their common short words) and
common words as written ("der Weg"), one or two common words of four letters or fewer inside a
normal sentence as written ("ONE GOD" is "one God", "der HERR" is "der Herr") unless one alone is
mostly an acronym ("the US economy"), and a long word in capitals (a part of five letters or more,
with a vowel) inside a normal sentence capitalized. Other acronyms of four letters or fewer, words
without a vowel or with a digit, lists of acronyms, initials, links and mixed case stay as written,
and Roman numerals stay in capitals where they are sure to be numbers.

```rust
use tts_normalize::normalize;

assert_eq!(normalize("JÉSUS EST LE SEIGNEUR.", "fr"), "Jésus est le seigneur.");
assert_eq!(normalize("le SEIGNEUR vivant, L'ÉTERNEL", "fr"), "le Seigneur vivant, l'Éternel");
assert_eq!(normalize("NO WAY.", "en"), "No way.");
assert_eq!(normalize("CHAPTER IV: THE END", "en"), "Chapter four: the end");
assert_eq!(normalize("The FBI and NATO, the OECD.", "en"), "The FBI and NATO, the OECD.");
assert_eq!(normalize("FBI, CIA AND NSA.", "en"), "FBI, CIA AND NSA.");
```

## From JS (WebAssembly)

Each release has `tts-normalize-wasm-<version>.tar.gz` (and its `.sha256`), with:

- `tts_normalize.wasm`: the module, without imports;
- `tts_normalize.js`: an ES module that loads it, and `tts_normalize.d.ts`, its types;
- `package.json` and `VERSION`.

```js
import { init } from "./tts-normalize-wasm-0.1.10/tts_normalize.js";

const normalizer = await init(); // the .wasm next to the loader
normalizer.normalize("Le 1er mai 2024.", "fr"); // "Le premier mai deux mille vingt-quatre."
normalizer.supportedLanguages(); // ["en", "fr", ..., "ti"]
normalizer.supportLevel("swh"); // "partial" (or "full", or null)
```

`init(source)` also takes the `.wasm` as a file path (in Node), a URL, bytes or a compiled
`WebAssembly.Module`; `initSync(bytesOrModule)` loads synchronously. The loader is plain
WebAssembly and `fetch` or `node:fs`, so it runs the same in Node, `worker_threads`, Electron,
browsers and web workers; a bundled app can pass the bytes or the path of the `.wasm` it ships or
downloads. Node 22.12 and later can also `require()` it.

Build it with `crates/tts-normalize-wasm/build.sh` (needs `rustup target add
wasm32-unknown-unknown` and binaryen's `wasm-opt`; `NO_WASM_OPT=1` skips it), into
`target/tts-normalize-wasm`. Then:

```bash
node --test crates/tts-normalize-wasm/tests/*.test.mjs     # the module in Node and in a worker thread
# parity with the native crate on every text of the table tests
TTS_NORMALIZE_CORPUS=$PWD/target/corpus.jsonl cargo test -p tts-normalize --test tables
TTS_NORMALIZE_CORPUS=$PWD/target/corpus.jsonl node --test crates/tts-normalize-wasm/tests/*.test.mjs
node crates/tts-normalize-wasm/bench.mjs          # latency
```

## Adding a language

1. Add `src/lang/<code>.rs`: a unit struct implementing `Language`, whose `data()` returns a
   `static DATA: Data = Data { ..BASIC }` filled with the language's words (`n2words` code,
   decimal separator, months, currencies, units, abbreviations, …). `BASIC` reads numbers,
   decimals and percentages only; an empty word or list leaves its pattern as written. Override
   the trait's methods where the grammar needs it (gender, word order, times, dates), or spell the
   numbers yourself when `n2words` lacks the language or gets it wrong (see `ha.rs`).
2. Register it in `src/lang/mod.rs`: `mod <code>;` and an entry in `LANGUAGES` with its ISO 639-1
   code, its other codes and its support level.
3. Add `tests/tables/<code>.rs` (and `mod <code>;` in `tests/tables/main.rs`): `check` for what
   texts become, `unchanged` for what must stay as written, `keeps_sentences` for sentence ends.
   Use reviewed sources for the number words, and note them in the module's doc comment.
4. Update the language lists in `tests/tables/main.rs`, `crates/tts-normalize-wasm/tests/` and
   the READMEs, then run `cargo test -p tts-normalize` and the WebAssembly parity test.
