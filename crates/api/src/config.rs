use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub scheduler_db: Option<String>,
    pub companies_db: Option<String>,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            host: Some("127.0.0.1".to_string()),
            port: Some(3000),
            scheduler_db: None,
            companies_db: None,
        }
    }
}

impl ApiConfig {
    pub fn from_file(path: &str) -> Result<Self, dbase_shared::Error> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| dbase_shared::Error::Config(format!("Failed to read config: {}", e)))?;
        toml::from_str(&contents)
            .map_err(|e| dbase_shared::Error::Config(format!("Failed to parse config: {}", e)))
    }
}
