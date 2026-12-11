use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::http_utils::require_trimmed_non_empty;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AnnouncementWaveInfo {
    pub id: Uuid,
    pub name: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AnnouncementRow {
    pub id: Uuid,
    pub wave_id: Option<Uuid>,
    pub wave: Option<AnnouncementWaveInfo>,
    pub title: String,
    pub content: String,
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub(super) fn validate_title(raw: &str) -> Result<String, AppError> {
    require_trimmed_non_empty(
        raw,
        200,
        "Judul pengumuman wajib diisi",
        "Judul pengumuman maksimal 200 karakter",
    )
}

pub(super) fn validate_content(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Isi pengumuman wajib diisi"));
    }
    Ok(trimmed.to_owned())
}
