**Changes since 0.1.0**
- OpenAI's model names (`tts-1`, `tts-1-hd`, `gpt-4o-mini-tts*`, `pocket-tts`) are still accepted in `POST /v1/audio/speech`, but `GET /v1/models` no longer lists them, so model pickers show only the languages. `LIST_MODEL_ALIASES=true` lists them again.
- An alias now picks the enabled model of the voice's language: `tts-1` with `estelle` speaks French, with `jane` English, with a cloned voice the language it was created with. OpenAI's voice names (`alloy`, …) and voices of a language that is not enabled use the default model as before.
- Voice cloning says what works: when no loaded model can speak with cloned voices (English and French without `HF_TOKEN`), `POST /v1/audio/voices` refuses with a 400 `voice_cloning_unavailable` that explains how to enable it. When only some models can (Africa TTS), the voice is created and the response adds a `warning` next to its `models`.
- README: a "Model aliases" section, and which models can use a cloned voice.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.1`
