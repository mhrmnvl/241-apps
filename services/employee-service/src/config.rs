use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};

pub const DEFAULT_PORT: u16 = 3800;
pub const DEFAULT_PROFILE_CACHE_TTL: Duration = Duration::from_mins(1);
pub const DEFAULT_PROFILE_CACHE_MAX_ENTRIES: usize = 2_000;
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
        let env = EnvReader::process();
        let platform = PlatformConfig::from_reader(&env, DEFAULT_PORT)?;
        let academic_service_url = env.required("ACADEMIC_SERVICE_URL")?;
        let presence_service_url = env.required("PRESENCE_SERVICE_URL")?;
        let profile_cache_ttl =
            env.duration("PROFILE_LOOKUP_CACHE_TTL", DEFAULT_PROFILE_CACHE_TTL)?;
        let profile_cache_max_entries = env.parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_CACHE_MAX_ENTRIES,
        )?;
        let upstream_timeout = env.upstream_timeout()?;
        let password_hash_concurrency = env
            .parsed(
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
            bulk_request_timeout: env.bulk_request_timeout()?,
            password_hash_concurrency,
        })
    }
}
