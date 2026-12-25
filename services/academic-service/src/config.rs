use std::time::Duration;

use platform_core::config::{ConfigError, PlatformConfig, optional_parsed, required_string};

pub const DEFAULT_PORT: u16 = 3200;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_ROLLOVER_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_ROLLOVER_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_ROLLOVER_REQUEST_TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Clone)]
pub struct AcademicConfig {
    pub platform: PlatformConfig,
    pub employee_service_url: String,
    pub student_service_url: String,
    pub profile_lookup_cache_ttl: Duration,
    pub profile_lookup_cache_max_entries: usize,
    pub upstream_timeout: Duration,
    pub rollover_request_timeout: Duration,
}

pub fn clamp_rollover_timeout_secs(secs: u64) -> Duration {
    Duration::from_secs(secs.clamp(
        MIN_ROLLOVER_REQUEST_TIMEOUT_SECS,
        MAX_ROLLOVER_REQUEST_TIMEOUT_SECS,
    ))
}

impl AcademicConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let platform = PlatformConfig::from_env(DEFAULT_PORT)?;
        let employee_service_url = required_string("EMPLOYEE_SERVICE_URL")?;
        let student_service_url = required_string("STUDENT_SERVICE_URL")?;
        let profile_lookup_cache_ttl = Duration::from_millis(optional_parsed(
            "PROFILE_LOOKUP_CACHE_TTL_MS",
            DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS,
        )?);
        let profile_lookup_cache_max_entries = optional_parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
        )?;
        let upstream_timeout = Duration::from_millis(optional_parsed(
            "UPSTREAM_TIMEOUT_MS",
            DEFAULT_UPSTREAM_TIMEOUT_MS,
        )?);
        let rollover_secs = optional_parsed(
            "ROLLOVER_REQUEST_TIMEOUT_SECS",
            DEFAULT_ROLLOVER_REQUEST_TIMEOUT_SECS,
        )?;
        Ok(Self {
            platform,
            employee_service_url,
            student_service_url,
            profile_lookup_cache_ttl,
            profile_lookup_cache_max_entries,
            upstream_timeout,
            rollover_request_timeout: clamp_rollover_timeout_secs(rollover_secs),
        })
    }
}
