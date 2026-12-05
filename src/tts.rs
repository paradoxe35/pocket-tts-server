//! The speech service: the networks kept in memory, the voice states cached per network, the
//! text front ends, and a bounded number of generations at a time.

use crate::catalog::{self, ModelSpec};
use crate::collapse::Guard;
use crate::engine::config::Config;
use crate::engine::model::{CpuBackend, LoadOptions, TtsModel, VoiceState};
use crate::g2p::G2p;
use crate::settings::Settings;
use crate::voices::VoiceStore;
use anyhow::{Context, Result, bail};
use std::any::Any;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A voice state of one network, whatever its backend.
#[derive(Clone)]
pub struct Voice(Arc<dyn Any + Send + Sync>);

pub type ChunkSink<'a> = dyn FnMut(&[f32]) -> Result<()> + Send + 'a;

pub trait Network: Send + Sync {
    fn sample_rate(&self) -> usize;
    fn can_clone(&self) -> bool;
    fn voice_from_source(&self, source: &str) -> Result<Voice>;
    fn voice_from_samples(&self, samples: Vec<f32>, sample_rate: u32) -> Result<Voice>;
    fn export_voice(&self, voice: &Voice, path: &Path) -> Result<()>;
    fn generate(
        &self,
        voice: &Voice,
        text: &str,
        seed: u64,
        guard: Option<&Guard>,
        stop: &AtomicBool,
        on_chunk: &mut ChunkSink,
    ) -> Result<()>;
}

impl<Q: CpuBackend + 'static> Network for TtsModel<Q>
where
    TtsModel<Q>: Send + Sync,
    VoiceState<Q>: Send + Sync,
{
    fn sample_rate(&self) -> usize {
        TtsModel::sample_rate(self)
    }

    fn can_clone(&self) -> bool {
        TtsModel::can_clone(self)
    }

    fn voice_from_source(&self, source: &str) -> Result<Voice> {
        Ok(Voice(Arc::new(
            self.get_state_for_audio_prompt(source, true)?,
        )))
    }

    fn voice_from_samples(&self, samples: Vec<f32>, sample_rate: u32) -> Result<Voice> {
        Ok(Voice(Arc::new(self.state_for_samples(
            samples,
            sample_rate,
            true,
        )?)))
    }

    fn export_voice(&self, voice: &Voice, path: &Path) -> Result<()> {
        downcast::<Q>(voice)?.export(path)
    }

    fn generate(
        &self,
        voice: &Voice,
        text: &str,
        seed: u64,
        guard: Option<&Guard>,
        stop: &AtomicBool,
        on_chunk: &mut ChunkSink,
    ) -> Result<()> {
        let state = downcast::<Q>(voice)?;
        let max_tokens = crate::engine::defaults::MAX_TOKEN_PER_CHUNK;
        self.generate_audio_stream(state, text, max_tokens, None, seed, guard, stop, on_chunk)
    }
}

fn downcast<Q: CpuBackend + 'static>(voice: &Voice) -> Result<&VoiceState<Q>>
where
    VoiceState<Q>: Send + Sync,
{
    voice
        .0
        .downcast_ref::<VoiceState<Q>>()
        .context("this voice state belongs to another backend")
}

fn load_network(name: &str, quantize: bool) -> Result<Arc<dyn Network>> {
    let (config, origin) = Config::load(Some(name), None)?;
    let options = LoadOptions::default();
    if quantize {
        match TtsModel::<xn::quantized::Q80F32>::load(config.clone(), origin.clone(), &options) {
            Ok(model) => return Ok(Arc::new(model)),
            // Some small models have layers that int8 blocks do not divide.
            Err(e) => log::warn!("{name} cannot run in int8 ({e:#}), loading it in f32"),
        }
    }
    Ok(Arc::new(
        TtsModel::<xn::Unquantized<f32, xn::CpuDevice>>::load(config, origin, &options)?,
    ))
}

/// Where a voice comes from, for one network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceSource {
    /// A file `get_state_for_audio_prompt` reads: a state or a recording, local or remote.
    Builtin(String),
    /// A voice of the voice directory, by id.
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedVoice {
    pub id: String,
    pub source: VoiceSource,
}

/// An error a client caused, as opposed to one of the server.
#[derive(Debug)]
pub struct BadRequest {
    pub message: String,
    pub param: Option<&'static str>,
    pub not_found: bool,
}

impl std::fmt::Display for BadRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BadRequest {}

pub fn bad_request(param: &'static str, message: impl Into<String>) -> anyhow::Error {
    BadRequest {
        message: message.into(),
        param: Some(param),
        not_found: false,
    }
    .into()
}

