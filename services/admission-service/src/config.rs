use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 3700;
pub const DEFAULT_STORAGE_TIMEOUT: Duration = Duration::from_secs(10);
pub const DEFAULT_TRUST_PROXY: u32 = 0;
pub const DEFAULT_REGISTER_RATE_LIMIT_PER_MIN: u32 = 20;
pub const DEFAULT_REGISTER_RATE_LIMIT_WINDOW: Duration = Duration::from_mins(1);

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

impl AdmissionConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let env = EnvReader::process();
        let platform = PlatformConfig::from_reader(&env, DEFAULT_PORT)?;
        let storage = S3StorageConfig::from_env()?;
        let academic_service_url = env.required("ACADEMIC_SERVICE_URL")?;
        let student_service_url = env.optional("STUDENT_SERVICE_URL");
        let upstream_timeout = env.upstream_timeout()?;
        let storage_timeout = env.duration("STORAGE_TIMEOUT", DEFAULT_STORAGE_TIMEOUT)?;
        let trust_proxy = env.parsed("TRUST_PROXY", DEFAULT_TRUST_PROXY)?;
        let register_rate_limit_per_min = env
            .parsed(
                "REGISTER_RATE_LIMIT_PER_MIN",
                DEFAULT_REGISTER_RATE_LIMIT_PER_MIN,
            )?
            .max(1);
        let register_rate_limit_window = env
            .duration(
                "REGISTER_RATE_LIMIT_WINDOW",
                DEFAULT_REGISTER_RATE_LIMIT_WINDOW,
            )?
            .max(Duration::from_secs(1));

        Ok(Self {
            platform,
            storage,
            academic_service_url,
            student_service_url,
            upstream_timeout,
            storage_timeout,
            bulk_request_timeout: env.bulk_request_timeout()?,
            trust_proxy,
            register_rate_limit_per_min,
            register_rate_limit_window,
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
}
