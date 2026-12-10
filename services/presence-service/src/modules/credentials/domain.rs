use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::profile_lookup::ProfileSummary;

pub const MIN_REASON_LEN: usize = 3;
pub const MAX_REASON_LEN: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PresenceSubjectType {
    Student,
    Employee,
}

impl PresenceSubjectType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Student => "STUDENT",
            Self::Employee => "EMPLOYEE",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "STUDENT" => Ok(Self::Student),
            "EMPLOYEE" => Ok(Self::Employee),
            other => Err(AppError::internal(format!(
                "Invalid subject_type in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CredentialStatus {
    Active,
    Revoked,
    Replaced,
}

impl CredentialStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Revoked => "REVOKED",
            Self::Replaced => "REPLACED",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ACTIVE" => Ok(Self::Active),
            "REVOKED" => Ok(Self::Revoked),
            "REPLACED" => Ok(Self::Replaced),
            other => Err(AppError::internal(format!(
                "Invalid credential status in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialLookup {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub status: CredentialStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CredentialHolderDto {
    pub id: Uuid,
    pub identifier: String,
    pub display_name: Option<String>,
    pub photo_url: Option<String>,
}

impl CredentialHolderDto {
    pub fn from_profile(user_id: Uuid, profile: Option<&ProfileSummary>) -> Self {
        match profile {
            Some(found) => Self {
                id: user_id,
                identifier: found.identifier.clone(),
                display_name: Some(found.name.clone()),
                photo_url: found
                    .avatar_storage_key
                    .as_deref()
                    .filter(|k| !k.is_empty())
                    .map(|k| format!("/files/{k}")),
            },
            None => Self {
                id: user_id,
                identifier: String::new(),
                display_name: None,
                photo_url: None,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CredentialDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub status: CredentialStatus,
    pub issued_at: DateTime<Utc>,
    pub issued_by: Option<Uuid>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoked_reason: Option<String>,
    pub replaced_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub holder: CredentialHolderDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CredentialWithCodeDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub code: String,
    pub status: CredentialStatus,
    pub issued_at: DateTime<Utc>,
    pub issued_by: Option<Uuid>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoked_reason: Option<String>,
    pub replaced_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub holder: CredentialHolderDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CredentialStatusDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub status: CredentialStatus,
    pub issued_at: DateTime<Utc>,
    pub issued_by: Option<Uuid>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoked_reason: Option<String>,
    pub replaced_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueCredentialInput {
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RevokeCredentialInput {
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceCredentialInput {
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct ListCredentialsFilter {
    pub subject_type: Option<PresenceSubjectType>,
    pub status: Option<CredentialStatus>,
    pub user_id: Option<Uuid>,
    pub search: Option<String>,
}

pub fn validate_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(MIN_REASON_LEN..=MAX_REASON_LEN).contains(&len) {
        return Err(AppError::bad_request_code(
            "INVALID_REASON",
            format!("Alasan harus antara {MIN_REASON_LEN} hingga {MAX_REASON_LEN} karakter"),
        ));
    }
    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_reason_bounds() {
        assert_eq!(
            validate_reason("  Hilang  ").ok(),
            Some("Hilang".to_owned())
        );
        assert!(validate_reason("  ab  ").is_err());
        assert!(validate_reason(&"x".repeat(256)).is_err());
    }

    #[test]
    fn builds_holder_placeholder_and_photo_url() {
        let uid = Uuid::new_v4();
        let placeholder = CredentialHolderDto::from_profile(uid, None);
        assert_eq!(placeholder.identifier, "");
        assert_eq!(placeholder.display_name, None);
        assert_eq!(placeholder.photo_url, None);

        let profile = ProfileSummary {
            user_id: uid,
            identifier: "EMP-1".to_owned(),
            is_active: true,
            name: "Budi".to_owned(),
            avatar_storage_key: Some("a/b.png".to_owned()),
        };
        let resolved = CredentialHolderDto::from_profile(uid, Some(&profile));
        assert_eq!(resolved.photo_url.as_deref(), Some("/files/a/b.png"));
    }
}
