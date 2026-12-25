use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 4400;
pub const DEFAULT_LOOKUP_TIMEOUT: Duration = Duration::from_secs(3);
pub const DEFAULT_LOOKUP_CACHE_TTL: Duration = Duration::from_mins(1);

#[derive(Debug, Clone)]
pub struct CorrespondenceConfig {
    pub platform: PlatformConfig,
    pub storage: S3StorageConfig,
    pub academic_service_url: Option<String>,
    pub student_service_url: Option<String>,
    pub employee_service_url: Option<String>,
    pub lookup_timeout: Duration,
    pub lookup_cache_ttl: Duration,
}

pub fn parse_optional_url(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn optional_env_url(key: &'static str) -> Option<String> {
    parse_optional_url(std::env::var(key).ok().as_deref())
}

impl CorrespondenceConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let env = EnvReader::process();
        let platform = PlatformConfig::from_reader(&env, DEFAULT_PORT)?;
        let storage = S3StorageConfig::from_env()?;
        let lookup_timeout = env.duration("LOOKUP_TIMEOUT", DEFAULT_LOOKUP_TIMEOUT)?;
        let lookup_cache_ttl = env.duration("LOOKUP_CACHE_TTL", DEFAULT_LOOKUP_CACHE_TTL)?;
        Ok(Self {
            platform,
            storage,
            academic_service_url: optional_env_url("ACADEMIC_SERVICE_URL"),
            student_service_url: optional_env_url("STUDENT_SERVICE_URL"),
            employee_service_url: optional_env_url("EMPLOYEE_SERVICE_URL"),
            lookup_timeout,
            lookup_cache_ttl,
        })
    }
}
