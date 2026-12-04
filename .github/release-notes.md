First release of Pocket TTS Server: a fast, OpenAI-compatible text-to-speech server for Kyutai's Pocket TTS, on CPU.

**Highlights**
- OpenAI's speech API: `POST /v1/audio/speech` with mp3, opus, flac, wav and pcm, streamed as it is generated (chunked or `stream_format: "sse"`), `GET /v1/models`, and OpenAI's voice names mapped to built-in voices.
- 7 languages with Kyutai's 27 demo voices (English, French, German, Portuguese, Italian, Spanish, Dutch), and opt-in Africa TTS for Swahili and 91 more African languages (CC-BY-NC).
- Voice cloning with OpenAI's endpoints (`/v1/audio/voice_consents`, `/v1/audio/voices`), consent required by default; needs Kyutai's gated weights (`HF_TOKEN`) or Africa TTS.
- Fast: int8 weights, first audio in ~40–80 ms, ~10× real time per request on 4 threads, ~44× total with 12 requests on a 24-core budget.
- Safe under load: threads and parallelism derived from the machine (cgroup limits included), a bounded queue with 429 + `Retry-After`, CPU pinning, a memory guard, adaptive parallelism.
- Optional API key, CORS, everything configured from environment variables, a demo page at `/`.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.0`

The first start downloads the models (about 2.7 GB for the 7 languages) into the data directory. See the README for the configuration, the API and the benchmarks.
