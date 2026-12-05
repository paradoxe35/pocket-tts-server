//! Every setting comes from the environment; `README.md` documents each one.

use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;

use crate::resources::{Resources, default_cpu_budget, plan};

/// int8 weights are faster than f32 and sound the same (README, Performance), where xn has
/// int8 kernels for the CPU the binary was built for: AVX2 (x86-64-v3) or NEON.
pub const FAST_INT8: bool = cfg!(any(target_feature = "avx2", target_arch = "aarch64"));

pub const DEFAULT_MODELS: &str = "english,french,german,portuguese,italian,spanish,dutch";

#[derive(Debug, Clone, PartialEq)]
pub enum Cors {
    Off,
    Any,
    Origins(Vec<String>),
}

/// Which generations the collapse check guards: each chunk of theirs is generated whole and
/// checked before it is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollapseCheck {
    /// Cloned voices, where collapses happen.
    Cloned,
    All,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub host: IpAddr,
    pub port: u16,
    pub api_keys: Vec<String>,
    pub models_dir: PathBuf,
    pub voices_dir: PathBuf,
    pub models: Vec<String>,
    /// Built-in voices to download, `None` for all of them.
    pub voices: Option<Vec<String>>,
    pub default_model: String,
    /// `None` uses each model's native voice.
    pub default_voice: Option<String>,
    pub voice_aliases: Vec<(String, String)>,
    /// Whether `GET /v1/models` lists OpenAI's model names, which requests accept either way.
    pub list_model_aliases: bool,
    pub hf_token: Option<String>,
    pub hf_endpoint: String,
    pub offline: bool,
    pub resources: Resources,
    pub cpu_budget: usize,
    /// Threads of the tensor pool, which one generation at a time drives.
    pub threads: usize,
    pub max_parallel: usize,
    pub max_queue: usize,
    pub queue_timeout_secs: u64,
    /// Free memory below which no new generation starts, in MB.
    pub memory_guard_mb: u64,
    pub nice: i32,
    /// Whether to pin the process to `cpu_budget` CPUs.
    pub pin_cpus: bool,
    pub audio_cache_mb: usize,
    pub self_tune: bool,
    /// How the CPU settings were chosen, for the startup log.
    pub tuning: String,
    pub max_input_chars: usize,
    pub log_level: log::LevelFilter,
    pub cors: Cors,
    pub quantize: bool,
    pub preload: bool,
    pub web_ui: bool,
    pub text_normalization: bool,
    pub collapse_check: CollapseCheck,
    /// How many times a chunk that fails the collapse check is generated again; 0 turns the
    /// check off.
    pub collapse_retries: usize,
    pub voice_cloning: bool,
    pub require_voice_consent: bool,
    pub max_upload_bytes: usize,
    pub seed: Option<u64>,
}

impl Settings {
    pub fn from_env() -> Result<Self> {
        Self::from_vars(std::env::vars(), Resources::detect())
    }

