use std::time::Duration;

use platform_core::config::{ConfigError, PlatformConfig, optional_parsed, required_string};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 4200;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_STORAGE_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Clone)]
pub struct FinanceConfig {
    pub platform: PlatformConfig,
    pub storage: S3StorageConfig,
    pub academic_service_url: String,
    pub student_service_url: String,
    pub hr_service_url: String,
    pub admission_service_url: Option<String>,
    pub upstream_timeout: Duration,
    pub storage_timeout: Duration,
    pub bulk_request_timeout: Duration,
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

impl FinanceConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let platform = PlatformConfig::from_env(DEFAULT_PORT)?;
        let storage = S3StorageConfig::from_env()?;
        let academic_service_url = required_string("ACADEMIC_SERVICE_URL")?;
        let student_service_url = required_string("STUDENT_SERVICE_URL")?;
        let hr_service_url = required_string("HR_SERVICE_URL")?;
        let admission_service_url = optional_env_url("ADMISSION_SERVICE_URL");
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

        Ok(Self {
            platform,
            storage,
            academic_service_url,
            student_service_url,
            hr_service_url,
            admission_service_url,
            upstream_timeout,
            storage_timeout,
            bulk_request_timeout: Duration::from_secs(bulk_timeout_secs),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            parse_optional_url(Some("  http://admission:4500/  ")),
            Some("http://admission:4500/".to_owned())
        );
    }
}