pub fn not_found(message: impl Into<String>) -> anyhow::Error {
    BadRequest {
        message: message.into(),
        param: None,
        not_found: true,
    }
    .into()
}

#[derive(Default)]
pub struct Metrics {
    pub requests: AtomicU64,
    pub failures: AtomicU64,
    pub rejected: AtomicU64,
    pub cache_hits: AtomicU64,
    pub audio_ms: AtomicU64,
    pub generation_ms: AtomicU64,
    pub first_audio_ms_total: AtomicU64,
    pub collapse: crate::collapse::Stats,
}

type VoiceKey = (String, String);

/// A network once loaded, and the lock its loading holds, apart so that asking whether it is
/// loaded never waits for a load.
#[derive(Default)]
struct NetworkSlot {
    loaded: std::sync::RwLock<Option<Arc<dyn Network>>>,
    loading: Mutex<()>,
}

impl NetworkSlot {
    fn get(&self) -> Option<Arc<dyn Network>> {
        self.loaded
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

pub struct Tts {
    pub settings: Settings,
    pub models: Vec<ModelSpec>,
    pub store: VoiceStore,
    pub metrics: Metrics,
    pub started: Instant,
    pub admission: Arc<crate::admission::Admission>,
    pub audio_cache: crate::cache::AudioCache,
    networks: HashMap<String, NetworkSlot>,
    g2p: Mutex<HashMap<String, Arc<G2p>>>,
    voices: Mutex<HashMap<VoiceKey, Voice>>,
    voice_locks: Mutex<HashMap<VoiceKey, Arc<Mutex<()>>>>,
}

pub fn config_names() -> Vec<&'static str> {
    crate::engine::config::available_languages()
}

impl Tts {
    pub fn new(settings: Settings) -> Result<Self> {
        let configs = config_names();
        let mut models: Vec<ModelSpec> = Vec::new();
        for entry in &settings.models {
            let specs = catalog::expand_model(entry, &configs).with_context(|| {
                format!("MODELS: unknown model `{entry}`, use a language (english, fr, ...), a config ({}) or africa", configs.join(", "))
            })?;
            for spec in specs {
                if !models.iter().any(|m| m.id == spec.id) {
                    models.push(spec);
                }
            }
        }
        let default =
            catalog::resolve_model(&settings.default_model, &configs).with_context(|| {
                format!("DEFAULT_MODEL: unknown model `{}`", settings.default_model)
            })?;
        if !models.iter().any(|m| m.id == default.id) {
            bail!(
                "DEFAULT_MODEL `{}` is not one of MODELS",
                settings.default_model
            )
        }
        models.sort_by_key(|m| (m.id != default.id, m.is_africa(), m.language_name.clone()));
        let networks = models
            .iter()
            .map(|m| (m.network.clone(), NetworkSlot::default()))
            .collect();
        Ok(Self {
            store: VoiceStore::open(&settings.voices_dir)?,
            audio_cache: crate::cache::AudioCache::new(settings.audio_cache_mb * 1024 * 1024),
            admission: crate::admission::Admission::new(
                settings.max_parallel,
                settings.max_queue,
                settings.memory_guard_mb,
            ),
            settings,
            models,
            metrics: Metrics::default(),
            started: Instant::now(),
            networks,
            g2p: Mutex::default(),
            voices: Mutex::default(),
            voice_locks: Mutex::default(),
        })
    }

    pub fn default_model(&self) -> &ModelSpec {
        &self.models[0]
    }

    pub fn model(&self, id: &str) -> Option<&ModelSpec> {
        self.models.iter().find(|m| m.id == id)
    }

    /// The model a request names: one of ours, OpenAI's names, or nothing for the default.
    pub fn resolve_model(&self, name: Option<&str>) -> Result<&ModelSpec> {
        let name = name.map(str::trim).filter(|n| !n.is_empty());
        let Some(name) = name else {
            return Ok(self.default_model());
        };
        if catalog::is_openai_model(name) {
            return Ok(self.default_model());
        }
        catalog::resolve_model(name, &config_names())
            .and_then(|spec| self.model(&spec.id))
            .ok_or_else(|| {
                bad_request(
                    "model",
                    format!("The model `{name}` does not exist or is not enabled on this server. GET /v1/models lists the available ones."),
                )
            })
    }

    /// The model of a speech request: OpenAI's model names stand for the enabled model of the
    /// voice's language, or the default model when the voice has none.
    pub fn resolve_speech_model(
        &self,
        name: Option<&str>,
        voice: Option<&str>,
    ) -> Result<&ModelSpec> {
        if name.is_some_and(catalog::is_openai_model) {
            let by_voice = voice.and_then(|v| self.model_for_voice(v));
            return Ok(by_voice.unwrap_or_else(|| self.default_model()));
        }
        self.resolve_model(name)
    }

