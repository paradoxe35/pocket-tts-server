//! `POST /v1/audio/speech`, streamed: the audio is sent as the model decodes it, as a chunked
//! audio file, or as OpenAI's server-sent events with `stream_format: "sse"`.

use super::{ApiError, ApiResult, SharedApp};
use crate::encode::{self, Format};
use crate::settings::CollapseCheck;
use crate::stretch::Stretcher;
use crate::tts::{VoiceSource, bad_request};
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::header;
use axum::response::IntoResponse;
use base64::Engine as _;
use serde::Deserialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum VoiceParam {
    Name(String),
    Object { id: String },
}

impl VoiceParam {
    pub fn id(&self) -> &str {
        match self {
            Self::Name(name) => name,
            Self::Object { id } => id,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpeechRequest {
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub input: Option<String>,
    #[serde(default)]
    pub voice: Option<VoiceParam>,
    #[serde(default)]
    pub response_format: Option<String>,
    #[serde(default)]
    pub speed: Option<f64>,
    #[serde(default)]
    #[allow(dead_code)]
    pub instructions: Option<String>,
    #[serde(default)]
    pub stream_format: Option<String>,
    #[serde(default)]
    pub seed: Option<u64>,
    /// An extension: `false` reads the text as written, `true` normalizes it even when the
    /// server's `TEXT_NORMALIZATION` is off.
    #[serde(default)]
    pub text_normalization: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamFormat {
    Audio,
    Sse,
}

#[derive(Debug)]
pub struct Validated {
    pub input: String,
    pub format: Format,
    pub speed: f64,
    pub stream: StreamFormat,
}

pub fn parse_request(body: &[u8]) -> Result<SpeechRequest, ApiError> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Err(ApiError::invalid(
            None,
            "We could not parse the JSON body of your request: it is empty.",
        ));
    }
    serde_json::from_slice(body).map_err(|e| {
        ApiError::invalid(
            None,
            format!("We could not parse the JSON body of your request. (HINT: This likely means you aren't using your HTTP library correctly. The OpenAI API expects a JSON payload.) {e}"),
        )
    })
}

pub fn validate(request: &SpeechRequest, max_chars: usize) -> Result<Validated, ApiError> {
    let input = request.input.as_deref().unwrap_or_default();
    if request.input.is_none() {
        return Err(
            ApiError::invalid(Some("input"), "Missing required parameter: 'input'.")
                .with_code("missing_required_parameter"),
        );
    }
    if input.trim().is_empty() {
        return Err(ApiError::invalid(
            Some("input"),
            "Invalid 'input': empty string. Expected a string with minimum length 1.",
        ));
    }
    let chars = input.chars().count();
    if chars > max_chars {
        return Err(ApiError::invalid(
            Some("input"),
            format!("Invalid 'input': string too long. Expected a string with maximum length {max_chars}, but got a string with length {chars} instead."),
        )
        .with_code("string_above_max_length"));
    }
    let format_name = request.response_format.as_deref().unwrap_or("mp3");
    let format = Format::parse(format_name).ok_or_else(|| {
        ApiError::invalid(
            Some("response_format"),
            format!("Invalid value: '{format_name}'. Supported values are: 'mp3', 'opus', 'aac', 'flac', 'wav', and 'pcm'."),
        )
        .with_code("invalid_value")
    })?;
    if !format.is_supported() {
        return Err(ApiError::invalid(
            Some("response_format"),
            "This server cannot encode 'aac'. Use 'mp3', 'opus', 'flac', 'wav' or 'pcm'.",
        )
        .with_code("unsupported_value"));
    }
    let speed = request.speed.unwrap_or(1.0);
    if !(0.25..=4.0).contains(&speed) || !speed.is_finite() {
        return Err(ApiError::invalid(
            Some("speed"),
            format!("Invalid 'speed': {speed}. Expected a value between 0.25 and 4.0."),
        ));
    }
    let stream = match request.stream_format.as_deref().unwrap_or("audio") {
        "audio" => StreamFormat::Audio,
        "sse" => StreamFormat::Sse,
        other => {
            return Err(ApiError::invalid(
                Some("stream_format"),
                format!("Invalid value: '{other}'. Supported values are: 'sse' and 'audio'."),
            )
            .with_code("invalid_value"));
        }
    };
    Ok(Validated {
        input: input.to_string(),
        format,
        speed,
        stream,
    })
}

pub async fn create(State(app): State<SharedApp>, body: Bytes) -> ApiResult {
    let received = Instant::now();
    let request = parse_request(&body)?;
    let valid = validate(&request, app.tts.settings.max_input_chars)?;
    let voice_name = request.voice.as_ref().map(VoiceParam::id);
    let spec = app
        .tts
        .resolve_speech_model(request.model.as_deref(), voice_name)?
        .clone();
    let voice = app.tts.resolve_voice(&spec, voice_name)?;
    let normalize = request
        .text_normalization
        .unwrap_or(app.tts.settings.text_normalization);
    let guarded = collapse_check_applies(&app.tts.settings, &voice.source);

    let content_type = match valid.stream {
        StreamFormat::Audio => valid.format.content_type(),
        StreamFormat::Sse => "text/event-stream",
    };
    let cache_key = crate::cache::key(&[
        &spec.id,
        &voice.id,
        &valid.input,
        &valid.format,
        &valid.speed.to_bits(),
        &valid.stream,
        &request.seed,
        &normalize,
    ]);
    if let Some(chunks) = app.tts.audio_cache.get(cache_key) {
        app.tts.metrics.cache_hits.fetch_add(1, Ordering::Relaxed);
        let chunks: Vec<Result<Bytes, std::convert::Infallible>> =
            chunks.iter().cloned().map(Ok).collect();
        return Ok(audio_response(
            content_type,
            Body::from_stream(futures_util::stream::iter(chunks)),
        ));
    }

    let timeout = Duration::from_secs(app.tts.settings.queue_timeout_secs);
    let permit = match app.tts.admission.acquire(timeout).await {
        Ok(permit) => permit,
        Err(rejected) => {
            app.tts.metrics.rejected.fetch_add(1, Ordering::Relaxed);
            let retry = app.tts.admission.retry_after();
            let snapshot = app.tts.admission.snapshot();
            log::warn!(
                "rejected a speech request ({rejected:?}): {} running, {} queued",
                snapshot.active,
                snapshot.queued
            );
            let mut response = ApiError::busy().into_response();
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, header::HeaderValue::from(retry));
            return Ok(response);
        }
    };
    app.tts.metrics.requests.fetch_add(1, Ordering::Relaxed);

    let prepared = {
        let app = app.clone();
        let spec = spec.clone();
        let input = valid.input.clone();
        tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
            let (network, state) = app.tts.voice(&spec, &voice)?;
            let text = app.tts.front_end(&spec, &input, normalize)?;
            if text.trim().is_empty() {
                return Err(bad_request(
                    "input",
                    "Invalid 'input': nothing to say once the text is normalized.",
                ));
            }
            Ok((network, state, text, voice.id))
        })
        .await
        .map_err(|e| ApiError::internal(&anyhow::anyhow!("{e}")))?
    };
    let (network, state, text, voice_id) = prepared.map_err(|e| {
        app.tts.metrics.failures.fetch_add(1, Ordering::Relaxed);
        ApiError::from(e)
    })?;

    let sample_rate = network.sample_rate() as u32;
    let mut encoder =
        encode::encoder(valid.format, sample_rate).map_err(|e| ApiError::internal(&e))?;
    let mut stretcher = Stretcher::new(valid.speed, sample_rate as usize);
    let (tx, rx) = tokio::sync::mpsc::channel::<Bytes>(64);
    let seed = request.seed.unwrap_or_else(|| app.tts.seed());
    let stream = valid.stream;
    let chars = valid.input.chars().count();
    let model_id = spec.id.clone();
    let app_for_job = app.clone();
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let app = app_for_job;
        let stop = AtomicBool::new(false);
        let started = Instant::now();
        let mut first_audio: Option<Duration> = None;
        let mut samples = 0usize;
        let mut out = Output {
            tx,
            kept: app.tts.audio_cache.enabled().then(Vec::new),
        };
        let wrap = |bytes: Vec<u8>| -> Option<Bytes> {
            if bytes.is_empty() {
                return None;
            }
            Some(match stream {
                StreamFormat::Audio => Bytes::from(bytes),
                StreamFormat::Sse => sse_event(&serde_json::json!({
                    "type": "speech.audio.delta",
                    "audio": base64::engine::general_purpose::STANDARD.encode(bytes),
                })),
            })
        };
        let result = {
            let mut on_chunk = |pcm: &[f32]| -> anyhow::Result<()> {
                if first_audio.is_none() {
                    first_audio = Some(received.elapsed());
                }
                samples += pcm.len();
                let stretched = stretcher.push(pcm);
                if let Some(bytes) = wrap(encoder.push(&stretched)?)
                    && !out.send(bytes)
                {
                    stop.store(true, Ordering::Relaxed);
                    anyhow::bail!("the client went away");
                }
                Ok(())
            };
            let guard = guarded.then(|| crate::collapse::Guard {
                retries: app.tts.settings.collapse_retries,
                limits: crate::collapse::LIMITS,
                stats: &app.tts.metrics.collapse,
            });
            network.generate(&state, &text, seed, guard.as_ref(), &stop, &mut on_chunk)
        };
        let tail = stretcher.finish();
        let mut end = encoder.push(&tail).unwrap_or_default();
        end.extend(encoder.finish().unwrap_or_default());
        if let Some(bytes) = wrap(end) {
            out.send(bytes);
        }
        let generation = started.elapsed();
        let audio_ms = (samples as u64 * 1000) / sample_rate as u64;
        let metrics = &app.tts.metrics;
        metrics.audio_ms.fetch_add(audio_ms, Ordering::Relaxed);
        if result.is_ok() {
            app.tts.admission.observe(
                audio_ms as f64 / 1000.0 / generation.as_secs_f64().max(1e-3),
                generation.as_secs_f64(),
            );
        }
        metrics
            .generation_ms
            .fetch_add(generation.as_millis() as u64, Ordering::Relaxed);
        metrics.first_audio_ms_total.fetch_add(
            first_audio.unwrap_or_default().as_millis() as u64,
            Ordering::Relaxed,
        );
        match &result {
            Ok(()) => {
                if stream == StreamFormat::Sse {
                    let frames = (samples as f64 / sample_rate as f64 * 12.5).round() as u64;
                    let input_tokens = chars.div_ceil(4) as u64;
                    out.send(sse_event(&serde_json::json!({
                        "type": "speech.audio.done",
                        "usage": {
                            "input_tokens": input_tokens,
                            "output_tokens": frames,
                            "total_tokens": input_tokens + frames,
                        },
                    })));
                }
                if let Some(kept) = out.kept.take() {
                    app.tts.audio_cache.put(cache_key, kept);
                }
                log::info!(
                    "speech model={model_id} voice={voice_id} chars={chars} first_audio={}ms audio={:.2}s took={:.2}s rtf={:.2}x",
                    first_audio.unwrap_or_default().as_millis(),
                    audio_ms as f64 / 1000.0,
                    generation.as_secs_f64(),
                    audio_ms as f64 / 1000.0 / generation.as_secs_f64().max(1e-3),
                );
            }
            Err(e) if stop.load(Ordering::Relaxed) => {
                log::info!("speech model={model_id} stopped: {e}");
            }
            Err(e) => {
                metrics.failures.fetch_add(1, Ordering::Relaxed);
                log::error!("speech model={model_id} failed: {e:#}");
                if stream == StreamFormat::Sse {
                    out.send(sse_event(&serde_json::json!({
                        "type": "error",
                        "error": { "message": format!("{e:#}"), "type": "server_error" },
                    })));
                }
            }
        }
    });

    let body = Body::from_stream(futures_util::StreamExt::map(
        tokio_stream::wrappers::ReceiverStream::new(rx),
        Ok::<Bytes, std::convert::Infallible>,
    ));
    Ok(audio_response(content_type, body))
}

