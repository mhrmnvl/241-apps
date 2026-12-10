use platform_core::config::{ConfigError, PlatformConfig};

pub const DEFAULT_PORT: u16 = 3300;

#[derive(Debug, Clone)]
pub struct InventoryConfig {
    pub platform: PlatformConfig,
}

impl InventoryConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            platform: PlatformConfig::from_env(DEFAULT_PORT)?,
        })
    }
}
