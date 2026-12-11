mod integrations;
mod parse;

use std::collections::HashMap;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::config::{ConfigError, DbConfig};
use platform_core::storage::S3StorageConfig;

use self::integrations::{parse_google_config, parse_optional_s3, validate_production_rules};
use self::parse::{
    parse_clamped_u32, parse_clamped_u64, parse_frontend_urls, parse_parsed, parse_required,
    parse_string,
};
pub use self::parse::{parse_duration_str, parse_sso_apps};

#[derive(Debug, Clone)]
pub struct S3PresignConfig {
    pub public_endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub expiry_secs: u64,
}

#[derive(Debug, Clone)]
pub struct GoogleOAuthConfig {
    pub client_id: String,
    pub client_secret: String,
    pub callback_url: String,
    pub success_redirect_url: String,
    pub redirect_allowlist: Vec<String>,
    pub signup_enabled: bool,
}

#[derive(Debug, Clone)]
pub struct ResendConfig {
    pub api_key: Option<String>,
    pub from_email: String,
}

#[derive(Debug, Clone)]
pub struct IdentityConfig {
    pub node_env: String,
    pub port: u16,
    pub tokio_worker_threads: usize,
    pub school_time_zone: TimeZone,
    pub trust_proxy: u32,
    pub db: DbConfig,
    pub password_hash_concurrency: usize,
    pub throttle_ttl: Duration,
    pub throttle_limit: u32,
    pub auth_throttle_ttl: Duration,
    pub auth_throttle_limit: u32,
    pub jwt_secret: String,
    pub jwt_access_ttl: Duration,
    pub jwt_refresh_ttl: Duration,
    pub sso_absolute_session_days: u64,
    pub provisioning_service_token: String,
    pub frontend_urls: Vec<String>,
    pub sso_accounts_origin: String,
    pub sso_apps: HashMap<String, String>,
    pub storage: Option<S3StorageConfig>,
    pub s3_presign: Option<S3PresignConfig>,
    pub google_oauth: Option<GoogleOAuthConfig>,
    pub resend: ResendConfig,
}

impl IdentityConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let map: HashMap<String, String> = std::env::vars().collect();
        Self::from_map(&map)
    }

    pub fn from_map(map: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let school_time_zone =
            TimeZone::get(&parse_string(map, "SCHOOL_TIME_ZONE", "Asia/Jakarta"))
                .map_err(|err| ConfigError::Invalid("SCHOOL_TIME_ZONE", err.to_string()))?;
        let (storage, s3_presign) = parse_optional_s3(map)?;
        let throttle = parse_throttle(map)?;
        let jwt = parse_jwt_cfg(map)?;
        let cfg = Self {
            node_env: parse_string(map, "NODE_ENV", "development"),
            port: parse_parsed(map, "PORT", 3000u16)?,
            tokio_worker_threads: parse_parsed(map, "TOKIO_WORKER_THREADS", 1usize)?.max(1),
            school_time_zone,
            trust_proxy: parse_parsed(map, "TRUST_PROXY", 0u32)?,
            db: parse_db_config(map)?,
            password_hash_concurrency: parse_parsed(map, "PASSWORD_HASH_CONCURRENCY", 2usize)?
                .max(1),
            throttle_ttl: throttle.0,
            throttle_limit: throttle.1,
            auth_throttle_ttl: throttle.2,
            auth_throttle_limit: throttle.3,
            jwt_secret: jwt.0,
            jwt_access_ttl: jwt.1,
            jwt_refresh_ttl: jwt.2,
            sso_absolute_session_days: jwt.3,
            provisioning_service_token: parse_min_secret(map, "PROVISIONING_SERVICE_TOKEN", 16)?,
            frontend_urls: parse_frontend_urls(map)?,
            sso_accounts_origin: parse_url_origin(map, "SSO_ACCOUNTS_ORIGIN")?,
            sso_apps: parse_sso_apps(&parse_required(map, "SSO_APPS")?)?,
            storage,
            s3_presign,
            google_oauth: parse_google_config(map)?,
            resend: ResendConfig {
                api_key: map
                    .get("RESEND_API_KEY")
                    .map(|v| v.trim().to_owned())
                    .filter(|v| !v.is_empty()),
                from_email: parse_string(map, "RESEND_FROM_EMAIL", "onboarding@resend.dev"),
            },
        };
        validate_production_rules(&cfg)?;
        Ok(cfg)
    }

    pub fn is_production(&self) -> bool {
        self.node_env == "production"
    }

    pub fn sso_app_origins(&self) -> Vec<String> {
        self.sso_apps
            .values()
            .filter_map(|raw| reqwest::Url::parse(raw).ok())
            .map(|url| url.origin().ascii_serialization())
            .collect()
    }
}

fn parse_throttle(
    map: &HashMap<String, String>,
) -> Result<(Duration, u32, Duration, u32), ConfigError> {
    let ttl = Duration::from_millis(parse_clamped_u64(
        map,
        "THROTTLE_TTL",
        60_000,
        1_000,
        3_600_000,
    )?);
    let limit = parse_clamped_u32(map, "THROTTLE_LIMIT", 500, 1, 10_000)?;
    let auth_ttl = Duration::from_millis(parse_clamped_u64(
        map,
        "AUTH_THROTTLE_TTL",
        60_000,
        1_000,
        3_600_000,
    )?);
    let auth_limit = parse_clamped_u32(map, "AUTH_THROTTLE_LIMIT", 20, 1, 10_000)?;
    Ok((ttl, limit, auth_ttl, auth_limit))
}

fn parse_jwt_cfg(
    map: &HashMap<String, String>,
) -> Result<(String, Duration, Duration, u64), ConfigError> {
    let secret = parse_min_secret(map, "JWT_SECRET", 16)?;
    let access = parse_duration_str(
        "JWT_ACCESS_EXPIRATION",
        &parse_string(map, "JWT_ACCESS_EXPIRATION", "15m"),
    )?;
    let refresh = parse_duration_str(
        "JWT_REFRESH_EXPIRATION",
        &parse_string(map, "JWT_REFRESH_EXPIRATION", "7d"),
    )?;
    let abs_days = parse_clamped_u64(map, "SSO_ABSOLUTE_SESSION_DAYS", 30, 1, 365)?;
    Ok((secret, access, refresh, abs_days))
}

fn parse_db_config(map: &HashMap<String, String>) -> Result<DbConfig, ConfigError> {
    Ok(DbConfig {
        url: parse_required(map, "DATABASE_URL")?,
        max_connections: parse_parsed(map, "DB_MAX_CONNECTIONS", 5u32)?,
        idle_timeout: Duration::from_secs(parse_parsed(map, "DB_IDLE_TIMEOUT_SECS", 60u64)?),
        acquire_timeout: Duration::from_secs(parse_parsed(map, "DB_ACQUIRE_TIMEOUT_SECS", 5u64)?),
    })
}

fn parse_min_secret(
    map: &HashMap<String, String>,
    key: &'static str,
    min_len: usize,
) -> Result<String, ConfigError> {
    let val = parse_required(map, key)?;
    if val.len() < min_len {
        return Err(ConfigError::Invalid(
            key,
            format!("must be at least {min_len} characters"),
        ));
    }
    Ok(val)
}

fn parse_url_origin(
    map: &HashMap<String, String>,
    key: &'static str,
) -> Result<String, ConfigError> {
    let raw = parse_required(map, key)?;
    let parsed =
        reqwest::Url::parse(&raw).map_err(|err| ConfigError::Invalid(key, err.to_string()))?;
    Ok(parsed.as_str().trim_end_matches('/').to_owned())
}
