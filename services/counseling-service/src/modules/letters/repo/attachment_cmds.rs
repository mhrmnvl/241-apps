use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::attachments::{AttachmentRecord, OwnerModule, lock_active_attachment_in_tx};
use crate::modules::letters::domain::UpdateLetterAttachmentInput;
use crate::modules::letters::repo::LetterAttachmentRecord;
use crate::modules::letters::repo::attachments::lock_draft_letter_for_attachment;

#[derive(FromRow)]
struct LetterAttachmentRow {
    id: Uuid,
    letter_id: Uuid,
    source_incident_evidence_id: Option<Uuid>,
    label: String,
    include_in_print: bool,
    sort_order: i32,
    created_at: jiff_sqlx::Timestamp,
    attachment_id: Uuid,
    owner_module: String,
    storage_key: String,
    original_name: String,
    mime_type: String,
    size_bytes: i64,
    sha256: String,
    uploaded_by_user_id: Uuid,
    attachment_created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<LetterAttachmentRow> for LetterAttachmentRecord {
    type Error = AppError;

    fn try_from(row: LetterAttachmentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            letter_id: row.letter_id,
            source_incident_evidence_id: row.source_incident_evidence_id,
            label: row.label,
            include_in_print: row.include_in_print,
            sort_order: row.sort_order,
            created_at: row.created_at.to_jiff(),
            attachment: AttachmentRecord {
                id: row.attachment_id,
                owner_module: OwnerModule::from_db(&row.owner_module)?,
                storage_key: row.storage_key,
                original_name: row.original_name,
                mime_type: row.mime_type,
                size_bytes: row.size_bytes,
                sha256: row.sha256,
                uploaded_by_user_id: row.uploaded_by_user_id,
                created_at: row.attachment_created_at.to_jiff(),
            },
        })
    }
}

pub(in crate::modules::letters) async fn list_letter_attachments(
    pool: &PgPool,
    letter_id: Uuid,
) -> Result<Vec<LetterAttachmentRecord>, AppError> {
    let rows: Vec<LetterAttachmentRow> = sqlx::query_as(
        "SELECT la.id, la.letter_id, la.source_incident_evidence_id, la.label,
                la.include_in_print, la.sort_order, la.created_at,
                ca.id AS attachment_id, ca.owner_module, ca.storage_key, ca.original_name,
                ca.mime_type, ca.size_bytes, TRIM(ca.sha256) AS sha256,
                ca.uploaded_by_user_id, ca.created_at AS attachment_created_at
         FROM counseling_letter_attachments la
         JOIN counseling_attachments ca ON ca.id = la.attachment_id
         WHERE la.letter_id = $1 AND ca.deleted_at IS NULL
         ORDER BY la.sort_order ASC, la.created_at ASC, la.id ASC",
    )
    .bind(letter_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(LetterAttachmentRecord::try_from)
        .collect()
}

pub(super) async fn find_letter_attachment_by_id(
    pool: &PgPool,
    entry_id: Uuid,
) -> Result<LetterAttachmentRecord, AppError> {
    let row: Option<LetterAttachmentRow> = sqlx::query_as(
        "SELECT la.id, la.letter_id, la.source_incident_evidence_id, la.label,
                la.include_in_print, la.sort_order, la.created_at,
                ca.id AS attachment_id, ca.owner_module, ca.storage_key, ca.original_name,
                ca.mime_type, ca.size_bytes, TRIM(ca.sha256) AS sha256,
                ca.uploaded_by_user_id, ca.created_at AS attachment_created_at
         FROM counseling_letter_attachments la
         JOIN counseling_attachments ca ON ca.id = la.attachment_id
         WHERE la.id = $1 AND ca.deleted_at IS NULL",
    )
    .bind(entry_id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Lampiran surat tidak ditemukan"))?;
    LetterAttachmentRecord::try_from(row)
}

pub(in crate::modules::letters) async fn insert_uploaded_attachment(
    pool: &PgPool,
    letter_id: Uuid,
    attachment: AttachmentRecord,
    label: &str,
    include_in_print: bool,
    sort_order: i32,
) -> Result<LetterAttachmentRecord, AppError> {
    let mut tx = pool.begin().await?;
    lock_draft_letter_for_attachment(&mut tx, letter_id).await?;
    lock_active_attachment_in_tx(&mut tx, attachment.id).await?;
    let (id, created_at): (Uuid, jiff_sqlx::Timestamp) = sqlx::query_as(
        "INSERT INTO counseling_letter_attachments
            (letter_id, attachment_id, label, include_in_print, sort_order)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, created_at",
    )
    .bind(letter_id)
    .bind(attachment.id)
    .bind(label)
    .bind(include_in_print)
    .bind(sort_order)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    let created_at = created_at.to_jiff();
    Ok(LetterAttachmentRecord {
        id,
        letter_id,
        source_incident_evidence_id: None,
        label: label.to_owned(),
        include_in_print,
        sort_order,
        created_at,
        attachment,
    })
}

pub(in crate::modules::letters) async fn update_letter_attachment(
    pool: &PgPool,
    letter_id: Uuid,
    entry_id: Uuid,
    input: &UpdateLetterAttachmentInput,
) -> Result<LetterAttachmentRecord, AppError> {
    let mut tx = pool.begin().await?;
    lock_draft_letter_for_attachment(&mut tx, letter_id).await?;
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE counseling_letter_attachments
         SET label = COALESCE($3, label),
             include_in_print = COALESCE($4, include_in_print),
             sort_order = COALESCE($5, sort_order)
         WHERE id = $1 AND letter_id = $2
         RETURNING id",
    )
    .bind(entry_id)
    .bind(letter_id)
    .bind(&input.label)
    .bind(input.include_in_print)
    .bind(input.sort_order)
    .fetch_optional(&mut *tx)
    .await?;
    updated.ok_or_else(|| AppError::not_found("Lampiran surat tidak ditemukan"))?;
    tx.commit().await?;
    find_letter_attachment_by_id(pool, entry_id).await
}

pub(in crate::modules::letters) async fn delete_letter_attachment(
    pool: &PgPool,
    letter_id: Uuid,
    entry_id: Uuid,
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    lock_draft_letter_for_attachment(&mut tx, letter_id).await?;
    let attachment_id: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM counseling_letter_attachments
         WHERE id = $1 AND letter_id = $2
         RETURNING attachment_id",
    )
    .bind(entry_id)
    .bind(letter_id)
    .fetch_optional(&mut *tx)
    .await?;
    let attachment_id =
        attachment_id.ok_or_else(|| AppError::not_found("Lampiran surat tidak ditemukan"))?;
    tx.commit().await?;
    Ok(attachment_id)
}
