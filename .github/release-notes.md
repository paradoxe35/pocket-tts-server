**Changes since 0.1.4**
- Text written in capitals is read as normal text, in every language with case. The voices learned from normally written text and read capitals letter by letter, with a foreign accent or a strange intonation. A sentence in capitals becomes sentence case ("AVIS AUX LOCATAIRES : L'EAU SERA COUPÉE." is "Avis aux locataires : l'eau sera coupée."), and a long word in capitals in a normal sentence is capitalized ("C'est URGENT" is "C'est Urgent", "L'ÉTERNEL" is "l'Éternel"). Acronyms of four letters or fewer ("ONU", "NATO", "OECD"), words that cannot be read as words ("SNCF", "FBI"), lists of acronyms ("FBI, CIA AND NSA."), initials, links, mixed case ("iPhone") and Roman numerals stay as written, and titles, months, books, numerals and units in capitals are read as the language writes them ("MR. SMITH", "JULY 4", "LOUIS XIV", "XIXE SIÈCLE", "10 KM"). It runs inside the normalizer, so `TEXT_NORMALIZATION=false` and `text_normalization: false` turn it off too, and the WebAssembly build does the same.
- Measured with Whisper small on the 7 Kyutai languages (the language's voice and `marius`, two seeds each, 3,100 clips), before → after:

  | | en | fr | de | es | it | pt | nl |
  |---|---|---|---|---|---|---|---|
  | Sentences in capitals, word error rate | 0.108 → 0.033 | 0.716 → 0.189 | 0.977 → 0.107 | 0.078 → 0.022 | 0.388 → 0.144 | 1.293 → 0.050 | 0.561 → 0.094 |
  | Short sentences in capitals, word error rate | 0.370 → 0.031 | 0.635 → 0.469 | 0.535 → 0.125 | 0.125 → 0.132 | 0.125 → 0.125 | 1.000 → 0.250 | 0.458 → 0.139 |
  | A word in capitals in a sentence, heard | 81% → 88% | 50% → 84% | 33% → 92% | 75% → 100% | 75% → 92% | 25% → 83% | 54% → 79% |

  Lines of acronyms and acronyms of four letters read as before; acronyms of five letters or more that read as words are written as words ("UNICEF" is "Unicef"), which the voices read about as well or slightly worse.
- Africa TTS: its front end lowercases the text before G2P, so case never reaches the model. Checked on all 92 languages with the server's G2P and each language's table (every grapheme with its tone marks, the table's other script, and a real sentence for 31 languages): the IPA of normal text, text in capitals and a word in capitals is identical, 142 samples out of 142.
- Limits: case is restored without a dictionary, so a sentence in capitals loses the capitals of its proper nouns ("PARIS" is "paris", German nouns too, a month away from a number); a short sentence in capitals next to normal text, and a short word at the edge of a phrase in capitals, stay as written; a few words written like Roman numerals with a suffix are read as numbers before another word ("SON IRE ÉTAIT", "DE XIE JINPING", "MME VE ROUSSEAU"). README, Text normalization.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.5.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.5`
