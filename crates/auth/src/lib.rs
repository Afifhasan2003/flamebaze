pub mod config;
pub mod error;
pub mod google_oauth;
pub mod handlers;
pub mod jwt;
pub mod store;

pub use config::AuthConfig;
pub use google_oauth::GoogleJwksCache;
pub use jwt::JwtManager;
pub use store::AuthStore;

use axum::{
    http::StatusCode,
    routing::{get, post},
    Router,
};
use flamebaze_common::{wait_for_shutdown_signal, AdminAuth, QuotaPolicy};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AuthState {
    pub config: AuthConfig,
    pub store: AuthStore,
    pub jwt: JwtManager,
    pub google_jwks: GoogleJwksCache,
}

async fn healthz() -> (StatusCode, &'static str) {
    (StatusCode::OK, "OK")
}

pub fn create_router(state: AuthState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        // Direct /v1/... routes (dispatched via :action to avoid matchit ':' parameter conflicts)
        .route("/v1/:action", post(handlers::v1_dispatch))
        // Firebase JS SDK connectAuthEmulator compatibility routes
        .route(
            "/identitytoolkit.googleapis.com/v1/:action",
            post(handlers::v1_dispatch),
        )
        .route(
            "/securetoken.googleapis.com/v1/token",
            post(handlers::exchange_token),
        )
        // OAuth redirect / callback helper routes
        .route("/__/auth/handler", get(handlers::oauth_google_callback))
        .route(
            "/v1/oauth/google/callback",
            get(handlers::oauth_google_callback),
        )
        // Project Auth Config routes
        .route(
            "/v1/projects/:project_id/config",
            get(handlers::get_project_config),
        )
        .route(
            "/identitytoolkit.googleapis.com/v1/projects/:project_id/config",
            get(handlers::get_project_config),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub async fn run(
    cfg: AuthConfig,
    _quota: Arc<dyn QuotaPolicy>,
    _admin_auth: Arc<dyn AdminAuth>,
) -> anyhow::Result<()> {
    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port)
        .parse()
        .map_err(|e| anyhow::anyhow!("Invalid bind address: {}", e))?;

    let store = AuthStore::new(Path::new(&cfg.data_dir))?;
    let secret = store.get_or_create_jwt_secret()?;
    let jwt = JwtManager::new(secret);

    let state = AuthState {
        config: cfg,
        store,
        jwt,
        google_jwks: GoogleJwksCache::new(),
    };

    let app = create_router(state);

    tracing::info!(
        service = "flamebaze-auth",
        bind = %addr,
        "Service HTTP listener starting"
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(wait_for_shutdown_signal())
        .await?;

    tracing::info!(service = "flamebaze-auth", "Service shutdown complete");
    Ok(())
}
