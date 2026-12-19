**Changes since 0.1.10**

- **More capitalized French words read like their lowercase form.** Cloned voices still read "Naissances" as "Na-iss-ances": the tokenizer cuts this capital off after two letters (`▁Na|iss|ances`), which 0.1.10 did not cover. A mid-sentence capitalized word is now lowercased whenever its lowercase form takes fewer tokenizer pieces, whatever its first piece. That is about 5,700 more occurrences in a French sermon corpus: Parole, Chrétien, Présence, Sauveur, Puissance, Septième, Naissances… Names the tokenizer knows whole or splits evenly keep their capital (Pierre, Paul, Marc, Job, Jésus, Christ, Dieu). Measured on 5 cloned French voices: nothing got worse.
- **A number with a glued capital is read after a word for number, a counting noun or a page.** "n° 132A" now reads "numéro cent trente-deux A" instead of "numéro 132A". The same goes for "page 12B", "pp. 12A-13B", "n° 101A/101B" ("cent un A et cent un B"), en "No. 132A" and "Nos. 12A, 12B, and 12C", de "Nr. 132A" and es "N.º 12A". Sermon codes ("57-0908M"), verse suffixes ("2.10b"), units ("220V", "4K"), "Room 132A" and prose like "no 12V battery" are unchanged.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.11.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.11`
