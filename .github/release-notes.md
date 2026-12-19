**Changes since 0.1.8**

- **Capitalized French words read like their lowercase form.** The French model's tokenizer knows "corps" as one piece but splits "Corps" into `Cor|p|s`, and the voice then sounds the silent letters ("Corps" heard as "corse", the g of "Sang", "Repos" as "repose"). In the middle of a sentence, a capitalized word is now lowercased when the model knows its lowercase form as a single token; sentence starts, names the model knows, words in capitals and hyphenated words stay as written. New per-model option `lowercase_split_capitals`, on for the French models only. Measured on 4 French voices: "Corps" heard right 2/12 → 12/12; 89/116 → 108/116 words right on 29 sentences, none worse.
- **Bible references with a space at the separator:** "(I Pierre 5: 7)", "(II Cor 5. 18-19)", "(I Jean 1 :9)" with French spacing, "I Jean 1, 9", and a chapter alone after a numbered book ("(II Tim. 3)"). Numbered books are read as ordinals in these forms ("première Pierre cinq, sept"). Times and sentence ends are kept ("Le Roi 10:30.", "Lisez Jean 5. 18.").
- **More French book abbreviations:** "Phil.", "Ro.", and abbreviations that are also words or names after a book number only ("II Sam", "II Chron", "I Tim", "I Thess", "II Roi"); a stray period after a book name in brackets is dropped ("(Exode. 12, 13)").

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.9.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.9`