    /// The enabled model that speaks the language of a voice. OpenAI's voice names have no
    /// language; a `VOICE_ALIASES` name has the language of its voice.
    fn model_for_voice(&self, name: &str) -> Option<&ModelSpec> {
        let name = name.trim();
        let lower = name.to_lowercase();
        let target = self
            .settings
            .voice_aliases
            .iter()
            .find(|(alias, _)| *alias == lower)
            .map_or(name, |(_, voice)| voice.as_str());
        if let Some(voice) = self.store.get(target) {
            let language = voice.language.as_deref().and_then(language_code);
            let candidates: Vec<&ModelSpec> = self
                .models
                .iter()
                .filter(|m| language.as_ref().is_none_or(|l| m.language == *l))
                .collect();
            return candidates
                .iter()
                .find(|m| self.custom_voice_works_with(&voice, &m.network))
                .or(candidates.first())
                .copied();
        }
        let target = target.to_lowercase();
        if let Some(builtin) = catalog::BUILTIN_VOICES.iter().find(|v| v.id == target) {
            return self
                .models
                .iter()
                .find(|m| !m.is_africa() && m.language == builtin.language);
        }
        self.models
            .iter()
            .find(|m| m.is_africa() && builtin_source(m, &target).is_some())
    }

    /// Whether a cloned voice can speak with a network: it can clone, or the voice's state for
    /// it was computed before.
    pub fn custom_voice_works_with(
        &self,
        voice: &crate::voices::CustomVoice,
        network: &str,
    ) -> bool {
        self.can_clone(network)
            || self.store.state_path(voice, network).exists()
            || !self.store.stale_states(voice, network).is_empty()
    }

    pub fn network_is_loaded(&self, network: &str) -> bool {
        self.networks
            .get(network)
            .is_some_and(|slot| slot.get().is_some())
    }

    pub fn network(&self, name: &str) -> Result<Arc<dyn Network>> {
        let slot = self
            .networks
            .get(name)
            .with_context(|| format!("network {name} is not enabled"))?;
        if let Some(network) = slot.get() {
            return Ok(network);
        }
        let _loading = slot.loading.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(network) = slot.get() {
            return Ok(network);
        }
        let start = Instant::now();
        let network = load_network(name, self.settings.quantize)
            .with_context(|| format!("cannot load the {name} model"))?;
        log::info!(
            "loaded {name} in {} ms (voice cloning: {}{})",
            start.elapsed().as_millis(),
            if network.can_clone() { "yes" } else { "no" },
            if self.settings.quantize { ", int8" } else { "" }
        );
        *slot.loaded.write().unwrap_or_else(|e| e.into_inner()) = Some(network.clone());
        Ok(network)
    }

    /// Whether some enabled network that is loaded can clone voices; `None` when none is loaded.
    pub fn cloning_network(&self) -> Option<String> {
        let mut networks: Vec<&String> = self.networks.keys().collect();
        networks.sort_by_key(|n| *n != &self.default_model().network);
        networks
            .into_iter()
            .find(|name| self.networks[*name].get().is_some_and(|n| n.can_clone()))
            .cloned()
    }

    /// The enabled models whose loaded network can clone voices.
    pub fn cloning_models(&self) -> Vec<&ModelSpec> {
        self.models
            .iter()
            .filter(|m| self.can_clone(&m.network))
            .collect()
    }

    /// Loads a stand-in for a network, which says whether it clones and speaks silence.
    #[cfg(test)]
    pub fn set_fake_network(&self, name: &str, clones: bool) -> Arc<FakeNetwork> {
        let fake = Arc::new(FakeNetwork {
            clones,
            prompts: Mutex::default(),
        });
        *self.networks[name]
            .loaded
            .write()
            .unwrap_or_else(|e| e.into_inner()) = Some(fake.clone());
        fake
    }

    pub fn can_clone(&self, network: &str) -> bool {
        self.networks
            .get(network)
            .and_then(NetworkSlot::get)
            .is_some_and(|n| n.can_clone())
    }

    fn g2p(&self, code: &str) -> Result<Arc<G2p>> {
        let mut tables = self.g2p.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(g2p) = tables.get(code) {
            return Ok(g2p.clone());
        }
        let path = crate::download::download_if_necessary(&catalog::africa_g2p_source(code))?;
        let g2p = Arc::new(G2p::load(&path).with_context(|| format!("G2P table of {code}"))?);
        tables.insert(code.to_string(), g2p.clone());
        Ok(g2p)
    }

