**Changes since 0.1.3**
- Cloned voices: the recording is prepared before the model hears it: silence trimmed at both ends, cut to at most 10 s at a pause, and brought to −27 LUFS (ITU-R BS.1770-4) without clipping. `sample.wav` stays as uploaded. Voices cloned before need nothing: their state is computed again on first use (`state.<model>.v2.safetensors`), except for a model that cannot clone, which keeps the state it has.
- Collapsed generations: each chunk of a cloned voice is checked once generated (far less or far more speech than its text needs, or no end of speech) and generated again, up to twice, keeping the best attempt. `COLLAPSE_CHECK=all` checks built-in voices too, `COLLAPSE_RETRIES=0` turns it off, and `/health` counts the chunks checked and regenerated. A checked chunk is sent once it is whole, so the first audio of a cloned voice comes after its first sentence (360–600 ms) rather than within 100 ms.
- Swahili with voices cloned from French recordings: the character error rate (MMS transcription, 150 sentences) went from 18.3%, 28.6% and 57.3% to 4.2%, 5.2% and 6.8%; the built-in Swahili voices are at 2.1–2.2%.
- Africa TTS voices have a `gender` in `GET /v1/audio/voices` (18 female, 91 male), from AfriSpeech's speaker labels and an analysis of each prompt (README, Models). `ssw` is `male`: its recording is a man's voice, though labelled female.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.4.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.4`
