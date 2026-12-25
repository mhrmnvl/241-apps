use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};
use platform_core::storage::S3StorageConfig;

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
    pub employee_service_url: Option<String>,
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
        let env = EnvReader::new(&lookup);
        let storage = s3_from_lookup(&env)?;
        let s3_public_endpoint = env
            .optional("S3_PUBLIC_ENDPOINT")
            .unwrap_or_else(|| storage.endpoint.clone());
        Ok(Self {
            platform: PlatformConfig::from_reader(&env, DEFAULT_PORT)?,
            storage,
            s3_public_endpoint,
            s3_signed_url_expiry_secs: parse_presign_expiry(&env)?,
            academic_service_url: env.optional("ACADEMIC_SERVICE_URL"),
            employee_service_url: env.optional("EMPLOYEE_SERVICE_URL"),
            student_service_url: env.optional("STUDENT_SERVICE_URL"),
            profile_lookup_cache_ttl: Duration::from_millis(env.parsed(
                "PROFILE_LOOKUP_CACHE_TTL_MS",
                DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS,
            )?),
            profile_lookup_cache_max_entries: env.parsed(
                "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
                DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
            )?,
            school_snapshot_timeout: Duration::from_millis(env.parsed(
                "SCHOOL_SNAPSHOT_TIMEOUT_MS",
                DEFAULT_SCHOOL_SNAPSHOT_TIMEOUT_MS,
            )?),
            school_snapshot_cache_ttl: Duration::from_millis(env.parsed(
                "SCHOOL_SNAPSHOT_CACHE_TTL_MS",
                DEFAULT_SCHOOL_SNAPSHOT_CACHE_TTL_MS,
            )?),
            portal_public_cache_ttl: Duration::from_millis(env.parsed(
                "PORTAL_PUBLIC_CACHE_TTL_MS",
                DEFAULT_PORTAL_PUBLIC_CACHE_TTL_MS,
            )?),
            portal_base_url: parse_base_url(&env),
            portal_dist_path: env
                .optional("PORTAL_DIST_PATH")
                .unwrap_or_else(|| DEFAULT_PORTAL_DIST_PATH.to_owned()),
            portal_cache_html: parse_optional_bool(
                &lookup,
                "PORTAL_CACHE_HTML",
                is_node_production(&lookup),
            )?,
        })
    }
}

fn parse_presign_expiry(env: &EnvReader) -> Result<u64, ConfigError> {
    Ok(env
        .parsed(
            "S3_SIGNED_URL_EXPIRY_SECONDS",
            DEFAULT_S3_SIGNED_URL_EXPIRY_SECONDS,
        )?
        .clamp(
            MIN_S3_SIGNED_URL_EXPIRY_SECONDS,
            MAX_S3_SIGNED_URL_EXPIRY_SECONDS,
        ))
}

fn parse_base_url(env: &EnvReader) -> String {
    env.optional("PORTAL_BASE_URL")
        .unwrap_or_else(|| DEFAULT_PORTAL_BASE_URL.to_owned())
        .trim_end_matches('/')
        .to_owned()
}

fn s3_from_lookup(env: &EnvReader) -> Result<S3StorageConfig, ConfigError> {
    Ok(S3StorageConfig {
        endpoint: env.required("S3_ENDPOINT")?,
        region: env
            .optional("S3_REGION")
            .unwrap_or_else(|| "us-east-1".to_owned()),
        bucket: env.required("S3_BUCKET")?,
        access_key_id: env.required("S3_ACCESS_KEY_ID")?,
        secret_access_key: env.required("S3_SECRET_ACCESS_KEY")?,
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
