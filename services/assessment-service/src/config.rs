use std::str::FromStr;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::config::{ConfigError, DbConfig, PlatformConfig};
use platform_core::time::jakarta_tz;

pub const DEFAULT_PORT: u16 = 4000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Clone)]
pub struct AssessmentConfig {
    pub platform: PlatformConfig,
    pub academic_service_url: String,
    pub student_service_url: String,
    pub hr_service_url: String,
    pub presence_service_url: String,
    pub principal_role_code: Option<String>,
    pub profile_lookup_cache_ttl: Duration,
    pub profile_lookup_cache_max_entries: usize,
    pub upstream_timeout: Duration,
    pub bulk_request_timeout: Duration,
}

impl AssessmentConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    pub fn from_env_with<F: Fn(&str) -> Option<String>>(lookup: F) -> Result<Self, ConfigError> {
        let ttl_ms = opt(
            &lookup,
            "PROFILE_LOOKUP_CACHE_TTL_MS",
            DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS,
        )?;
        let max_entries = opt(
            &lookup,
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
        )?;
        let upstream_ms = opt(&lookup, "UPSTREAM_TIMEOUT_MS", DEFAULT_UPSTREAM_TIMEOUT_MS)?;
        let bulk_secs = opt(
            &lookup,
            "BULK_REQUEST_TIMEOUT_SECS",
            DEFAULT_BULK_REQUEST_TIMEOUT_SECS,
        )?
        .clamp(MIN_BULK_REQUEST_TIMEOUT_SECS, MAX_BULK_REQUEST_TIMEOUT_SECS);
        Ok(Self {
            platform: platform_from_lookup(&lookup)?,
            academic_service_url: req(&lookup, "ACADEMIC_SERVICE_URL")?,
            student_service_url: req(&lookup, "STUDENT_SERVICE_URL")?,
            hr_service_url: req(&lookup, "HR_SERVICE_URL")?,
            presence_service_url: req(&lookup, "PRESENCE_SERVICE_URL")?,
            principal_role_code: opt_trimmed(&lookup, "PRINCIPAL_ROLE_CODE"),
            profile_lookup_cache_ttl: Duration::from_millis(ttl_ms),
            profile_lookup_cache_max_entries: max_entries,
            upstream_timeout: Duration::from_millis(upstream_ms),
            bulk_request_timeout: Duration::from_secs(bulk_secs),
        })
    }
}

fn platform_from_lookup<F: Fn(&str) -> Option<String>>(
    lookup: &F,
) -> Result<PlatformConfig, ConfigError> {
    let db = DbConfig {
        url: req(lookup, "DATABASE_URL")?,
        max_connections: opt(lookup, "DB_MAX_CONNECTIONS", 5u32)?,
        idle_timeout: Duration::from_secs(opt(lookup, "DB_IDLE_TIMEOUT_SECS", 60u64)?),
        acquire_timeout: Duration::from_secs(opt(lookup, "DB_ACQUIRE_TIMEOUT_SECS", 5u64)?),
    };
    let id_ttl = opt(lookup, "IDENTITY_CACHE_TTL_MS", 30_000u64)?;
    let id_timeout = opt(lookup, "IDENTITY_TIMEOUT_MS", 3_000u64)?;
    Ok(PlatformConfig {
        port: opt(lookup, "PORT", DEFAULT_PORT)?,
        tokio_worker_threads: opt(lookup, "TOKIO_WORKER_THREADS", 1usize)?.max(1),
        school_time_zone: opt_tz(lookup, "SCHOOL_TIME_ZONE", jakarta_tz())?,
        db,
        identity_service_url: req(lookup, "IDENTITY_SERVICE_URL")?,
        provisioning_service_token: req(lookup, "PROVISIONING_SERVICE_TOKEN")?,
        identity_cache_ttl: Duration::from_millis(id_ttl),
        identity_timeout: Duration::from_millis(id_timeout),
        identity_cache_max_entries: opt(lookup, "IDENTITY_CACHE_MAX_ENTRIES", 1_000usize)?,
        identity_max_concurrent: opt(lookup, "IDENTITY_MAX_CONCURRENT_REQUESTS", 100usize)?,
    })
}

fn opt_trimmed<F: Fn(&str) -> Option<String>>(lookup: &F, key: &'static str) -> Option<String> {
    lookup(key)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn req<F: Fn(&str) -> Option<String>>(
    lookup: &F,
    key: &'static str,
) -> Result<String, ConfigError> {
    opt_trimmed(lookup, key).ok_or(ConfigError::Missing(key))
}

fn opt<F: Fn(&str) -> Option<String>, T>(
    lookup: &F,
    key: &'static str,
    fallback: T,
) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: ToString,
{
    match lookup(key) {
        Some(raw) if !raw.trim().is_empty() => raw
            .trim()
            .parse::<T>()
            .map_err(|err| ConfigError::Invalid(key, err.to_string())),
        _ => Ok(fallback),
    }
}

fn opt_tz<F: Fn(&str) -> Option<String>>(
    lookup: &F,
    key: &'static str,
    fallback: TimeZone,
) -> Result<TimeZone, ConfigError> {
    match lookup(key) {
        Some(raw) if !raw.trim().is_empty() => {
            TimeZone::get(raw.trim()).map_err(|err| ConfigError::Invalid(key, err.to_string()))
        }
        _ => Ok(fallback),
    }
}
