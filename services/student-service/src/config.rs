use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};

pub const DEFAULT_PORT: u16 = 3900;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;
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
        let ttl_ms = env.parsed(
            "PROFILE_LOOKUP_CACHE_TTL_MS",
            DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS,
        )?;
        let max_entries = env.parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
        )?;
        let upstream_ms = env.parsed("UPSTREAM_TIMEOUT_MS", DEFAULT_UPSTREAM_TIMEOUT_MS)?;
        let bulk_secs = env
            .parsed(
                "BULK_REQUEST_TIMEOUT_SECS",
                DEFAULT_BULK_REQUEST_TIMEOUT_SECS,
            )?
            .clamp(MIN_BULK_REQUEST_TIMEOUT_SECS, MAX_BULK_REQUEST_TIMEOUT_SECS);
        let hash_conc = env.parsed(
            "PASSWORD_HASH_CONCURRENCY",
            DEFAULT_PASSWORD_HASH_CONCURRENCY,
        )?;
        Ok(Self {
            platform: PlatformConfig::from_reader(&env, DEFAULT_PORT)?,
            academic_service_url: env.required("ACADEMIC_SERVICE_URL")?,
            assessment_service_url: env.required("ASSESSMENT_SERVICE_URL")?,
            profile_lookup_cache_ttl: Duration::from_millis(ttl_ms),
            profile_lookup_cache_max_entries: max_entries,
            upstream_timeout: Duration::from_millis(upstream_ms),
            bulk_request_timeout: Duration::from_secs(bulk_secs),
            password_hash_concurrency: hash_conc.max(1),
        })
    }
}
