**Changes since 0.1.5**
- Words in capitals for emphasis inside normal text are read as normal text, in the 7 Kyutai languages. A clause in capitals is written in lowercase ("qui ont dit : MAIS MON PÈRE L'A RÉVÉLÉ, et SUR CETTE PIERRE (LA RÉVÉLATION)" is "… mais mon père l'a révélé, et sur cette pierre (la révélation)"), and so are one or two common words ("the Godhead as ONE God" is "one God", "ce ne sont PAS", "Há UM Deus", "der HERR" is "der Herr") and a short sentence of common words next to normal text ("Há um Deus. EU SEI." is "Eu sei."). Common words get their usual written form, German nouns and "God", "Dieu", "Gott" included, and contractions too ("DON'T", "C'È").
- Acronyms stay as written. Each language lists its common words of up to four letters, from Tatoeba (CC BY 2.0 FR, see THIRD_PARTY.md), so "UE", "ONU", "USA", "ESC", "CIA" and "UK" are told apart from "LE", "MON", "NOT" or "UM" ("L'UE ET L'ONU" is "l'UE et l'ONU"). A few common words that are usually acronyms alone in capitals are listed per language ("the US economy", "the IT department", "the WHO said", "Renault SA", "TU Berlin", "IA"); next to another common word they are words ("I AM", "IT IS").
- An abbreviated Bible book in capitals before a chapter and verse is written as a book: "ROM. 8:3" is "Rom. 8:3", "MAL. 4:6" is "Mal. 4:6". Only the start of a book name of the language counts, so scores and ratios ("USA 3:2", "HD 16:9") stay as written.
- Measured with Whisper small on real book text in the 7 Kyutai languages (the language's voice and `marius`): 7,310 sentences with capitals, 3,101 of them read differently.
  - A word in capitals for emphasis, as written against written normally (98 sentences): heard 67% → 95%, 2-letter words 62% → 94%.
  - Sentences that changed, 0.1.5 → 0.1.6 (84 sentences, a fresh random sample), words in capitals heard:

  | en | fr | de | es | it | pt | nl | all |
  |---|---|---|---|---|---|---|---|
  | 90% → 92% | 68% → 91% | 72% → 100% | 89% → 89% | 83% → 86% | 83% → 93% | 81% → 81% | 81% → 89% |

  Word error rate over those sentences 0.170 → 0.145. No acronym was lowercased in the 7,310 sentences. On the earlier set of written test sentences: clauses of 3+ words heard 84% → 98%, clauses of short words 8% → 75%.
- Limits: a listed acronym next to a long word reads as a word ("IT DEPARTMENT" is "it department", "THE US ARMY" is "the us army"); a word that is both a common word and an acronym and is not listed is read as the word ("Bangor, ME", "het OM"); two listed acronyms side by side stay in capitals even for emphasis ("US OR them"); a word in capitals that is the whole text stays as written ("NON."); the case of a common word comes from Tatoeba (German "ARM" is "Arm"); book abbreviations are not written out ("Rom." is not read "Romans"). README, Text normalization.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.6.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.6`
