use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};

pub const DEFAULT_PORT: u16 = 3200;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL: Duration = Duration::from_mins(1);
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_ROLLOVER_REQUEST_TIMEOUT: Duration = Duration::from_mins(1);
pub const MIN_ROLLOVER_REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
pub const MAX_ROLLOVER_REQUEST_TIMEOUT: Duration = Duration::from_mins(5);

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

pub fn clamp_rollover_timeout(timeout: Duration) -> Duration {
    timeout.clamp(MIN_ROLLOVER_REQUEST_TIMEOUT, MAX_ROLLOVER_REQUEST_TIMEOUT)
}

impl AcademicConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let env = EnvReader::process();
        let platform = PlatformConfig::from_reader(&env, DEFAULT_PORT)?;
        let employee_service_url = env.required("EMPLOYEE_SERVICE_URL")?;
        let student_service_url = env.required("STUDENT_SERVICE_URL")?;
        let profile_lookup_cache_ttl =
            env.duration("PROFILE_LOOKUP_CACHE_TTL", DEFAULT_PROFILE_LOOKUP_CACHE_TTL)?;
        let profile_lookup_cache_max_entries = env.parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
        )?;
        let upstream_timeout = env.upstream_timeout()?;
        let rollover_timeout =
            env.duration("ROLLOVER_REQUEST_TIMEOUT", DEFAULT_ROLLOVER_REQUEST_TIMEOUT)?;
        Ok(Self {
            platform,
            employee_service_url,
            student_service_url,
            profile_lookup_cache_ttl,
            profile_lookup_cache_max_entries,
            upstream_timeout,
            rollover_request_timeout: clamp_rollover_timeout(rollover_timeout),
        })
    }
}
