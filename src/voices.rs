//! The voice directory: cloned voices and consent recordings, kept on disk so they survive
//! restarts. A voice lives in `<dir>/<id>/` (`voice.json`, `sample.wav`, and the voice state of
//! each network it was used with). An audio file dropped in `<dir>` becomes a voice named after
//! the file, found on the next listing or request. Consents live in `<dir>/.consents/<id>/`.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

pub const SAMPLE_RATE: u32 = 24_000;
/// The version of the voice states: 2 since recordings are prepared (`crate::reference`) before
/// conditioning on them. States of an earlier version are computed again.
const STATE_VERSION: u32 = 2;
pub const MIN_SAMPLE_SECONDS: f64 = 3.0;
pub const MAX_SAMPLE_SECONDS: f64 = 60.0;
const AUDIO_EXTENSIONS: &[&str] = &[
    "wav", "mp3", "flac", "ogg", "opus", "m4a", "webm", "aac", "mp4",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomVoice {
    pub id: String,
    pub name: String,
    pub created_at: u64,
    pub language: Option<String>,
    /// The recording, relative to the voice's folder.
    pub sample: String,
    pub sample_duration: f64,
    #[serde(default)]
    pub consent: Option<String>,
    #[serde(skip)]
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Consent {
    pub id: String,
    pub name: String,
    pub language: String,
    pub created_at: u64,
    pub recording: String,
}

pub struct VoiceStore {
    dir: PathBuf,
    voices: RwLock<HashMap<String, CustomVoice>>,
    consents: RwLock<HashMap<String, Consent>>,
    last_refresh: std::sync::Mutex<std::time::Instant>,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn new_id(prefix: &str) -> String {
    let bytes: [u8; 12] = rand::random();
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("{prefix}_{hex}")
}

/// A file stem as a voice id: lowercase letters, digits, `_` and `-`.
pub fn slug(stem: &str) -> String {
    let slug: String = stem
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    slug.trim_matches('_').to_string()
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

impl VoiceStore {
    pub fn open(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir.join(".consents"))
            .with_context(|| format!("cannot create the voice directory {}", dir.display()))?;
        let store = Self {
            dir: dir.to_path_buf(),
            voices: RwLock::default(),
            consents: RwLock::default(),
            last_refresh: std::sync::Mutex::new(
                std::time::Instant::now() - std::time::Duration::from_secs(60),
            ),
        };
        store.refresh();
        store.load_consents();
        Ok(store)
    }

    /// Reads the directory again, picking up voices and audio files added by hand.
    pub fn refresh(&self) {
        let mut found = HashMap::new();
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        let mut loose = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if path.is_dir() {
                match read_voice(&path) {
                    Ok(Some(voice)) => {
                        found.insert(voice.id.clone(), voice);
                    }
                    Ok(None) => {}
                    Err(e) => log::warn!("ignoring {}: {e:#}", path.display()),
                }
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_lowercase().as_str()))
            {
                loose.push(path);
            }
        }
        for path in loose {
            let stem = slug(&path.file_stem().unwrap_or_default().to_string_lossy());
            if stem.is_empty() || found.contains_key(&stem) {
                continue;
            }
            match adopt_file(&self.dir, &path, &stem) {
                Ok(voice) => {
                    log::info!("found the voice {} in {}", voice.id, path.display());
                    found.insert(voice.id.clone(), voice);
                }
                Err(e) => log::warn!("ignoring {}: {e:#}", path.display()),
            }
        }
        *self.voices.write().unwrap_or_else(|e| e.into_inner()) = found;
    }

    fn load_consents(&self) {
        let mut consents = HashMap::new();
        if let Ok(entries) = std::fs::read_dir(self.dir.join(".consents")) {
            for entry in entries.flatten() {
                let meta = entry.path().join("consent.json");
                if let Ok(text) = std::fs::read_to_string(&meta)
                    && let Ok(consent) = serde_json::from_str::<Consent>(&text)
                {
                    consents.insert(consent.id.clone(), consent);
                }
            }
        }
        *self.consents.write().unwrap_or_else(|e| e.into_inner()) = consents;
    }

    pub fn get(&self, id: &str) -> Option<CustomVoice> {
        if let Some(voice) = self
            .voices
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
        {
            return Some(voice.clone());
        }
        // A voice dropped in the directory since the last look: look again, at most once a
        // second, since every request for a built-in voice asks here first.
        let mut last = self.last_refresh.lock().unwrap_or_else(|e| e.into_inner());
        if last.elapsed() < std::time::Duration::from_secs(1) {
            return None;
        }
        *last = std::time::Instant::now();
        drop(last);
        self.refresh();
        self.voices
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .cloned()
    }

    pub fn list(&self) -> Vec<CustomVoice> {
        let mut voices: Vec<CustomVoice> = self
            .voices
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        voices.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        voices
    }

    /// The voice state computed for `network`, the same for its f32 and int8 weights.
    pub fn state_path(&self, voice: &CustomVoice, network: &str) -> PathBuf {
        voice
            .dir
            .join(format!("state.{network}.v{STATE_VERSION}.safetensors"))
    }

    /// States of `network` computed by earlier versions, from the recording as they prepared it,
    /// the newest last.
    pub fn stale_states(&self, voice: &CustomVoice, network: &str) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(&voice.dir) else {
            return Vec::new();
        };
        let prefix = format!("state.{network}.");
        let mut stale: Vec<(u32, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let version = name.strip_prefix(&prefix)?.strip_suffix("safetensors")?;
                let version = match version {
                    "" => 1,
                    v => v.strip_prefix('v')?.strip_suffix('.')?.parse().ok()?,
                };
                (version < STATE_VERSION).then(|| (version, entry.path()))
            })
            .collect();
        stale.sort();
        stale.into_iter().map(|(_, path)| path).collect()
    }

    pub fn read_sample(&self, voice: &CustomVoice) -> Result<(Vec<f32>, u32)> {
        crate::engine::audio::audio_read(&voice.dir.join(&voice.sample))
    }

    /// Saves a new voice from a decoded recording, already checked.
    pub fn create(
        &self,
        name: &str,
        language: Option<String>,
        consent: Option<String>,
        samples: &[f32],
    ) -> Result<CustomVoice> {
        let id = new_id("voice");
        let dir = self.dir.join(&id);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("sample.wav"), wav_bytes(samples))?;
        let voice = CustomVoice {
            id: id.clone(),
            name: name.to_string(),
            created_at: now(),
            language,
            sample: "sample.wav".into(),
            sample_duration: round2(samples.len() as f64 / SAMPLE_RATE as f64),
            consent,
            dir: dir.clone(),
        };
        write_json(&dir.join("voice.json"), &voice)?;
        self.voices
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, voice.clone());
        Ok(voice)
    }

    pub fn delete(&self, id: &str) -> Result<bool> {
        let Some(voice) = self.get(id) else {
            return Ok(false);
        };
        if let Some(file) = voice.sample.strip_prefix("../")
            && !file.contains(['/', '\\'])
        {
            let _ = std::fs::remove_file(self.dir.join(file));
        }
        std::fs::remove_dir_all(&voice.dir)
            .with_context(|| format!("cannot delete {}", voice.dir.display()))?;
        self.voices
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
        Ok(true)
    }

    pub fn consent(&self, id: &str) -> Option<Consent> {
        self.consents
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .cloned()
    }

    pub fn consents(&self) -> Vec<Consent> {
        let mut consents: Vec<Consent> = self
            .consents
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        consents.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        consents
    }

    pub fn create_consent(&self, name: &str, language: &str, samples: &[f32]) -> Result<Consent> {
        let id = new_id("cons");
        let dir = self.dir.join(".consents").join(&id);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("recording.wav"), wav_bytes(samples))?;
        let consent = Consent {
            id: id.clone(),
            name: name.to_string(),
            language: language.to_string(),
            created_at: now(),
            recording: "recording.wav".into(),
        };
        write_json(&dir.join("consent.json"), &consent)?;
        self.consents
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, consent.clone());
        Ok(consent)
    }

    pub fn rename_consent(&self, id: &str, name: &str) -> Result<Option<Consent>> {
        let mut consents = self.consents.write().unwrap_or_else(|e| e.into_inner());
        let Some(consent) = consents.get_mut(id) else {
            return Ok(None);
        };
        consent.name = name.to_string();
        write_json(
            &self.dir.join(".consents").join(id).join("consent.json"),
            consent,
        )?;
        Ok(Some(consent.clone()))
    }

    pub fn delete_consent(&self, id: &str) -> Result<bool> {
        if !valid_id(id)
            || self
                .consents
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .remove(id)
                .is_none()
        {
            return Ok(false);
        }
        std::fs::remove_dir_all(self.dir.join(".consents").join(id))?;
        Ok(true)
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn read_voice(dir: &Path) -> Result<Option<CustomVoice>> {
    let meta = dir.join("voice.json");
    if !meta.exists() {
        return Ok(None);
    }
    let mut voice: CustomVoice = serde_json::from_str(&std::fs::read_to_string(&meta)?)?;
    voice.dir = dir.to_path_buf();
    if !dir.join(&voice.sample).exists() {
        bail!("its recording {} is missing", voice.sample)
    }
    Ok(Some(voice))
}

/// Gives an audio file dropped in the directory a folder with its metadata.
fn adopt_file(root: &Path, path: &Path, id: &str) -> Result<CustomVoice> {
    let (samples, rate) = crate::engine::audio::audio_read(path)?;
    let duration = samples.len() as f64 / rate as f64;
    if duration < 1.0 {
        bail!("it is shorter than a second")
    }
    let dir = root.join(id);
    std::fs::create_dir_all(&dir)?;
    let created_at = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or_else(now, |d| d.as_secs());
    let voice = CustomVoice {
        id: id.to_string(),
        name: path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        created_at,
        language: None,
        sample: format!(
            "../{}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ),
        sample_duration: round2(duration.min(MAX_SAMPLE_SECONDS)),
        consent: None,
        dir: dir.clone(),
    };
    write_json(&dir.join("voice.json"), &voice)?;
    Ok(voice)
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let mut out = crate::encode::wav_header(SAMPLE_RATE, (samples.len() * 2) as u32);
    out.extend(
        samples
            .iter()
            .flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()),
    );
    out
}

/// Decodes an uploaded recording to mono at 24 kHz. Besides what symphonia reads (WAV, MP3,
/// FLAC, Ogg Vorbis, AAC/MP4), Opus in WebM or Ogg, as browsers record it, goes through libopus.
pub fn decode_upload(
    bytes: &[u8],
    filename: Option<&str>,
    content_type: Option<&str>,
) -> Result<Vec<f32>> {
    let extension = filename
        .and_then(|f| Path::new(f).extension())
        .and_then(|e| e.to_str())
        .map(str::to_lowercase)
        .or_else(|| {
            content_type
                .and_then(extension_for_mime)
                .map(str::to_string)
        });
    let (samples, rate) = decode_with_symphonia(bytes, extension.as_deref())?;
    let samples = if rate == SAMPLE_RATE {
        samples
    } else {
        ptts::audio::resample(samples, rate as usize, SAMPLE_RATE as usize)?
    };
    Ok(samples)
}

fn extension_for_mime(mime: &str) -> Option<&'static str> {
    let base = mime.split(';').next()?.trim().to_lowercase();
    Some(match base.as_str() {
        "audio/wav" | "audio/x-wav" | "audio/wave" | "audio/vnd.wave" => "wav",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/flac" | "audio/x-flac" => "flac",
        "audio/ogg" | "application/ogg" => "ogg",
        "audio/opus" => "opus",
        "audio/webm" | "video/webm" => "webm",
        "audio/aac" => "aac",
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" | "video/mp4" => "m4a",
        _ => return None,
    })
}

