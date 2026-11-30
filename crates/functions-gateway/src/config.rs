use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionsConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_data_dir")]
    pub data_dir: String,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    5001
}

fn default_data_dir() -> String {
    "./data".to_string()
}

impl Default for FunctionsConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            data_dir: default_data_dir(),
        }
    }
}

impl FunctionsConfig {
    pub fn load(config_path: Option<&Path>) -> anyhow::Result<Self> {
        let mut config = Self::default();

        #[derive(Deserialize)]
        struct FileConfig {
            general: Option<GeneralSection>,
            functions_gateway: Option<ServiceSection>,
        }

        #[derive(Deserialize)]
        struct GeneralSection {
            data_dir: Option<String>,
        }

        #[derive(Deserialize)]
        struct ServiceSection {
            host: Option<String>,
            port: Option<u16>,
            data_dir: Option<String>,
        }

        if let Some(file_cfg) = flamebaze_common::config::load_config::<FileConfig>(config_path)? {
            if let Some(gen) = file_cfg.general {
                if let Some(dir) = gen.data_dir {
                    config.data_dir = dir;
                }
            }
            if let Some(sec) = file_cfg.functions_gateway {
                if let Some(h) = sec.host {
                    config.host = h;
                }
                if let Some(p) = sec.port {
                    config.port = p;
                }
                if let Some(d) = sec.data_dir {
                    config.data_dir = d;
                }
            }
        }

        if let Ok(host_env) = std::env::var("FLAMEBAZE_HOST") {
            config.host = host_env;
        }
        if let Ok(port_env) = std::env::var("FLAMEBAZE_FUNCTIONS_PORT") {
            if let Ok(p) = port_env.parse::<u16>() {
                config.port = p;
            }
        }
        if let Ok(dir_env) = std::env::var("FLAMEBAZE_DATA_DIR") {
            config.data_dir = dir_env;
        }

        Ok(config)
    }
}