    /// The text as the model reads it: numbers and abbreviations written out in the model's
    /// language when `normalize` is set, then IPA for Africa TTS.
    pub fn front_end(&self, spec: &ModelSpec, text: &str, normalize: bool) -> Result<String> {
        let text = if normalize {
            tts_normalize::normalize(text, &spec.language)
        } else {
            std::borrow::Cow::Borrowed(text)
        };
        if let std::borrow::Cow::Owned(normalized) = &text {
            log::debug!("normalized for {}: {normalized}", spec.id);
        }
        match &spec.g2p {
            None => Ok(text.into_owned()),
            Some(code) => self.g2p(code)?.to_ipa(&text),
        }
    }

    /// The voice a request names for `spec`: a voice of the voice directory, a built-in voice, an
    /// alias, or OpenAI's names. `None` picks the default voice.
    pub fn resolve_voice(&self, spec: &ModelSpec, name: Option<&str>) -> Result<ResolvedVoice> {
        let name = name.map(str::trim).filter(|n| !n.is_empty());
        let name = match name {
            Some(name) => name.to_string(),
            None => self
                .settings
                .default_voice
                .clone()
                .unwrap_or_else(|| catalog::native_voice(spec)),
        };
        if let Some(voice) = self.store.get(&name) {
            return Ok(ResolvedVoice {
                id: voice.id,
                source: VoiceSource::Custom(name),
            });
        }
        if let Some(source) = builtin_source(spec, &name) {
            return Ok(ResolvedVoice {
                id: name.to_lowercase(),
                source: VoiceSource::Builtin(source),
            });
        }
        let lower = name.to_lowercase();
        let alias = self
            .settings
            .voice_aliases
            .iter()
            .find(|(alias, _)| *alias == lower)
            .map(|(_, voice)| voice.clone())
            .or_else(|| {
                catalog::OPENAI_VOICES
                    .iter()
                    .find(|(alias, _)| *alias == lower)
                    .map(|(alias, voice)| {
                        if *alias == "alloy" || spec.is_africa() {
                            catalog::native_voice(spec)
                        } else {
                            voice.to_string()
                        }
                    })
            });
        if let Some(target) = alias {
            if let Some(voice) = self.store.get(&target) {
                return Ok(ResolvedVoice {
                    id: voice.id,
                    source: VoiceSource::Custom(target),
                });
            }
            if let Some(source) = builtin_source(spec, &target) {
                return Ok(ResolvedVoice {
                    id: target.to_lowercase(),
                    source: VoiceSource::Builtin(source),
                });
            }
        }
        Err(bad_request(
            "voice",
            format!(
                "The voice `{name}` is not available for the model `{}`. GET /v1/audio/voices?model={} lists its voices.",
                spec.id, spec.id
            ),
        ))
    }