fn decode_with_symphonia(bytes: &[u8], extension: Option<&str>) -> Result<(Vec<f32>, u32)> {
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::{CODEC_TYPE_OPUS, DecoderOptions};
    use symphonia::core::errors::Error as SymphoniaError;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let stream = MediaSourceStream::new(
        Box::new(std::io::Cursor::new(bytes.to_vec())),
        Default::default(),
    );
    let mut hint = Hint::new();
    if let Some(ext) = extension {
        hint.with_extension(ext);
    }
    let options = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let probed = symphonia::default::get_probe()
        .format(&hint, stream, &options, &MetadataOptions::default())
        .context("unsupported audio format")?;
    let mut format = probed.format;
    let track = format.default_track().context("no audio track")?;
    let track_id = track.id;
    let params = track.codec_params.clone();
    let mut samples = Vec::new();
    if params.codec == CODEC_TYPE_OPUS {
        let channels = params.channels.map_or(1, |c| c.count()).clamp(1, 2);
        let mut decoder = opus::Decoder::new(
            48_000,
            if channels == 2 {
                opus::Channels::Stereo
            } else {
                opus::Channels::Mono
            },
        )?;
        let mut buffer = vec![0f32; 5760 * channels];
        loop {
            let packet = match format.next_packet() {
                Ok(p) => p,
                Err(SymphoniaError::IoError(_)) | Err(SymphoniaError::ResetRequired) => break,
                Err(e) => return Err(e).context("cannot read the recording"),
            };
            if packet.track_id() != track_id || packet.data.is_empty() {
                continue;
            }
            let Ok(n) = decoder.decode_float(&packet.data, &mut buffer, false) else {
                continue;
            };
            for frame in buffer[..n * channels].chunks_exact(channels) {
                samples.push(frame.iter().sum::<f32>() / channels as f32);
            }
        }
        // Opus streams start with the encoder's delay, 312 samples at 48 kHz for libopus.
        let skip = params.delay.map_or(312, |d| d as usize).min(samples.len());
        samples.drain(..skip);
        return Ok((samples, 48_000));
    }
    let mut decoder = symphonia::default::get_codecs()
        .make(&params, &DecoderOptions::default())
        .context("unsupported audio codec")?;
    let mut rate = params.sample_rate;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(_)) | Err(SymphoniaError::ResetRequired) => break,
            Err(e) => return Err(e).context("cannot read the recording"),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(e).context("cannot decode the recording"),
        };
        let spec = *decoded.spec();
        rate.get_or_insert(spec.rate);
        let channels = spec.channels.count();
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        for frame in buffer.samples().chunks_exact(channels) {
            samples.push(frame.iter().sum::<f32>() / channels as f32);
        }
    }
    Ok((samples, rate.context("no sample rate")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f64) -> Vec<f32> {
        (0..(seconds * SAMPLE_RATE as f64) as usize)
            .map(|i| (i as f32 * 0.05).sin() * 0.3)
            .collect()
    }

    #[test]
    fn voices_persist_and_are_found_again() {
        let dir = tempfile::tempdir().unwrap();
        let store = VoiceStore::open(dir.path()).unwrap();
        let voice = store
            .create("Narrator", Some("en".into()), None, &tone(4.0))
            .unwrap();
        assert!(voice.id.starts_with("voice_"));
        assert_eq!(voice.sample_duration, 4.0);
        let reopened = VoiceStore::open(dir.path()).unwrap();
        let again = reopened.get(&voice.id).unwrap();
        assert_eq!(again.name, "Narrator");
        assert_eq!(reopened.read_sample(&again).unwrap().0.len(), 4 * 24000);
        assert!(reopened.delete(&voice.id).unwrap());
        assert!(reopened.get(&voice.id).is_none());
        assert!(!dir.path().join(&voice.id).exists());
        assert!(!reopened.delete(&voice.id).unwrap());
    }

    #[test]
    fn states_of_earlier_versions_are_stale() {
        let dir = tempfile::tempdir().unwrap();
        let store = VoiceStore::open(dir.path()).unwrap();
        let voice = store.create("Me", None, None, &tone(4.0)).unwrap();
        assert!(store.stale_states(&voice, "english").is_empty());
        for name in [
            "state.english.v1.safetensors",
            "state.english.safetensors",
            "state.english_24l.safetensors",
            "state.english.v9.safetensors",
            "state.english.vx.safetensors",
        ] {
            std::fs::write(voice.dir.join(name), b"x").unwrap();
        }
        std::fs::write(store.state_path(&voice, "english"), b"x").unwrap();
        assert_eq!(
            store.state_path(&voice, "english"),
            voice.dir.join("state.english.v2.safetensors")
        );
        let stale: Vec<String> = store
            .stale_states(&voice, "english")
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            stale,
            ["state.english.safetensors", "state.english.v1.safetensors"]
        );
        assert_eq!(store.stale_states(&voice, "english_24l").len(), 1);
    }

    #[test]
    fn dropped_files_become_voices() {
        let dir = tempfile::tempdir().unwrap();
        let store = VoiceStore::open(dir.path()).unwrap();
        std::fs::write(dir.path().join("My Voice.wav"), wav_bytes(&tone(2.0))).unwrap();
        std::fs::write(dir.path().join("notes.txt"), "x").unwrap();
        *store.last_refresh.lock().unwrap() -= std::time::Duration::from_secs(5);
        assert!(store.get("my_voice").is_some());
        let listed = store.list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "My Voice");
        assert_eq!(listed[0].sample_duration, 2.0);
        assert!(store.read_sample(&listed[0]).is_ok());
        assert!(store.delete("my_voice").unwrap());
        assert!(!dir.path().join("My Voice.wav").exists());
        store.refresh();
        assert!(store.list().is_empty());
    }

    #[test]
    fn consents_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let store = VoiceStore::open(dir.path()).unwrap();
        let consent = store.create_consent("Jane", "en-US", &tone(1.0)).unwrap();
        assert!(consent.id.starts_with("cons_"));
        let reopened = VoiceStore::open(dir.path()).unwrap();
        assert_eq!(reopened.consent(&consent.id).unwrap().language, "en-US");
        assert_eq!(
            reopened
                .rename_consent(&consent.id, "J")
                .unwrap()
                .unwrap()
                .name,
            "J"
        );
        assert_eq!(
            VoiceStore::open(dir.path()).unwrap().consents()[0].name,
            "J"
        );
        assert!(reopened.delete_consent(&consent.id).unwrap());
        assert!(reopened.consent(&consent.id).is_none());
        assert!(!reopened.delete_consent("../x").unwrap());
    }

    #[test]
    fn uploads_decode_to_24k_mono() {
        let wav = wav_bytes(&tone(1.0));
        assert_eq!(
            decode_upload(&wav, Some("a.wav"), None).unwrap().len(),
            24000
        );
        assert_eq!(
            decode_upload(&wav, None, Some("audio/x-wav"))
                .unwrap()
                .len(),
            24000
        );
        assert_eq!(decode_upload(&wav, None, None).unwrap().len(), 24000);
        assert!(decode_upload(b"garbage", Some("a.wav"), None).is_err());
    }

    #[test]
    fn browser_opus_recordings_decode() {
        let mut enc = crate::encode::encoder(crate::encode::Format::Opus, 24000).unwrap();
        let mut ogg = enc.push(&tone(2.0)).unwrap();
        ogg.extend(enc.finish().unwrap());
        let samples = decode_upload(&ogg, None, Some("audio/ogg; codecs=opus")).unwrap();
        let seconds = samples.len() as f64 / 24000.0;
        assert!((seconds - 2.0).abs() < 0.1, "{seconds}");
    }

    #[test]
    fn slugs_are_safe_ids() {
        assert_eq!(slug("My Voice"), "my_voice");
        assert_eq!(slug("../../etc"), "etc");
        assert!(!valid_id("../x"));
    }
}
