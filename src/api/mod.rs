//! The HTTP API: OpenAI's speech, voice and consent endpoints, the model list, health, and the
//! demo page. Errors have OpenAI's shape, `{"error": {"message", "type", "param", "code"}}`.

mod speech;
mod voices;

use crate::settings::Cors;
use crate::tts::{BadRequest, Tts};
use axum::Router;
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct App {
    pub tts: Tts,
    pub ready: AtomicBool,
    pub startup_error: std::sync::Mutex<Option<String>>,
}

pub type SharedApp = Arc<App>;

pub fn router(app: SharedApp) -> Router {
    let settings = &app.tts.settings;
    let upload_limit = settings.max_upload_bytes + 1024 * 1024;
    let mut v1 = Router::new()
        .route("/audio/speech", post(speech::create))
        .route("/models", get(models))
        .route("/models/{id}", get(model))
        .route("/audio/voices", get(voices::list).post(voices::create))
        .route(
            "/audio/voices/{id}",
            get(voices::retrieve).delete(voices::delete),
        )
        .route(
            "/audio/voice_consents",
            get(voices::list_consents).post(voices::create_consent),
        )
        .route(
            "/audio/voice_consents/{id}",
            get(voices::retrieve_consent)
                .post(voices::update_consent)
                .delete(voices::delete_consent),
        )
        .route("/audio/consent_phrases", get(voices::consent_phrases))
        .layer(DefaultBodyLimit::max(upload_limit));
    if settings.auth_enabled() {
        v1 = v1.layer(axum::middleware::from_fn_with_state(
            app.clone(),
            authenticate,
        ));
    }
    let mut router = Router::new()
        .nest("/v1", v1)
        .route("/health", get(health))
        .fallback(not_found_route);
    if settings.web_ui {
        router = router.route("/", get(index));
    }
    let router = router.layer(axum::middleware::from_fn(log_requests));
    let router = match &settings.cors {
        Cors::Off => router,
        cors => router.layer(cors_layer(cors)),
    };
    router.with_state(app)
}

fn cors_layer(cors: &Cors) -> tower_http::cors::CorsLayer {
    use tower_http::cors::{AllowOrigin, Any, CorsLayer};
    let layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any)
        .expose_headers(Any);
    match cors {
        Cors::Origins(origins) => layer.allow_origin(AllowOrigin::list(
            origins.iter().filter_map(|o| HeaderValue::from_str(o).ok()),
        )),
        _ => layer.allow_origin(Any),
    }
}

/// An error as OpenAI's API returns it.
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
    pub kind: &'static str,
    pub param: Option<&'static str>,
    pub code: Option<&'static str>,
}

impl ApiError {
    pub fn invalid(param: Option<&'static str>, message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
            kind: "invalid_request_error",
            param,
            code: None,
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
            kind: "invalid_request_error",
            param: None,
            code: None,
        }
    }

    pub fn with_code(mut self, code: &'static str) -> Self {
        self.code = Some(code);
        self
    }

    pub fn busy() -> Self {
        Self {
            status: StatusCode::TOO_MANY_REQUESTS,
            message: "The server is busy with other speech requests. Please retry shortly.".into(),
            kind: "requests",
            param: None,
            code: Some("rate_limit_exceeded"),
        }
    }

    pub fn internal(error: &anyhow::Error) -> Self {
        log::error!("{error:#}");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: format!("The server had an error while processing your request: {error:#}"),
            kind: "server_error",
            param: None,
            code: None,
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        match error.downcast_ref::<BadRequest>() {
            Some(bad) if bad.not_found => Self::not_found(bad.message.clone()),
            Some(bad) => Self::invalid(bad.param, bad.message.clone()),
            None => Self::internal(&error),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": {
            "message": self.message,
            "type": self.kind,
            "param": self.param,
            "code": self.code,
        }});
        (self.status, axum::Json(body)).into_response()
    }
}

pub type ApiResult<T = Response> = Result<T, ApiError>;

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, token) = value.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn key_is_valid(keys: &[String], given: &str) -> bool {
    keys.iter().fold(false, |ok, key| {
        ok | constant_time_eq(key.as_bytes(), given.as_bytes())
    })
}

async fn authenticate(State(app): State<SharedApp>, request: Request, next: Next) -> Response {
    if request.method() == Method::OPTIONS {
        return next.run(request).await;
    }
    match bearer(request.headers()) {
        None => ApiError {
            status: StatusCode::UNAUTHORIZED,
            message: "You didn't provide an API key. You need to provide your API key in an Authorization header using Bearer auth (i.e. Authorization: Bearer YOUR_KEY).".into(),
            kind: "invalid_request_error",
            param: None,
            code: None,
        }
        .into_response(),
        Some(key) if !key_is_valid(&app.tts.settings.api_keys, key) => ApiError {
            status: StatusCode::UNAUTHORIZED,
            message: "Incorrect API key provided.".into(),
            kind: "invalid_request_error",
            param: None,
            code: Some("invalid_api_key"),
        }
        .into_response(),
        Some(_) => next.run(request).await,
    }
}

