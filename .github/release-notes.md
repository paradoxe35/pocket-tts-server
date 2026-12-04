**Changes since 0.1.2**
- The text normalizer is its own crate, `tts-normalize` (`crates/tts-normalize`), in a Cargo workspace: `normalize(text, language)`, `supported_languages()` and `support_level(language)`, with no server code. The server reads text exactly as in 0.1.2: same normalization, same `TEXT_NORMALIZATION` switch, `text_normalization` field and `/health`.
- The normalizer as WebAssembly, for Node, worker threads, Electron and browsers: `tts-normalize-wasm-0.1.3.tar.gz` has `tts_normalize.wasm`, an ES module loader (`init`, `initSync`; `normalize`, `supportedLanguages`, `supportLevel`), its TypeScript types, `package.json` and `VERSION`. CI checks that it reads every text of the native table tests the same way.
- README: the workspace layout; a README for the crate: the languages, use from Rust and JS, how to add a language.

**Downloads**
- `pocket-tts-server-…-x86_64-unknown-linux-gnu.tar.gz`: Linux x86_64, for CPUs with AVX2 (Intel Haswell, AMD Zen and later).
- `…-v2.tar.gz`: for older x86_64 CPUs (int8 off by default there).
- `tts-normalize-wasm-0.1.3.tar.gz`: the normalizer as WebAssembly with its JS loader; `.sha256` next to each archive.
- Docker (amd64 and arm64): `docker run -p 8000:8000 -v pocket-tts-data:/data ghcr.io/paradoxe35/pocket-tts-server:0.1.3`
