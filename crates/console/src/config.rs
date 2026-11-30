use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdminMode {
    Password,
    None,
    ExternalJwt,
}

impl Default for AdminMode {
    fn default() -> Self {
        Self::Password
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalJwtConfig {
    pub issuer: String,
    pub audience: String,
    pub jwks_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsoleConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_data_dir")]
    pub data_dir: PathBuf,
    #[serde(default)]
    pub admin_mode: AdminMode,
    #[serde(default = "default_secure_cookie")]
    pub secure_cookie: bool,
    #[serde(default = "default_session_ttl_secs")]
    pub session_ttl_secs: i64,
    pub external_jwt: Option<ExternalJwtConfig>,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    4000
}

fn default_data_dir() -> PathBuf {
    PathBuf::from("./data")
}

fn default_secure_cookie() -> bool {
    false
}

fn default_session_ttl_secs() -> i64 {
    86400
}

impl Default for ConsoleConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            data_dir: default_data_dir(),
            admin_mode: AdminMode::default(),
            secure_cookie: default_secure_cookie(),
            session_ttl_secs: default_session_ttl_secs(),
            external_jwt: None,
        }
    }
}

impl ConsoleConfig {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.admin_mode == AdminMode::None {
            let is_local =
                self.host == "127.0.0.1" || self.host == "localhost" || self.host == "::1";
            if !is_local {
                anyhow::bail!(
                    "Security violation: Admin mode 'none' is only permitted when bound to loopback (127.0.0.1). Current host is '{}'",
                    self.host
                );
            }
        }
        if self.admin_mode == AdminMode::ExternalJwt {
            anyhow::bail!(
                "external_jwt admin authentication mode is not implemented in this build"
            );
        }
        Ok(())
    }

    pub fn load(config_path: Option<&Path>) -> anyhow::Result<Self> {
        let mut config = Self::default();

        #[derive(Deserialize)]
        struct FileConfig {
            general: Option<GeneralSection>,
            console: Option<ConsoleSection>,
        }

        #[derive(Deserialize)]
        struct GeneralSection {
            data_dir: Option<String>,
        }

        #[derive(Deserialize)]
        struct ConsoleSection {
            host: Option<String>,
            port: Option<u16>,
            data_dir: Option<String>,
            admin_mode: Option<AdminMode>,
            secure_cookie: Option<bool>,
            session_ttl_secs: Option<i64>,
            external_jwt: Option<ExternalJwtConfig>,
        }

        if let Some(file_cfg) = flamebase_common::config::load_config::<FileConfig>(config_path)? {
            if let Some(gen) = file_cfg.general {
                if let Some(dir) = gen.data_dir {
                    config.data_dir = PathBuf::from(dir);
                }
            }
            if let Some(sec) = file_cfg.console {
                if let Some(h) = sec.host {
                    config.host = h;
                }
                if let Some(p) = sec.port {
                    config.port = p;
                }
                if let Some(d) = sec.data_dir {
                    config.data_dir = PathBuf::from(d);
                }
                if let Some(m) = sec.admin_mode {
                    config.admin_mode = m;
                }
                if let Some(s) = sec.secure_cookie {
                    config.secure_cookie = s;
                }
                if let Some(ttl) = sec.session_ttl_secs {
                    config.session_ttl_secs = ttl;
                }
                config.external_jwt = sec.external_jwt;
            }
        }

        if let Ok(host_env) =
            std::env::var("FLAMEBASE_CONSOLE_HOST").or_else(|_| std::env::var("FLAMEBASE_HOST"))
        {
            config.host = host_env;
        }
        if let Ok(port_env) = std::env::var("FLAMEBASE_CONSOLE_PORT") {
            if let Ok(p) = port_env.parse::<u16>() {
                config.port = p;
            }
        }
        if let Ok(dir_env) = std::env::var("FLAMEBASE_DATA_DIR") {
            config.data_dir = PathBuf::from(dir_env);
        }
        if let Ok(sec_env) = std::env::var("FLAMEBASE_CONSOLE_SECURE_COOKIE") {
            config.secure_cookie = sec_env.eq_ignore_ascii_case("true") || sec_env == "1";
        }

        Ok(config)
    }
}