    pub fn from_vars(
        vars: impl IntoIterator<Item = (String, String)>,
        resources: Resources,
    ) -> Result<Self> {
        let vars: HashMap<String, String> = vars
            .into_iter()
            .map(|(k, v)| (k, v.trim().to_string()))
            .filter(|(_, v)| !v.is_empty())
            .collect();
        let get = |key: &str| vars.get(key).map(String::as_str);

        let data_dir = PathBuf::from(get("DATA_DIR").unwrap_or("data"));
        let models_dir = get("MODELS_DIR").map_or_else(|| data_dir.join("models"), PathBuf::from);
        let voices_dir = get("VOICES_DIR").map_or_else(|| data_dir.join("voices"), PathBuf::from);
        let models = list(get("MODELS").unwrap_or(DEFAULT_MODELS));
        if models.is_empty() {
            bail!("MODELS must name at least one model")
        }
        let default_model = get("DEFAULT_MODEL")
            .map(str::to_string)
            .unwrap_or_else(|| models[0].clone());
        let voices = match get("VOICES") {
            None | Some("all") => None,
            Some(v) => Some(list(v)),
        };
        let either = |a: &'static str, b: &'static str| {
            get(a).map(|v| (a, v)).or_else(|| get(b).map(|v| (b, v)))
        };
        let cpu_budget = number(
            get("CPU_BUDGET"),
            "CPU_BUDGET",
            default_cpu_budget(resources.cores()),
        )?;
        let auto = plan(cpu_budget, resources.memory_mb);
        let threads = match either("THREADS_PER_REQUEST", "THREADS") {
            Some((name, v)) => number(Some(v), name, 1)?,
            None => auto.threads_per_request,
        };
        let max_parallel = match either("MAX_PARALLEL", "MAX_CONCURRENCY") {
            Some((name, v)) => number(Some(v), name, 1)?,
            None => auto.max_parallel,
        };
        if threads == 0 || max_parallel == 0 || cpu_budget == 0 {
            bail!("CPU_BUDGET, THREADS_PER_REQUEST and MAX_PARALLEL must be at least 1")
        }
        let tuning = format!(
            "{:.1} CPUs ({} logical, {} physical cores), {} MB free, {}: CPU budget {cpu_budget}{}, {threads} threads per request{}, {max_parallel} in parallel{}",
            resources.cpus,
            resources.logical_cpus,
            resources.physical_cores,
            resources.memory_mb,
            resources.simd,
            if get("CPU_BUDGET").is_some() {
                " (CPU_BUDGET)"
            } else {
                " (one core left free above 2)"
            },
            if threads == auto.threads_per_request {
                ""
            } else {
                " (set)"
            },
            if max_parallel == auto.max_parallel {
                ""
            } else {
                " (set)"
            },
        );
        let cors = match get("CORS_ORIGINS") {
            None | Some("*") => Cors::Any,
            Some("off") | Some("none") | Some("false") => Cors::Off,
            Some(v) => Cors::Origins(list(v)),
        };
        let voice_aliases = list(get("VOICE_ALIASES").unwrap_or(""))
            .into_iter()
            .map(|entry| {
                entry
                    .split_once('=')
                    .map(|(a, v)| (a.trim().to_lowercase(), v.trim().to_string()))
                    .filter(|(a, v)| !a.is_empty() && !v.is_empty())
                    .with_context(|| {
                        format!("VOICE_ALIASES takes alias=voice pairs, not `{entry}`")
                    })
            })
            .collect::<Result<_>>()?;

        // A CPU quota already holds the server to its budget, and pinning there could put
        // several containers on the same cores.
        let pin_cpus = flag(get("PIN_CPUS"), "PIN_CPUS", !resources.cpu_quota)?;
        Ok(Self {
            host: get("HOST")
                .unwrap_or("0.0.0.0")
                .parse()
                .context("HOST must be an IP address")?,
            port: number(get("PORT"), "PORT", 8000)?,
            api_keys: get("API_KEY").map(list).unwrap_or_default(),
            models_dir,
            voices_dir,
            models,
            voices,
            default_model,
            default_voice: get("DEFAULT_VOICE").map(str::to_string),
            voice_aliases,
            list_model_aliases: flag(get("LIST_MODEL_ALIASES"), "LIST_MODEL_ALIASES", false)?,
            hf_token: get("HF_TOKEN")
                .or(get("HUGGING_FACE_HUB_TOKEN"))
                .map(str::to_string),
            hf_endpoint: get("HF_ENDPOINT")
                .unwrap_or("https://huggingface.co")
                .to_string(),
            offline: flag(get("OFFLINE"), "OFFLINE", false)?,
            resources,
            cpu_budget,
            threads,
            max_parallel,
            max_queue: number(get("MAX_QUEUE"), "MAX_QUEUE", (max_parallel * 8).max(16))?,
            queue_timeout_secs: match either("QUEUE_TIMEOUT_SECS", "QUEUE_TIMEOUT") {
                Some((name, v)) => number(Some(v), name, 60)?,
                None => 120,
            },
            memory_guard_mb: number(get("MEMORY_GUARD_MB"), "MEMORY_GUARD_MB", 256)?,
            nice: number(get("NICE"), "NICE", 10)?,
            pin_cpus,
            audio_cache_mb: number(get("AUDIO_CACHE_MB"), "AUDIO_CACHE_MB", 32)?,
            self_tune: flag(get("SELF_TUNE"), "SELF_TUNE", true)?,
            tuning,
            max_input_chars: number(get("MAX_INPUT_CHARS"), "MAX_INPUT_CHARS", 4096)?,
            log_level: get("LOG_LEVEL")
                .unwrap_or("info")
                .parse()
                .context("LOG_LEVEL must be one of off, error, warn, info, debug, trace")?,
            cors,
            quantize: flag(get("QUANTIZE"), "QUANTIZE", FAST_INT8)?,
            preload: flag(get("PRELOAD"), "PRELOAD", true)?,
            web_ui: flag(get("WEB_UI"), "WEB_UI", true)?,
            text_normalization: flag(get("TEXT_NORMALIZATION"), "TEXT_NORMALIZATION", true)?,
            collapse_check: match get("COLLAPSE_CHECK")
                .map(str::to_ascii_lowercase)
                .as_deref()
            {
                None | Some("cloned") => CollapseCheck::Cloned,
                Some("all") => CollapseCheck::All,
                Some(v) => bail!("COLLAPSE_CHECK must be cloned or all, got `{v}`"),
            },
            collapse_retries: number(get("COLLAPSE_RETRIES"), "COLLAPSE_RETRIES", 2)?,
            voice_cloning: flag(get("VOICE_CLONING"), "VOICE_CLONING", true)?,
            require_voice_consent: flag(
                get("REQUIRE_VOICE_CONSENT"),
                "REQUIRE_VOICE_CONSENT",
                true,
            )?,
            max_upload_bytes: number::<usize>(get("MAX_UPLOAD_MB"), "MAX_UPLOAD_MB", 10)?
                * 1024
                * 1024,
            seed: get("SEED")
                .map(|s| s.parse())
                .transpose()
                .context("SEED must be a number")?,
        })
    }

