**Changes since 0.1.7**

Text normalization reads many more kinds of text aloud. Measured end to end (each version's server speaks the same sentences, Whisper small transcribes them):

| Voice | Word error rate | Phrases heard as expected |
|---|---|---|
| English (alba) | 0.227 → 0.084 | 22/68 → 55/68 |
| French (estelle) | 0.336 → 0.118 | 20/70 → 48/70 |
| French (cloned voice) | 0.281 → 0.113 | 21/70 → 49/70 |
| Swahili (character error, spaces ignored) | 0.362 → 0.062 | 6/35 → 17/35 |

On a text-only check of 177 sentences in eight languages, 135 read better and none worse. `bench/normalize_quality.py` reproduces the measurement.

- **Dates and times:** abbreviated months and weekdays ("Mon., Jan. 6"), times with seconds, am and pm ("9:30 p.m."), months with a year, quarters ("Q3 2024"), decades ("the 1980s", "'90s"), short year ranges ("2010-15").
- **Amounts and measures:** durations ("2 h 30 min"), more units, scaled amounts ("$2.5M", "3 Mrd. €"), mixed numbers ("2 1/2 cups"), signs and multipliers ("+5 %", "×3"), scores and ratios after a cue word.
- **Codes and contacts:** postal codes, identifiers and codes after a cue word ("Order 12345", "flight UA123"), ISBN, card and IBAN shapes, phone numbers in each language's grouping, email addresses, links, handles, hashtags, versions, file names, street types ("123 Main St.", "12 av. Foch").
- **Bible references:** abbreviated books are written out before a chapter and verse ("Rom. 8:28" is "Romains huit, vingt-huit"), Roman numbered books in every form ("I Sam. 15:22", "II Cor.5:10"), French comma references with a verse range ("Actes 3,19-21"), glued forms ("(Jn.5.24)"), a space after ";" between chapters.
- **Swahili:** clock times are read the Swahili way ("07:00" is "saa moja asubuhi", "19:30" is "saa moja na nusu usiku"), with ranges and lists on one clock; thousands ("1.000", "2 500"), decimals, fractions ("nusu", "robo"), ordinals and Roman numerals with noun-class agreement ("Kidato cha nne"), titles, Congolese, Kenyan and Tanzanian currencies, Swahili Bible abbreviations.
- **Hausa:** clock times after a cue word ("ƙarfe goma da rabi"), dates, decimals, naira and kobo, fractions, ranges. Yoruba limits are documented.
- **Fixes:** numbers after "numéro" / "No." up to five digits read as cardinals ("cantique n° 125"); numbers after "[" are read whole; the hour word is said once ("à 10:30 heures"); runs of space-grouped numbers no longer slow down quadratically (1,600 × "1 000": 533 ms → 13 ms).
- **Kept as written when unsure:** ambiguous abbreviations, scores and postcodes without a cue word, ranges that can't be read on one clock. The normalizer still never adds or removes a sentence end. README, Text normalization.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.8.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.8`
