# Pocket TTS Server

A fast, OpenAI-compatible text-to-speech server for Kyutai's
[Pocket TTS](https://github.com/kyutai-labs/pocket-tts), made for CPUs. One small binary (or
Docker image) that streams speech in 7 languages, plus Swahili and 91 other African languages
through AfriSpeech's Africa TTS, with voice cloning and a web demo.

- **OpenAI's API:** `POST /v1/audio/speech` (mp3, opus, flac, wav, pcm; chunked streaming or
  `stream_format: "sse"`), `GET /v1/models`, OpenAI's custom-voice endpoints. OpenAI's SDKs
  and any app with an "OpenAI TTS" setting work by changing the base URL. OpenAI's voice names
  (`alloy`, `echo`, `nova`, …) map to built-in voices.
- **Fast on CPU:** built on Kyutai's official Rust port, int8 weights, the models and voices
  kept in memory, audio streamed while it is generated: the first audio arrives in about
  **40–80 ms** and a request runs at **about 10× real time** on 4 threads.
- **Safe under load:** a bounded queue, parallelism and threads derived from the machine
  (cgroup limits included), CPU pinning, a memory guard, and 429s with `Retry-After` when full.
- **Numbers read as words:** dates, times, amounts and abbreviations written out in 12
  languages before speaking ("12h30" → "douze heures trente").
- **Everything from environment variables**, an optional API key, CORS, and a demo page at `/`.

![demo page](docs/demo.png)

## Quick start

With Docker:

```bash
docker run -d --name pocket-tts -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:latest
```

