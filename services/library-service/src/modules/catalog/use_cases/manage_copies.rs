use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::{
    AcquisitionSource, BookCopy, CopyCondition, CopyStatus, normalize_optional, require_non_empty,
};
use crate::modules::catalog::repo::{copy_repo, title_queries};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCopyInput {
    pub copy_code: String,
    pub condition: CopyCondition,
    pub acquisition_source: AcquisitionSource,
    pub acquired_at: Option<NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCopyInput {
    pub condition: Option<CopyCondition>,
    pub status: Option<CopyStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

pub async fn list_copies_by_title(
    pool: &PgPool,
    title_id: Uuid,
) -> Result<Vec<BookCopy>, AppError> {
    let _ = title_queries::find_by_id(pool, title_id).await?;
    copy_repo::list_by_title(pool, title_id).await
}

pub async fn find_copy_by_code(pool: &PgPool, copy_code: &str) -> Result<BookCopy, AppError> {
    let code = require_non_empty(copy_code, "Kode eksemplar")?;
    copy_repo::find_by_code(pool, &code).await
}

pub async fn create_copy(
    pool: &PgPool,
    title_id: Uuid,
    mut input: CreateCopyInput,
) -> Result<BookCopy, AppError> {
    let _ = title_queries::find_by_id(pool, title_id).await?;
    input.copy_code = require_non_empty(&input.copy_code, "Kode eksemplar")?;
    input.notes = normalize_optional(input.notes);
    copy_repo::insert(pool, title_id, &input).await
}

pub async fn update_copy(
    pool: &PgPool,
    id: Uuid,
    mut input: UpdateCopyInput,
) -> Result<BookCopy, AppError> {
    let existing = copy_repo::find_by_id(pool, id).await?;
    if existing.status == CopyStatus::Borrowed {
        return Err(AppError::conflict(
            "COPY_BORROWED",
            "Eksemplar sedang dipinjam dan tidak dapat diubah",
        ));
    }
    if input.status == Some(CopyStatus::Borrowed) {
        return Err(AppError::bad_request_code(
            "COPY_STATUS_MANAGED_BY_CIRCULATION",
            "Status BORROWED hanya dikelola melalui sirkulasi peminjaman",
        ));
    }
    input.notes = input.notes.normalize();
    copy_repo::update(pool, id, &input).await
}

pub async fn delete_copy(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let copy = copy_repo::find_by_id(pool, id).await?;
    if copy.status == CopyStatus::Borrowed {
        return Err(AppError::conflict(
            "COPY_BORROWED",
            "Eksemplar yang sedang dipinjam tidak dapat dihapus",
        ));
    }
    copy_repo::soft_delete(pool, id).await
}
