**Changes since 0.1.9**

- **More capitalized French words read like their lowercase form.** Cloned voices read "Naissance" as N-ai-ssance: the tokenizer cuts the capital off as a lone letter (`▁N|ai|ssance`), while "naissance" sounds right. In the middle of a sentence, such a word is now lowercased when its lowercase form takes fewer pieces (Naissance, Agneau, Esprit, Sceau, Message, Vérité, Gloire, Épouse, Écritures, Ève…). New per-model option `keep_capitals` for names whose lowercase is another word; French keeps "Lot" and "Venus". Measured on 5 cloned French voices: 208/235 → 212/235 words heard right, "Agneau" 7 → 9/10.
- **French Bible references in sermon forms:** abbreviations without a period ("Eph 4.30", "Rom 8:14", "Matt 4.1", "Héb 11.24", "Apo 5.1") now read as the full book ("Éphésiens quatre, trente") instead of being left as written or read as a clock time. Also: English book names in French text ("(Romans 16:25)"), books glued to the chapter ("Actes14:22", "I Pierre1:3"), after an elided article ("l'Apocalypse 2.10"), and first names in citations ("(cf. Mark 4:20)", "(St. Luke 8:14)"). On a French sermon corpus, unread references go from 306 to 24 and references read as times from 26 to 1. Times, decimals and prose are kept ("le Mal 10:30", "Eph 07:30", "Gen 2.500"); bare "Jos 10:12" and "Jon 2:10" now read as times.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.10.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.10`
