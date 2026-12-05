//! Voices and consents, in the shapes of OpenAI's `/v1/audio/voices` and
//! `/v1/audio/voice_consents`. Listing and retrieving voices are extensions: OpenAI has no such
//! endpoints, so they return the same `audio.voice` objects, built-in voices included.

use super::{ApiError, ApiResult, SharedApp};
use crate::catalog;
use crate::voices::{
    Consent, CustomVoice, MAX_SAMPLE_SECONDS, MIN_SAMPLE_SECONDS, SAMPLE_RATE, decode_upload,
};
use axum::extract::{FromRequest, Multipart, Path, Query, Request, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn custom_voice_object(app: &SharedApp, voice: &CustomVoice) -> Value {
    let tts = &app.tts;
    let models: Vec<&str> = tts
        .models
        .iter()
        .filter(|m| tts.custom_voice_works_with(voice, &m.network))
        .map(|m| m.id.as_str())
        .collect();
    json!({
        "id": voice.id,
        "object": "audio.voice",
        "name": voice.name,
        "created_at": voice.created_at,
        "type": "audio_sample",
        "language": voice.language.clone().unwrap_or_else(|| tts.default_model().language.clone()),
        "sample_duration": voice.sample_duration,
        "consent": voice.consent,
        "models": models,
    })
}

fn builtin_objects(app: &SharedApp, model: Option<&catalog::ModelSpec>) -> Vec<Value> {
    let tts = &app.tts;
    let mut out = Vec::new();
    let kyutai: Vec<&str> = tts
        .models
        .iter()
        .filter(|m| !m.is_africa())
        .map(|m| m.id.as_str())
        .collect();
    let include_kyutai = model.is_none_or(|m| !m.is_africa());
    if include_kyutai && !kyutai.is_empty() {
        let models: Vec<&str> = match model {
            Some(m) => vec![m.id.as_str()],
            None => kyutai.clone(),
        };
        for voice in catalog::BUILTIN_VOICES {
            out.push(json!({
                "id": voice.id,
                "object": "audio.voice",
                "name": voice.name,
                "created_at": 0,
                "type": "builtin",
                "language": voice.language,
                "gender": voice.gender,
                "license": voice.license,
                "models": models,
            }));
        }
    }
    for spec in tts.models.iter().filter(|m| m.is_africa()) {
        if model.is_some_and(|m| m.id != spec.id) {
            continue;
        }
        let code = spec.g2p.as_deref().unwrap_or_default();
        for voice in catalog::africa_voices(code) {
            out.push(json!({
                "id": voice.id,
                "object": "audio.voice",
                "name": voice.name,
                "created_at": 0,
                "type": "builtin",
                "language": spec.language,
                "gender": voice.gender,
                "license": "CC-BY-NC-4.0",
                "models": [spec.id],
            }));
        }
    }
    out
}

#[derive(Deserialize)]
pub struct ListQuery {
    model: Option<String>,
}

pub async fn list(State(app): State<SharedApp>, Query(query): Query<ListQuery>) -> ApiResult {
    let model = match query.model.as_deref() {
        Some(name) => Some(app.tts.resolve_model(Some(name))?),
        None => None,
    };
    app.tts.store.refresh();
    let mut data = builtin_objects(&app, model);
    for voice in app.tts.store.list() {
        if model.is_none_or(|m| app.tts.custom_voice_works_with(&voice, &m.network)) {
            data.push(custom_voice_object(&app, &voice));
        }
    }
    let default_voice = model
        .or(Some(app.tts.default_model()))
        .and_then(|m| app.tts.resolve_voice(m, None).ok())
        .map(|v| v.id);
    Ok(axum::Json(json!({
        "object": "list",
        "data": data,
        "default_voice": default_voice,
        "openai_aliases": catalog::OPENAI_VOICES.iter().map(|(a, v)| (a.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
    }))
    .into_response())
}

pub async fn retrieve(State(app): State<SharedApp>, Path(id): Path<String>) -> ApiResult {
    if let Some(voice) = app.tts.store.get(&id) {
        return Ok(axum::Json(custom_voice_object(&app, &voice)).into_response());
    }
    builtin_objects(&app, None)
        .into_iter()
        .find(|v| v["id"] == id.to_lowercase())
        .map(|v| axum::Json(v).into_response())
        .ok_or_else(|| ApiError::not_found(format!("No voice found with id '{id}'.")))
}

pub async fn delete(State(app): State<SharedApp>, Path(id): Path<String>) -> ApiResult {
    if app.tts.store.get(&id).is_none() {
        if builtin_objects(&app, None)
            .iter()
            .any(|v| v["id"] == id.to_lowercase())
        {
            return Err(ApiError::invalid(
                Some("voice_id"),
                format!("'{id}' is a built-in voice and cannot be deleted."),
            ));
        }
        return Err(ApiError::not_found(format!(
            "No voice found with id '{id}'."
        )));
    }
    app.tts
        .store
        .delete(&id)
        .map_err(|e| ApiError::internal(&e))?;
    app.tts.forget_voice(&id);
    Ok(
        axum::Json(json!({ "id": id, "object": "audio.voice.deleted", "deleted": true }))
            .into_response(),
    )
}

struct Upload {
    bytes: Vec<u8>,
    filename: Option<String>,
    content_type: Option<String>,
}

#[derive(Default)]
struct Form {
    fields: std::collections::HashMap<String, String>,
    files: std::collections::HashMap<String, Upload>,
}

impl Form {
    fn text(&self, name: &str) -> Option<&str> {
        self.fields
            .get(name)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
    }
}

async fn read_form(request: Request, state: &SharedApp) -> Result<Form, ApiError> {
    let is_json = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    if is_json {
        let bytes = axum::body::to_bytes(request.into_body(), 1 << 20)
            .await
            .map_err(|e| ApiError::invalid(None, format!("Cannot read the body: {e}")))?;
        let value: serde_json::Map<String, Value> =
            serde_json::from_slice(&bytes).map_err(|e| {
                ApiError::invalid(
                    None,
                    format!("We could not parse the JSON body of your request. {e}"),
                )
            })?;
        let fields = value
            .into_iter()
            .map(|(k, v)| {
                (
                    k,
                    v.as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| v.to_string()),
                )
            })
            .collect();
        return Ok(Form {
            fields,
            files: Default::default(),
        });
    }
    let mut multipart = Multipart::from_request(request, state)
        .await
        .map_err(|e| ApiError::invalid(None, format!("Expected multipart/form-data: {e}")))?;
    let mut form = Form::default();
    loop {
        let field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(e) => {
                let too_big = e.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE;
                let mut error = ApiError::invalid(None, format!("Cannot read the upload: {e}"));
                if too_big {
                    error.status = axum::http::StatusCode::PAYLOAD_TOO_LARGE;
                }
                return Err(error);
            }
        };
        let name = field.name().unwrap_or_default().to_string();
        let filename = field.file_name().map(str::to_string);
        let content_type = field.content_type().map(str::to_string);
        let bytes = field.bytes().await.map_err(|e| {
            ApiError::invalid(Some("audio_sample"), format!("Cannot read the upload: {e}"))
        })?;
        if filename.is_some() {
            form.files.insert(
                name,
                Upload {
                    bytes: bytes.to_vec(),
                    filename,
                    content_type,
                },
            );
        } else {
            form.fields
                .insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    Ok(form)
}

async fn decode_recording(
    app: &SharedApp,
    upload: Upload,
    param: &'static str,
) -> Result<Vec<f32>, ApiError> {
    if upload.bytes.len() > app.tts.settings.max_upload_bytes {
        return Err(ApiError::invalid(
            Some(param),
            format!(
                "The file is larger than {} MiB.",
                app.tts.settings.max_upload_bytes / 1024 / 1024
            ),
        ));
    }
    tokio::task::spawn_blocking(move || {
        decode_upload(&upload.bytes, upload.filename.as_deref(), upload.content_type.as_deref())
    })
    .await
    .map_err(|e| ApiError::internal(&anyhow::anyhow!("{e}")))?
    .map_err(|e| {
        ApiError::invalid(
            Some(param),
            format!("Cannot decode the audio ({e:#}). Supported: wav, mp3, flac, ogg (vorbis or opus), webm (opus), aac, mp4."),
        )
    })
}

pub async fn create(State(app): State<SharedApp>, request: Request) -> ApiResult {
    let settings = &app.tts.settings;
    if !settings.voice_cloning {
        return Err(ApiError::invalid(
            None,
            "Voice cloning is disabled on this server (VOICE_CLONING=false).",
        ));
    }
    let mut form = read_form(request, &app).await?;
    match form.text("type").unwrap_or("audio_sample") {
        "audio_sample" => {}
        "prompt" => {
            return Err(ApiError::invalid(
                Some("type"),
                "Voices from text prompts are not supported: send an audio_sample.",
            )
            .with_code("unsupported_value"));
        }
        other => {
            return Err(ApiError::invalid(
                Some("type"),
                format!(
                    "Invalid value: '{other}'. Supported values are: 'audio_sample' and 'prompt'."
                ),
            ));
        }
    }
    let name = form
        .text("name")
        .ok_or_else(|| {
            ApiError::invalid(Some("name"), "Missing required parameter: 'name'.")
                .with_code("missing_required_parameter")
        })?
        .to_string();
    if name.chars().count() > 256 {
        return Err(ApiError::invalid(
            Some("name"),
            "Invalid 'name': string too long. Expected a string with maximum length 256.",
        ));
    }
    let consent = form.text("consent").map(str::to_string);
    match &consent {
        Some(id) if app.tts.store.consent(id).is_none() => {
            return Err(ApiError::invalid(
                Some("consent"),
                format!("No voice consent found with id '{id}'."),
            ));
        }
        None if settings.require_voice_consent => {
            return Err(ApiError::invalid(
                Some("consent"),
                "Missing required parameter: 'consent'. Upload a consent recording to /v1/audio/voice_consents first.",
            )
            .with_code("missing_required_parameter"));
        }
        _ => {}
    }
    let spec = match form.text("model") {
        Some(model) => Some(app.tts.resolve_model(Some(model))?.clone()),
        None => None,
    };
    let cloning = app.tts.cloning_models();
    let network = match &spec {
        Some(spec) => spec.network.clone(),
        None => cloning
            .first()
            .unwrap_or(&app.tts.default_model())
            .network
            .clone(),
    };
    if !app.tts.can_clone(&network) {
        let message = if !app.tts.network_is_loaded(&network) {
            format!("The model behind `{network}` is not loaded yet, retry shortly.")
        } else if cloning.is_empty() {
            format!(
                "None of the models of this server can speak with cloned voices, so the voice was not created. {}",
                crate::tts::clone_unavailable(&network)
            )
        } else {
            format!(
                "The model `{}` cannot speak with cloned voices; these models can: {}. {}",
                spec.as_ref().map_or(network.as_str(), |s| s.id.as_str()),
                cloning
                    .iter()
                    .map(|m| m.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                crate::tts::clone_unavailable(&network)
            )
        };
        return Err(
            ApiError::invalid(Some("audio_sample"), message).with_code("voice_cloning_unavailable")
        );
    }
    let language = form.text("language").map(str::to_string);
    let upload = form.files.remove("audio_sample").ok_or_else(|| {
        ApiError::invalid(
            Some("audio_sample"),
            "Missing required parameter: 'audio_sample' (a file).",
        )
        .with_code("missing_required_parameter")
    })?;
    let samples = decode_recording(&app, upload, "audio_sample").await?;
    let seconds = samples.len() as f64 / SAMPLE_RATE as f64;
    if seconds < MIN_SAMPLE_SECONDS {
        return Err(ApiError::invalid(
            Some("audio_sample"),
            format!(
                "The audio sample is {seconds:.1} s long; it must be at least {MIN_SAMPLE_SECONDS} s (10–20 s of clear speech works best)."
            ),
        ));
    }
    if seconds > MAX_SAMPLE_SECONDS + 0.5 {
        return Err(ApiError::invalid(
            Some("audio_sample"),
            format!(
                "The audio sample is {seconds:.1} s long; it must be {MAX_SAMPLE_SECONDS} s or less."
            ),
        ));
    }
    let voice = app
        .tts
        .store
        .create(&name, language, consent, &samples)
        .map_err(|e| ApiError::internal(&e))?;
    let job = {
        let app = app.clone();
        let voice = voice.clone();
        let network = network.clone();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let spec = app
                .tts
                .models
                .iter()
                .find(|m| m.network == network)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("no model for {network}"))?;
            let resolved = crate::tts::ResolvedVoice {
                id: voice.id.clone(),
                source: crate::tts::VoiceSource::Custom(voice.id.clone()),
            };
            app.tts.voice(&spec, &resolved).map(|_| ())
        })
    };
    if let Err(e) = job
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
        .and_then(|r| r)
    {
        let _ = app.tts.store.delete(&voice.id);
        return Err(ApiError::from(e));
    }
    log::info!(
        "created the voice {} ({}, {:.1} s) for {network}",
        voice.id,
        voice.name,
        voice.sample_duration
    );
    let mut object = custom_voice_object(&app, &voice);
    if let Some(warning) = limited_voice_warning(&app, &object["models"]) {
        object["warning"] = json!(warning);
    }
    Ok(axum::Json(object).into_response())
}

/// What a new voice cannot do: the enabled models it cannot speak with, and why.
fn limited_voice_warning(app: &SharedApp, models: &Value) -> Option<String> {
    let usable: Vec<&str> = models
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let others: Vec<&catalog::ModelSpec> = app
        .tts
        .models
        .iter()
        .filter(|m| !usable.contains(&m.id.as_str()))
        .collect();
    let first = others.first()?;
    Some(format!(
        "This voice works only with {}. {} cannot speak with cloned voices: {}",
        usable.join(", "),
        others
            .iter()
            .map(|m| m.id.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        crate::tts::clone_unavailable(&first.network)
    ))
}

fn consent_object(consent: &Consent) -> Value {
    json!({
        "id": consent.id,
        "object": "audio.voice_consent",
        "created_at": consent.created_at,
        "language": consent.language,
        "name": consent.name,
    })
}

pub async fn create_consent(State(app): State<SharedApp>, request: Request) -> ApiResult {
    if !app.tts.settings.voice_cloning {
        return Err(ApiError::invalid(
            None,
            "Voice cloning is disabled on this server (VOICE_CLONING=false).",
        ));
    }
    let mut form = read_form(request, &app).await?;
    let missing = |p: &'static str| {
        ApiError::invalid(Some(p), format!("Missing required parameter: '{p}'."))
            .with_code("missing_required_parameter")
    };
    let name = form
        .text("name")
        .ok_or_else(|| missing("name"))?
        .to_string();
    let language = form
        .text("language")
        .ok_or_else(|| missing("language"))?
        .to_string();
    let upload = form
        .files
        .remove("recording")
        .ok_or_else(|| missing("recording"))?;
    let samples = decode_recording(&app, upload, "recording").await?;
    if samples.len() < SAMPLE_RATE as usize {
        return Err(ApiError::invalid(
            Some("recording"),
            "The consent recording is shorter than a second.",
        ));
    }
    let consent = app
        .tts
        .store
        .create_consent(&name, &language, &samples)
        .map_err(|e| ApiError::internal(&e))?;
    Ok(axum::Json(consent_object(&consent)).into_response())
}

#[derive(Deserialize)]
pub struct Page {
    after: Option<String>,
    limit: Option<usize>,
}

pub async fn list_consents(State(app): State<SharedApp>, Query(page): Query<Page>) -> ApiResult {
    let limit = page.limit.unwrap_or(20);
    if !(1..=100).contains(&limit) {
        return Err(ApiError::invalid(
            Some("limit"),
            "Invalid 'limit': expected a value between 1 and 100.",
        ));
    }
    let all = app.tts.store.consents();
    let start = match &page.after {
        Some(after) => all
            .iter()
            .position(|c| &c.id == after)
            .map_or(all.len(), |i| i + 1),
        None => 0,
    };
    let items: Vec<&Consent> = all.iter().skip(start).take(limit).collect();
    Ok(axum::Json(json!({
        "object": "list",
        "data": items.iter().map(|c| consent_object(c)).collect::<Vec<_>>(),
        "first_id": items.first().map(|c| c.id.clone()),
        "last_id": items.last().map(|c| c.id.clone()),
        "has_more": start + items.len() < all.len(),
    }))
    .into_response())
}

pub async fn retrieve_consent(State(app): State<SharedApp>, Path(id): Path<String>) -> ApiResult {
    app.tts
        .store
        .consent(&id)
        .map(|c| axum::Json(consent_object(&c)).into_response())
        .ok_or_else(|| ApiError::not_found(format!("No voice consent found with id '{id}'.")))
}

#[derive(Deserialize)]
pub struct Rename {
    name: Option<String>,
}

pub async fn update_consent(
    State(app): State<SharedApp>,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> ApiResult {
    let rename: Rename = serde_json::from_slice(&body).map_err(|e| {
        ApiError::invalid(
            None,
            format!("We could not parse the JSON body of your request. {e}"),
        )
    })?;
    let name = rename
        .name
        .filter(|n| !n.trim().is_empty())
        .ok_or_else(|| {
            ApiError::invalid(Some("name"), "Missing required parameter: 'name'.")
                .with_code("missing_required_parameter")
        })?;
    app.tts
        .store
        .rename_consent(&id, name.trim())
        .map_err(|e| ApiError::internal(&e))?
        .map(|c| axum::Json(consent_object(&c)).into_response())
        .ok_or_else(|| ApiError::not_found(format!("No voice consent found with id '{id}'.")))
}

pub async fn delete_consent(State(app): State<SharedApp>, Path(id): Path<String>) -> ApiResult {
    if !app
        .tts
        .store
        .delete_consent(&id)
        .map_err(|e| ApiError::internal(&e))?
    {
        return Err(ApiError::not_found(format!(
            "No voice consent found with id '{id}'."
        )));
    }
    Ok(
        axum::Json(json!({ "id": id, "deleted": true, "object": "audio.voice_consent" }))
            .into_response(),
    )
}

/// What the speaker reads in a consent recording, by language.
pub const CONSENT_PHRASES: &[(&str, &str)] = &[
    (
        "en",
        "I am the owner of this voice and I consent to the use of this voice to create a synthetic voice model.",
    ),
    (
        "fr",
        "Je suis le propriétaire de cette voix et j'autorise l'utilisation de cette voix pour créer un modèle de voix synthétique.",
    ),
    (
        "de",
        "Ich bin der Eigentümer dieser Stimme und bin damit einverstanden, dass diese Stimme zur Erstellung eines synthetischen Stimmmodells verwendet wird.",
    ),
    (
        "es",
        "Soy el propietario de esta voz y doy mi consentimiento para que se utilice para crear un modelo de voz sintética.",
    ),
    (
        "it",
        "Sono il proprietario di questa voce e acconsento che venga utilizzata per creare un modello di voce sintetica.",
    ),
    (
        "pt",
        "Eu sou o proprietário desta voz e autorizo o seu uso para criar um modelo de voz sintética.",
    ),
    (
        "nl",
        "Ik ben de eigenaar van deze stem en ik geef toestemming om deze stem te gebruiken om een synthetisch stemmodel te maken.",
    ),
];

pub async fn consent_phrases(State(app): State<SharedApp>) -> Response {
    let data: Vec<Value> = CONSENT_PHRASES
        .iter()
        .map(|(language, text)| json!({ "object": "audio.consent_phrase", "language": language, "text": text }))
        .collect();
    axum::Json(json!({
        "object": "list",
        "data": data,
        "consent_required": app.tts.settings.require_voice_consent,
    }))
    .into_response()
}
