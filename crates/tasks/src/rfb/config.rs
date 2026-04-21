use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfbConfig {
    pub uri: String,
    pub target_months_ago: Option<u32>,
}

impl RfbConfig {
    pub fn from_file(path: &str) -> Result<Self, dbase_shared::Error> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| dbase_shared::Error::Config(format!("Failed to read config: {}", e)))?;
        toml::from_str(&contents)
            .map_err(|e| dbase_shared::Error::Config(format!("Failed to parse config: {}", e)))
    }
}

impl Default for RfbConfig {
    fn default() -> Self {
        Self {
            uri:
                "webdav://arquivos.receitafederal.gov.br/public.php/webdav?username=YggdBLfdninEJX9"
                    .to_string(),
            target_months_ago: Some(1),
        }
    }
}
