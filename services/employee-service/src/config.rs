use std::time::Duration;

use platform_core::config::{ConfigError, PlatformConfig, optional_parsed, required_string};

pub const DEFAULT_PORT: u16 = 3800;
pub const DEFAULT_PROFILE_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PROFILE_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;
pub const DEFAULT_PASSWORD_HASH_CONCURRENCY: usize = 2;

#[derive(Debug, Clone)]
pub struct EmployeeConfig {
    pub platform: PlatformConfig,
    pub academic_service_url: String,
    pub presence_service_url: String,
    pub profile_cache_ttl: Duration,
    pub profile_cache_max_entries: usize,
    pub upstream_timeout: Duration,
    pub bulk_request_timeout: Duration,
    pub password_hash_concurrency: usize,
}

impl EmployeeConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let platform = PlatformConfig::from_env(DEFAULT_PORT)?;
        let academic_service_url = required_string("ACADEMIC_SERVICE_URL")?;
        let presence_service_url = required_string("PRESENCE_SERVICE_URL")?;
        let profile_cache_ttl = Duration::from_millis(optional_parsed(
            "PROFILE_LOOKUP_CACHE_TTL_MS",
            DEFAULT_PROFILE_CACHE_TTL_MS,
        )?);
        let profile_cache_max_entries = optional_parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_CACHE_MAX_ENTRIES,
        )?;
        let upstream_timeout = Duration::from_millis(optional_parsed(
            "UPSTREAM_TIMEOUT_MS",
            DEFAULT_UPSTREAM_TIMEOUT_MS,
        )?);
        let bulk_timeout_secs = optional_parsed(
            "BULK_REQUEST_TIMEOUT_SECS",
            DEFAULT_BULK_REQUEST_TIMEOUT_SECS,
        )?
        .clamp(MIN_BULK_REQUEST_TIMEOUT_SECS, MAX_BULK_REQUEST_TIMEOUT_SECS);
        let password_hash_concurrency = optional_parsed(
            "PASSWORD_HASH_CONCURRENCY",
            DEFAULT_PASSWORD_HASH_CONCURRENCY,
        )?
        .max(1);

        Ok(Self {
            platform,
            academic_service_url,
            presence_service_url,
            profile_cache_ttl,
            profile_cache_max_entries,
            upstream_timeout,
            bulk_request_timeout: Duration::from_secs(bulk_timeout_secs),
            password_hash_concurrency,
        })
    }
}