async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let start = std::time::Instant::now();
    let response = next.run(request).await;
    log::debug!(
        "{method} {path} -> {} in {} ms",
        response.status().as_u16(),
        start.elapsed().as_millis()
    );
    response
}

async fn not_found_route(method: Method, uri: axum::http::Uri) -> ApiError {
    ApiError::not_found(format!("Invalid URL ({method} {})", uri.path()))
}

async fn index() -> impl IntoResponse {
    (
        [(header::CACHE_CONTROL, "no-cache")],
        Html(include_str!("../../web/index.html")),
    )
}

async fn health(State(app): State<SharedApp>) -> Response {
    let tts = &app.tts;
    let m = &tts.metrics;
    let ready = app.ready.load(Ordering::Relaxed);
    let error = app
        .startup_error
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let status = match (&error, ready) {
        (Some(_), _) => "error",
        (None, true) => "ok",
        (None, false) => "loading",
    };
    let audio_ms = m.audio_ms.load(Ordering::Relaxed);
    let generation_ms = m.generation_ms.load(Ordering::Relaxed);
    let requests = m.requests.load(Ordering::Relaxed);
    let queue = tts.admission.snapshot();
    let body = json!({
        "status": status,
        "error": error,
        "version": env!("CARGO_PKG_VERSION"),
        "auth_required": tts.settings.auth_enabled(),
        "voice_cloning": tts.settings.voice_cloning && tts.cloning_network().is_some(),
        "require_voice_consent": tts.settings.require_voice_consent,
        "default_model": tts.default_model().id,
        "models_loaded": tts.models.iter().filter(|m| tts.network_is_loaded(&m.network)).count(),
        "models_enabled": tts.models.len(),
        "quantized": tts.settings.quantize,
        "threads_per_request": tts.settings.threads,
        "cpu_budget": tts.settings.cpu_budget,
        "cpu": {
            "cpus": tts.settings.resources.cpus,
            "physical_cores": tts.settings.resources.physical_cores,
            "simd": tts.settings.resources.simd,
        },
        "max_input_chars": tts.settings.max_input_chars,
        "uptime_seconds": tts.started.elapsed().as_secs(),
        "queue": {
            "active": queue.active,
            "queued": queue.queued,
            "parallel_limit": queue.limit,
            "max_parallel": queue.max_parallel,
            "max_queue": queue.max_queue,
            "recent_real_time_factor": queue.rtf,
        },
        "stats": {
            "requests": requests,
            "failures": m.failures.load(Ordering::Relaxed),
            "rejected": m.rejected.load(Ordering::Relaxed),
            "cache_hits": m.cache_hits.load(Ordering::Relaxed),
            "audio_seconds": audio_ms as f64 / 1000.0,
            "generation_seconds": generation_ms as f64 / 1000.0,
            "real_time_factor": if generation_ms > 0 { audio_ms as f64 / generation_ms as f64 } else { 0.0 },
            "mean_first_audio_ms": m.first_audio_ms_total.load(Ordering::Relaxed).checked_div(requests).unwrap_or(0),
        },
    });
    let code = if status == "ok" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, axum::Json(body)).into_response()
}

pub fn model_object(app: &App, spec: &crate::catalog::ModelSpec) -> Value {
    let tts = &app.tts;
    json!({
        "id": spec.id,
        "object": "model",
        "created": 0,
        "owned_by": if spec.is_africa() { "afrispeech" } else { "kyutai" },
        "language": spec.language,
        "language_name": spec.language_name,
        "default_voice": tts.resolve_voice(spec, None).map(|v| v.id).unwrap_or_default(),
        "loaded": tts.network_is_loaded(&spec.network),
        "voice_cloning": tts.can_clone(&spec.network),
        "license": if spec.is_africa() { "CC-BY-NC-4.0" } else { "CC-BY-4.0" },
    })
}

async fn models(State(app): State<SharedApp>) -> Response {
    let mut data: Vec<Value> = app
        .tts
        .models
        .iter()
        .map(|m| model_object(&app, m))
        .collect();
    for alias in crate::catalog::OPENAI_MODELS {
        data.push(json!({
            "id": alias,
            "object": "model",
            "created": 0,
            "owned_by": "pocket-tts-server",
            "alias_of": app.tts.default_model().id,
        }));
    }
    axum::Json(json!({ "object": "list", "data": data })).into_response()
}

async fn model(State(app): State<SharedApp>, Path(id): Path<String>) -> ApiResult {
    let spec = app.tts.resolve_model(Some(&id)).map_err(|_| {
        ApiError::not_found(format!("The model `{id}` does not exist")).with_code("model_not_found")
    })?;
    Ok(axum::Json(model_object(&app, spec)).into_response())
}
