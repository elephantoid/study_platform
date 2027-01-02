#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::sync::Arc;

use study_server::config::{Config, ConfigError};
use study_server::content::{self, LoadError};
use study_server::healthcheck;
use study_server::review::{Db, DbError, Review};
use tracing_subscriber::EnvFilter;

#[derive(Debug, thiserror::Error)]
enum StartupError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("content is invalid; the server does not start on invalid content\n{0}")]
    Content(#[from] LoadError),
    #[error("cannot open the review database {path}: {source}")]
    Db { path: String, source: DbError },
    #[error("cannot listen on {addr}: {source}")]
    Bind {
        addr: String,
        source: std::io::Error,
    },
    #[error("server error: {0}")]
    Serve(std::io::Error),
    #[error(transparent)]
    Ai(#[from] study_server::ai::AiError),
}

#[tokio::main]
async fn main() -> ExitCode {
    // HEALTHCHECK of the distroless image (no shell, no curl): `study-server --healthcheck`.
    if std::env::args().nth(1).as_deref() == Some("--healthcheck") {
        return healthcheck();
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!("{e}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), StartupError> {
    let cfg = Config::from_env()?;
    let store = content::load_with_private(
        &cfg.content_dir,
        &cfg.manifest_path,
        cfg.private_content_dir.as_deref(),
    )?;
    let quiz = store
        .cards()
        .iter()
        .filter(|c| c.card_type.is_quiz())
        .count();
    let with_follow_ups = store
        .cards()
        .iter()
        .filter(|c| c.follow_ups.is_some())
        .count();
    tracing::info!(
        cards = store.cards().len(),
        concept = store.cards().len() - quiz,
        quiz,
        with_follow_ups,
        topics = store.topics().len(),
        content_dir = %cfg.content_dir.display(),
        "content loaded"
    );

    let db = Db::open(&cfg.db_path).map_err(|source| StartupError::Db {
        path: cfg.db_path.display().to_string(),
        source,
    })?;
    tracing::info!(
        db = %cfg.db_path.display(),
        schema_version = db.schema_version().unwrap_or(-1),
        new_cards_per_day = cfg.new_cards_per_day,
        utc_offset = %cfg.utc_offset,
        write_auth = cfg.api_token.is_some(),
        "review database ready"
    );
    if cfg.api_token.is_none() && !cfg.host.is_loopback() {
        tracing::warn!(
            host = %cfg.host,
            "review writes are unauthenticated and the server listens beyond loopback; \
             keep the port private or set STUDY_API_TOKEN (docs/API.md §4.5)"
        );
    }
    let review = Review::new(
        db,
        cfg.new_cards_per_day,
        cfg.utc_offset,
        cfg.api_token.clone(),
        Arc::new(chrono::Utc::now),
    );

    let ai = if cfg.api_token.is_some() {
        let llm = study_server::ai::Llm::new(&cfg.ai)?;
        // Not fatal: until the model answers, AI routes return 503 and the screens self-score.
        match llm.model().await {
            Ok(m) => tracing::info!(model = %m.name, digest = %m.digest, "local AI model ready"),
            Err(e) => tracing::warn!("local AI model not ready, AI routes answer 503: {e}"),
        }
        tracing::info!(
            llm = %cfg.ai.llm_url,
            stt = %cfg.ai.stt_url,
            stt_secret = cfg.ai.stt_path_secret.is_some(),
            "AI routes on (local only)"
        );
        Some(llm)
    } else {
        tracing::info!("AI routes off: they need STUDY_API_TOKEN");
        None
    };

    let basis = if ai.is_some() && cfg.ai.readiness {
        tracing::info!("mock readiness counts AI scores (STUDY_AI_READINESS)");
        study_server::mock::ScoreBasis::Ai
    } else {
        study_server::mock::ScoreBasis::SelfScore
    };

    let addr = std::net::SocketAddr::new(cfg.host, cfg.port);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|source| StartupError::Bind {
            addr: addr.to_string(),
            source,
        })?;
    tracing::info!(%addr, "listening");
    axum::serve(
        listener,
        study_server::api::router_full(Arc::new(store), Arc::new(review), ai, basis),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .map_err(StartupError::Serve)
}

/// Exit 0 when this container's server answers `GET /api/health` with 2xx, 1 otherwise.
/// Reads only the config (not content, not the database).
fn healthcheck() -> ExitCode {
    let result = Config::from_env()
        .map_err(|e| e.to_string())
        .and_then(|cfg| {
            healthcheck::probe(
                healthcheck::target(cfg.host, cfg.port),
                std::time::Duration::from_secs(3),
            )
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("healthcheck: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Ctrl-C locally, SIGTERM from a container runtime.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("cannot listen for ctrl-c: {e}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(e) => {
                tracing::error!("cannot listen for SIGTERM: {e}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { () = ctrl_c => {}, () = term => {} }
    tracing::info!("shutting down");
}
