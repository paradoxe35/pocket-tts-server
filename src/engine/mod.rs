//! Kyutai's official Rust port of Pocket TTS (https://github.com/kyutai-labs/pocket-tts, `rust/`,
//! MIT, see LICENSE-KYUTAI), vendored with small changes: a noise generator per request, voice
//! states from in-memory recordings, and quieter per-request logs.

pub mod audio;
pub mod config;
pub mod defaults;
pub mod model;
pub mod rng;
pub mod text;
pub mod tokenizer;
pub mod weights;
