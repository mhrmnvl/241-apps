use platform_core::config::{ConfigError, PlatformConfig, required_string};

pub const DEFAULT_PORT: u16 = 4300;

#[derive(Debug, Clone)]
pub struct LibraryConfig {
    pub platform: PlatformConfig,
    pub student_service_url: String,
    pub employee_service_url: String,
    pub academic_service_url: String,
}

impl LibraryConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            platform: PlatformConfig::from_env(DEFAULT_PORT)?,
            student_service_url: required_string("STUDENT_SERVICE_URL")?,
            employee_service_url: required_string("EMPLOYEE_SERVICE_URL")?,
            academic_service_url: required_string("ACADEMIC_SERVICE_URL")?,
        })
    }
}
