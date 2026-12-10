use std::time::Duration;

use platform_core::config::{ConfigError, PlatformConfig, optional_parsed, required_string};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 3700;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_STORAGE_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;
pub const DEFAULT_TRUST_PROXY: u32 = 0;
pub const DEFAULT_REGISTER_RATE_LIMIT_PER_MIN: u32 = 20;
pub const DEFAULT_REGISTER_RATE_LIMIT_WINDOW_SECS: u64 = 60;

#[derive(Debug, Clone)]
pub struct AdmissionConfig {
    pub platform: PlatformConfig,
    pub storage: S3StorageConfig,
    pub academic_service_url: String,
    pub student_service_url: Option<String>,
    pub upstream_timeout: Duration,
    pub storage_timeout: Duration,
    pub bulk_request_timeout: Duration,
    pub trust_proxy: u32,
    pub register_rate_limit_per_min: u32,
    pub register_rate_limit_window: Duration,
}

pub fn parse_optional_url(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub fn clamp_bulk_timeout_secs(raw: u64) -> u64 {
    raw.clamp(MIN_BULK_REQUEST_TIMEOUT_SECS, MAX_BULK_REQUEST_TIMEOUT_SECS)
}

fn optional_env_url(key: &'static str) -> Option<String> {
    parse_optional_url(std::env::var(key).ok().as_deref())
}

impl AdmissionConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let platform = PlatformConfig::from_env(DEFAULT_PORT)?;
        let storage = S3StorageConfig::from_env()?;
        let academic_service_url = required_string("ACADEMIC_SERVICE_URL")?;
        let student_service_url = optional_env_url("STUDENT_SERVICE_URL");
        let upstream_timeout = Duration::from_millis(optional_parsed(
            "UPSTREAM_TIMEOUT_MS",
            DEFAULT_UPSTREAM_TIMEOUT_MS,
        )?);
        let storage_timeout = Duration::from_millis(optional_parsed(
            "STORAGE_TIMEOUT_MS",
            DEFAULT_STORAGE_TIMEOUT_MS,
        )?);
        let bulk_timeout_secs = clamp_bulk_timeout_secs(optional_parsed(
            "BULK_REQUEST_TIMEOUT_SECS",
            DEFAULT_BULK_REQUEST_TIMEOUT_SECS,
        )?);
        let trust_proxy = optional_parsed("TRUST_PROXY", DEFAULT_TRUST_PROXY)?;
        let register_rate_limit_per_min = optional_parsed(
            "REGISTER_RATE_LIMIT_PER_MIN",
            DEFAULT_REGISTER_RATE_LIMIT_PER_MIN,
        )?
        .max(1);
        let register_rate_limit_window_secs = optional_parsed(
            "REGISTER_RATE_LIMIT_WINDOW_SECS",
            DEFAULT_REGISTER_RATE_LIMIT_WINDOW_SECS,
        )?
        .max(1);

        Ok(Self {
            platform,
            storage,
            academic_service_url,
            student_service_url,
            upstream_timeout,
            storage_timeout,
            bulk_request_timeout: Duration::from_secs(bulk_timeout_secs),
            trust_proxy,
            register_rate_limit_per_min,
            register_rate_limit_window: Duration::from_secs(register_rate_limit_window_secs),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_port_is_3700() {
        assert_eq!(DEFAULT_PORT, 3700);
    }

    #[test]
    fn clamps_bulk_timeout_into_allowed_range() {
        assert_eq!(clamp_bulk_timeout_secs(5), MIN_BULK_REQUEST_TIMEOUT_SECS);
        assert_eq!(clamp_bulk_timeout_secs(60), 60);
        assert_eq!(clamp_bulk_timeout_secs(900), MAX_BULK_REQUEST_TIMEOUT_SECS);
    }

    #[test]
    fn parses_optional_url_trimming_blanks() {
        assert_eq!(parse_optional_url(None), None);
        assert_eq!(parse_optional_url(Some("   ")), None);
        assert_eq!(
            parse_optional_url(Some("  http://student:3300/  ")),
            Some("http://student:3300/".to_owned())
        );
    }
}
