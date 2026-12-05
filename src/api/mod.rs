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
        "text_normalization": tts.settings.text_normalization,
        "collapse_check": match tts.settings.collapse_check {
            crate::settings::CollapseCheck::Cloned => "cloned",
            crate::settings::CollapseCheck::All => "all",
        },
        "collapse_retries": tts.settings.collapse_retries,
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
            "chunks_checked": m.collapse.checked.load(Ordering::Relaxed),
            "chunks_regenerated": m.collapse.retried.load(Ordering::Relaxed),
            "chunks_still_collapsed": m.collapse.kept_failing.load(Ordering::Relaxed),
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
    let aliases = match app.tts.settings.list_model_aliases {
        true => crate::catalog::OPENAI_MODELS,
        false => &[],
    };
    for alias in aliases {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::Resources;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    /// An app whose models are not loaded: enough for everything but generation.
    fn app(vars: &[(&str, &str)]) -> (Router, tempfile::TempDir) {
        let (app, dir) = shared_app(vars);
        (router(app), dir)
    }

    fn shared_app(vars: &[(&str, &str)]) -> (SharedApp, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let mut all: Vec<(String, String)> = vec![
            ("MODELS".into(), "english,french,africa-swh".into()),
            (
                "VOICES_DIR".into(),
                dir.path().to_string_lossy().into_owned(),
            ),
        ];
        all.extend(vars.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        let resources = Resources {
            cpus: 4.0,
            cpu_quota: false,
            logical_cpus: 4,
            physical_cores: 4,
            memory_mb: 8000,
            simd: "avx2",
        };
        let settings = crate::settings::Settings::from_vars(all, resources).unwrap();
        let app = Arc::new(App {
            tts: Tts::new(settings).unwrap(),
            ready: AtomicBool::new(true),
            startup_error: Default::default(),
        });
        (app, dir)
    }

    async fn call(
        router: &Router,
        method: &str,
        uri: &str,
        key: Option<&str>,
        body: &str,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json");
        if let Some(key) = key {
            request = request.header("authorization", format!("Bearer {key}"));
        }
        let response = router
            .clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn without_a_key_everything_is_open() {
        let (router, _dir) = app(&[]);
        let (status, body) = call(&router, "GET", "/v1/models", None, "").await;
        assert_eq!(status, 200);
        let ids: Vec<&str> = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["english", "french", "africa-swh"]);
        let (status, _) = call(&router, "GET", "/v1/models", Some("anything"), "").await;
        assert_eq!(status, 200);
    }

    #[tokio::test]
    async fn with_a_key_the_api_needs_it_and_health_does_not() {
        let (router, _dir) = app(&[("API_KEY", "k1,k2")]);
        let (status, body) = call(&router, "GET", "/v1/models", None, "").await;
        assert_eq!(status, 401);
        assert_eq!(body["error"]["type"], "invalid_request_error");
        let (status, body) = call(&router, "POST", "/v1/audio/speech", Some("wrong"), "{}").await;
        assert_eq!(status, 401);
        assert_eq!(body["error"]["code"], "invalid_api_key");
        for key in ["k1", "k2"] {
            assert_eq!(
                call(&router, "GET", "/v1/models", Some(key), "").await.0,
                200
            );
        }
        let (status, body) = call(&router, "GET", "/health", None, "").await;
        assert_eq!(status, 200);
        assert_eq!(body["auth_required"], true);
        assert_eq!(body["collapse_retries"], 2);
        assert_eq!(body["collapse_check"], "cloned");
        assert_eq!(body["stats"]["chunks_regenerated"], 0);
        let response = router
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
    }

    #[tokio::test]
    async fn speech_errors_have_openais_shape() {
        let (router, _dir) = app(&[]);
        for (body, param) in [
            (r#"{"input":"Hi","voice":"nobody"}"#, "voice"),
            (r#"{"input":"Hi","model":"klingon"}"#, "model"),
            (r#"{"input":"","voice":"alloy"}"#, "input"),
            (
                r#"{"input":"Hi","response_format":"aac"}"#,
                "response_format",
            ),
        ] {
            let (status, json) = call(&router, "POST", "/v1/audio/speech", None, body).await;
            assert_eq!(status, 400, "{body}");
            assert_eq!(json["error"]["param"], param, "{body}");
            assert!(json["error"]["message"].as_str().unwrap().len() > 5);
        }
        let (status, json) = call(&router, "POST", "/v1/audio/speech", None, "not json").await;
        assert_eq!(status, 400);
        assert!(json["error"]["message"].as_str().unwrap().contains("JSON"));
        let (status, json) = call(&router, "GET", "/v1/nope", None, "").await;
        assert_eq!(status, 404);
        assert_eq!(json["error"]["message"], "Invalid URL (GET /v1/nope)");
    }

    #[tokio::test]
    async fn voices_list_per_model() {
        let (router, _dir) = app(&[]);
        let (_, all) = call(&router, "GET", "/v1/audio/voices", None, "").await;
        assert_eq!(all["data"].as_array().unwrap().len(), 27 + 2);
        let (_, swahili) = call(&router, "GET", "/v1/audio/voices?model=sw", None, "").await;
        let ids: Vec<&str> = swahili["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["swh", "swh_2"]);
        let genders: Vec<&str> = swahili["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["gender"].as_str().unwrap())
            .collect();
        assert_eq!(genders, ["female", "male"]);
        assert!(
            all["data"]
                .as_array()
                .unwrap()
                .iter()
                .all(|v| v["gender"].is_string())
        );
        let (_, swh_2) = call(&router, "GET", "/v1/audio/voices/swh_2", None, "").await;
        assert_eq!(
            (swh_2["name"].as_str(), swh_2["gender"].as_str()),
            (Some("Swahili 2"), Some("male"))
        );
        assert_eq!(swahili["default_voice"], "swh");
        let (status, voice) = call(&router, "GET", "/v1/audio/voices/estelle", None, "").await;
        assert_eq!(
            (status.as_u16(), voice["language"].as_str()),
            (200, Some("fr"))
        );
        let (status, _) = call(&router, "DELETE", "/v1/audio/voices/estelle", None, "").await;
        assert_eq!(status, 400);
        let (status, _) = call(
            &router,
            "DELETE",
            "/v1/audio/voices/voice_missing",
            None,
            "",
        )
        .await;
        assert_eq!(status, 404);
    }

    #[tokio::test]
    async fn cloning_checks_consent_before_anything() {
        let (router, _dir) = app(&[]);
        let (status, json) =
            call(&router, "POST", "/v1/audio/voices", None, r#"{"name":"x"}"#).await;
        assert_eq!(status, 400);
        assert_eq!(json["error"]["param"], "consent");
        let (status, json) = call(
            &router,
            "POST",
            "/v1/audio/voices",
            None,
            r#"{"type":"prompt","name":"x","prompt":"calm"}"#,
        )
        .await;
        assert_eq!(status, 400);
        assert_eq!(json["error"]["param"], "type");
        let (_, phrases) = call(&router, "GET", "/v1/audio/consent_phrases", None, "").await;
        assert_eq!(phrases["consent_required"], true);
        let (router, _dir) = app(&[("REQUIRE_VOICE_CONSENT", "false")]);
        let (_, phrases) = call(&router, "GET", "/v1/audio/consent_phrases", None, "").await;
        assert_eq!(phrases["consent_required"], false);
        let (status, _) = call(
            &router,
            "GET",
            "/v1/audio/voice_consents/cons_missing",
            None,
            "",
        )
        .await;
        assert_eq!(status, 404);
    }

    fn model_ids(body: &Value) -> Vec<&str> {
        body["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect()
    }

    #[tokio::test]
    async fn openai_model_names_are_listed_only_when_asked() {
        let (router, _dir) = app(&[("LIST_MODEL_ALIASES", "true")]);
        let (_, body) = call(&router, "GET", "/v1/models", None, "").await;
        assert_eq!(
            model_ids(&body),
            [
                "english",
                "french",
                "africa-swh",
                "tts-1",
                "tts-1-hd",
                "gpt-4o-mini-tts",
                "gpt-4o-mini-tts-2025-03-20",
                "gpt-4o-mini-tts-2025-12-15",
                "pocket-tts"
            ]
        );
        assert_eq!(body["data"][3]["alias_of"], "english");
        let (router, _dir) = app(&[]);
        let (status, body) = call(&router, "GET", "/v1/models/tts-1", None, "").await;
        assert_eq!(
            (status.as_u16(), body["id"].as_str()),
            (200, Some("english"))
        );
    }

    fn voice_upload(name: &str, model: Option<&str>) -> (String, Vec<u8>) {
        let boundary = "XBOUNDARYX";
        let mut body = Vec::new();
        let mut field = |name: &str, value: &str| {
            body.extend(
                format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n")
                    .as_bytes(),
            )
        };
        field("name", name);
        field("language", "en");
        if let Some(model) = model {
            field("model", model);
        }
        let samples: Vec<f32> = (0..24000 * 4)
            .map(|i| (i as f32 / 20.0).sin() * 0.3)
            .collect();
        body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"audio_sample\"; filename=\"s.wav\"\r\nContent-Type: audio/wav\r\n\r\n").as_bytes());
        body.extend(crate::voices::wav_bytes(&samples));
        body.extend(format!("\r\n--{boundary}--\r\n").as_bytes());
        (format!("multipart/form-data; boundary={boundary}"), body)
    }

    async fn clone_voice(router: &Router, model: Option<&str>) -> (StatusCode, Value) {
        let (content_type, body) = voice_upload("Me", model);
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/audio/voices")
                    .header("content-type", content_type)
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn cloning_is_refused_when_no_model_can_speak_with_the_voice() {
        let (app, _dir) = shared_app(&[
            ("REQUIRE_VOICE_CONSENT", "false"),
            ("MODELS", "english,french"),
        ]);
        app.tts.set_fake_network("english", false);
        app.tts.set_fake_network("french", false);
        let router = router(app.clone());
        let (status, body) = clone_voice(&router, None).await;
        assert_eq!(status, 400);
        assert_eq!(body["error"]["type"], "invalid_request_error");
        assert_eq!(body["error"]["code"], "voice_cloning_unavailable");
        let message = body["error"]["message"].as_str().unwrap();
        assert!(message.contains("None of the models") && message.contains("HF_TOKEN"));
        assert!(app.tts.store.list().is_empty());
    }

    #[tokio::test]
    async fn a_voice_some_models_cannot_use_says_so() {
        let (app, _dir) = shared_app(&[("REQUIRE_VOICE_CONSENT", "false")]);
        app.tts.set_fake_network("english", false);
        app.tts.set_fake_network("french", false);
        app.tts.set_fake_network("africa", true);
        let router = router(app.clone());

        let (status, body) = clone_voice(&router, Some("english")).await;
        assert_eq!(status, 400);
        assert_eq!(body["error"]["code"], "voice_cloning_unavailable");
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("these models can: africa-swh")
        );

        let (status, voice) = clone_voice(&router, None).await;
        assert_eq!(status, 200, "{voice}");
        assert_eq!(voice["models"], json!(["africa-swh"]));
        let warning = voice["warning"].as_str().unwrap();
        assert!(
            warning.starts_with("This voice works only with africa-swh. english, french cannot")
        );
        assert!(warning.contains("HF_TOKEN"));
        let id = voice["id"].as_str().unwrap();

        let speech = |model: &str| {
            format!(
                r#"{{"model":"{model}","input":"Hi","voice":{{"id":"{id}"}},"response_format":"pcm"}}"#
            )
        };
        let (status, body) =
            call(&router, "POST", "/v1/audio/speech", None, &speech("french")).await;
        assert_eq!(status, 400);
        assert_eq!(body["error"]["param"], "voice");
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("HF_TOKEN")
        );
        let (status, body) =
            call(&router, "POST", "/v1/audio/speech", None, &speech("tts-1")).await;
        assert_eq!(
            (status.as_u16(), body["error"]["param"].as_str()),
            (400, Some("voice"))
        );
        let (status, _) = call(
            &router,
            "POST",
            "/v1/audio/speech",
            None,
            &speech("africa-swh"),
        )
        .await;
        assert_eq!(status, 200);

        let (app, _dir) = shared_app(&[("REQUIRE_VOICE_CONSENT", "false")]);
        for network in ["english", "french", "africa"] {
            app.tts.set_fake_network(network, true);
        }
        let (status, voice) = clone_voice(&super::router(app), None).await;
        assert_eq!(status, 200);
        assert_eq!(voice["models"], json!(["english", "french", "africa-swh"]));
        assert!(voice.get("warning").is_none());
    }

    #[test]
    fn keys_compare_whole() {
        let keys = vec!["secret".to_string()];
        assert!(key_is_valid(&keys, "secret"));
        assert!(!key_is_valid(&keys, "secre"));
        assert!(!key_is_valid(&keys, "secret2"));
        assert!(!key_is_valid(&[], "secret"));
    }
}
