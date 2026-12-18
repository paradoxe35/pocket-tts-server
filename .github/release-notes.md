**Changes since 0.1.6**
- Bible references are read whole in every language with book data (en, fr, de, es, it, pt, nl, sw):
  - A numbered book reads as an ordinal before a chapter and verse: "I Jean 5:18" is "première Jean cinq, dix-huit", "II Peter 1:20" is "second Peter one, twenty", "1. Kor 13,4" is "erster Kor dreizehn, vier", "1 Juan" is "primera de Juan", "1 Yohana" is "Yohana wa kwanza". 2 and 3 John take a lone verse ("3 John 4" is "third John four").
  - More chapters after ";" are chapters, not clock times: "1 Jean 5:18; 6:10" is "… cinq, dix-huit; six, dix" (was "six heures dix"). Verse ranges, cross-chapter ranges, verse lists ("Rom. 8:28, 31, 35") and verse parts ("3:16a") are read too.
  - A comma between chapter and verse is read as one where the language writes it so ("Joh 3,16-18; 4,1" is "Joh drei, sechzehn bis achtzehn; vier, eins"), when it is sure to be a reference.
  - Abbreviations that are also first names ("Phil 4:13", "Matt 6:33", pt "Jo 3:16", it "Sal 22:18") are books before a chapter and verse, unless a time marker follows ("Phil 6:30 pm").
- Kept as before: clock times ("à 6:10", "1 Mar 10:30"), decimals and amounts ("3,16 €", "Tim 2,3", "Lukas 1,85 m"), counts and list markers ("zum 1. Mal", "2 John 3 times", "1. Romans 8:28"), and the sentence end after a reference.
- Limits: a full book name that is also a first name with a comma range stays as written ("Jean 3,16-18"; "Jean 3:16-18" is read); book abbreviations are not written out ("Rom." is not read "Romains"). README, Text normalization.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.7.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.7`