Or with the Linux x86_64 binary from the [latest release](https://github.com/paradoxe35/pocket-tts-server/releases/latest)
(the `-v2` archive on CPUs without AVX2):

```bash
tar xzf pocket-tts-server-v0.1.11-x86_64-unknown-linux-gnu.tar.gz
cd pocket-tts-server-v0.1.11-x86_64-unknown-linux-gnu
./pocket-tts-server
```

**The first start** downloads the models and voices into the data directory: about 2.7 GB for
the default 7 languages (about 0.4 GB for one). Downloads resume if interrupted, and later
starts take about a second. `GET /health` answers `"status": "ok"` once everything is loaded.

Then open <http://localhost:8000> for the demo page, or:

```bash
curl http://localhost:8000/v1/audio/speech \
  -H "Content-Type: application/json" \
  -d '{"model": "tts-1", "input": "Hello! This is Pocket TTS.", "voice": "alloy"}' \
  -o hello.mp3
```

Add `-H "Authorization: Bearer change-me"` when `API_KEY` is set.

## Main settings

All optional, as environment variables (`docker run -e MODELS=english,french …`):

- `API_KEY`: require `Authorization: Bearer <key>` on `/v1` (unset: open);
- `PORT`: the port to listen on (`8000`);
- `MODELS`: the languages to load (`english,french,german,portuguese,italian,spanish,dutch`; add `africa` for Swahili and 91 more);
- `DATA_DIR`: where models and voices go (`./data`, `/data` in Docker);
- `OFFLINE=true`: never download, use what is in the data directory.

All the others are under [Configuration](#configuration).

## Use it from an OpenAI client

Point any OpenAI SDK or app at `http://localhost:8000/v1`:

```python
from openai import OpenAI

client = OpenAI(base_url="http://localhost:8000/v1", api_key="change-me")  # any key when API_KEY is unset
client.audio.speech.create(model="tts-1", voice="alloy", input="Hello world!").write_to_file("hello.mp3")
client.audio.speech.create(model="french", voice="estelle", input="Bonjour à tous !").write_to_file("bonjour.mp3")
```

```js
import OpenAI from "openai";
import fs from "node:fs";

const client = new OpenAI({ baseURL: "http://localhost:8000/v1", apiKey: "change-me" });
const speech = await client.audio.speech.create({ model: "tts-1", voice: "nova", input: "Hi there!" });
fs.writeFileSync("hi.mp3", Buffer.from(await speech.arrayBuffer()));
```

## Models, languages and voices

`model` picks the language (`english`, `french`, `fr`, `africa-swh`, … or an OpenAI name such as
`tts-1`), `voice` a built-in voice, a cloned one or an OpenAI name (`alloy` is the model's native
voice).

<details>
<summary>Model ids, the 27 built-in voices, OpenAI voice names, Africa TTS and the model licences</summary>

`model` picks the language. It takes a model id (`english`, `french`, `german`, `portuguese`,
`italian`, `spanish`, `dutch`, any of Kyutai's configs such as `french_24l` or
`english_7m_2026-10`, or `africa-<code>` such as `africa-swh`), a language code (`en`, `fr`,
`sw`, …) or name (`Swahili`), or one of OpenAI's model names (see [Model aliases](#model-aliases)).

`voice` takes a built-in voice, a cloned voice's id (as a string or as `{"id": "voice_…"}`), or
one of OpenAI's names. `alloy` (OpenAI's default) is the model's native voice: `alba` in
English, `estelle` in French, `juergen` in German, `rafael` in Portuguese, `giovanni` in
Italian, `lola` in Spanish, `daan` in Dutch, the language's own voice in Africa TTS. The others
map to `ash`→paul, `ballad`→george, `cedar`→michael, `coral`→jane, `echo`→jean,
`fable`→charles, `marin`→mary, `nova`→eve, `onyx`→javert, `sage`→anna, `shimmer`→vera,
`verse`→marius. `VOICE_ALIASES` changes any of them.

The 27 built-in voices of Kyutai's demo work with every Kyutai model: alba, anna, azelma,
bill_boerst, caro_davy, charles, cosette, eponine, eve, fantine, george, jane, jean, javert,
marius, mary, michael, paul, peter_yearsley, stuart_bell and vera (English recordings), estelle
(French), juergen (German), rafael (Portuguese), giovanni (Italian), lola (Spanish) and daan
(Dutch).

| Model | Languages | Weights | Licence |
|---|---|---|---|
| Kyutai Pocket TTS (default) | English, French, German, Portuguese, Italian, Spanish, Dutch, and the larger `*_24l` and smaller English variants | [`kyutai/pocket-tts-without-voice-cloning`](https://huggingface.co/kyutai/pocket-tts-without-voice-cloning), or [`kyutai/pocket-tts`](https://huggingface.co/kyutai/pocket-tts) with `HF_TOKEN` | CC-BY-4.0 |
| AfriSpeech Africa TTS (opt-in: `MODELS=…,africa`) | Swahili and 91 more African languages, one voice each (two for 17) | [`AfriSpeech/africa-tts`](https://huggingface.co/AfriSpeech/africa-tts) | **CC-BY-NC-4.0, non-commercial** |

**Swahili** works through Africa TTS, a Pocket TTS model trained on IPA: the server converts
the text with [africa-g2p](https://github.com/AfriSpeech/africa-g2p)'s tables, as its authors
do. It is not in the default list because its licence forbids commercial use; enable it with
`MODELS=english,…,africa` (all 92 languages share one 440 MB model) or `MODELS=africa-swh`.
`GET /v1/models` lists every enabled language, and `GET /v1/audio/voices?model=…` its voices.

**The gender of the Africa TTS voices** (`"gender"` in the voice object) is that of the speaker
of each voice's prompt recording. 17 language voices come from the `africa-female-speech-v2`
dataset and are labelled `female` in AfriSpeech's `voices/voices.json`; the 75 others and the
17 second voices (`_2`, Bible readings) have no label. So each of the 109 recordings was also
measured: median pitch (Praat and YIN), formant spacing, and two speech classifiers
(`audeering/wav2vec2-large-robust-24-ft-age-gender` and a wav2vec2 gender classifier). 18
voices are female: the 16 labelled ones whose recording agrees (median pitch 184–244 Hz), `kea`
(160 Hz, both classifiers above 0.97 female) and `tir_2` (178 Hz, from the same female
dataset). The 91 others are male: the audEERING classifier gives each at least 0.83 male and
the other one agrees on all but `ada` (144 Hz, short formant spacing); their median pitch is
81–176 Hz, except `kab` (193 Hz, 0.999 male for both). `swh_2` is male (118 Hz). One label
disagrees with its recording: `ssw` is labelled `female`, but its prompt is a man's voice
(106 Hz, 0.999 male for both classifiers), so it is listed as `male`.

</details>

## Model aliases

OpenAI's model names (`tts-1`, `tts-1-hd`, `gpt-4o-mini-tts`, `pocket-tts`) work and pick the
model of the voice's language.

<details>
<summary>How an alias picks a model, and listing aliases in <code>/v1/models</code></summary>

An alias is another name for a model. Apps made for OpenAI often hard-code `tts-1` or
`gpt-4o-mini-tts` and give no way to change it, so the server accepts OpenAI's model names in
`POST /v1/audio/speech`: `tts-1`, `tts-1-hd`, `gpt-4o-mini-tts` (and its dated versions) and
`pocket-tts`.

An alias picks the enabled model of the voice's language: `tts-1` with `estelle` runs on
`french`, with `jane` on `english`, with `swh` on `africa-swh`. A cloned voice goes by the
`language` it was created with (or, without one, the first model that can speak with it). OpenAI's
voice names (`alloy`, `nova`, …) have no language, and neither does a voice whose language is not
enabled: those use the default model (`DEFAULT_MODEL`). A `VOICE_ALIASES` name has the language of
its voice.

`GET /v1/models` does not list the aliases, so that model pickers show only the real models
(languages). Set `LIST_MODEL_ALIASES=true` to list them too, each with `"alias_of"` set to the
default model. `GET /v1/models/tts-1` answers with the default model either way.

</details>

## API

OpenAI's `/v1/audio/speech`, `/v1/models` and custom-voice endpoints, streamed audio, and a few
extensions.

<details>
<summary>Endpoints, streaming, request fields and the voice object</summary>

The audio is sent as it is generated, with chunked transfer encoding: play `pcm` (16-bit,
24 kHz, mono), `wav`, `mp3` or `opus` as it arrives. With `"stream_format": "sse"`, the
response is OpenAI's server-sent events: `{"type": "speech.audio.delta", "audio": "<base64>"}`
then `{"type": "speech.audio.done", "usage": {…}}`. Long inputs are split into sentences, which
the model generates back to back.

Other request fields: `speed` (0.25–4, a time stretch that keeps the pitch), `instructions`
(accepted, ignored: Pocket TTS has no style prompt), `seed` (an extension, for repeatable
audio) and `text_normalization` (an extension, see [Text normalization](#text-normalization)). `aac` is the one OpenAI format the server does not encode.

All `/v1` endpoints require `Authorization: Bearer <key>` when `API_KEY` is set. Errors have
OpenAI's shape: `{"error": {"message": "…", "type": "invalid_request_error", "param": "voice", "code": null}}`.

| Method and path | What | |
|---|---|---|
| `POST /v1/audio/speech` | Speech from text | OpenAI |
| `GET /v1/models`, `GET /v1/models/{id}` | Enabled models (languages); OpenAI's names too with `LIST_MODEL_ALIASES=true` | OpenAI |
| `GET /v1/audio/voices[?model=]` | Built-in and cloned voices | extension |
| `GET /v1/audio/voices/{id}` | One voice | extension |
| `POST /v1/audio/voices` | Clone a voice from a recording | OpenAI |
| `DELETE /v1/audio/voices/{id}` | Delete a cloned voice | OpenAI |
| `GET /v1/audio/consent_phrases` | What the speaker reads for consent | OpenAI (shape: extension) |
| `POST /v1/audio/voice_consents` | Upload a consent recording | OpenAI |
| `GET /v1/audio/voice_consents`, `GET /v1/audio/voice_consents/{id}` | List (`after`, `limit`) and get consents | OpenAI |
| `POST /v1/audio/voice_consents/{id}` | Rename a consent (`{"name": …}`) | OpenAI |
| `DELETE /v1/audio/voice_consents/{id}` | Delete a consent | OpenAI |
| `GET /health` | Status, settings, queue and statistics (never needs the key) | |
| `GET /` | The demo page | |

A voice object:

```json
{"id": "estelle", "object": "audio.voice", "name": "Estelle", "type": "builtin", "language": "fr",
 "gender": "female", "license": "CC0-1.0", "created_at": 0, "models": ["french"]}
{"id": "voice_3f9c…", "object": "audio.voice", "name": "Narrator", "type": "audio_sample", "language": "en",
 "sample_duration": 14.2, "consent": "cons_81aa…", "created_at": 1796000000, "models": ["english", "french"]}
```

`GET /v1/audio/voices` returns `{"object": "list", "data": [voice…], "default_voice": "alba",
"openai_aliases": {"alloy": "alba", …}}`. Built-in voices have `"type": "builtin"`, cloned
ones OpenAI's `"audio_sample"`.

</details>

## Voice cloning

OpenAI's two steps: upload the speaker's consent recording, then a 10–20 s sample. Kyutai's
models need the gated weights (`HF_TOKEN`) to clone.

<details>
<summary>The cloning API, which models can clone, where voices are kept, requirements and consent</summary>

Cloning follows OpenAI's two steps:

```bash
# 1. The speaker reads the consent phrase (GET /v1/audio/consent_phrases) and you upload it.
curl localhost:8000/v1/audio/voice_consents -F name="Jane Doe" -F language=en -F recording=@consent.wav
# {"id": "cons_…", "object": "audio.voice_consent", "name": "Jane Doe", "language": "en", "created_at": …}

# 2. Upload 10–20 s of clear speech (3–60 s accepted; wav, mp3, flac, ogg, opus, webm, m4a).
curl localhost:8000/v1/audio/voices -F name="Jane" -F audio_sample=@sample.wav -F consent=cons_…
# {"id": "voice_…", "object": "audio.voice", "name": "Jane", "type": "audio_sample", "sample_duration": 14.2, …}

# 3. Speak with it.
curl localhost:8000/v1/audio/speech -H "Content-Type: application/json" \
  -d '{"model": "english", "voice": {"id": "voice_…"}, "input": "Hello!"}' -o jane.mp3
```

`POST /v1/audio/voices` takes `name`, `audio_sample` (a file), `consent` (a consent id;
required unless `REQUIRE_VOICE_CONSENT=false`), and the extensions `language` (shown in
listings and used by [model aliases](#model-aliases)) and `model` (the model to prepare it for
first; otherwise the default model, or the first model that can clone). `type: "prompt"` is
refused. The OpenAI SDKs work as is: `client.audio.voice_consents.create(...)`,
`client.audio.voices.create(...)`.

**Which models can use a cloned voice.** The voice object's `models` lists them. When no
loaded model can speak with cloned voices (for instance `english` and `french` without
`HF_TOKEN`), `POST /v1/audio/voices` creates nothing and answers a 400:
`{"error": {"message": "None of the models of this server can speak with cloned voices, …
HF_TOKEN …", "type": "invalid_request_error", "param": "audio_sample", "code":
"voice_cloning_unavailable"}}`. The same 400 comes when `model` names a model that cannot
clone. When only some models can (Africa TTS without `HF_TOKEN`), the voice is created for them,
and the response adds a `warning`: `"This voice works only with africa-swh. english, french
cannot speak with cloned voices: …"`. A speech request with a cloned voice on a model that
cannot use it gets a 400 with `"param": "voice"` and the reason.

Voices are kept in `VOICES_DIR` (`<DATA_DIR>/voices`): `voice_…/voice.json`, `sample.wav`, and
the voice state computed for each model, so a voice is never computed twice and survives
restarts. An audio file dropped in that folder (`narrator.wav`) becomes the voice `narrator`.

**How the recording is prepared.** Before the model hears it, the recording is trimmed of
silence at both ends, cut to at most 10 s at a pause between words, and brought to −27 LUFS
(ITU-R BS.1770-4 integrated loudness, with less gain when a peak would pass −1 dBFS).
`sample.wav` keeps the recording as uploaded. For Swahili spoken with voices cloned from French
recordings, this took the character error rate from 18–57% to 4–8% (see
[Collapsed generations](#collapsed-generations)). Voices cloned with 0.1.3 or earlier need
nothing: on first use, their state is computed again from `sample.wav`
(`state.<model>.v2.safetensors` replaces `state.<model>.safetensors`), except for a model that
cannot clone (Kyutai's without `HF_TOKEN`), which keeps using the state it has.

**Requirements and consent.** Kyutai's models clone voices only with the gated
[`kyutai/pocket-tts`](https://huggingface.co/kyutai/pocket-tts) weights: accept its terms on
Hugging Face and start the server with `HF_TOKEN`. Without them, the Kyutai models speak only
the built-in voices, and Africa TTS (if enabled) still clones. Kyutai's terms prohibit
*"voice impersonation or cloning without explicit and lawful consent"* and deceptive uses:
only clone your own voice or one whose speaker gave explicit, informed consent, and tell
listeners that the speech is synthetic.

</details>

## Collapsed generations

Now and then a generation collapses: silence, speech cut short, or babbling (often words of the
cloned recording) instead of the text. It happens mostly with cloned voices, such as a voice
cloned from a French recording that speaks Swahili. The server checks each chunk of a cloned
voice once it is generated and generates it again, up to twice, when it collapsed.

<details>
<summary>The check, its calibration, what it costs, and the measures for Swahili</summary>

**The check.** A chunk (a sentence, or a few short ones) collapsed when its seconds of speech
(20 ms frames above −50 dBFS) are under `letters / 40` or over `letters / 10 + 0.5`, counting the
letters and digits of the text the model reads (the IPA for Africa TTS), or when the model never
ended it. It is generated again with the next noise, at most `COLLAPSE_RETRIES` times (`2`), and
the attempt nearest to the limits is kept. Retries run in the request's slot, so they count
against `MAX_PARALLEL` like any generation. `GET /health` counts `chunks_checked`,
`chunks_regenerated` and `chunks_still_collapsed`, the log has a line for each, and
`LOG_LEVEL=debug` shows every check.

**What it costs.** A checked chunk is sent once it is whole, so the first audio comes after the
first sentence is generated: 360–600 ms (median) instead of 70–100 ms streamed. That is why it
guards cloned voices only (`COLLAPSE_CHECK=cloned`): `COLLAPSE_CHECK=all` checks built-in voices
too, and `COLLAPSE_RETRIES=0` turns it off.

**Calibration.** 150 sentences per language from [Tatoeba](https://tatoeba.org) (1 to 60 words,
and 10 paragraphs of 4 sentences), spoken by `alba` and `george` in English, `estelle` and
`charles` in French, `swh`, `swh_2` and six voices cloned from French recordings in Swahili: 1,800
generations, transcribed with [MMS](https://huggingface.co/facebook/mms-1b-all) (`eng`, `fra`,
`swh`). Normal speech (a character error rate under 20%) has 0.030–0.13 s of speech per letter in
all three languages, so one set of limits serves every model. Over the 1,363 normal one-chunk
generations (272 English, 249 French, 842 Swahili), none fails the check. Over the 1,040 chunks
of the built-in voices, one does: the last chunk of a paragraph by `swh_2`, which is garbled.
With `COLLAPSE_CHECK=all`, another 264 chunks of built-in voices passed it, none regenerated.
Of the one-chunk generations heard as collapsed (an error rate of 50% or more) with the cloned
voices, the check catches 36 of 81: silence, cut-short speech and babbling. The others say wrong
words in about the right time, which no duration check can tell.

**Swahili with voices cloned from French recordings.** Three
[LibriVox](https://librivox.org) recordings (public domain): 20 s of two readers, and the second
one 18 dB quieter between 1.5 s and 1 s of silence, as a phone records it. Character error rate
over the same 150 sentences, with the built-in `swh` and `swh_2` at 2.1% and 2.2%:

| Clone from | 0.1.3 | Prepared recording | Retries only | 0.1.4 (both) |
|---|---|---|---|---|
| Reader 1 | 18.3% | 4.2% | 15.8% | 4.2% |
| Reader 2 | 28.6% | 6.4% | 19.4% | 5.2% |
| Reader 2, quiet | 57.3% | 8.3% | 55.2% | 6.8% |

With 0.1.4, 4 of the 564 chunks of the three voices failed the check, and their second attempt
passed. With the recordings unprepared, 43 failed, 32 passed on a retry and 11 failed three
times.

</details>

## Text normalization

Pocket TTS reads text as written, so "1965", "12h30" or "2,5 %" come out badly or not at all.
Before speaking, the server writes numbers, dates, times, amounts, units, durations, symbols, Roman
numerals, abbreviations, email addresses and links out as words in the model's language:

> Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %, et/ou Louis XIV, § 53, Apocalypse 1.1-20.
>
> Le vingt-cinq juillet mille neuf cent soixante-cinq, à douze heures trente, mille personnes,
> soit deux virgule cinq pour cent, et ou Louis quatorze, paragraphe cinquante-trois,
> Apocalypse un, un à vingt.

It also writes words in capitals as normal writing, in every language with case: the voices learned
from normally written text and read capitals letter by letter or with a foreign accent. A sentence
in capitals becomes sentence case ("AVIS AUX LOCATAIRES : L'EAU SERA COUPÉE." is "Avis aux
locataires : l'eau sera coupée."), and a long word in capitals inside a normal sentence is
capitalized ("le SEIGNEUR vivant", "JÉSUS-CHRIST", "L'ÉTERNEL" are "le Seigneur vivant",
"Jésus-Christ", "l'Éternel"). A clause in capitals for emphasis inside a normal sentence, of three
words with a long one or none that cannot be read, or of two of four letters or more or common words
("PAS SUPPORTER" is "pas supporter"), apart only by spaces, commas, apostrophes and brackets, is
written in lowercase ("qui ont dit : MAIS MON PÈRE L'A RÉVÉLÉ, et SUR CETTE PIERRE (LA RÉVÉLATION)
JE BÂTIRAI MON ÉGLISE" is "… mais mon père l'a révélé, et sur cette pierre (la révélation) je
bâtirai mon église"); a short word in it that is not a common word of the language may be an acronym
and stays as written ("the UK AND USA TEAM" is "the UK and USA team", "L'UE ET L'ONU" is "l'UE et
l'ONU"), and the common words get their written form ("DER WEG" is "der Weg", "CA VA ETRE" is "ça va
être"). One or two common words of four letters or fewer in capitals inside a normal sentence get
their written form too ("ce ne sont PAS trois" is "ce ne sont pas trois", "the Godhead as ONE GOD"
is "the Godhead as one God", "der HERR" is "der Herr", "NAO sei" is "Não sei"), unless it is one
alone that is mostly an acronym ("the US economy", "the IT department", "die TU Berlin", "a IA").
Other acronyms of four letters or fewer ("ONU", "FBI", "OTAN", "OCDE"), words without a vowel
("SNCF") or with a digit ("MP3"), lists of acronyms ("ADN, ARN ET VIH."), initials, links and mixed
case ("iPhone", "PDFs") stay as written, and so do Roman numerals where they are sure to be ones
("CHAPITRE III", "LOUIS XIV"); a word in capitals that starts a book name of the language, before a
chapter and verse, is capitalized as a book, even abbreviated ("ROM. 8:3" is "Rom. 8:3", "AP 22:18"
is "Ap 22:18" in Spanish), while other words stay as they are ("USA 3:2", "FBI. 3:15") and so does a
common word before a time ("DE 10:30" in Spanish). The voices, measured with Whisper, read acronyms
of four letters better in capitals, words of five letters better in lowercase, a clause for emphasis
best all in lowercase, and a short common word for emphasis as written (heard right 95% of the time
written normally against 67% in capitals, and 94% against 62% for words of two letters).

<details>
<summary>Per-language support, turning it off, the request field, limits and sources</summary>

It is on by default. `TEXT_NORMALIZATION=false` turns it off for the server, and a request can
choose for itself with the extension field `text_normalization` (`false` reads that input as
written, `true` normalizes it even when the server's setting is off). `GET /health` shows the
server's setting, and `LOG_LEVEL=debug` logs each normalized text. It takes microseconds (about
7 µs for a sentence, 0.3 ms for 4,000 characters).

| Language | Support | What is read |
|---|---|---|
| English (`en`) | full | numbers, decimals (".5" is "point five"), percentages, ordinals ("1st"), years ("nineteen sixty-five"), decades ("1960s", "the '60s"), ranges of years ("1965-66"), dates ("2024/12/25"), months with a year ("12/2024"), quarters ("Q3 2024"), abbreviated months and weekdays next to a date ("Mon, Dec. 25"), times, with seconds ("1:30:45") and the half of the day ("10:30pm", "9am-5pm", "noon-2 p.m."), amounts in €, $, £ and CFA francs, with a scale or a code ("$1.2M", "€2.5k", "$5-10", "USD 100", "1,99 €"), units (metric, "ft", "in", "lb", "mph", "GB", "GHz", …), durations ("1h 20min", "1 h 20 min"), degrees, ranges, phone numbers ("call 555-1234", "(812) 282-1234", "1-800-555-0199 ext. 12"), postal codes ("ZIP 47130", "Jeffersonville, IN 47130"), identifiers digit by digit ("ID 12345", "order No. 12345678", ISBNs, payment cards, IBANs), codes after a word such as "flight" or "gate" ("flight UA123", "Gate B12", "Room 4B"), fractions and mixed numbers ("2 1/2" is "two and a half"), symbols (§, &, #, ~, ±, and +, -, =, ×, <, >, ≤, ≥, ≠ between numbers), multipliers ("5x", "×2"), "24/7" and "50/50", scores and ratios ("won 3-1", "aspect ratio 16:9", "2:1 odds"), Roman numerals ("Henry VIII", "19th century"), Bible references ("John 3:16"), abbreviations, email addresses and links ("first.last@mail.com" is "first dot last at mail dot com", "https://www.example.org/a" is "w w w dot example dot org slash a"), handles and hashtags ("@jane_doe", "#BlackLivesMatter" is "hashtag Black Lives Matter"), versions ("v2.3.1" is "version two point three point one"), file names ("report.pdf" is "report dot PDF"), street types ("123 Main St., Apt. 4", "5th Ave.", "Oak Dr.") |
| French (`fr`) | full | the same, with "12h30" ("10:30 heures" is "dix heures trente", the word said once), "midi-14h", "T3 2024", agreement with feminine nouns ("vingt et une personnes"), ordinals ("1er", "XIXe"), phone numbers by pairs ("Tél. : 0612345678"), postal codes by département ("75001 Paris" is "soixante-quinze zéro zéro un Paris"), "Jean 3.16" references, "1,2 M€", "3 Md$" and "2,5 k€", "3 ans 1/2" ("trois ans et demi"), "jean@mail.fr" ("jean arobase mail point fr"), "barre oblique", "tiret bas", "12 av. Foch", "12 bd Voltaire"; the traditional spelling ("vingt et un") |
| German (`de`) | full | the same, with "25. Juli" and declined ordinals ("am fünfzehnten", "fünfte Klasse", "im dritten Quartal", "am Mo., 6. Jan." is "am Montag, sechsten Januar"), "12.30 Uhr", "die 60er Jahre", "1960er-Jahre", "eine Person", "Ludwig XIV.", "1 Mio. €" ("eine Million Euro"), "10115 Berlin" and "030 1234567" digit by digit, "2 1/2" ("zweieinhalb"), scores with a colon ("gewann 3:1"), "max@web.de" ("max at web Punkt de"), "Schrägstrich", "Hauptstr. 5" ("Hauptstraße fünf") |
| Spanish (`es`) | full | the same, with agreement ("una casa", "veintiún dólares"), "17 h" and "9h30" ("diecisiete horas"), "T3 2024", "1.º", regnal ordinals ("Felipe II"), "arroba", "barra", "guion bajo", "C/ Mayor" ("calle Mayor"), "Pza.", "Ctra." |
| Portuguese (`pt`) | full | the same, with agreement ("duas pessoas"), "R$" amounts, "1000-001 Lisboa", "CEP 01310-100" and "(11) 91234-5678", "primeiro de janeiro", "T3 2024", "arroba", "barra", "underline" |
| Italian (`it`) | full | the same, with agreement ("una casa"), "da uno a venti" ranges, "XIX secolo", "Q3 2024" and "T3 2024", "chiocciola", "trattino basso", "V.le", "P.zza", "P.za", "P.le", "C.so" |
| Dutch (`nl`) | full | the same, with years "negentienvijfenzestig" and "duizend tweehonderdvierendertig" for other numbers, "2 1/2" ("tweeënhalf"), "Q3 2024", "1012 AB Amsterdam" and "06-12345678", "apenstaartje", "schuine streep", "Kerkstr. 12" ("Kerkstraat twaalf") |
| Swahili (`swh`) | partial | numbers, decimals ("2.5" and "2,5"; "1,000", and "1.000" where the point cannot be a decimal one, and "1 000" are a thousand), percentages, amounts (currency first: "dola milioni moja nukta tano", and "$1.5M"), shillings ("KSh 500" and "KSh. 500/=" are "shilingi za Kenya mia tano"), Congolese francs ("5.000 FC" is "faranga za Kongo elfu tano"), units, fractions ("1/2" is "nusu", "3/4" "robo tatu"), ordinals ("7e", "7th" are "wa saba", "Darasa la 7th" "Darasa la saba"), Roman numerals after a name or a noun ("Louis XIV" is "Louis wa kumi na nne", "Kidato IV" "Kidato cha nne"), clock times the Swahili way (below), minutes and seconds, dates and months with a year ("12/2024"), ranges, mixed numbers ("mbili na nusu"), references, with abbreviated books ("Yoh 3:16" is "Yohana tatu, kumi na sita", "Yoh 10:30 asubuhi" a time; one that is also a name stays a name before a time, "Zamu: Isa 10:30"), phone numbers after a country code ("+255 712 345 678", its groups no thousands), abbreviations ("Dr.", "Mch.", "Mhe.", "Mwl."); links stay as written |
| Hausa (`hau`) | partial | numbers, decimals ("2.5"), percentages, naira amounts ("₦500.50" is "naira ɗari biyar da kobo hamsin"), halves and quarters ("2 1/2" is "biyu da rabi"), clock times after "ƙarfe", a weekday or a word of time, or with "am" or "pm" ("ƙarfe 10:30" is "ƙarfe goma da rabi", "ƙarfe 16:51" "ƙarfe biyar saura minti tara na yamma"; "Yohanna 3:16" stays, as the books of the Bible are not listed), dates ("25/12/1965" is "ashirin da biyar ga watan Disamba, …"), ranges ("zuwa") |
| Yoruba, Amharic, Tigrinya (`yor`, `amh`, `tir`) | partial | numbers, decimals and percentages only; Yoruba whole numbers up to 100 (its counting by twenties has several accepted forms past that, and a number after a noun, as in times and amounts, takes another form) |
| The other Africa TTS languages | none | text as written |

Swahili counts the hours from 6 o'clock, and the normalizer reads clock times that way: "07:00" is
"saa moja asubuhi", "13:00" "saa saba mchana", "19:30" "saa moja na nusu usiku", "00:00" "saa sita
usiku"; the minutes are "na dakika kumi", "na robo" (:15), "na nusu" (:30), and past the half the
next hour less the rest ("08:45" is "saa tatu kasorobo asubuhi", "08:55" "saa tatu kasoro dakika
tano asubuhi"; the University of Kansas course writes "kasororobo", the code the common
"kasorobo"). The part of the day comes from the 24-hour clock: alfajiri from 4 to 6, asubuhi from 7
to 11, mchana from 12 to 15, jioni from 16 to 18, usiku from 19 to 3 (the table of that course). It
is said only where the clock is sure: a leading zero, an hour of 0 or 13 to 24, or "am" or "pm"
("10:30 pm"); "Kikao ni 1:00" is "saa saba", without it. A range or a list of times is read on one
clock: all on the 24-hour one with their parts of the day when one time is sure ("Ofisi saa
9:00-17:00" is "saa tatu asubuhi hadi saa kumi na moja jioni"), else each time as if alone, after
the "saa" of the first ("Ofisi saa 8:00-12:00" is "saa nane hadi saa kumi na mbili"). "saa" before
an hour of 1 to 12 that is not sure ("saa 6:10", "saa 12:30") means the text already counts the
Swahili way, so the hour is read as written ("saa sita na dakika kumi"). A part of the day written
after a time, or after one time of a range ("2:00-4:00 asubuhi", "3:00 usiku hadi 5:00"), stays and
decides for all its times: they are read as written when it names them on the Swahili clock ("saa
2:00 asubuhi" is "saa mbili asubuhi", 8 a.m.), converted when it may say them on the 24-hour or the
12-hour clock ("5:00 alfajiri" is "saa kumi na moja alfajiri", "10:30 usiku" "saa nne na nusu
usiku"), and left as written otherwise ("14:00 asubuhi", "8:00 hadi 10:00 jioni"). A time before
"dakika" or "sekunde" is a duration and one after "matokeo" or "mabao" a score: they stay as
written. "saa 2" alone is a number, which is also a duration of two hours, and a time with seconds
stays as written. The period at the end of "a.m." or "p.m." stays only where it may end a sentence,
at the end or before a capital, as that of "etc." does. After a book, chapters and verses chain
with "na" as with ";" ("Yohana 3:16 na 4:12"), and a thousand with a point is no verse ("Petro
1.000" is "Petro elfu moja").
Swahili texts write numbers both the English and the French way: a comma before three digits separates thousands ("2,500") and before other counts is the decimal point ("2,5"); a
point separates thousands only where it cannot be the decimal point, before more groups
("1.000.000"), a decimal comma ("10.000,50") or a group ending in "00" ("1.000", "5.000 FC"), and is
the decimal point otherwise ("2.375", "42.195 km", "$1.999"). After a book of the Bible or the start
of its name, "3,16" is no decimal and stays as written ("Yohana 3,16", "Yoh 3,16"), and "1/2" after
"tarehe" is a date ("tarehe moja Februari").

Why the other Africa TTS languages are not normalized: in the Bantu languages (Zulu, Xhosa,
Kinyarwanda, Lingala, Shona, …) numbers agree with the noun class of what is counted, so a
number cannot be spelled without parsing the noun; others count by twenties or fives with
several accepted forms, or mark tone in ways their G2P tables need exactly; and for most there
is no reviewed source of number words to test against. A wrong reading is worse than the digits,
so they are left as written.

**Limits.** The normalizer only rewrites what it recognizes and leaves everything it is unsure of
exactly as written: tokens that do not end on a word boundary ("v1.2.3-beta", "COVID-19", "x86_64"),
ambiguous dates (an English "03/04/2024"), times in languages without a clock reading. It
reads one sentence at a time without parsing it, so agreement and case come from short word lists: a
noun missing from them gets the default form ("eins" for a German "1" before an unknown word). A
chapter and verse ("John 3:16") needs a known book name or abbreviation, or the start of one before
a period ("Rom. 8:28"), or numbers that cannot be a time ("Baruch 3:5", "Psalm 119:105"); a
capitalized word before "9:00" otherwise reads as a time. An abbreviation that is also a first name is
a book before a chapter and verse ("Phil 4:13") unless a time marker follows ("Phil 6:30 pm") or the
minutes are "00", but a decimal stays one after it ("Tim 2,3"). After a book, a reference goes on through
verse ranges and lists, and more chapters after a semicolon ("1 John 5:18; 6:10" is "first John
five, eighteen; six, ten", and "5:18;6:10" gets its space), and the letter of a part of a verse is
not read ("3:16a"). Before its chapter and verse, an abbreviation is read as the book's name, from
the usual abbreviations of each language (KJV in English, Segond in French, Luther in German,
Reina-Valera in Spanish, …) or as the one book whose name it starts before a period ("Rom. 8:28" is
"Romans eight, twenty-eight", "Apoc. 13:3" "Apocalypse treize, trois", "Jn 3:16" "John three,
sixteen", "1 Cor 13:4" "first Corinthians thirteen, four"); alone ("Rev.", "Mt. Everest"), before
a number that is no reference ("Col. 3") or as a first name without a period ("Phil 4:13") it
stays as written, and so does the start of several books ("Jo. 3:16"). In the
languages with a decimal comma, "3,16" after a book is a chapter and verse only after an
abbreviation that is no word ("Joh 3,16", "Jn 3,16") or a numbered book, when another chapter
follows ("Johannes 3,16; 4,1"), or when more verses of the chapter follow ("Röm 8,28.31",
"Actes 3,19-21", "Lc,17,28-37"); in a falling range ("Marc 12,50-15"), alone after a name that may be a first name ("Markus 2,3", "Jean
12,5"), running into another chapter after one ("Lukas 1,7-2,3"), and before a unit, a currency or
a percentage, it stays a number; "3.16" after a book name or abbreviation is a chapter and
verse there, even glued to an abbreviation ("Jean 3.16", "(Jn.5.24)" is "(Jean cinq, vingt-quatre)"),
while English keeps it a decimal ("John 3.16"). With a space at its separator, as some books write
it ("(I Pierre 5: 7)", "(I Jean 1 :9)", "(II Cor 5. 18-19)", "I Jean 1, 9"), a chapter and verse
after a book is one before punctuation or the end of the text, and before a word only with a colon
after a numbered book or an abbreviation ("Lisez I Pierre 5: 7 ce soir"): after a period it is one
only after a range or list of verses ("Jean 11. 25-26", "6. 37 & 44") or before a closing bracket or
quote, a semicolon, a comma, a colon or "&" ("(Jean 5. 18)"), as in "Jean 5. 18." or "Jean 5. 18
hommes" the period may end a sentence; with minutes "00" or a time marker after it, it is a time
("Rom. 5: 00"). A chapter glued to the name of a book ("Romains7:1", "I Pierre1:3") or after an
elided article ("d’Actes 2.38") is one too. After an abbreviation without its period, a chapter that
starts with a zero is a time ("Eph 07:30"), and after a period "2.0", four digits and three past the
176 verses of the longest chapter or before a measure stay numbers ("Gen 2.500", but "Ps 119.105");
after an article, an abbreviation that is also a word or a name is one ("le Mal 10:30"). In French,
a first name that also abbreviates a book ("Dan", "Mark", "John") is one before a time only where it
is cited: after a bracket, or in brackets after "cf.", "Saint" or a reference and a semicolon or a
comma ("(Mark 4:20)", "(Saint Luke 8:14)", "(Jean 3:16, John 5:24)", but "avec Dan 10:30" and
"(Salle 3, Mark 10:30)"); and before a chapter and verse with a period ("Dan 10.7"), where French
writes no decimal. The number of a book ("1", "I", and "1." in German) is read as the language names
it ("première Jean", "erster Korinther", "primera de Juan", "Yohana wa kwanza") only before a known
book, in any of its forms ("I Sam. 15:22" is "premier Samuel quinze, vingt-deux", "II Cor.5:10"
"deuxième Corinthiens cinq, dix", and up to "5. Mose 6,4" "fünfte Mose sechs, vier"), and its
chapter and verse, or a verse alone after 2 and 3 John at the end or before punctuation ("3 John 4."
is "third John four.", not "2 John 3 times"), or a chapter alone there, after a Roman or an Arabic
numeral ("(II Tim. 3)" is "(deuxième Timothée trois)", "Il a vu 2 Pierre 3." "Il a vu deuxième
Pierre trois."; the English "I John 3" stays, as "I" is a word), so that "I John went", "3 Kings 2
days" and "1 Mar 10:30" stay as they are. Abbreviations that are also words, names or weekdays name
a book only after its number ("II Roi 2:11" is "deuxième Rois deux, onze", "I Tim 3:16" "première
Timothée trois, seize"; "Le Roi 10:30" and "Tim 10:30" stay times). A book written as an abbreviated
weekday or month ("Sam.", "Mo.") is one only with a number of its parts and before no time with "00"
minutes or a time marker ("3 Sam. 10:30" and "1 Sam. 10:00" stay times, "Lisez 1 Sam. 15:22" is a
reference, as no weekday follows its day); after a word, a clock time after a month stays a date and
a time ("le 2 Mar. 10:30"), and so does one with a colon in German, which writes verses after a
comma ("jeden 1. Mo. 19:30", but "1. Mo. 3,15" is "erste Mose drei, fünfzehn"). It never adds or
removes a sentence end. An abbreviated month is read only next to a day or before a year ("Dec. 25,
2024", "25 déc. 2024", "on 5 Dec we met", "Jan 2024"); before a day the date must end there or a
year follow, so that a sentence after it stays one ("I spoke with Jan. 3 of us agreed"), and one
that is also a word needs a year ("mar", "set", French "sept": "Fuimos al mar. 3 niños", "Il 2 set"
stay); a capitalized one inside a sentence is a name (Dutch "met Jan 3 keer"). An abbreviated
weekday is read only before a date ("Mon, Jan 6", "mar. 5 nov." is "martes"). A duration has two
parts or more, the larger first ("1 h 20 min"), joined by "e" or "y" in Portuguese, Spanish and
Italian ("duas horas e trinta minutos"); "2h30" stays a time or as written, "m" is minutes only
after hours ("1h20m", not "100 m 10 s"), and "h" after a word of time stays a time ("at 11h", "um 12
h"). "s" alone is seconds only after a decimal or in a duration ("1.5 s", "1 min 30 s", not "the
1920 s"), "L" is no liter (only "l"), and a unit symbol that is also a word is a unit only after
another unit ("6 ft 2 in", not "3 in the box" or "the goalie let 4 in."), or for a unit of time not
before a number (Dutch "90 min", not "5 min 3"); the period of a unit written as an
abbreviation ("min.", "ft.", not "km") before a lowercase word goes
("5 min. then left"). A scale written as a symbol is read only with a currency ("$1.2M", "1,2 M€",
"R$ 3 bi", not "1,2 M" or "5M people"), a letter alone only right after the number or before the
currency ("$5 M. Dupont" stays), and a thousand is multiplied out ("€2.5k" is "two thousand five
hundred euros"); two digits after the separator that is not the language's decimal one are cents
only next to a currency ("1,99 €" in English, "1.50 $" in French). A hyphen between numbers with
spaces is a minus only next to "=", "+", "×", "*" or "−" ("10 - 3 = 7"), and stays otherwise ("10 -
20", "4 - 4 - 2", "9:00 - 17:00"); "x" or "×" between numbers with spaces is the language's word for
sizes ("1920 x 1080" is "nineteen twenty by one thousand eighty", French "sur", Dutch "bij") and
"times" only next to another of those signs ("3 x 5 = 15"); "×2" is "times two" but "x2" stays, as it
may be a variable or a model ("x86", "the Nikon x7"), and "5x" is read only right after the number
("4x4" stays); "<", ">" and the others are read only between numbers, so "<5" stays. A score is read
only next to a word of scores ("won 3-1", "a 3-1 win", "gewann 3:1", and a list after it: "won 6-4,
6-3"); one with a hyphen is not before another word, which makes it a range ("verloren 2-3 Spiele",
"won 3-1 at home" stays), unless it is a word of scores ("a 3-1 win"), and one with a colon is not a
clock time ("Stand 15:30" is a time) unless a verb of winning comes before it and both numbers
have two digits ("Kiel gewann 21:19", but "won 1:30", "lost 2:15" and "gagné 10:30 du matin" are
times). A ratio is read next to a word of ratios ("aspect ratio 16:9",
"2:1 odds", "a ratio of 3:1"; "16:9" alone stays, "Maßstab 1:10"); neither is read after a book or a word of time,
or before a time marker ("Mark 3:1", "at 16:30", "Score 3:30 pm"). A mixed number is a whole number of
up to three digits and a half, a third or a quarter ("2 1/2", "2½"; "In 2020 1/3 of" stays a
fraction), with a noun or a unit between them in French only ("3 ans 1/2", "3 kg 1/2" is "trois
kilogrammes et demi", but "3 et 1/2" is not one; "1 1/2 litre" is "un et demi litre", and "demie"
needs a noun the normalizer knows as feminine); in Spanish and Portuguese a half agrees with a
feminine noun it knows after it ("2 1/2 tazas" is "dos y media tazas", "2 1/2 xícaras" "duas e meia
xícaras"). A decimal without its zero is read only with a
decimal point, before the end, punctuation, a unit or a percent sign (".5", ".5 km"; ".22 caliber"
and a French ",5" stay). A time with seconds ("1:30:45") is a clock time ("at 13:30:45" and "the 13:30:45 train" are
"thirteen thirty and forty-five seconds", and in Spanish, Italian and Portuguese the hour, then the
minutes and seconds as a duration: "a las trece, treinta minutos y cuarenta y cinco segundos"),
and a duration, without its parts at zero, after a word of duration, before a word such as "long",
or past 23 hours ("ran it in 2:05:00" and "It took 2:00:00" are "two hours five minutes" and "two
hours", "1:02:33 long", "en 2:05:30", "lasted 25:10:00"), but never after a word of time ("at
13:30:45 in London", "um 13:30:45 nach Hamburg"); past 24 hours after a word of time it stays ("at
25:00:00"), and
next to a word of ratios it stays ("ratio 1:10:20", "10:10:10 fertilizer", "NPK 20:20:20"). A
range of times ends at its second time ("9:00-17:00-18:00" stays). "am" and "pm" after an hour of 1
to 12 are written "AM" and "PM", which the voices read letter by letter ("10:30pm" is "ten thirty
PM", "9am-5pm" is "nine AM to five PM"), and "a.m." and "p.m." stay as written ("9 a.m.-5 p.m.",
"noon-2 p.m.", "midi-14h"); after a book, "6:30 pm" is a chapter and verse ("John 6:30 pm"), but
not after a first name ("Phil 6:30 pm"). In Spanish, "h" after an hour is "horas" ("de 9 a 17 h",
"a las 17:00 h"). A month with its year needs the month in two digits and a year from 1000 to 2099
("12/2024", not "1/2024", which may be a fraction, nor "12/25"); a quarter needs a year ("Q3 2024",
"T3 2024" in French, Spanish, Italian and Portuguese, not "Q3" or "un T3"), is capitalized at the
start of a sentence ("Third quarter of twenty twenty-four"), takes "the" in English after a
preposition ("in the third quarter", but "Apple's third quarter"), and is a name after a capitalized
word other than a common word that starts the sentence, or after an indefinite article ("the Audi
Q3 2024", "Tesla Q3 2024", "un T3 2024 à louer", but "In Q3 2024"). An English decade of four digits runs from 1100 to 2090 ("1960s", not "1000s of people"),
and one of two digits needs an apostrophe, a word such as "the", "her" or "late" before it, or
another decade ("the 90s", "'60s", "the mid-60s", "the 50s and 60s", "1960s-70s" is "nineteen
sixties to seventies"; not "wait 30s" or "45s"); the German "60er", "1960ern" and "5er" are read
with any number. A range of years whose last is written with two digits is read only when they
cannot be a month ("1965-66", "2024-25", "1999-00"; "2010-11" may be November 2010 and stays), the
last as its two digits in English ("nineteen sixty-five to sixty-six") and as the whole year in the
other languages. A postal code is read only after a word such as "ZIP", "code postal", "PLZ", "CAP"
or "CEP", after a US state and a comma ("Jeffersonville, IN 47130", the state in capitals, which
the voices read letter by letter), or, in the other languages, at the start of a line or after the
comma after a street with its number, before a city that ends the line ("75001 Paris", "Hauptstr.
5, 10115 Berlin", "12 rue de la Paix, 75002 Paris", "1012 AB Amsterdam"; not "Im Jahr 2024, 12345
Menschen, die kamen", "10117 Berlin, Deutschland", nor a round thousand, "20000 Ajaccio"): digit by digit with its letters as written, and in French the département as a number
and then the digits ("soixante-quinze zéro zéro un"); a number alone stays one ("47130 people"). An
identifier is read digit by digit, a pause between its groups, after a word such as "ID",
"account", "Konto", "#", or, written with its capital, a word that is also a verb before a
count ("Order", "Compte", "Pedido"), when it has five digits or more ("ID 12345", "Ref: 2024-00123",
"Order 12345 shipped"; "ID 1234", "order 12345 units" and "la commune compte 12345 habitants"
stay numbers). After a word for "number" ("No.", "n°", "Nr.", "número"), a house, hymn or page
number of up to five digits is a number ("au numéro 13104", "cantique numéro 125", "N° 12345" is
"numéro douze mille trois cent quarante-cinq"), and an identifier with six digits or more, a
leading zero, a hyphen or such a word before it ("n° 123456", "n° 00123", "commande n° 12345",
"order No. 12345"). Without a word, an identifier is read as an ISBN with
its hyphens ("978-3-16-148410-0"), a payment card in groups ("4111 1111 1111 1111", but not four
years) or an IBAN by groups of four ("FR76 3000 …" is "FR seven six, three zero zero zero, …", and
a word in capitals after it stays one: "… 189 EUR"). A
code of capitals and digits is read only after a word such as "flight", "gate", "room", "seat",
"vol", "Gleis" or "vuelo" ("flight UA123" is "flight UA one two three", "Gate B12" is "Gate B
twelve"), its number digit by digit past two digits, so "MP3", "COVID-19", "G7" and "A4" stay as
written, and so does a number alone ("Room 101", "flight 2490"). A number of up to four digits
with one capital glued to it, after "#", a word for "number", a counting noun, an abbreviation
read before a number as written or the word it stands for ("n°", "No.", "numéro", "chapitre", "p."
and "page" in French; not "no 5G" or "n 12A"), or after another of the same series in a list,
is the number and then the letter ("No. 132A" is "number one hundred thirty-two A", "n° 101A/101B"
is "numéro cent un A et cent un B", "pp. 12A-13B" is "pages douze A à treize B", "No. 12A or 12B"
is "number twelve A or twelve B"; "No. 12A and 3D glasses" keeps "3D", whose number is smaller);
alone it stays as written ("132A", "4K", "220V"). A phone number has three groups
or more ("555-123-4567", "06 12 34 56 78", "06.12.34.56.78"), two after a leading zero ("030
1234567", "06-12345678"), its area code in brackets before two groups or a number after a zero
("(812) 282-1234", "(030) 1234567"; not a year, "(2024) 12 345 people"), or a leading "1"
("1-800-555-0199"), and any shape after a plus sign or a word such as "call", "phone", "Tel." or
"teléfono" ("call 555-1234", "Tel. 612 345 678"; alone, "250-1450 calories" is a range and "612
345 678" a number written with spaces); its extension is read in English ("ext. 12" and
"x12" are "extension twelve"), and "Tel." and "Tél." are read as the word.
The units are each language's ("Go" in French, "GB" in every language). After
a decimal the unit is plural, but singular below two in French, as the Académie française and the
OQLF have it ("1,80 m" is "un virgule quatre-vingts mètre"); a word after the number such as
"million" is read as written. Case is restored without a dictionary: a sentence in capitals loses its
proper nouns' capitals ("PARIS" is "paris") and German nouns are lowercased with it; an acronym of
five letters or more that reads as a word is written as one ("UNESCO" is "Unesco"), and a word of
four letters or fewer that is not a common word stays in capitals ("la CÈNE"); a common word alone
is written as one even when it is an acronym, unless the language lists it as mostly one (English
"US", "IT", "WHO", "OR", "PA", "AD", "UPS", "MA", "SAT", French "SA" and "CE", German "TU", Italian
"AI" and "CE", Portuguese "IA"; an unlisted one is written as a word, "Bangor, ME" is "Bangor, me"
and the Dutch "het OM" is "het om"), and two listed acronyms next to each other stay as written,
even for emphasis ("US OR them"); English contractions and Italian ones like "C'È" are common words
too ("I DON'T know" is "I don't know"), and a common word that is also a Roman numeral stays in
capitals (Italian "Non CI credo"); a clause in capitals for emphasis loses the capitals of its names
too ("L'ÉTERNEL DES ARMÉES" is "l'éternel des armées") and of its acronyms of four letters that read
as words ("NATO TROOPS" is "nato troops", which the voices read as well as in capitals), even one
that is spelled ("ISBN NUMBER" is "isbn number"); a short acronym that is also a common word is
lowercased in it ("THE US ARMY" is "the us army", which the voices still read "U.S.", and "THE IT
TEAM" is "the it team"; so are "THE PA SYSTEM", the German "TU BERLIN" and the Portuguese "A IA
GENERATIVA", which the voices read "ia" in capitals too), while a rare word of two letters or of
three starting with a vowel stays as written, as it may be an acronym (the lists of common words of
up to four letters are taken from the 10,000 most frequent words of each language on Tatoeba with
the case they mostly have inside a sentence, so a German "ARM" is "Arm" even when it means "poor",
and they match words written without their accents, "NAO" is "não"); only English, French, German,
Spanish, Italian, Portuguese and Dutch have these lists and clauses for emphasis; a word in capitals
joined by other signs is apart ("CTRL+ALT+DELETE" is "CTRL+ALT+Delete"); in a phrase of two words in
capitals with one of three letters or fewer, that one stays as written when it is not a common word
("IBM RESEARCH" is "IBM Research"; a listed acronym next to a long word is read as a word, "IT
DEPARTMENT" is "it department", as "SA PROPRE" is "sa propre"), and so do two short words that are
not both common words ("IBM PC"); a list of common and long words is a clause ("BEIDES, HERR UND
CHRISTUS" is "beides, Herr und christus"); a word in capitals that is the whole text stays as
written ("NON.", "WHY?"), and so does a hyphenated one ("LUI-MÊME"); a short sentence in capitals
with an acronym that cannot be read as a word stays as written ("THE FBI IS HERE."); a name before a
Roman numeral is capitalized even when it is a noun ("LA PAGE XII" is "La Page XII"); a month away
from a number is lowercased in a sentence in capitals ("SEE YOU IN MARCH." is "See you in march.");
a short sentence in capitals next to normal text stays as written ("Status: OK. ETA: ASAP."), unless
its words are all common words and not one or two listed acronyms ("Há um Deus. EU SEI." is "Há um
Deus. Eu sei.", "US." stays); and in a sentence in capitals, a Roman numeral with an ordinal suffix
before a word is read as one ("LA VE RÉPUBLIQUE"), so a word written alike is too ("SON IRE ÉTAIT"
is "son première"), unless it reads as a word ("EEN VIDE BOVEN" is "een vide boven", and so is a
rare "DE VIDE KLAS"); it needs a short word before it, so a name written alike is read as a number
only there ("XIE JINPING" and "LE PRÉSIDENT XIE" stay names, "LA FILLE DE XIE JINPING" is "de
onzième jinping"), and a word after a title is capitalized as a name, so a numeral-like one is read
as a number ("MME VE ROUSSEAU" is "Madame cinquième Rousseau").

**Links and addresses.** A link drops its scheme, its query and its fragment, which a listener
cannot type back ("https://example.com/a?b=1#top" is "example dot com slash a"), and keeps "www" as
letters ("w w w"); a domain alone needs a scheme, "www.", an "@" or an ending that is no word of
the languages nor a common word of the text's language ("example.com", "service-public.fr",
"post.nl", but "did it.it was", "github.io", Portuguese "saiu.com ela" and Dutch "er.net op" stay),
with no part of digits only and no letter alone but the first of two ("x.com"; "10.30.com",
"e.g.example.com" and the Italian "P.za", an abbreviation before the two letters of a country,
stay). Letters stay as written, and a link all in capitals is lowercased
("JOHN@MAIL.COM", "HTTPS://EXAMPLE.COM" and "EXAMPLE.COM" are read in lowercase); digits are a
number up to four of them and digit by digit after a zero or past four ("jo123@mail.com" is "jo one
hundred twenty-three at …"). A link may start after a bracket, "<" or a quote ("[t](https://x.com)", "<a@b.com>",
"'a@b.com'"), not after an elision ("l'exemple.fr", "Don't.com" stay); a domain ending in a capital
and lowercase letters is a sentence after a missing space ("hello.Com is", "ended.Info follows"
stay), and a token of more than 256 characters stays as written. A period, comma, question mark, bracket or ">" after a link is
punctuation and stays, so a link never takes a sentence end ("Write to user@mail.com." keeps its
period); a link with any other sign ("a.com/%20", "localhost:8000", "@john.doe", "user@mail")
stays as written. A handle is "@" and letters, digits and underscores ("meet @ 5" and "@user's"
stay), and a hashtag "#" and a letter, then letters and digits, other than a colour ("#fff",
"#FF5733") or a directive of C ("#include", "#define"); "#1" is "number one", "C#" and "# Title"
stay; both are split before a capital after a lowercase letter ("#JeSuisLà" is "hashtag Je Suis
Là"). A version is "v" and two numbers or more joined by periods, or numbers joined by periods
after the word for a version ("version 2.3", "Version 2.0.1"; "v2" and "V2.3" stay), unless they
are a date ("Die Version 1.12.2024" is a date). A file name needs a known extension in lowercase or
capitals, read in capitals as letters ("txt", "pdf", "docx", "jpg", "mp3", "html", "js", …:
"Node.js" is "Node dot JS"; "archive.tar.gz" and "file.xyz" stay). A street type after the name
("St.", "Ave.", "Blvd.", "Rd.", "Dr.", "Ln.", "Ct.", "Pkwy.", German "Str.") is read after an
ordinal or a capitalized word that does not start the sentence, before punctuation or the end
("123 Main St.,", "5th Ave.", "on Oak Dr."; "Elm St. was" at the start, "the 3 Dr. visits" and
"Hartford Ct and" stay); "St." and "Dr." before a capitalized word stay "Saint" and "Doctor" ("St.
John", "on Oak Dr. Smith"), and its period stays where it may end the sentence, before the end or a
capital past spaces, closing quotes and brackets ("on Sunset Blvd. Then we" is "on Sunset
Boulevard. Then we", "(on Main St.) Then" keeps it too), and goes before a number, a comma or a
lowercase word. German "-str." and Dutch "-str." at the end of a name, with their period and no
lowercase word after them, are "-straße" and "-straat" ("Bahnhofstr. 12", "Neustr. 3"), but not
after a stem of fewer than three letters or one that ends like a Latin one ("Instr.", "Konstr.",
"Demonstr.", "Industr.", "Registr.", "Adminstr."). A street type before the name (French "av.",
"bd", "boul.", Spanish "C/", "Pza.", "Ctra.", Italian "V.le", "P.zza", "P.za", "P.le", "C.so") is read
before a capitalized word that is not an acronym, or a word such as "de la" or "della"; one in
lowercase without a period ("bd", "c/") needs a house number before it or after the name ("12 bd
Voltaire", "c/ Mayor 5", not "une bd Marvel", "Pagos c/ Tarjeta" or "c/ IVA"), one with a period before a capitalized word needs a house
number before it, as the period may end the sentence ("12 bd. Voltaire", but "une bd. Elle est
belle" and "la Pza. Luego comimos" stay), and the French "av."
stays before an era or a feast ("50 av. J.-C." is "avant Jésus-Christ", "63 av. Jésus-Christ", "50
av. JC", "av. Pâques" and "50 av. notre ère" stay). "Apt." and "Ste." before a number are
"apartment" and "suite" in English. State codes ("IL") stay as written, and so do the Portuguese
"R." (also an initial: "R. de Souza") and the French "r.".

**Sources.** Number words come from [`n2words`](https://crates.io/crates/n2words) where they are
right, and are spelled by the normalizer where they are not: Swahili after
[Wikiversity](https://en.wikiversity.org/wiki/Swahili_I/Numbers_and_Time),
[elon.io](https://elon.io/grammar/swahili/numbers/hundreds-thousands-millions) and the
[Rwanda Education Board's course](https://elearning.reb.rw/mod/resource/view.php?id=6832);
Hausa after [omniglot](https://omniglot.com/language/numbers/hausa.htm) and
[languagesandnumbers.com](https://www.languagesandnumbers.com/how-to-count-in-hausa/en/hau/);
Yoruba after [Wikipedia](https://en.wikipedia.org/wiki/Yoruba_numerals); Amharic after
[languagesandnumbers.com](https://www.languagesandnumbers.com/how-to-count-in-amharic/en/amh/);
Tigrinya after Gaim and Tesfamariam, [*Tigrinya Number Verbalization*](https://arxiv.org/abs/2601.03403).
The words of links follow how each language reads them aloud: French after the
[OQLF](https://vitrinelinguistique.oqlf.gouv.qc.ca/23538/la-prononciation/prononciation-de-mots-particuliers/prononciation-des-adresses-web-et-des-adresses-de-courriel)
("point", "barre oblique", "arobase"; "tiret" and "tiret bas" as said in France), Dutch
"apenstaartje" after [Onze Taal](https://dbnl.org/tekst/_taa014200101_01/_taa014200101_01_0079.php),
the others as said in each language ("at" and "Punkt", "arroba", "chiocciola").
Each language has table tests in `crates/tts-normalize/tests/tables/`.

</details>

## Configuration

<details>
<summary>All environment variables</summary>

| Variable | Default | What |
|---|---|---|
| `API_KEY` | unset (open) | Required as `Authorization: Bearer …` on `/v1` when set; several keys can be comma-separated |
| `HOST`, `PORT` | `0.0.0.0`, `8000` | Address to listen on |
| `DATA_DIR` | `./data` (`/data` in Docker) | Where downloads and voices go |
| `MODELS_DIR` | `<DATA_DIR>/models` | Model weights, tokenizers and built-in voices (download cache) |
| `VOICES_DIR` | `<DATA_DIR>/voices` | Cloned voices and consents |
| `MODELS` | `english,french,german,portuguese,italian,spanish,dutch` | Models to download and load: Kyutai configs, language codes, `africa` (all 92) or `africa-<code>` |
| `VOICES` | `all` | Built-in voices to download at startup (the others are fetched on first use) |
| `DEFAULT_MODEL` | first of `MODELS` | Model for requests without `model`, and for OpenAI's model names when the voice has no language |
| `LIST_MODEL_ALIASES` | `false` | List OpenAI's model names (`tts-1`, …) in `GET /v1/models`; they are accepted either way |
| `DEFAULT_VOICE` | the model's native voice | Voice for requests without `voice` |
| `VOICE_ALIASES` | | Extra names, `alias=voice,…` (e.g. `alloy=estelle`) |
| `HF_TOKEN` | | Hugging Face token, for the gated voice-cloning weights |
| `HF_ENDPOINT` | `https://huggingface.co` | Hugging Face mirror |
| `OFFLINE` | `false` | Never download, use the cache only |
| `QUANTIZE` | `true` on AVX2/NEON builds | int8 weights: faster, half the memory, same quality (see Performance) |
| `PRELOAD` | `true` | Load every model at startup (otherwise on first use) |
| `CPU_BUDGET` | cores − 1 above 2 cores | CPUs the server may use; it pins itself to them |
| `THREADS_PER_REQUEST` | from `CPU_BUDGET` | Threads of the tensor pool |
| `MAX_PARALLEL` | from `CPU_BUDGET` and memory | Generations at once |
| `MAX_QUEUE` | `8 × MAX_PARALLEL` (≥ 16) | Requests waiting for a slot; more get a 429 with `Retry-After` |
| `QUEUE_TIMEOUT_SECS` | `120` | Longest wait in the queue before a 429 |
| `MEMORY_GUARD_MB` | `256` | No new generation starts while less memory than this is free |
| `NICE` | `10` | Lower priority than other processes, so the host stays responsive (`0` to turn off) |
| `PIN_CPUS` | `true` | Pin the process to `CPU_BUDGET` CPUs (one per physical core first) |
| `SELF_TUNE` | `true` | Measure the CPU at startup and lower `MAX_PARALLEL` if it is slow |
| `AUDIO_CACHE_MB` | `32` | Memory for recent responses, served again without generating (`0` to turn off) |
| `MAX_INPUT_CHARS` | `4096` | Longest `input` (OpenAI's limit) |
| `MAX_UPLOAD_MB` | `10` | Largest recording upload |
| `VOICE_CLONING` | `true` | Enable the voice and consent endpoints |
| `REQUIRE_VOICE_CONSENT` | `true` | Require a consent id to clone a voice |
| `CORS_ORIGINS` | `*` | Allowed origins, comma-separated, or `off` |
| `WEB_UI` | `true` | Serve the demo page at `/` |
| `LOG_LEVEL` | `info` | `error`, `warn`, `info`, `debug` |
| `SEED` | random | Fixed noise seed for every request |
| `TEXT_NORMALIZATION` | `true` | Write numbers, dates, amounts and abbreviations out as words before speaking (see [Text normalization](#text-normalization)) |
| `COLLAPSE_CHECK` | `cloned` | Which voices' generations are checked for collapse: `cloned` or `all` (see [Collapsed generations](#collapsed-generations)) |
| `COLLAPSE_RETRIES` | `2` | How many times a collapsed chunk is generated again (`0` turns the check off) |

`THREADS` and `MAX_CONCURRENCY` are accepted as older names of `THREADS_PER_REQUEST` and
`MAX_PARALLEL`.

</details>

## Performance

About 40–80 ms to the first audio and about 10× real time per request on 4 threads, with
settings derived from the machine.

<details>
<summary>Before and after optimization, auto-tuning per machine size, and quality</summary>

Measured on an Intel Xeon Gold 5412U (25 CPUs of a shared host), English and French, the
`alba` and `estelle` voices, with `bench/compare.sh` and `bench/machines.sh`. *First audio* is
the time from sending the request to the first byte of audio; *RTF* is seconds of audio per
second of generation (higher is faster; 1 is real time).

### Before and after optimization

"Before" is Kyutai's Rust port as it comes: f32 weights, a generic x86-64 build, 4 threads.
"After" is this server's defaults (int8 weights on an x86-64-v3 build, settings from the core
count).

| One request at a time | First audio, before → after | RTF, before → after |
|---|---|---|
| English, short (5 words) | 37 → 32 ms | 7.8 → 10.0× |
| English, medium (25 words) | 69 → 82 ms | 8.6 → 9.6× |
| English, long (100 words) | 50 → 56 ms | 8.4 → 10.5× |
| French, short | 42 → 38 ms | 7.6 → 10.5× |
| French, medium | 66 → 80 ms | 8.4 → 10.1× |
| French, long | 57 → 55 ms | 8.6 → 10.6× |
| **Memory** (English and French loaded) | 1.23 GB → 0.64–0.93 GB | |
| **12 requests at once** (medium) | 26.9× real time in total on 22.6 cores → **43.9×** on 17.9 cores; first audio p50 207 → 235 ms | |

What was tried, measured the same way:

| Technique | Result | Kept |
|---|---|---|
| int8 weights (`QUANTIZE`) on an x86-64-v3 build | +25% on one request, +63% total throughput, half the memory; same Whisper WER (below) | yes, default on AVX2 and ARM |
| int8 weights on a generic x86-64 build | 2.5× **slower** (xn picks its int8 kernels at compile time) | no: the release ships a v3 build and a `-v2` one that keeps f32 |
| x86-64-v3 build, f32 | same speed as generic (f32 matmuls dispatch at run time) | yes, needed for int8 |
| More threads per request: 6 on 8 cores | 1.5× real time instead of 8×: the thread pool's dispatch costs more than it saves | capped at 4 |
| Fat LTO + mimalloc | +2% speed, +40% memory | no |
| Smaller English models (`english_18m`, `english_7m`, `english_2m`) | 1.5×, 1.7× and 4.5× faster than `english`, same WER on the test sentences | available, not default |
| Warm-up generation at startup | the first request is as fast as the next ones | yes |
| Audio cache (`AUDIO_CACHE_MB`) | an identical request is answered from memory | yes |
| Voice states cached in memory and on disk | a voice is computed once (cloned voices: 0.4 s, then never again) | yes |

### Machine sizes and the rule behind the defaults

The server reads the CPUs it may use (affinity and cgroup quota, so `docker --cpus` and
Kubernetes limits count), physical cores (hyper-threads count once), free memory (cgroup limit
included) and SIMD support, then derives:

- `CPU_BUDGET` = cores − 1 above 2 cores (one stays free for the host), all of them otherwise;
- `THREADS_PER_REQUEST` = ¾ of the budget, between 1 and 4;
- `MAX_PARALLEL` = 0.6 × the budget, rounded up, and no more than free memory / 64 MB;
- the queue holds 8 × `MAX_PARALLEL` requests (at least 16); more get a 429 with `Retry-After`.

It logs the result at startup. With `SELF_TUNE`, a short generation at startup measures the CPU
and lowers `MAX_PARALLEL` on slow machines, so that each stream stays at 1.5× real time or more.
At run time, the parallelism goes down by one when the running generations fall under 1.3× real
time (for instance when other processes take the CPU), and back up above 2×; running requests are
never stopped. A client that disconnects stops its generation.

The rule comes from sweeping threads per request × parallel requests on 1 to 16 cores
(`bench/sweep.sh`): one generation is fastest with about ¾ of the cores in its thread pool, never
more than 4, and total throughput stops growing at about 0.6 parallel generations per core,
where each one still runs at 2–4× real time. Past that, requests only slow each other down (16
at once on 16 cores gave less throughput than 12). Measured with the defaults, each machine
simulated with `taskset` (one CPU per physical core), English, medium text:

| Cores | Chosen: threads × parallel | One request: first audio, RTF | At the limit: total RTF, per request, first audio p50 | CPU used | Memory |
|---|---|---|---|---|---|
| 1 | 1 × 1 | 261 ms, 2.5× | 2.5×, 2.5×, 261 ms | 1.0 | 0.32 GB |
| 2 | 2 × 2 | 153 ms, 4.1× | 4.8×, 2.5×, 345 ms | 2.0 | 0.49 GB |
| 4 | 3 × 2 | 121 ms, 5.5× | 6.3×, 3.3×, 268 ms | 3.0 | 0.51 GB |
| 8 | 4 × 5 | 86 ms, 8.9× | 17.4×, 3.5×, 239 ms | 6.9 | 0.89 GB |
| 16 | 4 × 9 | 79 ms, 9.1× | 35.6×, 4.1×, 220 ms | 14.4 | 1.11 GB |

Twice as many requests as the limit give the same total throughput: the extra ones wait in the
queue. Flooding a 4-CPU-budget server with 50 requests at once (`tests/flood.py`): `/health`
answered in 1 ms (p50) and 46 ms at worst, 27 requests completed, 23 got a clean 429 with
`Retry-After`, and the server used 4.0 CPUs on average.

**Recommended settings:** the defaults. On a 1–2 core VPS, `MODELS=english` (or one language)
keeps memory around 0.3 GB, and `english_7m_2026-10` is about twice as fast if its voice is good
enough for you. On a shared host, `CPU_BUDGET` sets how much the server may take.

### Quality

No listening was possible here, so each clip was checked by transcribing it with Whisper
(`bench/quality.py`, 8 sentences per language) and by its duration (2–5 words per second):

| Language | Word error rate | Character error rate | Whisper |
|---|---|---|---|
| English (f32 and int8) | 2.0% | 1.4% | small |
| French (f32 and int8) | 5.8% | 5.3% | small |
| Swahili (Africa TTS) | 47%* | 7.7% | medium |

The English and French errors are almost all numbers written as digits ("9" for "nine") and one
dropped word. \*Whisper splits and joins Swahili words differently ("kusomavitabu"), which makes
its WER meaningless there; the character error rate is the useful figure (AfriSpeech reports
1.2% CER for Swahili with a better Swahili ASR).

</details>

## Why Rust, on Kyutai's port

<details>
<summary>Why this server vendors Kyutai's official Rust port</summary>

PocketTTS has a Python reference (PyTorch), an official Rust port (`rust/` in Kyutai's repo, on
the [xn-ptts](https://github.com/gradium-ai/xn-ptts) runtime), community ONNX exports (also used
by sherpa-onnx) and a Candle port. This server vendors the official port (`src/engine`, MIT):

- it is the fastest CPU runtime available for it. xn was written for batch-1 decoding of this
  model, with int8 kernels and a persistent thread pool, and runs a request at about 10× real
  time on 4 threads here; PyTorch needs a Python runtime and a 200 MB+ library;
- it is Kyutai's: it reads all their configs (the 7 languages, the 24-layer and small English
  models, community configs such as Africa TTS) and gets their fixes; ONNX exports cover one
  model each and lag behind;
- it makes a single static-ish binary with no runtime dependency, which keeps the image small.

Go was the other option, but would have to call a C/C++ runtime (ONNX Runtime) through cgo,
with one export per model.

</details>

## Development

The repository is a Cargo workspace: the server at the root and the text normalizer in
`crates/`.

<details>
<summary>Workspace layout and building from source</summary>

| Path | What it is |
|---|---|
| `src/`, `web/`, `configs/`, `third_party/` | the server (`pocket-tts-server`), the root package |
| `crates/tts-normalize/` | the text normalizer, a library without server code ([README](crates/tts-normalize/README.md)) |
| `crates/tts-normalize-wasm/` | its WebAssembly build: the C ABI, the JS loader and its `.d.ts`, Node tests, `build.sh` |
| `tests/`, `bench/` | end-to-end tests and benchmarks of the server |

```bash
cargo build --release                 # x86-64-v3 by default, see .cargo/config.toml
cargo test --workspace                # unit tests, the normalizer's table tests
python3 -m venv .venv && .venv/bin/pip install openai pytest faster-whisper jiwer
tests/run.sh                          # OpenAI SDK tests with and without a key, cloning, floods
bench/compare.sh 8                    # latency and real-time factor, en and fr
bench/machines.sh 1 2 4 8 16          # automatic settings on simulated machine sizes
.venv/bin/python bench/quality.py --model french --lang fr   # Whisper round trip
.venv/bin/python bench/normalize_quality.py text --wasm target/tts-normalize-wasm   # normalizer readings
```

`bench/normalize_quality.py` measures how the text normalizer reads each kind of text (Bible
references, dates, units, amounts, times, phone numbers, links, …) in its languages: `text` scores
what the WebAssembly package writes (two `--wasm` packages compare versions), and `speak` then
`score` have a server read the sentences and Whisper transcribe them (`--labels old,new` lists the
sentences the new version reads worse).

</details>

<details>
<summary>The text normalizer as WebAssembly (for Node, workers and browsers)</summary>

Each release has `tts-normalize-wasm-<version>.tar.gz` and its `.sha256`: `tts_normalize.wasm`
(a module without imports), `tts_normalize.js` (an ES module loader), `tts_normalize.d.ts`,
`package.json` and `VERSION`. It runs in Node, worker threads, Electron, browsers and web
workers.

```js
import { init } from "./tts-normalize-wasm-0.1.11/tts_normalize.js";

const normalizer = await init();
normalizer.normalize("Le 1er mai 2024.", "fr"); // "Le premier mai deux mille vingt-quatre."
```

To build and test it:

```bash
crates/tts-normalize-wasm/build.sh                        # into target/tts-normalize-wasm
node --test crates/tts-normalize-wasm/tests/*.test.mjs    # in Node and a worker thread
```

The API, the parity test with the native crate and the latency are in the
[crate README](crates/tts-normalize/README.md#from-js-webassembly).

</details>

<details>
<summary>Contributing, and adding a normalizer language</summary>

Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test --workspace` before a pull request (CI runs them, and the WebAssembly build and its
Node tests). A server change that touches speech is worth a `tests/run.sh` run.

To add a language to the normalizer, follow
[Adding a language](crates/tts-normalize/README.md#adding-a-language): a module with the
language's words and grammar, an entry in the registry, and table tests with reviewed sources.

</details>

## Licences

The code is MIT. It includes Kyutai's Rust port (MIT) and africa-g2p's C converter
(Apache-2.0), see [THIRD_PARTY.md](THIRD_PARTY.md). No weights or voices are in this repository
or the image: they are downloaded from Hugging Face at startup, under their own licences.
Kyutai's models are CC-BY-4.0. The built-in voices come from recordings under CC0, CC-BY-4.0
(VCTK, Alba MacKenna, CML-TTS), or CC-BY-NC-4.0 for `cosette` (Expresso) and `jean` (EARS):
don't use those two commercially. Africa TTS is CC-BY-NC-4.0, for non-commercial use only.
