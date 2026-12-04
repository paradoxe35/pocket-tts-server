**Changes since 0.1.1**
- Text normalization: before speaking, the server writes numbers, decimals, percentages, ordinals, years, dates, times, amounts, units, degrees, ranges, phone numbers, fractions, symbols (§, &, #, ~), Roman numerals, Bible references and abbreviations out as words in the model's language. "Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %" is read "Le vingt-cinq juillet mille neuf cent soixante-cinq, à douze heures trente, mille personnes, soit deux virgule cinq pour cent". It takes microseconds and leaves anything it is unsure of as written.
- Full support for English, French, German, Spanish, Portuguese, Italian and Dutch, with agreement where the language needs it ("vingt et une personnes", "una casa", "eine Person", "fünfte Klasse"), German "25. Juli" and "Ludwig XIV.", Brazilian "R$" amounts and "primeiro de janeiro", Dutch years ("negentienvijfenzestig").
- Partial support for Swahili (numbers, amounts, units, dates, ranges, abbreviations; times stay as written), and numbers, decimals and percentages in Hausa, Yoruba, Amharic and Tigrinya. The other Africa TTS languages are read as written: their numbers agree with noun classes or have several accepted forms.
- On by default. `TEXT_NORMALIZATION=false` turns it off; a request can choose with the extension field `text_normalization`. `GET /health` shows the setting, and `LOG_LEVEL=debug` logs the normalized text.
- README: a "Text normalization" section with the per-language support, the limits and the sources.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.2`