/// Whether the chunks of a generation are checked for collapse, and generated again if needed.
fn collapse_check_applies(settings: &crate::settings::Settings, voice: &VoiceSource) -> bool {
    settings.collapse_retries > 0
        && match settings.collapse_check {
            CollapseCheck::All => true,
            CollapseCheck::Cloned => matches!(voice, VoiceSource::Custom(_)),
        }
}

fn audio_response(content_type: &'static str, body: Body) -> axum::response::Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
            (header::HeaderName::from_static("x-accel-buffering"), "no"),
        ],
        body,
    )
        .into_response()
}

/// The response's chunks on their way to the client, and a copy for the audio cache.
struct Output {
    tx: tokio::sync::mpsc::Sender<Bytes>,
    kept: Option<Vec<Bytes>>,
}

impl Output {
    /// `false` once the client is gone.
    fn send(&mut self, bytes: Bytes) -> bool {
        if let Some(kept) = &mut self.kept {
            kept.push(bytes.clone());
        }
        self.tx.blocking_send(bytes).is_ok()
    }
}

fn sse_event(value: &serde_json::Value) -> Bytes {
    Bytes::from(format!("data: {value}\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(json: &str) -> SpeechRequest {
        parse_request(json.as_bytes()).unwrap()
    }

    #[test]
    fn voices_come_as_strings_or_objects() {
        assert_eq!(
            request(r#"{"input":"a","voice":"alloy"}"#)
                .voice
                .unwrap()
                .id(),
            "alloy"
        );
        assert_eq!(
            request(r#"{"input":"a","voice":{"id":"voice_1"}}"#)
                .voice
                .unwrap()
                .id(),
            "voice_1"
        );
    }

    #[test]
    fn text_normalization_is_an_optional_extension() {
        assert_eq!(request(r#"{"input":"a"}"#).text_normalization, None);
        assert_eq!(
            request(r#"{"input":"a","text_normalization":false}"#).text_normalization,
            Some(false)
        );
    }

    #[test]
    fn defaults_are_openais() {
        let v = validate(
            &request(r#"{"model":"tts-1","input":"Hello","voice":"alloy"}"#),
            4096,
        )
        .unwrap();
        assert_eq!(v.format, Format::Mp3);
        assert_eq!(v.speed, 1.0);
        assert_eq!(v.stream, StreamFormat::Audio);
    }

    #[test]
    fn bad_requests_name_the_parameter() {
        let cases = [
            (r#"{"voice":"alloy"}"#, "input"),
            (r#"{"input":"   "}"#, "input"),
            (
                r#"{"input":"hi","response_format":"ogg"}"#,
                "response_format",
            ),
            (
                r#"{"input":"hi","response_format":"aac"}"#,
                "response_format",
            ),
            (r#"{"input":"hi","speed":5}"#, "speed"),
            (r#"{"input":"hi","speed":0.1}"#, "speed"),
            (r#"{"input":"hi","stream_format":"ws"}"#, "stream_format"),
        ];
        for (json, param) in cases {
            let error = validate(&request(json), 4096).unwrap_err();
            assert_eq!(error.param, Some(param), "{json}");
            assert_eq!(error.status, 400);
        }
        let long = format!(r#"{{"input":"{}"}}"#, "a".repeat(11));
        assert_eq!(
            validate(&request(&long), 10).unwrap_err().code,
            Some("string_above_max_length")
        );
    }

    #[test]
    fn broken_json_is_a_400() {
        assert!(parse_request(b"{").is_err());
        assert!(parse_request(b"").is_err());
        assert!(parse_request(br#"{"input": 5}"#).is_err());
    }

    #[test]
    fn the_collapse_check_guards_cloned_voices_by_default() {
        let settings = |vars: &[(&str, &str)]| {
            crate::settings::Settings::from_vars(
                vars.iter().map(|(k, v)| (k.to_string(), v.to_string())),
                crate::resources::Resources {
                    cpus: 4.0,
                    cpu_quota: false,
                    logical_cpus: 4,
                    physical_cores: 4,
                    memory_mb: 8000,
                    simd: "avx2",
                },
            )
            .unwrap()
        };
        let cloned = VoiceSource::Custom("voice_1".into());
        let builtin = VoiceSource::Builtin("alba".into());
        let default = settings(&[]);
        assert!(collapse_check_applies(&default, &cloned));
        assert!(!collapse_check_applies(&default, &builtin));
        let all = settings(&[("COLLAPSE_CHECK", "all")]);
        assert!(collapse_check_applies(&all, &cloned) && collapse_check_applies(&all, &builtin));
        let off = settings(&[("COLLAPSE_CHECK", "all"), ("COLLAPSE_RETRIES", "0")]);
        assert!(!collapse_check_applies(&off, &cloned) && !collapse_check_applies(&off, &builtin));
    }

    #[test]
    fn sse_events_are_data_lines() {
        let event = sse_event(&serde_json::json!({"type": "x"}));
        assert_eq!(&event[..], b"data: {\"type\":\"x\"}\n\n");
    }
}
