use platform_core::config::{ConfigError, PlatformConfig, required_string};

#[derive(Debug, Clone)]
pub struct LibraryConfig {
    pub platform: PlatformConfig,
    pub student_service_url: String,
    pub hr_service_url: String,
    pub academic_service_url: String,
}

impl LibraryConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            platform: PlatformConfig::from_env(4300)?,
            student_service_url: required_string("STUDENT_SERVICE_URL")?,
            hr_service_url: required_string("HR_SERVICE_URL")?,
            academic_service_url: required_string("ACADEMIC_SERVICE_URL")?,
        })
    }
}
