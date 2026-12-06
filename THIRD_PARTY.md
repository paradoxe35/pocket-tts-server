# Third-party code and data

## Code in this repository

| Path | From | Licence |
|---|---|---|
| `src/engine/` | Kyutai's official Rust port of Pocket TTS, [`kyutai-labs/pocket-tts/rust`](https://github.com/kyutai-labs/pocket-tts/tree/main/rust) (commit `a228e828`), with small changes | MIT, © Kyutai, see `src/engine/LICENSE-KYUTAI` |
| `configs/*.yaml` (except `africa.yaml`) | [`kyutai-labs/pocket-tts/pocket_tts/config`](https://github.com/kyutai-labs/pocket-tts/tree/main/pocket_tts/config) | MIT, © Kyutai |
| `third_party/afrig2p/src`, `include` | [`AfriSpeech/africa-g2p/native`](https://github.com/AfriSpeech/africa-g2p) (commit `85bc86b2`) | Apache-2.0, © AfriSpeech |
| `third_party/afrig2p/utf8proc` | [utf8proc](https://github.com/JuliaStrings/utf8proc) | MIT, see `LICENSE.md` there |

## Data derived from third-party sources

| Path | From | Licence |
|---|---|---|
| `short_words` in `crates/tts-normalize/src/lang/{en,fr,de,es,it,pt,nl}.rs` | Common words of up to four letters selected by hand from word frequencies counted in the [Tatoeba](https://tatoeba.org/en/downloads) sentences of each language, with the case they mostly have inside a sentence (only the selected words are shipped) | CC-BY-2.0-FR, © Tatoeba contributors |

## Libraries linked into the binary

Besides the Rust crates listed in `Cargo.lock` (MIT or Apache-2.0 for the most part), the
binary statically links [LAME](https://lame.sourceforge.io/) (LGPL-2.0, for MP3, through
`mp3lame-sys`), [libopus](https://opus-codec.org/) (BSD-3-Clause) and
[SentencePiece](https://github.com/google/sentencepiece) (Apache-2.0). This project's whole
source is public, so you can rebuild the binary against a modified LAME, as the LGPL requires.

## Model weights and voices (downloaded at run time, not in this repository or the image)

| What | Where | Licence |
|---|---|---|
| Pocket TTS models, 7 languages | [`kyutai/pocket-tts-without-voice-cloning`](https://huggingface.co/kyutai/pocket-tts-without-voice-cloning) | CC-BY-4.0 |
| Pocket TTS with voice cloning | [`kyutai/pocket-tts`](https://huggingface.co/kyutai/pocket-tts) (gated, accept the terms) | CC-BY-4.0, with Kyutai's prohibited-use terms |
| Built-in voices | computed from [`kyutai/tts-voices`](https://huggingface.co/kyutai/tts-voices) recordings | per voice: CC0, CC-BY-4.0, or CC-BY-NC-4.0 for `cosette` (Expresso) and `jean` (EARS) |
| Africa TTS (opt-in) | [`AfriSpeech/africa-tts`](https://huggingface.co/AfriSpeech/africa-tts) | CC-BY-NC-4.0 (non-commercial) |