    pub fn auth_enabled(&self) -> bool {
        !self.api_keys.is_empty()
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split([',', ' ', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn number<T: std::str::FromStr>(value: Option<&str>, name: &str, default: T) -> Result<T> {
    match value {
        None => Ok(default),
        Some(v) => v
            .parse()
            .ok()
            .with_context(|| format!("{name} must be a number, got `{v}`")),
    }
}

fn flag(value: Option<&str>, name: &str, default: bool) -> Result<bool> {
    match value.map(str::to_ascii_lowercase).as_deref() {
        None => Ok(default),
        Some("1" | "true" | "yes" | "on") => Ok(true),
        Some("0" | "false" | "no" | "off") => Ok(false),
        Some(v) => bail!("{name} must be true or false, got `{v}`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(cpus: f64) -> Resources {
        Resources {
            cpus,
            cpu_quota: false,
            logical_cpus: cpus as usize,
            physical_cores: cpus as usize,
            memory_mb: 16000,
            simd: "avx2",
        }
    }

    fn parse(pairs: &[(&str, &str)]) -> Result<Settings> {
        parse_on(pairs, machine(8.0))
    }

    fn parse_on(pairs: &[(&str, &str)], resources: Resources) -> Result<Settings> {
        Settings::from_vars(
            pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())),
            resources,
        )
    }

    #[test]
    fn defaults_serve_the_seven_languages_openly() {
        let s = parse(&[]).unwrap();
        assert_eq!(s.port, 8000);
        assert_eq!(s.host.to_string(), "0.0.0.0");
        assert!(!s.auth_enabled());
        assert_eq!(s.models.len(), 7);
        assert_eq!(s.default_model, "english");
        assert_eq!(s.voices, None);
        assert_eq!(s.models_dir, PathBuf::from("data/models"));
        assert_eq!(s.voices_dir, PathBuf::from("data/voices"));
        assert_eq!(s.cors, Cors::Any);
        assert_eq!(s.max_input_chars, 4096);
        assert_eq!(
            (s.cpu_budget, s.threads, s.max_parallel, s.max_queue),
            (7, 4, 5, 40)
        );
        assert!(s.require_voice_consent);
        assert!(s.preload && s.web_ui && s.voice_cloning);
        assert!(!s.list_model_aliases);
        assert_eq!(s.quantize, FAST_INT8);
        assert_eq!(s.collapse_retries, 2);
        assert_eq!(s.collapse_check, CollapseCheck::Cloned);
    }

    #[test]
    fn every_setting_is_read() {
        let s = parse(&[
            ("HOST", "127.0.0.1"),
            ("PORT", "9000"),
            ("API_KEY", "a, b"),
            ("DATA_DIR", "/d"),
            ("VOICES_DIR", "/v"),
            ("MODELS", "french,africa"),
            ("VOICES", "alba,estelle"),
            ("DEFAULT_VOICE", "estelle"),
            ("VOICE_ALIASES", "Alloy=estelle, echo=jean"),
            ("HF_TOKEN", "hf_x"),
            ("THREADS_PER_REQUEST", "2"),
            ("MAX_PARALLEL", "8"),
            ("MAX_QUEUE", "3"),
            ("QUEUE_TIMEOUT_SECS", "9"),
            ("CPU_BUDGET", "6"),
            ("MEMORY_GUARD_MB", "100"),
            ("NICE", "0"),
            ("SELF_TUNE", "false"),
            ("MAX_INPUT_CHARS", "100"),
            ("LOG_LEVEL", "debug"),
            ("CORS_ORIGINS", "https://a.example,https://b.example"),
            ("QUANTIZE", "true"),
            ("PRELOAD", "no"),
            ("SEED", "7"),
            ("MAX_UPLOAD_MB", "5"),
            ("LIST_MODEL_ALIASES", "true"),
            ("COLLAPSE_RETRIES", "0"),
            ("COLLAPSE_CHECK", "All"),
        ])
        .unwrap();
        assert_eq!(s.port, 9000);
        assert_eq!(s.api_keys, ["a", "b"]);
        assert_eq!(s.models_dir, PathBuf::from("/d/models"));
        assert_eq!(s.voices_dir, PathBuf::from("/v"));
        assert_eq!(s.models, ["french", "africa"]);
        assert_eq!(s.default_model, "french");
        assert_eq!(
            s.voices.as_deref(),
            Some(&["alba".to_string(), "estelle".to_string()][..])
        );
        assert_eq!(
            s.voice_aliases[0],
            ("alloy".to_string(), "estelle".to_string())
        );
        assert_eq!(s.hf_token.as_deref(), Some("hf_x"));
        assert_eq!((s.threads, s.max_parallel, s.max_input_chars), (2, 8, 100));
        assert_eq!((s.max_queue, s.queue_timeout_secs, s.cpu_budget), (3, 9, 6));
        assert_eq!((s.memory_guard_mb, s.nice, s.self_tune), (100, 0, false));
        assert_eq!(s.log_level, log::LevelFilter::Debug);
        assert_eq!(
            s.cors,
            Cors::Origins(vec!["https://a.example".into(), "https://b.example".into()])
        );
        assert!(s.quantize && !s.preload);
        assert_eq!(s.seed, Some(7));
        assert_eq!(s.max_upload_bytes, 5 * 1024 * 1024);
        assert!(s.list_model_aliases);
        assert_eq!(s.collapse_retries, 0);
        assert_eq!(s.collapse_check, CollapseCheck::All);
    }

    #[test]
    fn empty_values_mean_unset() {
        let s = parse(&[("API_KEY", "  "), ("PORT", "")]).unwrap();
        assert!(!s.auth_enabled());
        assert_eq!(s.port, 8000);
    }

    #[test]
    fn bad_values_are_errors() {
        assert!(parse(&[("PORT", "eighty")]).is_err());
        assert!(parse(&[("QUANTIZE", "maybe")]).is_err());
        assert!(parse(&[("THREADS_PER_REQUEST", "0")]).is_err());
        assert!(parse(&[("MAX_PARALLEL", "0")]).is_err());
        assert!(parse(&[("HOST", "not-an-ip")]).is_err());
        assert!(parse(&[("VOICE_ALIASES", "alloy")]).is_err());
        assert!(parse(&[("LOG_LEVEL", "loud")]).is_err());
        assert!(parse(&[("COLLAPSE_RETRIES", "-1")]).is_err());
        assert!(parse(&[("COLLAPSE_CHECK", "some")]).is_err());
    }

    #[test]
    fn cpu_settings_follow_the_machine() {
        let one = parse_on(&[], machine(1.0)).unwrap();
        assert_eq!((one.cpu_budget, one.threads, one.max_parallel), (1, 1, 1));
        let four = parse_on(&[], machine(4.0)).unwrap();
        assert_eq!(
            (four.cpu_budget, four.threads, four.max_parallel),
            (3, 3, 2)
        );
        let sixteen = parse_on(&[], machine(16.0)).unwrap();
        assert_eq!(
            (sixteen.cpu_budget, sixteen.threads, sixteen.max_parallel),
            (15, 4, 9)
        );
        let tiny_memory = parse_on(
            &[],
            Resources {
                memory_mb: 100,
                ..machine(16.0)
            },
        )
        .unwrap();
        assert_eq!(tiny_memory.max_parallel, 1);
        assert!(sixteen.tuning.contains("15"));
    }

    #[test]
    fn old_names_still_work() {
        let s = parse(&[
            ("THREADS", "3"),
            ("MAX_CONCURRENCY", "5"),
            ("QUEUE_TIMEOUT", "7"),
        ])
        .unwrap();
        assert_eq!((s.threads, s.max_parallel, s.queue_timeout_secs), (3, 5, 7));
    }

    #[test]
    fn cors_can_be_turned_off() {
        assert_eq!(parse(&[("CORS_ORIGINS", "off")]).unwrap().cors, Cors::Off);
    }
}
