use std::str::FromStr;
use std::time::Duration;

use platform_core::config::{ConfigError, DbConfig, PlatformConfig};
use platform_core::secrets::validate_secret;
use platform_core::storage::S3StorageConfig;
use platform_core::time::jakarta_tz;

pub const DEFAULT_PORT: u16 = 3600;
pub const DEFAULT_S3_SIGNED_URL_EXPIRY_SECONDS: u64 = 3_600;
pub const MIN_S3_SIGNED_URL_EXPIRY_SECONDS: u64 = 60;
pub const MAX_S3_SIGNED_URL_EXPIRY_SECONDS: u64 = 604_800;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 1_000;
pub const DEFAULT_SCHOOL_SNAPSHOT_TIMEOUT_MS: u64 = 3_000;
pub const DEFAULT_SCHOOL_SNAPSHOT_CACHE_TTL_MS: u64 = 300_000;
pub const DEFAULT_PORTAL_PUBLIC_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PORTAL_BASE_URL: &str = "http://localhost:3600";
pub const DEFAULT_PORTAL_DIST_PATH: &str = "./public";

#[derive(Debug, Clone)]
pub struct PortalConfig {
    pub platform: PlatformConfig,
    pub storage: S3StorageConfig,
    pub s3_public_endpoint: String,
    pub s3_signed_url_expiry_secs: u64,
    pub academic_service_url: Option<String>,
    pub hr_service_url: Option<String>,
    pub student_service_url: Option<String>,
    pub profile_lookup_cache_ttl: Duration,
    pub profile_lookup_cache_max_entries: usize,
    pub school_snapshot_timeout: Duration,
    pub school_snapshot_cache_ttl: Duration,
    pub portal_public_cache_ttl: Duration,
    pub portal_base_url: String,
    pub portal_dist_path: String,
    pub portal_cache_html: bool,
}

impl PortalConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    pub fn from_env_with<F: Fn(&str) -> Option<String>>(lookup: F) -> Result<Self, ConfigError> {
        let storage = s3_from_lookup(&lookup)?;
        let s3_public_endpoint =
            opt_trimmed(&lookup, "S3_PUBLIC_ENDPOINT").unwrap_or_else(|| storage.endpoint.clone());
        Ok(Self {
            platform: platform_from_lookup(&lookup)?,
            storage,
            s3_public_endpoint,
            s3_signed_url_expiry_secs: parse_presign_expiry(&lookup)?,
            academic_service_url: opt_trimmed(&lookup, "ACADEMIC_SERVICE_URL"),
            hr_service_url: opt_trimmed(&lookup, "HR_SERVICE_URL"),
            student_service_url: opt_trimmed(&lookup, "STUDENT_SERVICE_URL"),
            profile_lookup_cache_ttl: opt_ms(
                &lookup,
                "PROFILE_LOOKUP_CACHE_TTL_MS",
                DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS,
            )?,
            profile_lookup_cache_max_entries: opt(
                &lookup,
                "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
                DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
            )?,
            school_snapshot_timeout: opt_ms(
                &lookup,
                "SCHOOL_SNAPSHOT_TIMEOUT_MS",
                DEFAULT_SCHOOL_SNAPSHOT_TIMEOUT_MS,
            )?,
            school_snapshot_cache_ttl: opt_ms(
                &lookup,
                "SCHOOL_SNAPSHOT_CACHE_TTL_MS",
                DEFAULT_SCHOOL_SNAPSHOT_CACHE_TTL_MS,
            )?,
            portal_public_cache_ttl: opt_ms(
                &lookup,
                "PORTAL_PUBLIC_CACHE_TTL_MS",
                DEFAULT_PORTAL_PUBLIC_CACHE_TTL_MS,
            )?,
            portal_base_url: parse_base_url(&lookup),
            portal_dist_path: opt_trimmed(&lookup, "PORTAL_DIST_PATH")
                .unwrap_or_else(|| DEFAULT_PORTAL_DIST_PATH.to_owned()),
            portal_cache_html: parse_optional_bool(
                &lookup,
                "PORTAL_CACHE_HTML",
                is_node_production(&lookup),
            )?,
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
    let provisioning_service_token = req(lookup, "PROVISIONING_SERVICE_TOKEN")?;
    validate_secret("PROVISIONING_SERVICE_TOKEN", &provisioning_service_token)?;
    Ok(PlatformConfig {
        port: opt(lookup, "PORT", DEFAULT_PORT)?,
        tokio_worker_threads: opt(lookup, "TOKIO_WORKER_THREADS", 1usize)?.max(1),
        school_time_zone: opt_trimmed(lookup, "SCHOOL_TIME_ZONE")
            .map(|raw| {
                jiff::tz::TimeZone::get(&raw)
                    .map_err(|err| ConfigError::Invalid("SCHOOL_TIME_ZONE", err.to_string()))
            })
            .transpose()?
            .unwrap_or_else(jakarta_tz),
        db,
        identity_service_url: req(lookup, "IDENTITY_SERVICE_URL")?,
        provisioning_service_token,
        identity_cache_ttl: Duration::from_millis(opt(lookup, "IDENTITY_CACHE_TTL_MS", 30_000u64)?),
        identity_timeout: Duration::from_millis(opt(lookup, "IDENTITY_TIMEOUT_MS", 3_000u64)?),
        identity_cache_max_entries: opt(lookup, "IDENTITY_CACHE_MAX_ENTRIES", 1_000usize)?,
        identity_max_concurrent: opt(lookup, "IDENTITY_MAX_CONCURRENT_REQUESTS", 100usize)?,
    })
}

fn parse_presign_expiry<F: Fn(&str) -> Option<String>>(lookup: &F) -> Result<u64, ConfigError> {
    Ok(opt(
        lookup,
        "S3_SIGNED_URL_EXPIRY_SECONDS",
        DEFAULT_S3_SIGNED_URL_EXPIRY_SECONDS,
    )?
    .clamp(
        MIN_S3_SIGNED_URL_EXPIRY_SECONDS,
        MAX_S3_SIGNED_URL_EXPIRY_SECONDS,
    ))
}

fn parse_base_url<F: Fn(&str) -> Option<String>>(lookup: &F) -> String {
    opt_trimmed(lookup, "PORTAL_BASE_URL")
        .unwrap_or_else(|| DEFAULT_PORTAL_BASE_URL.to_owned())
        .trim_end_matches('/')
        .to_owned()
}

fn s3_from_lookup<F: Fn(&str) -> Option<String>>(
    lookup: &F,
) -> Result<S3StorageConfig, ConfigError> {
    Ok(S3StorageConfig {
        endpoint: req(lookup, "S3_ENDPOINT")?,
        region: opt_trimmed(lookup, "S3_REGION").unwrap_or_else(|| "us-east-1".to_owned()),
        bucket: req(lookup, "S3_BUCKET")?,
        access_key_id: req(lookup, "S3_ACCESS_KEY_ID")?,
        secret_access_key: req(lookup, "S3_SECRET_ACCESS_KEY")?,
    })
}

fn is_node_production<F: Fn(&str) -> Option<String>>(lookup: &F) -> bool {
    lookup("NODE_ENV").is_some_and(|val| val.trim().eq_ignore_ascii_case("production"))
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

fn opt_ms<F: Fn(&str) -> Option<String>>(
    lookup: &F,
    key: &'static str,
    fallback: u64,
) -> Result<Duration, ConfigError> {
    Ok(Duration::from_millis(opt(lookup, key, fallback)?))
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
