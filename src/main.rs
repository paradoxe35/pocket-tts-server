mod admission;
mod api;
mod cache;
mod catalog;
mod collapse;
mod download;
mod encode;
mod engine;
mod g2p;
mod reference;
mod resources;
mod settings;
mod stretch;
mod tts;
mod voices;

use anyhow::{Context, Result};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

struct Logger {
    level: log::LevelFilter,
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= self.level
            && (metadata.target().starts_with("pocket_tts_server")
                || metadata.level() <= log::Level::Warn)
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default();
            let secs = now.as_secs();
            let (h, m, s) = ((secs / 3600) % 24, (secs / 60) % 60, secs % 60);
            eprintln!(
                "{h:02}:{m:02}:{s:02}.{:03} {:5} {}",
                now.subsec_millis(),
                record.level(),
                record.args()
            );
        }
    }

    fn flush(&self) {}
}

/// For container health checks, which have no HTTP client: 0 when `/health` answers 200.
fn healthcheck() -> i32 {
    use std::io::{Read, Write};
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8000u16);
    let timeout = std::time::Duration::from_secs(4);
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = std::net::TcpStream::connect_timeout(&address, timeout) else {
        return 1;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    if stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return 1;
    }
    let mut head = [0u8; 12];
    match stream.read_exact(&mut head) {
        Ok(()) if &head[9..12] == b"200" => 0,
        _ => 1,
    }
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--version") => {
            println!("pocket-tts-server {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--healthcheck") => std::process::exit(healthcheck()),
        _ => {}
    }
    let settings = settings::Settings::from_env()?;
    log::set_boxed_logger(Box::new(Logger {
        level: settings.log_level,
    }))
    .map(|()| log::set_max_level(settings.log_level))
    .ok();
    // Threads inherit the priority of the thread that starts them: set it before any exists.
    resources::lower_thread_priority(settings.nice);
    if settings.pin_cpus
        && let Some(cpus) = resources::pin_to_cpus(settings.cpu_budget)
    {
        log::info!(
            "pinned to CPUs {cpus:?} (CPU_BUDGET={}, PIN_CPUS=false to turn off)",
            settings.cpu_budget
        );
    }
    xn::set_num_threads(settings.threads);
    download::configure(download::DownloadConfig {
        cache_dir: settings.models_dir.clone(),
        hf_token: settings.hf_token.clone(),
        hf_endpoint: settings.hf_endpoint.clone(),
        offline: settings.offline,
    });
    std::fs::create_dir_all(&settings.models_dir)
        .with_context(|| format!("cannot create {}", settings.models_dir.display()))?;
    log::info!(
        "pocket-tts-server {} | models: {}{} | auth {} | data in {}",
        env!("CARGO_PKG_VERSION"),
        settings.models.join(","),
        if settings.quantize { " (int8)" } else { "" },
        if settings.auth_enabled() { "on" } else { "off" },
        settings.models_dir.display(),
    );
    log::info!(
        "{}; queue of {}, nice {}",
        settings.tuning,
        settings.max_queue,
        settings.nice
    );
    let address = std::net::SocketAddr::new(settings.host, settings.port);
    let app = Arc::new(api::App {
        tts: tts::Tts::new(settings)?,
        ready: AtomicBool::new(false),
        startup_error: Default::default(),
    });

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind(address)
            .await
            .with_context(|| format!("cannot listen on {address}"))?;
        log::info!("listening on http://{address}");
        let preparing = app.clone();
        tokio::task::spawn_blocking(move || match preparing.tts.prepare() {
            Ok(()) => preparing.ready.store(true, Ordering::Relaxed),
            Err(e) => {
                log::error!("{e:#}");
                *preparing
                    .startup_error
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = Some(format!("{e:#}"));
            }
        });
        let ticking = app.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_millis(250));
            loop {
                interval.tick().await;
                ticking.tts.admission.tick();
            }
        });
        axum::serve(listener, api::router(app))
            .with_graceful_shutdown(async {
                let ctrl_c = tokio::signal::ctrl_c();
                let mut term =
                    tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                        .expect("signal handler");
                tokio::select! { _ = ctrl_c => {}, _ = term.recv() => {} }
                log::info!("shutting down");
            })
            .await?;
        Ok(())
    })
}