    /// The voice state, from the memory cache, the voice directory's saved states, or computed.
    pub fn voice(
        &self,
        spec: &ModelSpec,
        voice: &ResolvedVoice,
    ) -> Result<(Arc<dyn Network>, Voice)> {
        let network = self.network(&spec.network)?;
        let key = (spec.network.clone(), voice.id.clone());
        if let Some(state) = self
            .voices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&key)
        {
            return Ok((network, state.clone()));
        }
        let lock = self
            .voice_locks
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(key.clone())
            .or_default()
            .clone();
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(state) = self
            .voices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&key)
        {
            return Ok((network, state.clone()));
        }
        let start = Instant::now();
        let state = match &voice.source {
            VoiceSource::Builtin(source) => network.voice_from_source(source)?,
            VoiceSource::Custom(id) => self.custom_voice_state(&network, &spec.network, id)?,
        };
        log::info!(
            "voice {} ready for {} in {} ms",
            voice.id,
            spec.network,
            start.elapsed().as_millis()
        );
        self.voices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key, state.clone());
        Ok((network, state))
    }

    fn custom_voice_state(
        &self,
        network: &Arc<dyn Network>,
        network_name: &str,
        id: &str,
    ) -> Result<Voice> {
        let voice = self
            .store
            .get(id)
            .ok_or_else(|| not_found(format!("No voice with id `{id}`")))?;
        let state_path = self.store.state_path(&voice, network_name);
        if state_path.exists() {
            match network.voice_from_source(&state_path.to_string_lossy()) {
                Ok(state) => return Ok(state),
                Err(e) => log::warn!("recomputing the state of {id}: {e:#}"),
            }
        }
        let stale = self.store.stale_states(&voice, network_name);
        if !network.can_clone() {
            // Without the cloning weights, a state from an earlier version is the only one.
            if let Some(path) = stale.last() {
                return network.voice_from_source(&path.to_string_lossy());
            }
            bail!(bad_request("voice", clone_unavailable(network_name)))
        }
        let (samples, rate) = self.store.read_sample(&voice)?;
        let prepared = crate::reference::prepare(&samples, rate);
        log::debug!(
            "voice {id}: recording of {:.1} s prepared to {:.1} s",
            samples.len() as f64 / rate as f64,
            prepared.len() as f64 / rate as f64
        );
        let state = network.voice_from_samples(prepared, rate)?;
        match network.export_voice(&state, &state_path) {
            Ok(()) => {
                for path in stale {
                    let _ = std::fs::remove_file(path);
                }
            }
            Err(e) => log::warn!("cannot save the state of {id}: {e:#}"),
        }
        Ok(state)
    }

    pub fn forget_voice(&self, id: &str) {
        self.audio_cache.clear();
        self.voices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|(_, voice), _| voice != id);
    }

    pub fn seed(&self) -> u64 {
        self.settings.seed.unwrap_or_else(rand::random)
    }

    /// Downloads what the enabled models need, then loads them and their default voices when
    /// `PRELOAD` is set.
    pub fn prepare(&self) -> Result<()> {
        let start = Instant::now();
        let mut sources: Vec<String> = Vec::new();
        let mut networks: Vec<&str> = Vec::new();
        for spec in &self.models {
            if !networks.contains(&spec.network.as_str()) {
                networks.push(&spec.network);
            }
            match &spec.g2p {
                Some(code) => {
                    sources.push(catalog::africa_g2p_source(code));
                    sources.extend(catalog::africa_voices(code).into_iter().map(|v| v.source));
                }
                None => {
                    for voice in catalog::BUILTIN_VOICES {
                        let wanted = match &self.settings.voices {
                            None => true,
                            Some(list) => {
                                list.iter().any(|v| v.eq_ignore_ascii_case(voice.id))
                                    || voice.id == catalog::native_voice(spec)
                            }
                        };
                        if wanted {
                            sources.push(crate::engine::defaults::get_predefined_voice(
                                &spec.network,
                                voice.id,
                            ));
                        }
                    }
                }
            }
        }
        sources.dedup();
        let downloads: Vec<&String> = sources
            .iter()
            .filter(|s| !matches!(crate::download::cached_path(s), Ok(Some(_))))
            .collect();
        if !downloads.is_empty() {
            log::info!("downloading {} voice and text files", downloads.len());
        }
        parallel(&downloads, 8, |source| {
            crate::download::download_if_necessary(source).map(|_| ())
        })?;
        let mut failures = Vec::new();
        if self.settings.preload {
            let results: Vec<(String, Result<()>)> = std::thread::scope(|s| {
                let handles: Vec<_> = networks
                    .iter()
                    .map(|name| {
                        (
                            name.to_string(),
                            s.spawn(move || self.network(name).map(|_| ())),
                        )
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|(name, h)| {
                        (
                            name,
                            h.join()
                                .unwrap_or_else(|_| Err(anyhow::anyhow!("panicked"))),
                        )
                    })
                    .collect()
            });
            for (name, result) in results {
                if let Err(e) = result {
                    failures.push(format!("{name}: {e:#}"));
                }
            }
            for spec in &self.models {
                if !self.network_is_loaded(&spec.network)
                    || spec.is_africa() && spec.id != self.default_model().id
                {
                    continue;
                }
                let voice = self.resolve_voice(spec, None)?;
                self.voice(spec, &voice)?;
            }
        }
        if !failures.is_empty() {
            bail!("cannot load {}", failures.join("; "))
        }
        if self.settings.preload {
            self.warm_up();
        }
        log::info!("ready in {:.1} s", start.elapsed().as_secs_f64());
        Ok(())
    }

    /// One short generation, so that the first request does not pay for cold caches, and with
    /// `SELF_TUNE` a measure of this CPU: on a machine too slow for the rule's parallelism, the
    /// ceiling goes down so that each stream stays faster than real time.
    fn warm_up(&self) {
        let spec = self.default_model().clone();
        let Ok(voice) = self.resolve_voice(&spec, None) else {
            return;
        };
        let Ok((network, state)) = self.voice(&spec, &voice) else {
            return;
        };
        let Ok(text) = self.front_end(
            &spec,
            "This is a short sentence to warm up the model.",
            false,
        ) else {
            return;
        };
        let stop = AtomicBool::new(false);
        // The first run pays for cold caches and the pool's start: measure the second.
        let mut measured = (0usize, Duration::ZERO);
        for _ in 0..2 {
            let mut samples = 0usize;
            let start = Instant::now();
            let mut sink = |pcm: &[f32]| -> Result<()> {
                samples += pcm.len();
                Ok(())
            };
            if let Err(e) = network.generate(&state, &text, 0, None, &stop, &mut sink) {
                log::warn!("warm-up failed: {e:#}");
                return;
            }
            measured = (samples, start.elapsed());
        }
        let (samples, elapsed) = measured;
        let rtf = samples as f64 / network.sample_rate() as f64 / elapsed.as_secs_f64();
        let s = &self.settings;
        let cores_used = (s.threads + 1).min(s.cpu_budget) as f64;
        let per_core = rtf / cores_used;
        let affordable = ((per_core * s.cpu_budget as f64) / 1.5).floor().max(1.0) as usize;
        log::info!(
            "warm-up: {rtf:.1}x real time on {} threads, about {per_core:.2}x per core",
            s.threads
        );
        if s.self_tune && affordable < s.max_parallel {
            log::warn!(
                "this CPU is slow for {} parallel generations: running at most {affordable} (set MAX_PARALLEL or SELF_TUNE=false to override)",
                s.max_parallel
            );
            self.admission.cap(affordable);
        }
    }
}

