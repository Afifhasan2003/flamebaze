pub mod config;
pub mod store;

pub use config::FlamestoreConfig;

use axum::{http::StatusCode, routing::get, Router};
use flamebase_common::{wait_for_shutdown_signal, AdminAuth, QuotaPolicy};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

async fn healthz() -> (StatusCode, &'static str) {
    (StatusCode::OK, "OK")
}

pub fn create_router() -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .layer(TraceLayer::new_for_http())
}

pub async fn run(
    cfg: FlamestoreConfig,
    _quota: Arc<dyn QuotaPolicy>,
    _admin_auth: Arc<dyn AdminAuth>,
) -> anyhow::Result<()> {
    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port)
        .parse()
        .map_err(|e| anyhow::anyhow!("Invalid bind address: {}", e))?;

    let app = create_router();

    tracing::info!(
        service = "flamebase-flamestore",
        bind = %addr,
        "Service HTTP listener starting"
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(wait_for_shutdown_signal())
        .await?;

    tracing::info!(
        service = "flamebase-flamestore",
        "Service shutdown complete"
    );
    Ok(())
}

pub use store::{Store, StoreError};
