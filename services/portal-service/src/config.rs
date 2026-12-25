use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 3600;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL: Duration = Duration::from_mins(1);
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 1_000;
pub const DEFAULT_SCHOOL_SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(3);
pub const DEFAULT_SCHOOL_SNAPSHOT_CACHE_TTL: Duration = Duration::from_mins(5);
pub const DEFAULT_PORTAL_PUBLIC_CACHE_TTL: Duration = Duration::from_mins(1);
pub const DEFAULT_PORTAL_BASE_URL: &str = "http://localhost:3600";
pub const DEFAULT_PORTAL_DIST_PATH: &str = "./public";

#[derive(Debug, Clone)]
pub struct PortalConfig {
    pub platform: PlatformConfig,
    pub storage: S3StorageConfig,
    pub s3_public_endpoint: String,
    pub s3_signed_url_ttl: Duration,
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
            s3_signed_url_ttl: env.signed_url_ttl()?,
            academic_service_url: env.optional("ACADEMIC_SERVICE_URL"),
            employee_service_url: env.optional("EMPLOYEE_SERVICE_URL"),
            student_service_url: env.optional("STUDENT_SERVICE_URL"),
            profile_lookup_cache_ttl: env
                .duration("PROFILE_LOOKUP_CACHE_TTL", DEFAULT_PROFILE_LOOKUP_CACHE_TTL)?,
            profile_lookup_cache_max_entries: env.parsed(
                "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
                DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
            )?,
            school_snapshot_timeout: env
                .duration("SCHOOL_SNAPSHOT_TIMEOUT", DEFAULT_SCHOOL_SNAPSHOT_TIMEOUT)?,
            school_snapshot_cache_ttl: env.duration(
                "SCHOOL_SNAPSHOT_CACHE_TTL",
                DEFAULT_SCHOOL_SNAPSHOT_CACHE_TTL,
            )?,
            portal_public_cache_ttl: env
                .duration("PORTAL_PUBLIC_CACHE_TTL", DEFAULT_PORTAL_PUBLIC_CACHE_TTL)?,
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
