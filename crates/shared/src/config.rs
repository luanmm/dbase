use crate::Error;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub log_level: Option<String>,
    pub data_dir: Option<PathBuf>,
}

impl Config {
    pub fn from_file(path: impl Into<PathBuf>) -> crate::Result<Self> {
        let path = path.into();
        let contents = std::fs::read_to_string(&path)
            .map_err(|e| Error::Config(format!("Failed to read config file: {}", e)))?;
        toml::from_str(&contents)
            .map_err(|e| Error::Config(format!("Failed to parse config: {}", e)))
    }

    pub fn load() -> Self {
        if let Ok(path) = std::env::var("DBASE_CONFIG") {
            if let Ok(config) = Self::from_file(path) {
                return config;
            }
        }
        Self::default()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            log_level: Some("info".to_string()),
            data_dir: None,
        }
    }
}

pub fn init_logging() {
    use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let is_prod = std::env::var("ENVIRONMENT").unwrap_or_default() == "production";

    if is_prod {
        let file_appender = tracing_appender::rolling::daily("/var/log/dbase", "dbase");
        let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                fmt::layer()
                    .json()
                    .flatten_event(true)
                    .with_writer(non_blocking),
            )
            .init();

        Box::leak(Box::new(_guard));
    } else {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().pretty())
            .init();
    }
}
