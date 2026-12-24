use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};

pub const DEFAULT_PORT: u16 = 3400;
pub const DEFAULT_PROFILE_CACHE_TTL: Duration = Duration::from_mins(1);
pub const DEFAULT_PROFILE_CACHE_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone)]
pub struct PresenceConfig {
    pub platform: PlatformConfig,
    pub academic_service_url: String,
    pub profile_cache_ttl: Duration,
    pub profile_cache_max_entries: usize,
    pub upstream_timeout: Duration,
    pub bulk_request_timeout: Duration,
    pub cookie_secure: bool,
}

impl PresenceConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    pub fn from_env_with<F: Fn(&str) -> Option<String>>(lookup: F) -> Result<Self, ConfigError> {
        let env = EnvReader::new(&lookup);
        let profile_cache_ttl =
            env.duration("PROFILE_LOOKUP_CACHE_TTL", DEFAULT_PROFILE_CACHE_TTL)?;
        let profile_cache_max_entries = env.parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_CACHE_MAX_ENTRIES,
        )?;
        let default_cookie_secure = is_production_env(&lookup);
        let cookie_secure = parse_optional_bool(&lookup, "COOKIE_SECURE", default_cookie_secure)?;

        Ok(Self {
            platform: PlatformConfig::from_reader(&env, DEFAULT_PORT)?,
            academic_service_url: env.required("ACADEMIC_SERVICE_URL")?,
            profile_cache_ttl,
            profile_cache_max_entries,
            upstream_timeout: env.upstream_timeout()?,
            bulk_request_timeout: env.bulk_request_timeout()?,
            cookie_secure,
        })
    }
}

fn is_production_env<F: Fn(&str) -> Option<String>>(lookup: &F) -> bool {
    ["APP_ENV", "NODE_ENV"]
        .into_iter()
        .any(|key| lookup(key).is_some_and(|val| val.trim().eq_ignore_ascii_case("production")))
}

fn parse_optional_bool<F: Fn(&str) -> Option<String>>(
    lookup: &F,
    key: &'static str,
    fallback: bool,
) -> Result<bool, ConfigError> {
    match lookup(key) {
        Some(raw) if !raw.trim().is_empty() => match raw.trim().to_ascii_lowercase().as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(ConfigError::Invalid(
                key,
                format!("expected true or false, got '{other}'"),
            )),
        },
        _ => Ok(fallback),
    }
}
