use unicode_normalization::UnicodeNormalization;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordRuleError {
    TooShort,
    TooLong,
    TooCommon,
    ContainsUsername,
    ContainsSchoolName,
}

impl PasswordRuleError {
    pub fn code(self) -> &'static str {
        match self {
            Self::TooShort => "PASSWORD_TOO_SHORT",
            Self::TooLong => "PASSWORD_TOO_LONG",
            Self::TooCommon => "PASSWORD_TOO_COMMON",
            Self::ContainsUsername => "PASSWORD_CONTAINS_USERNAME",
            Self::ContainsSchoolName => "PASSWORD_CONTAINS_SCHOOL_NAME",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::TooShort => "Password minimal 12 karakter.",
            Self::TooLong => "Password maksimal 128 karakter.",
            Self::TooCommon => "Password terlalu umum. Pilih password lain.",
            Self::ContainsUsername => "Password tidak boleh mengandung username.",
            Self::ContainsSchoolName => "Password tidak boleh mengandung nama sekolah.",
        }
    }
}

impl From<PasswordRuleError> for AppError {
    fn from(rule: PasswordRuleError) -> Self {
        Self::bad_request_code(rule.code(), rule.message())
    }
}

pub fn check_password(password: &str, username: Option<&str>) -> Result<(), PasswordRuleError> {
    let normalized: String = password.nfc().take(129).collect();
    match normalized.chars().count() {
        0..12 => return Err(PasswordRuleError::TooShort),
        129.. => return Err(PasswordRuleError::TooLong),
        _ => {}
    }
    let lower = normalized.to_lowercase();
    if include_str!("common_passwords.txt")
        .lines()
        .any(|word| word == lower)
    {
        return Err(PasswordRuleError::TooCommon);
    }
    if let Some(name) = username {
        let name: String = name.nfc().collect();
        if name.chars().count() >= 3 && lower.contains(&name.to_lowercase()) {
            return Err(PasswordRuleError::ContainsUsername);
        }
    }
    if ["alikhlash", "al-ikhlash", "persis241", "mts241"]
        .iter()
        .any(|name| lower.contains(name))
    {
        return Err(PasswordRuleError::ContainsSchoolName);
    }
    Ok(())
}

pub fn generate_password(username: Option<&str>, generate: impl Fn() -> String) -> String {
    loop {
        let candidate = generate();
        if check_password(&candidate, username).is_ok() {
            return candidate;
        }
    }
}
