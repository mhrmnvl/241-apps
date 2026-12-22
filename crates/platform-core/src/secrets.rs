use crate::config::ConfigError;

pub fn validate_secret(key: &'static str, value: &str) -> Result<(), ConfigError> {
    if value.chars().count() < 32 {
        return Err(ConfigError::Invalid(
            key,
            "must be at least 32 characters".to_owned(),
        ));
    }
    if looks_like_placeholder(value) {
        return Err(ConfigError::Invalid(
            key,
            "looks like placeholder".to_owned(),
        ));
    }
    Ok(())
}

pub fn looks_like_placeholder(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    matches!(lower.as_str(), "secret" | "password" | "dev" | "test")
        || [
            "change-me",
            "change_me",
            "changeme",
            "your-super-secret",
            "your_super_secret",
        ]
        .iter()
        .any(|placeholder| lower.contains(placeholder))
}
