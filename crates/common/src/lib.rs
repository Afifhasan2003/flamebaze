use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::signal;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Auth,
    Flamestore,
    Storage,
    Functions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuotaEvent {
    CreateUser { current: u64 },
    StoreBytes { current: u64, adding: u64 },
    CreateDoc { current: u64 },
    OpenListener { current: u64 },
}

#[derive(Debug, thiserror::Error)]
pub enum QuotaError {
    #[error("Quota exceeded for project '{project}': {reason}")]
    Exceeded { project: String, reason: String },
    #[error("Feature '{0:?}' is not permitted by current quota policy")]
    FeatureDisabled(Feature),
    #[error("Internal quota check error: {0}")]
    Internal(String),
}

pub trait QuotaPolicy: Send + Sync {
    fn check(&self, project: &str, event: QuotaEvent) -> Result<(), QuotaError>;
    fn allows(&self, _feature: Feature) -> bool {
        true
    }
}

pub struct Unlimited;

impl QuotaPolicy for Unlimited {
    fn check(&self, _project: &str, _event: QuotaEvent) -> Result<(), QuotaError> {
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct AdminIdentity {
    pub id: String,
    pub username: String,
    pub role: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AdminAuthError {
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Token expired")]
    Expired,
    #[error("Invalid token format")]
    InvalidToken,
    #[error("Admin auth mode '{0}' is not supported in this build")]
    UnsupportedMode(String),
}

pub trait AdminAuth: Send + Sync {
    fn verify(&self, token: &str) -> Result<AdminIdentity, AdminAuthError>;
    fn mode(&self) -> &str;
}

pub struct NoAdminAuth;

impl AdminAuth for NoAdminAuth {
    fn verify(&self, _token: &str) -> Result<AdminIdentity, AdminAuthError> {
        Ok(AdminIdentity {
            id: "local-dev".to_string(),
            username: "admin".to_string(),
            role: "superadmin".to_string(),
        })
    }

    fn mode(&self) -> &str {
        "none"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseServiceConfig {
    #[serde(default = "default_host")]
    pub host: String,
    pub port: u16,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_enabled() -> bool {
    true
}

pub fn load_config_file<T: for<'de> Deserialize<'de>>(path: &Path) -> anyhow::Result<T> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Failed to read config file at {}: {}", path.display(), e))?;
    let config: T = toml::from_str(&content).map_err(|e| {
        anyhow::anyhow!(
            "Failed to parse TOML configuration from {}: {}",
            path.display(),
            e
        )
    })?;
    Ok(config)
}

pub fn load_config<T: for<'de> Deserialize<'de>>(
    custom_path: Option<&Path>,
) -> anyhow::Result<Option<T>> {
    let candidate_paths = if let Some(p) = custom_path {
        vec![p.to_path_buf()]
    } else if let Ok(env_path) = std::env::var("FLAMEBASE_CONFIG") {
        vec![PathBuf::from(env_path)]
    } else {
        vec![
            PathBuf::from("config.toml"),
            PathBuf::from("/etc/flamebase/config.toml"),
        ]
    };

    for path in candidate_paths {
        if path.exists() {
            tracing::info!(path = %path.display(), "Loading configuration file");
            let cfg = load_config_file(&path)?;
            return Ok(Some(cfg));
        }
    }

    Ok(None)
}

pub fn generate_id(prefix: &str) -> String {
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{}_{}", prefix, hex::encode(bytes))
}

pub fn init_telemetry(service_name: &str) {
    let filter = match EnvFilter::try_from_default_env() {
        Ok(f) => f,
        Err(_) => EnvFilter::new(format!("info,{}=debug", service_name)),
    };

    let format = std::env::var("FLAMEBASE_LOG_FORMAT").unwrap_or_else(|_| "text".to_string());

    if format.eq_ignore_ascii_case("json") {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().json())
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer())
            .init();
    }
}

pub async fn wait_for_shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = signal::ctrl_c().await {
            tracing::error!("Failed to install Ctrl+C signal handler: {}", e);
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(e) => {
                tracing::error!("Failed to install SIGTERM signal handler: {}", e);
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C, starting graceful shutdown...");
        },
        _ = terminate => {
            tracing::info!("Received SIGTERM, starting graceful shutdown...");
        },
    }
}

pub mod config {
    pub use super::{load_config, load_config_file, BaseServiceConfig};
}
