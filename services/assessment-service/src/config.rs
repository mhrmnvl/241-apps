use std::fmt;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use platform_core::config::{ConfigError, EnvReader, PlatformConfig};

pub const DEFAULT_PORT: u16 = 4000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES: usize = 2_000;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;

#[derive(Clone, Default)]
pub struct RdmPushConfig {
    base_url: Option<String>,
    key: Option<[u8; 32]>,
}

impl RdmPushConfig {
    pub fn new(base_url: Option<String>, key: Option<[u8; 32]>) -> Self {
        Self { base_url, key }
    }

    pub fn configured(&self) -> bool {
        self.base_url.is_some() && self.key.is_some()
    }

    pub fn base_url(&self) -> Option<&str> {
        self.base_url.as_deref()
    }

    pub fn key_bytes(&self) -> Option<&[u8; 32]> {
        self.key.as_ref()
    }
}

impl fmt::Debug for RdmPushConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RdmPushConfig")
            .field("base_url", &self.base_url)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct AssessmentConfig {
    pub platform: PlatformConfig,
    pub academic_service_url: String,
    pub student_service_url: String,
    pub employee_service_url: String,
    pub presence_service_url: String,
    pub principal_role_code: Option<String>,
    pub profile_lookup_cache_ttl: Duration,
    pub profile_lookup_cache_max_entries: usize,
    pub upstream_timeout: Duration,
    pub bulk_request_timeout: Duration,
    pub rdm: RdmPushConfig,
}

impl AssessmentConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    pub fn from_env_with<F: Fn(&str) -> Option<String>>(lookup: F) -> Result<Self, ConfigError> {
        let env = EnvReader::new(&lookup);
        let ttl_ms = env.parsed(
            "PROFILE_LOOKUP_CACHE_TTL_MS",
            DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS,
        )?;
        let max_entries = env.parsed(
            "PROFILE_LOOKUP_CACHE_MAX_ENTRIES",
            DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
        )?;
        let upstream_ms = env.parsed("UPSTREAM_TIMEOUT_MS", DEFAULT_UPSTREAM_TIMEOUT_MS)?;
        let bulk_secs = env
            .parsed(
                "BULK_REQUEST_TIMEOUT_SECS",
                DEFAULT_BULK_REQUEST_TIMEOUT_SECS,
            )?
            .clamp(MIN_BULK_REQUEST_TIMEOUT_SECS, MAX_BULK_REQUEST_TIMEOUT_SECS);
        Ok(Self {
            platform: PlatformConfig::from_reader(&env, DEFAULT_PORT)?,
            academic_service_url: env.required("ACADEMIC_SERVICE_URL")?,
            student_service_url: env.required("STUDENT_SERVICE_URL")?,
            employee_service_url: env.required("EMPLOYEE_SERVICE_URL")?,
            presence_service_url: env.required("PRESENCE_SERVICE_URL")?,
            principal_role_code: env.optional("PRINCIPAL_ROLE_CODE"),
            profile_lookup_cache_ttl: Duration::from_millis(ttl_ms),
            profile_lookup_cache_max_entries: max_entries,
            upstream_timeout: Duration::from_millis(upstream_ms),
            bulk_request_timeout: Duration::from_secs(bulk_secs),
            rdm: parse_rdm_config(&env)?,
        })
    }
}

fn parse_rdm_config(env: &EnvReader) -> Result<RdmPushConfig, ConfigError> {
    let base_url = match env.optional("RDM_BASE_URL") {
        Some(raw) => {
            let trimmed = raw.trim_end_matches('/').to_owned();
            if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
                return Err(ConfigError::Invalid(
                    "RDM_BASE_URL",
                    "RDM_BASE_URL must be an http or https URL".to_owned(),
                ));
            }
            Some(trimmed)
        }
        None => None,
    };
    let key = match env.optional("RDM_CREDENTIAL_KEY") {
        Some(raw) => {
            let decoded = BASE64
                .decode(raw.as_bytes())
                .map_err(|err| ConfigError::Invalid("RDM_CREDENTIAL_KEY", err.to_string()))?;
            let bytes: [u8; 32] = decoded.try_into().map_err(|_| {
                ConfigError::Invalid(
                    "RDM_CREDENTIAL_KEY",
                    "RDM_CREDENTIAL_KEY must be 32 bytes, base64 encoded".to_owned(),
                )
            })?;
            Some(bytes)
        }
        None => None,
    };
    Ok(RdmPushConfig::new(base_url, key))
}
