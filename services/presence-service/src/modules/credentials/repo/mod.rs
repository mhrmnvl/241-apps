pub(super) mod commands;
pub(super) mod queries;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::{
    CredentialDto, CredentialHolderDto, CredentialStatus, CredentialStatusDto,
    CredentialWithCodeDto, PresenceSubjectType,
};

#[derive(FromRow)]
pub(super) struct CredentialRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: String,
    pub status: String,
    pub issued_at: jiff_sqlx::Timestamp,
    pub issued_by_id: Option<Uuid>,
    pub revoked_at: Option<jiff_sqlx::Timestamp>,
    pub revoked_reason: Option<String>,
    pub replaced_by_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct CredentialWithCodeRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: String,
    pub code: String,
    pub status: String,
    pub issued_at: jiff_sqlx::Timestamp,
    pub issued_by_id: Option<Uuid>,
    pub revoked_at: Option<jiff_sqlx::Timestamp>,
    pub revoked_reason: Option<String>,
    pub replaced_by_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl CredentialRow {
    pub(super) fn into_dto(self, holder: CredentialHolderDto) -> Result<CredentialDto, AppError> {
        Ok(CredentialDto {
            id: self.id,
            user_id: self.user_id,
            subject_type: PresenceSubjectType::parse_db(&self.subject_type)?,
            status: CredentialStatus::parse_db(&self.status)?,
            issued_at: self.issued_at.to_jiff(),
            issued_by_id: self.issued_by_id,
            revoked_at: self.revoked_at.map(jiff_sqlx::Timestamp::to_jiff),
            revoked_reason: self.revoked_reason,
            replaced_by_id: self.replaced_by_id,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            holder,
        })
    }

    pub(super) fn into_status_dto(self) -> Result<CredentialStatusDto, AppError> {
        Ok(CredentialStatusDto {
            id: self.id,
            user_id: self.user_id,
            subject_type: PresenceSubjectType::parse_db(&self.subject_type)?,
            status: CredentialStatus::parse_db(&self.status)?,
            issued_at: self.issued_at.to_jiff(),
            issued_by_id: self.issued_by_id,
            revoked_at: self.revoked_at.map(jiff_sqlx::Timestamp::to_jiff),
            revoked_reason: self.revoked_reason,
            replaced_by_id: self.replaced_by_id,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
        })
    }
}

impl CredentialWithCodeRow {
    pub(super) fn into_with_code_dto(
        self,
        holder: CredentialHolderDto,
    ) -> Result<CredentialWithCodeDto, AppError> {
        Ok(CredentialWithCodeDto {
            id: self.id,
            user_id: self.user_id,
            subject_type: PresenceSubjectType::parse_db(&self.subject_type)?,
            code: self.code,
            status: CredentialStatus::parse_db(&self.status)?,
            issued_at: self.issued_at.to_jiff(),
            issued_by_id: self.issued_by_id,
            revoked_at: self.revoked_at.map(jiff_sqlx::Timestamp::to_jiff),
            revoked_reason: self.revoked_reason,
            replaced_by_id: self.replaced_by_id,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            holder,
        })
    }
}