pub fn clone_unavailable(network: &str) -> String {
    if network == catalog::AFRICA_NETWORK {
        return "This model cannot clone voices.".into();
    }
    "Voice cloning needs Kyutai's gated weights: accept the terms at https://huggingface.co/kyutai/pocket-tts, set HF_TOKEN to a token of that account, and restart the server.".into()
}

#[cfg(test)]
pub struct FakeNetwork {
    clones: bool,
    /// The length of each recording it was conditioned on.
    pub prompts: Mutex<Vec<usize>>,
}

#[cfg(test)]
impl Network for FakeNetwork {
    fn sample_rate(&self) -> usize {
        24000
    }

    fn can_clone(&self) -> bool {
        self.clones
    }

    fn voice_from_source(&self, _: &str) -> Result<Voice> {
        Ok(Voice(Arc::new(())))
    }

    fn voice_from_samples(&self, samples: Vec<f32>, _: u32) -> Result<Voice> {
        self.prompts
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(samples.len());
        Ok(Voice(Arc::new(())))
    }

    fn export_voice(&self, _: &Voice, path: &Path) -> Result<()> {
        Ok(std::fs::write(path, b"state")?)
    }

    fn generate(
        &self,
        _: &Voice,
        _: &str,
        _: u64,
        _: Option<&Guard>,
        _: &AtomicBool,
        on_chunk: &mut ChunkSink,
    ) -> Result<()> {
        on_chunk(&[0.0; 2400])
    }
}

/// The language code of a voice's `language`: `fr`, `fr-FR` or `French` give `fr`.
fn language_code(language: &str) -> Option<String> {
    let base = language.split(['-', '_']).next().unwrap_or(language);
    catalog::resolve_model(base, &[]).map(|spec| spec.language)
}

fn builtin_source(spec: &ModelSpec, name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    if spec.is_africa() {
        let code = lower.trim_end_matches("_2");
        return catalog::africa_voices(code)
            .into_iter()
            .find(|v| v.id == lower)
            .map(|v| v.source);
    }
    catalog::BUILTIN_VOICES
        .iter()
        .find(|v| v.id == lower)
        .map(|v| crate::engine::defaults::get_predefined_voice(&spec.network, v.id))
}

