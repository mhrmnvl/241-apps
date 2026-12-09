mod references;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::attachments::{AttachmentRecord, OwnerModule};

pub(crate) use references::lock_active_attachment_in_tx;
pub(super) use references::try_soft_delete_unreferenced;

#[derive(FromRow)]
struct AttachmentRow {
    id: Uuid,
    owner_module: String,
    storage_key: String,
    original_name: String,
    mime_type: String,
    size_bytes: i64,
    sha256: String,
    uploaded_by_user_id: Uuid,
    created_at: DateTime<Utc>,
}

impl TryFrom<AttachmentRow> for AttachmentRecord {
    type Error = AppError;

    fn try_from(row: AttachmentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            owner_module: OwnerModule::from_db(&row.owner_module)?,
            storage_key: row.storage_key,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            sha256: row.sha256,
            uploaded_by_user_id: row.uploaded_by_user_id,
            created_at: row.created_at,
        })
    }
}

pub(super) struct NewAttachment<'a> {
    pub id: Uuid,
    pub owner_module: OwnerModule,
    pub storage_key: &'a str,
    pub original_name: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
    pub sha256: &'a str,
    pub uploaded_by_user_id: Uuid,
}

pub(super) async fn insert(
    pool: &PgPool,
    row: &NewAttachment<'_>,
) -> Result<AttachmentRecord, AppError> {
    let inserted: AttachmentRow = sqlx::query_as(
        "INSERT INTO counseling_attachments
            (id, owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id, owner_module, storage_key, original_name, mime_type, size_bytes, TRIM(sha256) AS sha256, uploaded_by_user_id, created_at",
    )
    .bind(row.id)
    .bind(row.owner_module.as_str())
    .bind(row.storage_key)
    .bind(row.original_name)
    .bind(row.mime_type)
    .bind(row.size_bytes)
    .bind(row.sha256)
    .bind(row.uploaded_by_user_id)
    .fetch_one(pool)
    .await?;
    AttachmentRecord::try_from(inserted)
}

pub(super) async fn find_active_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AttachmentRecord>, AppError> {
    let row: Option<AttachmentRow> = sqlx::query_as(
        "SELECT id, owner_module, storage_key, original_name, mime_type, size_bytes, TRIM(sha256) AS sha256, uploaded_by_user_id, created_at
         FROM counseling_attachments
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(AttachmentRecord::try_from).transpose()
}

pub(super) async fn is_linked_to_active_letter(
    pool: &PgPool,
    attachment_id: Uuid,
) -> Result<bool, AppError> {
    let linked: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1
            FROM counseling_letter_attachments la
            JOIN counseling_letters cl ON cl.id = la.letter_id
            WHERE la.attachment_id = $1 AND cl.deleted_at IS NULL
        )",
    )
    .bind(attachment_id)
    .fetch_one(pool)
    .await?;
    Ok(linked)
}
