use std::time::Duration;

use platform_core::config::{ConfigError, EnvReader, PlatformConfig};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 4200;
pub const DEFAULT_STORAGE_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
pub struct FinanceConfig {
    pub platform: PlatformConfig,
    pub storage: S3StorageConfig,
    pub academic_service_url: String,
    pub student_service_url: String,
    pub employee_service_url: String,
    pub admission_service_url: Option<String>,
    pub upstream_timeout: Duration,
    pub storage_timeout: Duration,
    pub bulk_request_timeout: Duration,
}

impl FinanceConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let env = EnvReader::process();
        let platform = PlatformConfig::from_reader(&env, DEFAULT_PORT)?;
        let storage = S3StorageConfig::from_env()?;
        let academic_service_url = env.required("ACADEMIC_SERVICE_URL")?;
        let student_service_url = env.required("STUDENT_SERVICE_URL")?;
        let employee_service_url = env.required("EMPLOYEE_SERVICE_URL")?;
        let admission_service_url = env.optional("ADMISSION_SERVICE_URL");
        let upstream_timeout = env.upstream_timeout()?;
        let storage_timeout = env.duration("STORAGE_TIMEOUT", DEFAULT_STORAGE_TIMEOUT)?;

        Ok(Self {
            platform,
            storage,
            academic_service_url,
            student_service_url,
            employee_service_url,
            admission_service_url,
            upstream_timeout,
            storage_timeout,
            bulk_request_timeout: env.bulk_request_timeout()?,
        })
    }
}