/// Runs `job` on each item with up to `width` threads, and returns the first error.
fn parallel<T: Sync>(
    items: &[T],
    width: usize,
    job: impl Fn(&T) -> Result<()> + Sync,
) -> Result<()> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let errors = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..width.min(items.len()) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    if let Err(e) = job(item) {
                        errors.lock().unwrap_or_else(|e| e.into_inner()).push(e);
                    }
                }
            });
        }
    });
    match errors
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
        .into_iter()
        .next()
    {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::Resources;

    fn tts(extra: &[(&str, &str)]) -> (Tts, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let mut vars = vec![
            (
                "MODELS".to_string(),
                "english,french,africa-swh".to_string(),
            ),
            (
                "VOICES_DIR".to_string(),
                dir.path().to_string_lossy().into_owned(),
            ),
        ];
        vars.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        let resources = Resources {
            cpus: 4.0,
            cpu_quota: false,
            logical_cpus: 4,
            physical_cores: 4,
            memory_mb: 8000,
            simd: "avx2",
        };
        (
            Tts::new(Settings::from_vars(vars, resources).unwrap()).unwrap(),
            dir,
        )
    }

    #[test]
    fn the_front_end_normalizes_in_the_model_language() {
        let (server, _dir) = tts(&[]);
        let english = server.resolve_model(Some("en")).unwrap().clone();
        let french = server.resolve_model(Some("fr")).unwrap().clone();
        let text = "Le 25 juillet 1965, 2,5 %.";
        assert_eq!(
            server.front_end(&french, text, true).unwrap(),
            "Le vingt-cinq juillet mille neuf cent soixante-cinq, deux virgule cinq pour cent."
        );
        assert_eq!(server.front_end(&french, text, false).unwrap(), text);
        assert_eq!(
            server.front_end(&english, "In 1965.", true).unwrap(),
            "In nineteen sixty-five."
        );
        assert!(server.settings.text_normalization);
        let (off, _dir) = tts(&[("TEXT_NORMALIZATION", "false")]);
        assert!(!off.settings.text_normalization);
        assert!(
            super::Settings::from_vars(
                vec![("TEXT_NORMALIZATION".into(), "maybe".into())],
                crate::resources::Resources {
                    cpus: 1.0,
                    cpu_quota: false,
                    logical_cpus: 1,
                    physical_cores: 1,
                    memory_mb: 1000,
                    simd: "avx2",
                },
            )
            .is_err()
        );
    }

    #[test]
    fn openai_voices_map_to_built_in_ones() {
        let (tts, _dir) = tts(&[]);
        let english = tts.resolve_model(Some("tts-1")).unwrap().clone();
        let french = tts.resolve_model(Some("fr")).unwrap().clone();
        let swahili = tts.resolve_model(Some("swahili")).unwrap().clone();
        let id = |spec: &ModelSpec, name: Option<&str>| tts.resolve_voice(spec, name).unwrap().id;
        assert_eq!(id(&english, Some("alloy")), "alba");
        assert_eq!(id(&french, Some("alloy")), "estelle");
        assert_eq!(id(&french, None), "estelle");
        assert_eq!(id(&english, Some("echo")), "jean");
        assert_eq!(id(&english, Some("NOVA")), "eve");
        assert_eq!(id(&english, Some("Estelle")), "estelle");
        assert_eq!(id(&swahili, Some("alloy")), "swh");
        assert_eq!(id(&swahili, Some("swh_2")), "swh_2");
        assert!(tts.resolve_voice(&english, Some("nobody")).is_err());
        assert!(tts.resolve_voice(&swahili, Some("alba")).is_err());
    }

    #[test]
    fn aliases_and_defaults_come_from_settings() {
        let (tts, _dir) = tts(&[
            ("VOICE_ALIASES", "alloy=vera,narrator=george"),
            ("DEFAULT_VOICE", "paul"),
        ]);
        let english = tts.resolve_model(None).unwrap().clone();
        assert_eq!(
            tts.resolve_voice(&english, Some("alloy")).unwrap().id,
            "vera"
        );
        assert_eq!(
            tts.resolve_voice(&english, Some("narrator")).unwrap().id,
            "george"
        );
        assert_eq!(tts.resolve_voice(&english, None).unwrap().id, "paul");
    }

    #[test]
    fn cloned_voices_are_found_by_id() {
        let (tts, _dir) = tts(&[]);
        let voice = tts
            .store
            .create("Me", None, None, &vec![0.1; 24000 * 4])
            .unwrap();
        let english = tts.resolve_model(None).unwrap().clone();
        let resolved = tts.resolve_voice(&english, Some(&voice.id)).unwrap();
        assert_eq!(resolved.source, VoiceSource::Custom(voice.id.clone()));
    }

    fn recording(silence: f64, speech: f64) -> Vec<f32> {
        let mut samples = vec![0.0; (silence * 24000.0) as usize];
        samples.extend((0..(speech * 24000.0) as usize).map(|i| (i as f32 * 0.05).sin() * 0.01));
        samples.extend(vec![0.0; (silence * 24000.0) as usize]);
        samples
    }

    #[test]
    fn cloned_voices_are_conditioned_on_the_prepared_recording() {
        let (tts, _dir) = tts(&[]);
        let fake = tts.set_fake_network("english", true);
        let voice = tts
            .store
            .create("Me", None, None, &recording(2.0, 15.0))
            .unwrap();
        let english = tts.resolve_model(None).unwrap().clone();
        let resolved = tts.resolve_voice(&english, Some(&voice.id)).unwrap();
        tts.voice(&english, &resolved).unwrap();
        let heard = fake.prompts.lock().unwrap()[0] as f64 / 24000.0;
        assert!(heard <= crate::reference::MAX_SECONDS, "{heard}");
        assert!(tts.store.state_path(&voice, "english").exists());
        assert_eq!(tts.store.read_sample(&voice).unwrap().0.len(), 19 * 24000);
    }

    #[test]
    fn states_of_earlier_versions_are_computed_again_when_the_model_can_clone() {
        let (tts, _dir) = tts(&[]);
        let voice = tts
            .store
            .create("Me", None, None, &recording(0.5, 4.0))
            .unwrap();
        let old = voice.dir.join("state.english.safetensors");
        std::fs::write(&old, b"state").unwrap();
        let english = tts.resolve_model(None).unwrap().clone();
        let resolved = tts.resolve_voice(&english, Some(&voice.id)).unwrap();

        let fake = tts.set_fake_network("english", false);
        assert!(tts.custom_voice_works_with(&voice, "english"));
        tts.voice(&english, &resolved).unwrap();
        assert!(fake.prompts.lock().unwrap().is_empty());
        assert!(old.exists() && !tts.store.state_path(&voice, "english").exists());

        tts.forget_voice(&voice.id);
        let fake = tts.set_fake_network("english", true);
        tts.voice(&english, &resolved).unwrap();
        assert_eq!(fake.prompts.lock().unwrap().len(), 1);
        assert!(!old.exists() && tts.store.state_path(&voice, "english").exists());

        tts.forget_voice(&voice.id);
        let fake = tts.set_fake_network("english", true);
        tts.voice(&english, &resolved).unwrap();
        assert!(fake.prompts.lock().unwrap().is_empty());
    }

    #[test]
    fn a_voice_without_any_state_needs_a_model_that_clones() {
        let (tts, _dir) = tts(&[]);
        let voice = tts
            .store
            .create("Me", None, None, &recording(0.5, 4.0))
            .unwrap();
        tts.set_fake_network("english", false);
        assert!(!tts.custom_voice_works_with(&voice, "english"));
        let english = tts.resolve_model(None).unwrap().clone();
        let resolved = tts.resolve_voice(&english, Some(&voice.id)).unwrap();
        assert!(tts.voice(&english, &resolved).is_err());
    }

    #[test]
    fn openai_model_names_follow_the_voices_language() {
        let (tts, _dir) = tts(&[("VOICE_ALIASES", "narrator=estelle")]);
        let model = |name: Option<&str>, voice: Option<&str>| {
            tts.resolve_speech_model(name, voice).unwrap().id.clone()
        };
        assert_eq!(model(Some("tts-1"), Some("estelle")), "french");
        assert_eq!(model(Some("TTS-1-HD"), Some("Estelle")), "french");
        assert_eq!(model(Some("gpt-4o-mini-tts"), Some("jane")), "english");
        assert_eq!(model(Some("pocket-tts"), Some("swh_2")), "africa-swh");
        assert_eq!(model(Some("tts-1"), Some("narrator")), "french");
        assert_eq!(model(Some("tts-1"), Some("alloy")), "english");
        assert_eq!(model(Some("tts-1"), Some("nova")), "english");
        assert_eq!(model(Some("tts-1"), None), "english");
        assert_eq!(model(Some("tts-1"), Some("juergen")), "english");
        assert_eq!(model(Some("tts-1"), Some("nobody")), "english");
        assert_eq!(model(Some("english"), Some("estelle")), "english");
        assert_eq!(model(None, Some("estelle")), "english");

        let french_voice = tts
            .store
            .create("Marie", Some("fr-FR".into()), None, &vec![0.1; 24000 * 4])
            .unwrap();
        assert_eq!(model(Some("tts-1"), Some(&french_voice.id)), "french");
        let unknown = tts
            .store
            .create("Anon", None, None, &vec![0.1; 24000 * 4])
            .unwrap();
        assert_eq!(model(Some("tts-1"), Some(&unknown.id)), "english");
        tts.set_fake_network("english", false);
        tts.set_fake_network("french", false);
        tts.set_fake_network("africa", true);
        assert_eq!(model(Some("tts-1"), Some(&unknown.id)), "africa-swh");
    }

    #[test]
    fn french_by_default_still_follows_english_voices() {
        let (tts, _dir) = tts(&[("DEFAULT_MODEL", "french")]);
        let model = |voice: Option<&str>| {
            tts.resolve_speech_model(Some("tts-1"), voice)
                .unwrap()
                .id
                .clone()
        };
        assert_eq!(model(Some("jane")), "english");
        assert_eq!(model(Some("alloy")), "french");
        assert_eq!(model(None), "french");
    }

    #[test]
    fn models_must_be_enabled() {
        let (tts, _dir) = tts(&[]);
        assert!(tts.resolve_model(Some("german")).is_err());
        assert_eq!(
            tts.resolve_model(Some("gpt-4o-mini-tts")).unwrap().id,
            "english"
        );
        assert!(
            Tts::new(
                Settings::from_vars(
                    [("MODELS".to_string(), "klingon".to_string())],
                    Resources {
                        cpus: 1.0,
                        cpu_quota: false,
                        logical_cpus: 1,
                        physical_cores: 1,
                        memory_mb: 1000,
                        simd: "avx2"
                    }
                )
                .unwrap()
            )
            .is_err()
        );
    }
}
