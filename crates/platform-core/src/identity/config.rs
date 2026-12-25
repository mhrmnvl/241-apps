use std::time::Duration;

use crate::config::PlatformConfig;

#[derive(Debug, Clone)]
pub struct IdentityCacheConfig {
    pub ttl: Duration,
    pub timeout: Duration,
    pub max_entries: usize,
    pub max_concurrent: usize,
}

impl From<&PlatformConfig> for IdentityCacheConfig {
    fn from(platform: &PlatformConfig) -> Self {
        Self {
            ttl: platform.identity_cache_ttl,
            timeout: platform.identity_timeout,
            max_entries: platform.identity_cache_max_entries,
            max_concurrent: platform.identity_max_concurrent,
        }
    }
}

impl Default for IdentityCacheConfig {
    fn default() -> Self {
        Self {
            ttl: Duration::from_secs(30),
            timeout: Duration::from_secs(3),
            max_entries: 1_000,
            max_concurrent: 100,
        }
    }
}
