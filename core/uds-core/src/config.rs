use serde::{Deserialize, Serialize};
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UdsConfig {
    pub database_url: String,
    pub daemon_port: u16,
    pub log_level: String,
}

impl Default for UdsConfig {
    fn default() -> Self {
        Self {
            database_url: "sqlite:uds.db".to_string(),
            daemon_port: 8080,
            log_level: "info".to_string(),
        }
    }
}

pub fn load_config() -> Result<UdsConfig> {
    // TODO: Implement config loading from file
    Ok(UdsConfig::default())
}
