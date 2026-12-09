pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::state::CounselingState;

pub(crate) use repo::lock_active_attachment_in_tx;
pub(crate) use use_cases::{delete_if_unreferenced, store_attachment};

pub(crate) fn router() -> Router<CounselingState> {
    http::router()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum OwnerModule {
    Incident,
    Letter,
    LetterArchive,
    Activity,
    Letterhead,
}

impl OwnerModule {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Incident => "INCIDENT",
            Self::Letter => "LETTER",
            Self::LetterArchive => "LETTER_ARCHIVE",
            Self::Activity => "ACTIVITY",
            Self::Letterhead => "LETTERHEAD",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "INCIDENT" => Ok(Self::Incident),
            "LETTER" => Ok(Self::Letter),
            "LETTER_ARCHIVE" => Ok(Self::LetterArchive),
            "ACTIVITY" => Ok(Self::Activity),
            "LETTERHEAD" => Ok(Self::Letterhead),
            _ => Err(AppError::internal(format!("invalid owner_module: {raw}"))),
        }
    }

    pub(crate) fn required_read_permission(self) -> &'static str {
        match self {
            Self::Incident => "counseling-incidents.read",
            Self::Letter | Self::LetterArchive | Self::Letterhead => "counseling-letters.read",
            Self::Activity => "counseling-activities.read",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AttachmentRecord {
    pub id: Uuid,
    pub owner_module: OwnerModule,
    pub storage_key: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub uploaded_by_user_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttachmentSummaryDto {
    pub id: Uuid,
    pub owner_module: OwnerModule,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub created_at: DateTime<Utc>,
}

impl From<AttachmentRecord> for AttachmentSummaryDto {
    fn from(record: AttachmentRecord) -> Self {
        Self {
            id: record.id,
            owner_module: record.owner_module,
            original_name: record.original_name,
            mime_type: record.mime_type,
            size_bytes: record.size_bytes,
            created_at: record.created_at,
        }
    }
}
