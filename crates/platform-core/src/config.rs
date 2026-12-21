use std::time::Duration;

use jiff::tz::TimeZone;
use thiserror::Error;

use crate::secrets::validate_secret;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    Missing(&'static str),
    #[error("invalid environment variable {0}: {1}")]
    Invalid(&'static str, String),
}

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub url: String,
    pub max_connections: u32,
    pub idle_timeout: Duration,
    pub acquire_timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct PlatformConfig {
    pub port: u16,
    pub tokio_worker_threads: usize,
    pub school_time_zone: TimeZone,
    pub db: DbConfig,
    pub identity_service_url: String,
    pub provisioning_service_token: String,
    pub identity_cache_ttl: Duration,
    pub identity_timeout: Duration,
    pub identity_cache_max_entries: usize,
    pub identity_max_concurrent: usize,
}

impl DbConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            url: required_string("DATABASE_URL")?,
            max_connections: optional_parsed("DB_MAX_CONNECTIONS", 5u32)?,
            idle_timeout: Duration::from_secs(optional_parsed("DB_IDLE_TIMEOUT_SECS", 60u64)?),
            acquire_timeout: Duration::from_secs(optional_parsed("DB_ACQUIRE_TIMEOUT_SECS", 5u64)?),
        })
    }
}

impl PlatformConfig {
    pub fn from_env(default_port: u16) -> Result<Self, ConfigError> {
        let port = optional_parsed("PORT", default_port)?;
        let tokio_worker_threads = optional_parsed("TOKIO_WORKER_THREADS", 1usize)?;
        let tz_raw = optional_string("SCHOOL_TIME_ZONE", "Asia/Jakarta");
        let school_time_zone = TimeZone::get(&tz_raw)
            .map_err(|err| ConfigError::Invalid("SCHOOL_TIME_ZONE", err.to_string()))?;
        let db = DbConfig::from_env()?;
        let provisioning_service_token = required_string("PROVISIONING_SERVICE_TOKEN")?;
        validate_secret("PROVISIONING_SERVICE_TOKEN", &provisioning_service_token)?;
        Ok(Self {
            port,
            tokio_worker_threads: tokio_worker_threads.max(1),
            school_time_zone,
            db,
            identity_service_url: required_string("IDENTITY_SERVICE_URL")?,
            provisioning_service_token,
            identity_cache_ttl: Duration::from_millis(optional_parsed(
                "IDENTITY_CACHE_TTL_MS",
                30_000u64,
            )?),
            identity_timeout: Duration::from_millis(optional_parsed(
                "IDENTITY_TIMEOUT_MS",
                3_000u64,
            )?),
            identity_cache_max_entries: optional_parsed("IDENTITY_CACHE_MAX_ENTRIES", 1_000usize)?,
            identity_max_concurrent: optional_parsed("IDENTITY_MAX_CONCURRENT_REQUESTS", 100usize)?,
        })
    }
}

pub fn required_string(key: &'static str) -> Result<String, ConfigError> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or(ConfigError::Missing(key))
}

pub fn optional_string(key: &'static str, fallback: &str) -> String {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

pub fn optional_parsed<T>(key: &'static str, fallback: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: ToString,
{
    match std::env::var(key) {
        Ok(raw) if !raw.trim().is_empty() => raw
            .trim()
            .parse::<T>()
            .map_err(|err| ConfigError::Invalid(key, err.to_string())),
        _ => Ok(fallback),
    }
}
