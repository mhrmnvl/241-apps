use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};

pub const DEFAULT_PORT: u16 = 3900;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL: Duration = Duration::from_mins(1);
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_PASSWORD_HASH_CONCURRENCY: usize = 2;

#[derive(Debug, Clone)]
pub struct StudentConfig {
    pub platform: PlatformConfig,
    pub academic_service_url: String,
    pub assessment_service_url: String,
    pub profile_lookup_cache_ttl: Duration,
    pub profile_lookup_cache_max_entries: usize,
    pub upstream_timeout: Duration,
    pub bulk_request_timeout: Duration,
    pub password_hash_concurrency: usize,
}

impl StudentConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    pub fn from_env_with<F: Fn(&str) -> Option<String>>(lookup: F) -> Result<Self, ConfigError> {
        let env = EnvReader::new(&lookup);
        let max_entries = env.parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
        )?;
        let hash_conc = env.parsed(
            "PASSWORD_HASH_CONCURRENCY",
            DEFAULT_PASSWORD_HASH_CONCURRENCY,
        )?;
        Ok(Self {
            platform: PlatformConfig::from_reader(&env, DEFAULT_PORT)?,
            academic_service_url: env.required("ACADEMIC_SERVICE_URL")?,
            assessment_service_url: env.required("ASSESSMENT_SERVICE_URL")?,
            profile_lookup_cache_ttl: env
                .duration("PROFILE_LOOKUP_CACHE_TTL", DEFAULT_PROFILE_LOOKUP_CACHE_TTL)?,
            profile_lookup_cache_max_entries: max_entries,
            upstream_timeout: env.upstream_timeout()?,
            bulk_request_timeout: env.bulk_request_timeout()?,
            password_hash_concurrency: hash_conc.max(1),
        })
    }
}
